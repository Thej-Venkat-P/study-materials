// Package i04 holds the exercises for "Select, context and concurrency patterns".
// Fill in the functions, then run
//
//	go test ./exercises/i04...
//
// The tests use a fake clock. A test that waits for an hour is over at once.
package i04

import (
	"context"
	"errors"
	"time"
)

// ErrTimeout says that no value came in time, ErrClosed that none will ever come.
var (
	ErrTimeout = errors.New("timeout")
	ErrClosed  = errors.New("channel closed")
)

// Receive waits at most d for a value from ch. It returns ErrTimeout if none
// comes, and ErrClosed if the channel is closed.
func Receive[T any](ch <-chan T, d time.Duration) (T, error) {
	var zero T
	return zero, nil // TODO: exercise 1
}

// Sleep waits for d and returns nil. If ctx is cancelled first, it returns
// ctx.Err() at once.
func Sleep(ctx context.Context, d time.Duration) error {
	return nil // TODO: exercise 2
}

// Ask calls slow in a goroutine and waits for the answer, but not longer than
// ctx allows. This code has a bug.
func Ask(ctx context.Context, slow func() string) (string, error) { // TODO: exercise 3, find the bug and repair it
	ch := make(chan string)
	go func() { ch <- slow() }()
	select {
	case text := <-ch:
		return text, nil
	case <-ctx.Done():
		return "", ctx.Err()
	}
}

// Retry calls f until it succeeds, at most n times. It waits between two
// attempts: first for wait, then twice as long each time. It returns the last
// error of f, or ctx.Err() if ctx is cancelled while it waits.
func Retry(ctx context.Context, n int, wait time.Duration, f func() error) error {
	return nil // TODO: exercise 4
}

// Stage is one step of a pipeline: it receives values from in and sends f(value)
// for each. It closes its output when in is closed or ctx is cancelled, even if
// nobody sends or receives any more.
func Stage[T, R any](ctx context.Context, in <-chan T, f func(T) R) <-chan R {
	return nil // TODO: exercise 5
}

// ForEach calls f for every job, at most limit calls at the same time. After the
// first error it cancels the context of the running calls and starts no new ones.
// It waits for all calls and returns the first error.
func ForEach[T any](ctx context.Context, jobs []T, limit int, f func(context.Context, T) error) error {
	return nil // TODO: exercise 6
}
