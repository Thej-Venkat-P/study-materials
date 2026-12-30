package i03

import (
	"errors"
	"maps"
	"slices"
	"strings"
	"sync"
	"testing"
	"testing/synctest"
)

// inBubble runs f in a synctest bubble. If all goroutines wait forever, or if one
// is left behind at the end, the test fails at once and doesn't hang.
func inBubble(t *testing.T, f func(t *testing.T)) {
	t.Helper()
	defer func() {
		if r := recover(); r != nil {
			t.Errorf("%v", r)
		}
	}()
	synctest.Test(t, f)
}

// send returns a channel that hands out the values and is then closed.
func send[T any](values ...T) <-chan T {
	ch := make(chan T)
	go func() {
		defer close(ch)
		for _, v := range values {
			ch <- v
		}
	}()
	return ch
}

// collect receives until ch is closed.
func collect[T any](ch <-chan T) []T {
	var out []T
	for v := range ch {
		out = append(out, v)
	}
	return out
}

func TestMapAll(t *testing.T) {
	in := []int{3, 1, 4, 1, 5}
	if got, want := MapAll(in, func(n int) int { return n * n }), []int{9, 1, 16, 1, 25}; !slices.Equal(got, want) {
		t.Fatalf("squares of %v: got %v, want %v", in, got, want)
	}
	inBubble(t, func(t *testing.T) {
		var all sync.WaitGroup
		all.Add(len(in))
		MapAll(in, func(n int) int {
			all.Done()
			all.Wait() // goes on when all five calls have started
			return n
		})
	})
}

func TestWords(t *testing.T) {
	inBubble(t, func(t *testing.T) {
		if got, want := collect(Words(" share memory\nby  communicating ")), []string{"share", "memory", "by", "communicating"}; !slices.Equal(got, want) {
			t.Errorf("got %q, want %q", got, want)
		}
		if got := collect(Words("")); len(got) != 0 {
			t.Errorf("the empty text gives %q, want no word", got)
		}
	})
}

func TestLengths(t *testing.T) {
	inBubble(t, func(t *testing.T) {
		got := Lengths([]string{"go", "rust", "python"})
		if want := map[string]int{"go": 2, "rust": 4, "python": 6}; !maps.Equal(got, want) {
			t.Errorf("got %v, want %v", got, want)
		}
	})
}

func TestSafely(t *testing.T) {
	errFull := errors.New("disk full")
	inBubble(t, func(t *testing.T) {
		if r := <-Safely(func() (int, error) { return 42, nil }); r.N != 42 || r.Err != nil {
			t.Errorf("a good call gives %+v, want N 42 and no error", r)
		}
		if r := <-Safely(func() (int, error) { return 0, errFull }); !errors.Is(r.Err, errFull) {
			t.Errorf("a failing call gives the error %v, want %v", r.Err, errFull)
		}
		r := <-Safely(func() (int, error) { panic("index is a mess") })
		if r.Err == nil || !strings.Contains(r.Err.Error(), "index is a mess") {
			t.Errorf("a panic gives the error %v, want one with the text of the panic", r.Err)
		}
		Safely(func() (int, error) { return 1, nil }) // nobody receives this one
	})
}

func TestMerge(t *testing.T) {
	inBubble(t, func(t *testing.T) {
		got := collect(Merge(send(1, 4), send[int](), send(2, 3, 5)))
		slices.Sort(got)
		if want := []int{1, 2, 3, 4, 5}; !slices.Equal(got, want) {
			t.Errorf("sorted result %v, want %v", got, want)
		}
		if got := collect(Merge[int]()); len(got) != 0 {
			t.Errorf("no input gives %v, want nothing", got)
		}
	})
}

func TestTee(t *testing.T) {
	inBubble(t, func(t *testing.T) {
		outs := Tee(send("a", "b", "c"), 3)
		if len(outs) != 3 {
			t.Fatalf("Tee(in, 3) returned %d channels", len(outs))
		}
		got := make([][]string, len(outs))
		var wg sync.WaitGroup
		for i, out := range outs {
			wg.Go(func() { got[i] = collect(out) })
		}
		wg.Wait()
		for i, values := range got {
			if want := []string{"a", "b", "c"}; !slices.Equal(values, want) {
				t.Errorf("channel %d got %q, want %q", i, values, want)
			}
		}
	})
}
