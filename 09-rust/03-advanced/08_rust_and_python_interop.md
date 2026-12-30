# Rust and Python interop — write the hot path in Rust, keep the Python API

**09 · Rust › Advanced · Lesson 08** · ~75 min · Level: Core · Prerequisites: [Lesson 07 — Performance and profiling](07_performance_and_profiling.md), [Lesson 11 — Error handling](../01-basics/11_error_handling.md), [Lesson 08 — Structs and methods](../01-basics/08_structs_and_methods.md), [Lesson 01 — Concurrency: threads and channels](01_concurrency_threads_and_channels.md), [Lesson 06 — Unsafe Rust and FFI](06_unsafe_rust_and_ffi.md) · updated: 2026-11-13

> **Run the example:** `cargo run -p examples --bin a08_rust_and_python_interop` (from `09-rust/code`). It is the pure-Rust core of the module, so it needs no Python.
> **The module:** `09-rust/code/pyo3_demo` (a workspace member). Build it into the course environment from the repository root: `.venv/bin/python -m maturin develop --release -m 09-rust/code/pyo3_demo/Cargo.toml`
> **Lab notebook:** [08_rust_and_python_interop_lab.ipynb](08_rust_and_python_interop_lab.ipynb) imports the compiled module, shows the exceptions, benchmarks it against pure Python and plots the result.
> **Check your exercises:** `cargo test -p exercises rust_and_python_interop` · solutions in `code/solutions/src/rust_and_python_interop.rs` (`cargo test -p solutions`)

## What you'll learn

- Explain why Python projects put their hot paths in Rust (Polars, pydantic-core, ruff, tokenizers) and when it is worth doing.
- Create a Python extension module with **PyO3** and build it with **maturin**.
- Expose **functions** and a **class** (`#[pyfunction]`, `#[pyclass]`, `#[pymethods]`) and know how arguments are converted.
- Map a Rust `Result` error onto a **Python exception** (including your own exception class) with `From<MyError> for PyErr`.
- **Release the GIL** around CPU-bound Rust code with `py.detach(...)` (called `allow_threads` before PyO3 0.26).
- Read the numbers: where Rust wins by a wide margin and where the cost of **crossing the boundary** eats the gain.

## Big picture

Python is wonderful for gluing things together and slow at tight loops. The usual cure is to move the hot loop into compiled code and keep Python as the friendly front end. For years that meant C (NumPy's core, `lxml`, `psycopg2`). Today it increasingly means **Rust**: the `Polars` data frames, `pydantic-core` (the validation engine behind Pydantic v2), the `ruff` linter, `uv`, `orjson` and Hugging Face `tokenizers` are Rust libraries that you call from Python. You write `import polars` and never see the Rust.

An everyday picture: a restaurant with a polite front-of-house (Python) and a fast kitchen (Rust). Customers order in the same words as always; the kitchen does the heavy work. **PyO3** is the pass-through window between them: it converts orders and dishes in both directions. **maturin** is the contractor that builds the kitchen and installs it in the restaurant.

| Approach | You write | Good for | Catch |
|---|---|---|---|
| Pure Python | Python | Everything that is not a bottleneck | Slow tight loops |
| NumPy / vectorised libraries | Python | Array maths that fits a library function | Awkward for per-item logic; temporary arrays |
| `ctypes` / `cffi` | Python + a C-style library | Calling an existing C library | Manual types, no safety, hand-written glue |
| C extension / Cython | C or Cython | Mature, widely used | Memory bugs, reference-counting by hand |
| **PyO3 + maturin** | Rust | New fast code with safe memory and easy threads | Another toolchain; boundary costs |
| Running Rust as a separate program | Rust | Isolation | Process start-up and serialisation per call |

```mermaid
flowchart LR
    P["Python code: import pyo3_demo"] --> W["Compiled module: pyo3_demo.so"]
    W --> C["PyO3 glue: convert arguments, catch errors"]
    C --> R["Your Rust functions and structs"]
    R --> C
    C --> W
    W --> P
```

## 1. The project: Cargo.toml, pyproject.toml and maturin

The demo module is a normal Cargo package, a member of this course's workspace, with one extra file for Python's tooling. These are the real files in `09-rust/code/pyo3_demo/`:

```toml
# Cargo.toml
[package]
name = "pyo3_demo"
version.workspace = true
edition.workspace = true

[lib]
name = "pyo3_demo"
crate-type = ["cdylib"]   # build a C-compatible dynamic library: .so / .dylib / .pyd
test = false              # the module is tested from Python, not with `cargo test`

[dependencies]
pyo3 = "0.30.1"
```

```toml
# pyproject.toml  (what Python's build tools read)
[build-system]
requires = ["maturin>=1.9.4,<2.0"]
build-backend = "maturin"

[project]
name = "pyo3-demo"
version = "0.1.0"
requires-python = ">=3.9"

[tool.maturin]
module-name = "pyo3_demo"
```

**What just happened:** `crate-type = ["cdylib"]` tells Cargo to produce a dynamic library that Python can `import` (a Python extension module is exactly a shared library with a special entry point). `pyproject.toml` tells `pip` and `maturin` how to build and name the package. The module name (`pyo3_demo`) must match the library name, or Python reports `dynamic module does not define module export function`.

Build and install it into the virtual environment (this is the command used for this lesson; run it from the repository root):

```bash
.venv/bin/python -m pip install maturin          # once; maturin 1.16.0 when this lesson was written
.venv/bin/python -m maturin develop --release -m 09-rust/code/pyo3_demo/Cargo.toml
```

```text
   Compiling pyo3 v0.30.1
   Compiling pyo3_demo v0.1.0 (.../09-rust/code/pyo3_demo)
    Finished `release` profile [optimized] target(s) in 6.14s
📦 Built wheel for CPython 3.14 to /tmp/.../pyo3_demo-0.1.0-cp314-cp314-linux_x86_64.whl
✏️ Setting installed package as editable
🛠 Installed pyo3-demo-0.1.0
```

**What just happened:** `maturin develop` compiled the crate and installed the result into the active virtual environment, like `pip install -e .` would for a pure-Python project. `--release` matters: a debug build of the Rust code is slow ([lesson 07](07_performance_and_profiling.md)). After editing the Rust code, run the command again to rebuild; then restart your Python session so it re-imports the module.

Four practical notes about the build (as of November 2026, PyO3 0.30, maturin 1.16):

- **No `extension-module` feature needed.** Older guides tell you to enable PyO3's `extension-module` feature. It is now **deprecated**: maturin 1.9.4 and later set the environment variable `PYO3_BUILD_EXTENSION_MODULE` for you, which disables linking to `libpython` only when building the distributable module. The feature disabled linking for *every* target and broke `cargo test` in workspaces.
- **`cargo build --workspace` still works.** Without the feature, PyO3 links to `libpython` like a normal program. It finds the interpreter on your `PATH` (or the one named by the environment variable `PYO3_PYTHON`, for example `PYO3_PYTHON=.venv/bin/python cargo build --workspace`). On this course's setup no variable was needed.
- **Use a virtual environment.** `maturin develop` installs into the active environment; run it through `.venv/bin/python -m maturin` to be sure which one.
- **Distribution.** `maturin build --release` produces a wheel you can share; `maturin publish` uploads it to PyPI. Building wheels for several Python versions at once is simplified with the `abi3` stable-ABI option (see the PyO3 guide).

## 2. Functions: `#[pyfunction]` and `#[pymodule]`

A Rust function becomes a Python function with one attribute. The module is declared with `#[pymodule]` on a `mod`, and each exported item is named with `#[pymodule_export]`. This is the heart of `pyo3_demo/src/lib.rs`:

```rust
use pyo3::prelude::*;

/// Sum of the squares of the numbers in a list (Python list of ints in, int out).
#[pyfunction]
fn sum_of_squares(values: Vec<i64>) -> i64 {
    values.iter().map(|v| v * v).sum()
}

#[pymodule]
mod pyo3_demo {
    #[pymodule_export]
    use super::sum_of_squares;
}
```

```python
>>> import pyo3_demo
>>> pyo3_demo.sum_of_squares([1, 2, 3, 4])
30
>>> pyo3_demo.sum_of_squares.__doc__
'Sum of the squares of the numbers in a list (Python list of ints in, int out).'
```

**What just happened:** the doc comment became the Python docstring. At each call PyO3 **converted** the argument: a Python `list` of `int` was turned into a Rust `Vec<i64>` (checking that every item really is an integer that fits in 64 bits), the Rust code ran, and the `i64` result became a Python `int`. The common conversions:

| Python | Rust parameter or return type |
|---|---|
| `int` | `i64`, `u64`, `usize`, ... (an `OverflowError` if it does not fit) |
| `float` | `f64` |
| `bool` | `bool` |
| `str` | `&str` (borrowed) or `String` (owned) |
| `list`, `tuple` | `Vec<T>`, `(A, B)` (a tuple returns as a Python tuple) |
| `dict` | `HashMap<K, V>` |
| `None` / missing | `Option<T>` |
| any object | `Bound<'py, PyAny>` (a handle to a Python object) |

Converting a `list` into a `Vec` **copies** it, which matters for speed (section 6). Wrong types are rejected with `TypeError`, with no extra code from you.

## 3. Classes: `#[pyclass]` and `#[pymethods]`

A Rust `struct` becomes a Python class with `#[pyclass]`; its `impl` block, marked `#[pymethods]`, defines the methods. `#[new]` is the constructor, `#[getter]` makes a read-only attribute, and `__repr__` is the usual special method:

```rust
#[pyclass]
struct Stats {
    count: u64,
    mean: f64,
    m2: f64,
}

#[pymethods]
impl Stats {
    #[new]
    fn new() -> Self {
        Stats { count: 0, mean: 0.0, m2: 0.0 }
    }

    fn push(&mut self, x: f64) {
        self.count += 1;
        let delta = x - self.mean;
        self.mean += delta / self.count as f64;
        self.m2 += delta * (x - self.mean);
    }

    #[getter]
    fn mean(&self) -> f64 {
        self.mean
    }

    fn __repr__(&self) -> String {
        format!("Stats(count={}, mean={:.3})", self.count, self.mean)
    }
}
```

```python
>>> s = pyo3_demo.Stats()
>>> for x in [2, 4, 4, 4, 5, 5, 7, 9]:
...     s.push(x)
>>> s
Stats(count=8, mean=5.000)
>>> s.mean, round(s.variance(), 4)
(5.0, 4.5714)
```

**What just happened:** the state (`count`, `mean`, `m2`) lives in Rust memory, and Python holds a reference-counted handle to it. `&mut self` in `push` works because PyO3 checks at run time that Python is not borrowing the object twice (a mutable borrow that conflicts raises `RuntimeError: Already borrowed`, the same one-writer rule as [lesson 07](../01-basics/07_references_and_borrowing.md), enforced dynamically here). The numbers pushed from Python (`int`s) were converted to `f64` at each call. This is Welford's algorithm, which updates a running mean and variance without storing the data. Exercise 3 asks you to implement it in plain Rust.

## 4. Errors: Rust `Result` to Python exception

In Rust, failure is a value (`Result<T, E>`, [lesson 11](../01-basics/11_error_handling.md)). In Python, failure is an exception. PyO3 connects the two: a `#[pyfunction]` may return `PyResult<T>` (that is, `Result<T, PyErr>`), and any error type with an `impl From<MyError> for PyErr` can be returned through `?`. You decide which Python exception each Rust error becomes:

```rust
use pyo3::exceptions::{PyOverflowError, PyValueError};

pyo3::create_exception!(pyo3_demo, DemoError, PyValueError, "Raised when a string is not a valid number.");

#[derive(Debug)]
enum ParseError {
    Empty,
    NotANumber(String),
    TooBig,
}

impl From<ParseError> for PyErr {
    fn from(err: ParseError) -> PyErr {
        match err {
            ParseError::Empty => PyValueError::new_err("empty input"),
            ParseError::NotANumber(s) => DemoError::new_err(format!("not a number: {s:?}")),
            ParseError::TooBig => PyOverflowError::new_err("number does not fit in 64 bits"),
        }
    }
}

#[pyfunction]
fn parse_number(text: &str) -> PyResult<u64> {
    Ok(parse_u64(text)?)   // `?` converts ParseError into PyErr through the From impl
}
```

```text
>>> for text in ["42", "", "abc", "-5", "9" * 30]: ...
            '42' -> 42
              '' -> ValueError: empty input
           'abc' -> DemoError: not a number: "abc"
            '-5' -> DemoError: not a number: "-5"
  '999999999999' -> OverflowError: number does not fit in 64 bits
```

**What just happened:** `parse_u64` knows nothing about Python: it returns a plain Rust error. The `From` impl is the *only* place that decides how it looks in Python, and the `?` operator uses it automatically (lesson 11's `?` calls `From::from` on the error). `create_exception!` made a brand-new Python exception class, `pyo3_demo.DemoError`, that **inherits from `ValueError`**, so Python code can catch it narrowly (`except pyo3_demo.DemoError`) or broadly (`except ValueError`). A Rust **panic** inside a `#[pyfunction]` does not crash the interpreter: PyO3 catches it and raises `pyo3_runtime.PanicException`, a `BaseException` subclass (so a bare `except Exception` will not swallow it). Design your API so that expected failures are `Result`s, not panics.

The design lesson matches lesson 11: keep your core logic in plain Rust types with plain Rust errors, and put the Python mapping in a thin layer. The example program of this lesson (`a08_rust_and_python_interop`) is exactly that core, runnable and testable without Python, and the exercises are its pieces.

## 5. Releasing the GIL

Python's default build runs one thread of Python at a time (the **GIL**, [lesson 01](01_concurrency_threads_and_channels.md) of this section and the Python concurrency lesson). While your Rust function runs it holds that lock, so every other Python thread waits, even though Rust itself could use all your cores. If the Rust code does not need to touch Python objects, it can **let go** of the lock for the duration of its work:

```rust
/// Keeps the GIL while it runs: other Python threads wait.
#[pyfunction]
fn collatz_longest(lo: u64, hi: u64) -> (u64, u32) {
    collatz_longest_in(lo, hi)
}

/// Releases the GIL around the Rust loop: other Python threads can run at the same time.
#[pyfunction]
fn collatz_longest_nogil(py: Python<'_>, lo: u64, hi: u64) -> (u64, u32) {
    py.detach(|| collatz_longest_in(lo, hi))
}
```

**What just happened:** a `#[pyfunction]` that asks for a `py: Python<'_>` parameter receives a token that proves "this thread currently holds the GIL". `py.detach(closure)` runs the closure with the lock **released** and takes it back afterwards, even if the closure panics. In PyO3 versions before 0.26 this method was called `allow_threads`; it was renamed `detach` (as of November 2026, `detach` is the current name; check the version you use). The closure may only contain code that is safe without the GIL, and the compiler enforces it. Try to use a Python object inside the closure:

```rust
#[pyfunction]
fn shout(py: Python<'_>) -> usize {
    let s = PyString::new(py, "hello");
    py.detach(move || s.len().unwrap_or(0))
}
```

```text
error[E0277]: `*mut pyo3::Python<'static>` cannot be sent between threads safely
   --> src/main.rs:7:15
    |
  7 |     py.detach(move || s.len().unwrap_or(0))
    |        ------ -------^^^^^^^^^^^^^^^^^^^^^
    |        |      |
    |        |      `*mut pyo3::Python<'static>` cannot be sent between threads safely
    |        |      within this `{closure@src/main.rs:7:15: 7:22}`
    |        required by a bound introduced by this call
    |
    = help: within `{closure@src/main.rs:7:15: 7:22}`, the trait `Send` is not implemented for `*mut pyo3::Python<'static>`
    ...
    = note: required for `{closure@src/main.rs:7:15: 7:22}` to implement `Ungil`
note: required by a bound in `pyo3::Python::<'py>::detach`
   --> ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/pyo3-0.30.1/src/marker.rs:564:12
    |
562 |     pub fn detach<T, F>(self, f: F) -> T
    |            ------ required by a bound in this associated function
563 |     where
564 |         F: Ungil + FnOnce() -> T,
    |            ^^^^^ required by this bound in `Python::<'py>::detach`
```

(Several lines of "required because it appears within the type ..." notes are elided at the `...`.) **What the compiler is telling you:** `detach` needs the closure to be `Ungil`, a marker trait that PyO3 implements for closures that capture nothing GIL-bound. A `Bound<PyString>` carries the `Python` token, which is deliberately **not** `Send`, so the closure is rejected. It is the `Send` machinery from lesson 01 used to protect Python's memory: the type system forbids touching Python objects without the lock. The fix is to compute with plain Rust values inside the closure (numbers, `Vec`s, `String`s) and build Python objects again afterwards.

Python 3.13 added an experimental free-threaded build with no GIL, and Python 3.14 officially supports it. PyO3 modules can declare themselves safe for that build; check the PyO3 guide's free-threading chapter before you rely on it. On the standard build, releasing the GIL is the way to get parallelism.

## 6. What does it buy? Measured numbers

The lab notebook runs every experiment below; these are real numbers from one machine, the best of several runs (**numbers vary by machine**, so trust the *shape*).

**Compute-heavy call** (`collatz_longest(1, N)`: a tight integer loop, millions of steps for the larger N):

| N | Pure Python | Rust through PyO3 | Speed-up |
|---|---|---|---|
| 2 000 | 5.02 ms | 0.130 ms | about 39x |
| 8 000 | 25.44 ms | 0.601 ms | about 42x |
| 32 000 | 121.26 ms | 2.746 ms | about 44x |

**Call that converts a big list** (`sum_of_squares` on 200 000 Python ints):

| Version | Time |
|---|---|
| Pure Python `sum(v * v for v in values)` | 4.64 ms |
| Rust, input is a Python `list` | 1.42 ms |
| NumPy on a ready-made `int64` array | 0.086 ms |

**Four Python threads on one big range** (`collatz_longest` over 1 to 600 000):

| Version | Time |
|---|---|
| One call, one thread | 65.7 ms |
| 4 threads, GIL kept | 68.9 ms |
| 4 threads, GIL released (`py.detach`) | 25.6 ms |

**What to take from these:**

1. **Heavy work per call wins big.** The Rust loop is dozens of times faster than the Python loop, and the ratio holds as N grows, because the interpreter's per-operation cost is gone.
2. **Crossing the boundary has a price.** The list version is only about 3x faster, because most of the time goes into converting 200 000 Python objects into a Rust `Vec`. A NumPy array already holds compact numbers in memory, and NumPy's compiled loop beat the converting call by 16x. **Design rule: few calls, lots of work per call, compact data** (NumPy arrays through the `numpy` crate, `bytes`, or Apache Arrow buffers) for large inputs.
3. **Releasing the GIL is what lets threads help.** Without it four threads were no faster than one call (a little slower, from thread overhead); with it they ran in parallel and finished in a fraction of the time. The size of that fraction depends on how many cores you have.

## From Python

You already use this every day without knowing it: when you call `polars.read_csv`, `orjson.dumps` or `pydantic.BaseModel(...)`, Python code calls into a compiled Rust module through exactly the mechanism of this lesson. What changes when *you* write it:

| In Python you write | In the Rust module |
|---|---|
| `def f(x): ...` | `#[pyfunction] fn f(x: T) -> U` with a typed signature |
| `class C: def __init__(self): ...` | `#[pyclass] struct C` + `#[pymethods] impl C { #[new] fn new() ... }` |
| `@property` | `#[getter]` |
| `def __repr__(self)` | `fn __repr__(&self) -> String` inside `#[pymethods]` |
| `raise ValueError("...")` | `return Err(PyValueError::new_err("..."))`, or a Rust error plus `From<E> for PyErr` and `?` |
| `class MyError(ValueError): pass` | `create_exception!(module, MyError, PyValueError)` |
| `with ThreadPoolExecutor() as pool` over CPU-bound work (stuck behind the GIL) | `py.detach(\|\| ...)` and real Rust threads or `rayon` |
| `import mod` after `pip install` | `import mod` after `maturin develop` or `pip install` of a wheel |
| `numpy` to avoid Python loops | Rust loops are fast too; pass NumPy buffers with the `numpy` crate |

**What stays the same for Python users:** the module looks like any other. They `import` it, call functions, catch ordinary exceptions, read docstrings and type-check against a `.pyi` stub file (a package can ship hand-written or generated stubs).

**The mental shift:** the boundary is a **contract between two type systems**. Python values are dynamic and reference counted; Rust values have exact types and an owner. Every argument is *converted* at the call, and every conversion can fail (`TypeError`, `OverflowError`) or cost time. Write the Rust core as an ordinary, well-tested Rust library, then wrap it thinly.

## Visualize it

```mermaid
sequenceDiagram
    participant Py as Python thread
    participant Glue as PyO3 glue
    participant Rs as Rust function
    Py->>Glue: collatz_longest_nogil(1, 600000)
    Glue->>Glue: convert arguments to u64
    Glue->>Rs: call with GIL held
    Rs->>Rs: py.detach: release the GIL
    Note over Rs: other Python threads run now
    Rs->>Rs: heavy loop, no Python objects touched
    Rs->>Glue: result (u64, u32), GIL re-acquired
    Glue->>Py: build a Python tuple
```

**Reading the diagram:** the call crosses into Rust through glue code that converts the arguments. The Rust function gives the GIL back while it works on plain Rust values, which is why other threads can run. When the loop is done the GIL is taken again, and only then is the answer turned into a Python object. Every arrow into or out of the glue is a conversion, which is why *few, fat calls* beat many tiny ones.

## Common mistakes

- **Benchmarking a debug build.** `maturin develop` without `--release` builds an unoptimised module that can be slower than Python. Always add `--release` for measurements.
- **Forgetting to rebuild or restart.** After editing Rust code, rerun `maturin develop` **and** restart the Python process (or kernel); an old import stays in memory.
- **Calling Rust once per item.** A Python loop calling a tiny Rust function a million times pays the conversion and call overhead a million times. Pass the whole collection and loop in Rust.
- **Passing huge Python lists as `Vec<T>`.** Each element is converted and copied. Use NumPy arrays or Arrow buffers with a zero-copy crate for large data.
- **Panicking on bad input.** A panic becomes `PanicException`, which is not an `Exception` subclass and is hard to handle. Return `PyResult` and raise `ValueError` or a custom exception.
- **Using `unwrap()` in the glue layer** for the same reason.
- **Mismatched module names.** The `#[pymodule]` name, the `[lib] name` and `module-name` in `pyproject.toml` must agree, or the import fails with `PyInit_...` missing.
- **Releasing the GIL around code that needs Python objects.** The compiler stops you (E0277 on `Ungil`). Convert to plain Rust values first.
- **Holding `&mut self` across a callback into Python.** If Python code re-enters the same object, PyO3 raises `RuntimeError: Already borrowed`. Keep methods short and do not call back into Python while mutably borrowed.
- **Following an old tutorial literally.** PyO3 changes between releases: `allow_threads` became `detach`, `extension-module` is deprecated, the old "GIL pool" API is gone. Check the guide for the version in your `Cargo.toml`.

## Interview corner

**Q1. Why would a Python project move code to Rust, and how is it exposed to Python?**

<details><summary>Answer</summary>

To remove interpreter overhead from hot paths (tight loops, parsing, validation, data processing) while getting memory safety and easy multithreading, which C extensions do not give for free. The Rust code is compiled into a shared library that follows the CPython extension-module convention; PyO3 generates the glue (argument conversion, exception handling, reference counting) and maturin builds and packages it as a wheel. Python users just `import` it. Examples: Polars, pydantic-core, ruff, tokenizers.
</details>

**Q2. What do PyO3 and maturin each do?**

<details><summary>Answer</summary>

PyO3 is the Rust crate: attribute macros (`#[pyfunction]`, `#[pyclass]`, `#[pymethods]`, `#[pymodule]`) that generate the Python-facing code, plus types for Python objects and conversions. maturin is the build tool: it compiles the crate as a `cdylib`, sets the right linker options, names the file, and installs it (`maturin develop`) or builds and publishes a wheel (`maturin build`, `maturin publish`).
</details>

**Q3. How do Rust errors reach Python code?**

<details><summary>Answer</summary>

A `#[pyfunction]` returns `PyResult<T>` (that is, `Result<T, PyErr>`). Your own error types implement `From<MyError> for PyErr`, so the `?` operator converts them and picks the Python exception class (`ValueError`, `OverflowError` or a custom class made with `create_exception!`). Python sees an ordinary exception. Panics are caught and become `PanicException`.
</details>

**Q4. What does releasing the GIL mean, and why can it help?**

<details><summary>Answer</summary>

The GIL lets one thread run Python bytecode at a time. A native function holds it by default. If the function only works on plain Rust data, it can release the lock (`py.detach(|| ...)`) while it runs, so other Python threads can execute and several Rust computations can run on different cores at once. The closure cannot use Python objects, which PyO3 enforces with the `Ungil` bound; the GIL is re-acquired when the closure returns.
</details>

**Q5. Why can calling a Rust function from Python be slower than expected?**

<details><summary>Answer</summary>

Arguments and results are converted between Python objects and Rust types, and collections are copied: a Python `list` of a million ints becomes a `Vec<i64>` by visiting every object. Many small calls multiply that overhead. Prefer few calls with substantial work each, and pass compact buffers (NumPy arrays, `bytes`, Arrow) that Rust can read without copying.
</details>

**Q6. How would you test an extension module like this?**

<details><summary>Answer</summary>

Keep the logic in plain Rust functions and unit-test those with `cargo test` (no Python needed). Test the Python-facing layer from Python with `pytest` after `maturin develop`, covering conversions, exceptions and the class behaviour. Run both in CI, and build wheels for each supported Python version and platform (or use `abi3`).
</details>

**Q7. How does this compare with using NumPy, Cython or `ctypes`?**

<details><summary>Answer</summary>

NumPy is best when the work is array maths that already exists as a vectorised function. Cython compiles Python-like code to C but you still manage C-level safety. `ctypes` calls an existing C library with manual type declarations and no safety. PyO3 gives you Rust's memory safety and thread safety with generated glue; it suits new, non-trivial native code, at the price of an extra toolchain and boundary costs that you design around.
</details>

## Exercises

The exercises are the pure-Rust pieces of the module (the example program `a08_rust_and_python_interop` shows them working together), so you can do them without building the Python side. Open `09-rust/code/exercises/src/rust_and_python_interop.rs`, replace each `todo!()`, then run `cargo test -p exercises rust_and_python_interop` (from `09-rust/code`) until all five tests pass. For a hands-on Python side, do the four exercises in the lab notebook.

### Exercise 1 — parse and classify (medium)

`parse_number(text: &str) -> Result<u64, ParseError>`: trim the text and parse it as a `u64`. Blank input is `ParseError::Empty`, a number that is too large is `ParseError::TooBig`, anything else (letters, a minus sign) is `ParseError::NotANumber(text.to_string())`. Hint: `str::parse` fails with a `ParseIntError`, whose `.kind()` is an `IntErrorKind` you can match on.

<details><summary>Solution</summary>

```rust
pub fn parse_number(text: &str) -> Result<u64, ParseError> {
    use std::num::IntErrorKind;
    text.trim().parse::<u64>().map_err(|e| match e.kind() {
        IntErrorKind::Empty => ParseError::Empty,
        IntErrorKind::PosOverflow => ParseError::TooBig,
        _ => ParseError::NotANumber(text.to_string()),
    })
}
```

`map_err` turns the standard library's error into ours. `-5` fails with `InvalidDigit` for a `u64`, which falls into the `_` arm. This is the function that sits behind `pyo3_demo.parse_number`.
</details>

### Exercise 2 — name the Python exception (easy)

`python_exception_name(err: &ParseError) -> &'static str`: return `"ValueError"` for `Empty`, `"DemoError"` for `NotANumber`, `"OverflowError"` for `TooBig`. This is the decision a `From<ParseError> for PyErr` impl makes.

<details><summary>Solution</summary>

```rust
pub fn python_exception_name(err: &ParseError) -> &'static str {
    match err {
        ParseError::Empty => "ValueError",
        ParseError::NotANumber(_) => "DemoError",
        ParseError::TooBig => "OverflowError",
    }
}
```

An exhaustive `match`: if you add a fourth variant, the compiler forces you to decide which Python exception it becomes.
</details>

### Exercise 3 — a statistics class (medium)

Implement `Stats` (`new`, `push(f64)`, `count`, `mean`, `variance`) using Welford's running algorithm: on each value, `count += 1`, `delta = x - mean`, `mean += delta / count`, `m2 += delta * (x - mean)`. `variance()` is `m2 / (count - 1)`, or `None` with fewer than two values. This is the struct that `#[pyclass]` exposes in the module.

<details><summary>Solution</summary>

```rust
impl Stats {
    pub fn new() -> Self {
        Stats::default()
    }

    pub fn push(&mut self, x: f64) {
        self.count += 1;
        let delta = x - self.mean;
        self.mean += delta / self.count as f64;
        self.m2 += delta * (x - self.mean);
    }

    pub fn count(&self) -> u64 {
        self.count
    }

    pub fn mean(&self) -> f64 {
        self.mean
    }

    pub fn variance(&self) -> Option<f64> {
        if self.count < 2 {
            None
        } else {
            Some(self.m2 / (self.count - 1) as f64)
        }
    }
}
```

`#[derive(Default)]` gives zeros for all fields, so `new` just calls `default()`. Returning `Option` is the Rust way to say "undefined"; in the Python module the same case is a `ValueError`.
</details>

### Exercise 4 — the CPU-bound function (medium)

`collatz_longest(lo: u64, hi: u64) -> (u64, u32)`: for every start in `lo..hi` (skipping 0), count the steps of the Collatz sequence until it reaches 1 (even `n` becomes `n / 2`, odd `n` becomes `3n + 1`). Return `(start, steps)` for the longest one; ties go to the smaller start; an empty range gives `(0, 0)`.

<details><summary>Solution</summary>

```rust
fn collatz_steps(mut n: u64) -> u32 {
    let mut steps = 0;
    while n != 1 {
        n = if n.is_multiple_of(2) { n / 2 } else { 3 * n + 1 };
        steps += 1;
    }
    steps
}

pub fn collatz_longest(lo: u64, hi: u64) -> (u64, u32) {
    (lo.max(1)..hi)
        .map(|n| (n, collatz_steps(n)))
        .max_by_key(|&(n, steps)| (steps, std::cmp::Reverse(n)))
        .unwrap_or((0, 0))
}
```

`max_by_key` with the key `(steps, Reverse(n))` prefers more steps, then the smaller `n` (`Reverse` flips the comparison). `unwrap_or` handles the empty range. The sequence from 9 takes 19 steps, which is the answer for `1..10`.
</details>

### Exercise 5 — use every core (hard)

`collatz_longest_parallel(lo: u64, hi: u64, parts: usize) -> (u64, u32)`: split `lo..hi` into `parts` consecutive chunks, run `collatz_longest` on each chunk in its own **scoped thread**, and combine the partial answers into the same final answer. This is the Rust side of "release the GIL and use all cores".

<details><summary>Solution</summary>

```rust
pub fn collatz_longest_parallel(lo: u64, hi: u64, parts: usize) -> (u64, u32) {
    let parts = parts.max(1) as u64;
    let total = hi.saturating_sub(lo);
    let chunk = total.div_ceil(parts).max(1);
    thread::scope(|s| {
        let handles: Vec<_> = (0..parts)
            .map(|i| {
                let start = lo + i * chunk;
                let end = (start + chunk).min(hi);
                s.spawn(move || collatz_longest(start, end))
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap())
            .max_by_key(|&(n, steps)| (steps, std::cmp::Reverse(n)))
            .unwrap_or((0, 0))
    })
}
```

The chunk size is rounded up so the chunks cover the whole range; a chunk whose start is past `hi` becomes an empty range, which gives `(0, 0)` and loses the final comparison. The combine step uses the same key as the sequential function (more steps, then smaller start), so the answer is identical for any number of parts.
</details>

## Recap

- Python projects put hot paths in Rust: **PyO3** generates the Python-facing glue, **maturin** builds and installs the module (`maturin develop --release`).
- A module is a Cargo package with `crate-type = ["cdylib"]`, a `pyproject.toml`, and `#[pymodule]` naming what to export; the `extension-module` feature is deprecated, maturin sets the build variable itself.
- `#[pyfunction]` exposes functions, `#[pyclass]` with `#[pymethods]` exposes structs as classes; arguments and results are converted (and lists copied) at every call.
- Map Rust errors to Python exceptions with `From<MyError> for PyErr` and `?`; `create_exception!` makes your own classes; panics become `PanicException`.
- `py.detach(|| ...)` releases the GIL around code that uses only plain Rust values, so Python threads can run in parallel; the `Ungil` bound makes the compiler enforce it.
- Rust wins big on heavy per-call work; the benefit shrinks when conversion dominates. Few, fat calls and compact data are the design rule.
- Keep the core in plain Rust (easy to test), and wrap it thinly.

## Go deeper

- [PyO3 user guide](https://pyo3.rs/) — modules, functions, classes, error handling, parallelism and the free-threaded build.
- [PyO3 API documentation](https://docs.rs/pyo3/0.30.1/pyo3/) — every type and macro of the version used in this lesson.
- [maturin user guide](https://www.maturin.rs/) — `develop`, `build`, `publish`, project layouts and `pyproject.toml` options.
- [The Rust Programming Language: error handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html) — `Result`, `?` and `From`, which the error mapping builds on.
- [Python documentation: free-threaded CPython](https://docs.python.org/3/howto/free-threading-python.html) — the GIL-less build and what it means for extension modules.
- [Polars](https://pola.rs/) — a widely used Python data frame library written in Rust: a real-world example of this lesson's design.
- [Pydantic](https://docs.pydantic.dev/latest/) — its v2 validation core (`pydantic-core`) is a Rust extension module.

**Next:** [lesson 09 — Rust for data and ML](09_rust_for_data_and_ml.md).
