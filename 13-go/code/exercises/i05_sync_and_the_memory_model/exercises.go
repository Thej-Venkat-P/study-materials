// Package i05 holds the exercises for "Sync and the memory model".
// Fill in the functions, then run
//
//	go test -race ./exercises/i05...
//
// Without a C compiler, leave out -race.
package i05

import (
	"errors"
	"sync"
	"sync/atomic"
)

// Hits counts visits per page. Its zero value is ready to use, and all methods
// may be called from many goroutines.
type Hits struct {
	// TODO: exercise 1, add the fields
}

// Visit adds 1 to the count of the page and returns the new count.
func (h *Hits) Visit(page string) int {
	return 0 // TODO: exercise 1
}

// Snapshot returns the counts at this moment. The caller may change the result.
func (h *Hits) Snapshot() map[string]int {
	return nil // TODO: exercise 1
}

// Peak remembers the largest value that was observed. Its zero value holds 0.
// Solve it without a mutex.
type Peak struct {
	max atomic.Int64
}

// Observe stores n if it's larger than all values before.
func (p *Peak) Observe(n int64) {
	// TODO: exercise 2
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
// The race detector finds nothing here, and there's a bug all the same.
func (a *Account) Withdraw(n int, approve func() bool) error { // TODO: exercise 3, repair it
	if a.Balance() < n {
		return ErrFunds
	}
	if !approve() { // may take long: it asks another system
		return errors.New("not approved")
	}
	a.mu.Lock()
	defer a.mu.Unlock()
	a.balance -= n
	return nil
}

// Lazy computes a value when it's needed for the first time.
type Lazy[T any] struct {
	// TODO: exercise 4, add the fields
}

// NewLazy returns a Lazy that gets its value from load.
func NewLazy[T any](load func() (T, error)) *Lazy[T] {
	return &Lazy[T]{} // TODO: exercise 4
}

// Get returns the value. It calls load until load succeeds for the first time,
// never twice at the same time, and never again after that.
func (l *Lazy[T]) Get() (T, error) {
	var zero T
	return zero, nil // TODO: exercise 4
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

// Move moves n items from one box to the other. It can get stuck.
func Move(from, to *Box, n int) { // TODO: exercise 5, find out how and repair it
	from.mu.Lock()
	defer from.mu.Unlock()
	to.mu.Lock()
	defer to.mu.Unlock()
	from.items -= n
	to.items += n
}

// Memo returns a version of f for many goroutines. f runs once per key, even if
// many goroutines ask for the same key at the same time. For different keys, f
// can run at the same time.
func Memo[K comparable, V any](f func(K) V) func(K) V {
	return f // TODO: exercise 6
}
