// Package i04 holds the reference solutions for "Select, context and concurrency patterns".
package i04

import (
	"context"
	"errors"
	"sync"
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
	select {
	case v, ok := <-ch:
		if !ok {
			return zero, ErrClosed
		}
		return v, nil
	case <-time.After(d):
		return zero, ErrTimeout
	}
}

// Sleep waits for d and returns nil. If ctx is cancelled first, it returns
// ctx.Err() at once.
func Sleep(ctx context.Context, d time.Duration) error {
	select {
	case <-time.After(d):
		return nil
	case <-ctx.Done():
		return ctx.Err()
	}
}

// Ask calls slow in a goroutine and waits for the answer, but not longer than
// ctx allows.
func Ask(ctx context.Context, slow func() string) (string, error) {
	ch := make(chan string, 1) // the goroutine can always deliver and end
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
	for attempt := 1; ; attempt++ {
		err := f()
		if err == nil || attempt >= n {
			return err
		}
		if err := Sleep(ctx, wait); err != nil {
			return err
		}
		wait *= 2
	}
}

// Stage is one step of a pipeline: it receives values from in and sends f(value)
// for each. It closes its output when in is closed or ctx is cancelled, even if
// nobody sends or receives any more.
func Stage[T, R any](ctx context.Context, in <-chan T, f func(T) R) <-chan R {
	out := make(chan R)
	go func() {
		defer close(out)
		for {
			var v T
			var ok bool
			select {
			case v, ok = <-in:
				if !ok {
					return
				}
			case <-ctx.Done():
				return
			}
			select {
			case out <- f(v):
			case <-ctx.Done():
				return
			}
		}
	}()
	return out
}

// ForEach calls f for every job, at most limit calls at the same time. After the
// first error it cancels the context of the running calls and starts no new ones.
// It waits for all calls and returns the first error.
func ForEach[T any](ctx context.Context, jobs []T, limit int, f func(context.Context, T) error) error {
	ctx, cancel := context.WithCancelCause(ctx)
	defer cancel(nil)

	next := make(chan T)
	var wg sync.WaitGroup
	for range limit {
		wg.Go(func() {
			for job := range next {
				if err := f(ctx, job); err != nil {
					cancel(err) // only the first cancel counts
				}
			}
		})
	}
	for _, job := range jobs {
		if ctx.Err() != nil {
			break
		}
		select {
		case next <- job:
		case <-ctx.Done():
		}
	}
	close(next)
	wg.Wait()
	return context.Cause(ctx) // nil if nobody has cancelled
}
