# Scheduler and garbage collector — what the runtime does while your program runs

**13 · Go › Advanced · Lesson 01** · ~80 min · Level: Core · Prerequisites: [Goroutines and channels](../02-intermediate/03_goroutines_and_channels.md), [Sync and the memory model](../02-intermediate/05_sync_and_the_memory_model.md), [Python: threads, processes and the GIL](../../01-python/03-advanced/08_concurrency_threads_processes_gil.ipynb), [CPU scheduling](../../02-core-cs/02-operating-systems/04_cpu_scheduling.md) · updated: 2026-12-31

> **Run the example** (from `13-go/code`): `go run ./examples/a01...`, and its benchmarks: `go test -run '^$' -bench . ./examples/a01...`
> **Check your exercises:** `go test ./exercises/a01...`, one exercise only: `go test ./exercises/a01... -run TestSweep` · solutions in `code/solutions/a01_scheduler_and_garbage_collector/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Explain how the runtime spreads goroutines over threads, with the letters G, M and P.
- Say what happens when a goroutine calculates for a long time, waits for the network, or blocks in a system call.
- Explain why a stack in Go can grow, and what happens at the limit.
- Predict `GOMAXPROCS`, also in a container with a CPU limit.
- Describe mark and sweep in plain words, and why the program runs on in the meantime.
- Tune memory against CPU time with `GOGC` and `GOMEMLIMIT`, and read a line of `gctrace`.

## Big picture

Every Go binary contains a small manager: the **runtime**. It isn't a virtual machine, since your code is ordinary machine code. But it decides which goroutine runs where, and it finds memory that nobody uses any more. You need to know this when a service is slow in a container, when memory grows, or when an interviewer asks.

Think of a restaurant kitchen. The **orders** are the goroutines, and there may be hundreds. The **cooks** are the threads. The **stoves** are the processors, and nobody can cook without one. And somebody clears the tables while guests are still eating at others. That's the garbage collector.

| | Who decides what runs next? | Who frees memory? |
|---|---|---|
| CPython | the operating system, plus the GIL | reference counting, plus a collector for cycles |
| asyncio | the event loop, at each `await` | the same |
| Rust | the operating system; with `async`, a library such as Tokio | the compiler inserts the calls |
| Go | the runtime, at any time | the runtime, next to your program |

## 1. G, M and P

The scheduler has three kinds of parts ([comment in the source](https://go.dev/src/runtime/proc.go)):

- **G**, a goroutine: its stack, and the place where it goes on.
- **M**, a machine: a thread of the operating system.
- **P**, a processor: the permission to run Go code, together with a queue of goroutines that are ready.

An M needs a P to run a G. There are exactly `GOMAXPROCS` many P, so at most that many goroutines run at the same moment.

```mermaid
flowchart TD
    GQ["global queue<br/>G9, G10"]
    subgraph P0["P0 with its queue"]
        Q0["G2, G3, G4"]
    end
    subgraph P1["P1 with its queue"]
        Q1["empty"]
    end
    M0["thread M0<br/>runs G1"] --- P0
    M1["thread M1<br/>looks for work"] --- P1
    GQ -. "sometimes" .-> P0
    P0 == "P1 steals half" ==> P1
    N["network poller<br/>G5, G6 are waiting"] -. "when data arrives" .-> P1
```

**Reading the diagram:** each P has its own queue, so the threads rarely get in each other's way. If a P has nothing to do, it looks in the global queue and asks the network poller. If that brings nothing, it **steals half** of the queue of another P.

```go
const n = 10_000
before := metric(stackBytes)
stop := make(chan struct{})
var wg sync.WaitGroup
for range n {
	wg.Go(func() { <-stop })
}
fmt.Println("goroutines:", runtime.NumGoroutine())
fmt.Println("fewer than 50 threads:", metric(threads) < 50)
fmt.Println("KB of stack for each:", (metric(stackBytes)-before)/n/1024)
```

```text
goroutines: 10001
fewer than 50 threads: true
KB of stack for each: 2
```

**What just happened:** ten thousand goroutines wait, and a handful of threads is enough. `metric` is a helper of the example that reads one number from the package `runtime/metrics`. (The number of threads is there since Go 1.26.)

What does this save? Two goroutines pass a ball back and forth. In the second version, `runtime.LockOSThread` ties each of them to its own thread, so the operating system has to switch:

| One round, two switches | Time |
|---|---|
| goroutines | 264 ns |
| the same, each tied to a thread | 10,970 ns |

(Median of six runs of `BenchmarkSwitch`, 31 December 2026, on the author's machine, a laptop with an i5-1335U.) A switch between goroutines stays inside the program.

## 2. Nobody keeps the processor

What if a goroutine never waits? Here there's only **one** P, and the goroutine calculates in an endless loop:

```go
old := runtime.GOMAXPROCS(1) // one P: only one goroutine can run at a time
defer runtime.GOMAXPROCS(old)

var stop atomic.Bool
rounds := 0
done := make(chan struct{})
go func() {
	defer close(done)
	for !stop.Load() { // never waits, never calls a function
		rounds++
	}
}()
time.Sleep(time.Millisecond) // main gives its P away
fmt.Println("main is back")
stop.Store(true)
<-done
```

```text
main is back
```

**What just happened:** `main` wanted to sleep for 1 ms and came back after about 14 ms. The loop had the only P. A thread that belongs to the runtime noticed that the same goroutine had been running for more than 10 ms, and sent a signal to its thread. The loop was stopped in the middle, and `main` got the P. This is **preemption**.

It works like this [since Go 1.14](https://go.dev/doc/go1.14#runtime). Before, a goroutine could only be stopped at a function call. You can bring the old behaviour back with `GODEBUG=asyncpreemptoff=1`. I tried it, and the program hung until I ended it.

In asyncio, one long calculation without `await` stops the whole event loop. In Go you never have to write "let the others run".

## 3. Waiting costs nothing, blocking costs a thread

A goroutine that waits for a channel, a mutex, a timer or the network is put aside, and its thread takes the next one. For the network, the runtime asks the operating system for a message when data arrives (`epoll` on Linux). This part is the **network poller**: the event loop that you know from asyncio, hidden behind code that looks as if it blocked.

Other system calls really do block, for example reading a file from a disk, or a C function. The thread is stuck. So the runtime takes the P away from it and gives it to another thread, or starts a new one:

```text
200 goroutines wait for a pipe, fewer than 20 new threads: true
200 goroutines block in a system call, at least 180 new threads: true
```

**What just happened:** both halves read from 200 empty pipes. The first half used `os.Pipe`, which works with the poller. The second half called `read` directly through the package `syscall`, and every goroutine took a whole thread with it. So 10,000 open network connections are fine, but limit how many goroutines read files or call C at the same time. At 10,000 threads the runtime stops the program.

## 4. Stacks that grow

A thread normally gets a fixed stack, on Linux often 8 MB. If it's full, the program crashes. A goroutine starts with 2 KB. (Since Go 1.19 the start size follows the average of the program, so it can be more.) If that isn't enough, the runtime allocates a stack of twice the size, **copies** everything and corrects the pointers into it:

```go
x := 42
before := uintptr(unsafe.Pointer(&x)) // the address as a plain number
fmt.Println("depth:", depth(1_000_000))
after := uintptr(unsafe.Pointer(&x))
fmt.Println("x is still", x, "and has moved:", before != after)
```

```text
depth: 1000000
x is still 42 and has moved: true
```

**What just happened:** `depth` called itself a million times. Python gives up at 1,000 by default, and in Rust a simple function of this kind may overflow the stack. Here the stack grew step by step, and `x` moved with it. (`unsafe.Pointer` only serves to show the address.) For a recursive DFS on LeetCode, you hardly ever have to think about depth.

There's a limit, 1 GB on 64-bit systems. An endless recursion ends like this, and no `recover` helps:

```console
runtime: goroutine stack exceeds 1000000000-byte limit
fatal error: stack overflow
```

## 5. `GOMAXPROCS` and containers

By default, `GOMAXPROCS` is the number of logical processors. In a container that used to be a trap. A service with a limit of 2 CPUs on a machine with 64 processors ran 64 threads, used up its CPU time for the period in a few milliseconds, and was then **paused** by the kernel until the next period.

[Since Go 1.25](https://go.dev/blog/container-aware-gomaxprocs) the runtime reads the CPU limit of the container (on Linux). You can try this without a container, because `systemd-run` can set the same limit. A tiny program `t` prints `runtime.NumCPU()` and `runtime.GOMAXPROCS(0)`, where 0 means "don't change it":

```console
$ ./t
12 12
$ systemd-run --user --scope -q -p CPUQuota=350% ./t
12 4
$ systemd-run --user --scope -q -p CPUQuota=50% ./t
12 2
```

**What just happened:** 3.5 processors were rounded up to 4. Half a processor became 2, because the runtime [never goes below 2](https://pkg.go.dev/runtime#GOMAXPROCS) on account of a limit. If the limit changes while the program runs, the value follows. In Kubernetes, the runtime looks at the CPU **limit**, not at the CPU *request*. And the new rule needs `go 1.25` or higher in `go.mod`.

## 6. Mark and sweep

Now the second job. How does the runtime know that nobody needs a value any more? It starts at the **roots**, which are the global variables and the stacks of all goroutines, and follows every pointer.

1. **Mark:** everything it can reach gets a mark.
2. **Sweep:** everything without a mark is free and can be used again.

Cycles are no problem:

```go
a, b := &node{}, &node{}
a.next, b.next = b, a // a cycle: each one points to the other
watch := weak.Make(a) // since Go 1.24: knows a, but doesn't keep it alive

runtime.GC()
fmt.Println("a is still there:", watch.Value() != nil)
runtime.KeepAlive(a) // the last use of a and b

runtime.GC()
fmt.Println("a is still there:", watch.Value() != nil)
```

```text
a is still there: true
a is still there: false
```

**What just happened:** a and b point to each other, so with reference counts alone neither would ever reach 0. In Rust, two `Rc` like this leak, and CPython needs its extra collector. Go doesn't ask "who points to it?" but "can I get there from a root?". After the last use of `a`, the answer was no.

**Your program runs on during marking.** But what if it moves a pointer while the collector is walking? It could take the only pointer to a value out of a corner that hasn't been visited, and store it in one that has. The value would look unused. So while marking is on, every write of a pointer to the heap goes through a small extra piece of code, the **write barrier**. It tells the collector about the old and the new value. Only two very short pauses are left, one at the start and one at the end of marking, in which all goroutines stand still.

The collector doesn't move values, so an address on the heap stays valid. And a goroutine that allocates very fast during marking has to help with it. This is called *assist*, and it's how a collection can slow down a request.

## 7. `GOGC`: when does the next one start?

A collection costs about the same whether there's a lot of garbage or little, because marking visits what is **in use**. So it pays to wait until enough garbage has gathered. `GOGC` says how much, in percent of the memory in use. The default is 100, which means: let the heap double, then collect.

```text
in use: 100 MB
GOGC=50  live 105 MB, next collection at 159 MB
GOGC=100 live 105 MB, next collection at 212 MB
GOGC=400 live 105 MB, next collection at 530 MB
```

**What just happened:** after each `runtime.GC()` the example asked for the goal. 105 MB are in use: our 100, and a few that belong to the runtime. With 50 the heap may grow by half, with 400 by four times. The formula from the [guide](https://go.dev/doc/gc-guide):

*goal = live heap + (live heap + roots) · GOGC / 100*

So `GOGC` trades memory for CPU time. The folder `garbage` in the example has a program for this. It keeps 50 MB in use and produces about 1.9 GB of garbage:

```console
$ go build -o garbage ./examples/a01.../garbage
$ GOGC=400 ./garbage
1.53 s, 11 collections, 290 MB of memory, collector: 0.24 s CPU + 0.53 s on idle processors
```

| Setting | Time | Collections | Memory | CPU of the collector | … on idle processors |
|---|---|---|---|---|---|
| `GOGC=50` | 1.85 s | 98 | 93 MB | 1.8 s | 4.2 s |
| `GOGC=100` (default) | 1.52 s | 46 | 119 MB | 0.8 s | 2.0 s |
| `GOGC=400` | 1.53 s | 11 | 290 MB | 0.3 s | 0.5 s |
| `GOGC=off GOMEMLIMIT=300MiB` | 1.48 s | 9 | 299 MB | 0.2 s | 0.5 s |
| `GOGC=off GOMEMLIMIT=80MiB` | 2.92 s | 149 | 85 MB | 3.6 s | 8.0 s |

(Median of three runs with 12 logical processors, 31 December 2026, on the author's machine.)

**What this means:** between 100 and 400 the time hardly changed. This program uses one goroutine, so the collector had eleven idle processors to itself. With `GOMAXPROCS=1` the difference became visible: 3.1 s with `GOGC=100` and 2.0 s with 400. Look at your collector in an environment like the real one.

## 8. `GOMEMLIMIT`: a brake

`GOGC` alone has a weakness. If 300 MB are in use, the goal is 600 MB. In a container with 512 MB, the kernel kills the program, although a collection would have helped. [Since Go 1.19](https://go.dev/doc/go1.19#runtime) you can set an upper limit: `GOMEMLIMIT=450MiB`. As soon as the memory of the runtime comes close to it, the collector works more often, whatever `GOGC` says. Even with `GOGC=off`:

```text
no limit, collections: 0
limit of 100 MiB, at least one collection: true
```

The limit is **soft**. The last row of the table shows what happens if it's too close to what the program really needs: 149 collections and twice the time. To keep the program going, the collector takes at most about half of the CPU time, and then rather goes over the limit.

A good start for a service in a container: leave `GOGC` at 100, and set `GOMEMLIMIT` to about 90% of the memory limit. The rest is for things that the runtime doesn't count, such as memory of C libraries. The guide advises against a limit if you don't control the environment, for example in a command-line tool.

## 9. Reading `gctrace`

`GODEBUG=gctrace=1` prints one line for each collection. No change to the program is needed:

```console
$ GODEBUG=gctrace=1 ./garbage
gc 14 @0.357s 4%: 0.019+6.4+0.018 ms clock, 0.22+0.053/18/46+0.22 ms cpu, 92->95->51 MB, 101 MB goal, 0 MB stacks, 0 MB globals, 12 P
```

| Part | Meaning |
|---|---|
| `gc 14 @0.357s 4%` | collection number 14, 0.357 s after the start; so far 4% of the CPU time went to the collector |
| `0.019+6.4+0.018 ms clock` | pause, marking next to the program, pause |
| `0.22+0.053/18/46+0.22 ms cpu` | the same in CPU time; in the middle: assist / background / idle processors |
| `92->95->51 MB` | heap at the start of marking, at the end, and what of it is in use |
| `101 MB goal` | the goal from section 7 |
| `12 P` | `GOMAXPROCS` |

**What just happened:** the program stood still for 0.019 + 0.018 = 0.037 ms. Marking took 6.4 ms, but ran at the same time. 51 MB are in use, so the next goal is about 102 MB. Look at three things: does the third number of the heap rise from line to line (a leak)? Is the percentage high (more than about 10)? Is the assist number large (goroutines have to help)?

In a running service, the same numbers come from `runtime/metrics`.

## 10. What makes a collection expensive, and Green Tea

Marking follows pointers. Memory without pointers isn't even looked at. One full collection with 80 MB in one slice:

| In use | One collection |
|---|---|
| `[]int` with 10 million numbers | 0.12 ms |
| `[]*int` with 10 million pointers to numbers | 24 ms |

(Median of six runs of `BenchmarkCollect`, 31 December 2026, on the author's machine.) A factor of 200. So the best tuning isn't a setting, but fewer pointers and fewer allocations. That's the subject of [Memory layout and performance](02_memory_layout_and_performance.md).

Why are pointers slow? The old collector jumped from object to object, wherever the pointers led. Most jumps went to memory that wasn't in the cache, and usually at least 35% of the marking time was spent waiting for it ([blog post](https://go.dev/blog/greenteagc)). The **Green Tea** collector, the default since Go 1.26, keeps a list of **pages** (8 KB) instead of single objects. While a page waits in the list, more marks for the same page gather, and then it's scanned in one go, from start to end. On newer x86 processors it uses vector instructions for that. The release notes expect 10 to 40% less work for programs that use the collector a lot.

In Go 1.27.5 you can still build with the old one (`GOEXPERIMENT=nogreenteagc`), so I compared them. The benchmark with the pointers above took 72 ms with the old collector and 24 ms with the new. There the values lie next to each other, which is the ideal case. The program `garbage` with one processor needed 1.32 s and 1.15 s for the collector. That's 13% less, and closer to what you can expect.

## From Python and Rust

| Question | Python | Rust | Go |
|---|---|---|---|
| How many run at the same moment? | one per process with the GIL; more in the free-threaded build | as many as threads | `GOMAXPROCS` |
| Can a long calculation block others? | threads: no; asyncio: yes | threads: no; Tokio: yes, up to one per worker thread | no, preemption after about 10 ms |
| Function that blocks | `asyncio.to_thread(f)` | `spawn_blocking(f)` | just call it |
| Depth of recursion | 1,000 by default | the stack of the thread, fixed | up to 1 GB of stack |
| When is memory freed? | when the count reaches 0; cycles later | at the end of the scope | some time after the last use |
| Cycles | extra collector | `Rc` leaks, use `Weak` | no problem |
| Close files, unlock | `with` | `Drop` | `defer`; never leave it to the collector |
| Settings | `gc.set_threshold`, `gc.freeze` | none | `GOGC`, `GOMEMLIMIT` |

**The shift from Python.** Reference counting frees most things at once, so many scripts rely on "the file is closed when `f` disappears". In Go you don't know when a collection comes, or whether one comes at all. Memory is the collector's job. Files, connections and locks are yours.

**The shift from Rust.** "No runtime" means in Rust: nothing runs that you didn't write or add as a crate. Memory is freed at a known place, and there are no pauses. Go gives that up and takes work off you in return: no `Arc`, no lifetimes, no choice of an executor, and cyclic graphs are easy. The pauses are usually far below a millisecond. The real price is the CPU time for marking, and about twice the memory.

## Visualize it

The life of a goroutine, from the point of view of the scheduler:

```mermaid
stateDiagram-v2
    [*] --> Runnable: go f()
    Runnable --> Running: a P takes it
    Running --> Runnable: preempted after 10 ms
    Running --> Waiting: channel, mutex, network
    Waiting --> Runnable: value or data arrives
    Running --> Syscall: blocking system call
    Syscall --> Runnable: call returns, no P is free
    Syscall --> Running: call returns, a P is free
    Running --> [*]: f returns
```

**Reading the diagram:** only *Running* needs a P, and only *Running* and *Syscall* need a thread. All other goroutines are just a bit of memory. If you see thousands of goroutines in a stack dump, their state tells you what's going on: `chan receive` and `IO wait` are harmless, `runnable` in large numbers means that the processors can't keep up.

## Common mistakes

- **Calling `runtime.GC()` in normal code** "to be safe". It costs a full collection and blocks the caller. → Leave it to the runtime. Tests and benchmarks are the exception.
- **Setting `GOGC=off` without a limit.** The heap grows until the kernel ends the program. → Only together with `GOMEMLIMIT`, and only if you control the environment.
- **`GOMEMLIMIT` equal to the container's limit.** Memory outside the runtime has no room. → About 90%.
- **Believing that the variable must be set to `nil`** at the end of a function. The collector knows the last use. → Setting `nil` helps only for things that live on: fields, global variables, elements of a slice. That's exercise 4.
- **Reading the memory in `top` as "in use".** The heap contains garbage up to the next goal. → Look at the live heap, the third number in `gctrace`.
- **Setting `GOMAXPROCS` higher for more speed.** For calculations, more threads than processors only cost switches. For waiting you don't need any. → Leave the default.
- **Freeing files or connections with a finalizer or `runtime.AddCleanup`.** Nobody promises when it runs, or if. → `defer f.Close()`.

## Interview corner

**Q1. Explain the GMP model.**

<details><summary>Answer</summary>

G is a goroutine, M a thread of the operating system, P a processor in the sense of "permission to run Go code" with its own queue of runnable goroutines. An M must hold a P to run a G, and there are `GOMAXPROCS` many P. A P without work looks in the global queue and the network poller, and then steals half of another P's queue. If an M blocks in a system call, its P moves on to another M. The separate P makes this possible: the queue doesn't get stuck with the thread.
</details>

**Q2. What happens when a goroutine runs an endless loop without function calls?**

<details><summary>Answer</summary>

Since Go 1.14 it's preempted: a monitoring thread sees that it has been running for more than 10 ms and sends a signal to its thread, which stops the goroutine at a safe point. Others get their turn. The loop still uses up its share of a processor. Before 1.14, such a loop could block one P forever and hold up the garbage collector, which has to stop everybody for a moment.
</details>

**Q3. How can Go serve 100,000 connections with a few threads, although the code looks blocking?**

<details><summary>Answer</summary>

`conn.Read` tries to read. If there's no data, the runtime parks the goroutine and registers the connection with the network poller (epoll, kqueue, IOCP). The thread runs another goroutine. When data arrives, the poller makes the goroutine runnable again. So it's the technique of an event loop, but the state is kept in the goroutine's stack and not in callbacks or futures.
</details>

**Q4. How does Go's garbage collector work, and does it stop the program?**

<details><summary>Answer</summary>

It's a concurrent mark-and-sweep collector. It doesn't move objects and isn't generational. Starting at the roots (globals and stacks), it marks everything reachable, while the program runs on. A write barrier reports changed pointers. Two short pauses frame the marking phase, usually well below a millisecond, and they don't grow with the size of the heap. Sweeping also happens next to the program. Since Go 1.26 the marking works page by page (Green Tea).
</details>

**Q5. What do `GOGC` and `GOMEMLIMIT` do, and how would you set them in a container with 1 GB?**

<details><summary>Answer</summary>

`GOGC` sets how much the heap may grow relative to the memory in use before the next collection: 100 means it doubles. `GOMEMLIMIT` is a soft upper limit for all memory of the runtime, and makes the collector work harder when it comes near. In the container: `GOMEMLIMIT=900MiB` and `GOGC=100`. If there's plenty of room, a higher `GOGC` saves CPU time. If the live heap is close to the limit, no setting helps, and the program must use less.
</details>

**Q6. A Go service in Kubernetes has slow outliers, although the CPU use is only 40%. What do you check?**

<details><summary>Answer</summary>

Throttling. If `GOMAXPROCS` is the number of processors of the node and the CPU limit is much smaller, the threads use up the time of a period (typically 100 ms) early, and the kernel stops them for the rest. I'd check the throttling metrics of the container, and the `go` line in `go.mod` (since 1.25 the limit is read automatically). Then `gctrace`, because parallel marking also causes such peaks.
</details>

## Exercises

Open `code/exercises/a01_scheduler_and_garbage_collector/exercises.go`. All tests fail at the start.

### Exercise 1 — the next goal (easy)

`NextGC(liveMB, rootsMB, gogc, limitMB)` calculates the goal from section 7. With a limit, the goal can't be higher than the limit. `gogc` is -1 for `GOGC=off`, and `limitMB` is 0 for "no limit". If both are missing, the answer is -1.

<details><summary>Solution</summary>

```go
func NextGC(liveMB, rootsMB, gogc, limitMB int) int {
	goal := -1
	if gogc >= 0 {
		goal = liveMB + (liveMB+rootsMB)*gogc/100
	}
	if limitMB > 0 && (goal < 0 || goal > limitMB) {
		goal = limitMB
	}
	return goal
}
```
The case "300 MB in use, limit 400" shows the brake: without the limit, the goal would be 600. (The real runtime subtracts other memory from the limit, such as stacks, and never sets the goal below what is in use.)
</details>

### Exercise 2 — how many processors? (easy)

`MaxProcs(cpus, limit)` gives the default that the runtime chooses since Go 1.25. Section 5 has all the rules.

<details><summary>Solution</summary>

```go
func MaxProcs(cpus int, limit float64) int {
	if limit <= 0 {
		return cpus
	}
	return min(cpus, max(2, int(math.Ceil(limit))))
}
```
Rounding up lets the program use its whole limit. With `min` on the outside, a machine with one processor stays at 1.
</details>

### Exercise 3 — a collector in twenty lines (medium)

The heap is a map: for each object, the names of the objects that it points to. `Sweep(heap, roots)` returns the names of all objects that are freed, sorted. Mind the cycles.

<details><summary>Solution</summary>

```go
func Sweep(heap map[string][]string, roots []string) []string {
	marked := map[string]bool{}
	work := slices.Clone(roots)
	for len(work) > 0 {
		name := work[len(work)-1]
		work = work[:len(work)-1]
		if marked[name] {
			continue
		}
		marked[name] = true
		work = append(work, heap[name]...)
	}
	var free []string
	for name := range heap {
		if !marked[name] {
			free = append(free, name)
		}
	}
	slices.Sort(free)
	return free
}
```
Marking is a depth-first search with several starting points. The check `marked[name]` ends the walk in cycles. The cost depends on the objects in use and their pointers, not on the garbage. The real collector does the same with bits instead of a map, and with many workers.
</details>

### Exercise 4 — a stack that doesn't let go (medium)

`Stack.Pop` returns the right values, but the memory of the popped values isn't freed. The test proves it with a weak pointer. Find the reason and repair it with one line.

<details><summary>Solution</summary>

```go
last := len(s.items) - 1
top := s.items[last]
s.items[last] = zero // or the array keeps the value alive
s.items = s.items[:last]
return top, true
```
`s.items[:last]` only makes the slice shorter. The array behind it still holds the pointer, and the collector looks at the whole array, not at the length of your slice. For `[]int` it wouldn't matter. `slices.Delete` clears the freed places for you, for exactly this reason.
</details>

### Exercise 5 — play the scheduler (hard)

`Ticks(queues)` simulates processors that steal work. The exact rules are in the comment above the function. Return the number of ticks until all jobs are done. Don't change the input.

<details><summary>Solution</summary>

```go
func Ticks(queues [][]int) int {
	waiting := make([][]int, len(queues))
	for p, q := range queues {
		waiting[p] = slices.Clone(q)
	}
	left := make([]int, len(queues)) // ticks left of the current job
	for tick := 0; ; tick++ {
		busy := false
		for p := range waiting {
			if left[p] == 0 {
				if len(waiting[p]) == 0 {
					steal(waiting, p)
				}
				if len(waiting[p]) == 0 {
					continue
				}
				left[p], waiting[p] = waiting[p][0], waiting[p][1:]
			}
			left[p]--
			busy = true
		}
		if !busy {
			return tick
		}
	}
}

// steal moves half of the longest queue to processor p.
func steal(waiting [][]int, p int) {
	victim := 0
	for q := range waiting {
		if len(waiting[q]) > len(waiting[victim]) {
			victim = q
		}
	}
	n := (len(waiting[victim]) + 1) / 2
	waiting[p] = slices.Clone(waiting[victim][:n])
	waiting[victim] = waiting[victim][n:]
}
```
Look at the test case "bad luck": one job of 6 ticks comes last, and the second processor can't help with it. Stealing spreads **jobs**, it can't split one. So cut large calculations into pieces. The real scheduler picks its victims at random instead of searching for the longest queue.
</details>

## Recap

- G is a goroutine, M a thread, P the permission to run Go code. There are `GOMAXPROCS` many P.
- A P without work steals half of another queue. After about 10 ms a goroutine is preempted.
- Waiting for channels, timers and the network needs no thread. A blocking system call does.
- Stacks start at 2 KB and grow by copying, up to 1 GB.
- Since Go 1.25, `GOMAXPROCS` follows the CPU limit of the container.
- The collector marks what can be reached from the roots, next to the running program. Its cost depends on the memory in use and the pointers in it.
- `GOGC` trades memory for CPU time. `GOMEMLIMIT` is a soft upper limit.
- Memory is the collector's job. Files, connections and locks are yours.

## Go deeper

- [A Guide to the Go Garbage Collector](https://go.dev/doc/gc-guide) — the official guide, with sliders for `GOGC` and the memory limit.
- [The Green Tea Garbage Collector](https://go.dev/blog/greenteagc) — how it works, in pictures (October 2025).
- [Container-aware GOMAXPROCS](https://go.dev/blog/container-aware-gomaxprocs) — throttling and the new default, explained by its authors.
- [Getting to Go: The Journey of Go's Garbage Collector](https://go.dev/blog/ismmkeynote) — why Go chose short pauses over everything else (2018).
- [Package runtime](https://pkg.go.dev/runtime#hdr-Environment_Variables) — all environment variables and `GODEBUG` settings, including the format of `gctrace`.
- [The scheduler in the source code](https://go.dev/src/runtime/proc.go) — the long comment at the top is readable and honest about the difficult parts.
- [Scheduling In Go: Part II](https://www.ardanlabs.com/blog/2018/08/scheduling-in-go-part2.html) — GMP with many drawings; from 2018, so before preemption by signals.

**Next:** [lesson 02 — Memory layout and performance](02_memory_layout_and_performance.md).
