// Advanced concurrency: a runnable tour of the lesson.
//
//	go run ./examples/a03...
//	go test -v ./examples/a03...
//	go test -run '^$' -bench . ./examples/a03...
package main

import (
	"bytes"
	"context"
	"errors"
	"fmt"
	"io"
	"runtime/pprof"
	"sync"
	"sync/atomic"
	"testing"
	"time"

	"golang.org/x/sync/semaphore"
	"golang.org/x/sync/singleflight"
	"golang.org/x/time/rate"
)

func main() {
	channelSemaphore()
	weightedSemaphore()
	oneFlight()
	rateLimit()
	loadShedding()
	syncMap()
	syncPool()
	leaks()
}

// Meter remembers how much was in use at the same time.
type Meter struct {
	mu        sync.Mutex
	now, peak int
}

// Add changes the current value by n, which may be negative.
func (m *Meter) Add(n int) {
	m.mu.Lock()
	defer m.mu.Unlock()
	m.now += n
	m.peak = max(m.peak, m.now)
}

func channelSemaphore() {
	fmt.Println("== 1. a semaphore from a channel ==")
	var running Meter
	sem := make(chan struct{}, 3) // three places
	var wg sync.WaitGroup
	for range 12 {
		wg.Go(func() {
			sem <- struct{}{}        // take a place, or wait for one
			defer func() { <-sem }() // give it back
			running.Add(1)
			time.Sleep(5 * time.Millisecond) // the work
			running.Add(-1)
		})
	}
	wg.Wait()
	fmt.Println("at the same time:", running.peak)
}

func weightedSemaphore() {
	fmt.Println("\n== 2. places of different size ==")
	ctx := context.Background()
	memory := semaphore.NewWeighted(100) // 100 MB for everybody together
	var used Meter
	var wg sync.WaitGroup
	for _, mb := range []int{40, 70, 30, 60, 20, 50} {
		wg.Go(func() {
			if err := memory.Acquire(ctx, int64(mb)); err != nil {
				return // ctx was cancelled while waiting
			}
			defer memory.Release(int64(mb))
			used.Add(mb)
			time.Sleep(5 * time.Millisecond)
			used.Add(-mb)
		})
	}
	wg.Wait()
	fmt.Println("never more than 100 MB:", used.peak <= 100)

	fmt.Println("room for 80:", memory.TryAcquire(80), "and for 30 more:", memory.TryAcquire(30))
	short, cancel := context.WithTimeout(ctx, 10*time.Millisecond)
	defer cancel()
	fmt.Println("waiting for 30:", memory.Acquire(short, 30))
}

// Prices loads prices from a slow source. Calls for the same name at the same time share one load.
type Prices struct {
	flight singleflight.Group
	loads  atomic.Int64
}

// Get returns the price of the product.
func (p *Prices) Get(name string) (int, error) {
	v, err, _ := p.flight.Do(name, func() (any, error) {
		p.loads.Add(1)
		time.Sleep(100 * time.Millisecond) // the slow source
		return 100 * len(name), nil
	})
	if err != nil {
		return 0, err
	}
	return v.(int), nil
}

func oneFlight() {
	fmt.Println("\n== 3. singleflight ==")
	var p Prices
	var sum atomic.Int64
	var wg sync.WaitGroup
	for range 500 {
		wg.Go(func() {
			price, _ := p.Get("coffee")
			sum.Add(int64(price))
		})
	}
	wg.Wait()
	fmt.Println("500 callers, loads:", p.loads.Load(), "sum:", sum.Load())
	p.Get("coffee") // nobody is loading any more, so this loads again
	fmt.Println("one more call, loads:", p.loads.Load())
}

func rateLimit() {
	fmt.Println("\n== 4. a token bucket ==")
	limiter := rate.NewLimiter(2, 5) // 2 per second, up to 5 at once
	start := time.Date(2026, 12, 31, 12, 0, 0, 0, time.UTC)
	for _, after := range []time.Duration{0, time.Second, 1200 * time.Millisecond, 10 * time.Second} {
		allowed := 0
		for range 7 {
			if limiter.AllowN(start.Add(after), 1) {
				allowed++
			}
		}
		fmt.Printf("after %4v: %d of 7 allowed\n", after, allowed)
	}
}

// ErrBusy means: the queue is full, try again later.
var ErrBusy = errors.New("busy")

// Worker does one job after the other and keeps a short queue.
type Worker struct{ queue chan func() }

// NewWorker starts a worker whose queue has the given number of places.
func NewWorker(places int) *Worker {
	w := &Worker{queue: make(chan func(), places)}
	go func() {
		for job := range w.queue {
			job()
		}
	}()
	return w
}

// Submit puts the job into the queue. It never waits: if the queue is full, it returns ErrBusy.
func (w *Worker) Submit(job func()) error {
	select {
	case w.queue <- job:
		return nil
	default:
		return ErrBusy
	}
}

func loadShedding() {
	fmt.Println("\n== 5. saying no in time ==")
	w := NewWorker(3)
	started, gate := make(chan struct{}), make(chan struct{})
	w.Submit(func() { close(started); <-gate }) // a long job
	<-started
	var wg sync.WaitGroup
	for i := range 5 {
		wg.Add(1)
		if err := w.Submit(wg.Done); err != nil {
			wg.Done()
			fmt.Println("job", i, "refused:", err)
			continue
		}
		fmt.Println("job", i, "accepted")
	}
	close(gate)
	wg.Wait()
	close(w.queue)
}

func syncMap() {
	fmt.Println("\n== 6. sync.Map ==")
	var seen sync.Map // the zero value is ready
	var first atomic.Int64
	var wg sync.WaitGroup
	for i := range 100 {
		wg.Go(func() {
			if _, loaded := seen.LoadOrStore(i%10, true); !loaded {
				first.Add(1) // only one goroutine per key gets here
			}
		})
	}
	wg.Wait()
	n := 0
	for range seen.Range { // since Go 1.23 you can range over it
		n++
	}
	fmt.Println("new keys:", first.Load(), "in the map:", n)
}

var buffers = sync.Pool{New: func() any { return new(bytes.Buffer) }}

// render writes a line for every name to w, with a buffer from the pool.
func render(w io.Writer, names []string) error {
	buf := buffers.Get().(*bytes.Buffer)
	defer buffers.Put(buf)
	buf.Reset() // it still holds the text of the last user
	for _, name := range names {
		buf.WriteString("hello ")
		buf.WriteString(name)
		buf.WriteByte('\n')
	}
	_, err := w.Write(buf.Bytes()) // everything is written before Put
	return err
}

// renderNew does the same with a new buffer each time.
func renderNew(w io.Writer, names []string) error {
	buf := new(bytes.Buffer)
	for _, name := range names {
		buf.WriteString("hello ")
		buf.WriteString(name)
		buf.WriteByte('\n')
	}
	_, err := w.Write(buf.Bytes())
	return err
}

func syncPool() {
	fmt.Println("\n== 7. sync.Pool ==")
	names := make([]string, 200)
	for i := range names {
		names[i] = "gopher"
	}
	fmt.Println("allocations, new buffer:", testing.AllocsPerRun(100, func() { renderNew(io.Discard, names) }))
	fmt.Println("allocations, with pool: ", testing.AllocsPerRun(100, func() { render(io.Discard, names) }))
}

var errNoStock = errors.New("not in stock")

// order takes a place and forgets to give it back when something goes wrong.
func order(places chan struct{}, inStock bool) error {
	places <- struct{}{}
	if !inStock {
		return errNoStock // the place is gone forever
	}
	<-places
	return nil
}

var global = make(chan struct{}, 2)

// leaked asks the runtime for goroutines that can never go on (since Go 1.27).
func leaked() int {
	p := pprof.Lookup("goroutineleak")
	p.WriteTo(io.Discard, 0)
	return p.Count()
}

func leaks() {
	fmt.Println("\n== 8. a place that nobody gives back ==")
	local := make(chan struct{}, 2)
	order(local, false)
	order(local, false) // now both places are lost
	for range 5 {
		go order(local, true)
	}
	time.Sleep(20 * time.Millisecond)
	fmt.Println("leaked, semaphore in a local variable:", leaked())

	order(global, false)
	order(global, false)
	for range 5 {
		go order(global, true)
	}
	time.Sleep(20 * time.Millisecond)
	fmt.Println("leaked, five more at a global one:    ", leaked())
}
