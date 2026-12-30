// Sync and the memory model: a runnable tour of the lesson.
//
//	go run ./examples/i05...
//
// The program with the data race is in the folder racy.
package main

import (
	"errors"
	"fmt"
	"maps"
	"slices"
	"sync"
	"sync/atomic"
	"time"
)

func main() {
	withMutex()
	withRWMutex()
	once()
	atomics()
	handOver()
	owner()
	safeMemo()
}

// parallel runs f in n goroutines and waits for all of them.
func parallel(n int, f func(i int)) {
	var wg sync.WaitGroup
	for i := range n {
		wg.Go(func() { f(i) })
	}
	wg.Wait()
}

// Counter counts names. Its zero value is ready to use.
type Counter struct {
	mu     sync.Mutex // protects counts
	counts map[string]int
}

// Add adds 1 to the count of the name.
func (c *Counter) Add(name string) {
	c.mu.Lock()
	defer c.mu.Unlock()
	if c.counts == nil {
		c.counts = map[string]int{}
	}
	c.counts[name]++
}

// All returns a copy, so that no caller holds the map itself.
func (c *Counter) All() map[string]int {
	c.mu.Lock()
	defer c.mu.Unlock()
	return maps.Clone(c.counts)
}

func withMutex() {
	fmt.Println("== 2. a mutex ==")
	var c Counter
	parallel(1000, func(i int) {
		c.Add("all")
		if i%2 == 0 {
			c.Add("even")
		}
	})
	fmt.Println(c.All())
}

// Prices is read often and changed rarely.
type Prices struct {
	mu sync.RWMutex
	m  map[string]int
}

// Get takes the read lock. Many readers may hold it at the same time.
func (p *Prices) Get(name string) (int, bool) {
	p.mu.RLock()
	defer p.mu.RUnlock()
	v, ok := p.m[name]
	return v, ok
}

// Set takes the write lock. Nobody else holds any lock at that time.
func (p *Prices) Set(name string, price int) {
	p.mu.Lock()
	defer p.mu.Unlock()
	if p.m == nil {
		p.m = map[string]int{}
	}
	p.m[name] = price
}

func withRWMutex() {
	fmt.Println("\n== 3. a lock for readers and writers ==")
	var p Prices
	p.Set("tea", 3)
	found := make([]bool, 100)
	parallel(100, func(i int) { _, found[i] = p.Get("tea") })
	fmt.Println(!slices.Contains(found, false))
}

func once() {
	fmt.Println("\n== 4. only once ==")
	loads := 0
	config := sync.OnceValue(func() string {
		loads++ // safe: only one goroutine ever gets here
		return "debug=true"
	})
	answers := make([]string, 50)
	parallel(50, func(i int) { answers[i] = config() })
	fmt.Println(answers[0], answers[49], "loads:", loads)
}

// Settings is never changed after it was created.
type Settings struct {
	Limit int
	Hosts []string
}

func atomics() {
	fmt.Println("\n== 5. atomics ==")
	var hits atomic.Int64
	parallel(1000, func(int) { hits.Add(1) })
	fmt.Println(hits.Load())

	var current atomic.Pointer[Settings]
	current.Store(&Settings{Limit: 10})
	old := current.Load()
	current.Store(&Settings{Limit: 20, Hosts: []string{"a"}}) // replace all at once
	fmt.Println(old.Limit, current.Load().Limit)
}

func handOver() {
	fmt.Println("\n== 6. happens before ==")
	var text string
	ready := make(chan struct{})
	go func() {
		text = "hello" // 1. write
		close(ready)   // 2. signal
	}()
	<-ready // 3. wait for the signal
	fmt.Println(text)
}

// Bank owns its balances in one goroutine. Nobody else can touch them.
type Bank struct {
	requests chan request
}

type request struct {
	name   string
	amount int
	reply  chan error
}

var errNoMoney = errors.New("not enough money")

// NewBank starts the goroutine that owns the map. Close ends it.
func NewBank() *Bank {
	b := &Bank{requests: make(chan request)}
	go func() {
		balances := map[string]int{} // a local variable: no lock needed
		for r := range b.requests {
			if balances[r.name]+r.amount < 0 {
				r.reply <- errNoMoney
				continue
			}
			balances[r.name] += r.amount
			r.reply <- nil
		}
	}()
	return b
}

// Change adds amount to the balance. A negative amount takes money out.
func (b *Bank) Change(name string, amount int) error {
	reply := make(chan error, 1)
	b.requests <- request{name, amount, reply}
	return <-reply
}

// Close ends the goroutine of the bank.
func (b *Bank) Close() { close(b.requests) }

func owner() {
	fmt.Println("\n== 7. one goroutine owns the data ==")
	b := NewBank()
	defer b.Close()
	fmt.Println(b.Change("Ada", 100))
	var refused atomic.Int64
	parallel(5, func(int) {
		if b.Change("Ada", -30) != nil {
			refused.Add(1)
		}
	})
	fmt.Println("refused:", refused.Load())
}

// Memo is the Memo of lesson 02, safe for many goroutines. The lock is held
// while f runs, so f is never called twice for one key.
func Memo[K comparable, V any](f func(K) V) func(K) V {
	var mu sync.Mutex
	known := map[K]V{}
	return func(k K) V {
		mu.Lock()
		defer mu.Unlock()
		if v, ok := known[k]; ok {
			return v
		}
		v := f(k)
		known[k] = v
		return v
	}
}

func safeMemo() {
	fmt.Println("\n== 8. Memo with a lock ==")
	calls := 0
	length := Memo(func(s string) int {
		calls++
		time.Sleep(time.Millisecond) // pretend that this is slow
		return len(s)
	})
	words := []string{"go", "rust", "go", "python", "rust", "go"}
	sizes := make([]int, len(words))
	parallel(len(words), func(i int) { sizes[i] = length(words[i]) })
	fmt.Println(sizes, "calls:", calls)
}
