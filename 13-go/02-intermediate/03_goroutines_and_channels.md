# Goroutines and channels — do many things at once and collect the results

**13 · Go › Intermediate · Lesson 03** · ~75 min · Level: Core · Prerequisites: [Closures and iterators](02_closures_and_iterators.md), [Errors, defer and panic](../01-basics/08_errors_defer_and_panic.md), [Python asyncio](../../01-python/03-advanced/09_asyncio.ipynb), [Threads in operating systems](../../02-core-cs/02-operating-systems/03_threads_and_concurrency_basics.md) · updated: 2026-12-31

> **Run the example** (from `13-go/code`): `go run ./examples/i03...`
> **Check your exercises:** `go test ./exercises/i03...`, one exercise only: `go test ./exercises/i03... -run TestMerge` · solutions in `code/solutions/i03_goroutines_and_channels/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Start goroutines and wait for them with `WaitGroup.Go`.
- Say who waits for whom with unbuffered and with buffered channels.
- Close a channel at the right place, and read it with `range` or "comma ok".
- Collect results from many goroutines in a fixed order.
- Know by heart which channel operations block and which ones panic.
- Read the runtime's deadlock message and repair the most common deadlock.
- Compare goroutines with asyncio, Python threads and Tokio.

## Big picture

A **goroutine** is a function that runs next to the others. You start it with the word `go`. A **channel** is a typed pipe between goroutines: one side sends a value, the other side receives it. Both are part of the language, and there's no `async` and no `await`.

Picture a restaurant kitchen. The cooks are the goroutines. The counter between kitchen and dining room is the channel: a cook puts a plate on it, a waiter takes it away. If the counter has no space, the cook stands there holding the plate until somebody takes it. Nobody shouts across the room, and no two people hold the same plate.

| | Python `threading` | Python `asyncio` | Rust with Tokio | Go |
|---|---|---|---|---|
| unit of work | thread of the operating system | task | task | goroutine |
| start | `Thread(target=f).start()` | `asyncio.create_task(f())` | `tokio::spawn(f())` | `go f()` |
| price of one | high (its own OS thread) | low | low | low, about 2 KB |
| uses several cores | not for Python code, with the GIL | no | yes | yes |
| special functions needed | no | yes, `async def` | yes, `async fn` | no |

The last row is the one you notice every day. In Python and Rust a function is either `async` or it isn't, and the two kinds don't mix well. In Go every function can run in a goroutine, and code that waits for the network looks like code that doesn't.

## 1. `go`, and waiting for the end

What does this print?

```go sketch
func main() {
	go fmt.Println("from the goroutine")
	fmt.Println("from main")
}
```

I ran it 30 times, and it printed only `from main` every time. **When `main` returns, the program ends**, and nobody waits for the other goroutines. So you need something to wait with, a `sync.WaitGroup`:

```go
squares := make([]int, 5)
var wg sync.WaitGroup
for i := range squares {
	wg.Go(func() { squares[i] = i * i }) // every goroutine has its own place
}
wg.Wait() // blocks until all five have returned
fmt.Println(squares)
```

```text
[0 1 4 9 16]
```

**What just happened:** `wg.Go` starts a goroutine and counts it. When the function returns, it's counted down. `Wait` blocks until the count is 0. In which order the five ran, nobody knows. But the result is always the same, because each one writes to its own index. Different elements of a slice are different variables, so this is safe. An `append` from several goroutines wouldn't be.

`WaitGroup.Go` is new in Go 1.25. In older code you'll see the long form, which does the same:

```go sketch
wg.Add(1)
go func() {
	defer wg.Done()
	squares[i] = i * i
}()
```

A `go` statement has no result. `x := go f()` is a syntax error. Results have to come back in another way: through a slice as above, or through a channel.

## 2. Unbuffered: sender and receiver meet

```go
ch := make(chan string)
go func() {
	ch <- "first" // waits until somebody receives
	ch <- "second"
}()
fmt.Println(<-ch) // waits until somebody sends
fmt.Println(<-ch)
```

```text
first
second
```

```mermaid
sequenceDiagram
    participant G as goroutine
    participant C as ch (no buffer)
    participant M as main
    G->>C: send "first"
    Note over G: blocked, nobody receives yet
    M->>C: receive
    C-->>M: "first"
    Note over G,M: both go on
    M->>C: receive
    Note over M: blocked, nobody sends yet
    G->>C: send "second"
    C-->>M: "second"
```

**What just happened:** the arrow shows the direction: `ch <- v` puts a value in, `<-ch` takes one out. A channel made without a size has no storage at all. A value goes directly from hand to hand, so **both sides must be there**. Whoever comes first waits.

So an unbuffered channel does two jobs. It moves a value, and it synchronises: when `main` has received "first", it knows that the goroutine has got at least this far. There's no `sleep` in this program and no lock.

Waiting costs next to nothing. A blocked goroutine uses no processor time, and its thread does something else in the meantime.

## 3. Buffered: some space in between

```go
ch := make(chan int, 3)
ch <- 10 // nobody receives yet, but there's room
ch <- 20
fmt.Println("len", len(ch), "cap", cap(ch))
fmt.Println(<-ch, <-ch)
```

```text
len 2 cap 3
10 20
```

```mermaid
sequenceDiagram
    participant G as sender
    participant C as ch (room for 2)
    participant M as receiver
    G->>C: send 1
    G->>C: send 2
    Note over C: full
    G->>C: send 3
    Note over G: blocked, no room
    M->>C: receive
    C-->>M: 1
    Note over G: goes on, 3 is in the buffer
```

**What just happened:** with a buffer, a send blocks only if the buffer is **full**, and a receive only if it's **empty**. The values come out in the order in which they went in. The sender doesn't know whether anybody has seen its value yet.

Which one should you take? Start with an unbuffered channel. Use a buffer if you know the exact number: "each of these goroutines sends one result, and there are ten". A buffer of 100 because "it felt faster" often hides a deadlock until the 101st value arrives.

## 4. Closing says "that was all"

```go
ch := make(chan int, 3)
ch <- 7
ch <- 0
close(ch) // no more values will come

v, ok := <-ch
fmt.Println(v, ok)
v, ok = <-ch
fmt.Println(v, ok) // a real 0
v, ok = <-ch
fmt.Println(v, ok) // closed and empty
```

```text
7 true
0 true
0 false
```

**What just happened:** `close` doesn't throw anything away. The two values were still delivered. After that, every receive returns at once with the zero value and `false`. This is the "comma ok" that you know from maps.

You don't have to close a channel to free it, since the garbage collector does that. Close it only when a receiver needs to know that nothing more will come. And remember one rule: **the sender closes, never the receiver**, because sending on a closed channel panics.

## 5. `range` and directions

```go
// Count sends 1 to n on a new channel and closes it.
func Count(n int) <-chan int {
	out := make(chan int)
	go func() {
		defer close(out)
		for i := 1; i <= n; i++ {
			out <- i
		}
	}()
	return out
}

// Add receives until in is closed.
func Add(in <-chan int) int {
	total := 0
	for v := range in {
		total += v
	}
	return total
}
```

```go
for v := range Count(3) {
	fmt.Print(v, " ")
}
fmt.Println()
fmt.Println(Add(Count(100)))
```

```text
1 2 3 
5050
```

**What just happened:** `for v := range in` receives until the channel is closed. Without `defer close(out)`, the loop would wait forever after the last number.

The types have a direction. `<-chan int` can only be received from, `chan<- int` can only be sent to. A normal `chan int` turns into either one when you pass or return it. The compiler then catches a whole class of mistakes:

```console
invalid operation: cannot send to receive-only channel <-chan int in (variable of type <-chan int)
invalid operation: cannot close receive-only channel in (variable of type <-chan int)
```

The form of `Count` is a common pattern: create the channel, start the goroutine that sends and closes, return the receiving end. But keep in mind that the goroutine waits forever if the caller stops reading early. For a simple sequence of numbers, the iterator from [lesson 02](02_closures_and_iterators.md) is the better tool: no goroutine, faster, and a `break` cleans up. Use channels when things really run at the same time.

## 6. Many senders, one channel

If three goroutines send, who closes the channel? None of them can, because none knows whether the others are done. A fourth one waits for all of them:

```go
ch := make(chan size)
var wg sync.WaitGroup
for _, w := range words {
	wg.Go(func() { ch <- size{w, len(w)} })
}
go func() { // waits next to the loop below
	wg.Wait()
	close(ch)
}()

var sizes []size
for s := range ch { // the order changes from run to run
	sizes = append(sizes, s)
}
slices.SortFunc(sizes, func(a, b size) int { return cmp.Compare(a.word, b.word) })
fmt.Println(sizes)
```

```text
[{channel 7} {go 2} {goroutine 9}]
```

**What just happened:** the results arrived in whatever order the goroutines finished. Two ways lead to a fixed order. You can send something along with each result (here the word, often the index) and sort at the end. Or every goroutine writes to its own place in a slice, as in section 1, and you need no channel at all. Never write a program or a test that relies on the order of arrival. It may be the same a hundred times and different on a busier machine.

## 7. Deadlock

Why does the closing need a goroutine of its own? A small program with `wg.Wait()` and `close(ch)` directly in `main`, before the loop, ends like this:

```console
fatal error: all goroutines are asleep - deadlock!

goroutine 1 [sync.WaitGroup.Wait]:
...
main.main()
	./b/main.go:14 +0xc5

goroutine 7 [chan send]:
main.main.func1()
	./b/main.go:12 +0x1b
...
```

**What just happened:** `main` waits for the senders. The senders wait for a receiver. The receiver would be `main`, a few lines further down. Nobody can move, and the runtime noticed. The words in square brackets tell you what each goroutine is waiting for, and the line numbers tell you where. Read all of them, and you'll see the circle.

The runtime notices a deadlock only if **all** goroutines are asleep. If one of them is still alive, for example a web server waiting for requests, the stuck ones stay stuck without a word. That's a goroutine leak, and the next lesson shows how to find it.

This table is worth learning by heart:

| Operation | nil channel | open channel | closed channel |
|---|---|---|---|
| `ch <- v` | blocks forever | blocks while there's no room or no receiver | **panics** |
| `<-ch` | blocks forever | blocks while there's nothing to receive | returns at once: what's left, then zero value and `false` |
| `close(ch)` | **panics** | works | **panics** |

```text
send: send on closed channel
close again: close of closed channel
close nil: close of nil channel
```

A nil channel is what you get from `var ch chan int` without `make`. That it blocks forever sounds useless, but it has a purpose in `select` (next lesson).

## 8. Errors and panics

A goroutine can't return an error to the function that started it. So the error travels with the result:

```go
// parse converts text in a goroutine and sends exactly one result.
func parse(text string) <-chan parsed {
	out := make(chan parsed, 1) // room for the result, so the goroutine can always finish
	go func() {
		n, err := strconv.Atoi(text)
		out <- parsed{n, err}
	}()
	return out
}
```

```text
number: 42
error: strconv.Atoi: parsing "4x2": invalid syntax
```

**What just happened:** `parsed` is a struct with a number and an error. The channel plays the role of a *future*: you get it at once and wait for the value when you need it. The buffer of 1 is there on purpose. If the caller loses interest and never receives, the goroutine can still drop its result and end.

A panic is worse. As [basics lesson 08](../01-basics/08_errors_defer_and_panic.md) said, a panic in any goroutine ends the **whole program**, and a `recover` in `main` doesn't help. If a goroutine runs code that you don't trust, it needs its own `defer` with `recover`. Exercise 4 builds that.

## 9. How many can you have?

The example starts 100,000 goroutines. Each one sends its number, and `main` adds them up:

```text
4999950000
```

That's no problem at all. A goroutine starts with a stack of about 2 KB, which grows when needed. The runtime spreads the goroutines over a few operating system threads, normally as many as there are processor cores. How it does that is the topic of [Scheduler and garbage collector](../03-advanced/01_scheduler_and_garbage_collector.md).

These are the costs (`go test -bench . ./examples/i03...`, 30 December 2026, on the author's machine, a laptop with an i5-1335U):

| What | Cost |
|---|---|
| start a goroutine and wait for it | about 350 ns |
| hand over a value, unbuffered | about 135 ns |
| hand over a value, buffer of 100 | about 40 ns |
| memory of a waiting goroutine | about 2.2 KB |

**What this means:** goroutines are cheap, but not free. Adding two numbers takes less than a nanosecond, so a goroutine per addition would make a program hundreds of times slower. Give each goroutine a piece of work that takes at least some microseconds, or something that waits, such as a network request. And cheap for Go doesn't mean cheap for others: 100,000 requests at the same time will bring down the server at the other end. How to set a limit is in the next lesson.

## From Python and Rust

| Task | Python | Rust | Go |
|---|---|---|---|
| start | `asyncio.create_task(f())` | `thread::spawn(f)`, `tokio::spawn(f())` | `go f()` |
| wait for all | `await asyncio.gather(…)`, `TaskGroup` | `handle.join()`, `JoinSet` | `wg.Wait()` |
| get the result | `await task` | `handle.join()`, `handle.await` | channel, or a slot in a slice |
| channel | `asyncio.Queue()`, `queue.Queue()` | `mpsc::channel()` | `make(chan T)` |
| with a limit | `Queue(maxsize=3)` | `sync_channel(3)`, Tokio's `channel(3)` | `make(chan T, 3)` |
| send, receive | `await q.put(v)`, `await q.get()` | `tx.send(v)`, `rx.recv()` | `ch <- v`, `<-ch` |
| "no more values" | a special value, or `q.shutdown()` (3.13) | all senders are dropped | `close(ch)` |
| read until the end | loop with a check | `for v in rx` | `for v := range ch` |
| several receivers | yes | not with `mpsc` | yes |
| wait for one of many | `asyncio.wait` | `tokio::select!` | `select`, next lesson |
| panic, exception | kept in the task | an `Err` from `join` | ends the program |

**The shift from Python.** In asyncio only one task runs at any moment, and it gives up control only at an `await`. So code between two `await`s is safe from others. In Go, goroutines really run at the same time, on several cores, and they can be interrupted anywhere. A `count += 1` from two goroutines is a bug ([lesson 05](05_sync_and_the_memory_model.md)). In exchange you never have to look for the async version of a library, and heavy calculations don't stop everything else.

**The shift from Rust.** Rust ends a channel when the last `Sender` is dropped, and `join` gives you the result or the panic. In Go you must do both yourself: close, and pass the result on. When you send a value in Rust, you give it away, and the compiler makes sure that you don't touch it any more. In Go you send a copy, but if it contains a pointer, a slice or a map, both sides now hold the same data. The rule "after sending, hands off" is only a habit. Compare it with [Rust's threads and channels](../../09-rust/03-advanced/01_concurrency_threads_and_channels.md).

## Visualize it

The deadlock of section 7 is a circle, and the additional goroutine breaks it:

```mermaid
flowchart LR
    subgraph G["right: one more goroutine"]
        C2["closer:<br/>wg.Wait(), close(ch)"] -- "waits for" --> S2["senders:<br/>ch <- result"]
        S2 -- "wait for" --> R2["main:<br/>range ch, ready to receive"]
    end
    subgraph W["wrong: main waits first"]
        M1["main:<br/>wg.Wait()"] -- "waits for" --> S1["senders:<br/>ch <- result"]
        S1 -- "wait for" --> R1["receiver: main,<br/>after wg.Wait()"]
        R1 -- "waits for" --> M1
    end
```

**Reading the diagram:** an arrow means "can't go on without". In the box "wrong" the arrows form a circle, and a circle of waiting is a deadlock, in Go as in [operating systems](../../02-core-cs/02-operating-systems/06_deadlocks.md). In the box "right" the chain ends at `main`, which is ready to receive. So the senders finish, then the closer, then the loop.

## Common mistakes

- **Not waiting at all.** `main` returns and cuts everybody off. → `WaitGroup`, or receive as many values as you expect. `time.Sleep` isn't waiting, it's hoping.
- **`wg.Add(1)` inside the goroutine.** `Wait` may run first and see 0. `go vet` reports `WaitGroup.Add called from inside new goroutine`. → `wg.Go`.
- **Passing a `WaitGroup` by value.** The function counts down a copy. `go vet`: `work passes lock by value: sync.WaitGroup contains sync.noCopy`. → Pass `*sync.WaitGroup`, or better, use `wg.Go` and don't pass it at all.
- **`wg.Wait()` before you receive** from an unbuffered channel. → Wait in a goroutine of its own, or make the buffer as large as the number of results.
- **Closing on the receiving side, or by several senders.** → One closer, after all senders are done.
- **Forgetting `close`** while somebody uses `range`. → `defer close(out)` as the first line of the sending goroutine.
- **Appending to one slice from several goroutines.** Values get lost, and the race detector complains. → Write to `out[i]`, or collect through a channel.
- **Going on using a slice or map after sending it.** → Send a clone, or don't touch it again.
- **A goroutine for everything.** → Write the sequential version first and make it concurrent where it waits or calculates for long.

## Interview corner

**Q1. What is a goroutine, and how does it differ from a thread?**

<details><summary>Answer</summary>

A function that the Go runtime runs concurrently with others. The runtime distributes many goroutines over a few operating system threads. A goroutine starts with about 2 KB of stack that grows when needed, while a thread usually reserves far more. Starting and switching happen without the operating system. So a program can have hundreds of thousands of goroutines, but not as many threads.
</details>

**Q2. What is the difference between an unbuffered and a buffered channel?**

<details><summary>Answer</summary>

With an unbuffered channel a send blocks until another goroutine receives, so both sides meet, and the sender knows that the value has been taken. A buffered channel stores up to `cap` values. A send blocks only when it's full, a receive only when it's empty. The buffer separates the speeds of both sides, but gives no information about whether the value was processed.
</details>

**Q3. What happens when you send to, receive from or close a nil or a closed channel?**

<details><summary>Answer</summary>

Nil: sending and receiving block forever, closing panics. Closed: sending panics, closing again panics, receiving returns the remaining values and then the zero value with `ok == false`, without blocking.
</details>

**Q4. Who should close a channel, and must it always be closed?**

<details><summary>Answer</summary>

The sender, and with several senders one goroutine that waits until all of them are done. A receiver can't know whether somebody still sends, and a send on a closed channel panics. Closing isn't needed for cleaning up. It's a message to receivers that use `range` or wait for the end.
</details>

**Q5. When does the runtime report "all goroutines are asleep - deadlock!", and when doesn't it?**

<details><summary>Answer</summary>

Only if no goroutine can run any more and nothing from outside, such as a timer or a network event, could wake one. If some goroutines are stuck while others still work, there's no message. In a server that shows up only as a growing number of goroutines and growing memory.
</details>

**Q6. A colleague puts `time.Sleep(time.Second)` before reading the results "so that the goroutines can finish". What do you say?**

<details><summary>Answer</summary>

It's a race with the clock: too short on a busy machine, wasted time on a fast one. It also gives no guarantee in the memory model, so the read may be a data race even if a second is plenty. Use a `WaitGroup` or receive from a channel. Both wait exactly as long as necessary.
</details>

## Exercises

Open `code/exercises/i03_goroutines_and_channels/exercises.go` and fill in the functions. The tests are in the file next to it. All of them fail at the start. The tests run your code in a "bubble" of the package `testing/synctest` (Go 1.25, explained in [lesson 06](06_testing_benchmarks_and_fuzzing.md) of this section). It notices when all goroutines of the bubble wait forever, or when one is left behind. Then the test says `deadlock` and doesn't hang.

### Exercise 1 — all at the same time (easy)

`MapAll(s, f)` calls `f` for every value in its own goroutine and returns the results in the order of `s`. The test checks that all calls really run at the same time.

<details><summary>Solution</summary>

```go
func MapAll[T, R any](s []T, f func(T) R) []R {
	out := make([]R, len(s))
	var wg sync.WaitGroup
	for i, v := range s {
		wg.Go(func() { out[i] = f(v) })
	}
	wg.Wait()
	return out
}
```
Each goroutine writes only to `out[i]`, so neither a channel nor a lock is needed. `i` and `v` are new in every round (since Go 1.22).
</details>

### Exercise 2 — words on a channel (easy)

`Words(text)` returns a channel, sends the words one after another and closes it.

<details><summary>Solution</summary>

```go
func Words(text string) <-chan string {
	out := make(chan string)
	go func() {
		defer close(out)
		for w := range strings.FieldsSeq(text) {
			out <- w
		}
	}()
	return out
}
```
Without the goroutine, the first send would block before the function returns, and nobody could ever receive.
</details>

### Exercise 3 — repair the deadlock (medium)

`Lengths(words)` measures every word in its own goroutine, and gets stuck. Draw the circle of waiting first. Then repair it.

<details><summary>Solution</summary>

```go
go func() {
	wg.Wait()
	close(ch)
}()
```
A second solution is one number: `make(chan result, len(words))`. With room for all results, no sender ever blocks, and `wg.Wait()` may stay where it is.
</details>

### Exercise 4 — a goroutine that can't crash the program (medium)

`Safely(f)` runs `f` in a goroutine and sends exactly one `Result`. A panic becomes an error with the text of the panic. The goroutine must end even if nobody receives the result.

<details><summary>Solution</summary>

```go
func Safely(f func() (int, error)) <-chan Result {
	out := make(chan Result, 1)
	go func() {
		defer func() {
			if p := recover(); p != nil {
				out <- Result{Err: fmt.Errorf("panic: %v", p)}
			}
		}()
		n, err := f()
		out <- Result{N: n, Err: err}
	}()
	return out
}
```
If `f` panics, the last line of the goroutine never runs, so there's still only one send. The buffer of 1 lets it end without a receiver. Without the buffer, the last call in the test would leave a goroutine behind.
</details>

### Exercise 5 — several inputs, one output (medium)

`Merge(inputs…)` forwards the values of all inputs to one channel and closes it when all inputs are closed. This is called *fan-in*.

<details><summary>Solution</summary>

```go
func Merge[T any](inputs ...<-chan T) <-chan T {
	out := make(chan T)
	var wg sync.WaitGroup
	for _, in := range inputs {
		wg.Go(func() {
			for v := range in {
				out <- v
			}
		})
	}
	go func() {
		wg.Wait()
		close(out)
	}()
	return out
}
```
One goroutine per input, and one more that closes. With no input at all, `Wait` returns at once and `out` is closed, so the caller's `range` ends.
</details>

### Exercise 6 — one input, several outputs (hard)

`Tee(in, n)` returns `n` channels, and **each** of them gets **every** value. After `in` is closed, all of them are closed. What happens if the caller reads the first channel to the end before looking at the second?

<details><summary>Solution</summary>

```go
func Tee[T any](in <-chan T, n int) []<-chan T {
	outs := make([]chan T, n)
	readers := make([]<-chan T, n)
	for i := range outs {
		outs[i] = make(chan T)
		readers[i] = outs[i]
	}
	go func() {
		for v := range in {
			for _, out := range outs {
				out <- v
			}
		}
		for _, out := range outs {
			close(out)
		}
	}()
	return readers
}
```
The second slice is necessary because a `[]chan T` isn't a `[]<-chan T`, even though each single channel converts. And the question: a caller that reads only the first channel gets one value and is then stuck, because the goroutine is waiting for a reader of the second. The slowest reader sets the speed for all. That's why the test reads all channels at the same time.
</details>

## Recap

- `go f()` starts a goroutine. When `main` returns, all of them are gone.
- Wait with `wg.Go(…)` and `wg.Wait()`, never with `time.Sleep`.
- Unbuffered: sender and receiver meet. Buffered: a send blocks only when the buffer is full.
- The sender closes. With several senders, an extra goroutine waits and closes.
- Send on a closed channel: panic. Receive from a closed one: zero value and `false`. A nil channel blocks forever.
- The order of arrival is random. Use an index or sort.
- Errors travel with the result. A panic in a goroutine ends the program.
- A deadlock is a circle of waiting. The runtime reports it only if everybody is asleep.

## Go deeper

- [A Tour of Go: Concurrency](https://go.dev/tour/concurrency/1) — goroutines and channels in the browser, with small exercises.
- [Share Memory By Communicating](https://go.dev/blog/codelab-share) — the idea behind channels, with a complete example.
- [Effective Go: Concurrency](https://go.dev/doc/effective_go#concurrency) — idioms by the authors of the language.
- [Why goroutines instead of threads?](https://go.dev/doc/faq#goroutines) — the short official answer, including the size of the stack.
- [Concurrency is not parallelism](https://go.dev/blog/waza-talk) — the famous talk by Rob Pike.
- [Channel Axioms](https://dave.cheney.net/2014/03/19/channel-axioms) — the four rules for nil and closed channels, each with a small program.
- [What color is your function?](https://journal.stuffwithstuff.com/2015/02/01/what-color-is-your-function/) — why `async` splits a language in two, and why Go doesn't have the problem.

**Next:** [lesson 04 — Select, context and concurrency patterns](04_select_context_and_concurrency_patterns.md).
