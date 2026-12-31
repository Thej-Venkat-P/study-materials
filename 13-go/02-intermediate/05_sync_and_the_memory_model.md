# Sync and the memory model — share data without losing it

**13 · Go › Intermediate · Lesson 05** · ~80 min · Level: Core · Prerequisites: [Goroutines and channels](03_goroutines_and_channels.md), [Select, context and concurrency patterns](04_select_context_and_concurrency_patterns.md), [Synchronisation in operating systems](../../02-core-cs/02-operating-systems/05_synchronization.md), [Rust threads and channels](../../09-rust/03-advanced/01_concurrency_threads_and_channels.md) · updated: 2026-12-31

> **Run the example** (from `13-go/code`): `go run ./examples/i05...`
> **Check your exercises:** `go test -race ./exercises/i05...`, one exercise only: `go test -race ./exercises/i05... -run TestPeak` · solutions in `code/solutions/i05_sync_and_the_memory_model/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Recognise a data race, and read the report of the race detector.
- Protect data with `Mutex` and `RWMutex`, and avoid the usual traps (copies, double locking, lock order).
- Do something exactly once with `sync.Once` and `sync.OnceValue`.
- Use atomics for counters and for swapping a whole configuration.
- Explain "happens before" in plain words, and why "it worked in the test" proves nothing.
- Choose between a channel and a mutex.
- Say what Rust checks at compile time and Go doesn't.

## Big picture

In the last two lessons goroutines passed values to each other. This one is about the other case: several goroutines use **the same variable**.

Imagine two people who update one number on a whiteboard. Each reads "41", goes to their desk, calculates 42, comes back and writes it. Two updates, and the board says 42 instead of 43, because somebody came in between the reading and the writing. A mutex is a key to the room with the whiteboard: only one person can be inside.

| | Python | Rust | Go |
|---|---|---|---|
| Can two threads write one variable at the same time? | the GIL hides most cases, but `x += 1` can lose updates too | no, it doesn't compile | yes |
| Who finds the mistake? | nobody | the compiler, always | the race detector, **if** the faulty lines run while it's switched on |

## 1. A data race, caught

Two goroutines add 1 to the same variable, 100,000 times each. The program is in the folder `racy` of the example, behind a build tag:

```go
count := 0
var wg sync.WaitGroup
for range 2 {
	wg.Go(func() {
		for range 100_000 {
			count++ // read, add 1, write back
		}
	})
}
wg.Wait()
fmt.Println(count)
```

I started it five times:

```text sample
122007
171900
129849
123799
143849
```

```mermaid
sequenceDiagram
    participant A as goroutine A
    participant V as count
    participant B as goroutine B
    A->>V: read 41
    B->>V: read 41
    Note over A,B: both calculate 42
    A->>V: write 42
    B->>V: write 42
    Note over V: two additions, but only one counts
```

**What just happened:** `count++` looks like one step and is three. Whenever the steps of both goroutines overlapped, an addition was lost. This is a **data race**: at least two goroutines access the same variable at the same time, at least one of them writes, and nothing puts them in order.

Now the same program with the race detector:

```console
$ go run -tags racy -race ./examples/i05.../racy
==================
WARNING: DATA RACE
Read at 0x… by goroutine 8:
  main.main.func1()
      .../racy/main.go:21 +0x37

Previous write at 0x… by goroutine 9:
  main.main.func1()
      .../racy/main.go:21 +0x49
...
==================
197852
Found 2 data race(s)
exit status 66
```

**What just happened:** the report names both sides: who reads, who writes, and in which line. Below that it says where each goroutine was started. Notice the result, 197,852. It was the best of all runs, and still wrong. The detector doesn't look at results. It watches every memory access and reports if two of them had no fixed order.

Make this a habit: **`go test -race` in every project with goroutines**, on your machine and in CI. Two limits remain. It sees only code that really runs, so a test must reach the faulty lines. And it's expensive, with 2 to 20 times the running time and 5 to 10 times the memory ([documentation](https://go.dev/doc/articles/race_detector)), so you don't use it for normal operation.

## 2. `sync.Mutex`

```go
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
```

1,000 goroutines call `Add("all")`, and every second one also `Add("even")`:

```text
map[all:1000 even:500]
```

**What just happened:** between `Lock` and `Unlock` there's only one goroutine at a time. The others wait at `Lock`. Three habits are visible here:

1. **The mutex sits next to the data that it protects**, and a comment says which data that is. Nothing in the language connects the two. In Rust, the data lives **inside** `Mutex<T>`, and you can't reach it without the lock.
2. **`defer c.mu.Unlock()` comes right after `Lock`.** Then no `return` and no panic can leave the door locked.
3. **`All` returns a copy.** A map is a reference. If you return `c.counts` itself, the caller reads it without the lock, and the race is back.

Readers need the lock too. "I'm only reading" is no excuse while somebody else writes.

Without the lock, a map is worse than a counter. The runtime often notices and stops the program with `fatal error: concurrent map writes`. You can't `recover` from that.

## 3. `sync.RWMutex`

If many goroutines read and few write, readers can share the lock:

```go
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
```

An `RWMutex` isn't automatically faster, because it has more to keep track of. These are measurements with all 12 hardware threads working on one lock (`go test -bench . ./examples/i05...`, 31 December 2026, on the author's machine, a laptop with an i5-1335U):

| Operation | Time |
|---|---|
| add 1 under a `Mutex`, only one goroutine | 14 ns |
| add 1 under a `Mutex`, all want it | 110 ns |
| add 1 with `atomic.Int64`, all want it | 22 ns |
| read a map under a `Mutex`, all want it | 110 ns |
| read a map under an `RWMutex`, all want it | 50 ns |

**What this means:** a lock that nobody else wants costs nearly nothing. The waiting is what costs. Even in this extreme case, the `RWMutex` gained only a factor of two. Start with a `Mutex` and change it when a measurement tells you to.

## 4. `sync.Once` and `OnceValue`

Loading a configuration, compiling an expression, opening a connection: do it when it's needed first, and only once, even if fifty goroutines ask at the same moment.

```go
loads := 0
config := sync.OnceValue(func() string {
	loads++ // safe: only one goroutine ever gets here
	return "debug=true"
})
answers := make([]string, 50)
parallel(50, func(i int) { answers[i] = config() })
fmt.Println(answers[0], answers[49], "loads:", loads)
```

```text
debug=true debug=true loads: 1
```

**What just happened:** `OnceValue` wraps a function, like the wrappers of [lesson 02](02_closures_and_iterators.md). The first caller runs it, the others wait until it's done and get the same result. `sync.OnceValues` does this for two results, such as a value and an error. The older form is `var once sync.Once` with `once.Do(f)`.

"Once" also means: once with an error, always with that error. If you want to try again after a failure, you need a mutex. That's exercise 4.

## 5. Atomics

An atomic operation can't be interrupted by others. The types are in `sync/atomic`:

```go
var hits atomic.Int64
parallel(1000, func(int) { hits.Add(1) })
fmt.Println(hits.Load())

var current atomic.Pointer[Settings]
current.Store(&Settings{Limit: 10})
old := current.Load()
current.Store(&Settings{Limit: 20, Hosts: []string{"a"}}) // replace all at once
fmt.Println(old.Limit, current.Load().Limit)
```

```text
1000
10 20
```

**What just happened:** `hits.Add(1)` is read, add and write in one step. The second part is a pattern worth knowing. The settings themselves are never changed. A new version is built in peace and then put in place with one `Store`. Readers get either the old version or the new one, never a mixture, and they never wait.

Atomics protect **one** variable. As soon as two values must fit together (a sum and a count, a balance and a limit), take a mutex. `if n.Load() < 10 { n.Add(1) }` is wrong again, because somebody can come in between the two calls.

For completeness: `sync.Cond` lets goroutines wait until some condition on shared data becomes true, but a channel is nearly always the clearer way. `sync.Map` and `sync.Pool` are part of [Advanced concurrency](../03-advanced/03_advanced_concurrency.md).

## 6. Happens before

Is this correct?

```go sketch
var text string
var done bool

go func() {
	text = "hello"
	done = true
}()
for !done { // wait until it's done
}
fmt.Println(text)
```

It looks reasonable, and on my machine it printed `hello` in 50 of 50 runs. It's wrong all the same. Compilers and processors may reorder memory accesses, as long as **one** goroutine can't notice. Another goroutine can: it might see `done` as true and `text` still empty, or never see the change of `done` at all.

The [Go memory model](https://go.dev/ref/mem) says when you can rely on something. In plain words: **a goroutine is guaranteed to see a write of another goroutine only if a chain of synchronisation leads from the write to the read.** The chain is called *happens before*. These are its links:

| This | happens before |
|---|---|
| the `go` statement | the start of the new goroutine |
| a send on a channel | the matching receive is complete |
| `close(ch)` | a receive that reports "closed" |
| a receive from an **unbuffered** channel | the matching send is complete |
| `mu.Unlock()` | the next `mu.Lock()` returns |
| the end of a function in `wg.Go` (or `wg.Done()`) | `wg.Wait()` returns |
| the end of the function in `once.Do` | every `once.Do` returns |
| an atomic write | an atomic read that sees its value |

Within one goroutine, the lines happen in the order in which you wrote them. Here's the correct version:

```go
var text string
ready := make(chan struct{})
go func() {
	text = "hello" // 1. write
	close(ready)   // 2. signal
}()
<-ready // 3. wait for the signal
fmt.Println(text)
```

```mermaid
flowchart LR
    subgraph G["goroutine"]
        W["1. text = hello"]
        C["2. close(ready)"]
    end
    subgraph M["main"]
        R["3. <-ready returns"]
        P["4. read text"]
    end
    W -- "same goroutine" --> C
    C -- "close before<br/>receive" --> R
    R -- "same goroutine" --> P
```

**Reading the diagram:** there's a path from the write to the read, so `main` must see "hello". In the version with `done`, the arrow in the middle is missing. No path, no guarantee. That's also what the race detector checks: not "did it go wrong?", but "is there a path?".

You now also know why the slice in [lesson 03](03_goroutines_and_channels.md) needed no lock: every goroutine wrote before its end, and `main` read after `wg.Wait()`.

What can a race do in practice? For an `int`, you read an old or an unexpected value. For strings, slices and interfaces it's worse. They consist of several words, and you can catch the pointer of one with the length of another. The memory model says plainly that this can corrupt memory. So there are no harmless data races.

## 7. Channel or mutex?

Go has a proverb: "Do not communicate by sharing memory; instead, share memory by communicating." Instead of protecting data that belongs to everybody, give it to **one** goroutine and send it messages:

```go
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
```

```text
<nil>
refused: 2
```

**What just happened:** the account had 100, and five goroutines wanted 30 each. Three got it, two were refused. Check and change can't be separated, because one goroutine handles one request after the other. The map is a local variable, so nobody else can reach it.

But look at the effort: a type for the requests, a channel for the answers, a goroutine that somebody has to end. A mutex would need a few lines. The proverb is good advice for **moving** data, not a ban on locks. The [Go wiki](https://go.dev/wiki/MutexOrChannel) says so too.

| Take a channel if … | Take a mutex if … |
|---|---|
| a value goes from one goroutine to another | several goroutines use one structure |
| you distribute work or collect results | you protect a cache, a counter, a map |
| you wait for an event or cancel something | the access is short and needs no waiting |

## 8. How long to hold a lock

`Memo` from [lesson 02](02_closures_and_iterators.md) becomes safe with a mutex:

```go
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
```

```text
[2 4 2 6 4 2] calls: 3
```

**What just happened:** six goroutines asked for three different words, and `f` ran three times. That's correct, but slow: the lock is held **while `f` runs**. If `f` takes a second for "go", everybody who asks for "rust" waits too, even if "rust" has been known for a long time.

The rule: hold a lock for a few memory accesses, never during a network request, a file access, a channel operation or a call of a function that you don't know. If you shorten the lock, though, a new kind of mistake appears. Between "is it there?" and "store it", the lock is free, and two goroutines may both calculate the value. Every single access is protected, the race detector is silent, and the program is still wrong. That's a **race condition** without a data race. Exercises 3 and 6 are about it.

## From Python and Rust

| Task | Python | Rust | Go |
|---|---|---|---|
| lock | `with lock:` | `let mut g = m.lock().unwrap();` | `mu.Lock(); defer mu.Unlock()` |
| unlock | end of the `with` block | end of the scope | the `defer`, at the end of the **function** |
| data and lock | by convention | data inside `Mutex<T>` | by convention |
| lock the same one twice | `RLock` allows it | deadlock or panic | deadlock |
| readers and writers | not in the standard library | `RwLock<T>` | `sync.RWMutex` |
| after a panic | released | the mutex is poisoned | released, if you used `defer` |
| only once | `functools.cache`, a lock | `OnceLock`, `LazyLock` | `sync.OnceValue` |
| atomic counter | a lock | `AtomicI64` with an `Ordering` | `atomic.Int64` |
| shared ownership | automatic | `Arc<Mutex<T>>` | a pointer |
| find data races | – | not possible in safe code | `go test -race` |

**The shift from Python.** With the GIL, a single operation such as `d[k] = v` can't break a dictionary, and many Python programs live well without locks. In Go even that is forbidden: two goroutines that write to one map may end the program. So for every variable that a goroutine shares, you need an answer to the question "what puts these accesses in order?".

**The shift from Rust.** Rust asks the same question, but at compile time. The counter from section 1 doesn't get past the compiler:

```console
error[E0499]: cannot borrow `count` as mutable more than once at a time
```

Behind this are two traits. `Send` means "may move to another thread", and `Sync` means "may be used by several threads at once". An `Rc` is neither: `` `Rc<i32>` cannot be sent between threads safely ``. Go has no such marks on types. You can pass any pointer to any goroutine. What replaces the compiler is a comment on every type that says whether it's safe for concurrent use, plus the race detector. Rust doesn't solve everything, though: deadlocks and the race conditions from section 8 compile there as well.

## Visualize it

A decision guide for a variable that more than one goroutine can see:

```mermaid
flowchart TD
    A{"Does anybody write<br/>after the start?"} -- "no" --> N["nothing to do"]
    A -- "yes" --> B{"Can each goroutine have<br/>its own part?"}
    B -- "yes" --> S["own index or own copy,<br/>then WaitGroup"]
    B -- "no" --> C{"Does the value move<br/>from one to the next?"}
    C -- "yes" --> CH["channel"]
    C -- "no" --> D{"One number, flag<br/>or pointer?"}
    D -- "yes" --> AT["atomic"]
    D -- "no" --> M["Mutex next to<br/>the data"]
```

**Reading the diagram:** the two best answers come first. Data that nobody changes can be shared freely, and data that isn't shared needs no protection. Only at the bottom do you need a lock. If in doubt, take the mutex. It's rarely the fastest solution, but it's easy to get right.

## Common mistakes

- **Copying a struct with a mutex.** The copy has its own lock and protects nothing. `go vet`: `Inc passes lock by value: … contains sync.Mutex`. → Pointer receivers, and pass `*Counter`.
- **Locking twice in one goroutine**, usually because a method with the lock calls another one with the lock. A Go mutex isn't reentrant, so it waits for itself: `goroutine 1 [sync.Mutex.Lock]`. → A private helper that expects the lock to be held, named `addLocked`.
- **Two locks in different orders.** A takes 1 then 2, B takes 2 then 1, and both wait. → Always the same order, for example by ID. Exercise 5.
- **Returning the protected map, or reading without the lock.** → Return a copy, and lock for reading too.
- **Check under the lock, act under the next lock.** → One critical section for both, or check again.
- **Mixing atomic and normal access** to one variable. → The types `atomic.Int64` and `atomic.Pointer` make that impossible. Prefer them to the old functions such as `atomic.AddInt64(&n, 1)`.
- **"The tests pass, so there's no race."** → `go test -race`, with tests that use several goroutines.

## Interview corner

**Q1. What is a data race, and how does it differ from a race condition?**

<details><summary>Answer</summary>

A data race: two goroutines access the same variable without synchronisation, and at least one writes. It's a property of memory accesses, and the race detector can find it. A race condition: the result depends on the order of events in a way that you didn't intend. It can exist without a data race, for example if you check a balance under a lock, release it, and withdraw under a second lock.
</details>

**Q2. Explain "happens before" with an example.**

<details><summary>Answer</summary>

It's the order that the memory model guarantees between operations in different goroutines. Example: goroutine A writes `x` and then closes a channel; B receives from the channel and then reads `x`. The write comes before the close, the close before the receive, the receive before the read. So B sees the new value. Without the channel there's no order, and B may see anything, even if A was "obviously" earlier.
</details>

**Q3. When do you use a mutex and when a channel?**

<details><summary>Answer</summary>

A mutex protects state that several goroutines use: caches, counters, maps. A channel transfers ownership of data, distributes work, or signals events. If you're building a request type and a reply channel only to protect a map, a mutex would be simpler. If you're using a mutex and a flag to wait for something, a channel would be simpler.
</details>

**Q4. When is `RWMutex` better than `Mutex`?**

<details><summary>Answer</summary>

If there are many more reads than writes, and the reads hold the lock long enough, or come from enough cores, for the waiting to matter. It has more bookkeeping to do, so with little competition you gain nothing. Measure. For data that is read all the time and replaced rarely, an `atomic.Pointer` to an unchangeable struct is another option.
</details>

**Q5. Why does Rust not need a race detector for safe code?**

<details><summary>Answer</summary>

The borrow checker forbids two mutable references, or a mutable and a shared one, at the same time. The traits `Send` and `Sync` extend this to threads: only types that are safe to move or share can cross a thread boundary, and shared changes need `Mutex`, `RwLock` or atomics. The mutex owns the data, so there's no access without the lock. Go leaves these rules to convention and checks them at run time with `-race`. Neither language prevents deadlocks.
</details>

## Exercises

Open `code/exercises/i05_sync_and_the_memory_model/exercises.go` and fill in the functions. The tests are in the file next to it. All of them fail at the start. Run them with `-race`, because some mistakes produce the right numbers by luck. (`-race` needs a C compiler such as gcc.)

### Exercise 1 — count visits (easy)

`Hits` counts visits per page for many goroutines. `Visit` returns the new count, and `Snapshot` returns a copy. The zero value must work. Leave out the lock first and look at what happens.

<details><summary>Solution</summary>

```go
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
```
Adding and reading the new count belong in the same critical section. If you lock twice, two visitors may get the same number.
</details>

### Exercise 2 — the highest value, without a mutex (medium)

`Peak` remembers the largest value that was observed. Use only `atomic.Int64`. `CompareAndSwap(old, new)` stores `new` only if the current value is still `old`, and returns whether it did.

<details><summary>Solution</summary>

```go
func (p *Peak) Observe(n int64) {
	for {
		old := p.max.Load()
		if n <= old || p.max.CompareAndSwap(old, n) {
			return
		}
	}
}
```
`if n > p.max.Load() { p.max.Store(n) }` has a gap: between the two calls somebody may store a larger value, and you overwrite it. The loop notices that and tries again with the new value. No race detector would have found the gap, since every access is atomic.
</details>

### Exercise 3 — repair the withdrawal (medium)

`Withdraw` checks the balance, asks for approval (which may take long) and takes the money. Every access is locked, and still two withdrawals of 80 from 100 succeed. Repair it, but don't hold the lock while `approve` runs.

<details><summary>Solution</summary>

```go
	a.mu.Lock()
	defer a.mu.Unlock()
	if a.balance < n { // this check counts
		return ErrFunds
	}
	a.balance -= n
	return nil
```
The check at the top is out of date as soon as the lock is free. It may stay, because it saves a useless question. The decision must be made in the same critical section as the change. Databases know the same problem as a "lost update".
</details>

### Exercise 4 — once, but only if it worked (medium)

`Lazy` loads a value when it's first needed. If `load` fails, the next `Get` tries again. After the first success it's never called again. Why doesn't `sync.OnceValues` fit?

<details><summary>Solution</summary>

```go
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
```
`OnceValues` would keep the error forever. Here the lock is held during `load` on purpose: nobody can do anything useful before the value exists, and `load` must not run twice at the same time.
</details>

### Exercise 5 — two locks (medium)

`Move(from, to, n)` locks both boxes. One goroutine moves from A to B, another from B to A, and both get stuck. Repair it without a global lock. And what about `Move(a, a, 5)`?

<details><summary>Solution</summary>

```go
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
```
If everybody takes the locks in the same order, there can't be a circle of waiting. The comparison at the top is needed because locking the same mutex twice blocks forever.
</details>

### Exercise 6 — a Memo that doesn't block others (hard)

Write `Memo` for many goroutines. `f` must run only once per key, even if many ask for the same key at the same moment. But for different keys, `f` must be able to run at the same time. Hint: what could you store in the map instead of the finished value?

<details><summary>Solution</summary>

```go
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
```
The map holds a promise for each key and not the value. The lock protects only the map and is free again after a few nanoseconds. Whoever comes first for a key runs `f` inside `get()`, and everybody else with this key waits there. Others aren't affected. Letting all callers share one running call is known as *singleflight*, and [Advanced concurrency](../03-advanced/03_advanced_concurrency.md) uses a finished package for it.
</details>

## Recap

- A data race: the same variable, at the same time, at least one write, no order. There are no harmless ones.
- `go test -race` finds races in code that runs. Use it always.
- Put the mutex next to the data, `defer` the unlock, lock for reading too, return copies.
- Hold locks for a short time, and take several locks always in the same order.
- `OnceValue` for "only once", atomics for one number or one pointer.
- Happens before: without a chain of synchronisation there's no guarantee that you see a write.
- Channels move data, mutexes protect data.
- Check and act belong in one critical section. The race detector doesn't find this mistake.

## Go deeper

- [The Go Memory Model](https://go.dev/ref/mem) — the exact rules; the advice at the beginning ("Don't be clever") is the most important part.
- [Data Race Detector](https://go.dev/doc/articles/race_detector) — how to use it, with typical races and their repair.
- [Introducing the Go Race Detector](https://go.dev/blog/race-detector) — two real bugs that it found.
- [Use a sync.Mutex or a channel?](https://go.dev/wiki/MutexOrChannel) — one page, the official view.
- [Package sync](https://pkg.go.dev/sync) and [package atomic](https://pkg.go.dev/sync/atomic) — read the comments of the types, not only the names.
- [Hardware Memory Models](https://research.swtch.com/hwmm) — why processors reorder memory accesses, by Russ Cox.
- [Fearless Concurrency with Rust](https://blog.rust-lang.org/2015/04/10/Fearless-Concurrency/) — the other approach, explained by the Rust team.

**Next:** [lesson 06 — Testing, benchmarks and fuzzing](06_testing_benchmarks_and_fuzzing.md).
