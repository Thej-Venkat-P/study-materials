// Package i03 holds the exercises for "Goroutines and channels".
// Fill in the functions, then run
//
//	go test ./exercises/i03...
//
// If your code gets stuck, the test says "deadlock" and doesn't hang.
package i03

import "sync"

// MapAll calls f for every value of s, each call in its own goroutine, and
// returns the results in the order of s.
func MapAll[T, R any](s []T, f func(T) R) []R {
	return nil // TODO: exercise 1
}

// Words sends the words of text one after another and then closes the channel.
func Words(text string) <-chan string {
	return nil // TODO: exercise 2
}

// Lengths measures every word in its own goroutine. This code has a bug.
func Lengths(words []string) map[string]int { // TODO: exercise 3, find the bug and repair it
	type result struct {
		word string
		n    int
	}
	ch := make(chan result)
	var wg sync.WaitGroup
	for _, w := range words {
		wg.Go(func() { ch <- result{w, len(w)} })
	}
	wg.Wait()
	close(ch)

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
	return nil // TODO: exercise 4
}

// Merge sends all values from all inputs to one channel, in any order. It closes
// the channel when all inputs are closed.
func Merge[T any](inputs ...<-chan T) <-chan T {
	return nil // TODO: exercise 5
}

// Tee returns n channels that all get every value of in, in the same order. They
// are closed after in is closed.
func Tee[T any](in <-chan T, n int) []<-chan T {
	return nil // TODO: exercise 6
}
