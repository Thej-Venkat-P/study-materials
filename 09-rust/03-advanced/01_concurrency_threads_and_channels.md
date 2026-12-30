# Concurrency: threads and channels — doing several things at once without data races

**09 · Rust › Advanced · Lesson 01** · ~75 min · Level: Core · Prerequisites: [Lesson 06 — Ownership](../01-basics/06_ownership.md), [Lesson 07 — References and borrowing](../01-basics/07_references_and_borrowing.md), [Lesson 06 — Smart pointers and interior mutability](../02-intermediate/06_smart_pointers_and_interior_mutability.md), [Lesson 02 — Traits](../02-intermediate/02_traits.md) · updated: 2026-11-13

> **Run the example:** `cargo run -p examples --bin a01_concurrency_threads_and_channels` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises concurrency_threads_and_channels` · solutions in `code/solutions/src/concurrency_threads_and_channels.rs` (`cargo test -p solutions`)

## What you'll learn

- Start a thread with **`thread::spawn`**, wait for it with **`join`**, and explain why its closure needs **`move`**.
- Borrow local data safely with **scoped threads** (`thread::scope`).
- Send values between threads with **`mpsc` channels**, including several producers.
- Share mutable state with **`Arc<Mutex<T>>`**, read-mostly state with **`RwLock`**, and counters with **atomics**.
- Explain **`Send`** and **`Sync`**, and read the compile errors that stop a data race before the program exists.
- Compare Rust threads with Python's `threading`, the GIL and `multiprocessing`.

## Big picture

A **thread** is an independent line of execution inside one program. All threads of a process share the same memory, which is what makes them fast to talk to each other and also what makes them dangerous: if two threads write to the same place at the same time, or one reads while another writes, you get a **data race**, and the result is unpredictable. In most languages data races are bugs you find with a debugger at 3 a.m. In Rust they are **compile errors**.

Analogy: a kitchen with several cooks. Rust's ownership rules say each ingredient has one owner at a time. You may *hand an ingredient to another cook* (move it into a thread), *lend a tray to several cooks who only look* (shared references, scoped threads), *pass notes through a window* (channels), or *put a single knife in a locked drawer* (a `Mutex`). What you may not do is let two cooks grab the same knife with no rule.

| Tool | Idea | Use it when |
|---|---|---|
| `thread::spawn` + `move` | give a thread its own data | a background job owns what it needs |
| `thread::scope` | threads that must finish before the scope ends, so they can borrow | splitting a slice or a computation |
| `mpsc::channel` | one-way queue of messages | workers report results; pipelines |
| `Arc<Mutex<T>>` | shared value, one thread at a time | shared state that changes |
| `Arc<RwLock<T>>` | many readers or one writer | read-heavy shared state |
| atomics | lock-free single numbers/flags | counters, stop flags |

## 1. Spawn and join

`thread::spawn` takes a closure (lesson 04 of the intermediate section) and runs it on a new operating-system thread. It returns a **`JoinHandle<T>`**; calling `.join()` waits for the thread to finish and gives back its result as `Result<T, _>`.

```rust
let handle = thread::spawn(|| (1..=10).sum::<u32>());
let total = handle.join().unwrap();
println!("  worker returned {total}");
```

```text
== 1. spawn and join ==
  worker returned 55
```

**What just happened:** the closure ran on another thread and computed 55. `join()` blocked the main thread until the worker was done and handed the closure's return value back. Without `join`, `main` could return first, and when `main` returns the process exits and every other thread is killed mid-work.

> **A note on output order.** Threads run in an order the operating system chooses, and it changes from run to run. Every example in this lesson is built so that what it *prints* is the same each time: it joins first and then prints, or sorts the results. Real programs that print from inside threads will interleave differently on every run. Panic messages are also written by the runtime to the error stream with a thread id that varies, so ignore those lines.

## 2. `move` closures: a thread must own what it uses

A spawned thread may outlive the function that created it, so it cannot borrow that function's variables. Watch the compiler say so:

```rust
let numbers = vec![1, 2, 3];
let handle = thread::spawn(|| {
    println!("numbers = {:?}", numbers);
});
```

```text
error[E0373]: closure may outlive the current function, but it borrows `numbers`, which is owned by the current function
 --> a01_borrow.rs:5:32
  |
5 |     let handle = thread::spawn(|| {
  |                                ^^ may outlive borrowed value `numbers`
6 |         println!("numbers = {:?}", numbers);
  |                                    ------- `numbers` is borrowed here
  |
note: function requires argument type to outlive `'static`
 --> a01_borrow.rs:5:18
  |
5 |       let handle = thread::spawn(|| {
  |  __________________^
6 | |         println!("numbers = {:?}", numbers);
7 | |     });
  | |______^
help: to force the closure to take ownership of `numbers` (and any other referenced variables), use the `move` keyword
  |
5 |     let handle = thread::spawn(move || {
  |                                ++++

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0373`.
```

**How to read it:** `E0373` says the closure "may outlive the current function, but it borrows `numbers`". The note says why: `spawn` requires the closure to outlive `'static` (lifetimes, lesson 03 of the intermediate section), meaning it must not hold any short-lived borrow. The `help:` shows the fix: add **`move`**, which makes the closure take ownership of `numbers`.

```rust
let words = ["alpha", "beta", "gamma"];
let handle = thread::spawn(move || words.len());
println!("  the thread counted {} words", handle.join().unwrap());
```

```text
== 2. move closures ==
  the thread counted 3 words
```

**What just happened:** `move` transferred `words` into the closure, and the closure into the thread. After that line the main thread can no longer use `words` (try it: you get the ordinary "borrow of moved value" error from the ownership lesson).

A thread that **panics** does not take the program down. Its panic ends only that thread, and `join()` returns `Err`:

```rust
let handle = thread::spawn(|| {
    if true { panic!("worker failed"); }
    5
});
println!("  join().is_err() = {}", handle.join().is_err());
```

```text
== 3. a panic in a thread is a Result in the parent ==
  join().is_err() = true
```

**What just happened:** the worker's panic was caught at the thread boundary and turned into a value. This is why `join()` returns a `Result`: the parent decides whether a failed worker is fatal.

## 3. Scoped threads: borrowing is allowed when the thread cannot outlive us

`'static` is a harsh requirement if all you want is to split a slice between two helpers. **`thread::scope`** (stable since Rust 1.63) fixes that: every thread started inside the scope is guaranteed to be joined before the scope returns, so those threads may safely borrow local data.

```rust
let data = [1, 2, 3, 4, 5, 6, 7, 8];
let (left, right) = data.split_at(4);
let (a, b) = thread::scope(|s| {
    let ha = s.spawn(|| left.iter().sum::<i32>());
    let hb = s.spawn(|| right.iter().sum::<i32>());
    (ha.join().unwrap(), hb.join().unwrap())
});
println!("  halves sum to {a} and {b}; data is still ours: {}", data.len());
```

```text
== 4. scoped threads borrow local data ==
  halves sum to 10 and 26; data is still ours: 8
```

**What just happened:** no `move`, no `Arc`, no clone. The two threads read `left` and `right` through shared references; the scope waits for both before returning, so the borrows cannot dangle. Two threads can both hold `&` references because shared references are read-only (lesson 07 of the basics). Had one of them needed `&mut` to the *same* data, the usual one-writer rule would apply, and the compiler would stop you. This is the simplest way to parallelise a computation, and exercise 1 uses it.

## 4. Channels: send values, do not share them

A **channel** is a queue with two ends: a **`Sender`** and a **`Receiver`**. Rust's standard one is `mpsc`, short for *multiple producer, single consumer*: you can clone the sender as often as you like, but there is only one receiver. Sending a value **moves** it, so after `send` the sending thread no longer owns it. Nothing is shared, so nothing can race. The slogan from the Go community fits: do not communicate by sharing memory; share memory by communicating.

```rust
let (tx, rx) = mpsc::channel();
let mut senders = Vec::new();
for id in 0..3 {
    let tx = tx.clone();
    senders.push(thread::spawn(move || {
        tx.send((id, id * id)).unwrap();
    }));
}
drop(tx); // the original sender; without this the receiver never finishes
for s in senders { s.join().unwrap(); }
let mut got: Vec<(i32, i32)> = rx.iter().collect();
got.sort();
println!("  received (sorted): {got:?}");
```

```text
== 5. channels ==
  received (sorted): [(0, 0), (1, 1), (2, 4)]
```

**What just happened:** three threads each got their own clone of the sender and sent a pair. `rx.iter()` yields messages until **every** sender has been dropped; that is how a receiver learns the stream is over. That is why the original `tx` must be dropped: a forgotten sender keeps the channel open and `rx.iter()` waits forever. The arrival order is unpredictable, so we sorted before printing.

Facts worth knowing: `send` fails (returns `Err`) only if the receiver is gone; `recv()` blocks until a message arrives and fails when all senders are gone; `try_recv()` never blocks. `channel()` is unbounded; `sync_channel(n)` has a buffer of `n` and makes senders wait when it is full, which gives you back-pressure.

```mermaid
flowchart LR
    P1["Producer thread 1"] -->|tx.clone| Q["Channel queue"]
    P2["Producer thread 2"] -->|tx.clone| Q
    P3["Producer thread 3"] -->|tx.clone| Q
    Q -->|rx.recv| C["Consumer thread"]
```

## 5. `Arc<Mutex<T>>`: shared state with a lock

Sometimes data really is shared and changes: a counter, a cache, a map. Two pieces are needed, and the intermediate smart-pointer lesson previewed both.

- **`Mutex<T>`** (mutual exclusion) lets one thread at a time into the data. `lock()` blocks until it is your turn and returns a **guard**; while the guard lives you can read and write through it, and dropping the guard unlocks. The data lives *inside* the mutex, so you cannot touch it without locking: forgetting to lock is not possible.
- **`Arc<T>`** (atomically reference counted) is `Rc` with thread-safe counting. It lets many threads own the same mutex.

Try the mutex alone first:

```rust
let counter = Mutex::new(0);
for _ in 0..2 {
    handles.push(thread::spawn(move || {
        *counter.lock().unwrap() += 1;
    }));
}
```

```text
error[E0382]: use of moved value: `counter`
 --> a01_mutex_move.rs:8:36
  |
5 |     let counter = Mutex::new(0);
  |         ------- move occurs because `counter` has type `std::sync::Mutex<i32>`, which does not implement the `Copy` trait
6 |     let mut handles = Vec::new();
7 |     for _ in 0..2 {
  |     ------------- inside of this loop
8 |         handles.push(thread::spawn(move || {
  |                                    ^^^^^^^ value moved into closure here, in previous iteration of loop
9 |             *counter.lock().unwrap() += 1;
  |              ------- use occurs due to use in closure

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0382`.
```

**How to read it:** the first iteration moved `counter` into the first thread's closure; the second iteration has nothing left to move. One owner cannot be in two threads. We need several *owners*, which is `Arc`:

```rust
let counter = Arc::new(Mutex::new(0));
for _ in 0..8 {
    let counter = Arc::clone(&counter);
    handles.push(thread::spawn(move || {
        for _ in 0..1000 { *counter.lock().unwrap() += 1; }
    }));
}
```

```text
== 6. Arc<Mutex<T>> ==
  8 threads x 1000 increments = 8000
  strong count after join = 1
```

**What just happened:** every thread got its own `Arc` clone (a pointer copy plus an atomic count increment), took the lock for each increment, and the sum is exactly 8000 on every run. After the threads were joined their clones were dropped, so the strong count is back to 1. `lock()` returns a `Result` because of **poisoning**: if a thread panics while holding the lock, the mutex is marked poisoned so that others know the data may be half-updated:

```rust
let value = lock.lock().unwrap_or_else(|e| e.into_inner());
```

```text
== 9. a poisoned mutex ==
  is_poisoned = true
  recovered value = 1
```

`unwrap()` on a poisoned lock panics too, which is usually what you want; `into_inner()` lets you take the data anyway when you know it is safe. Keep critical sections short, and never hold a lock while doing slow work or while taking a second lock in a different order in another thread (that is how **deadlocks** happen: A waits for B while B waits for A).

## 6. `RwLock` and atomics

**`RwLock<T>`** allows **many readers or one writer**: the borrow rules of [lesson 07](../01-basics/07_references_and_borrowing.md), enforced at run time with blocking. It pays off when reads vastly outnumber writes.

```rust
let config = Arc::new(RwLock::new(HashMap::from([("mode", "fast")])));
{
    let r1 = config.read().unwrap();
    let r2 = config.read().unwrap();
    println!("  two readers see {} and {}", r1["mode"], r2["mode"]);
}
config.write().unwrap().insert("mode", "safe");
println!("  after the write: {}", config.read().unwrap()["mode"]);
```

```text
== 7. RwLock: many readers or one writer ==
  two readers see fast and fast
  after the write: safe
```

**What just happened:** two read guards coexisted. The inner block ended, dropping both, before `write()`, which needs exclusive access (taking the write lock while still holding a read guard in the same thread would deadlock).

**Atomics** (`AtomicUsize`, `AtomicBool`, ...) are numbers that the CPU can update in one indivisible step, with no lock:

```rust
let hits = Arc::new(AtomicUsize::new(0));
// 4 threads, each: for _ in 0..500 { hits.fetch_add(1, Ordering::Relaxed); }
println!("  4 threads x 500 = {}", hits.load(Ordering::SeqCst));
```

```text
== 8. atomics ==
  4 threads x 500 = 2000
```

**What just happened:** each `fetch_add` is a single atomic read-modify-write, so no increment is lost. The `Ordering` argument says how much the CPU and compiler may reorder *other* memory operations around the atomic. `Relaxed` means "only this variable matters" and is right for a plain counter; `SeqCst` is the strongest and simplest guess when you are unsure. Orderings are a deep subject; the free book *Rust Atomics and Locks* (see Go deeper) is the reference. For anything beyond a counter or a stop flag, prefer a `Mutex`.

## 7. `Send` and `Sync`: why data races do not compile

Two marker traits (traits with no methods, [lesson 03](03_advanced_traits.md) of this section) carry the whole safety story:

- **`Send`**: a value of this type can be **moved** to another thread.
- **`Sync`**: a value of this type can be **shared by reference** between threads. Formally, `T` is `Sync` exactly when `&T` is `Send`.

The compiler implements them automatically for a type whose fields all have them. `thread::spawn` demands `F: Send + 'static` for its closure, so every value the closure captures must be `Send`. Now put an `Rc` (non-atomic counter!) into a thread:

```rust
let shared = Rc::new(5);
let other = Rc::clone(&shared);
let handle = thread::spawn(move || {
    println!("other = {}", other);
});
```

```text
error[E0277]: `Rc<i32>` cannot be sent between threads safely
   --> a01_rc.rs:7:32
    |
  7 |       let handle = thread::spawn(move || {
    |                    ------------- ^------
    |                    |             |
    |  __________________|_____________within this `{closure@a01_rc.rs:7:32: 7:39}`
    | |                  |
    | |                  required by a bound introduced by this call
  8 | |         println!("other = {}", other);
  9 | |     });
    | |_____^ `Rc<i32>` cannot be sent between threads safely
    |
    = help: within `{closure@a01_rc.rs:7:32: 7:39}`, the trait `Send` is not implemented for `Rc<i32>`
note: required because it's used within this closure
   --> a01_rc.rs:7:32
    |
  7 |     let handle = thread::spawn(move || {
    |                                ^^^^^^^
note: required by a bound in `spawn`
   --> ~/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/functions.rs:128:8
    |
125 | pub fn spawn<F, T>(f: F) -> JoinHandle<T>
    |        ----- required by a bound in this function
...
128 |     F: Send + 'static,
    |        ^^^^ required by this bound in `spawn`

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0277`.
```

**How to read it:** "`Rc<i32>` cannot be sent between threads safely". Look at the `= help:` line: "the trait `Send` is not implemented for `Rc<i32>`". The note at the bottom shows where the requirement comes from: `spawn` has the bound `F: Send + 'static`. `Rc` updates its count with plain additions; two threads doing that at once could corrupt the count and free memory twice. The rule is not "be careful", it is a type that refuses to cross the thread boundary. `Arc` uses atomic counts, so it is `Send`.

The second guard rail concerns sharing. `Arc<RefCell<T>>` looks plausible, but `RefCell`'s borrow flag is not atomic:

```rust
let shared = Arc::new(RefCell::new(0));
let other = Arc::clone(&shared);
let handle = thread::spawn(move || {
    *other.borrow_mut() += 1;
});
```

```text
error[E0277]: `RefCell<i32>` cannot be shared between threads safely
   --> a01_refcell.rs:8:32
    |
  8 |       let handle = thread::spawn(move || {
    |  __________________-------------_^
    | |                  |
    | |                  required by a bound introduced by this call
  9 | |         *other.borrow_mut() += 1;
 10 | |     });
    | |_____^ `RefCell<i32>` cannot be shared between threads safely
    |
    = help: the trait `Sync` is not implemented for `RefCell<i32>`
    = note: if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` instead
    = note: required for `Arc<RefCell<i32>>` to implement `Send`
note: required because it's used within this closure
   --> a01_refcell.rs:8:32
    |
  8 |     let handle = thread::spawn(move || {
    |                                ^^^^^^^
note: required by a bound in `spawn`
   --> ~/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/functions.rs:128:8
    |
125 | pub fn spawn<F, T>(f: F) -> JoinHandle<T>
    |        ----- required by a bound in this function
...
128 |     F: Send + 'static,
    |        ^^^^ required by this bound in `spawn`

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0277`.
```

**How to read it:** "`RefCell<i32>` cannot be shared between threads safely": `Sync` is missing. The chain at the bottom says `Arc<T>` is `Send` only if `T` is `Sync + Send`, and `RefCell` is not `Sync`. The compiler even suggests the right tools (`RwLock`, and by extension `Mutex`). Notice how this connects with the table from the smart-pointers lesson: `Rc`/`RefCell` are the single-thread versions, `Arc`/`Mutex` the thread-safe ones.

| Type | `Send` | `Sync` |
|---|---|---|
| `i32`, `String`, `Vec<T>` (of such) | yes | yes |
| `Rc<T>` | **no** | **no** |
| `Cell<T>`, `RefCell<T>` | yes | **no** |
| `Arc<T>` | if `T: Send + Sync` | if `T: Send + Sync` |
| `Mutex<T>` | if `T: Send` | if `T: Send` |
| `MutexGuard<T>` | **no** | if `T: Sync` |
| raw pointers `*const T` | **no** | **no** |

You almost never write `impl Send` yourself: doing so needs `unsafe` ([lesson 06](06_unsafe_rust_and_ffi.md) of this section), because you are promising something the compiler cannot check.

## From Python

| Python | Rust |
|---|---|
| `threading.Thread(target=f).start()` | `thread::spawn(f)` |
| `t.join()` | `handle.join()`, which also returns the result or the panic |
| `queue.Queue()` | `mpsc::channel()` (or `sync_channel(n)` for a bounded queue) |
| `with lock:` on a `threading.Lock` next to the data | `Mutex<T>` *contains* the data; you cannot reach it without locking |
| `multiprocessing` for CPU-bound work | threads just work for CPU-bound code |
| `concurrent.futures.ThreadPoolExecutor` | thread pools from crates such as `rayon` (a later lesson) |
| race conditions found by testing, if lucky | race conditions rejected by the compiler |

**The GIL.** CPython's **Global Interpreter Lock** lets only one thread run Python bytecode at a time. So Python threads help with **waiting** (network, disk) but not with number-crunching; for that you use `multiprocessing`, which starts separate processes with separate memory and must copy data between them (pickling). Rust has no GIL: threads run truly in parallel on several cores, share memory directly, and a `thread::scope` over a slice is as cheap as it looks. CPython 3.13 added an experimental *free-threaded* build without the GIL, and Python 3.14 supports it officially (see the Python how-to in Go deeper), but the ecosystem is still catching up as of November 2026, and Python still does not stop you from racing: a free-threaded Python needs the same discipline with locks that Rust enforces by type.

**The mental shift:** in Python you add a lock *when you remember*, and nothing checks. In Rust the question "may this value cross threads?" is answered by its type (`Send`/`Sync`), and the question "who may mutate it?" by the ownership rules; a program that gets either wrong does not build.

## Visualize it

```mermaid
flowchart TD
    A["Value used by a spawned thread"] --> B{"Moved into the thread?"}
    B -->|"Yes, move closure"| C{"Is the type Send?"}
    C -->|"No: Rc, raw pointer"| X["Compile error E0277"]
    C -->|"Yes"| OK1["Thread owns it: fine"]
    B -->|"No, shared by many threads"| D{"Is the type Sync?"}
    D -->|"No: Cell, RefCell"| Y["Compile error E0277"]
    D -->|"Yes: Mutex, RwLock, atomics"| OK2["Share it through an Arc"]
```

**Reading the diagram:** two questions decide everything. *Moving* a value to one thread needs `Send`. *Sharing* a value between threads needs `Sync`, and the way to share ownership is `Arc`. `Mutex<T>` turns a non-`Sync` `T` into something `Sync` by letting only one thread look at a time, which is why `Arc<Mutex<RefCell<..>>>`-style puzzles usually collapse to `Arc<Mutex<T>>`. Both failure boxes are compile-time errors you saw above, not run-time surprises.

## Common mistakes

- **Forgetting `move`.** The closure borrows a local and `spawn` rejects it (E0373). Add `move`, or use `thread::scope` if the thread really should borrow.
- **Forgetting to `join`.** `main` can end first and kill the workers mid-job. Keep the handles and join them (or use a scope, which joins for you).
- **Not dropping the original `Sender`.** `rx.iter()` or `for x in rx` never ends because one sender is still alive. Drop it (or let it go out of scope) once the clones are handed out.
- **Using `Rc`/`RefCell` across threads.** You get `E0277`. Use `Arc`/`Mutex` (or `RwLock`).
- **Holding a lock too long.** Doing I/O or sleeping while holding a guard serialises your threads. Lock, change, drop the guard (a `{ }` block helps).
- **Locking in inconsistent order.** Thread 1 takes lock A then B, thread 2 takes B then A: a deadlock the compiler cannot see. Always acquire locks in the same order, or use one lock.
- **Reaching for `Mutex` when a channel is clearer.** If data flows one way (jobs in, results out), a channel avoids shared state entirely.
- **Assuming print order inside threads.** It differs between runs. Test on results (join, sort), never on interleaved output.
- **Thinking `Relaxed` atomics are "weaker but fine" everywhere.** Fine for an independent counter; wrong when one atomic guards other data. Use `SeqCst` or a mutex until you can prove otherwise.

## Interview corner

**Q1. What do `Send` and `Sync` mean, and why do they exist?**

<details><summary>Answer</summary>

`Send` means a value may be moved to another thread; `Sync` means a shared reference to it may be used from several threads (`T: Sync` exactly when `&T: Send`). They are auto-implemented marker traits, and `thread::spawn` requires its closure to be `Send`. They turn data-race safety into a type-checking problem: `Rc` is neither, `RefCell` is `Send` but not `Sync`, `Arc<Mutex<T>>` is both.
</details>

**Q2. How does Rust prevent data races?**

<details><summary>Answer</summary>

A data race needs two threads touching the same memory, at least one writing, without synchronisation. Ownership allows one mutable owner or many readers; `Send`/`Sync` stop non-thread-safe types from crossing threads; and mutation of shared data is only reachable through types that synchronise (`Mutex`, `RwLock`, atomics). Safe Rust cannot express an unsynchronised shared write. Note that it does **not** prevent deadlocks or logical race conditions (such as check-then-act on two separate locks).
</details>

**Q3. `Mutex` versus `RwLock` versus atomics: how do you choose?**

<details><summary>Answer</summary>

Atomics for a single number or flag (counter, stop signal). `Mutex<T>` for any shared structure; it is the simple default. `RwLock<T>` only when reads dominate and are not tiny, because it has more overhead and, depending on the platform, may let writers starve. When data flows in one direction, use a channel rather than shared state.
</details>

**Q4. Why does `thread::spawn` require a `'static` closure but `thread::scope` does not?**

<details><summary>Answer</summary>

A spawned thread can outlive the function that started it, so it may not hold borrows of that function's locals. A scoped thread is guaranteed to be joined before `scope` returns, so its borrows cannot outlive the data. Both still require the closure to be `Send`.
</details>

**Q5. What is a poisoned mutex?**

<details><summary>Answer</summary>

If a thread panics while holding a `MutexGuard`, the mutex is flagged poisoned: the protected data may be in an inconsistent state. Later `lock()` calls return `Err(PoisonError)`. You can propagate the panic with `unwrap()` or recover the guard with `into_inner()` if the invariant still holds.
</details>

**Q6. Rust threads versus Python threads for CPU-bound work?**

<details><summary>Answer</summary>

In CPython (default build) the GIL lets one thread execute bytecode at a time, so CPU-bound threads do not run in parallel; you use `multiprocessing` or native extensions. Rust threads are OS threads that run in parallel with shared memory, and the compiler guarantees they are race-free. Rust can even be the fast native extension that a Python program calls (a later lesson).
</details>

**Q7. When does a channel's `recv` return an error, and how do you shut down a worker cleanly?**

<details><summary>Answer</summary>

`recv()` returns `Err` when the channel is empty **and** every `Sender` has been dropped. So the clean shutdown is to drop the senders: workers looping with `for job in rx` then end by themselves, and you `join` them.
</details>

## Exercises

Open `09-rust/code/exercises/src/concurrency_threads_and_channels.rs`, replace each `todo!()`, then run `cargo test -p exercises concurrency_threads_and_channels` (from `09-rust/code`) until all six tests pass. All results are deterministic, so a failing test is a real bug, not bad luck.

### Exercise 1 — parallel sum with scoped threads (medium)

`parallel_sum(data: &[i64], parts: usize) -> i64`: split the slice into about `parts` chunks (`slice.chunks(n)`), sum each chunk on its own scoped thread, add the partial sums. Handle an empty slice and `parts` larger than the length.

<details><summary>Solution</summary>

```rust
pub fn parallel_sum(data: &[i64], parts: usize) -> i64 {
    let chunk = data.len().div_ceil(parts.max(1)).max(1);
    thread::scope(|s| {
        let handles: Vec<_> = data
            .chunks(chunk)
            .map(|piece| s.spawn(move || piece.iter().sum::<i64>()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}
```

`div_ceil` rounds the chunk size up so there are at most `parts` chunks, and `.max(1)` avoids a chunk size of zero (which `chunks` rejects). The closures borrow `piece` from `data` without `Arc` because the scope joins everything before returning.
</details>

### Exercise 2 — fan-in over a channel (medium)

`squares_via_channel(numbers: Vec<u64>) -> Vec<(u64, u64)>`: spawn one thread per number; each sends `(n, n * n)`. Collect everything from the receiver and return it sorted.

<details><summary>Solution</summary>

```rust
pub fn squares_via_channel(numbers: Vec<u64>) -> Vec<(u64, u64)> {
    let (tx, rx) = mpsc::channel();
    for n in numbers {
        let tx = tx.clone();
        thread::spawn(move || {
            tx.send((n, n * n)).unwrap();
        });
    }
    drop(tx);
    let mut out: Vec<(u64, u64)> = rx.iter().collect();
    out.sort();
    out
}
```

The `drop(tx)` is the crucial line: without it `rx.iter()` never ends. Sorting is what makes the result deterministic.
</details>

### Exercise 3 — a shared counter with `Arc<Mutex<T>>` (medium)

`count_with_mutex(threads, per_thread) -> usize`: start `threads` threads that each add one to a shared counter `per_thread` times; return the final value.

<details><summary>Solution</summary>

```rust
pub fn count_with_mutex(threads: usize, per_thread: usize) -> usize {
    let counter = Arc::new(Mutex::new(0usize));
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                for _ in 0..per_thread {
                    *counter.lock().unwrap() += 1;
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    *counter.lock().unwrap()
}
```

Each thread owns an `Arc` clone; the lock is taken per increment. In edition 2024 the guard in the final expression is released before the `Arc` is dropped, so returning it directly compiles.
</details>

### Exercise 4 — the same job with an atomic (easy)

`count_with_atomic(threads, per_thread) -> usize`: same task, but with an `AtomicUsize` and no lock.

<details><summary>Solution</summary>

```rust
pub fn count_with_atomic(threads: usize, per_thread: usize) -> usize {
    let counter = Arc::new(AtomicUsize::new(0));
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                for _ in 0..per_thread {
                    counter.fetch_add(1, Ordering::Relaxed);
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    counter.load(Ordering::SeqCst)
}
```

`fetch_add` is one indivisible step; `Relaxed` is enough because the counter guards no other data, and the final `load` happens after the joins.
</details>

### Exercise 5 — merge results into a shared map (hard)

`parallel_word_count(lines: Vec<String>) -> BTreeMap<String, usize>`: one thread per line; each lower-cases the words and adds them to a shared `Arc<Mutex<BTreeMap<..>>>` using the entry API.

<details><summary>Solution</summary>

```rust
pub fn parallel_word_count(lines: Vec<String>) -> BTreeMap<String, usize> {
    let totals = Arc::new(Mutex::new(BTreeMap::new()));
    let handles: Vec<_> = lines
        .into_iter()
        .map(|line| {
            let totals = Arc::clone(&totals);
            thread::spawn(move || {
                for word in line.split_whitespace() {
                    *totals
                        .lock()
                        .unwrap()
                        .entry(word.to_lowercase())
                        .or_insert(0) += 1;
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    totals.lock().unwrap().clone()
}
```

The lock is taken for each update and released at the end of the statement. A faster design counts locally in each thread and merges once at the end (fewer lock acquisitions); try it as a follow-up.
</details>

### Exercise 6 — a two-stage pipeline (hard)

`pipeline(input: Vec<u32>) -> Vec<u32>`: stage 1 (a thread) doubles every number it receives; stage 2 (another thread) adds one and collects. Connect them with channels, feed the input from the calling thread and return the output in order.

<details><summary>Solution</summary>

```rust
pub fn pipeline(input: Vec<u32>) -> Vec<u32> {
    let (tx1, rx1) = mpsc::channel();
    let (tx2, rx2) = mpsc::channel();
    let stage1 = thread::spawn(move || {
        for n in rx1 {
            tx2.send(n * 2).unwrap();
        }
    });
    let stage2 = thread::spawn(move || rx2.iter().map(|n| n + 1).collect::<Vec<u32>>());
    for n in input {
        tx1.send(n).unwrap();
    }
    drop(tx1);
    stage1.join().unwrap();
    stage2.join().unwrap()
}
```

Closing happens in a chain: dropping `tx1` ends stage 1's loop; when stage 1 finishes, its `tx2` is dropped, which ends stage 2's iteration. Each stage has one reader and one writer, so order is preserved.
</details>

## Recap

- `thread::spawn` runs a closure on a new thread; `join()` returns its result, or `Err` if it panicked.
- A spawned closure must own its data (`move`), because the thread may outlive the caller; `thread::scope` lets threads borrow because they are joined before the scope ends.
- Channels (`mpsc`) move values between threads; the receiver finishes only when all senders are dropped.
- Shared mutable state is `Arc<Mutex<T>>` (or `RwLock` for read-heavy, atomics for single numbers).
- `Send` (may move across threads) and `Sync` (may be shared) are auto-traits; `Rc` and `RefCell` lack them, which is why races do not compile (E0277, E0373).
- Rust prevents data races, not deadlocks or logic races: keep locks short and ordered.
- Python threads share a GIL (default build), Rust threads run in parallel.

## Go deeper

- [The Rust Book, chapter 16: Fearless Concurrency](https://doc.rust-lang.org/book/ch16-00-concurrency.html) — threads, message passing, shared state, `Send` and `Sync`, step by step.
- [std::thread module documentation](https://doc.rust-lang.org/std/thread/index.html) — spawn, scope, builders and thread-local storage.
- [std::sync::mpsc module documentation](https://doc.rust-lang.org/std/sync/mpsc/index.html) — channel types, `recv` versus `try_recv`, and the bounded `sync_channel`.
- [Rust Atomics and Locks](https://marabos.nl/atomics/) — Mara Bos's free book on atomics, memory ordering, mutexes and building your own primitives.
- [The Rustonomicon: Send and Sync](https://doc.rust-lang.org/nomicon/send-and-sync.html) — the precise definitions and when a type may implement them.
- [Python glossary: global interpreter lock](https://docs.python.org/3/glossary.html#term-global-interpreter-lock) — what the GIL does in CPython.
- [Python how-to: free-threaded CPython](https://docs.python.org/3/howto/free-threading-python.html) — the GIL-less build mentioned above.

**Next:** [lesson 02 — Async Rust and Tokio](02_async_rust_and_tokio.md).
