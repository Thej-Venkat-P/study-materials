# 09 · Rust — from scratch, for Python developers

> **Status: being rebuilt.** Lessons marked *planned* aren't written yet. Progress is tracked in the [root README](../README.md), and every lesson follows the [lesson format](../README.md#how-lessons-work).

Rust from the basics to advanced topics, mirroring the Python track: ownership and borrowing, structs, enums and traits, generics and lifetimes, closures and iterators, smart pointers, concurrency and async, macros and unsafe, performance, and Python interop with PyO3. Every lesson shows the Python equivalent side by side and links to the official docs.

**Prerequisites:** [Python basics](../01-python/README.md); Rust installed via rustup (see the root README).
**Format:** Markdown lessons + a Cargo workspace in [`code/`](code/) — run examples with `cargo run`, check exercises with `cargo test`.

## Curriculum

### 01-basics

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Why Rust and setup | Core | markdown | memory safety without a GC; performance; tooling; Rust in Python tooling (ruff, uv, Polars, pydantic-core); rustup/cargo/rust-analyzer; hello world; new/build/run/check/test | planned |
| 02 | Variables types and mutability | Core | markdown | let/mut; shadowing; const/static; integer sizes and overflow (debug vs release); floats/bool/char; inference; `as` casts | planned |
| 03 | Compound types and strings intro | Core | markdown | tuples; arrays; slices preview; String vs &str (first look); `println!`/`format!`/`{:?}` | planned |
| 04 | Functions and expressions | Core | markdown | signatures; statements vs expressions; block values; early return; unit `()` | planned |
| 05 | Control flow | Core | markdown | `if` as an expression; loop/while/for; ranges; labelled breaks; loop values | planned |
| 06 | [Ownership](01-basics/06_ownership.md) | Core | markdown | stack vs heap; ownership rules; move vs Copy vs Clone; ownership through functions; drop/RAII; Python comparison | ready |
| 07 | References and borrowing | Core | markdown | `&` vs `&mut`; one writer XOR many readers (visual); dangling-reference prevention; slices; E0499/E0502/E0106 walkthroughs | planned |
| 08 | Structs and methods | Core | markdown | structs (named, tuple, unit); `impl`; methods vs associated functions; `#[derive(Debug, Clone, PartialEq)]` | planned |
| 09 | Enums and pattern matching | Core | markdown | enums with data; `Option<T>` (vs None); exhaustive match; if let / let-else / while let; destructuring | planned |
| 10 | Collections | Core | markdown | Vec, String (UTF-8), HashMap/HashSet, BTreeMap/BTreeSet, VecDeque, BinaryHeap; the entry API; complexity table | planned |
| 11 | Error handling | Core | markdown | panic! vs `Result<T, E>`; unwrap/expect; `?`; custom errors; thiserror/anyhow | planned |
| 12 | Modules crates and cargo | Core | markdown | packages vs crates; `mod`/`pub`/`use`; Cargo.toml and crates.io; features; workspaces; doc comments and `cargo doc` | planned |

### 02-intermediate

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Generics | Core | markdown | generic functions/structs/enums; monomorphisation (zero cost); const generics briefly | planned |
| 02 | Traits | Core | markdown | define/implement; default methods; bounds and where clauses; `impl Trait`; derive; key std traits | planned |
| 03 | Lifetimes | Core | markdown | why they exist; annotation syntax; elision rules; structs holding references; `'static`; common errors (borrow-timeline visuals) | planned |
| 04 | Closures | Core | markdown | capture modes (borrow, mutable borrow, move); Fn/FnMut/FnOnce; returning closures | planned |
| 05 | Iterators | Core | markdown | the Iterator trait; iter/iter_mut/into_iter; adapters (map/filter/zip/enumerate/take/chain/flat_map); consumers (collect/sum/fold/any); laziness; custom iterators | planned |
| 06 | Smart pointers and interior mutability | Core | markdown | Box (recursive types); Rc/Weak (cycles); RefCell/Cell; Arc preview; Deref/Drop | planned |
| 07 | Testing docs and tooling | Core | markdown | `#[test]`; `#[cfg(test)]`; integration tests; doc tests; rustfmt; clippy; cargo doc; criterion intro | planned |
| 08 | Strings text and formatting deep dive | Core | markdown | String/&str/char/bytes; UTF-8 indexing rules; chars vs bytes; Display/Debug impls; format specifiers; parse/to_string | planned |
| 09 | Idiomatic Rust and patterns | Core | markdown | newtype; builder; RAII guards; Option/Result combinators; From/TryFrom/AsRef; API guidelines | planned |

### 03-advanced

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Concurrency threads and channels | Core | markdown | spawn/join; move closures; mpsc channels; Mutex/RwLock/Arc; Send & Sync; scoped threads; rayon (speed-up plot) | planned |
| 02 | Async Rust and Tokio | Core | markdown | futures and polling; async/await; runtimes; tasks; `join!`/`select!`; timeouts; a TCP echo server | planned |
| 03 | Advanced traits | Core | markdown | associated types vs generics; default type parameters; operator overloading; supertraits; blanket impls; the orphan rule and newtype; trait objects and dyn-compatibility | planned |
| 04 | Dispatch and memory layout | Core | markdown | static vs dynamic dispatch (vtable diagram); Sized/unsized; fat pointers; enum niche optimisation; zero-cost abstractions | planned |
| 05 | Macros | Stretch | markdown | `macro_rules!`; repetition; hygiene; proc-macro overview (derive/attribute/function-like) | planned |
| 06 | Unsafe Rust and FFI | Stretch | markdown | what `unsafe` permits; safe wrappers; `extern "C"`; Miri; the Rustonomicon | planned |
| 07 | Performance and profiling | Core | markdown | release vs debug; criterion; flamegraphs; allocation awareness; iterators vs loops | planned |
| 08 | Rust and Python interop | Core | markdown | PyO3 + maturin: build a Python extension in Rust; expose functions and classes; map errors; release the GIL; benchmark vs pure Python (lab notebook plot) | planned |
| 09 | Rust for data and ML | Stretch | markdown | ecosystem tour: Polars, arrow-rs, DataFusion, ndarray, linfa, candle/burn, HF tokenizers (dated, with links) | planned |

### 04-projects

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | CLI tool | Core | markdown | grep/word-count CLI with clap; file I/O; errors; tests (mirrors the Python project) | planned |
| 02 | Key value store | Core | markdown | HashMap + append-only log; CLI or TCP interface; ties to system-design lessons | planned |
| 03 | Concurrent server or scraper | Stretch | markdown | tokio-based; local-only network | planned |

## Track files

- `interview.md` — interview questions with collapsible answers *(planned)*
- `code/` — Cargo workspace: `examples` (one per lesson), `exercises` (with tests), `solutions`

## Sources and further study

Links are checked online before the track is marked complete.

- [The Rust Programming Language (the Book)](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rustlings](https://github.com/rust-lang/rustlings)
- [Rust std docs](https://doc.rust-lang.org/std/)
- [Comprehensive Rust (Google)](https://google.github.io/comprehensive-rust/)
- [Rust for Python Programmers (Microsoft)](https://microsoft.github.io/RustTraining/python-book/)
- [Python to Rust transition guide](https://fridaynight-bif.pages.dev/rust/00-python-to-rust.html)
- [Exercism Rust track](https://exercism.org/tracks/rust)
- [The Cargo Book](https://doc.rust-lang.org/cargo/)
- [Rust error index](https://doc.rust-lang.org/error_codes/error-index.html)
- [Effective Rust](https://effective-rust.com/)
- [Rust Atomics and Locks (free)](https://marabos.nl/atomics/)
- [Async Book](https://rust-lang.github.io/async-book/)
- [Tokio tutorial](https://tokio.rs/tokio/tutorial)
- [The Rustonomicon](https://doc.rust-lang.org/nomicon/)
- [PyO3 user guide](https://pyo3.rs/)
- [maturin](https://www.maturin.rs/)
- [Learning Rust With Entirely Too Many Linked Lists](https://rust-unofficial.github.io/too-many-lists/)
