// Package a03 holds the exercises for "Advanced concurrency".
// Replace each TODO with your solution, then run
//
//	go test -race ./exercises/a03...
package a03

import (
	"bytes"
	"context"
	"errors"
	"sync"
)

// Sem is a semaphore: at most cap(s) goroutines hold a place at the same time.
type Sem chan struct{}

// NewSem returns a semaphore with n places.
func NewSem(n int) Sem {
	return nil // TODO: exercise 1
}

// Acquire waits for a place. If ctx is cancelled, now or while waiting, it returns ctx.Err()
// and takes no place.
func (s Sem) Acquire(ctx context.Context) error {
	return nil // TODO: exercise 1
}

// Do runs f while it holds a place. It gives the place back in any case, even if f panics.
func (s Sem) Do(ctx context.Context, f func() error) error {
	return nil // TODO: exercise 1
}

var buffers = sync.Pool{New: func() any { return new(bytes.Buffer) }}

// Badge returns the name between two stars. This code has two bugs.
func Badge(name string) []byte { // TODO: exercise 2, find both and repair them
	buf := buffers.Get().(*bytes.Buffer)
	defer buffers.Put(buf)
	buf.WriteString("* ")
	buf.WriteString(name)
	buf.WriteString(" *")
	return buf.Bytes()
}

// Bucket is a rate limiter: a bucket with tokens that fills up again as time goes by.
type Bucket struct {
	// TODO: exercise 3
}

// NewBucket returns a full bucket with room for burst tokens. It gets perSecond tokens per second.
func NewBucket(perSecond float64, burst int) *Bucket {
	return &Bucket{} // TODO: exercise 3
}

// Allow takes a token and returns true, or returns false if there isn't a whole one.
func (b *Bucket) Allow() bool {
	return false // TODO: exercise 3
}

// Errors of Submit.
var (
	ErrBusy   = errors.New("queue is full")
	ErrClosed = errors.New("server is closed")
)

// Server runs jobs with a fixed number of workers and a queue of fixed length.
type Server struct {
	// TODO: exercise 4
}

// NewServer starts the workers. The queue has room for places jobs that wait.
func NewServer(workers, places int) *Server {
	return &Server{} // TODO: exercise 4
}

// Submit puts the job into the queue and never waits. It returns ErrBusy if the queue is full,
// and ErrClosed after Close.
func (s *Server) Submit(job func()) error {
	return nil // TODO: exercise 4
}

// Close accepts no more jobs and returns when all accepted jobs are done.
// Calling it twice does no harm.
func (s *Server) Close() {
	// TODO: exercise 4
}

// ErrPanic is what the waiting callers get if the function panicked.
var ErrPanic = errors.New("the shared call panicked")

// Group lets calls with the same key share one run of a function.
type Group[K comparable, V any] struct {
	// TODO: exercise 5
}

// Do runs f and returns its results. If a call with the same key is running already,
// Do waits for it and returns the same results. Nothing is kept after the call.
// If f panics, the waiting callers get ErrPanic.
func (g *Group[K, V]) Do(key K, f func() (V, error)) (V, error) {
	var zero V
	return zero, nil // TODO: exercise 5
}
