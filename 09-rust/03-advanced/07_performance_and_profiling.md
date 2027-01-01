# Performance and profiling — measure first, then make Rust fast

**09 · Rust › Advanced · Lesson 07** · ~75 min · Level: Core · Prerequisites: [Lesson 05 — Iterators](../02-intermediate/05_iterators.md), [Lesson 04 — Dispatch and memory layout](04_dispatch_and_memory_layout.md), [Lesson 01 — Concurrency: threads and channels](01_concurrency_threads_and_channels.md), [Lesson 10 — Collections](../01-basics/10_collections.md), [Lesson 12 — Modules, crates and Cargo](../01-basics/12_modules_crates_and_cargo.md) · updated: 2026-11-13

> **Run the example:** `cargo run --release -p examples --bin a07_performance_and_profiling` (from `09-rust/code`; also try it without `--release`).
> **Run the benchmarks:** `cargo bench -p examples --bench sum_squares` and `cargo bench -p examples --bench allocation` (they use the `criterion` crate, version 0.8.2 when this lesson was written).
> **Check your exercises:** `cargo test -p exercises performance_and_profiling` · solutions in `code/solutions/src/performance_and_profiling.rs` (`cargo test -p solutions`)

## What you'll learn

- Explain why **debug and release builds differ** by 10x to 100x, and always benchmark in release.
- Measure a function with `std::time::Instant` (quick check) and with **criterion** (statistics you can trust).
- Show that iterator chains and loops compile to the same machine code, and read a benchmark table.
- Describe how a `Vec` grows, and avoid needless **allocations** (`with_capacity`, reusing buffers, borrowing instead of cloning).
- Count allocations with a custom global allocator, and read a **flamegraph** (as text).
- Tune Cargo release profiles (`opt-level`, `lto`, `codegen-units`) and know their costs.
- Put Rust's speed next to Python's with real measured numbers, and draw conclusions that hold on any machine.

## Big picture

Rust has a reputation for speed, but speed does not come from the language alone: it comes from **the compiler, the build profile, the algorithm, and how often you touch the heap**. You can write slow Rust (a debug build, a clone in a hot loop) and you can write fast Rust without any trickery (iterators, slices, `Vec::with_capacity`). The skill is not guessing which: it is **measuring**.

An everyday picture: you want to shorten a commute. Buying a faster car (micro-optimising a loop) helps nothing if the journey is dominated by a level crossing (an allocation, a lock, a database call). A stopwatch at each leg of the trip tells you where the time goes. In software the stopwatch is a **benchmark** (how long does this function take?) and a **profiler** (where does the program spend its time?).

| Tool | Question it answers | Typical use |
|---|---|---|
| `Instant::now()` / `elapsed()` | "Roughly how long did that take?" | Quick check in a throwaway program |
| `criterion` | "Is version A faster than version B, and by how much, statistically?" | Benchmarks you keep in the repo |
| Profiler (`perf`, `samply`, flamegraph) | "Which functions burn the time?" | Finding the hot spot in a big program |
| Allocation counter | "How often do we ask the heap for memory?" | Hunting hidden `clone`, `format!`, `collect` |

> **Rule 0: do not optimise without a measurement.** Most code is not the bottleneck. Make it correct, make it clear, *then* measure, then fix the one thing the measurement points at.

```mermaid
flowchart TD
    A["Write it correct and clear"] --> B["Build in release mode"]
    B --> C{"Fast enough?"}
    C -->|"Yes"| Z["Stop"]
    C -->|"No"| D["Profile: find the hot spot"]
    D --> E["Change ONE thing"]
    E --> F["Benchmark before and after"]
    F --> G{"Faster?"}
    G -->|"Yes"| C
    G -->|"No"| H["Revert it"]
    H --> D
```

## 1. Debug versus release

`cargo build` and `cargo run` build in the **debug** profile: fast compile, no optimisations, extra checks. `cargo build --release` (or `cargo run --release`) uses the **release** profile: the compiler spends longer and optimises hard. The difference is not small. The example program runs the same job in both modes; its first line reports which one you are in:

```rust
println!("  debug assertions on (a debug build): {}", cfg!(debug_assertions));
```

The most visible difference: **overflow checks** are on in debug and off in release (lesson 02 of the basics introduced this). The same program:

```rust
fn main() {
    let big: u8 = std::hint::black_box(250);
    let sum = big + 10;
    println!("{sum}");
}
```

```text
# cargo run
thread 'main' panicked at src/main.rs:3:15:
attempt to add with overflow
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

# cargo run --release
4
```

**What just happened:** in debug the addition `250 + 10` was *checked* and panicked; in release the check is gone and the value silently wrapped around to `4` (260 minus 256). (`black_box` hides the constant from the compiler; without it the compiler would notice the overflow at build time.) That is one reason to run your tests in debug mode: they catch bugs the release build hides. The other, bigger difference is speed, because release enables **inlining**, **loop unrolling**, **vectorisation** (processing several numbers per instruction) and removes bounds-check overhead where it can prove it is safe.

Here is the example's section 2 on one machine. The job: sum the squares of the even numbers in a `Vec<u64>` of one million items, written as a `for` loop and as an iterator chain:

```text
# cargo run -p examples --bin a07_performance_and_profiling          (debug)
  loop     :   3.93ms
  iterator :   7.01ms

# cargo run --release -p examples --bin a07_performance_and_profiling
  loop     : 321.81µs
  iterator : 299.70µs
```

**What just happened:** release was about 12x faster for the loop and about 23x faster for the iterator chain. In debug the iterator chain is *slower* than the loop (every `filter`, `map` and `sum` step is a real function call that has not been inlined); in release both collapse to the same tight code. **Your numbers will differ** (CPU, load, even the run), but the shape holds everywhere: debug is dramatically slower, and it punishes abstractions the most. **Never judge Rust's speed from a debug build.**

## 2. Measuring with `Instant`

The quickest stopwatch is in `std`:

```rust
fn best_of(runs: usize, mut f: impl FnMut()) -> Duration {
    (0..runs)
        .map(|_| {
            let t = Instant::now();
            f();
            t.elapsed()
        })
        .min()
        .unwrap()
}

let t_loop = best_of(5, || {
    black_box(for_loop(black_box(&data)));
});
```

**What just happened:** we run the job several times and keep the **minimum**: noise from other programs can only add time, never subtract it, so the fastest run is the least polluted estimate. `std::hint::black_box` is a hint to the optimiser to treat a value as "used by someone you cannot see". Without it a clever compiler may notice that the result of `for_loop` is thrown away and delete the whole computation, leaving you timing nothing. This tool is fine for a coarse answer ("about 0.3 ms or about 3 ms?"), but it cannot tell you whether a 3% difference is real. For that you need statistics.

## 3. criterion: benchmarks with statistics

**criterion** is the standard benchmarking crate. It runs your function many times, warms the CPU caches first, collects dozens of samples, and reports a confidence interval. In this workspace it lives under `examples/benches/` as a normal dependency of the examples crate (`[dev-dependencies] criterion = "0.8.2"`), with these lines in `examples/Cargo.toml`:

```toml
[[bench]]
name = "sum_squares"
harness = false   # criterion brings its own main(), so switch off the built-in test harness
```

A benchmark file defines functions that take a `&mut Criterion`, groups them, and ends with two macros. This is the heart of `benches/sum_squares.rs`:

```rust
use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use std::hint::black_box;

fn bench(c: &mut Criterion) {
    let mut group = c.benchmark_group("sum_squares");
    for n in [1_000u64, 100_000] {
        let data: Vec<u64> = (0..n).collect();
        group.bench_with_input(BenchmarkId::new("iterator", n), &data, |b, d| {
            b.iter(|| iterator(black_box(d)))   // the closure inside iter() is what gets timed
        });
        // ... the same for `for_loop` and `indexed`
    }
    group.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
```

Three versions of the same job were measured: a `for i in 0..data.len()` index loop, a `for &x in data` loop and the iterator chain. Real output of `cargo bench -p examples --bench sum_squares` (trimmed; the middle number of each interval is the best estimate, and **numbers vary by machine**):

```text
sum_squares/indexed/1000       time:   [366.50 ns 375.92 ns 390.22 ns]
sum_squares/for_loop/1000      time:   [353.23 ns 354.22 ns 355.31 ns]
sum_squares/iterator/1000      time:   [361.83 ns 375.55 ns 391.74 ns]
sum_squares/indexed/100000     time:   [34.419 µs 34.509 µs 34.602 µs]
sum_squares/for_loop/100000    time:   [34.116 µs 34.547 µs 35.054 µs]
sum_squares/iterator/100000    time:   [34.245 µs 35.207 µs 36.534 µs]
```

**What just happened:** each line is `[lower bound, estimate, upper bound]` of the time per call. At both sizes the three versions are indistinguishable (their intervals overlap), and 100 times more data costs about 100 times more time (a linear algorithm, as expected). This is what "**zero-cost abstraction**" means ([lesson 04](04_dispatch_and_memory_layout.md)): the iterator chain with closures compiles to the same machine code as the hand-written loop, so you can choose the clearer style. The same is true of the indexed loop here, because the compiler can prove `i` is always in range and drops the bounds checks, but you should not rely on that: prefer iterators, and let clippy remind you:

```text
warning: the loop variable `i` is only used to index `data`
 --> src/main.rs:3:14
  |
3 |     for i in 0..data.len() {
  |              ^^^^^^^^^^^^^
  |
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.99.0/index.html#needless_range_loop
  = note: `#[warn(clippy::needless_range_loop)]` on by default
help: consider using an iterator
  |
3 -     for i in 0..data.len() {
3 +     for <item> in &data {
  |
```

**What the lint is telling you:** indexing in a loop makes the compiler (and the reader) check ranges you could have avoided; iterating directly cannot go out of bounds. In the benchmark file the index loop is kept on purpose, with `#[allow(clippy::needless_range_loop)]`.

Criterion also stores results in `target/criterion/` as HTML reports with plots, and on the next run compares against the previous run ("change: -3.1%, no change in performance detected").

## 4. Allocations: the hidden cost

Most slow Rust programs are slow because of the **heap**. Asking the allocator for memory costs far more than adding two numbers (it must find a free block and may take a lock), and freeing it costs again. Rust makes allocations *visible* (`Vec::new`, `String::from`, `Box::new`, `.clone()`, `.collect()`, `format!`) but not *loud*, so we need a way to count them.

### How a `Vec` grows

A `Vec` starts empty with **capacity** 0. When `push` finds it full, it allocates a bigger block (about double), copies the items across, and frees the old one. Watch it:

```rust
let mut v: Vec<u32> = Vec::new();
let mut capacities = vec![v.capacity()];
for i in 0..100 {
    v.push(i);
    if *capacities.last().unwrap() != v.capacity() {
        capacities.push(v.capacity());
    }
}
println!("  capacities seen while pushing 100 items: {capacities:?}");
let mut w: Vec<u32> = Vec::with_capacity(100);
w.extend(0..100);
println!("  with_capacity(100) stays at {}", w.capacity());
```

```text
== 3. how a Vec grows ==
  capacities seen while pushing 100 items: [0, 4, 8, 16, 32, 64, 128]
  with_capacity(100) stays at 100
```

**What just happened:** pushing 100 items caused six growths (0 to 4, then 4 to 8, 16, 32, 64, 128), each copying the contents. Doubling keeps the *average* cost of `push` constant (**amortised O(1)**), but when you know the size, reserving up front with `Vec::with_capacity(n)` does one allocation and zero copies. The exact growth factor and starting size (4 here, for small items) are implementation details of the standard library and may change; only "it grows geometrically" is a promise you can rely on.

### Counting allocations

To count allocations we install a tiny **global allocator** that wraps the system one and bumps a counter (it needs `unsafe impl GlobalAlloc`, which [lesson 06](06_unsafe_rust_and_ffi.md) on unsafe prepared you for; the code forwards every call unchanged, so it is safe in practice):

```rust
struct Counting;
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;
```

Then a helper `allocations_in(|| ...)` reads the counter before and after a closure. The results are exact and the same on every machine:

```text
== 4. counting allocations ==
  push into Vec::new()        : 9 allocations
  push into with_capacity(1000): 1 allocation
  100 x format!(...)           : 100 allocations
  one reused String            : 1 allocation
  cloning 50 Strings           : 51 allocations
  borrowing them instead       : 0 allocations
```

**What just happened:** line by line:

- Pushing 1000 `u32` into `Vec::new()` allocated 9 times (the first block, then 8 growths: 4, 8, ..., 1024 items). With `with_capacity(1000)` it was **once**.
- 100 calls to `format!` allocated 100 strings. Reusing one `String` with `clear()` and `write!` (from `std::fmt::Write`) allocated **once**, because `clear` keeps the capacity.
- Cloning a `Vec<String>` of 50 words costs 51 allocations (one for the vector, one per string). Borrowing (`.iter()`) costs **zero**. This is why "just clone it" in a hot loop is the classic Rust slowdown, and why the borrow checker's rules from lessons 06 and 07 are also a performance feature: they let you share without copying.

The criterion benchmark `benches/allocation.rs` times the effect for building a 10 000-item `Vec<u32>` (output trimmed, numbers vary by machine):

```text
build_vec_10000/push_grow      time:   [7.2813 µs 7.4460 µs 7.6379 µs]
build_vec_10000/with_capacity  time:   [5.8355 µs 6.0036 µs 6.2018 µs]
build_vec_10000/collect_range  time:   [449.67 ns 452.25 ns 455.95 ns]
```

**What just happened:** reserving up front was about 20% faster than growing. The big surprise is `collect_range`: building the same vector from `(0..n).collect()` was about **16 times** faster still. An iterator over a range knows its exact length (`size_hint`), so `collect` allocates once, and the optimiser then turns the fill loop into a vectorised block write. The lesson: *describe what you want* with iterators and let the library and compiler pick the fast path, and do not assume a hand-written loop is faster.

## 5. Flamegraphs, as text

When a whole program is slow and you do not know where, a **profiler** samples it: many times per second it records "which function is running, and who called it". A **flamegraph** draws the result: each box is a function, its width is the share of samples where it was on the stack, and callers sit below callees. Wide boxes at the top are the hot spots.

```bash
# not run here: needs a profiler (perf on Linux, Instruments on macOS) and often extra permissions
cargo install flamegraph            # a Cargo plug-in; installs once
cargo flamegraph --release --bin my_program     # writes flamegraph.svg
```

Release builds have no debug symbols by default, so function names may show as addresses. Add this to the *profile* section of your `Cargo.toml` while profiling:

```toml
[profile.release]
debug = true   # keep symbol information; does not change the optimisation level
```

Underneath, profilers produce **folded stacks**, one line per distinct call path with its sample count, which is what you can read without any picture. This is an *illustrative* example (typed by hand, not measured) for a program that parses lines, then counts words:

```text
main;run;parse_line;str::split 120
main;run;parse_line;String::from 340
main;run;count_words;HashMap::insert 90
main;run;count_words;<alloc>::clone 610
main;run 20
```

**How to read it:** the numbers are samples; the total is 1180, so `clone` inside `count_words` accounts for 610 / 1180, about 52% of the run time. That is where to look first: an avoidable `clone` (count it with the allocation counter above, then replace it with a borrow). The picture and the text carry the same information; what you do next is the same too: change **one** thing, benchmark, keep or revert.

Profilers to know (as of November 2026): `perf` (Linux), `samply` (cross-platform, opens the Firefox Profiler in the browser), `cargo flamegraph`, Instruments (macOS), and `dhat` / `heaptrack` for memory allocations. Their pages are linked under Go deeper.

## 6. Release profile knobs

The release profile is configurable in the workspace `Cargo.toml` (this lesson does not change the course workspace; these are for your own projects):

```toml
[profile.release]
opt-level = 3        # 0 = none, 3 = maximum speed (the default for release); "s" or "z" for small size
lto = "fat"          # link-time optimisation: optimise across crate boundaries (slower build, often faster code)
codegen-units = 1    # compile each crate as one unit: better optimisation, slower build
panic = "abort"      # no unwinding on panic: smaller and slightly faster; catch_unwind and thread panics then abort the process
```

| Knob | What you gain | What you pay |
|---|---|---|
| `lto = "fat"` or `"thin"` | Inlining across crates; often 5-20% in practice | Longer builds |
| `codegen-units = 1` | Better optimisation | Longer builds, no parallel codegen |
| `panic = "abort"` | Smaller binary, no unwind tables | A panic ends the whole process; `join()` can no longer report a thread panic |
| `opt-level = "z"` | Smallest binary | Slower code |

Measure each change with criterion; none of these is a guaranteed win, and the default release profile is already good. Also remember **`target-cpu=native`** (`RUSTFLAGS="-C target-cpu=native"`) can enable newer CPU instructions but produces a binary that may not run on other machines.

## From Python

Python's performance toolbox looks different: you usually do not make the interpreter faster, you **move the hot loop out of Python** (NumPy, a C extension, or, as the next lesson shows, Rust). The [Python memory and performance lesson](../../01-python/03-advanced/07_memory_and_performance.ipynb) uses `timeit`, `cProfile` and `tracemalloc`; each has a Rust counterpart.

| Python | Rust |
|---|---|
| `timeit.timeit(f, number=n)` | `criterion` (statistics) or `Instant` (quick) |
| `cProfile`, `py-spy`, `scalene` | `perf`, `samply`, `cargo flamegraph` |
| `tracemalloc` (who allocated memory) | a counting global allocator, `dhat`, `heaptrack` |
| "use NumPy / vectorise" | iterators over slices: the compiler vectorises them (but not a plain sum of floats, because a different order of additions can change the last digits) |
| The interpreter is the same for dev and production | **Debug and release are different builds**: only measure release |
| `sys.getsizeof`, `__slots__` to save memory | layout and size are exact and visible (`size_of`), fewer allocations by design |

Here is the same job measured in both languages: the sum of the squares of the even numbers in one million integers. The Python and Rust numbers come from the same machine, the best of 5 runs each (`timeit.repeat` for Python; the example binary for Rust). **Numbers vary by machine; the conclusions are what to keep.**

| Version | Time for 1 000 000 items | Relative to the fastest |
|---|---|---|
| Python `for` loop | 26.6 ms | about 80x slower |
| Python `sum(x*x for x in data if x % 2 == 0)` | 26.6 ms | about 80x slower |
| NumPy (`(a[a % 2 == 0] ** 2).sum()`) | 5.5 ms | about 17x slower |
| Rust loop, debug build | 3.9 ms | about 12x slower |
| Rust iterator chain, debug build | 7.0 ms | about 23x slower |
| Rust loop, release build | 0.32 ms | fastest |
| Rust iterator chain, release build | 0.30 ms | fastest |

**What to take from the table:** (1) Python's loop and its generator-expression cost the same, and both are dominated by interpreter overhead per item; (2) NumPy rescues you by running a compiled loop, but it makes several passes and temporary arrays (filter, square, sum); (3) release Rust does the whole job in a single pass with no temporaries; (4) a *debug* Rust build lands between pure Python and NumPy, which is why "Rust is slow" benchmarks are nearly always debug-build mistakes. The exact ratios depend on the CPU; the ordering (release Rust < NumPy < pure Python) does not.

**The mental shift:** in Python you ask "how do I avoid the interpreter?" In Rust the compiler already did, so you ask "where do I touch the heap, and did I build in release mode?"

## Visualize it

```mermaid
flowchart LR
    S["Source: iterator chain or loop"] --> D["Debug build: calls kept, checks on"]
    S --> R["Release build: inlining, vectorising, no overflow checks"]
    D --> DT["About 4 to 7 ms"]
    R --> RT["About 0.3 ms"]
    P["Pure Python loop"] --> PT["About 27 ms"]
    N["NumPy: compiled loop, several passes"] --> NT["About 5.5 ms"]
```

**Reading the diagram:** one piece of source can end up at very different speeds depending on the build mode (the two Rust branches), and Python's best answer is "call into compiled code". The times are the measured values from the table above for one machine; they are illustrative of the ordering, not of your hardware.

## Common mistakes

- **Benchmarking a debug build.** `cargo run` and `cargo bench` differ: `cargo bench` always uses an optimised profile, but a quick `cargo run` timing is debug. Use `--release` for any timing you will quote.
- **Optimising without measuring.** Guessing the bottleneck wastes days. Profile first, change one thing, re-measure, keep it only if the number moved beyond the noise.
- **Letting the optimiser delete your benchmark.** If the result is unused the compiler may remove the work. Wrap inputs and outputs in `std::hint::black_box`.
- **Timing once.** One run includes cold caches and OS noise. Take the minimum of several runs (or use criterion) and say "numbers vary by machine".
- **Cloning in a hot loop.** `.clone()` on `String` and `Vec` allocates. Borrow (`&str`, `&[T]`), or restructure ownership so the data moves.
- **Growing a `Vec` or `String` one push at a time when the size is known.** Use `with_capacity`, `reserve` or `collect` from an iterator with a known length.
- **`format!` or `to_string()` inside an inner loop.** Each call allocates. Reuse a buffer with `clear()` and `write!`.
- **Using `Vec::remove(0)` or `insert(0, ...)` in a loop.** Each call shifts every item (O(n)). Use `VecDeque`, or iterate and rebuild.
- **Assuming `lto` or `panic = "abort"` is free.** Both change build time or behaviour. Measure, and read what they do.
- **Trusting a micro-benchmark for a macro decision.** A tight benchmark ignores caches, I/O and contention. Confirm with a profile of the real program.

## Interview corner

**Q1. Why is a Rust program so much slower in debug than in release?**

<details><summary>Answer</summary>

Debug builds use `opt-level = 0`: no inlining, no loop optimisations or vectorisation, and overflow and debug assertions stay on. Abstractions such as iterator adapters remain real function calls. Release (`--release`) optimises hard, so closures and iterator chains collapse into tight loops. A 10x to 100x gap is normal; always measure release builds.
</details>

**Q2. What does "zero-cost abstraction" mean, and how would you check it?**

<details><summary>Answer</summary>

It means using a high-level construct (iterators, generics, closures) costs no more at run time than the hand-written low-level equivalent, because monomorphisation and inlining remove the abstraction at compile time. You check it empirically: benchmark both versions in release with criterion and compare the intervals, or inspect the generated assembly. Zero-cost does not mean free of work: the work is still done, just without extra overhead.
</details>

**Q3. How do you benchmark a function properly in Rust?**

<details><summary>Answer</summary>

Use `criterion` (a bench target with `harness = false`): it warms up, takes many samples, reports a confidence interval and compares with the previous run. Run in release, pass inputs and results through `std::hint::black_box` so the optimiser cannot delete the work, and benchmark with realistic input sizes. For a quick check, take the minimum of several `Instant` measurements.
</details>

**Q4. Where does hidden allocation come from, and how do you reduce it?**

<details><summary>Answer</summary>

`Vec` growth, `String` building, `format!`, `to_string`, `clone`, `collect`, `Box`, `Rc`/`Arc`. Reduce it by pre-sizing (`with_capacity`, `reserve`), reusing buffers (`clear` instead of creating new ones), borrowing instead of cloning, iterating without collecting, and returning iterators (`impl Iterator`) instead of vectors. Verify with an allocation counter or a heap profiler (`dhat`), not by guesswork.
</details>

**Q5. How does `Vec::push` stay fast if it sometimes reallocates?**

<details><summary>Answer</summary>

Capacity grows geometrically (roughly doubling), so reallocations become rarer as the vector grows; the total copying over n pushes is O(n), so each push is **amortised O(1)**. A single push can still be expensive, which matters for latency-sensitive code; `with_capacity` removes the surprise when the size is known.
</details>

**Q6. What are `lto`, `codegen-units` and `panic = "abort"`, and when would you use them?**

<details><summary>Answer</summary>

`lto` (link-time optimisation) lets the optimiser inline and optimise across crate boundaries. `codegen-units = 1` compiles a crate as one unit, giving the optimiser a global view at the cost of build time. `panic = "abort"` removes unwinding, shrinking the binary, but a panic then terminates the process. They are release-profile settings for shipped binaries; measure each one, since gains vary from none to double digits and build times grow.
</details>

**Q7. A Python data job is slow. When would you rewrite the hot part in Rust rather than use NumPy?**

<details><summary>Answer</summary>

When the work is not a clean array operation: per-item logic with branches, custom data structures, parsing, string handling, or many small steps that NumPy would split into several passes with temporary arrays. Rust runs it in one compiled pass and can use all cores safely. If the job is already a vectorisable array expression, NumPy is usually enough. Profile first to be sure the hot spot is where you think it is. The next lesson shows how to call Rust from Python.
</details>

## Exercises

Open `09-rust/code/exercises/src/performance_and_profiling.rs`, replace each `todo!()`, then run `cargo test -p exercises performance_and_profiling` (from `09-rust/code`) until all six tests pass. The tests check results and machine-independent facts (counts, bounds), never "faster than X ms", so they pass on any computer.

### Exercise 1 — an iterator chain (easy)

`sum_even_squares(data: &[u64]) -> u64`: the sum of the squares of the even numbers, written as **one iterator chain** (no mutable accumulator).

<details><summary>Solution</summary>

```rust
pub fn sum_even_squares(data: &[u64]) -> u64 {
    data.iter().filter(|&&x| x % 2 == 0).map(|&x| x * x).sum()
}
```

`filter` keeps the evens, `map` squares them, `sum` adds. Section 3 showed that this compiles to the same code as the loop. (Newer compilers may suggest `x.is_multiple_of(2)` in place of `x % 2 == 0`; both are correct.)
</details>

### Exercise 2 — one allocation (easy)

`squares(n: usize) -> Vec<u64>`: the squares of `0..n`, building the vector with a single up-front allocation. The test checks the contents and that the capacity is not wildly larger than needed.

<details><summary>Solution</summary>

```rust
pub fn squares(n: usize) -> Vec<u64> {
    let mut out = Vec::with_capacity(n);
    out.extend((0..n as u64).map(|i| i * i));
    out
}
```

`with_capacity(n)` allocates once; `extend` with an iterator of known length never needs to grow it. `(0..n as u64).map(|i| i * i).collect()` is equally good: `collect` uses the iterator's `size_hint` to allocate once.
</details>

### Exercise 3 — count the growths (medium)

`growth_count(n: usize, reserve: bool) -> usize`: push `n` numbers (`u32`) into a `Vec` and count how many times its capacity changed while pushing. With `reserve == true` the vector must start with `Vec::with_capacity(n)`, so the answer is `0`. Without it, `n = 0` gives `0`, `n = 1` gives `1`, and `n = 1000` gives between 5 and 12 (the exact number is an implementation detail).

<details><summary>Solution</summary>

```rust
pub fn growth_count(n: usize, reserve: bool) -> usize {
    let mut v: Vec<u32> = if reserve {
        Vec::with_capacity(n)
    } else {
        Vec::new()
    };
    let mut last = v.capacity();
    let mut changes = 0;
    for i in 0..n as u32 {
        v.push(i);
        if v.capacity() != last {
            changes += 1;
            last = v.capacity();
        }
    }
    changes
}
```

Compare `capacity()` after every push, as in section 4. The `if` is an expression, so the choice of constructor fits in one `let`.
</details>

### Exercise 4 — count words without allocating strings (medium)

`word_counts(text: &str) -> Vec<(&str, usize)>`: split `text` on whitespace and count each word. Use `&str` keys borrowed from the input (not `String`). Return the pairs sorted by count, highest first, then alphabetically. Notice the return type borrows from `text`.

<details><summary>Solution</summary>

```rust
pub fn word_counts(text: &str) -> Vec<(&str, usize)> {
    let mut map: HashMap<&str, usize> = HashMap::new();
    for w in text.split_whitespace() {
        *map.entry(w).or_insert(0) += 1;
    }
    let mut out: Vec<(&str, usize)> = map.into_iter().collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    out
}
```

`split_whitespace` yields slices of the original text, so the map holds `&str` keys and no word is copied. The elided lifetime ties the returned `&str`s to `text` (lifetimes lesson). `then` breaks ties alphabetically after the count comparison.
</details>

### Exercise 5 — O(n) moving average (hard)

`moving_average(data: &[f64], k: usize) -> Vec<f64>`: the mean of every window of `k` consecutive items, returning `data.len() - k + 1` values; return an empty vector if `k` is 0 or larger than the data. A version that re-adds `k` numbers per window is O(n·k); yours must keep a **running sum** and be O(n).

<details><summary>Solution</summary>

```rust
pub fn moving_average(data: &[f64], k: usize) -> Vec<f64> {
    if k == 0 || k > data.len() {
        return Vec::new();
    }
    let mut sum: f64 = data[..k].iter().sum();
    let mut out = Vec::with_capacity(data.len() - k + 1);
    out.push(sum / k as f64);
    for i in k..data.len() {
        sum += data[i] - data[i - k];
        out.push(sum / k as f64);
    }
    out
}
```

The first window is summed once; every later window adds the item that enters and subtracts the item that leaves. The output vector is sized exactly with `with_capacity`. The best optimisation is often a better algorithm, before any tuning of the machine code. (Floating-point rounding can accumulate in a running sum on very long inputs; the test uses a tolerance.)
</details>

### Exercise 6 — your own stopwatch (hard)

`best_of(runs: usize, f: impl FnMut()) -> Duration`: call `f` `runs` times, time each call with `Instant`, and return the **fastest** duration. If `runs` is 0, still call `f` once. The test uses a closure that sleeps 2 ms, so the result must be at least 2 ms and `f` must have been called exactly `runs` times.

<details><summary>Solution</summary>

```rust
pub fn best_of(runs: usize, mut f: impl FnMut()) -> Duration {
    (0..runs.max(1))
        .map(|_| {
            let start = Instant::now();
            f();
            start.elapsed()
        })
        .min()
        .unwrap()
}
```

`impl FnMut()` accepts closures that change captured variables (the test counts calls). `runs.max(1)` guarantees a non-empty iterator so `min()` returns `Some` and `unwrap` is safe. `Duration` implements `Ord`, which is why `min()` works.
</details>

## Recap

- **Measure first.** Make it correct, build in release, profile, change one thing, benchmark, keep or revert.
- Debug and release are different builds (10x to 100x apart; overflow checks differ). Never time a debug build.
- Use `Instant` (best of several runs) for a quick estimate and `criterion` with `std::hint::black_box` for trustworthy numbers.
- Iterator chains and loops compile to the same optimised code: write the clearer one.
- Allocations are the usual hidden cost: pre-size with `with_capacity`, reuse buffers, borrow instead of cloning, let `collect` use the iterator's length.
- A profiler (flamegraph, folded stacks) shows where time goes; keep symbols with `debug = true` in the release profile while profiling.
- `lto`, `codegen-units`, `panic = "abort"` trade build time or behaviour for speed or size: measure each.
- Rust in release beats pure Python by large factors and often NumPy too on non-trivial per-item work, but conclusions should be about ordering, not exact numbers.

## Go deeper

- [The Rust Performance Book](https://nnethercote.github.io/perf-book/) — Nicholas Nethercote's practical guide: build configuration, profiling, heap allocations, type sizes.
- [The Cargo Book: Profiles](https://doc.rust-lang.org/cargo/reference/profiles.html) — every `opt-level`, `lto`, `codegen-units`, `debug` and `panic` setting explained.
- [Criterion.rs documentation](https://bheisler.github.io/criterion.rs/book/) — the guide to writing and reading benchmarks, groups, throughput and comparing runs.
- [std::hint::black_box](https://doc.rust-lang.org/std/hint/fn.black_box.html) — what the optimisation barrier does and does not promise.
- [cargo-flamegraph](https://github.com/flamegraph-rs/flamegraph) — the Cargo plug-in that profiles a binary and writes a flamegraph SVG.
- [samply](https://github.com/mstange/samply) — a sampling profiler that opens its results in the Firefox Profiler.
- [Python documentation: timeit](https://docs.python.org/3/library/timeit.html) — the Python benchmarking tool behind the comparison table.

**Next:** [lesson 08 — Rust and Python interop](08_rust_and_python_interop.md).
