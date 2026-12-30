package i05

import (
	"errors"
	"maps"
	"runtime"
	"sync"
	"sync/atomic"
	"testing"
	"time"
)

// parallel runs f in n goroutines that all start at the same moment.
func parallel(n int, f func(i int)) {
	var wg sync.WaitGroup
	start := make(chan struct{})
	for i := range n {
		wg.Go(func() {
			<-start
			f(i)
		})
	}
	close(start)
	wg.Wait()
}

func TestHits(t *testing.T) {
	var h Hits
	seen := make([]int, 200)
	parallel(200, func(i int) {
		seen[i] = h.Visit("home")
		h.Visit("news")
		h.Snapshot()
	})
	want := map[string]int{"home": 200, "news": 200}
	got := h.Snapshot()
	if !maps.Equal(got, want) {
		t.Fatalf("after 200 visits to each page: got %v, want %v", got, want)
	}
	distinct := map[int]bool{}
	for _, n := range seen {
		distinct[n] = true
	}
	if len(distinct) != 200 || !distinct[1] || !distinct[200] {
		t.Errorf("200 visits returned %d different counts, want every number from 1 to 200", len(distinct))
	}
	got["home"] = 0
	if again := h.Snapshot(); again["home"] != 200 {
		t.Error("changing a snapshot changed the counts inside: return a copy")
	}
}

func TestPeak(t *testing.T) {
	var p Peak
	p.Observe(5)
	p.Observe(3)
	if got := p.Max(); got != 5 {
		t.Fatalf("after 5 and 3: Max() = %d, want 5", got)
	}
	for range 200 {
		var p Peak
		parallel(8, func(i int) { p.Observe(int64(100 - i)) })
		if got := p.Max(); got != 100 {
			t.Fatalf("93 to 100 observed at the same time: Max() = %d, want 100", got)
		}
	}
}

func TestWithdraw(t *testing.T) {
	yes := func() bool { return true }
	a := NewAccount(100)
	if err := a.Withdraw(30, yes); err != nil || a.Balance() != 70 {
		t.Fatalf("100 - 30: error %v, balance %d, want nil, 70", err, a.Balance())
	}
	if err := a.Withdraw(71, yes); !errors.Is(err, ErrFunds) || a.Balance() != 70 {
		t.Errorf("70 - 71: error %v, balance %d, want %v, 70", err, a.Balance(), ErrFunds)
	}
	if err := a.Withdraw(10, func() bool { return false }); err == nil || a.Balance() != 70 {
		t.Errorf("not approved: error %v, balance %d, want an error, 70", err, a.Balance())
	}

	a = NewAccount(100)
	var asking atomic.Int64
	slow := func() bool { // gives the other goroutine the chance to get here too
		asking.Add(1)
		for i := 0; i < 100_000 && asking.Load() < 2; i++ {
			runtime.Gosched()
		}
		return true
	}
	var refused atomic.Int64
	parallel(2, func(int) {
		if errors.Is(a.Withdraw(80, slow), ErrFunds) {
			refused.Add(1)
		}
	})
	if a.Balance() != 20 || refused.Load() != 1 {
		t.Errorf("two times 80 from 100: balance %d, %d refused, want 20 and 1", a.Balance(), refused.Load())
	}
}

func TestLazy(t *testing.T) {
	errDown := errors.New("server is down")
	var calls, running atomic.Int64
	l := NewLazy(func() (string, error) {
		if running.Add(1) > 1 {
			t.Error("load runs twice at the same time")
		}
		defer running.Add(-1)
		if calls.Add(1) < 3 {
			return "half", errDown
		}
		return "ready", nil
	})
	if calls.Load() != 0 {
		t.Error("NewLazy called load, but nobody has asked for the value yet")
	}
	for i := range 2 {
		if v, err := l.Get(); v != "" || !errors.Is(err, errDown) {
			t.Fatalf("call %d: got %q, %v, want \"\", %v", i+1, v, err, errDown)
		}
	}
	parallel(50, func(int) {
		if v, err := l.Get(); v != "ready" || err != nil {
			t.Errorf("after the server came back: got %q, %v, want \"ready\", nil", v, err)
		}
	})
	if calls.Load() != 3 {
		t.Errorf("load was called %d times, want 3: two errors and one success", calls.Load())
	}
}

func TestMove(t *testing.T) {
	a, b := NewBox(1, 1000), NewBox(2, 1000)
	done := make(chan struct{})
	go func() {
		defer close(done)
		parallel(2, func(i int) {
			for range 100_000 {
				if i == 0 {
					Move(a, b, 1)
				} else {
					Move(b, a, 1)
				}
			}
		})
		Move(a, a, 5) // from a box to itself: nothing changes
	}()
	select {
	case <-done:
	case <-time.After(5 * time.Second): // only a broken Move gets here
		t.Fatal("deadlock: each goroutine holds one box and waits for the other")
	}
	if a.Items() != 1000 || b.Items() != 1000 {
		t.Errorf("the boxes have %d and %d items, want 1000 and 1000", a.Items(), b.Items())
	}
}

func TestMemo(t *testing.T) {
	var calls atomic.Int64
	square := Memo(func(n int) int {
		calls.Add(1)
		runtime.Gosched()
		return n * n
	})
	parallel(100, func(i int) {
		n := i % 5
		if got := square(n); got != n*n {
			t.Errorf("square(%d) = %d, want %d", n, got, n*n)
		}
	})
	if calls.Load() != 5 {
		t.Errorf("100 calls with 5 different keys ran f %d times, want 5", calls.Load())
	}

	var both sync.WaitGroup // f("a") waits for f("b") and the other way round
	both.Add(2)
	together := Memo(func(string) bool {
		both.Done()
		arrived := make(chan struct{})
		go func() { both.Wait(); close(arrived) }()
		select {
		case <-arrived:
			return true
		case <-time.After(5 * time.Second): // only a Memo that blocks other keys gets here
			return false
		}
	})
	results := make([]bool, 2)
	parallel(2, func(i int) { results[i] = together([]string{"a", "b"}[i]) })
	if !results[0] || !results[1] {
		t.Error("f doesn't run for two keys at the same time: don't hold the lock while f runs")
	}
}
