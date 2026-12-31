// Package a07 holds the exercises for "Go and Python".
// Solve the places marked with TODO, then run
//
//	go test ./exercises/a07...
//
// No exercise needs Python or a C compiler.
package a07

import (
	"bufio"
	"context"
	"encoding/json"
	"io"
	"time"
)

// BreakEven returns the smallest number of items for which one call over a bridge is faster than
// plain Python. A call costs call, and then every item costs perGo. In Python an item costs perPy.
// It returns 0 if the bridge never wins.
func BreakEven(call, perGo, perPy time.Duration) int {
	return 0 // TODO: exercise 1
}

// Guard calls f and always returns a JSON text, whatever happens:
//
//	{"result":…}               f returned a value
//	{"error":"no such word"}   f returned an error, or a value that JSON can't express
//	{"error":"panic: …"}       f panicked
func Guard(f func() (any, error)) (text string) {
	return "" // TODO: exercise 2
}

// Pack puts all words into one block of bytes. offsets says where they are:
// word i is data[offsets[i]:offsets[i+1]], so there is one offset more than there are words.
func Pack(words []string) (data []byte, offsets []int32) {
	return nil, nil // TODO: exercise 3
}

// Unpack is the way back. It returns an error, and doesn't panic, if the offsets don't fit the data:
// they must start at 0, never go down, and end at len(data).
func Unpack(data []byte, offsets []int32) ([]string, error) {
	return nil, nil // TODO: exercise 3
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
func Work(in io.Reader, out io.Writer, handle func(data json.RawMessage) (any, error)) error { // TODO: exercise 4, repair it
	answers := bufio.NewWriter(out)
	defer answers.Flush()
	lines := bufio.NewScanner(in)
	for lines.Scan() {
		var call Call
		if err := json.Unmarshal(lines.Bytes(), &call); err != nil {
			return err
		}
		a := Answer{ID: call.ID}
		v, err := handle(call.Data)
		if err == nil {
			a.Result, err = json.Marshal(v)
		}
		if err != nil {
			a.Error = err.Error()
		}
		if err := json.NewEncoder(answers).Encode(a); err != nil {
			return err
		}
	}
	return nil
}

// Client sends calls to a worker over one connection. Many goroutines may use it at the same time.
type Client struct {
	// TODO: exercise 5
}

// NewClient starts a client that reads answers from in and writes calls to out.
func NewClient(in io.Reader, out io.Writer) *Client {
	return &Client{} // TODO: exercise 5
}

// Call sends data and waits for the answer with the same ID. Answers may come in any order.
// It returns an error if the answer has one, if the connection ends, or if ctx is done.
func (c *Client) Call(ctx context.Context, data any) (json.RawMessage, error) {
	return nil, nil // TODO: exercise 5
}
