// Package a03 holds the solutions for "Advanced concurrency".
package a03

import (
	"bytes"
	"context"
	"errors"
	"sync"
	"time"
)

// Sem is a semaphore: at most cap(s) goroutines hold a place at the same time.
type Sem chan struct{}

// NewSem returns a semaphore with n places.
func NewSem(n int) Sem { return make(Sem, n) }

// Acquire waits for a place. If ctx is cancelled, now or while waiting, it returns ctx.Err()
// and takes no place.
func (s Sem) Acquire(ctx context.Context) error {
	if err := ctx.Err(); err != nil {
		return err // select would choose at random
	}
	select {
	case s <- struct{}{}:
		return nil
	case <-ctx.Done():
		return ctx.Err()
	}
}

// Do runs f while it holds a place. It gives the place back in any case, even if f panics.
func (s Sem) Do(ctx context.Context, f func() error) error {
	if err := s.Acquire(ctx); err != nil {
		return err
	}
	defer func() { <-s }()
	return f()
}

var buffers = sync.Pool{New: func() any { return new(bytes.Buffer) }}

// Badge returns the name between two stars.
func Badge(name string) []byte {
	buf := buffers.Get().(*bytes.Buffer)
	defer buffers.Put(buf)
	buf.Reset()
	buf.WriteString("* ")
	buf.WriteString(name)
	buf.WriteString(" *")
	return bytes.Clone(buf.Bytes())
}

// Bucket is a rate limiter: a bucket with tokens that fills up again as time goes by.
type Bucket struct {
	perSecond float64
	burst     float64

	mu     sync.Mutex // protects the fields below
	tokens float64
	last   time.Time // when tokens was calculated
}

// NewBucket returns a full bucket with room for burst tokens. It gets perSecond tokens per second.
func NewBucket(perSecond float64, burst int) *Bucket {
	return &Bucket{perSecond: perSecond, burst: float64(burst), tokens: float64(burst), last: time.Now()}
}

// Allow takes a token and returns true, or returns false if there isn't a whole one.
func (b *Bucket) Allow() bool {
	b.mu.Lock()
	defer b.mu.Unlock()
	now := time.Now()
	b.tokens = min(b.burst, b.tokens+now.Sub(b.last).Seconds()*b.perSecond)
	b.last = now
	if b.tokens < 1 {
		return false
	}
	b.tokens--
	return true
}

// Errors of Submit.
var (
	ErrBusy   = errors.New("queue is full")
	ErrClosed = errors.New("server is closed")
)

// Server runs jobs with a fixed number of workers and a queue of fixed length.
type Server struct {
	queue chan func()
	wg    sync.WaitGroup

	mu     sync.Mutex // protects closed, and keeps Submit and Close apart
	closed bool
}

// NewServer starts the workers. The queue has room for places jobs that wait.
func NewServer(workers, places int) *Server {
	s := &Server{queue: make(chan func(), places)}
	for range workers {
		s.wg.Go(func() {
			for job := range s.queue {
				job()
			}
		})
	}
	return s
}

// Submit puts the job into the queue and never waits. It returns ErrBusy if the queue is full,
// and ErrClosed after Close.
func (s *Server) Submit(job func()) error {
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.closed {
		return ErrClosed
	}
	select {
	case s.queue <- job:
		return nil
	default:
		return ErrBusy
	}
}

// Close accepts no more jobs and returns when all accepted jobs are done.
// Calling it twice does no harm.
func (s *Server) Close() {
	s.mu.Lock()
	if !s.closed {
		s.closed = true
		close(s.queue)
	}
	s.mu.Unlock()
	s.wg.Wait()
}

// ErrPanic is what the waiting callers get if the function panicked.
var ErrPanic = errors.New("the shared call panicked")

type call[V any] struct {
	done  chan struct{} // closed when value and err are ready
	value V
	err   error
}

// Group lets calls with the same key share one run of a function.
type Group[K comparable, V any] struct {
	mu    sync.Mutex
	calls map[K]*call[V] // only the calls that are running
}

// Do runs f and returns its results. If a call with the same key is running already,
// Do waits for it and returns the same results. Nothing is kept after the call.
// If f panics, the waiting callers get ErrPanic.
func (g *Group[K, V]) Do(key K, f func() (V, error)) (V, error) {
	g.mu.Lock()
	if c, ok := g.calls[key]; ok {
		g.mu.Unlock()
		<-c.done
		return c.value, c.err
	}
	c := &call[V]{done: make(chan struct{}), err: ErrPanic}
	if g.calls == nil {
		g.calls = map[K]*call[V]{}
	}
	g.calls[key] = c
	g.mu.Unlock()

	defer func() {
		g.mu.Lock()
		delete(g.calls, key)
		g.mu.Unlock()
		close(c.done)
	}()
	c.value, c.err = f()
	return c.value, c.err
}
