# Select, context and concurrency patterns — wait for many things, and stop in time

**13 · Go › Intermediate · Lesson 04** · ~80 min · Level: Core · Prerequisites: [Goroutines and channels](03_goroutines_and_channels.md), [Errors, defer and panic](../01-basics/08_errors_defer_and_panic.md), [Python asyncio](../../01-python/03-advanced/09_asyncio.ipynb), [Async Rust and Tokio](../../09-rust/03-advanced/02_async_rust_and_tokio.md) · updated: 2026-12-31

> **Run the example** (from `13-go/code`): `go run ./examples/i04...`
> **Check your exercises:** `go test ./exercises/i04...`, one exercise only: `go test ./exercises/i04... -run TestRetry` · solutions in `code/solutions/i04_select_context_and_concurrency_patterns/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Wait for several channels with `select`, and add a timeout or a "don't wait at all".
- Cancel work with a `context`, and pass deadlines down through many functions.
- Tell why something was cancelled with `WithCancelCause`.
- Build the three patterns you'll use most: worker pool, pipeline, and a group that stops at the first error.
- Explain how goroutines leak, find a leak with the profile of Go 1.27, and prevent it.

## Big picture

In the last lesson every goroutine waited for one thing. Real programs wait for several: the answer of a server **or** a timeout **or** the user who closes the window. And when one of them happens, the others should stop, or they work for nobody.

Go has two tools for this. `select` waits for several channels and takes the first that is ready. A `context.Context` carries the message "stop now" from the caller to everyone who works for it.

Think of a building site. The site manager can't grab a worker's arm and stop the hammer. But there's a horn that everybody can hear, and each worker has agreed to stop at the next safe moment. The horn is the context. The consequence is important: **nobody can stop a goroutine from outside.** It has to listen.

| | How is work cancelled? | What if the worker ignores it? |
|---|---|---|
| asyncio | `task.cancel()` raises `CancelledError` at the next `await` | it can catch the exception, but has to do so on purpose |
| Tokio | the future is dropped and never continues after its `await` | not possible |
| Go | `cancel()` closes a channel that the goroutine watches | it runs on forever |

## 1. `select`

`select` looks like `switch`, but every case is a channel operation:

```go
tea, coffee := make(chan string), make(chan string)
go func() { coffee <- "coffee is ready" }()
select {
case msg := <-tea:
	fmt.Println(msg)
case msg := <-coffee:
	fmt.Println(msg)
}
```

```text
coffee is ready
both were chosen: true
```

**What just happened:** `select` blocked until one of the two could go on. Exactly one case runs. The second line comes from a loop over two channels that are **both** always ready. In 1,000 rounds, `select` took each of them many times. If several cases are ready, it chooses **at random**, so that no channel starves. The order in your source code means nothing.

A case may also send: `case ch <- v:`.

## 2. `default`: don't wait

With a `default`, `select` never blocks. If nothing is ready, `default` runs:

```go
ch := make(chan int, 2)
for i := range 4 {
	select {
	case ch <- i:
		fmt.Println("sent", i)
	default: // no room right now
		fmt.Println("dropped", i)
	}
}
```

```text
sent 0
sent 1
dropped 2
dropped 3
```

**What just happened:** the buffer has two places, and nobody receives. Instead of blocking, the loop threw the rest away. That's right for progress reports or metrics, where an old value is worthless. It's wrong for orders.

Be careful with `default` inside `for { … }`. If there's nothing to do, the loop spins and keeps one core 100% busy. Nearly always you want the version that blocks.

## 3. Timeouts

`time.After(d)` returns a channel that delivers a value after `d`. That makes a timeout just another case:

```go
answer := make(chan string) // nobody will ever send
select {
case text := <-answer:
	fmt.Println(text)
case <-time.After(20 * time.Millisecond):
	fmt.Println("no answer after 20ms")
}
```

```text
no answer after 20ms
```

**What just happened:** both cases waited, and the clock was first. Old articles warn that `time.After` in a loop wastes memory. Since Go 1.23 the garbage collector removes timers that nobody uses any more, and [the documentation](https://pkg.go.dev/time#After) no longer sees a reason to avoid it.

The timeout ends only **your** waiting. The goroutine that was supposed to send doesn't know about it. We'll come back to that in section 11.

## 4. Switching a case off with nil

A nil channel blocks forever. In a `select`, that means "this case never happens". Here two channels are read until both are closed:

```go
a, b := count(10), count(100)
total := 0
for a != nil || b != nil {
	select {
	case v, ok := <-a:
		if !ok {
			a = nil // this case is never ready again
			continue
		}
		total += v
	case v, ok := <-b:
		if !ok {
			b = nil
			continue
		}
		total += v
	}
}
fmt.Println(total)
```

```text
5105
```

**What just happened:** the sum of 1 to 10 is 55 and of 1 to 100 is 5,050. When `a` was closed, its case would have been ready all the time, with zeros. Setting the variable to `nil` switched it off.

## 5. Cancelling with a context

A `context.Context` has a method `Done()`, which returns a channel. The channel is closed when the work should stop. Closing is a broadcast: every goroutine that receives from it wakes up.

```go
// Naturals sends 1, 2, 3, … until ctx is cancelled.
func Naturals(ctx context.Context) <-chan int {
	out := make(chan int)
	go func() {
		defer close(out)
		for i := 1; ; i++ {
			select {
			case out <- i:
			case <-ctx.Done():
				return
			}
		}
	}()
	return out
}
```

```go
ctx, cancel := context.WithCancel(context.Background())
defer cancel() // calling it twice does no harm

numbers := Naturals(ctx)
fmt.Println(<-numbers, <-numbers, <-numbers)
cancel()
for range numbers { // ends when the goroutine has closed the channel
}
fmt.Println("the goroutine has ended:", ctx.Err())
```

```text
1 2 3
the goroutine has ended: context canceled
```

**What just happened:** `context.Background()` is the empty context at the root. `WithCancel` made a child of it and gave us the function `cancel`. Wherever the goroutine may block, it has a second case with `ctx.Done()`. After `cancel()` it took that case, ran its `defer` and was gone.

This is the pattern to remember: **every send and every receive in a long-running goroutine stands in a `select` next to `<-ctx.Done()`.** If the goroutine calculates and never touches a channel, it asks `ctx.Err() != nil` from time to time.

## 6. Deadlines, children and causes

```go
// work pretends to work for d. It stops early if ctx is cancelled.
func work(ctx context.Context, d time.Duration) error {
	select {
	case <-time.After(d):
		return nil
	case <-ctx.Done():
		return ctx.Err()
	}
}
```

```go
ctx, cancel := context.WithTimeout(context.Background(), 20*time.Millisecond)
defer cancel()
err := work(ctx, 10*time.Second)
fmt.Println(err, errors.Is(err, context.DeadlineExceeded))

parent, stop := context.WithCancelCause(context.Background())
child, cancelChild := context.WithTimeout(parent, time.Hour)
defer cancelChild()
stop(errors.New("the user closed the window"))
fmt.Println(work(child, 10*time.Second), "|", context.Cause(child))
```

```text
context deadline exceeded true
context canceled | the user closed the window
```

```mermaid
flowchart TD
    B["context.Background()"] --> R["request<br/>WithCancelCause"]
    R --> D["database query<br/>WithTimeout 2 s"]
    R --> F["two web requests<br/>WithTimeout 1 s"]
    F --> F1["request A"]
    F --> F2["request B"]
```

**What just happened:** contexts form a tree. When one is cancelled, all contexts **below** it are cancelled too, and nothing above it. So the `child` stopped although it had an hour left. A child can shorten the time of its parent, but never extend it.

`ctx.Err()` knows only two answers: `context.Canceled` and `context.DeadlineExceeded`. `context.Cause` gives the reason, if somebody passed one to `stop`.

These are the rules that everybody follows:

- The context is the **first parameter** and is called `ctx`: `func Load(ctx context.Context, id int) error`.
- Pass it on to everything that may take long. The standard library accepts it: `http.NewRequestWithContext`, `db.QueryContext`, `exec.CommandContext`.
- Call `cancel` always, usually with `defer`. Otherwise the timer and the entry in the parent stay until the parent ends. `go vet` checks this: `the cancel function returned by context.WithTimeout should be called, not discarded, to avoid a context leak`.
- Don't store a context in a struct. It belongs to one call, not to an object.
- If you don't have one yet, write `context.TODO()`, never `nil`.

## 7. Values: only for data of the request

A context can also carry values. Use it for data that accompanies a request through all layers and that no function needs for its real work: a request ID for the log, or who is logged in.

```go
// requestKey is private, so no other package can use the same key.
type requestKey struct{}

// WithRequestID returns a context that carries the ID.
func WithRequestID(ctx context.Context, id string) context.Context {
	return context.WithValue(ctx, requestKey{}, id)
}

// RequestID returns the ID, or "unknown".
func RequestID(ctx context.Context) string {
	if id, ok := ctx.Value(requestKey{}).(string); ok {
		return id
	}
	return "unknown"
}
```

```text
r-17 unknown
```

**What just happened:** key and value are of type `any`, so the compiler checks nothing. Two small functions hide that from the rest of the program. Don't pass a database connection, a logger or optional arguments this way. A function that needs something should say so in its parameters.

## 8. Worker pool

The first pattern limits how much happens at the same time. A fixed number of goroutines takes jobs from one channel:

```go
// Pool runs f for all jobs, at most workers of them at the same time.
func Pool[T, R any](jobs []T, workers int, f func(T) R) []R {
	results := make([]R, len(jobs))
	next := make(chan int)
	var wg sync.WaitGroup
	for range workers {
		wg.Go(func() {
			for i := range next { // until next is closed
				results[i] = f(jobs[i])
			}
		})
	}
	for i := range jobs {
		next <- i // blocks while all workers are busy
	}
	close(next)
	wg.Wait()
	return results
}
```

```text
[3 5 4 3 4 5 7 3 2 7 4]
```

```mermaid
flowchart LR
    M["main<br/>sends the job numbers"] --> C["channel next"]
    C --> W1["worker 1"]
    C --> W2["worker 2"]
    C --> W3["worker 3"]
    W1 --> R["results[i]"]
    W2 --> R
    W3 --> R
```

**What just happened:** one channel has three receivers, and each job goes to exactly one of them (*fan-out*). A fast worker simply takes more jobs, so the load balances itself. The channel carries the **index**, and the results land in the right order.

How many workers? For calculations, about as many as there are cores (`runtime.GOMAXPROCS(0)`). For waiting, as many as the other side can take.

## 9. Pipeline

In a pipeline, each stage receives from a channel, works, and sends to the next. All stages run at the same time.

```go
ctx, cancel := context.WithCancel(context.Background())
defer cancel() // stops both stages, although we read only a part
for n := range Square(ctx, Naturals(ctx)) {
	if n > 50 {
		break
	}
	fmt.Print(n, " ")
}
fmt.Println()
```

```text
1 4 9 16 25 36 49 
```

**What just happened:** `Square` has the form of `Naturals`: create a channel, start a goroutine, `defer close(out)`, and a `select` with `ctx.Done()` around the send. The loop left early. Without the context, both goroutines would wait forever for somebody who takes the next number.

A pipeline pays off only if the stages do real work. For squaring numbers, the iterators of [lesson 02](02_closures_and_iterators.md) do the same without goroutines.

## 10. `errgroup`: stop at the first error

"Load these pages at the same time, but not more than two at once, and if one fails, forget the rest." That's so common that there's a package, [`golang.org/x/sync/errgroup`](https://pkg.go.dev/golang.org/x/sync/errgroup). It comes from the Go team, but isn't part of the standard library.

```go
// Sizes loads all pages, two at a time. The first error cancels the rest.
func Sizes(ctx context.Context, pages []string) ([]int, error) {
	g, ctx := errgroup.WithContext(ctx)
	g.SetLimit(2)
	sizes := make([]int, len(pages))
	for i, page := range pages {
		g.Go(func() error {
			n, err := size(ctx, page)
			if err != nil {
				return fmt.Errorf("page %q: %w", page, err)
			}
			sizes[i] = n
			return nil
		})
	}
	if err := g.Wait(); err != nil {
		return nil, err
	}
	return sizes, nil
}
```

```text
[4 5 4] <nil>
[] page "missing": not found
```

**What just happened:** `g.Go` is like `wg.Go`, but the function returns an `error`. With `SetLimit(2)`, the third `g.Go` blocks until a place is free. The first error cancels the `ctx` of the group, and `Wait` waits for all and returns that first error. Two details matter: inside, use the **new** `ctx` that came from `WithContext`, and make sure your functions listen to it. After `Wait` this context is cancelled in any case, so don't use it for the next step.

In exercise 6 you build this yourself. Then you'll know what's inside.

## 11. Goroutine leaks

Ask three servers and take the fastest answer. What's wrong here?

```go
// fastestWrong returns the first answer. The slower goroutines never end.
func fastestWrong(servers []string) string {
	ch := make(chan string)
	for _, s := range servers {
		go func() { ch <- ask(s) }()
	}
	return <-ch
}
```

The function works. But it receives once, and three goroutines send. Two of them wait forever, on a channel that nobody else knows. That's a **goroutine leak**. The garbage collector doesn't free a goroutine that is blocked, nor anything it refers to.

Since Go 1.27 the runtime can find such goroutines. The profile `goroutineleak` looks for goroutines that wait for something that nobody who could still run can reach:

```go
// leaked asks the runtime how many goroutines can never wake up again.
func leaked() int {
	p := pprof.Lookup("goroutineleak") // since Go 1.27
	if err := p.WriteTo(io.Discard, 0); err != nil {
		return -1
	}
	return p.Count()
}
```

After ten calls of each version:

```text
leaked by fastest: 0
leaked by fastestWrong: 20
```

Written to the terminal (`p.WriteTo(os.Stdout, 2)`), the profile shows the line:

```console
goroutine 19 [chan send (leaked)]:
main.fastestWrong.func1()
	./a/main.go:15 +0x4b
created by main.fastestWrong in goroutine 1
	./a/main.go:15 +0x51
```

**What just happened:** ten calls left 20 goroutines behind. The correct version, `fastest`, differs in one place: `make(chan string, len(servers))`. Now there's room for every answer, and every goroutine can deliver and end.

A leak nearly always has one of these causes:

| Cause | Cure |
|---|---|
| the receiver left early (timeout, first answer, error) | a buffer for all results, or `select` with `ctx.Done()` in the sender |
| `range` over a channel that nobody closes | `defer close(out)` in the sender |
| an endless goroutine without a way out | give it a `ctx` |

How to find leaks: in tests, `synctest.Test` complains if goroutines are left behind, and the exercises use that. In a running service, watch `runtime.NumGoroutine()`. If it rises for days, look at the profile, which `net/http/pprof` offers under `/debug/pprof/goroutineleak`. It doesn't find everything: a channel in a global variable still counts as reachable ([Goroutine Leak Profiles](https://go.dev/blog/goroutine-leak-profiles)).

## From Python and Rust

| Task | Python (`asyncio`) | Rust (Tokio) | Go |
|---|---|---|---|
| first of several | `asyncio.wait(…, return_when=FIRST_COMPLETED)` | `tokio::select!` | `select` |
| timeout | `async with asyncio.timeout(2):` | `tokio::time::timeout(d, f)` | `context.WithTimeout` |
| cancel | `task.cancel()` | drop the future, `handle.abort()` | `cancel()`, and the goroutine listens |
| pass it down | automatic | automatic, or a `CancellationToken` | `ctx` as the first parameter |
| data of the request | `contextvars` | `task_local!` | `context.WithValue` |
| all, stop at the first error | `asyncio.TaskGroup` | `try_join!`, `JoinSet` | `errgroup` |
| limit | `asyncio.Semaphore(3)` | `Semaphore::new(3)` | worker pool, `g.SetLimit(3)` |
| forgotten work | sometimes a warning, such as `coroutine … was never awaited` | dropped futures do nothing | a leak, without a message |

**The shift from Python.** In asyncio, cancelling is an exception that appears inside the task, at an `await`. In Go nothing appears. You write the second case of the `select` yourself, and you return an error yourself. That's more to write, but you see every place where a function may end early.

**The shift from Rust.** A Tokio future that is dropped stops at its last `await`, which can happen in the middle of an operation ("cancel safety"). A goroutine is never cut off like that. It ends only where you allow it. The price is that forgetting is possible: dropping the receiver in Rust makes `send` return an error, while in Go the sender hangs. And `select!` in Rust cancels the losers, while Go's `select` leaves them running.

## Visualize it

Which tool fits? Start with the question of what you're waiting for:

```mermaid
flowchart TD
    A{"What do you need?"} -- "results of a fixed<br/>number of calls" --> B{"Can they fail?"}
    B -- "no" --> C["WaitGroup and<br/>a slice of results"]
    B -- "yes" --> D["errgroup with context"]
    A -- "many jobs,<br/>limited at once" --> E["worker pool, or<br/>errgroup with SetLimit"]
    A -- "steps that work<br/>at the same time" --> F["pipeline with context"]
    A -- "one event out<br/>of several" --> G["select"]
    G --> H["with ctx.Done()<br/>as one of the cases"]
```

**Reading the diagram:** the simplest box is on the left. Many programs need nothing more than a `WaitGroup` and a slice. Channels come into play when values flow while the work is going on.

## Common mistakes

- **A `select` without `ctx.Done()`** in a goroutine that lives long. It can't be stopped. → Add the case to every send and receive.
- **Forgetting `cancel`.** → `defer cancel()` right after `WithTimeout`, before anything can return.
- **`break` inside `select`.** It leaves the `select`, not the loop around it. → `return`, or a label.
- **`default` in a loop that waits.** The loop burns a core. → Leave it out.
- **Expecting a timeout to stop the work.** It stops only your waiting. → Pass the context to the function that works.
- **Relying on the order of the cases.** The choice is random. → For priorities, check the important channel alone first.
- **Using `context.Background()` deep inside your code**, because a function has no `ctx`. The chain is broken, and nobody can cancel that part. → Add the parameter.
- **Optional parameters in a context.** Nobody sees them in the signature. → Normal parameters.
- **A pool that stops receiving after an error.** The sender hangs at `next <- job`. → Send with a `select` too, as in exercise 6.

## Interview corner

**Q1. What does `select` do if several cases are ready, and if none is?**

<details><summary>Answer</summary>

If several are ready, it picks one at random, to be fair. If none is ready, it blocks until one is, or runs `default` if there is one. An empty `select {}` blocks forever.
</details>

**Q2. How do you stop a goroutine?**

<details><summary>Answer</summary>

Not from outside. You tell it, usually by cancelling a context or closing a channel, and the goroutine must check for that: with a `select` wherever it blocks, or by calling `ctx.Err()` in long calculations. If it never checks, it runs until the program ends. If you need to know that it's gone, wait with a `WaitGroup` or until its output channel is closed.
</details>

**Q3. What is a `context.Context`, and what are the rules for it?**

<details><summary>Answer</summary>

A value that carries a cancellation signal, a deadline and request data across function calls. Contexts form a tree, and cancelling one cancels all below it. Rules: first parameter named `ctx`, never in a struct, never nil, always call `cancel`, and values only for data that belongs to the request, with a private key type.
</details>

**Q4. What is a goroutine leak? Give an example and how to find it.**

<details><summary>Answer</summary>

A goroutine that waits forever and is never freed, together with the memory it refers to. Typical: a goroutine sends its result to an unbuffered channel, but the receiver has already left because of a timeout. Solution: a buffer of 1, or a `select` with `ctx.Done()`. You find leaks in tests with `synctest`, in production by watching the number of goroutines and with the profile `goroutineleak` (Go 1.27).
</details>

**Q5. Write down a worker pool from memory. Who closes which channel?**

<details><summary>Answer</summary>

A channel for jobs, N goroutines with `for job := range jobs`, a `WaitGroup`. The side that produces the jobs closes the job channel after the last job. That ends the loops of the workers. If the results go through a channel, a separate goroutine closes it after `wg.Wait()`. If they go into a slice by index, no result channel is needed.
</details>

**Q6. `errgroup` or `WaitGroup`?**

<details><summary>Answer</summary>

`WaitGroup` only waits. `errgroup` also collects the first error, can cancel a shared context at that moment, and can limit the number of goroutines. Use it as soon as the tasks can fail. It returns only the first error. If you need all of them, collect them in a slice and use `errors.Join`.
</details>

**Q7. Your HTTP handler starts a goroutine that sends an e-mail and passes it the request's context. The e-mails often don't arrive. Why?**

<details><summary>Answer</summary>

The server cancels the context of a request when the handler returns. The goroutine outlives the handler, so its work is cancelled at once. `context.WithoutCancel(ctx)` keeps the values but not the cancellation; add a timeout of its own. A crash of the server would still lose the e-mail, so important work belongs in a queue.
</details>

## Exercises

Open `code/exercises/i04_select_context_and_concurrency_patterns/exercises.go` and fill in the functions. The tests are in the file next to it. All of them fail at the start. They run with the fake clock of `testing/synctest`: when all goroutines wait, the clock jumps forward. So a test can check that something took exactly 700 ms, without waiting that long.

### Exercise 1 — wait, but not forever (easy)

`Receive(ch, d)` waits at most `d` for a value. It returns `ErrTimeout` if none comes, and `ErrClosed` if the channel is closed.

<details><summary>Solution</summary>

```go
func Receive[T any](ch <-chan T, d time.Duration) (T, error) {
	var zero T
	select {
	case v, ok := <-ch:
		if !ok {
			return zero, ErrClosed
		}
		return v, nil
	case <-time.After(d):
		return zero, ErrTimeout
	}
}
```
Without "comma ok", a closed channel would look like the value 0.
</details>

### Exercise 2 — a sleep that can be interrupted (easy)

`Sleep(ctx, d)` waits for `d`. If the context is cancelled first, it returns `ctx.Err()` at once. `time.Sleep` can't do that.

<details><summary>Solution</summary>

```go
func Sleep(ctx context.Context, d time.Duration) error {
	select {
	case <-time.After(d):
		return nil
	case <-ctx.Done():
		return ctx.Err()
	}
}
```
You'll need this function in nearly every service, and the standard library doesn't have it.
</details>

### Exercise 3 — repair the leak (medium)

`Ask(ctx, slow)` returns the right results, and still the test fails: a goroutine is left behind. Which one, and when? A tiny change is enough for the repair.

<details><summary>Solution</summary>

```go
ch := make(chan string, 1) // the goroutine can always deliver and end
```
After a timeout nobody receives any more. With room for one value, the goroutine puts its answer there and ends, and the garbage collector removes the channel. Note that `slow` still runs to its end. Only a `slow` that takes a context could stop earlier.
</details>

### Exercise 4 — try again, but politely (medium)

`Retry(ctx, n, wait, f)` calls `f` at most `n` times. Between two attempts it waits, first `wait`, then twice as long each time. If the context is cancelled during a wait, it returns `ctx.Err()`. There's no wait after the last attempt.

<details><summary>Solution</summary>

```go
func Retry(ctx context.Context, n int, wait time.Duration, f func() error) error {
	for attempt := 1; ; attempt++ {
		err := f()
		if err == nil || attempt >= n {
			return err
		}
		if err := Sleep(ctx, wait); err != nil {
			return err
		}
		wait *= 2
	}
}
```
That's *exponential backoff*. Real clients also add a random part to the wait, so that a thousand of them don't come back in the same moment.
</details>

### Exercise 5 — a stage that always ends (medium)

`Stage(ctx, in, f)` receives values, applies `f` and sends the results. It must end when `in` is closed. It must also end when the context is cancelled, even if nobody sends on `in` and nobody reads its output.

<details><summary>Solution</summary>

```go
func Stage[T, R any](ctx context.Context, in <-chan T, f func(T) R) <-chan R {
	out := make(chan R)
	go func() {
		defer close(out)
		for {
			var v T
			var ok bool
			select {
			case v, ok = <-in:
				if !ok {
					return
				}
			case <-ctx.Done():
				return
			}
			select {
			case out <- f(v):
			case <-ctx.Done():
				return
			}
		}
	}()
	return out
}
```
The goroutine can block in two places, so it needs two `select` statements. `for v := range in` is shorter, but it covers only the second one. It's fine if you know that the stage before closes its channel when the same context is cancelled, as `Naturals` does.
</details>

### Exercise 6 — your own errgroup (hard)

`ForEach(ctx, jobs, limit, f)` calls `f` for every job, at most `limit` at the same time. After the first error it cancels the context of the running calls and starts no new ones. It waits for all calls and returns the first error. `context.WithCancelCause` does more of the work than you'd expect.

<details><summary>Solution</summary>

```go
func ForEach[T any](ctx context.Context, jobs []T, limit int, f func(context.Context, T) error) error {
	ctx, cancel := context.WithCancelCause(ctx)
	defer cancel(nil)

	next := make(chan T)
	var wg sync.WaitGroup
	for range limit {
		wg.Go(func() {
			for job := range next {
				if err := f(ctx, job); err != nil {
					cancel(err) // only the first cancel counts
				}
			}
		})
	}
	for _, job := range jobs {
		if ctx.Err() != nil {
			break
		}
		select {
		case next <- job:
		case <-ctx.Done():
		}
	}
	close(next)
	wg.Wait()
	return context.Cause(ctx) // nil if nobody has cancelled
}
```
The other calls also return errors when they're cancelled, but the cause was set by the first one and stays. So there's no variable for the error and no lock. The check of `ctx.Err()` at the top of the loop is needed because `select` chooses at random if a worker is free **and** the context is cancelled.
</details>

## Recap

- `select` runs one case that is ready, a random one if there are several. `default` means "don't wait".
- `time.After` in a `select` is a timeout. A nil channel switches a case off.
- A context is a tree of "stop now" signals. First parameter, `defer cancel()`, pass it on.
- `ctx.Err()` says that it's over, `context.Cause(ctx)` says why.
- Nobody can stop a goroutine from outside. Every blocking step needs a way out.
- Worker pool for a limit, pipeline for steps, `errgroup` for "all or the first error".
- A goroutine that nobody will ever wake up is a leak. A buffer or a context prevents it, and `goroutineleak` finds it.

## Go deeper

- [Go Concurrency Patterns: Pipelines and cancellation](https://go.dev/blog/pipelines) — the classic article, step by step from a leak to a clean solution.
- [Go Concurrency Patterns: Context](https://go.dev/blog/context) — where the package comes from, with a small web server.
- [Contexts and structs](https://go.dev/blog/context-and-structs) — why a context doesn't belong in a struct.
- [Goroutine Leak Profiles](https://go.dev/blog/goroutine-leak-profiles) — how the new profile works, with leaks from well-known projects.
- [Package context](https://pkg.go.dev/context) and [package errgroup](https://pkg.go.dev/golang.org/x/sync/errgroup) — both are short; read them once completely.
- [Rethinking Classical Concurrency Patterns](https://www.youtube.com/watch?v=5zXAHh5tJqQ) — talk by Bryan Mills; which patterns he would replace, and by what.

**Next:** [lesson 05 — Sync and the memory model](05_sync_and_the_memory_model.md).
