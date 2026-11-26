# Project 03 — A concurrent line server with Tokio: shared state, many clients, clean shutdown

**09 · Rust › Projects · Project 03** · ~150 min · Level: Stretch · Prerequisites: [Lesson 01 — Concurrency: threads and channels](../03-advanced/01_concurrency_threads_and_channels.md), [Lesson 02 — Async Rust and Tokio](../03-advanced/02_async_rust_and_tokio.md), [Lesson 11 — Error handling](../01-basics/11_error_handling.md), [Project 02 — Key-value store](02_key_value_store.md) · updated: 2026-11-13

> **This is a project.** Build it yourself in a new crate (`cargo new line_mine`), milestone by milestone. A finished reference is in [`code/projects/line_server`](../code/projects/line_server/) (`cargo test -p line_server`, from `09-rust/code`). The plan allowed a server **or** a scraper; this is the server, because a scraper needs the internet and this course stays offline. **Everything binds to `127.0.0.1` only**: nothing here is reachable from another machine, and the tests use port 0 (the operating system picks a free port).
> **Crate used** (approved for this course): `tokio` 1.54 (as of November 2026), with only the features it needs: `rt-multi-thread`, `macros`, `net`, `io-util`, `sync`, `time`, `signal`.

## What you'll learn

- Build a TCP server that serves many clients at once with one **task** per connection.
- Share mutable state between tasks with `Arc<Mutex<..>>`, and explain why a `std` mutex guard must never live across an `.await`.
- Separate **protocol logic** (a plain function) from **I/O** (async code), so most tests need no network.
- Protect a server from a client that never sends a newline.
- Shut down **gracefully**: stop accepting, tell every connection to stop, wait for all tasks.
- Write network tests that bind port 0, run in milliseconds and cannot hang.

## Big picture

A **server** is a program that waits for other programs (clients) to connect and ask for things. The protocol here is the one Redis made famous in miniature: the client sends one line of text, the server sends back one line.

An everyday picture is a **reception desk**. One receptionist (the runtime) deals with whoever is ready: a visitor who has just spoken gets an answer, and the receptionist never stands staring at a visitor who is still thinking. Each visitor is a *task*; thousands of visitors can wait, but only a few are being talked to at any instant. The guest book on the desk (the shared map) must be written to one person at a time, which is what the mutex is for.

| Concern | Tool | Where |
|---|---|---|
| Many clients at once | `tokio::spawn` one task per connection | `serve` |
| Shared data | `Arc<Db>` holding a `std::sync::Mutex` and an `AtomicUsize` | `Db` |
| Parsing and answering a line | a plain `fn handle_line(&Db, &str) -> Reply` | `handle_line` |
| A client that sends too much | `AsyncReadExt::take` caps one line | `handle_connection` |
| Stopping cleanly | `watch` channel + `JoinSet` | `serve` |

```mermaid
flowchart TD
    L["TcpListener on 127.0.0.1"] -->|"accept"| S["serve loop"]
    S -->|"spawn"| T1["connection task 1"]
    S -->|"spawn"| T2["connection task 2"]
    T1 --> H["handle_line"]
    T2 --> H
    H --> D["Arc of Db: Mutex of HashMap"]
    X["shutdown future"] -->|"completes"| S
    S -->|"watch: stop"| T1
    S -->|"watch: stop"| T2
```

## 1. The protocol

Commands are case-insensitive, keys and values are case-sensitive, and a `SET` value may contain spaces.

| Request | Reply |
|---|---|
| `PING` | `PONG` |
| `SET key value` | `OK` |
| `GET key` | `VALUE <value>` or `NIL` |
| `DEL key` | `1` if it existed, else `0` |
| `INCR key` | the new integer (a missing key counts as 0); `ERR value is not an integer` for text |
| `COUNT` | number of keys |
| `CONNS` | number of connections accepted so far |
| `QUIT` | `BYE`, then the server closes the connection |
| empty line | `ERR empty command` |
| unknown command | `ERR unknown command` |
| known command, wrong number of arguments | `ERR wrong number of arguments` |
| a line longer than 1024 bytes | `ERR line too long`, then the server closes the connection |

A real session (client lines start with `>`; the port is the one the server printed):

```text
$ line_server --port 0
listening on 127.0.0.1:PORT
> PING              < PONG
> SET city Chennai  < OK
> GET city          < VALUE Chennai
> GET nope          < NIL
> INCR hits         < 1
> INCR hits         < 2
> INCR city         < ERR value is not an integer
> FLY               < ERR unknown command
> GET               < ERR wrong number of arguments
> CONNS             < 1
> QUIT              < BYE
```

## 2. Milestone 1 — the protocol as a plain function

Start with no networking at all. A function that takes the shared state and one input line and returns what to send:

```rust
pub enum Reply {
    Line(String),   // send it, keep the connection
    Close(String),  // send it, then hang up
}

pub fn handle_line(db: &Db, line: &str) -> Reply { todo!() }
```

**Hints.** Strip the line ending with `trim_end_matches(['\r', '\n'])` (clients may send `\r\n`). `line.splitn(3, ' ')` gives the command, a key and the rest as one value, so `SET name Ada Lovelace` keeps its space. Upper-case the command with `to_ascii_uppercase` and `match` on the tuple `(cmd.as_str(), arg1, arg2)`; patterns like `("GET", Some(k), None)` double as argument-count checks.

**Acceptance tests:** `"SET name Ada Lovelace\r\n"` gives `OK` and `GET name` gives `VALUE Ada Lovelace`; `get K` finds what `set K v` stored but `get k` does not; `INCR hits` twice gives `1` then `2`; `INCR` on a text value gives the error; `""`, `FLY away`, `GET` and `SET onlykey` give the three error replies; `QUIT` is `Reply::Close("BYE")`.

**Why a plain function?** It is synchronous, deterministic and needs no sockets, so it is the easiest thing in the project to test, and the async code around it stays tiny. This is the same layering as the library/binary split in [project 01](01_cli_tool.md).

## 3. Milestone 2 — shared state

```rust
#[derive(Debug, Default)]
pub struct Db {
    map: Mutex<HashMap<String, String>>,
    connections: AtomicUsize,
}
```

All connection tasks need the same `Db`, and each task may outlive the function that created it, so each gets its own `Arc<Db>` (a reference-counted pointer; see [lesson 01](../03-advanced/01_concurrency_threads_and_channels.md)). The map needs a `Mutex` because tasks on different worker threads may touch it at once. The counter uses an **atomic** integer: a single number that threads may increment without a lock.

**The rule that matters most in async code:** use a `std::sync::Mutex` only for short, synchronous critical sections, and **never hold its guard across an `.await`**. See what happens if you do:

```rust
async fn slow_update(db: Arc<Mutex<Vec<u32>>>) {
    let mut guard = db.lock().unwrap();
    guard.push(1);
    tokio::time::sleep(Duration::from_millis(10)).await;
    guard.push(2);
}
// tokio::spawn(slow_update(db)).await.unwrap();
```

```text
error: future cannot be sent between threads safely
  --> src/main.rs:14:18
   |
14 |     tokio::spawn(slow_update(db)).await.unwrap();
   |                  ^^^^^^^^^^^^^^^ future returned by `slow_update` is not `Send`
   |
   = help: within `impl Future<Output = ()>`, the trait `Send` is not implemented for `std::sync::MutexGuard<'_, Vec<u32>>`
note: future is not `Send` as this value is used across an await
  --> src/main.rs:7:51
   |
5  |     let mut guard = db.lock().unwrap();
   |         --------- has type `std::sync::MutexGuard<'_, Vec<u32>>` which is not `Send`
...
7  |     tokio::time::sleep(Duration::from_millis(10)).await;
   |                                                   ^^^^^ await occurs here, with `mut guard` maybe used later
```

**What just happened:** at each `.await` the task may be paused and later resumed on a **different** worker thread. A `std` mutex guard must be released by the thread that took it, so it is not `Send`, and `tokio::spawn` requires its future to be `Send`. The compiler has caught what in other languages is a deadlock waiting to happen (the sleeping task holds the lock while others queue for it). The cure used in this project: keep every critical section inside synchronous code (`handle_line` has no `.await`), so the guard is dropped before any `.await` is reached. When you really must hold a lock across an `.await`, use `tokio::sync::Mutex`.

**Acceptance test:** after `SET`, `INCR` and `DEL` in a unit test, `COUNT` matches the number of live keys.

## 4. Milestone 3 — one connection

`handle_connection` owns one `TcpStream`. It splits it into a read half and a write half, reads a line, asks `handle_line`, writes the reply, and repeats until the client leaves.

```rust
pub async fn handle_connection(
    stream: TcpStream,
    db: Arc<Db>,
    mut shutdown: watch::Receiver<bool>,
) -> io::Result<()> {
    db.connections.fetch_add(1, Ordering::Relaxed);
    let (read_half, mut write_half) = stream.into_split();
    let mut reader = BufReader::new(read_half);
    let mut line = String::new();
    loop {
        line.clear();
        let mut limited = (&mut reader).take(MAX_LINE as u64 + 1);
        let n = tokio::select! {
            n = limited.read_line(&mut line) => n?,
            _ = shutdown.changed() => return Ok(()),
        };
        if n == 0 { return Ok(()); }               // the client closed its side
        if line.len() > MAX_LINE {
            write_half.write_all(b"ERR line too long\n").await?;
            return Ok(());
        }
        // ... call handle_line, write the reply, return after Reply::Close
    }
}
```

**What just happened:**
- `read_line` returns the number of bytes read; **0 means end of stream** (the client hung up), not an empty line (an empty line still contains `\n`, so it returns 1).
- `take(MAX_LINE + 1)` lets `read_line` read at most 1025 bytes. If the buffer ends up longer than `MAX_LINE`, no newline arrived within the limit, so the client is refused. Without this cap, a client could send gigabytes with no newline and the server would buffer all of it.
- `select!` waits for whichever finishes first: a line from the client, or the shutdown signal. Dropping the unfinished `read_line` future is safe here because we do not use `line` after a shutdown.
- A `TcpStream` splits into independent read and write halves so the two directions can be owned separately.

**Acceptance tests (integration, real sockets):** a client sends `PING`, `SET`, `GET`, `QUIT` and receives `PONG`, `OK`, `VALUE Chennai`, `BYE`; afterwards `read_line` returns 0 because the server closed the connection. A line of `MAX_LINE + 50` characters gets `ERR line too long` and then end-of-stream.

## 5. Milestone 4 — accept many clients

```rust
pub async fn serve(
    listener: TcpListener,
    db: Arc<Db>,
    shutdown: impl Future<Output = ()>,
) -> io::Result<()> {
    let (stop_tx, stop_rx) = watch::channel(false);
    let mut tasks = JoinSet::new();
    tokio::pin!(shutdown);
    loop {
        tokio::select! {
            accepted = listener.accept() => {
                let (stream, _addr) = accepted?;
                tasks.spawn(handle_connection(stream, Arc::clone(&db), stop_rx.clone()));
            }
            _ = &mut shutdown => break,
        }
    }
    let _ = stop_tx.send(true);
    while tasks.join_next().await.is_some() {}
    Ok(())
}
```

`serve` takes the **listener already bound**, so the caller (a test, or `main`) decides the address; a test binds port 0 and reads the real port from `listener.local_addr()`. The shutdown trigger is any future: `main` passes "Ctrl-C was pressed", tests pass "a `oneshot` message arrived".

**Acceptance test:** twenty clients, each sending ten `INCR hits` over its own connection, run concurrently. Afterwards `GET hits` must be exactly `VALUE 200`: no update was lost, because `INCR` reads and writes the map under one lock acquisition.

**What just happened (design note):** the `INCR` handler locks once, reads, parses, writes, unlocks. If it had been written as `GET` then `SET` with two separate locks, two clients could both read 7 and both write 8, losing an increment. That bug (a *race condition*) is not a memory error, so Rust's compiler cannot catch it; the 200-count test does.

## 6. Milestone 5 — graceful shutdown

When the shutdown future completes, `serve` leaves its loop, sends `true` on the `watch` channel (every connection's `shutdown.changed()` fires and the task returns), and then `join_next` waits until every task has finished. Only then does `serve` return.

**Acceptance test:** a client connects, says `PING`, and then sits idle. The test fires the shutdown and requires `serve` to finish within 5 seconds (it takes milliseconds), and the idle client sees end-of-stream. Without the `watch` channel, the idle connection would keep `serve` waiting for ever, and the test would time out instead of hanging, because every wait in the tests is wrapped in `tokio::time::timeout`.

## 7. Milestone 6 — `main`

`main` is `#[tokio::main]`, parses `--port N` (default 7878), binds **`("127.0.0.1", port)`**, prints `listening on 127.0.0.1:<port>` and calls `serve` with a shutdown future that waits for `tokio::signal::ctrl_c()`. Errors print `error: ...` on standard error and exit with code 2. The test for the binary starts it with `--port 0`, reads the banner to learn the real port, connects, sends `PING`, checks for `PONG`, and kills the process.

## Acceptance checklist

The reference crate has 11 tests (5 unit, 6 integration); the whole suite takes well under a second on a laptop:

| Test | Proves |
|---|---|
| `ping_set_get_del`, `commands_are_case_insensitive_keys_are_not` | protocol basics |
| `incr_counts_and_rejects_text`, `errors_for_bad_input`, `quit_closes` | numbers, errors, closing |
| `one_client_set_get_quit` | a full conversation over a real socket |
| `state_is_shared_between_connections` | two clients see one store; `CONNS` is 2 |
| `many_clients_increment_one_counter_without_losing_updates` | 20 concurrent clients, no lost update |
| `overlong_line_is_refused_and_connection_closed` | the line limit |
| `shutdown_ends_serve_even_with_an_idle_client_connected` | graceful shutdown |
| `the_binary_listens_on_loopback_and_answers` | the real binary binds `127.0.0.1` only |

## From Python

| Python (`asyncio`) | Rust (Tokio) |
|---|---|
| `asyncio.start_server(handler, "127.0.0.1", 0)` | `TcpListener::bind("127.0.0.1:0").await`, then a loop of `accept` |
| `asyncio.create_task(coro)` | `tokio::spawn(future)`; the future must be `Send + 'static` |
| `await reader.readline()` | `reader.read_line(&mut buf).await`, returns bytes read, 0 at end of stream |
| a shared `dict`; no lock needed, one thread | `Arc<Mutex<HashMap>>`: tasks may run on several threads |
| `asyncio.wait_for(coro, 5)` | `tokio::time::timeout(Duration::from_secs(5), future)` |
| `server.close(); await server.wait_closed()` | your own shutdown signal plus `JoinSet` |
| `asyncio.run(main())` | `#[tokio::main]` |

The mental-model shift: asyncio runs on one thread, so a plain `dict` is safe between `await`s. Tokio's default runtime is **multi-threaded**, so the compiler demands `Send` futures and shared state behind `Arc` and a lock. In return you get true parallelism for CPU work on all cores, and the type system rejects the thread-safety mistakes (the error in section 3).

## Visualize it

```mermaid
sequenceDiagram
    participant C1 as Client 1
    participant C2 as Client 2
    participant S as serve loop
    participant T as connection tasks
    C1->>S: connect
    S->>T: spawn task 1
    C2->>S: connect
    S->>T: spawn task 2
    C1->>T: INCR hits
    C2->>T: INCR hits
    T-->>C1: 1
    T-->>C2: 2
    S->>T: watch stop signal
    T-->>C1: connection closed
    T-->>C2: connection closed
```

**Reading the diagram:** the serve loop does nothing but accept and spawn, so it is always ready for the next client. Each client talks only to its own task; the two `INCR` replies are `1` and `2` in whichever order the lock was taken, and the total is never wrong. On shutdown the stop signal reaches every task, which is why `serve` can wait for all of them.

## Stretch goals

1. **A `SUBSCRIBE`/`PUBLISH` pair** using `tokio::sync::broadcast`: every subscribed client receives messages published by others.
2. **Expiry**: `SET key value EX seconds`, removing keys lazily on `GET` or with a background task.
3. **Persistence**: put the [project 02](02_key_value_store.md) `Store` behind the server (use a `tokio::sync::Mutex` or a dedicated task that owns the store and receives commands through an `mpsc` channel, the **actor** pattern).
4. **Idle timeout**: close connections that send nothing for 30 seconds, using `tokio::time::timeout` around the read.
5. **A connection limit** with `tokio::sync::Semaphore`.
6. **A tiny client binary** that reads lines from standard input and prints replies.

## Common mistakes

- **Holding a `std` mutex guard across `.await`.** The compiler rejects it when spawned (section 3); the fix is a shorter critical section, or `tokio::sync::Mutex` if you must.
- **Doing blocking work in a task** (`std::thread::sleep`, a heavy loop, blocking file I/O). It freezes a worker thread; use `tokio::time::sleep` or `spawn_blocking`.
- **Splitting an update into read-then-write with two locks.** Another task can slip in between; do the whole read-modify-write under one lock.
- **Unbounded reads.** `read_line` on its own will happily buffer a line of any size. Always cap what you accept from the network.
- **Treating 0 bytes read as an empty line.** 0 means the peer closed; an empty line is `"\n"`, one byte.
- **Binding to `0.0.0.0` "just to try".** That exposes the port to the whole network. Bind `127.0.0.1` while developing.
- **Fixed ports in tests.** Two test runs (or two tests) collide and fail randomly. Bind port 0 and ask for the address.
- **Tests without timeouts.** A bug that leaves a task waiting makes the test hang for ever; wrap every wait in `timeout`.

## Interview corner

**Q1. Why one task per connection instead of one thread per connection?**

<details><summary>Answer</summary>

A task is a small heap object and costs far less than an operating-system thread with its own stack, so tens of thousands of mostly idle connections are feasible. A task yields at `.await` points, and the runtime schedules many tasks on a few worker threads. Threads remain the better tool for CPU-heavy work.
</details>

**Q2. Why must a `std::sync::MutexGuard` not be held across an `.await`?**

<details><summary>Answer</summary>

The task can be suspended there and resumed on another thread, but the guard must be released on the thread that locked it, so it is not `Send` and `tokio::spawn` rejects the future. Even where it compiles (for example with `spawn_local` on a single thread), the suspended task keeps the lock while others wait, which invites deadlocks. Keep critical sections synchronous and short, or use an async-aware mutex.
</details>

**Q3. How do you shut a server down gracefully?**

<details><summary>Answer</summary>

Stop accepting new connections, signal the existing ones to finish (a `watch` or `broadcast` channel, or a cancellation token), and wait for all tasks to end (`JoinSet`, or join handles). Add an overall timeout in production so one stuck client cannot block the exit.
</details>

**Q4. What does `select!` do, and what must you watch for?**

<details><summary>Answer</summary>

It polls several futures and runs the branch of the first one to complete, dropping the others. The dropped futures are cancelled at their current `.await`, so any work they had half done is lost; make sure the branches are cancellation-safe (reading a line into a buffer you clear afterwards, as here, is acceptable; reading part of a message and then discarding the partial data is not).
</details>

**Q5. How do you test network code reliably?**

<details><summary>Answer</summary>

Bind to port 0 so the OS picks a free port and read it back with `local_addr()`; use loopback only; keep the protocol logic in a pure function and unit-test that; wrap every await in a timeout so a bug fails the test instead of hanging it; and for concurrency, assert an invariant that a race would break (such as an exact counter total).
</details>

## Exercises

### Exercise 1 — add a `KEYS` command (easy)

Reply with the keys, sorted and separated by spaces (`KEYS city lang`), or an empty line for an empty database. Where does the code go, and does it need any async code?

<details><summary>Solution</summary>

Only `handle_line` changes: `("KEYS", None, None) => { let map = db.map(); let mut k: Vec<&str> = map.keys().map(String::as_str).collect(); k.sort_unstable(); k.join(" ") }` and `"KEYS"` added to the "wrong number of arguments" list. No async code changes, which is the payoff of keeping the protocol a plain function. Test: after `SET b 1` and `SET a 2`, `KEYS` gives `a b`.
</details>

### Exercise 2 — an `EXISTS key` command and a test over a socket (easy)

Reply `1` or `0`; then write an integration test that uses it through a real connection.

<details><summary>Solution</summary>

`("EXISTS", Some(k), None) => (db.map().contains_key(k) as u8).to_string()`. In `tests/server.rs`, start the server with `start()`, `SET x 1`, then assert that `ask(.., "EXISTS x")` is `1` and `EXISTS y` is `0`.
</details>

### Exercise 3 — an idle timeout (medium)

Close a connection that sends nothing for 2 seconds (use a short value so a test is quick).

<details><summary>Solution</summary>

Wrap the `limited.read_line(&mut line)` branch in `tokio::time::timeout(IDLE, ...)`; on `Err(_elapsed)` return `Ok(())`. Test: connect, do nothing, and `timeout(LIMIT, r.read_line(&mut s))` returns `Ok(Ok(0))` after about two seconds. Make the idle duration a parameter of `serve` so the test can use 100 ms.
</details>

### Exercise 4 — the actor pattern (hard)

Replace `Mutex<HashMap>` with a single task that owns the map and receives `(Command, oneshot::Sender<Reply>)` messages through an `mpsc` channel. What do you gain and lose?

<details><summary>Solution</summary>

Connection tasks send a request and `.await` the reply on the `oneshot`. The owner task processes one message at a time, so no lock exists and no guard can cross an `.await`; it is also the natural place to put persistence ([project 02](02_key_value_store.md)) because only one task ever touches the file. The cost: every command pays a channel round trip, and the owner task is a serial bottleneck (as the mutex was, but now it is explicit). Rerun the 20-client test unchanged: it must still print `VALUE 200`.
</details>

## Recap

- One task per connection; the `serve` loop only accepts and spawns.
- Keep protocol logic in a plain function and I/O in thin async code.
- Shared state is `Arc<Db>`; use a `std` mutex for short synchronous sections and never across an `.await`.
- Do read-modify-write under a single lock acquisition or you lose updates.
- Cap everything a client can make you buffer.
- Graceful shutdown = stop accepting, signal tasks, wait for them.
- Test with port 0, loopback only, and a timeout around every wait.

## Go deeper

- [Tokio tutorial](https://tokio.rs/tokio/tutorial) — the official walk-through, ending in the mini-redis server this project resembles.
- [Tokio tutorial: shared state](https://tokio.rs/tokio/tutorial/shared-state) — `Arc<Mutex<..>>`, holding locks across `.await`, and sharding.
- [Tokio: graceful shutdown](https://tokio.rs/tokio/topics/shutdown) — detecting shutdown, telling tasks, and waiting for them.
- [mini-redis](https://github.com/tokio-rs/mini-redis) — a complete, commented example server and client written for teaching.
- [Redis serialization protocol specification](https://redis.io/docs/latest/develop/reference/protocol-spec/) — the real protocol that line protocols like this one imitate.
- [Asynchronous Programming in Rust](https://rust-lang.github.io/async-book/) — the official async book, for what `async`/`await` compile to.

**Next:** [05-data-structures · lesson 01 — Complexity and DSA in Rust](../05-data-structures/01_complexity_and_dsa_in_rust.md).
