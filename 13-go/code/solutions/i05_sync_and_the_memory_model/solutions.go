// Package i05 holds the reference solutions for "Sync and the memory model".
package i05

import (
	"errors"
	"maps"
	"sync"
	"sync/atomic"
)

// Hits counts visits per page. Its zero value is ready to use, and all methods
// may be called from many goroutines.
type Hits struct {
	mu     sync.Mutex // protects counts
	counts map[string]int
}

// Visit adds 1 to the count of the page and returns the new count.
func (h *Hits) Visit(page string) int {
	h.mu.Lock()
	defer h.mu.Unlock()
	if h.counts == nil {
		h.counts = map[string]int{}
	}
	h.counts[page]++
	return h.counts[page]
}

// Snapshot returns the counts at this moment. The caller may change the result.
func (h *Hits) Snapshot() map[string]int {
	h.mu.Lock()
	defer h.mu.Unlock()
	return maps.Clone(h.counts)
}

// Peak remembers the largest value that was observed. Its zero value holds 0.
// Solve it without a mutex.
type Peak struct {
	max atomic.Int64
}

// Observe stores n if it's larger than all values before.
func (p *Peak) Observe(n int64) {
	for {
		old := p.max.Load()
		if n <= old || p.max.CompareAndSwap(old, n) {
			return
		}
	}
}

// Max returns the largest value so far.
func (p *Peak) Max() int64 {
	return p.max.Load()
}

// ErrFunds says that there isn't enough money.
var ErrFunds = errors.New("not enough money")

// Account holds money.
type Account struct {
	mu      sync.Mutex
	balance int
}

// NewAccount returns an account with the balance.
func NewAccount(balance int) *Account { return &Account{balance: balance} }

// Balance returns the money in the account.
func (a *Account) Balance() int {
	a.mu.Lock()
	defer a.mu.Unlock()
	return a.balance
}

// Withdraw takes n out if approve says yes. The balance must never be negative.
func (a *Account) Withdraw(n int, approve func() bool) error {
	if a.Balance() < n { // only saves a useless question
		return ErrFunds
	}
	if !approve() { // may take long: it asks another system
		return errors.New("not approved")
	}
	a.mu.Lock()
	defer a.mu.Unlock()
	if a.balance < n { // this check counts
		return ErrFunds
	}
	a.balance -= n
	return nil
}

// Lazy computes a value when it's needed for the first time.
type Lazy[T any] struct {
	load  func() (T, error)
	mu    sync.Mutex // protects done and value
	done  bool
	value T
}

// NewLazy returns a Lazy that gets its value from load.
func NewLazy[T any](load func() (T, error)) *Lazy[T] {
	return &Lazy[T]{load: load}
}

// Get returns the value. It calls load until load succeeds for the first time,
// never twice at the same time, and never again after that.
func (l *Lazy[T]) Get() (T, error) {
	l.mu.Lock()
	defer l.mu.Unlock()
	if !l.done {
		value, err := l.load()
		if err != nil {
			var zero T
			return zero, err
		}
		l.value, l.done = value, true
	}
	return l.value, nil
}

// Box holds some items.
type Box struct {
	ID    int // different for every box
	mu    sync.Mutex
	items int
}

// NewBox returns a box with some items.
func NewBox(id, items int) *Box { return &Box{ID: id, items: items} }

// Items returns the number of items.
func (b *Box) Items() int {
	b.mu.Lock()
	defer b.mu.Unlock()
	return b.items
}

// Move moves n items from one box to the other.
func Move(from, to *Box, n int) {
	if from == to {
		return
	}
	first, second := from, to
	if second.ID < first.ID {
		first, second = second, first
	}
	first.mu.Lock() // always the smaller ID first
	defer first.mu.Unlock()
	second.mu.Lock()
	defer second.mu.Unlock()
	from.items -= n
	to.items += n
}

// Memo returns a version of f for many goroutines. f runs once per key, even if
// many goroutines ask for the same key at the same time. For different keys, f
// can run at the same time.
func Memo[K comparable, V any](f func(K) V) func(K) V {
	var mu sync.Mutex // protects known, but isn't held while f runs
	known := map[K]func() V{}
	return func(k K) V {
		mu.Lock()
		get, ok := known[k]
		if !ok {
			get = sync.OnceValue(func() V { return f(k) })
			known[k] = get
		}
		mu.Unlock()
		return get()
	}
}
