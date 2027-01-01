# Rust for data and ML — the ecosystem tour, and data-parallel code with rayon

**09 · Rust › Advanced · Lesson 09** · ~40 min · Level: Stretch · Prerequisites: [Lesson 01 — Concurrency: threads and channels](01_concurrency_threads_and_channels.md), [Lesson 07 — Performance and profiling](07_performance_and_profiling.md), [Lesson 08 — Rust and Python interop](08_rust_and_python_interop.md), [Lesson 05 — Iterators](../02-intermediate/05_iterators.md) · updated: 2026-11-13

> **Run the example:** `cargo run -p examples --bin a09_rust_for_data_and_ml` (from `09-rust/code`). It uses the `rayon` crate (version 1.12.0 when this lesson was written); no other crate is needed.
> **Check your exercises:** `cargo test -p exercises rust_for_data_and_ml` · solutions in `code/solutions/src/rust_for_data_and_ml.rs` (`cargo test -p solutions`)

## What you'll learn

- Name the main Rust libraries for **data** (Polars, arrow-rs, DataFusion, ndarray) and **machine learning** (linfa, candle, burn, Hugging Face tokenizers), and say what each is for.
- Decide when Rust is a good fit for a data or ML task, and when Python is still the right tool.
- Turn a sequential iterator into a **parallel** one with `rayon` (`par_iter`, `into_par_iter`), and use `fold` and `reduce` for results that combine.
- Read the compile error you get when a parallel closure tries to mutate shared state.

## Big picture

Most data science and ML code you write in this course is Python, but much of what runs underneath is not: NumPy's core is C, PyTorch's is C++, and a growing share of the newer tools is Rust. You met the reason in [lesson 08](08_rust_and_python_interop.md): put the hot path in a compiled language, keep Python as the interface. For data work, Rust adds two things that matter at scale: **safe parallelism** ([lesson 01](01_concurrency_threads_and_channels.md): no data races) and **predictable memory use** ([lesson 07](07_performance_and_profiling.md): you control allocations).

An everyday picture: Python is the kitchen's order screen, and a Rust library is the new, faster oven behind it. Often you use the oven through Python (`pip install polars`) without writing Rust at all. Sometimes you write Rust directly: for a service, a command-line tool, an embedded or in-browser model, or a library that others will call from Python.

## 1. The ecosystem tour (as of November 2026)

Libraries move quickly; **versions and status below were checked in November 2026**, but check the linked pages before you depend on a project. "Crate" means a Rust library (lesson 12 of the basics).

| Project | What it is | Python equivalent | Status and notes (November 2026) |
|---|---|---|---|
| [Polars](https://pola.rs/) | Columnar data-frame library with a lazy query optimiser, written in Rust, with Python bindings | pandas | Mature and widely used. Polars 2.0 (autumn 2026) made the **streaming engine** the default for `LazyFrame.collect()`, and row order is no longer guaranteed for joins and group-bys unless you ask for it. |
| [arrow-rs](https://github.com/apache/arrow-rs) | The Rust implementation of **Apache Arrow**, a standard columnar in-memory format, plus Parquet and compute kernels | `pyarrow` | Active Apache project, releasing a new major version every few months (59.x in mid-2026). The common language between Rust data tools. |
| [DataFusion](https://datafusion.apache.org/) | A SQL and DataFrame **query engine** built on Arrow, meant to be embedded in other systems | DuckDB (similar role) | Apache project; 54.0.0 was released in June 2026. Many databases and engines are built on it. |
| [ndarray](https://docs.rs/ndarray/) | N-dimensional arrays with slicing, broadcasting and views | NumPy | Stable and widely used for numeric work; no GPU. |
| [linfa](https://rust-ml.github.io/linfa/) | A toolkit of classical ML algorithms (clustering, regression, SVMs, preprocessing) | scikit-learn | Community project that mirrors scikit-learn's design; smaller than scikit-learn. Check its repository for recent releases. |
| [candle](https://github.com/huggingface/candle) | A minimalist ML framework from Hugging Face, focused on **inference** (running models, including transformers) | PyTorch (inference) | Active; small binaries, CPU and GPU backends. |
| [burn](https://burn.dev/) | A deep-learning framework (training and inference) with pluggable backends | PyTorch | Active; designed around Rust's type system and several back-ends. |
| [tokenizers](https://github.com/huggingface/tokenizers) | Hugging Face's fast text tokenisation library; the core is Rust, with Python bindings used by `transformers` | `tokenizers` / `tiktoken` | The Python package you may already use is a Rust extension module ([lesson 08](08_rust_and_python_interop.md)). Its README refers to a 1.0 release candidate. |

How they fit together: **Arrow** is the shared memory format, so Polars, DataFusion, `pyarrow` and many others can pass data **without copying** it. **Polars** and **DataFusion** sit on top as query engines; **ndarray** covers dense numeric arrays; **linfa**, **candle** and **burn** cover learning and inference; **tokenizers** prepares text for language models.

```mermaid
flowchart TD
    A["Arrow format: arrow-rs, pyarrow"] --> P["Polars: data frames"]
    A --> D["DataFusion: SQL engine"]
    N["ndarray: dense arrays"] --> L["linfa: classical ML"]
    N --> B["burn and candle: deep learning"]
    T["tokenizers: text to ids"] --> B
    P --> PY["Python through PyO3 bindings"]
    D --> PY
    T --> PY
```

**When to use Rust for data and ML, and when not:**

| Reach for Rust when | Stay in Python when |
|---|---|
| You ship a **service or CLI** and want one small binary with predictable latency | You are exploring data, plotting, or prototyping models |
| The data is larger than memory and you need control over allocations | The work is already one vectorised pandas, NumPy or SQL call |
| You write a **library** that Python will call (lesson 08) | You need the huge PyTorch ecosystem (pretrained models, training recipes, research code) |
| Inference must run on a device, in a browser (WebAssembly) or without Python | The team knows Python, and the bottleneck is not the language |

The honest default for this course: **learn the models in Python**, and use Rust where its strengths (speed, safety, deployment) pay for the extra effort. Polars is the easiest place to start: you can use it from Python today and read its Rust source when you are curious.

## 2. Data parallelism with rayon

The one tool in this lesson you can run is `rayon`, the standard library for **data parallelism**. [Lesson 01](01_concurrency_threads_and_channels.md) split a slice over threads by hand with `thread::scope`. `rayon` does it for you with a **thread pool** and **work stealing** (idle threads take work from busy ones): you change `iter()` to `par_iter()` and the same iterator chain runs on all cores.

```rust
use rayon::prelude::*;

let seq: f64 = data.iter().map(|x| x * x).sum();
let par: f64 = data.par_iter().map(|x| x * x).sum();
```

```text
== 1. a parallel iterator is a one-word change ==
  sum of squares equal within 1e-6: true
  rayon worker threads available: true
```

**What just happened:** `par_iter()` splits the slice into pieces, hands them to the pool's threads, and combines the partial sums. The result matches the sequential one to within rounding: floating-point addition is not exactly associative, so adding in a different order can change the last digits. That is why the example compares with a tolerance, and why you should never test parallel float code with `==`.

### Mean, variance and a histogram

Statistics follow the same pattern as the iterator lesson: `map` each item, then combine. When each thread needs its **own accumulator** (a histogram's counts), use `fold` (build one accumulator per piece) followed by `reduce` (merge accumulators):

```rust
let mean = data.par_iter().sum::<f64>() / n as f64;
let var = data.par_iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1) as f64;

let hist = data
    .par_iter()
    .fold(
        || vec![0usize; bins],                       // a fresh accumulator for each piece
        |mut h, &x| {
            h[((x * bins as f64) as usize).min(bins - 1)] += 1;
            h
        },
    )
    .reduce(
        || vec![0usize; bins],                       // the identity for merging
        |mut a, b| {
            a.iter_mut().zip(b).for_each(|(x, y)| *x += y);
            a
        },
    );
```

```text
== 2. mean and variance with map and reduce ==
  mean     = 0.4995 (a uniform [0,1) sample has mean 0.5)
  variance = 0.0834 (it has variance 1/12 = 0.0833)
== 3. a histogram with fold and reduce ==
  counts per bin: [40000, 40215, 39998, 39770, 40017], total = 200000
```

**What just happened:** 200 000 numbers from a deterministic hash-based generator (so the output is the same on every run) are close to uniform on [0, 1): mean near 0.5, variance near 1/12, and five bins with close to 40 000 values each. In the histogram, no thread ever touches another thread's counts: each `fold` piece owns its `Vec`, and `reduce` merges them pairwise. That is how Rust avoids both locks and data races: **give each thread its own data, then combine**.

### What rayon will not let you do

The tempting way to write a parallel loop is to mutate a shared variable. The compiler says no:

```rust
let data = vec![1, 2, 3, 4];
let mut doubled = Vec::new();
data.par_iter().for_each(|x| doubled.push(x * 2));
```

```text
error[E0596]: cannot borrow `doubled` as mutable, as it is a captured variable in a `Fn` closure
 --> src/main.rs:6:34
  |
5 |     let mut doubled = Vec::new();
  |         ----------- `doubled` declared here, outside the closure
6 |     data.par_iter().for_each(|x| doubled.push(x * 2));
  |                     -------------^^^^^^^-------------
  |                     |        |   |
  |                     |        |   cannot borrow as mutable
  |                     |        in this closure
  |                     expects `Fn` instead of `FnMut`

For more information about this error, try `rustc --explain E0596`.
```

**What the compiler is telling you:** `par_iter().for_each` runs the closure on many threads at once, so it requires a closure that can be called concurrently (`Fn`), not one that mutates captured state (`FnMut`). Pushing from several threads into one `Vec` would be a data race, and the type system rejects it before the program exists. The fixes are the ones from lesson 01: produce values and `collect` them (`data.par_iter().map(|x| x * 2).collect::<Vec<_>>()`, which keeps the original order), or fold-and-reduce as above, or share through `Mutex`/atomics (slower).

### Dot products, Monte Carlo and sorting

The example finishes with three more everyday jobs, each a one-liner:

```rust
let dot: f64 = a.par_iter().zip(&b).map(|(x, y)| x * y).sum();          // linear algebra building block

let inside = (0..samples).into_par_iter()                                // Monte Carlo: a parallel range
    .filter(|&i| { let (x, y) = (unit(2 * i), unit(2 * i + 1)); x * x + y * y < 1.0 })
    .count();
let pi = 4.0 * inside as f64 / samples as f64;

v.par_sort_unstable();                                                   // parallel sort
```

```text
== 4. dot product of two vectors ==
  dot = 1499504
== 5. Monte Carlo estimate of pi ==
  pi is about 3.148 from 400000 samples
== 6. sorting in parallel ==
  sorted: true, first three: [3, 16, 35]
```

**What just happened:** the Monte Carlo estimate counts how many random points in the unit square fall inside the quarter circle; the fraction approximates pi/4. With 400 000 samples the estimate is close to pi, not exact (the error shrinks like one over the square root of the sample count). Each sample depends only on its index `i`, so the points can be computed in any order on any thread and the **integer count is identical on every run**. This "independent per item" shape is exactly what parallel iterators like best.

**When parallelism does not help:** splitting work has overhead ([lesson 07](07_performance_and_profiling.md): measure!). For a few thousand cheap items, the sequential loop is often as fast or faster. Parallel iterators pay off when each item costs real work, or when there are many millions of items. And the work must be **CPU-bound**: for waiting (network, disk), use async ([lesson 02](02_async_rust_and_tokio.md)).

## From Python

| Python | Rust |
|---|---|
| `pandas.DataFrame` | `polars::DataFrame` (and Polars is also usable from Python) |
| `numpy.ndarray` | `ndarray::Array` |
| `pyarrow` | `arrow-rs` |
| DuckDB | DataFusion (embeddable SQL engine) |
| `scikit-learn` | `linfa` |
| PyTorch inference | `candle`, `burn` |
| `tokenizers` / `tiktoken` | `tokenizers` crate |
| `multiprocessing.Pool.map(f, items)` | `items.par_iter().map(f)`: no processes, no pickling, shared memory |
| `joblib.Parallel`, `numba.prange` | `rayon` parallel iterators |
| NumPy vectorisation to avoid loops | write the loop: the compiler vectorises it (but not a plain sum of floats), and `par_iter` spreads it over cores |

**The mental shift:** in Python you vectorise to escape the interpreter, and use processes to escape the GIL. In Rust neither is needed: an ordinary loop is fast, and a thread pool shares memory safely. In exchange, you give up the notebook-style interactivity and the breadth of the Python ML ecosystem, so the two languages are partners more than rivals.

## Common mistakes

- **Parallelising everything.** For small inputs the overhead wins. Measure with criterion ([lesson 07](07_performance_and_profiling.md)) before and after.
- **Mutating shared state in a parallel closure.** E0596 (or a `Mutex` bottleneck). Produce values with `map` and combine with `collect`, `sum`, `fold` and `reduce`.
- **Testing parallel float results with `==`.** Summation order changes the last digits. Compare with a tolerance.
- **Assuming parallel collection order.** `par_iter().map().collect::<Vec<_>>()` keeps the input order, but side effects (printing, pushing to a mutex-guarded list) do not run in order.
- **Using `rayon` for waiting.** Blocking on I/O inside a parallel iterator ties up pool threads. Use async for I/O and `rayon` for computation.
- **Rewriting what works.** If Polars or NumPy already does the job from Python, a Rust rewrite rarely pays; profile first.
- **Quoting versions from memory.** This landscape moves fast; check crates.io and each project's release page.

## Interview corner

**Q1. What is Apache Arrow and why do Rust and Python data tools share it?**

<details><summary>Answer</summary>

Arrow is a language-independent **columnar in-memory format** with a precisely specified memory layout. Because every library agrees on the layout, Polars (Rust), `pyarrow` (C++), DataFusion and others can hand each other the same buffers **without copying or converting**. `arrow-rs` is the Rust implementation.
</details>

**Q2. How does Polars differ from pandas?**

<details><summary>Answer</summary>

Polars is written in Rust, is columnar, runs on all cores, and offers a **lazy API**: you describe a query and an optimiser rearranges it (predicate and projection pushdown, parallel execution) before running it, and recent versions can stream data larger than memory. pandas executes eagerly, mostly single-threaded. Polars needs a different mental model (expressions instead of in-place edits and index labels).
</details>

**Q3. How does `rayon` achieve parallelism, and what stops data races?**

<details><summary>Answer</summary>

It keeps a global thread pool and splits an iterator's work recursively into tasks; idle threads **steal** tasks from busy ones. The parallel adapters require closures that are `Fn + Sync + Send` and items that are `Send`, so shared mutable state does not compile: you combine results with `reduce`, `sum` or `collect` (or an explicit `Mutex`/atomic) instead.
</details>

**Q4. Why can a parallel float sum differ from the sequential one?**

<details><summary>Answer</summary>

Floating-point addition is not associative: `(a + b) + c` can differ from `a + (b + c)` in the last bits. A parallel sum adds partial sums in a different grouping (and the grouping can vary with the number of threads), so results agree only within a tolerance. Integer sums are exact and identical.
</details>

**Q5. Where would you use `candle` or `burn` instead of PyTorch?**

<details><summary>Answer</summary>

Where deployment constraints matter: a small self-contained binary, a server without a Python runtime, a browser through WebAssembly, or an edge device. For research, training recipes and the pretrained-model ecosystem, PyTorch stays the default. A common split is to train in PyTorch and run inference through a Rust runtime.
</details>

## Exercises

Open `09-rust/code/exercises/src/rust_for_data_and_ml.rs`, add `use rayon::prelude::*;`, replace each `todo!()`, then run `cargo test -p exercises rust_for_data_and_ml` (from `09-rust/code`) until all four tests pass. A helper `unit(i: u64) -> f64` (a deterministic number in [0, 1)) is provided.

### Exercise 1 — a parallel mean (easy)

`parallel_mean(data: &[f64]) -> Option<f64>`: the mean using a parallel sum; `None` for an empty slice.

<details><summary>Solution</summary>

```rust
pub fn parallel_mean(data: &[f64]) -> Option<f64> {
    if data.is_empty() {
        None
    } else {
        Some(data.par_iter().sum::<f64>() / data.len() as f64)
    }
}
```

`par_iter().sum::<f64>()` is the parallel version of `iter().sum()`. The empty check avoids dividing by zero (which would give `NaN`).
</details>

### Exercise 2 — a parallel dot product (easy)

`parallel_dot(a: &[f64], b: &[f64]) -> f64`: multiply the two slices element by element and add up. If the lengths differ, ignore the extra items of the longer one.

<details><summary>Solution</summary>

```rust
pub fn parallel_dot(a: &[f64], b: &[f64]) -> f64 {
    a.par_iter().zip(b).map(|(x, y)| x * y).sum()
}
```

`zip` stops at the shorter slice, which gives the "ignore extras" behaviour for free; `zip` on a parallel iterator accepts a plain slice reference.
</details>

### Exercise 3 — a histogram with fold and reduce (hard)

`parallel_histogram(data: &[f64], bins: usize, min: f64, max: f64) -> Vec<usize>`: count the values in each of `bins` equal-width bins over `[min, max)`. Ignore values outside the range (and `max` itself). Each thread must have its own count vector; merge them with `reduce`.

<details><summary>Solution</summary>

```rust
pub fn parallel_histogram(data: &[f64], bins: usize, min: f64, max: f64) -> Vec<usize> {
    let width = (max - min) / bins as f64;
    data.par_iter()
        .fold(
            || vec![0usize; bins],
            |mut h, &x| {
                if x >= min && x < max {
                    let i = (((x - min) / width) as usize).min(bins - 1);
                    h[i] += 1;
                }
                h
            },
        )
        .reduce(
            || vec![0usize; bins],
            |mut a, b| {
                a.iter_mut().zip(b).for_each(|(x, y)| *x += y);
                a
            },
        )
}
```

`fold` creates one accumulator per piece, so there is no sharing; `reduce` adds two accumulators element by element. `.min(bins - 1)` guards against rounding pushing a value just below `max` into bin number `bins`.
</details>

### Exercise 4 — Monte Carlo pi (medium)

`monte_carlo_pi(samples: u64) -> f64`: for each `i` in `0..samples`, take the point `(unit(2 * i), unit(2 * i + 1))`; count the points with `x * x + y * y < 1.0` using a **parallel range**, and return four times the fraction. Because each point depends only on its index, the answer must be the same as a sequential loop gives.

<details><summary>Solution</summary>

```rust
pub fn monte_carlo_pi(samples: u64) -> f64 {
    let inside = (0..samples)
        .into_par_iter()
        .filter(|&i| {
            let (x, y) = (unit(2 * i), unit(2 * i + 1));
            x * x + y * y < 1.0
        })
        .count();
    4.0 * inside as f64 / samples as f64
}
```

`(0..n).into_par_iter()` is the parallel range. `count()` returns an integer, so the result does not depend on how the work was split. Using a real random generator shared between threads would break that property; deriving each number from the index keeps the run reproducible.
</details>

## Recap

- Rust's data and ML ecosystem (as of November 2026): **Polars** (data frames), **arrow-rs** (Arrow format), **DataFusion** (SQL engine), **ndarray** (arrays), **linfa** (classical ML), **candle** and **burn** (deep learning), **tokenizers** (text).
- Many of them are used **from Python** through bindings ([lesson 08](08_rust_and_python_interop.md)): you benefit without writing Rust.
- Use Rust where speed, safety and deployment matter; keep Python for exploration and the PyTorch ecosystem.
- `rayon` turns `iter()` into `par_iter()`; use `map` + `sum`/`collect`, or `fold` + `reduce` when each thread needs its own accumulator.
- Closures in parallel iterators cannot mutate shared state (E0596): the compiler prevents data races.
- Parallel float sums agree only within a tolerance; measure before assuming parallel is faster.

## Go deeper

- [Polars user guide](https://docs.pola.rs/) — expressions, lazy queries and the streaming engine.
- [Apache Arrow Rust (arrow-rs)](https://github.com/apache/arrow-rs) — the Rust Arrow and Parquet implementation, with release notes.
- [Apache DataFusion](https://datafusion.apache.org/) — the embeddable query engine, with release blog posts.
- [rayon documentation](https://docs.rs/rayon/1.12.0/rayon/) — parallel iterators, `fold`, `reduce`, `join` and the thread pool.
- [ndarray documentation](https://docs.rs/ndarray/) — arrays, views and broadcasting for NumPy users.
- [linfa](https://rust-ml.github.io/linfa/) — the scikit-learn-style toolkit and its algorithm list.
- [candle](https://github.com/huggingface/candle) and [burn](https://burn.dev/) — the two main Rust deep-learning frameworks.

**Next:** [04-projects · Project 01 — A grep and word-count command-line tool: clap, files, typed errors and tests](../04-projects/01_cli_tool.md).
