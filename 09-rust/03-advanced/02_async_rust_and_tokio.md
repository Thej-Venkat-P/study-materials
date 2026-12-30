# Async Rust and Tokio — thousands of waiting jobs on a handful of threads

**09 · Rust › Advanced · Lesson 02** · ~75 min · Level: Core · Prerequisites: [Lesson 01 — Concurrency: threads and channels](01_concurrency_threads_and_channels.md), [Lesson 06 — Ownership](../01-basics/06_ownership.md), [Lesson 02 — Traits](../02-intermediate/02_traits.md), [Lesson 11 — Error handling](../01-basics/11_error_handling.md) · updated: 2026-11-13

> **Run the example:** `cargo run -p examples --bin a02_async_rust_and_tokio` (from `09-rust/code`). It uses the `tokio` crate (version 1.54.1 when this lesson was written) and talks only to itself on `127.0.0.1`.
> **Check your exercises:** `cargo test -p exercises async_rust_and_tokio` · solutions in `code/solutions/src/async_rust_and_tokio.rs` (`cargo test -p solutions`)

## What you'll learn

- Explain what a **future** is, why it must be **polled**, and what `.await` does at a pause point.
- Write `async fn` and `async` blocks, and say why they do nothing until awaited.
- Start concurrent work with **`tokio::spawn`**, and combine futures with **`join!`**, **`select!`** and **`timeout`**.
- Explain why blocking inside async code is a bug, and fix it with `spawn_blocking`.
- Read the compile errors for a forgotten `.await`, a borrowed variable in a task, and a non-`Send` value held across an `.await`.
- Build a **TCP echo server** and client that run inside one program.
- Map Python's `asyncio` ideas onto Tokio, and say where they differ.

## Big picture

[Lesson 01](01_concurrency_threads_and_channels.md) gave each job its own **thread**. Threads are great for computation, but they are heavy for *waiting*: a server with 10 000 connected clients does not want 10 000 operating-system threads, each with its own stack, doing nothing but waiting for bytes to arrive. **Async** solves this by letting one thread juggle many jobs: when a job has to wait, it says "wake me when the data is here" and the thread moves on to another job.

An everyday picture: a single waiter in a café. A thread-per-customer café hires one waiter for each table, and most of them stand idle. An async café has one waiter who takes an order, hands it to the kitchen, and while the kitchen works, serves the next table. The waiter is never idle while there is something to do, and never *blocks* waiting at one table.

| | Threads (lesson 01) | Async tasks (this lesson) |
|---|---|---|
| Good at | CPU-heavy work | Lots of waiting: network, timers, disk |
| Cost per job | An OS thread (stack of kilobytes to megabytes) | A small heap object (often hundreds of bytes) |
| Switching | The OS pre-empts threads at any moment | A task yields only at `.await` points (**cooperative**) |
| Who schedules | The operating system | A **runtime** library (Tokio) |
| Danger | Data races (the compiler stops these) | Blocking the runtime (the compiler cannot stop this) |

Rust's `std` defines the *language feature* (`async`, `await`, the `Future` trait) but ships **no runtime**. You pick one as a crate; **Tokio** is the most widely used (as of November 2026). This is a deliberate design choice: Rust async has no cost for programs that do not use it, and different programs can choose different runtimes.

```mermaid
flowchart LR
    A["Task 1: waits for a socket"] --> R{"Runtime on one worker thread"}
    B["Task 2: waits for a timer"] --> R
    C["Task 3: ready to compute"] --> R
    R -->|"polls whichever is ready"| T["CPU"]
    IO["OS: I/O and timer events"] -->|"wake the waiting task"| R
```

## 1. A future is a state machine that you poll

A **future** is a value that stands for a computation that may not have finished. The whole feature rests on one trait from `std`:

```rust
pub trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```

`poll` asks "are you done yet?" and gets one of two answers: `Poll::Ready(value)` or `Poll::Pending`. A pending future promises to arrange a **wake-up** through the `Waker` stored in the `Context`; until it calls `wake`, nobody needs to poll it again. (`Pin` is a wrapper that stops the future from being moved in memory while it is being polled; you rarely write it yourself, so treat it as a ticket you pass along.)

Normally the runtime does the polling. To see the mechanism, we do it by hand with a toy future that needs a few polls before it is ready:

```rust
struct Countdown(u32);

impl Future for Countdown {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.0 == 0 {
            Poll::Ready("liftoff")
        } else {
            self.0 -= 1;
            cx.waker().wake_by_ref(); // "poll me again soon"
            Poll::Pending
        }
    }
}

let mut cx = Context::from_waker(Waker::noop());
let mut fut = Box::pin(Countdown(2));
for attempt in 1..=3 {
    match fut.as_mut().poll(&mut cx) {
        Poll::Pending => println!("  poll {attempt}: Pending"),
        Poll::Ready(v) => println!("  poll {attempt}: Ready({v})"),
    }
}
```

```text
== 1. a future is a state machine you poll ==
  poll 1: Pending
  poll 2: Pending
  poll 3: Ready(liftoff)
```

**What just happened:** the future carries its own little state (the counter). Each `poll` moves it one step; the first two return `Pending` after telling the waker "poll me again", and the third returns `Ready`. We used `Waker::noop()` (a waker that does nothing, stable since Rust 1.85) because we are the "runtime" and simply poll again in a loop. A real runtime parks the task until the waker fires, and a real future arranges for something (a timer, the network card) to fire it.

An `async fn` is the compiler writing such a state machine for you: every `.await` is a point where the function can return `Pending` and later resume exactly where it stopped, with its local variables saved inside the future.

## 2. `async fn` and `.await`: lazy until awaited

```rust
async fn slow_double(n: u32, ms: u64) -> u32 {
    sleep(Duration::from_millis(ms)).await;
    n * 2
}

let pending = slow_double(21, 1);
println!("  future created, nothing has run yet");
println!("  awaited: {}", pending.await);
```

```text
== 2. async fn is lazy until awaited ==
  future created, nothing has run yet
  awaited: 42
```

**What just happened:** calling `slow_double(21, 1)` did not sleep and did not compute anything; it built a future value. Only `.await` drove it. This is the single most important rule: **futures are lazy; they do nothing unless something polls them.** `.await` means "poll this future, and if it is `Pending`, pause *me* (the surrounding async function) and let the runtime run something else".

`.await` is only allowed inside `async` code, and the compiler will tell you if you forget the `.await` too:

```rust
async fn fetch_number() -> u32 {
    42
}

#[tokio::main]
async fn main() {
    let n: u32 = fetch_number();
    println!("{}", n + 1);
}
```

```text
error[E0308]: mismatched types
 --> src/main.rs:7:18
  |
7 |     let n: u32 = fetch_number();
  |            ---   ^^^^^^^^^^^^^^ expected `u32`, found future
  |            |
  |            expected due to this
  |
note: calling an async function returns a future
 --> src/main.rs:7:18
  |
7 |     let n: u32 = fetch_number();
  |                  ^^^^^^^^^^^^^^
help: consider `await`ing on the `Future`
  |
7 |     let n: u32 = fetch_number().await;
  |                                ++++++

For more information about this error, try `rustc --explain E0308`.
```

**What the compiler is telling you:** "expected `u32`, found future" is the whole story: the call returned a future, not the number. The note and the `help:` line spell out the fix. When the result is *not* used as a typed value (say you write `fetch_number();` on its own), you get a warning `unused implementer of Future that must be used`, the compiler's way of reminding you that the work never ran.

The mirror-image mistake is awaiting where there is no async context:

```rust
fn main() {
    let s = greet().await;
    println!("{s}");
}
```

```text
error[E0728]: `await` is only allowed inside `async` functions and blocks
 --> src/main.rs:6:21
  |
5 | fn main() {
  | --------- this is not `async`
6 |     let s = greet().await;
  |                     ^^^^^ only allowed inside `async` functions and blocks
```

**What the compiler is telling you:** a normal function has no way to pause and resume, so it cannot `.await`. Something must be the *entry point* of async code, which is what a runtime is for.

## 3. The runtime: `#[tokio::main]`

Futures need an executor to poll them. `#[tokio::main]` is a macro that turns `async fn main` into an ordinary `main` that builds a Tokio runtime and runs your future on it (with the `full` feature set, which this workspace enables). Conceptually:

```rust
fn main() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async { /* your async main body */ });
}
```

By default the runtime is **multi-threaded**: a pool of worker threads (one per core), each polling tasks, with work stealing between them. You can ask for `new_current_thread()` instead, which runs everything on the calling thread (we use it in section 7 on purpose). Tokio also has a bundle of async versions of things that normally block: `tokio::time::sleep`, `tokio::net::TcpStream`, `tokio::sync::mpsc`, `tokio::fs`. Their `std` equivalents would *block the whole thread*; the Tokio versions *yield* instead.

## 4. Tasks: `tokio::spawn`

`.await`ing futures one after another is sequential. To get **concurrency**, hand a future to the runtime as a **task** with `tokio::spawn`. It starts running in the background (on a worker thread) and returns a `JoinHandle` you can await for the result.

```rust
let start = Instant::now();
let handles: Vec<_> = (1..=3)
    .map(|i| tokio::spawn(slow_double(i, 30)))
    .collect();
let mut results = Vec::new();
for h in handles {
    results.push(h.await.unwrap());
}
println!("  results {results:?}");
println!("  3 sleeps of 30 ms took under 90 ms: {}", start.elapsed() < Duration::from_millis(90));
```

```text
== 3. tasks run concurrently ==
  results [2, 4, 6]
  3 sleeps of 30 ms took under 90 ms: true
```

**What just happened:** three tasks each slept 30 ms *at the same time*, so the total was about 30 ms, not 90. We awaited the handles in order, so the results come back in order too. `h.await` returns a `Result`: `Err` if the task panicked or was cancelled, just like `join()` on a thread in [lesson 01](01_concurrency_threads_and_channels.md). (The example prints `true` for a threshold test rather than the exact time, because exact times differ on every run.)

Tasks have two rules, and the compiler enforces both. First, a spawned task may outlive the function that created it, so it cannot borrow local variables:

```rust
let name = String::from("ferris");
let handle = tokio::spawn(async {
    println!("hello {name}");
});
```

```text
error[E0373]: async block may outlive the current function, but it borrows `name`, which is owned by the current function
 --> src/main.rs:4:31
  |
4 |     let handle = tokio::spawn(async {
  |                               ^^^^^ may outlive borrowed value `name`
5 |         println!("hello {name}");
  |                          ---- `name` is borrowed here
  |
  = note: async blocks are not executed immediately and must either take a reference or ownership of outside variables they use
help: to force the async block to take ownership of `name` (and any other referenced variables), use the `move` keyword
  |
4 |     let handle = tokio::spawn(async move {
  |                                     ++++
```

**What the compiler is telling you:** this is the same E0373 as `thread::spawn` in lesson 01, and the cure is the same: `async move`, so the task owns what it uses (clone first if you still need the value).

Second, on the multi-threaded runtime a task may be moved between worker threads at any `.await`, so the future must be **`Send`**, which means everything it keeps alive across an `.await` must be `Send`:

```rust
let handle = tokio::spawn(async {
    let shared = Rc::new(5);
    tokio::time::sleep(Duration::from_millis(1)).await;
    println!("{}", shared);
});
```

```text
error: future cannot be sent between threads safely
   --> src/main.rs:6:18
    |
  6 |       let handle = tokio::spawn(async {
    |  __________________^
  7 | |         let shared = Rc::new(5);
  8 | |         tokio::time::sleep(Duration::from_millis(1)).await;
  9 | |         println!("{}", shared);
 10 | |     });
    | |______^ future created by async block is not `Send`
    |
    = help: within `{async block@src/main.rs:6:31: 6:36}`, the trait `Send` is not implemented for `Rc<i32>`
note: future is not `Send` as this value is used across an await
   --> src/main.rs:8:54
    |
  7 |         let shared = Rc::new(5);
    |             ------ has type `Rc<i32>` which is not `Send`
  8 |         tokio::time::sleep(Duration::from_millis(1)).await;
    |                                                      ^^^^^ await occurs here, with `shared` maybe used later
note: required by a bound in `tokio::spawn`
   --> ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/task/spawn.rs:176:21
    |
174 |     pub fn spawn<F>(future: F) -> JoinHandle<F::Output>
    |            ----- required by a bound in this function
175 |     where
176 |         F: Future + Send + 'static,
    |                     ^^^^ required by this bound in `spawn`
```

**What the compiler is telling you:** the key lines are "future is not `Send` as this value is used across an await" and the arrow at `shared`: an `Rc` was alive when the task might hop to another thread. `Send` is the lesson 01 trait; the bound `F: Future + Send + 'static` on `spawn` is where both rules come from (`'static` forbids borrows, `Send` forbids `Rc`). Fixes: use `Arc` instead of `Rc`, or end the `Rc`'s life (drop it, or put it in an inner block) *before* the `.await`. A `std::sync::MutexGuard` held across an `.await` triggers the same error, which is a good thing: holding a lock while paused is almost always a mistake.

## 5. Combining futures: `join!`, `select!`, `timeout`

You do not always need `spawn`. Several futures can run concurrently *inside one task*:

- **`tokio::join!(a, b)`** runs the futures together and waits for **all** of them, giving a tuple of results (the `asyncio.gather` of Tokio). `tokio::try_join!` stops early at the first `Err`.
- **`tokio::select! { x = a => ..., y = b => ... }`** waits for the **first** branch to finish and **drops the others**.
- **`tokio::time::timeout(dur, fut)`** wraps a future and returns `Err(Elapsed)` if it is not finished in time.

```rust
let (a, b) = tokio::join!(slow_double(1, 10), slow_double(2, 20));
println!("  join! gave ({a}, {b})");
let winner = tokio::select! {
    v = slow_double(1, 10) => format!("fast branch won with {v}"),
    v = slow_double(2, 300) => format!("slow branch won with {v}"),
};
println!("  {winner}");

let quick = timeout(Duration::from_millis(200), slow_double(5, 5)).await;
println!("  quick work: {quick:?}");
let slow = timeout(Duration::from_millis(20), slow_double(5, 500)).await;
println!("  slow work timed out: {}", slow.is_err());
```

```text
== 4. join! waits for all, select! takes the first ==
  join! gave (2, 4)
  fast branch won with 2
== 5. timeouts ==
  quick work: Ok(10)
  slow work timed out: true
```

**What just happened:** `join!` finished after about 20 ms (the slower of the two) and returned both values. `select!` returned the first branch to complete and the 300 ms future was **dropped**. In Rust, dropping a future *cancels* it: it simply stops being polled and its locals are dropped. That is why cancellation is cheap and automatic, and also why a future must be written so that stopping at any `.await` leaves things consistent (this is called *cancel safety*, and the docs of each Tokio method say whether it has it). `timeout` is built the same way: it races your future against a timer, and the loser is dropped. The `Ok(10)` is the success case (`Result<u32, Elapsed>`); the slow call returned `Err(Elapsed)`.

A task that panics does not take the program down; the panic is caught and reported through its handle:

```rust
let boom = tokio::spawn(async {
    if true {
        panic!("task failed");
    }
    1
});
println!("  join error is a panic: {}", boom.await.unwrap_err().is_panic());
```

```text
== 6. a panic in a task is a Result in the parent ==
  join error is a panic: true
```

(The runtime also prints the panic message to standard error, as `thread 'tokio-rt-worker' panicked at ...`; it is not part of the program's output.)

## 6. Channels and limits

Tasks usually need to talk. `tokio::sync::mpsc` is the async cousin of the channel from [lesson 01](01_concurrency_threads_and_channels.md): `send(..).await` and `recv().await` wait *without blocking the thread*. The channel here is **bounded**: with a buffer of 2, a fast producer pauses when the buffer is full, which is called **back-pressure** and protects the program from unbounded memory growth. A **`Semaphore`** hands out a fixed number of permits; it is the standard way to say "at most N of these at once".

```rust
let (tx, mut rx) = mpsc::channel::<u32>(2);
let producer = tokio::spawn(async move {
    for i in 1..=4 {
        tx.send(i * i).await.unwrap(); // waits when the buffer (2) is full
    }
});
let mut got = Vec::new();
while let Some(v) = rx.recv().await {
    got.push(v);
}
producer.await.unwrap();
println!("  received {got:?}");
let gate = std::sync::Arc::new(Semaphore::new(2));
println!("  permits available: {}", gate.available_permits());
let permit = gate.clone().acquire_owned().await.unwrap();
println!("  after one acquire: {}", gate.available_permits());
drop(permit);
println!("  after release: {}", gate.available_permits());
```

```text
== 8. channels and a semaphore ==
  received [1, 4, 9, 16]
  permits available: 2
  after one acquire: 1
  after release: 2
```

**What just happened:** `recv()` returns `None` once every sender is dropped (the producer task ended and dropped `tx`), which ends the `while let` loop, the same idea as the receiver in lesson 01. The permit is released when the `OwnedSemaphorePermit` is dropped; no explicit `release` call exists, which makes it hard to forget.

## 7. Never block the runtime

Cooperative scheduling has one big rule: **a task must not hog its thread.** A task only gives the thread back at an `.await`. If it calls a blocking function (`std::thread::sleep`, a big CPU loop, a synchronous file read) the worker thread is stuck and every other task scheduled on it waits. The compiler cannot see this; it is a performance bug, not a type error. We prove it on a runtime with a single thread:

```rust
let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
// ... inside rt.block_on:
let t = Instant::now();
let blocker = tokio::spawn(async { std::thread::sleep(Duration::from_millis(60)) });
sleep(Duration::from_millis(5)).await;          // wants to wake after 5 ms...
let late = t.elapsed() >= Duration::from_millis(60);

let blocker = tokio::task::spawn_blocking(|| std::thread::sleep(Duration::from_millis(60)));
sleep(Duration::from_millis(5)).await;
let on_time = t2.elapsed() < Duration::from_millis(60);
```

```text
== 7. blocking the executor ==
  std sleep in a task delayed our 5 ms timer past 60 ms: true
  spawn_blocking left the timer on time: true
```

**What just happened:** with `std::thread::sleep` inside a task, the only thread was asleep, so our 5 ms timer could not fire until 60 ms had passed. With `tokio::task::spawn_blocking`, the closure runs on a separate pool of threads reserved for blocking work, and the timer fired on time. (The example moves this runtime onto its own `std::thread` because you may not start one runtime inside another's async context; you will rarely need that in real code.) The rule of thumb: **async code for waiting, `spawn_blocking` (or a thread, or `rayon`) for heavy computation and blocking libraries.**

## 8. A TCP echo server

Everything so far comes together in the "hello world" of network programming: a server that sends back whatever it receives. To keep the lesson runnable offline, the server binds to `127.0.0.1` (the loopback address, visible only to this machine) with port `0`, which tells the operating system "pick any free port"; the client then asks the listener which port it got.

```rust
async fn echo(mut stream: TcpStream) -> std::io::Result<()> {
    let mut buf = [0u8; 64];
    loop {
        let n = stream.read(&mut buf).await?;
        if n == 0 {
            return Ok(()); // the client closed: end of stream
        }
        stream.write_all(&buf[..n]).await?;
    }
}

let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
let addr = listener.local_addr().unwrap();
let server = tokio::spawn(async move {
    let (stream, _) = listener.accept().await.unwrap();
    echo(stream).await.unwrap();
});
let mut client = TcpStream::connect(addr).await.unwrap();
client.write_all(b"hello, async world").await.unwrap();
client.shutdown().await.unwrap(); // tell the server we are done writing
let mut reply = String::new();
client.read_to_string(&mut reply).await.unwrap();
server.await.unwrap();
println!("  echoed back: {reply:?}");
```

```text
== 9. a TCP echo server talking to itself ==
  server is on 127.0.0.1: true
  echoed back: "hello, async world"
```

**What just happened:** the server task waits in `accept().await` (the thread is free meanwhile), then loops: `read` returns how many bytes arrived, and `0` means the client closed its writing side (we triggered that with `shutdown()`), so the server ends. The `?` operator (lesson 11 of the basics) propagates I/O errors out of the async function exactly as in synchronous code. A real server would loop on `accept()` and `tokio::spawn` one `echo` task per connection; ten thousand idle connections then cost ten thousand small futures, not ten thousand threads. Tokio's own tutorial builds a Redis clone this way (linked below).

## From Python

You already know this model if you have used `asyncio` (the [Python asyncio lesson](../../01-python/03-advanced/09_asyncio.ipynb) covers it): an event loop, coroutines, `await`, tasks. The pieces line up closely.

| Python (`asyncio`) | Rust (Tokio) |
|---|---|
| `async def f(): ...` | `async fn f() { ... }` |
| `await x` | `x.await` (postfix) |
| `asyncio.run(main())` | `#[tokio::main]` or `rt.block_on(main())` |
| `asyncio.create_task(coro)` | `tokio::spawn(fut)` |
| `await asyncio.gather(a, b)` | `tokio::join!(a, b)`, or a `JoinSet` for many |
| `asyncio.wait(..., FIRST_COMPLETED)` | `tokio::select!` |
| `asyncio.wait_for(coro, timeout)` | `tokio::time::timeout(dur, fut)` |
| `asyncio.Queue(maxsize=n)` | `tokio::sync::mpsc::channel(n)` |
| `asyncio.Semaphore(n)` | `tokio::sync::Semaphore::new(n)` |
| `asyncio.to_thread(f)` / `run_in_executor` | `tokio::task::spawn_blocking(f)` |
| `asyncio.start_server(...)` | `TcpListener::bind(...)` + `accept()` loop |
| `task.cancel()` raises `CancelledError` inside the task | dropping the future (or `JoinHandle::abort`) stops it at the next `.await` |

**What is the same:** cooperative scheduling at `await` points, one event loop multiplexing many waits, and the same cardinal sin: a blocking call (`time.sleep`, a CPU loop) freezes everything. Python has the same two colours of function, `def` and `async def`, and Rust has them too.

**What differs:**

- **A runtime is a library.** `asyncio` ships with Python; in Rust you choose Tokio (or another runtime) as a dependency. Libraries that do I/O are often written for one runtime, so check which one your ecosystem uses (as of November 2026, Tokio is the dominant choice).
- **Types check concurrency.** Python happily lets two tasks mutate the same list across an `await`. In Rust a task needs `Send + 'static`, so sharing needs `Arc` plus `Mutex` or a channel, and the compiler rejects the rest.
- **Cancellation is dropping.** In Python a cancelled task gets an exception it may catch. In Rust the future just stops, with destructors running; there is no exception to catch.
- **Speed and memory.** A Rust future compiles to a plain state machine with no allocation unless you ask for one; creating a million tasks is realistic.
- **Parallelism is available.** Python's event loop is single-threaded, and CPU work blocks it unless you use processes. Tokio's default runtime uses all cores for polling tasks.

**The mental shift:** in Python you write `await` and trust the loop. In Rust you also ask three questions the compiler checks for you: does this task own what it uses (`'static`), may it hop threads (`Send`), and does anything block while it is paused?

## Visualize it

```mermaid
sequenceDiagram
    participant T as Task
    participant R as Runtime
    participant IO as OS I/O
    R->>T: poll
    T->>IO: start read, register waker
    T-->>R: Pending
    Note over R: runs other tasks meanwhile
    IO-->>R: data arrived, wake the task
    R->>T: poll again
    T-->>R: Ready with the data
```

**Reading the diagram:** a task is polled, starts an operation and *registers a waker* with the operating system, and returns `Pending`, which hands the thread back. While the data is in flight the runtime polls other tasks. When the OS reports the data, it fires the waker, the runtime polls the task a second time, and this time the future is `Ready`. All of the `.await` syntax is a convenient way to write "poll, and if pending, return to the runtime", with the function's state frozen in between. A blocking call would sit *inside* the first `poll` and never return, which is exactly the bug section 7 showed.

## Common mistakes

- **Forgetting `.await`.** The future is created and silently dropped, so the work never runs. The compiler warns `unused implementer of Future that must be used`, or reports E0308 when you use the value. Read warnings.
- **Blocking inside async code** (`std::thread::sleep`, `std::fs::read`, heavy loops, `reqwest::blocking`). Other tasks starve and timers fire late. Use the async versions, or `spawn_blocking`.
- **Holding a `std::sync::MutexGuard` across an `.await`.** The future is not `Send` (compile error) or, with an async-aware lock, it holds up everyone who needs the lock. Lock, copy out what you need, drop the guard, *then* await. Use `tokio::sync::Mutex` only when you truly must hold the lock across an await.
- **Spawning a task that borrows locals.** E0373: `tokio::spawn` needs `'static`. Use `async move` and clone what you need.
- **Using `Rc` or `RefCell` in a spawned task across an `.await`.** E0277 "future cannot be sent between threads". Use `Arc` and `Mutex`.
- **Awaiting tasks one by one and expecting overlap.** `a().await; b().await;` is sequential. Use `join!` or spawn both first, then await the handles.
- **Unbounded concurrency.** Spawning one task per item of a million-row input can exhaust sockets or memory. Use a bounded channel or a `Semaphore`.
- **Ignoring cancellation.** `select!` and `timeout` drop the losing future at an `.await`; if it had half-written something, you leave inconsistent state. Check each API's *cancel safety* notes.
- **Using async for CPU-bound work.** Async gives no speed-up for computation; threads or `rayon` do. Async is for *waiting*.
- **Starting a runtime inside a runtime.** Calling `block_on` from async code panics. Stay async, or hand the work to `spawn_blocking`.

## Interview corner

**Q1. What is a `Future` in Rust, and why must it be polled?**

<details><summary>Answer</summary>

A `Future` is a value representing a computation that may complete later. Its only method is `poll`, which returns `Poll::Ready(value)` or `Poll::Pending`. Futures are lazy: creating one does nothing, and the work advances only when an executor polls it. A pending future stores a `Waker` so the executor knows when to poll it again, instead of polling in a busy loop.
</details>

**Q2. What does `async fn` compile to?**

<details><summary>Answer</summary>

A function that returns an anonymous type implementing `Future`. The compiler turns the body into a state machine with one state per `.await`, storing the local variables that live across awaits inside the future itself. That is why async code is cheap (no stack per task) and also why holding a non-`Send` value across an `.await` makes the whole future non-`Send`.
</details>

**Q3. Why does `tokio::spawn` require `Send + 'static`?**

<details><summary>Answer</summary>

`'static` because the task may outlive the function that spawned it, so it cannot borrow locals (use `async move` and owned data). `Send` because on the multi-threaded runtime a task can be resumed on a different worker thread after any `.await`, so everything it keeps across an await must be safe to move between threads. `spawn_local` on a current-thread `LocalSet` lifts the `Send` requirement.
</details>

**Q4. What is the difference between concurrency and parallelism here, and when do you pick async over threads?**

<details><summary>Answer</summary>

Concurrency is making progress on many jobs by interleaving; parallelism is running them at the same instant on several cores. Async gives cheap concurrency for I/O-bound work (many sockets, timers); Tokio's multi-threaded runtime adds parallelism by polling tasks on several worker threads. For CPU-bound work async does not help; use threads, `rayon` or `spawn_blocking`. Choose async when you have a large number of mostly-waiting jobs; choose threads when you have a few jobs that compute.
</details>

**Q5. What happens if you call a blocking function inside an async task?**

<details><summary>Answer</summary>

It occupies the worker thread for its whole duration, so every other task on that thread cannot be polled: latency spikes, timers fire late, and on a single-threaded runtime the whole program stalls. The compiler does not detect it. Use `tokio::task::spawn_blocking` for blocking calls, the async versions of I/O functions, or a dedicated thread.
</details>

**Q6. How does `select!` relate to cancellation, and what is "cancel safety"?**

<details><summary>Answer</summary>

`select!` polls several futures and, when one completes, drops the others. Dropping a future cancels it at its last `.await`. A future is *cancel safe* if being dropped at any await leaves no data lost or half-done; for example `mpsc::Receiver::recv` is cancel safe (no message is lost), while a hand-written read-modify-write across awaits might not be. Tokio's documentation marks each method.
</details>

**Q7. How do Rust's async tasks compare with Python's asyncio tasks?**

<details><summary>Answer</summary>

Both are cooperative and switch only at `await`. Python's loop is single-threaded and ships with the language, and cancellation arrives as an exception. In Rust the runtime is a crate, the default Tokio runtime runs tasks in parallel on several threads (so tasks must be `Send`), futures compile to allocation-free state machines, and cancellation is dropping the future. Blocking the loop is equally harmful in both.
</details>

## Exercises

Open `09-rust/code/exercises/src/async_rust_and_tokio.rs`, replace each `todo!()`, then run `cargo test -p exercises async_rust_and_tokio` (from `09-rust/code`) until all six tests pass. The tests use short real sleeps and compare only "much shorter" with "much longer", so they are reliable on any machine. Each test is a `#[tokio::test]`, which starts a small runtime for you.

### Exercise 1 — an async function (easy)

`slow_double(n: u32, ms: u64) -> u32`: wait `ms` milliseconds without blocking the thread, then return `n * 2`.

<details><summary>Solution</summary>

```rust
pub async fn slow_double(n: u32, ms: u64) -> u32 {
    sleep(Duration::from_millis(ms)).await;
    n * 2
}
```

`tokio::time::sleep` returns a future; awaiting it pauses this function and frees the thread. `std::thread::sleep` would pass the test but block the runtime.
</details>

### Exercise 2 — concurrent tasks, ordered results (medium)

`double_all(ids: Vec<u32>) -> Vec<u32>`: run `slow_double(id, 20)` for each id as its **own task**, so ten ids take about 20 ms in total, and return the results in the same order as `ids`.

<details><summary>Solution</summary>

```rust
pub async fn double_all(ids: Vec<u32>) -> Vec<u32> {
    let handles: Vec<_> = ids
        .into_iter()
        .map(|id| tokio::spawn(slow_double(id, 20)))
        .collect();
    let mut out = Vec::new();
    for h in handles {
        out.push(h.await.unwrap());
    }
    out
}
```

All tasks are spawned (and start sleeping) before the first `await`, so they overlap; the awaiting loop then collects results in order. Awaiting inside the first `map` would make it sequential.
</details>

### Exercise 3 — race two futures (medium)

`first_of(a_ms: u64, b_ms: u64) -> &'static str`: sleep for `a_ms` in one branch and `b_ms` in another; return `"a"` or `"b"` for the branch that finishes first. Use `tokio::select!`.

<details><summary>Solution</summary>

```rust
pub async fn first_of(a_ms: u64, b_ms: u64) -> &'static str {
    tokio::select! {
        _ = sleep(Duration::from_millis(a_ms)) => "a",
        _ = sleep(Duration::from_millis(b_ms)) => "b",
    }
}
```

`select!` runs both futures and takes the first to complete; the other is dropped (cancelled). Each branch has the shape `pattern = future => expression`.
</details>

### Exercise 4 — a time limit (medium)

`double_with_limit(n: u32, work_ms: u64, limit_ms: u64) -> Option<u32>`: run `slow_double(n, work_ms)`, but return `None` if it takes longer than `limit_ms`; otherwise `Some(result)`.

<details><summary>Solution</summary>

```rust
pub async fn double_with_limit(n: u32, work_ms: u64, limit_ms: u64) -> Option<u32> {
    timeout(Duration::from_millis(limit_ms), slow_double(n, work_ms))
        .await
        .ok()
}
```

`timeout` returns `Result<T, Elapsed>`; `.ok()` turns `Ok(v)` into `Some(v)` and any `Err` into `None`.
</details>

### Exercise 5 — an echo round trip (hard)

`echo_roundtrip(message: &str) -> String`: bind a `TcpListener` to `127.0.0.1:0`, spawn a task that accepts **one** connection and echoes bytes until the client closes, connect a client, write `message`, call `shutdown()`, read everything back, and return it. An empty message must return an empty string.

<details><summary>Solution</summary>

```rust
pub async fn echo_roundtrip(message: &str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut buf = [0u8; 64];
        loop {
            let n = stream.read(&mut buf).await.unwrap();
            if n == 0 {
                break;
            }
            stream.write_all(&buf[..n]).await.unwrap();
        }
    });
    let mut client = TcpStream::connect(addr).await.unwrap();
    client.write_all(message.as_bytes()).await.unwrap();
    client.shutdown().await.unwrap();
    let mut reply = String::new();
    client.read_to_string(&mut reply).await.unwrap();
    server.await.unwrap();
    reply
}
```

Without `shutdown()` the server never sees end-of-stream and `read_to_string` waits forever: both sides would be waiting for the other. Without the `0` check, the server would loop forever on a closed socket. The `async move` gives the task ownership of the listener.
</details>

### Exercise 6 — limit concurrency with a semaphore (hard)

`max_concurrency(tasks: usize, limit: usize) -> usize`: spawn `tasks` tasks. Each acquires a permit from a `Semaphore::new(limit)`, increments a shared "inside" counter, records the highest value it ever sees, sleeps ~10 ms, decrements the counter and releases the permit (by dropping it). Return the highest value. With 8 tasks and limit 3 the answer must be exactly 3.

<details><summary>Solution</summary>

```rust
pub async fn max_concurrency(tasks: usize, limit: usize) -> usize {
    let gate = Arc::new(Semaphore::new(limit));
    let now = Arc::new(AtomicUsize::new(0));
    let peak = Arc::new(AtomicUsize::new(0));
    let handles: Vec<_> = (0..tasks)
        .map(|_| {
            let (gate, now, peak) = (gate.clone(), now.clone(), peak.clone());
            tokio::spawn(async move {
                let _permit = gate.acquire().await.unwrap();
                let inside = now.fetch_add(1, Ordering::SeqCst) + 1;
                peak.fetch_max(inside, Ordering::SeqCst);
                sleep(Duration::from_millis(10)).await;
                now.fetch_sub(1, Ordering::SeqCst);
            })
        })
        .collect();
    for h in handles {
        h.await.unwrap();
    }
    peak.load(Ordering::SeqCst)
}
```

The permit `_permit` lives until the end of the task body, so at most `limit` tasks are between `acquire` and the end at once. Each task clones its own `Arc`s before `async move`, the pattern from [lesson 01](01_concurrency_threads_and_channels.md). The atomics are the counters from lesson 01 too; `fetch_max` records the high-water mark safely.
</details>

## Recap

- A **future** is a lazy state machine with a `poll` method; `async fn` and `async` blocks create futures, `.await` polls them and pauses the caller if they are pending.
- `std` has the language feature but no runtime; **Tokio** supplies the executor, timers, networking and sync primitives (`#[tokio::main]`, `tokio::spawn`).
- Spawned tasks must be `Send + 'static`: use `async move`, `Arc`, and do not hold `Rc` or a `std` lock guard across an `.await`.
- `join!` waits for all, `select!` takes the first and drops the rest, `timeout` bounds a wait; dropping a future cancels it.
- Never block the runtime: use async I/O, and `spawn_blocking` (or threads, or `rayon`) for blocking and CPU-heavy work.
- Bounded channels give back-pressure; semaphores bound concurrency.
- Python's `asyncio` maps closely onto Tokio, but Rust's runtime is a crate, tasks run in parallel, and the compiler checks ownership and `Send`.

## Go deeper

- [Tokio tutorial](https://tokio.rs/tokio/tutorial) — the official, step-by-step guide, from hello-tokio to a Redis client and server.
- [Asynchronous Programming in Rust (the Async Book)](https://rust-lang.github.io/async-book/) — futures, `Pin`, `Waker` and executors explained from the ground up.
- [tokio crate documentation on docs.rs](https://docs.rs/tokio/1.54.1/tokio/) — every module (`task`, `time`, `sync`, `net`, `io`), including cancel-safety notes on `select!`.
- [The Rust Book, chapter 17: Async and Await](https://doc.rust-lang.org/book/ch17-00-async-await.html) — the language-level view of futures, tasks and streams.
- [std::future::Future documentation](https://doc.rust-lang.org/std/future/trait.Future.html) — the trait, `Poll` and the rules of `poll`.
- [Python documentation: asyncio](https://docs.python.org/3/library/asyncio.html) — the Python side of the comparison table.
- [Tokio documentation: bridging with sync code](https://tokio.rs/tokio/topics/bridging) — mixing blocking and async code safely.

**Next:** [lesson 03 — Advanced traits](03_advanced_traits.md).
