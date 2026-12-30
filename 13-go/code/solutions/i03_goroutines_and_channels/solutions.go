// Package i03 holds the reference solutions for "Goroutines and channels".
package i03

import (
	"fmt"
	"strings"
	"sync"
)

// MapAll calls f for every value of s, each call in its own goroutine, and
// returns the results in the order of s.
func MapAll[T, R any](s []T, f func(T) R) []R {
	out := make([]R, len(s))
	var wg sync.WaitGroup
	for i, v := range s {
		wg.Go(func() { out[i] = f(v) })
	}
	wg.Wait()
	return out
}

// Words sends the words of text one after another and then closes the channel.
func Words(text string) <-chan string {
	out := make(chan string)
	go func() {
		defer close(out)
		for w := range strings.FieldsSeq(text) {
			out <- w
		}
	}()
	return out
}

// Lengths measures every word in its own goroutine.
func Lengths(words []string) map[string]int {
	type result struct {
		word string
		n    int
	}
	ch := make(chan result)
	var wg sync.WaitGroup
	for _, w := range words {
		wg.Go(func() { ch <- result{w, len(w)} })
	}
	go func() {
		wg.Wait()
		close(ch)
	}()

	lengths := map[string]int{}
	for r := range ch {
		lengths[r.word] = r.n
	}
	return lengths
}

// Result is a number or an error.
type Result struct {
	N   int
	Err error
}

// Safely calls f in a goroutine and sends exactly one Result. If f panics, the
// Result has an error that contains the text of the panic. The goroutine must
// end even if nobody receives.
func Safely(f func() (int, error)) <-chan Result {
	out := make(chan Result, 1)
	go func() {
		defer func() {
			if p := recover(); p != nil {
				out <- Result{Err: fmt.Errorf("panic: %v", p)}
			}
		}()
		n, err := f()
		out <- Result{N: n, Err: err}
	}()
	return out
}

// Merge sends all values from all inputs to one channel, in any order. It closes
// the channel when all inputs are closed.
func Merge[T any](inputs ...<-chan T) <-chan T {
	out := make(chan T)
	var wg sync.WaitGroup
	for _, in := range inputs {
		wg.Go(func() {
			for v := range in {
				out <- v
			}
		})
	}
	go func() {
		wg.Wait()
		close(out)
	}()
	return out
}

// Tee returns n channels that all get every value of in, in the same order. They
// are closed after in is closed.
func Tee[T any](in <-chan T, n int) []<-chan T {
	outs := make([]chan T, n)
	readers := make([]<-chan T, n)
	for i := range outs {
		outs[i] = make(chan T)
		readers[i] = outs[i]
	}
	go func() {
		for v := range in {
			for _, out := range outs {
				out <- v
			}
		}
		for _, out := range outs {
			close(out)
		}
	}()
	return readers
}
