package main

import (
	"context"
	"errors"
	"sync"
	"testing"
	"testing/synctest"
	"time"

	"golang.org/x/time/rate"
)

func TestTenRequestsAtTwoPerSecond(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		limiter := rate.NewLimiter(2, 1) // two per second, no burst
		start := time.Now()
		for range 10 {
			if err := limiter.Wait(t.Context()); err != nil {
				t.Fatal(err)
			}
		}
		if got, want := time.Since(start), 4500*time.Millisecond; got != want {
			t.Errorf("ten requests took %v, want %v", got, want)
		}
	})
}

func TestWaitGivesUpEarly(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		limiter := rate.NewLimiter(rate.Every(time.Minute), 1)
		limiter.Allow() // the only token
		ctx, cancel := context.WithTimeout(t.Context(), 5*time.Second)
		defer cancel()
		start := time.Now()
		if err := limiter.Wait(ctx); err == nil {
			t.Error("want an error: the next token comes after a minute")
		}
		if waited := time.Since(start); waited != 0 {
			t.Errorf("waited %v, although it was clear that there's not enough time", waited)
		}
	})
}

func TestOneLoadForAll(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		var p Prices
		var wg sync.WaitGroup
		for range 1000 {
			wg.Go(func() { p.Get("tea") })
		}
		wg.Wait()
		if n := p.loads.Load(); n != 1 {
			t.Errorf("%d loads for 1000 callers at the same time, want 1", n)
		}
	})
}

func TestWorkerRefuses(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		w := NewWorker(1)
		defer close(w.queue)
		gate := make(chan struct{})
		defer close(gate)
		longJob := func() { <-gate }
		w.Submit(longJob)
		synctest.Wait() // the worker has taken the job
		if err := w.Submit(longJob); err != nil {
			t.Errorf("one place is free: %v", err)
		}
		if err := w.Submit(longJob); !errors.Is(err, ErrBusy) {
			t.Errorf("the queue is full: got %v, want ErrBusy", err)
		}
	})
}
