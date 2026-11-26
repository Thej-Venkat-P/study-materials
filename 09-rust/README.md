# 09 · Rust — from scratch, for Python developers

> **Status: complete (2026-11-26).** All 43 lessons (30 core + 13 data structures for DSA), the PyO3 lab, the 3 projects and the interview bank are written and checked; every example, exercise solution and project crate is built and tested by `tools/check_rust.py`, and every lesson follows the [lesson format](../README.md#how-lessons-work) and links to the next one.

Rust from the basics to advanced topics, mirroring the Python track: ownership and borrowing, structs, enums and traits, generics and lifetimes, closures and iterators, smart pointers, concurrency and async, macros and unsafe, performance, and Python interop with PyO3. Every lesson shows the Python equivalent side by side and links to the official docs.

**Prerequisites:** [Python basics](../01-python/README.md); Rust installed via rustup (see the root README).
**Format:** Markdown lessons + a Cargo workspace in [`code/`](code/) — run examples with `cargo run`, check exercises with `cargo test`.

## Map of the track

```mermaid
flowchart LR
    B["01-basics: ownership, borrowing, structs, enums, errors, cargo"] --> I["02-intermediate: generics, traits, lifetimes, closures, iterators, smart pointers"]
    I --> A["03-advanced: threads, async, advanced traits, unsafe, performance, PyO3"]
    A --> P["04-projects: CLI tool, key-value store, concurrent server"]
    P --> D["05-data-structures: DSA and LeetCode in Rust: Vec, maps, heaps, lists, trees, graphs"]
```

Read the sections in order: the borrow checker ideas of lessons 06 and 07 (ownership and borrowing) are needed by everything after them. The advanced section is mostly independent lesson to lesson, so after concurrency (01) you may jump to the one you need (async, unsafe, performance, PyO3). Each project is a build-it-yourself brief with milestones, acceptance tests and a finished reference crate in [`code/projects/`](code/projects/); the [interview bank](interview.md) revisits every topic as 55 questions. The data-structures section (05) builds on the basics and the intermediate section (traits, iterators, smart pointers, strings; each lesson lists its prerequisites), not on the advanced section or the projects, so you can start DSA in Rust right after intermediate.

## Setup check

Rust is installed with [rustup](https://rustup.rs/). Verify your tools (the course was written with Rust 1.99, edition 2024):

```bash
rustc --version       # e.g. rustc 1.99.x
cargo --version
cargo clippy --version
rustfmt --version
```

Then, from `09-rust/code` (the Cargo workspace), run something from every kind of crate. The first build downloads and compiles crates (Tokio, Rayon, Criterion, PyO3, clap) and takes a few minutes; later builds are fast.

```bash
cd 09-rust/code
cargo run -p examples --bin 01_why_rust_and_setup     # an example (names: 01_..., i01_..., a01_...)
cargo test -p exercises ownership                     # YOUR exercises: fail until you replace the todo!()s
cargo test -p solutions                               # the reference solutions: all pass
cargo test -p grep_lite                               # a reference project (also kv_store, line_server)
cargo run -p grep_lite -- grep -n fn projects/grep_lite/src/lib.rs       # run a project binary
cargo clippy --all-targets -- -D warnings             # lints; cargo fmt --all formats the code
```

The Python-extension lesson ([Rust and Python interop](03-advanced/08_rust_and_python_interop.md)) builds the `pyo3_demo` crate into the course virtual environment with maturin. From the **repository root**:

```bash
.venv/bin/python -m maturin develop --release -m 09-rust/code/pyo3_demo/Cargo.toml
.venv/bin/python -c "import pyo3_demo; print("ok")"
```

`pyo3_demo` is a `cdylib`, so `cargo test` skips it on purpose; the lesson's lab notebook imports the built module from Python. If the build cannot find a Python interpreter, activate the virtual environment first (`source .venv/bin/activate`).

## Python to Rust cheat sheet

| Python | Rust | Learn it in |
|---|---|---|
| `x = 5` (rebinding allowed) | `let x = 5;` immutable by default; `let mut x` to change; shadowing with a new `let` | [Variables, types and mutability](01-basics/02_variables_types_and_mutability.md) |
| `int` of any size | fixed sizes `i32`, `u64`...; overflow panics in debug, wraps in release | [Variables, types and mutability](01-basics/02_variables_types_and_mutability.md) |
| `str` | `String` (owned) and `&str` (borrowed view), always UTF-8 | [Compound types and strings](01-basics/03_compound_types_and_strings_intro.md), [Strings deep dive](02-intermediate/08_strings_text_and_formatting_deep_dive.md) |
| `def f(x): return x + 1` | `fn f(x: i32) -> i32 { x + 1 }`; the last expression is the value | [Functions and expressions](01-basics/04_functions_and_expressions.md) |
| `for i in range(n):` | `for i in 0..n { }` | [Control flow](01-basics/05_control_flow.md) |
| garbage collector and reference counting | **ownership**: one owner, freed at scope end (`Drop`), no GC | [Ownership](01-basics/06_ownership.md) |
| every name is a shared reference | `&T` shared or `&mut T` exclusive borrows, checked at compile time | [References and borrowing](01-basics/07_references_and_borrowing.md) |
| `class Point:` with `__init__` | `struct Point { .. }` plus `impl Point { fn new(..) }` | [Structs and methods](01-basics/08_structs_and_methods.md) |
| `None`, `isinstance` checks, `match` (3.10+) | `Option<T>`, `enum` with data, exhaustive `match` | [Enums and pattern matching](01-basics/09_enums_and_pattern_matching.md) |
| `list`, `dict`, `set` | `Vec<T>`, `HashMap<K, V>`, `HashSet<T>` | [Collections](01-basics/10_collections.md) |
| `try` / `except` / `raise` | `Result<T, E>`, the `?` operator, `panic!` for bugs | [Error handling](01-basics/11_error_handling.md) |
| `import x`, `pip`, `pyproject.toml` | `mod` / `use`, `cargo`, `Cargo.toml`, crates.io | [Modules, crates and cargo](01-basics/12_modules_crates_and_cargo.md) |
| `TypeVar`, generic hints | generics `<T: Bound>`, monomorphised (zero cost) | [Generics](02-intermediate/01_generics.md) |
| duck typing, `Protocol`, ABC | traits, checked at compile time | [Traits](02-intermediate/02_traits.md) |
| lifetimes are the GC's problem | lifetime annotations `'a` on references | [Lifetimes](02-intermediate/03_lifetimes.md) |
| `lambda`, closures | closures `\|x\| x + 1` with `Fn` / `FnMut` / `FnOnce` | [Closures](02-intermediate/04_closures.md) |
| list comprehension, generators | iterator chains: `iter().filter().map().collect()` (lazy, zero cost) | [Iterators](02-intermediate/05_iterators.md) |
| `copy.deepcopy`, `with open(...)` | `.clone()`; RAII: `Drop` closes files and unlocks mutexes; `Box`, `Rc`, `RefCell` | [Smart pointers and interior mutability](02-intermediate/06_smart_pointers_and_interior_mutability.md) |
| `pytest`, `doctest` | `#[test]`, `cargo test`, doc tests, `clippy`, `rustfmt` | [Testing, docs and tooling](02-intermediate/07_testing_docs_and_tooling.md) |
| `threading`, the GIL, `multiprocessing` | real threads, `Arc<Mutex<T>>`, channels, `Send` / `Sync` | [Concurrency](03-advanced/01_concurrency_threads_and_channels.md) |
| `asyncio` | `async` / `.await` with a runtime crate (Tokio) | [Async Rust and Tokio](03-advanced/02_async_rust_and_tokio.md) |
| `-O`, profiling with `cProfile` | `cargo build --release`, criterion, flamegraphs | [Performance and profiling](03-advanced/07_performance_and_profiling.md) |
| C extension, Cython, ctypes | PyO3 and maturin: a Rust function you `import` from Python | [Rust and Python interop](03-advanced/08_rust_and_python_interop.md) |
| `bisect_left` / `bisect_right` | `slice::partition_point(\|x\| x < t)` / `(\|x\| x <= t)`; `binary_search` returns `Result<usize, usize>` | [Binary search and sorted vecs](05-data-structures/03_binary_search_and_sorted_vecs.md) |
| `SortedDict` floor / ceiling | `BTreeMap::range(..=x).next_back()` / `range(x..).next()` | [BTreeMap and BTreeSet](05-data-structures/06_btreemap_and_btreeset_sorted_containers.md) |
| `heapq` (min-heap) | `BinaryHeap<Reverse<T>>`, a max-heap wrapped to pop the smallest | [Heaps and priority queues](05-data-structures/08_heaps_and_priority_queues.md) |
| `collections.deque` | `VecDeque`: O(1) at both ends | [Stacks, queues and deques](05-data-structures/07_stacks_queues_and_deques.md) |
| insertion-ordered `dict` | `IndexMap` (a crate), or a `Vec` of keys plus a `HashMap` of positions | [HashMap and HashSet internals](05-data-structures/05_hashmap_and_hashset_internals.md) |
| union-find class, `networkx` | `UnionFind { parent, size }` with path compression; `petgraph` (a crate) | [Graphs, union-find and arenas](05-data-structures/11_graphs_union_find_and_arenas.md) |
| `TreeNode` / linked nodes with parent links | an arena: nodes in a `Vec`, links as `usize` indices | [Trees in Rust](05-data-structures/10_trees_in_rust.md), [Graphs, union-find and arenas](05-data-structures/11_graphs_union_find_and_arenas.md) |

## Curriculum

### 01-basics

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Why Rust and setup](01-basics/01_why_rust_and_setup.md) | Core | markdown | memory safety without a GC; performance; tooling; Rust in Python tooling (ruff, uv, Polars, pydantic-core); rustup/cargo/rust-analyzer; hello world; new/build/run/check/test | ready |
| 02 | [Variables types and mutability](01-basics/02_variables_types_and_mutability.md) | Core | markdown | let/mut; shadowing; const/static; integer sizes and overflow (debug vs release); floats/bool/char; inference; `as` casts | ready |
| 03 | [Compound types and strings intro](01-basics/03_compound_types_and_strings_intro.md) | Core | markdown | tuples; arrays; slices preview; String vs &str (first look); `println!`/`format!`/`{:?}` | ready |
| 04 | [Functions and expressions](01-basics/04_functions_and_expressions.md) | Core | markdown | signatures; statements vs expressions; block values; early return; unit `()` | ready |
| 05 | [Control flow](01-basics/05_control_flow.md) | Core | markdown | `if` as an expression; loop/while/for; ranges; labelled breaks; loop values | ready |
| 06 | [Ownership](01-basics/06_ownership.md) | Core | markdown | stack vs heap; ownership rules; move vs Copy vs Clone; ownership through functions; drop/RAII; Python comparison | ready |
| 07 | [References and borrowing](01-basics/07_references_and_borrowing.md) | Core | markdown | `&` vs `&mut`; one writer XOR many readers (visual); dangling-reference prevention; slices; E0499/E0502/E0106 walkthroughs | ready |
| 08 | [Structs and methods](01-basics/08_structs_and_methods.md) | Core | markdown | structs (named, tuple, unit); `impl`; methods vs associated functions; `#[derive(Debug, Clone, PartialEq)]` | ready |
| 09 | [Enums and pattern matching](01-basics/09_enums_and_pattern_matching.md) | Core | markdown | enums with data; `Option<T>` (vs None); exhaustive match; if let / let-else / while let; destructuring | ready |
| 10 | [Collections](01-basics/10_collections.md) | Core | markdown | Vec, String (UTF-8), HashMap/HashSet, BTreeMap/BTreeSet, VecDeque, BinaryHeap; the entry API; complexity table | ready |
| 11 | [Error handling](01-basics/11_error_handling.md) | Core | markdown | panic! vs `Result<T, E>`; unwrap/expect; `?`; custom errors; thiserror/anyhow | ready |
| 12 | [Modules crates and cargo](01-basics/12_modules_crates_and_cargo.md) | Core | markdown | packages vs crates; `mod`/`pub`/`use`; Cargo.toml and crates.io; features; workspaces; doc comments and `cargo doc` | ready |

### 02-intermediate

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Generics](02-intermediate/01_generics.md) | Core | markdown | generic functions/structs/enums; monomorphisation (zero cost); const generics briefly | ready |
| 02 | [Traits](02-intermediate/02_traits.md) | Core | markdown | define/implement; default methods; bounds and where clauses; `impl Trait`; derive; key std traits | ready |
| 03 | [Lifetimes](02-intermediate/03_lifetimes.md) | Core | markdown | why they exist; annotation syntax; elision rules; structs holding references; `'static`; common errors (borrow-timeline visuals) | ready |
| 04 | [Closures](02-intermediate/04_closures.md) | Core | markdown | capture modes (borrow, mutable borrow, move); Fn/FnMut/FnOnce; returning closures | ready |
| 05 | [Iterators](02-intermediate/05_iterators.md) | Core | markdown | the Iterator trait; iter/iter_mut/into_iter; adapters (map/filter/zip/enumerate/take/chain/flat_map); consumers (collect/sum/fold/any); laziness; custom iterators | ready |
| 06 | [Smart pointers and interior mutability](02-intermediate/06_smart_pointers_and_interior_mutability.md) | Core | markdown | Box (recursive types); Rc/Weak (cycles); RefCell/Cell; Arc preview; Deref/Drop | ready |
| 07 | [Testing docs and tooling](02-intermediate/07_testing_docs_and_tooling.md) | Core | markdown | `#[test]`; `#[cfg(test)]`; integration tests; doc tests; rustfmt; clippy; cargo doc; criterion intro | ready |
| 08 | [Strings text and formatting deep dive](02-intermediate/08_strings_text_and_formatting_deep_dive.md) | Core | markdown | String/&str/char/bytes; UTF-8 indexing rules; chars vs bytes; Display/Debug impls; format specifiers; parse/to_string | ready |
| 09 | [Idiomatic Rust and patterns](02-intermediate/09_idiomatic_rust_and_patterns.md) | Core | markdown | newtype; builder; RAII guards; Option/Result combinators; From/TryFrom/AsRef; API guidelines | ready |

### 03-advanced

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Concurrency threads and channels](03-advanced/01_concurrency_threads_and_channels.md) | Core | markdown | spawn/join; move closures; mpsc channels; Mutex/RwLock/Arc; Send & Sync; scoped threads; rayon (speed-up plot) | ready |
| 02 | [Async Rust and Tokio](03-advanced/02_async_rust_and_tokio.md) | Core | markdown | futures and polling; async/await; runtimes; tasks; `join!`/`select!`; timeouts; a TCP echo server | ready |
| 03 | [Advanced traits](03-advanced/03_advanced_traits.md) | Core | markdown | associated types vs generics; default type parameters; operator overloading; supertraits; blanket impls; the orphan rule and newtype; trait objects and dyn-compatibility | ready |
| 04 | [Dispatch and memory layout](03-advanced/04_dispatch_and_memory_layout.md) | Core | markdown | static vs dynamic dispatch (vtable diagram); Sized/unsized; fat pointers; enum niche optimisation; zero-cost abstractions | ready |
| 05 | [Macros](03-advanced/05_macros.md) | Stretch | markdown | `macro_rules!`; repetition; hygiene; proc-macro overview (derive/attribute/function-like) | ready |
| 06 | [Unsafe Rust and FFI](03-advanced/06_unsafe_rust_and_ffi.md) | Stretch | markdown | what `unsafe` permits; safe wrappers; `extern "C"`; Miri; the Rustonomicon | ready |
| 07 | [Performance and profiling](03-advanced/07_performance_and_profiling.md) | Core | markdown | release vs debug; criterion; flamegraphs; allocation awareness; iterators vs loops | ready |
| 08 | [Rust and Python interop](03-advanced/08_rust_and_python_interop.md) · [lab](03-advanced/08_rust_and_python_interop_lab.ipynb) | Core | markdown + lab | PyO3 + maturin: build a Python extension in Rust; expose functions and classes; map errors; release the GIL; benchmark vs pure Python (lab notebook plot) | ready |
| 09 | [Rust for data and ML](03-advanced/09_rust_for_data_and_ml.md) | Stretch | markdown | ecosystem tour: Polars, arrow-rs, DataFusion, ndarray, linfa, candle/burn, HF tokenizers (dated, with links) | ready |

### 04-projects

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [CLI tool](04-projects/01_cli_tool.md) | Core | markdown | grep/word-count CLI with clap; file I/O; errors; tests (mirrors the Python project) | ready |
| 02 | [Key value store](04-projects/02_key_value_store.md) | Core | markdown | HashMap + append-only log; CLI or TCP interface; ties to system-design lessons | ready |
| 03 | [Concurrent server or scraper](04-projects/03_concurrent_server_or_scraper.md) | Stretch | markdown | tokio-based; local-only network | ready |

### 05-data-structures

The Rust counterpart of the Python track's data-structures section: everything you need to do DSA (and LeetCode) in Rust.

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Complexity and DSA in Rust](05-data-structures/01_complexity_and_dsa_in_rust.md) | Core | markdown | Big-O of every std collection; LeetCode's Rust conventions (`impl Solution`, `i32`↔`usize`, overflow); local test harness | ready |
| 02 | [Vec and slices internals](05-data-structures/02_vec_and_slices_internals.md) | Core | markdown | layout and growth; costs; sorting variants; dedup/retain/drain; 2-D grids; two pointers and sliding windows on slices | ready |
| 03 | [Binary search and sorted vecs](05-data-structures/03_binary_search_and_sorted_vecs.md) | Core | markdown | `binary_search`, `partition_point` as bisect_left/right; lower/upper bound; sorted inserts; binary search on the answer | ready |
| 04 | [Strings and bytes for DSA](05-data-structures/04_strings_and_bytes_for_dsa.md) | Core | markdown | `as_bytes` indexing; `[usize; 26]` counters; chars vs bytes; building strings; anagram/palindrome patterns | ready |
| 05 | [HashMap and HashSet internals](05-data-structures/05_hashmap_and_hashset_internals.md) | Core | markdown | SwissTable; SipHash vs a fast custom hasher; key requirements; entry API in depth; iteration order; indexmap (described) | ready |
| 06 | [BTreeMap and BTreeSet sorted containers](05-data-structures/06_btreemap_and_btreeset_sorted_containers.md) | Core | markdown | range queries; floor/ceiling; first/last/pop; split_off; multiset; the sortedcontainers equivalent | ready |
| 07 | [Stacks queues and deques](05-data-structures/07_stacks_queues_and_deques.md) | Core | markdown | Vec as stack; VecDeque ring buffer; BFS; monotonic stack and deque; channels as thread-safe queues | ready |
| 08 | [Heaps and priority queues](05-data-structures/08_heaps_and_priority_queues.md) | Core | markdown | BinaryHeap; Reverse; custom Ord; float priorities with total_cmp; top-k; k-way merge; two-heap median | ready |
| 09 | [Linked lists in Rust](05-data-structures/09_linked_lists_in_rust.md) | Core | markdown | LeetCode's ListNode; take/as_mut idioms; reverse/merge/fast-slow; std LinkedList; doubly linked via Rc/Weak vs arena; LRU cache | ready |
| 10 | [Trees in Rust](05-data-structures/10_trees_in_rust.md) | Core | markdown | LeetCode's TreeNode (Rc<RefCell>); traversals; BST; Box trees; arena trees; tries | ready |
| 11 | [Graphs union-find and arenas](05-data-structures/11_graphs_union_find_and_arenas.md) | Core | markdown | adjacency lists; grids; BFS/DFS with explicit stacks; topological sort; Dijkstra; union-find; the arena pattern | ready |
| 12 | [Advanced structures for DSA](05-data-structures/12_advanced_structures_for_dsa.md) | Stretch | markdown | bit tricks and bitsets; prefix sums; difference arrays; Fenwick tree; segment tree; DP tables | ready |
| 13 | [Choosing the right structure](05-data-structures/13_choosing_the_right_structure.md) | Core | markdown | decision guide; complete Python→Rust DSA cheat sheet; borrow-checker pitfalls in DSA code | ready |

## Track files

- [`interview.md`](interview.md) — 55 interview questions (ownership to PyO3, plus data structures for DSA) with collapsible answers, each linked to the lesson that teaches it
- `code/` — Cargo workspace: `examples` (one per lesson), `exercises` (with tests), `solutions`, and `projects/` (reference crates for the three projects)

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
