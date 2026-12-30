package i04

import (
	"context"
	"errors"
	"slices"
	"sync/atomic"
	"testing"
	"testing/synctest"
	"time"
)

// inBubble runs f in a synctest bubble with a fake clock: when all goroutines
// wait, the clock jumps to the next event. If all of them wait forever, or if one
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

func TestReceive(t *testing.T) {
	inBubble(t, func(t *testing.T) {
		ch := make(chan int)
		go func() {
			time.Sleep(2 * time.Second)
			ch <- 7
			close(ch)
		}()
		start := time.Now()
		if v, err := Receive(ch, time.Second); v != 0 || !errors.Is(err, ErrTimeout) {
			t.Errorf("after 1s: got %d, %v, want 0, %v", v, err, ErrTimeout)
		}
		if d := time.Since(start); d != time.Second {
			t.Errorf("the timeout came after %v, want 1s", d)
		}
		if v, err := Receive(ch, time.Minute); v != 7 || err != nil {
			t.Errorf("with more time: got %d, %v, want 7, nil", v, err)
		}
		if v, err := Receive(ch, time.Minute); v != 0 || !errors.Is(err, ErrClosed) {
			t.Errorf("closed channel: got %d, %v, want 0, %v", v, err, ErrClosed)
		}
	})
}

func TestSleep(t *testing.T) {
	inBubble(t, func(t *testing.T) {
		start := time.Now()
		if err := Sleep(t.Context(), time.Hour); err != nil || time.Since(start) != time.Hour {
			t.Errorf("Sleep(1h) returned %v after %v, want nil after 1h", err, time.Since(start))
		}
		ctx, cancel := context.WithTimeout(t.Context(), time.Second)
		defer cancel()
		start = time.Now()
		if err := Sleep(ctx, time.Hour); !errors.Is(err, context.DeadlineExceeded) || time.Since(start) != time.Second {
			t.Errorf("with a deadline of 1s: Sleep(1h) returned %v after %v, want %v after 1s", err, time.Since(start), context.DeadlineExceeded)
		}
	})
}

func TestAsk(t *testing.T) {
	inBubble(t, func(t *testing.T) {
		slow := func() string { time.Sleep(10 * time.Second); return "42" }
		if text, err := Ask(t.Context(), slow); text != "42" || err != nil {
			t.Errorf("without a deadline: got %q, %v, want \"42\", nil", text, err)
		}
		ctx, cancel := context.WithTimeout(t.Context(), time.Second)
		defer cancel()
		if text, err := Ask(ctx, slow); text != "" || !errors.Is(err, context.DeadlineExceeded) {
			t.Errorf("with a deadline of 1s: got %q, %v, want \"\", %v", text, err, context.DeadlineExceeded)
		}
		time.Sleep(time.Minute) // enough for every goroutine to end, if it can
	})
}

func TestRetry(t *testing.T) {
	errBusy := errors.New("busy")
	inBubble(t, func(t *testing.T) {
		calls := 0
		failing := func(times int) func() error {
			calls = 0
			return func() error {
				calls++
				if calls <= times {
					return errBusy
				}
				return nil
			}
		}
		start := time.Now()
		err := Retry(t.Context(), 5, 100*time.Millisecond, failing(3))
		if d := time.Since(start); err != nil || calls != 4 || d != 700*time.Millisecond {
			t.Errorf("3 failures: got %v after %d calls and %v, want nil after 4 calls and 700ms", err, calls, d)
		}
		start = time.Now()
		err = Retry(t.Context(), 3, 100*time.Millisecond, failing(99))
		if d := time.Since(start); !errors.Is(err, errBusy) || calls != 3 || d != 300*time.Millisecond {
			t.Errorf("always failing: got %v after %d calls and %v, want %v after 3 calls and 300ms", err, calls, d, errBusy)
		}
		ctx, cancel := context.WithTimeout(t.Context(), time.Second)
		defer cancel()
		start = time.Now()
		err = Retry(ctx, 5, time.Hour, failing(99))
		if d := time.Since(start); !errors.Is(err, context.DeadlineExceeded) || d != time.Second {
			t.Errorf("deadline of 1s: got %v after %v, want %v after 1s", err, d, context.DeadlineExceeded)
		}
	})
}

func TestStage(t *testing.T) {
	double := func(n int) int { return 2 * n }
	inBubble(t, func(t *testing.T) {
		in := make(chan int)
		go func() {
			defer close(in)
			for i := range 3 {
				in <- i + 1
			}
		}()
		var got []int
		for v := range Stage(t.Context(), in, double) {
			got = append(got, v)
		}
		if want := []int{2, 4, 6}; !slices.Equal(got, want) {
			t.Errorf("got %v, want %v", got, want)
		}
	})
	inBubble(t, func(t *testing.T) {
		ctx, cancel := context.WithCancel(t.Context())
		full := make(chan int, 1)
		full <- 1
		Stage(ctx, full, double)           // has a value, but nobody receives it
		Stage(ctx, make(chan int), double) // nobody sends
		synctest.Wait()                    // both stages are waiting now
		cancel()                           // both must end, or the bubble reports them
	})
}

func TestForEach(t *testing.T) {
	jobs := []int{1, 2, 3, 4, 5, 6}
	inBubble(t, func(t *testing.T) {
		var done atomic.Int64
		start := time.Now()
		err := ForEach(t.Context(), jobs, 2, func(context.Context, int) error {
			time.Sleep(time.Second)
			done.Add(1)
			return nil
		})
		if err != nil || done.Load() != 6 {
			t.Errorf("without an error: got %v and %d finished jobs, want nil and 6", err, done.Load())
		}
		if d := time.Since(start); d != 3*time.Second {
			t.Errorf("6 jobs of 1s with limit 2 took %v, want 3s", d)
		}
	})
	inBubble(t, func(t *testing.T) {
		errBroken := errors.New("job 2 is broken")
		var started atomic.Int64
		start := time.Now()
		err := ForEach(t.Context(), jobs, 2, func(ctx context.Context, job int) error {
			started.Add(1)
			if job == 2 {
				time.Sleep(time.Second)
				return errBroken
			}
			select {
			case <-time.After(time.Hour):
				return nil
			case <-ctx.Done():
				return ctx.Err()
			}
		})
		if !errors.Is(err, errBroken) {
			t.Errorf("got the error %v, want %v", err, errBroken)
		}
		if n, d := started.Load(), time.Since(start); n != 2 || d != time.Second {
			t.Errorf("job 2 fails after 1s: %d jobs started, returned after %v, want 2 jobs and 1s", n, d)
		}
	})
}
