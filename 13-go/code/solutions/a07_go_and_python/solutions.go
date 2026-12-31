// Package a07 holds the reference solutions for "Go and Python".
package a07

import (
	"bufio"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"strings"
	"sync"
	"time"
)

// BreakEven returns the smallest number of items for which one call over a bridge is faster than
// plain Python. A call costs call, and then every item costs perGo. In Python an item costs perPy.
// It returns 0 if the bridge never wins.
func BreakEven(call, perGo, perPy time.Duration) int {
	if perGo >= perPy {
		return 0
	}
	return int(call/(perPy-perGo)) + 1
}

// Guard calls f and always returns a JSON text, whatever happens:
//
//	{"result":…}               f returned a value
//	{"error":"no such word"}   f returned an error, or a value that JSON can't express
//	{"error":"panic: …"}       f panicked
func Guard(f func() (any, error)) (text string) {
	defer func() {
		if p := recover(); p != nil {
			text = encode(map[string]any{"error": fmt.Sprint("panic: ", p)})
		}
	}()
	v, err := f()
	if err != nil {
		return encode(map[string]any{"error": err.Error()})
	}
	return encode(map[string]any{"result": v})
}

func encode(v map[string]any) string {
	data, err := json.Marshal(v)
	if err != nil {
		data, _ = json.Marshal(map[string]string{"error": err.Error()})
	}
	return string(data)
}

// Pack puts all words into one block of bytes. offsets says where they are:
// word i is data[offsets[i]:offsets[i+1]], so there is one offset more than there are words.
func Pack(words []string) (data []byte, offsets []int32) {
	offsets = make([]int32, 1, len(words)+1)
	for _, w := range words {
		data = append(data, w...)
		offsets = append(offsets, int32(len(data)))
	}
	return data, offsets
}

// Unpack is the way back. It returns an error, and doesn't panic, if the offsets don't fit the data:
// they must start at 0, never go down, and end at len(data).
func Unpack(data []byte, offsets []int32) ([]string, error) {
	if len(offsets) == 0 || offsets[0] != 0 || int(offsets[len(offsets)-1]) != len(data) {
		return nil, errors.New("the offsets don't fit the data")
	}
	words := make([]string, 0, len(offsets)-1)
	for i, start := range offsets[:len(offsets)-1] {
		end := offsets[i+1]
		if end < start || int(end) > len(data) {
			return nil, fmt.Errorf("word %d goes from %d to %d", i, start, end)
		}
		words = append(words, string(data[start:end]))
	}
	return words, nil
}

// Call is a request to a worker, one per line: {"id":7,"data":"tea"}
type Call struct {
	ID   int             `json:"id"`
	Data json.RawMessage `json:"data"`
}

// Answer is what comes back, one per line: {"id":7,"result":3} or {"id":7,"error":"no such word"}
type Answer struct {
	ID     int             `json:"id"`
	Result json.RawMessage `json:"result,omitempty"`
	Error  string          `json:"error,omitempty"`
}

// Work reads one Call per line and writes one Answer per line, until in ends. Then it returns nil.
//   - The other side waits for each answer before it sends the next call.
//   - Lines may be long: a call with 100,000 words is one line.
//   - A line that isn't a Call gets an answer with ID 0 and an error, and the work goes on.
func Work(in io.Reader, out io.Writer, handle func(data json.RawMessage) (any, error)) error {
	lines := bufio.NewReader(in)
	for {
		line, readErr := lines.ReadString('\n')
		if strings.TrimSpace(line) != "" {
			// Encode writes the whole line at once, so there is nothing to flush.
			if err := json.NewEncoder(out).Encode(answer([]byte(line), handle)); err != nil {
				return err
			}
		}
		if readErr == io.EOF {
			return nil
		}
		if readErr != nil {
			return readErr
		}
	}
}

func answer(line []byte, handle func(json.RawMessage) (any, error)) Answer {
	var call Call
	if err := json.Unmarshal(line, &call); err != nil {
		return Answer{Error: "not a call"}
	}
	v, err := handle(call.Data)
	if err != nil {
		return Answer{ID: call.ID, Error: err.Error()}
	}
	result, err := json.Marshal(v)
	if err != nil {
		return Answer{ID: call.ID, Error: err.Error()}
	}
	return Answer{ID: call.ID, Result: result}
}

// Client sends calls to a worker over one connection. Many goroutines may use it at the same time.
type Client struct {
	writing sync.Mutex // protects out
	out     io.Writer

	mu      sync.Mutex // protects the fields below
	lastID  int
	waiting map[int]chan Answer
	broken  error
}

// NewClient starts a client that reads answers from in and writes calls to out.
func NewClient(in io.Reader, out io.Writer) *Client {
	c := &Client{out: out, waiting: map[int]chan Answer{}}
	go c.read(in)
	return c
}

// read gives each answer to the goroutine that waits for it.
func (c *Client) read(in io.Reader) {
	answers := json.NewDecoder(in)
	for {
		var a Answer
		err := answers.Decode(&a)
		c.mu.Lock()
		if err != nil {
			c.broken = fmt.Errorf("the worker is gone: %w", err)
			for _, ch := range c.waiting {
				close(ch)
			}
			clear(c.waiting)
			c.mu.Unlock()
			return
		}
		if ch, ok := c.waiting[a.ID]; ok {
			ch <- a // has a buffer of 1, so this never blocks
			delete(c.waiting, a.ID)
		}
		c.mu.Unlock()
	}
}

// Call sends data and waits for the answer with the same ID. Answers may come in any order.
// It returns an error if the answer has one, if the connection ends, or if ctx is done.
func (c *Client) Call(ctx context.Context, data any) (json.RawMessage, error) {
	raw, err := json.Marshal(data)
	if err != nil {
		return nil, err
	}
	ch := make(chan Answer, 1)
	c.mu.Lock()
	if c.broken != nil {
		c.mu.Unlock()
		return nil, c.broken
	}
	c.lastID++
	id := c.lastID
	c.waiting[id] = ch // before sending: the answer may be very fast
	c.mu.Unlock()
	defer c.forget(id)

	line, err := json.Marshal(Call{id, raw})
	if err != nil {
		return nil, err
	}
	c.writing.Lock()
	_, err = c.out.Write(append(line, '\n'))
	c.writing.Unlock()
	if err != nil {
		return nil, err
	}

	select {
	case a, ok := <-ch:
		if !ok {
			return nil, c.broken
		}
		if a.Error != "" {
			return nil, errors.New(a.Error)
		}
		return a.Result, nil
	case <-ctx.Done():
		return nil, ctx.Err()
	}
}

func (c *Client) forget(id int) {
	c.mu.Lock()
	defer c.mu.Unlock()
	delete(c.waiting, id)
}
