package a07

import (
	"bufio"
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"slices"
	"strings"
	"sync"
	"testing"
	"time"
)

func TestBreakEven(t *testing.T) {
	const us = time.Microsecond
	tests := []struct {
		call, perGo, perPy time.Duration
		want               int
	}{
		{100 * us, us, 11 * us, 11}, // 10 items: 110 µs on both sides
		{100 * us, us, 12 * us, 10}, // 9 items: 109 against 108; 10 items: 110 against 120
		{0, us, 2 * us, 1},
		{us, 5 * us, 5 * us, 0},
		{us, 7 * us, 5 * us, 0},
	}
	for _, tc := range tests {
		if got := BreakEven(tc.call, tc.perGo, tc.perPy); got != tc.want {
			t.Errorf("BreakEven(%v, %v, %v) = %d, want %d", tc.call, tc.perGo, tc.perPy, got, tc.want)
		}
	}
}

func TestGuard(t *testing.T) {
	var none []int
	tests := []struct {
		name string
		f    func() (any, error)
		want string // the start of the text
	}{
		{"a value", func() (any, error) { return 3, nil }, `{"result":3}`},
		{"no value", func() (any, error) { return nil, nil }, `{"result":null}`},
		{"an error", func() (any, error) { return nil, errors.New(`no "tea"`) }, `{"error":"no \"tea\""}`},
		{"a panic", func() (any, error) { return none[2], nil }, `{"error":"panic: runtime error: index out of range`},
		{"no JSON", func() (any, error) { return make(chan int), nil }, `{"error":"json: unsupported type`},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			got := Guard(tc.f)
			if !strings.HasPrefix(got, tc.want) {
				t.Errorf("got %s, want %s", got, tc.want)
			}
			if !json.Valid([]byte(got)) {
				t.Errorf("%q isn't valid JSON", got)
			}
		})
	}
}

func TestPack(t *testing.T) {
	words := []string{"tea", "", "Käse"}
	data, offsets := Pack(words)
	if string(data) != "teaKäse" || !slices.Equal(offsets, []int32{0, 3, 3, 8}) {
		t.Errorf("Pack(%q) = %q, %v, want \"teaKäse\", [0 3 3 8]", words, data, offsets)
	}
	if data, offsets := Pack(nil); len(data) != 0 || !slices.Equal(offsets, []int32{0}) {
		t.Errorf("Pack(nil) = %q, %v, want no data and [0]", data, offsets)
	}
	got, err := Unpack([]byte("teaKäse"), []int32{0, 3, 3, 8})
	if err != nil || !slices.Equal(got, words) {
		t.Errorf("Unpack = %q, %v, want %q", got, err, words)
	}
	for _, bad := range [][]int32{nil, {1, 3}, {0, 2}, {0, 4}, {0, 2, 1, 3}, {0, 5, 3}, {0, -1, 3}} {
		if got, err := Unpack([]byte("tea"), bad); err == nil {
			t.Errorf("Unpack(\"tea\", %v) = %q and no error", bad, got)
		}
	}
}

// within fails the test if f takes too long.
func within(t *testing.T, what string, f func()) {
	t.Helper()
	done := make(chan struct{})
	go func() { defer close(done); f() }()
	select {
	case <-done:
	case <-time.After(3 * time.Second):
		t.Fatalf("%s: still waiting after 3 seconds", what)
	}
}

func length(data json.RawMessage) (any, error) {
	var words []string
	if err := json.Unmarshal(data, &words); err != nil {
		return nil, errors.New("want a list of words")
	}
	return len(words), nil
}

func TestWork(t *testing.T) {
	long, _ := json.Marshal(Call{ID: 3, Data: json.RawMessage(`["` + strings.Repeat(`tea","`, 50_000) + `tea"]`)})
	calls := []struct{ line, want string }{
		{`{"id":1,"data":["tea","milk"]}`, `{"id":1,"result":2}`},
		{`{"id":2,"data":"tea"}`, `{"id":2,"error":"want a list of words"}`},
		{string(long), `{"id":3,"result":50001}`},
		{`this isn't JSON`, `{"id":0,"error":`},
		{`{"id":4,"data":[]}`, `{"id":4,"result":0}`},
	}
	inR, inW := io.Pipe()
	outR, outW := io.Pipe()
	result := make(chan error, 1)
	go func() {
		result <- Work(inR, outW, length)
		inR.Close()
		outW.Close()
	}()
	answers := bufio.NewReader(outR)
	for i, c := range calls {
		within(t, fmt.Sprintf("answer %d", i+1), func() {
			fmt.Fprintln(inW, c.line)
			got, err := answers.ReadString('\n')
			if !strings.HasPrefix(got, c.want) || err != nil {
				t.Errorf("answer %d: got %q, %v, want %s", i+1, got, err, c.want)
			}
		})
		if t.Failed() {
			return
		}
	}
	inW.Close()
	within(t, "the end", func() {
		if err := <-result; err != nil {
			t.Errorf("Work returned %v at the end of its input, want nil", err)
		}
	})
}

// connect returns a client and the other end of its connection.
func connect(t *testing.T) (c *Client, calls *json.Decoder, answers *io.PipeWriter) {
	inR, inW := io.Pipe()
	outR, outW := io.Pipe()
	t.Cleanup(func() { inW.Close(); outR.Close() })
	return NewClient(inR, outW), json.NewDecoder(outR), inW
}

func TestClient(t *testing.T) {
	t.Run("answers in the wrong order", func(t *testing.T) {
		c, calls, answers := connect(t)
		go func() {
			var all []Call
			for range 5 {
				var call Call
				if calls.Decode(&call) != nil {
					return
				}
				all = append(all, call)
			}
			for _, call := range slices.Backward(all) {
				fmt.Fprintf(answers, `{"id":%d,"result":{"echo":%s}}`+"\n", call.ID, call.Data)
			}
		}()
		within(t, "five calls", func() {
			var wg sync.WaitGroup
			for i := range 5 {
				wg.Go(func() {
					got, err := c.Call(t.Context(), i)
					if want := fmt.Sprintf(`{"echo":%d}`, i); !bytes.Equal(got, []byte(want)) || err != nil {
						t.Errorf("Call(%d) = %s, %v, want %s", i, got, err, want)
					}
				})
			}
			wg.Wait()
		})
	})
	t.Run("an error from the worker", func(t *testing.T) {
		c, calls, answers := connect(t)
		go func() {
			var call Call
			if calls.Decode(&call) == nil {
				fmt.Fprintf(answers, `{"id":%d,"error":"no such word"}`+"\n", call.ID)
			}
		}()
		within(t, "the call", func() {
			if _, err := c.Call(t.Context(), "tea"); err == nil || err.Error() != "no such word" {
				t.Errorf("got error %v, want no such word", err)
			}
		})
	})
	t.Run("the caller gives up", func(t *testing.T) {
		c, calls, _ := connect(t)
		ctx, cancel := context.WithCancel(t.Context())
		go func() {
			var call Call
			calls.Decode(&call)
			cancel() // instead of an answer
		}()
		within(t, "the call", func() {
			if _, err := c.Call(ctx, "tea"); !errors.Is(err, context.Canceled) {
				t.Errorf("got error %v, want %v", err, context.Canceled)
			}
		})
	})
	t.Run("the worker dies", func(t *testing.T) {
		c, calls, answers := connect(t)
		go func() {
			var call Call
			calls.Decode(&call)
			answers.Close()
		}()
		within(t, "two calls", func() {
			for i := range 2 {
				if _, err := c.Call(t.Context(), "tea"); err == nil {
					t.Errorf("call %d: no error, although the worker is gone", i+1)
				}
			}
		})
	})
}
