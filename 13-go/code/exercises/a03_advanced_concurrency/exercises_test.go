package a03

import (
	"context"
	"errors"
	"sync"
	"sync/atomic"
	"testing"
	"testing/synctest"
	"time"
)

func TestSem(t *testing.T) {
	t.Run("at most two at the same time", func(t *testing.T) {
		synctest.Test(t, func(t *testing.T) {
			s := NewSem(2)
			var now, runs, tooMany atomic.Int64
			var wg sync.WaitGroup
			start := time.Now()
			for range 6 {
				wg.Go(func() {
					s.Do(t.Context(), func() error {
						runs.Add(1)
						if now.Add(1) > 2 {
							tooMany.Add(1)
						}
						time.Sleep(time.Second)
						now.Add(-1)
						return nil
					})
				})
			}
			wg.Wait()
			if runs.Load() != 6 {
				t.Errorf("%d of 6 jobs ran", runs.Load())
			}
			if tooMany.Load() > 0 {
				t.Error("more than two jobs ran at the same time")
			}
			if took := time.Since(start); took != 3*time.Second {
				t.Errorf("6 jobs of 1s with 2 places took %v, want 3s", took)
			}
		})
	})
	t.Run("gives up with the context", func(t *testing.T) {
		synctest.Test(t, func(t *testing.T) {
			s := NewSem(1)
			first, cancel := context.WithTimeout(t.Context(), time.Second)
			defer cancel()
			if err := s.Acquire(first); err != nil {
				t.Fatalf("the place is free, but Acquire returns %v", err)
			}
			if err := s.Acquire(first); !errors.Is(err, context.DeadlineExceeded) {
				t.Errorf("no place for a second: got %v, want context.DeadlineExceeded", err)
			}
		})
	})
	t.Run("never starts with a cancelled context", func(t *testing.T) {
		ctx, cancel := context.WithCancel(t.Context())
		cancel()
		for range 100 {
			if err := NewSem(1).Acquire(ctx); !errors.Is(err, context.Canceled) {
				t.Fatalf("got %v, want context.Canceled every time", err)
			}
		}
	})
	t.Run("gives the place back", func(t *testing.T) {
		s := NewSem(1)
		ctx, cancel := context.WithTimeout(t.Context(), time.Second)
		defer cancel()
		errOops := errors.New("oops")
		if err := s.Do(ctx, func() error { return errOops }); err != errOops {
			t.Errorf("Do returns %v, want the error of f", err)
		}
		func() {
			defer func() { recover() }()
			s.Do(ctx, func() error { panic("oops") })
		}()
		ran := false
		s.Do(ctx, func() error { ran = true; return nil })
		if !ran {
			t.Error("after an error and a panic in f, the place is still taken")
		}
	})
}

func TestBadge(t *testing.T) {
	for range 100 {
		ada, grace := Badge("Ada"), Badge("Grace")
		if string(ada) != "* Ada *" || string(grace) != "* Grace *" {
			t.Fatalf("got %q and %q, want %q and %q", ada, grace, "* Ada *", "* Grace *")
		}
	}
}

func TestBucket(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		b := NewBucket(2, 5)
		steps := []struct {
			sleep time.Duration
			want  int
		}{
			{0, 5},                      // the burst
			{250 * time.Millisecond, 0}, // half a token
			{250 * time.Millisecond, 1}, // and the other half
			{2 * time.Second, 4},
			{time.Hour, 5}, // never more than the burst
		}
		for i, s := range steps {
			time.Sleep(s.sleep)
			allowed := 0
			for range 8 {
				if b.Allow() {
					allowed++
				}
			}
			if allowed != s.want {
				t.Errorf("step %d, after %v: %d of 8 allowed, want %d", i, s.sleep, allowed, s.want)
			}
		}
	})
	b := NewBucket(0, 50) // never fills up again
	var allowed atomic.Int64
	var wg sync.WaitGroup
	for range 200 {
		wg.Go(func() {
			if b.Allow() {
				allowed.Add(1)
			}
		})
	}
	wg.Wait()
	if allowed.Load() != 50 {
		t.Errorf("200 goroutines, 50 tokens: %d allowed", allowed.Load())
	}
}

func TestServer(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		s := NewServer(2, 3)
		defer s.Close()
		var done atomic.Int64
		job := func() { time.Sleep(time.Second); done.Add(1) }
		s.Submit(job)
		s.Submit(job)
		synctest.Wait() // both workers have taken a job
		start := time.Now()

		accepted, busy := 0, 0
		for range 5 {
			switch err := s.Submit(job); {
			case err == nil:
				accepted++
			case errors.Is(err, ErrBusy):
				busy++
			default:
				t.Errorf("Submit: unexpected error %v", err)
			}
		}
		if accepted != 3 || busy != 2 {
			t.Errorf("3 places, 5 jobs: %d accepted and %d refused, want 3 and 2", accepted, busy)
		}
		s.Close()
		if done.Load() != 5 {
			t.Errorf("Close returned after %d jobs, want all 5 accepted ones", done.Load())
		}
		if took := time.Since(start); took != 3*time.Second {
			t.Errorf("5 jobs of 1s with 2 workers took %v, want 3s", took)
		}
		if err := s.Submit(job); !errors.Is(err, ErrClosed) {
			t.Errorf("Submit after Close: got %v, want ErrClosed", err)
		}
	})
	s := NewServer(2, 10)
	var wg sync.WaitGroup
	for range 50 {
		wg.Go(func() { s.Submit(func() {}) })
	}
	s.Close() // at the same time as Submit: must not panic
	wg.Wait()
}

func TestGroup(t *testing.T) {
	t.Run("one run for all", func(t *testing.T) {
		synctest.Test(t, func(t *testing.T) {
			var g Group[string, int]
			var runs, sum atomic.Int64
			load := func() (int, error) { runs.Add(1); time.Sleep(time.Second); return 7, nil }
			var wg sync.WaitGroup
			for i := range 100 {
				wg.Go(func() {
					v, _ := g.Do([]string{"a", "b"}[i%2], load)
					sum.Add(int64(v))
				})
			}
			wg.Wait()
			if runs.Load() != 2 || sum.Load() != 700 {
				t.Errorf("100 callers, 2 keys: %d runs, sum %d, want 2 and 700", runs.Load(), sum.Load())
			}
			g.Do("a", load)
			if runs.Load() != 3 {
				t.Errorf("a later call must run again: %d runs, want 3", runs.Load())
			}
		})
	})
	t.Run("keys don't wait for each other", func(t *testing.T) {
		synctest.Test(t, func(t *testing.T) {
			var g Group[int, int]
			var wg sync.WaitGroup
			start := time.Now()
			for i := range 10 {
				wg.Go(func() { g.Do(i, func() (int, error) { time.Sleep(time.Second); return i, nil }) })
			}
			wg.Wait()
			if took := time.Since(start); took != time.Second {
				t.Errorf("10 keys of 1s each took %v, want 1s", took)
			}
		})
	})
	t.Run("errors and panics", func(t *testing.T) {
		errOops := errors.New("oops")
		tests := []struct {
			name string
			f    func() (int, error)
			want error
		}{
			{"error", func() (int, error) { time.Sleep(time.Second); return 0, errOops }, errOops},
			{"panic", func() (int, error) { time.Sleep(time.Second); panic("oops") }, ErrPanic},
		}
		for _, tc := range tests {
			synctest.Test(t, func(t *testing.T) {
				var g Group[string, int]
				var err error
				var wg sync.WaitGroup
				wg.Go(func() {
					defer func() { recover() }()
					g.Do("k", tc.f)
				})
				synctest.Wait() // the first call is running
				wg.Go(func() {
					defer func() { recover() }()
					_, err = g.Do("k", tc.f)
				})
				wg.Wait()
				if err != tc.want {
					t.Errorf("%s: the second caller gets %v, want %v", tc.name, err, tc.want)
				}
			})
		}
	})
}
