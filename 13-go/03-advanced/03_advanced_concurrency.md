# Advanced concurrency — stay in control when everybody wants something at once

**13 · Go › Advanced · Lesson 03** · ~80 min · Level: Core · Prerequisites: [Select, context and concurrency patterns](../02-intermediate/04_select_context_and_concurrency_patterns.md), [Sync and the memory model](../02-intermediate/05_sync_and_the_memory_model.md), [Testing, benchmarks and fuzzing](../02-intermediate/06_testing_benchmarks_and_fuzzing.md), [Rate limiting](../../10-system-design/01-fundamentals/11_rate_limiting.md) · updated: 2026-12-31

> **Run the example** (from `13-go/code`): `go run ./examples/a03...`, its tests: `go test -v ./examples/a03...`, its benchmarks: `go test -run '^$' -bench . ./examples/a03...`
> **Check your exercises:** `go test -race ./exercises/a03...`, one exercise only: `go test -race ./exercises/a03... -run TestBucket` · solutions in `code/solutions/a03_advanced_concurrency/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Limit how much happens at the same time, with a channel or a weighted semaphore.
- Turn many equal requests into one, with `singleflight`.
- Limit how much happens per second, with a token bucket.
- Build a queue that says "no" in time, and explain why an endless queue makes everything worse.
- Decide when `sync.Map` and `sync.Pool` help, and when they don't.
- Find lost places of a semaphore with the goroutine-leak profile, and know what it can't see.
- Test all of this in fake time with `synctest`.

## Big picture

Starting goroutines is easy. That's the problem. Ten thousand requests arrive, each one starts a goroutine, and each goroutine asks the same database. Go doesn't mind. The database does.

So this lesson is about **limits**. Think of a small museum. Only 50 visitors may be inside at once (a semaphore). At the door, two people are let in per minute, so that no crowd forms (a rate limiter). If ten people ask the guide the same question, one answer for all is enough (`singleflight`). And when the line reaches the street corner, a sign says "come back tomorrow", because nobody is helped by five hours of waiting (load shedding).

| What do you want to limit? | Tool |
|---|---|
| how many run **at the same time** | channel as a semaphore, `semaphore.Weighted`, `errgroup.SetLimit` |
| how many start **per second** | `rate.Limiter` |
| the same work done twice at once | `singleflight.Group` |
| how many **wait** | a queue with a fixed length |

`semaphore`, `errgroup`, `singleflight` and `rate` come from the Go team, but aren't in the standard library. They're in [`golang.org/x/sync`](https://pkg.go.dev/golang.org/x/sync) and [`golang.org/x/time`](https://pkg.go.dev/golang.org/x/time/rate). In the exercises you build small versions yourself.

## 1. A semaphore from a channel

A **semaphore** is a number of places. Whoever wants to work takes a place, and waits if none is free. A channel with a buffer can do that:

```go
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
```

```text
at the same time: 3
```

**What just happened:** the buffer has three places. The fourth send blocks until somebody receives, and that happens in the `defer`. `running` is a small counter with a mutex that remembers the highest value.

You know the worker pool from [the lesson on patterns](../02-intermediate/04_select_context_and_concurrency_patterns.md). It has the same effect in a different form. In a pool there are three goroutines that take many jobs. Here there are twelve goroutines, and nine of them wait. A pool fits if you have a list of jobs. A semaphore fits if the goroutines exist anyway, for example one for each HTTP request, and only a **part** of their work needs a limit.

Two rules. Give the place back with `defer`, or an early `return` loses it forever (section 8). And if the caller may give up, take the place in a `select` with `ctx.Done()`. That's exercise 1.

## 2. Places of different size

Not all jobs are equal. A thumbnail needs 5 MB, a poster 500 MB. For that there's a semaphore with weights:

```go
memory := semaphore.NewWeighted(100) // 100 MB for everybody together
// ...
if err := memory.Acquire(ctx, int64(mb)); err != nil {
	return // ctx was cancelled while waiting
}
defer memory.Release(int64(mb))
```

```go
fmt.Println("room for 80:", memory.TryAcquire(80), "and for 30 more:", memory.TryAcquire(30))
short, cancel := context.WithTimeout(ctx, 10*time.Millisecond)
defer cancel()
fmt.Println("waiting for 30:", memory.Acquire(short, 30))
```

```text
never more than 100 MB: true
room for 80: true and for 30 more: false
waiting for 30: context deadline exceeded
```

**What just happened:** six jobs with 20 to 70 MB shared 100 MB, and at no time was more in use. `TryAcquire` doesn't wait and answers at once. `Acquire` waits, but listens to the context.

The queue is served in order. If a large job is first in line, smaller ones behind it wait too, even if they would fit. That looks wasteful, but otherwise the large job might wait forever.

## 3. `singleflight`: ask once, answer everybody

A price is in the cache for one minute. The minute is over, and in the same moment 500 requests want this price. All 500 find nothing, and all 500 ask the database. This is called a **cache stampede**. The cure: the first one asks, the others wait for the answer.

```go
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
```

```text
500 callers, loads: 1 sum: 300000
one more call, loads: 2
```

```mermaid
sequenceDiagram
    participant A as caller A
    participant G as singleflight.Group
    participant B as caller B
    participant D as database
    A->>G: Do("coffee")
    G->>D: load
    B->>G: Do("coffee")
    Note over B,G: the same key is on its way,<br/>so B waits
    D-->>G: 600
    G-->>A: 600
    G-->>B: 600, shared
    Note over G: the key is forgotten
```

**What just happened:** 500 goroutines got the right answer from one load. The next call loaded again, because `singleflight` **isn't a cache**. It forgets the key as soon as the load is done. Usually you put the two together: look into the cache first, and call `Do` only if the value is missing.

Compare that with `Memo` from [Sync and the memory model](../02-intermediate/05_sync_and_the_memory_model.md), which keeps every value forever. With `singleflight`, an error goes only to the callers who are waiting now, and the next call tries again.

Watch out for the context. The function runs once, for many callers, but usually with the `ctx` of the **first**. If that caller closes the browser, the load is cancelled, and 499 others get an error. So give the function its own context: `context.WithoutCancel(ctx)` (since Go 1.21) plus a timeout. And because all callers get the same value, nobody may change it. If it's a map or a slice, treat it as read-only.

## 4. A rate limiter

A foreign API allows two calls per second. A semaphore doesn't help here, because it counts what is running, not what happens per second. The usual tool is the **token bucket**. Two tokens per second fall into the bucket, and it holds five at most. Each call takes one token out.

```go
limiter := rate.NewLimiter(2, 5) // 2 per second, up to 5 at once
```

The example asks seven times at each of four moments. `AllowN` takes the time as a parameter, so that no real time has to pass:

```text
after   0s: 5 of 7 allowed
after   1s: 2 of 7 allowed
after 1.2s: 0 of 7 allowed
after  10s: 5 of 7 allowed
```

**What just happened:** the bucket starts full, so five calls pass at once. This is the *burst*. After one second, two new tokens are there. After another 0.2 seconds, there's only 0.4 of a token, and that's not enough. In the long pause up to 10 seconds, the bucket filled up again, but never beyond five.

There are three ways to ask:

| Method | If there's no token | For |
|---|---|---|
| `Allow()` | returns `false` at once | your own server: answer with status 429 |
| `Wait(ctx)` | waits for a token; gives up at once if the deadline comes earlier | your own calls to a foreign API |
| `Reserve()` | tells you how long to wait | your own logic |

For a limit **per customer**, you need a map with one limiter for each. Protect it with a mutex, and delete customers whom you haven't seen for a while, or the map grows forever. A limiter lives in the memory of one process. With three servers, each customer gets three times the limit. How to share it is explained in [Rate limiting](../../10-system-design/01-fundamentals/11_rate_limiting.md).

## 5. Saying no in time

What happens when more comes in than you can handle? A small calculation: your service manages 100 requests per second, and 120 arrive. The queue grows by 20 each second. After one minute, 1,200 requests are waiting, and a new one waits 12 seconds. But the clients give up after 5 seconds and ask **again**. From now on your service works at full load on answers that nobody reads any more.

A longer queue doesn't solve this. It only makes the waiting longer. If more comes in than goes out all the time, you have two honest answers:

- **Backpressure:** the sender has to wait. That's what a channel does by itself: if the buffer is full, the send blocks. It works inside a program, where the sender can slow down.
- **Load shedding:** you refuse at once. That's right for requests from outside. The client learns early that it has to come back later, and those who were accepted get a quick answer.

```go
// Submit puts the job into the queue. It never waits: if the queue is full, it returns ErrBusy.
func (w *Worker) Submit(job func()) error {
	select {
	case w.queue <- job:
		return nil
	default:
		return ErrBusy
	}
}
```

One job is running, the queue has three places, and five more jobs arrive:

```text
job 0 accepted
job 1 accepted
job 2 accepted
job 3 refused: busy
job 4 refused: busy
```

**What just happened:** `select` with `default` tries to send and doesn't wait. Two jobs were refused at once. An HTTP handler would answer with status 503 or 429 and the header `Retry-After`.

How long should the queue be? Start from the time that is acceptable: if a request may wait one second and you manage 100 per second, 100 places are the upper limit. The pattern in its larger context (timeouts, retries, circuit breakers) is in [Resilience patterns](../../10-system-design/01-fundamentals/12_resilience_patterns.md).

## 6. `sync.Map`

`sync.Map` is a map that many goroutines may use without a lock of your own:

```go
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
```

```text
new keys: 10 in the map: 10
```

**What just happened:** `LoadOrStore` looks and stores in one step. For each of the ten keys, exactly one goroutine was told "it's new".

Should you use it instead of a map with a mutex? The [documentation](https://pkg.go.dev/sync#Map) itself says: usually not. It's made for two cases: keys that are written once and then only read, or goroutines that work with different keys. There it's faster. All 12 hardware threads read a map with 1,000 keys (`BenchmarkCache`, 31 December 2026, on the author's machine, a laptop with an i5-1335U; the range over many runs, since other programs were running too):

| Map | One operation |
|---|---|
| map with `RWMutex` | 43 to 96 ns |
| `sync.Map` | 4 to 21 ns |

With 1% writes, the picture stayed the same. But twelve threads that do nothing except use one map are an extreme case. In a normal service, reading a map takes a tiny part of a request. And you pay for `sync.Map` with your types: keys and values are `any`, there's no `len`, and you can't change two entries together. So start with a map and a mutex.

## 7. `sync.Pool`

[The last lesson](02_memory_layout_and_performance.md) showed that allocations cost time twice. `sync.Pool` keeps used objects, so that the next one doesn't have to allocate:

```go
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
```

```text
allocations, new buffer: 7
allocations, with pool:  0
```

**What just happened:** a new buffer grows step by step, 7 allocations and 8 KB for 200 lines. The one from the pool already has its size. In the benchmark, a call took 1.6 µs instead of 3.6 µs (medians of six runs, same day and machine).

A pool is **not** a cache and not for connections, because the garbage collector may empty it at any time. The number of objects isn't limited either. And there are three traps:

1. **Forgetting `Reset`.** You get the data of the last user. If that was another customer, it's a security problem.
2. **Using the object after `Put`.** `return buf.Bytes()` returns memory that somebody else is about to overwrite. Exercise 2 is about both.
3. **Returning giants.** One report of 200 MB, and its buffer stays in the pool. Put it back only if `buf.Cap()` is reasonable.

Use a pool if a profile shows that a hot place allocates large, short-lived objects of the same kind. The packages `fmt` and `encoding/json` do so inside.

## 8. Lost places, and the leak profile

What's wrong here?

```go
// order takes a place and forgets to give it back when something goes wrong.
func order(places chan struct{}, inStock bool) error {
	places <- struct{}{}
	if !inStock {
		return errNoStock // the place is gone forever
	}
	<-places
	return nil
}
```

Each failure costs one place. A service with 50 places runs well for days, gets slower and slower, and stops with the fiftieth error. From then on, every call waits at `places <- struct{}{}`, and nobody reports anything.

The goroutine-leak profile (since Go 1.27) finds goroutines that can never wake up. In the example, both places are lost, and five more goroutines wait. First with a semaphore in a local variable, then with one in a global variable:

```text
leaked, semaphore in a local variable: 5
leaked, five more at a global one:     5
```

**What just happened:** the second number should be 10 and is still 5. The profile works with the garbage collector. A goroutine counts as lost if it waits for something that no running goroutine can reach ([release notes](https://go.dev/doc/go1.27#runtime)). A global variable can always be reached. So for the runtime, somebody might still come and give a place back.

That's why this profile says "here's a leak" with certainty, but never "there is none". For the global case, look at the normal goroutine profile (`/debug/pprof/goroutine?debug=1`): hundreds of goroutines in the same line are a clear sign. And better than any search is `defer` right after taking the place.

## 9. Testing in fake time

Limits and waiting are hard to test with a real clock. Either the test is slow, or it fails now and then. In a bubble of `testing/synctest`, both problems disappear:

```go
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
```

```go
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
```

```console
--- PASS: TestTenRequestsAtTwoPerSecond (0.00s)
--- PASS: TestWaitGivesUpEarly (0.00s)
--- PASS: TestOneLoadForAll (0.00s)
--- PASS: TestWorkerRefuses (0.00s)
```

**What just happened:** the limiter waited 4.5 seconds, to the nanosecond, and the test took no time. With a real clock you could only write "between 4.4 and 4.8". The second test shows `synctest.Wait()`. It returns when all goroutines of the bubble are blocked. Then we **know** that the worker has taken the first job. Without it, you'd need a `sleep` and some luck.

One trap: in my first version, the long job was `time.Sleep(time.Hour)`, and the test ended with this message:

```console
panic: deadlock: main bubble goroutine has exited but blocked goroutines remain
```

When the test function returns, the clock of the bubble stands still, so a sleeping goroutine never wakes up. Let every goroutine finish first, here by closing `gate`.

## From Python and Rust

| Task | Python (`asyncio`) | Rust (Tokio) | Go |
|---|---|---|---|
| at most n at once | `asyncio.Semaphore(n)` | `tokio::sync::Semaphore` | channel with n places |
| places with weights | – | `acquire_many(k)` | `semaphore.Weighted` |
| give it back | end of `async with` | `Drop` of the permit | `defer` |
| same call only once | keep the `Task` in a dict | crates, for example `moka` | `singleflight` |
| per second | packages, for example `aiolimiter` | crates, for example `governor` | `x/time/rate` |
| queue with a limit | `Queue(maxsize=n)` | `mpsc::channel(n)` | `make(chan T, n)` |
| don't wait | `put_nowait`, `QueueFull` | `try_send`, `TrySendError::Full` | `select` with `default` |
| map for many readers | `dict` with a lock | `RwLock<HashMap>`, `dashmap` | map with mutex, `sync.Map` |
| reuse objects | rarely worth it | crates, or keep a `Vec` and `clear()` it | `sync.Pool` |
| tests in fake time | – | `tokio::time::pause()` | `testing/synctest` |

**The shift from Python.** In asyncio everything runs in one thread, so a counter for running tasks needs no lock. In Go the goroutines really run at the same moment, and the counter needs a mutex or an atomic. The tools have nearly the same names, but in Go you wait with a channel operation instead of `await`.

**The shift from Rust.** In Tokio, a permit is a value. When it goes out of scope, the place is free, so the error from section 8 can hardly happen. In Go nothing connects the place with a value, and you connect them with `defer`. Also, `mpsc::channel` in Tokio makes you choose a size or write `unbounded_channel`. In Go every channel has a limit, and an endless queue only appears when you build one yourself, usually as "a goroutine for each item".

## Visualize it

A request on its way through a service, with a limit at each step:

```mermaid
flowchart TD
    R["request"] --> L{"rate limiter:<br/>token left?"}
    L -- "no" --> E1["429 too many requests"]
    L -- "yes" --> C{"in the cache?"}
    C -- "yes" --> OK["200 with the answer"]
    C -- "no" --> F["singleflight:<br/>one per key"]
    F --> S{"semaphore:<br/>place free in time?"}
    S -- "no" --> E2["503 come back later"]
    S -- "yes" --> D["database"]
    D --> OK
```

**Reading the diagram:** each limit protects something else. The rate limiter protects you from one customer. The cache and `singleflight` remove work that isn't needed. The semaphore protects the database from all of it together. The cheap checks come first, so a refusal costs nearly nothing. Few services need every box. Add one when you know what it protects.

## Common mistakes

- **A goroutine for each item of a long list.** A million goroutines wait for one semaphore, each with its memory. → A worker pool, or take the place **before** `go`.
- **Giving the place back without `defer`.** → `defer` in the next line after taking it.
- **A semaphore where a rate limit is needed.** Ten places and calls of 10 ms are 1,000 calls per second. → `rate.Limiter`.
- **A new limiter in each request.** Each one starts with a full bucket and limits nothing. → One limiter per customer that lives on.
- **`singleflight` with the wrong key.** If the key lacks the user, one user gets the data of another. → Everything that changes the answer belongs in the key.
- **A queue of 1,000,000 "to be on the safe side".** It hides the overload until all answers are too late. → A short queue and a clear "no".
- **`sync.Map` as a general replacement.** You lose the types and win nothing. → A map with a mutex, until a profile says otherwise.
- **Storing a pooled object** in a struct or returning a part of it. → Finish everything before `Put`, or copy.

## Interview corner

**Q1. How do you limit the number of parallel calls to a database?**

<details><summary>Answer</summary>

With a semaphore: a channel with n places, a send before the call and a receive in a `defer`. If the caller has a deadline, the send goes into a `select` with `ctx.Done()`. For a fixed list of jobs, a worker pool or `errgroup` with `SetLimit` is simpler. For `database/sql` in particular, `SetMaxOpenConns` already is such a limit.
</details>

**Q2. What is a cache stampede, and how do you prevent it?**

<details><summary>Answer</summary>

A popular entry expires, and many requests at once find nothing and load the same value. The load on the database jumps up. `singleflight` lets only one of them load within a process, and the others wait. Further measures: expire entries at slightly random times, renew an entry before it expires, or serve the old value while loading. With many servers, `singleflight` still allows one load per server, which is usually fine.
</details>

**Q3. Explain the token bucket. What does the burst do?**

<details><summary>Answer</summary>

Tokens drop into a bucket at a fixed rate, up to a maximum. Each request takes one, and without a token it's refused or waits. In the long run the rate holds, but after a quiet phase, up to *burst* requests may pass at once. A small burst protects a sensitive target, a large one is friendlier to normal clients, whose requests come in groups. You don't need a goroutine for it: store the number of tokens and the last time, and calculate the rest at each request.
</details>

**Q4. What is backpressure, and what is load shedding?**

<details><summary>Answer</summary>

Backpressure slows down the sender: a full channel blocks it, a TCP window closes. It works if the sender can wait. Load shedding refuses work at once when the capacity is used up, so that accepted work is finished in time. For requests from outside, shedding is usually right, because the clients don't get slower, but time out and try again. Both need a queue with a limit.
</details>

**Q5. When do you use `sync.Map`?**

<details><summary>Answer</summary>

When keys are written once and then read very often, or when goroutines work with separate keys, and a profile shows that they wait for a lock. Otherwise a map with a mutex is better: it has types, a length, and several entries can be changed together. `LoadOrStore` is useful when exactly one goroutine per key should win.
</details>

**Q6. What is `sync.Pool` for, and why isn't it suitable for database connections?**

<details><summary>Answer</summary>

It reuses short-lived objects such as buffers, to save allocations and work for the garbage collector. The collector may remove its contents at any time without a message, so connections would never be closed properly. It also has no upper limit. For connections you need a real pool with a maximum, checks and `Close`, as `sql.DB` has.
</details>

## Exercises

Open `code/exercises/a03_advanced_concurrency/exercises.go`. You need only the standard library. The tests use fake time, so they're finished at once.

### Exercise 1 — a semaphore that can give up (easy)

Write `NewSem`, `Acquire` and `Do` for `type Sem chan struct{}`. `Acquire` waits for a place or for the end of the context. With a context that's **already** cancelled, it always returns the error, even if a place is free. `Do` gives the place back in every case, also after a panic in `f`.

<details><summary>Solution</summary>

```go
func NewSem(n int) Sem { return make(Sem, n) }

// ...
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

// ...
func (s Sem) Do(ctx context.Context, f func() error) error {
	if err := s.Acquire(ctx); err != nil {
		return err
	}
	defer func() { <-s }()
	return f()
}
```
If both cases of the `select` are ready, Go picks one at random. That's why the check comes first. `Do` is the best interface of the three: whoever uses it can't forget to give the place back. It's the Go form of `async with`.
</details>

### Exercise 2 — two bugs in one pool (easy)

`Badge(name)` uses a buffer from a pool. The first call is right, the second isn't. There are two bugs. Repair both.

<details><summary>Solution</summary>

```go
func Badge(name string) []byte {
	buf := buffers.Get().(*bytes.Buffer)
	defer buffers.Put(buf)
	buf.Reset()
	buf.WriteString("* ")
	buf.WriteString(name)
	buf.WriteString(" *")
	return bytes.Clone(buf.Bytes())
}
```
`Reset` removes the text of the last user. `bytes.Clone` copies the result, because the buffer goes back into the pool, and the next user writes over the same memory. If you repair only the first bug, the test shows Ada with the letters of Grace. `return buf.String()` would also copy. With the copy, the function allocates once, and the pool still saves the growing.
</details>

### Exercise 3 — a token bucket (medium)

`NewBucket(perSecond, burst)` returns a full bucket, and `Allow` takes a token if there's a whole one. Many goroutines may call it. Don't start a goroutine that refills the bucket. Calculate it from the time that has passed.

<details><summary>Solution</summary>

```go
type Bucket struct {
	perSecond float64
	burst     float64

	mu     sync.Mutex // protects the fields below
	tokens float64
	last   time.Time // when tokens was calculated
}

// ...
func NewBucket(perSecond float64, burst int) *Bucket {
	return &Bucket{perSecond: perSecond, burst: float64(burst), tokens: float64(burst), last: time.Now()}
}

// ...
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
```
Parts of a token are kept, so nothing is lost if somebody asks often. `min` makes sure that the bucket doesn't overflow. In the test, `time.Now()` is the clock of the bubble. That's why the code needs no special parameter for the time.
</details>

### Exercise 4 — a server that says no (medium)

`NewServer(workers, places)` starts the workers. `Submit` never waits: it returns `ErrBusy` if the queue is full, and `ErrClosed` after `Close`. `Close` returns when all accepted jobs are done. A `Submit` at the same time as `Close` must not panic. Remember what happens when you send on a closed channel.

<details><summary>Solution</summary>

```go
type Server struct {
	queue chan func()
	wg    sync.WaitGroup

	mu     sync.Mutex // protects closed, and keeps Submit and Close apart
	closed bool
}

// ...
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

// ...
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

// ...
func (s *Server) Close() {
	s.mu.Lock()
	if !s.closed {
		s.closed = true
		close(s.queue)
	}
	s.mu.Unlock()
	s.wg.Wait()
}
```
There are many senders, so the channel may only be closed when it's certain that nobody sends any more. The mutex guarantees that. It's held for a very short time, because the `select` never waits. `Wait` stands **after** `Unlock`: otherwise a late `Submit` would hang until everything is done, instead of getting `ErrClosed`. After `close`, `range` still delivers what is in the buffer, so no accepted job gets lost.
</details>

### Exercise 5 — your own singleflight (hard)

`Group[K, V].Do(key, f)`: calls with the same key at the same time share one run of `f`. Different keys don't wait for each other. Afterwards nothing is kept. If `f` panics, the waiting callers get `ErrPanic` and don't wait forever.

<details><summary>Solution</summary>

```go
type call[V any] struct {
	done  chan struct{} // closed when value and err are ready
	value V
	err   error
}

// ...
type Group[K comparable, V any] struct {
	mu    sync.Mutex
	calls map[K]*call[V] // only the calls that are running
}

// ...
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
```
The lock protects only the map and is free while `f` runs. `close(c.done)` wakes up everybody at once, and it *happens after* the writing of `value` and `err`, so there's no race. The trick for the panic: `err` starts as `ErrPanic` and is overwritten only if `f` returns. The panic itself goes on in the first caller.
</details>

## Recap

- A channel with n places is a semaphore. Give the place back with `defer`.
- `semaphore.Weighted` is for jobs of different size.
- `singleflight` joins equal calls at the same time. It isn't a cache, and the key must contain everything that matters.
- A token bucket limits per second and allows short bursts.
- Every queue needs a limit. When it's full, slow the sender down or refuse at once.
- `sync.Map` is for keys that are rarely written, `sync.Pool` for short-lived objects at hot places. Both only after a measurement.
- The leak profile finds goroutines that wait for something unreachable. It doesn't see global variables.
- `synctest` makes tests with waiting exact and fast.

## Go deeper

- [Package semaphore](https://pkg.go.dev/golang.org/x/sync/semaphore) and [package singleflight](https://pkg.go.dev/golang.org/x/sync/singleflight) — both short, with examples; the source is worth reading after exercise 5.
- [Package rate](https://pkg.go.dev/golang.org/x/time/rate) — all methods, and `Sometimes` for log messages that come too often.
- [Testing Time (and other asynchronicities)](https://go.dev/blog/testing-time) — how `synctest` works, and when a goroutine counts as blocked.
- [Goroutine Leak Profiles](https://go.dev/blog/goroutine-leak-profiles) — the theory behind the profile and its limits.
- [Using load shedding to avoid overload](https://aws.amazon.com/builders-library/using-load-shedding-to-avoid-overload/) — Amazon's experience: why a server must refuse work while it still can.
- [Package sync](https://pkg.go.dev/sync) — the exact promises of `Map` and `Pool`.

**Next:** [lesson 04 — Databases and SQL](04_databases_and_sql.md).
