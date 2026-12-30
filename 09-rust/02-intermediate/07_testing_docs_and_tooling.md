# Testing, docs and tooling — prove your code works and keep the project tidy

**09 · Rust › Intermediate · Lesson 07** · ~75 min · Level: Core · Prerequisites: [Lesson 11 — Error handling](../01-basics/11_error_handling.md), [Lesson 12 — Modules, crates and Cargo](../01-basics/12_modules_crates_and_cargo.md), [Lesson 05 — Iterators](05_iterators.md) · updated: 2026-11-12

> **Run the example:** `cargo run -p examples --bin i07_testing_docs_and_tooling` and `cargo test -p examples --bin i07_testing_docs_and_tooling` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises testing_docs_and_tooling` · solutions in `code/solutions/src/testing_docs_and_tooling.rs` (`cargo test -p solutions`)

## What you'll learn

- Write **unit tests** with `#[test]` inside a `#[cfg(test)]` module and run them with `cargo test`.
- Use `assert!`, `assert_eq!`, `assert_ne!`, `#[should_panic]`, `#[ignore]` and **`Result`-returning tests**.
- Explain where **integration tests** live and what they can (and cannot) see.
- Write **doc comments** with runnable examples (**doc tests**) and generate HTML with `cargo doc`.
- Use **`cargo fmt`** and **`cargo clippy`** and read their output.
- Say what **criterion** is for, and why `cargo bench` needs it on stable Rust.

## Big picture

In Python you `pip install pytest`, `pip install ruff` and maybe `black`, and wire them up. In Rust all of it ships with the toolchain: the test runner, the documentation generator, the formatter and the linter are `cargo test`, `cargo doc`, `cargo fmt` and `cargo clippy`. There is no configuration to write before they work, which is why almost every Rust project looks and behaves alike.

Analogy: the compiler is the building inspector who checks the structure (types and borrowing). Tests are the **walk-through with a checklist** ("does the door open, does the tap run?"), documentation is the **user manual**, `fmt` is the **style guide** and `clippy` is the **experienced colleague** who says "that works, but there is a simpler way".

| Job | Python | Rust (included) |
|---|---|---|
| Run tests | `pytest` | `cargo test` |
| Tests in docstrings | `doctest` | doc tests, run by `cargo test` |
| Generate docs | Sphinx, pdoc | `cargo doc --open` |
| Format | `black`, `ruff format` | `cargo fmt` |
| Lint | `ruff`, `flake8`, `pylint` | `cargo clippy` |
| Benchmark | `timeit`, `pytest-benchmark` | `criterion` crate (`cargo bench`) |

## 1. Unit tests: `#[test]` and `#[cfg(test)]`

A **test** is a function marked `#[test]`. It passes if it returns normally and fails if it **panics**. By convention, unit tests live in a module at the bottom of the file they test, marked `#[cfg(test)]`, which means "compile this module only when running `cargo test`". The module is a child of the file's module, so `use super::*;` gives it access to everything in the parent, **private functions included**.

```rust
fn is_palindrome(text: &str) -> bool { /* ... */ }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palindromes_ignore_case_and_punctuation() {
        assert!(is_palindrome("A man, a plan, a canal: Panama"));
        assert!(is_palindrome(""));
        assert!(!is_palindrome("Rust"));
    }

    #[test]
    fn parse_pair_splits_on_the_first_equals() {
        assert_eq!(parse_pair("a=b=c"), Ok(("a", "b=c")));
    }
}
```

The example file `i07_testing_docs_and_tooling.rs` contains these and four more tests. Running `cargo test -p examples --bin i07_testing_docs_and_tooling` gives:

```text
running 6 tests
test tests::a_slow_test ... ignored, pretend this one is slow; run it with --ignored
test tests::a_test_may_return_a_result ... ok
test tests::palindromes_ignore_case_and_punctuation ... ok
test tests::dividing_by_zero_panics - should panic ... ok
test tests::parse_pair_splits_on_the_first_equals ... ok
test tests::parse_pair_rejects_bad_input ... ok

test result: ok. 5 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

**What just happened:** cargo built the file in test mode (so `#[cfg(test)]` code exists), found every `#[test]` function and ran them **in parallel threads**, so the order of lines differs from run to run and tests must not depend on each other. `ok` means the function returned; `ignored` means we marked it `#[ignore]` (run those with `cargo test -- --ignored`). The last line is the summary, and the exit code is non-zero if anything failed, which is what CI looks at.

Three habits come from this: name each test after the behaviour it checks, keep each test small, and test the edges (empty input, one element, the boundary).

## 2. Assertions and what a failure looks like

The assertion macros are ordinary macros that `panic!` when the condition is false:

| Macro | Passes when |
|---|---|
| `assert!(cond)` | `cond` is true |
| `assert_eq!(left, right)` | `left == right` (both must implement `PartialEq` and `Debug`) |
| `assert_ne!(left, right)` | `left != right` |
| `debug_assert!(cond)` | like `assert!`, but compiled out of `--release` builds |

All accept an optional message with format arguments: `assert!(x > 0, "x was {x}")`. When an assertion fails, the test fails and the output shows what was compared. I added two deliberately wrong tests to a small demo crate (`mathkit`, not part of this workspace):

```rust
#[test]
fn broken_expectation() {
    assert_eq!(larger(2, 5), 2, "larger should pick the bigger one");
}

#[test]
fn broken_assert() {
    assert!(divide(8, 2) == 5);
}
```

```text
running 2 tests
test failing::broken_assert ... FAILED
test failing::broken_expectation ... FAILED

failures:

---- failing::broken_assert stdout ----

thread 'failing::broken_assert' (2871122) panicked at src/lib.rs:91:9:
assertion failed: divide(8, 2) == 5

---- failing::broken_expectation stdout ----

thread 'failing::broken_expectation' (2871123) panicked at src/lib.rs:86:9:
assertion `left == right` failed: larger should pick the bigger one
  left: 5
 right: 2

test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 5 filtered out; finished in 0.00s
```

**What just happened:** `assert_eq!` prints both sides (`left: 5`, `right: 2`) plus your message, and the test name and line number tell you where to look. `assert!(a == b)` only says "assertion failed" and the source text, so prefer `assert_eq!` when comparing values. (The numbers in parentheses are thread ids; yours differ.)

`assert_eq!` needs the type to be comparable **and** printable. The compiler says so, with the fix:

```rust
struct Point { x: i32, y: i32 }

#[test]
fn origin_is_zero() {
    let p = origin();
    let q = Point { x: 0, y: 0 };
    assert_eq!(p, q);
}
```

```text
error[E0369]: binary operation `==` cannot be applied to type `Point`
  --> i07_nodebug.rs:14:5
   |
14 |     assert_eq!(p, q);
   |     ^^^^^^^^^^^^^^^^
   |     |
   |     Point
   |     Point
   |
note: an implementation of `PartialEq` might be missing for `Point`
  --> i07_nodebug.rs:1:1
   |
 1 | struct Point {
   | ^^^^^^^^^^^^ must implement `PartialEq`
help: consider annotating `Point` with `#[derive(PartialEq)]`
   |
 1 + #[derive(PartialEq)]
 2 | struct Point {
   |

error[E0277]: `Point` doesn't implement `Debug`
  --> i07_nodebug.rs:14:5
   |
14 |     assert_eq!(p, q);
   |     ^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Point`
   |
help: consider annotating `Point` with `#[derive(Debug)]`
```

(The compiler repeats the second error; the output above is trimmed.) **How to read it:** two errors, two traits: `PartialEq` to compare, `Debug` to print the failing values. Add `#[derive(Debug, PartialEq)]` to the struct ([lesson 08](../01-basics/08_structs_and_methods.md), structs). The same rule explains why `assert_eq!` on `f64` is a trap: floating-point results should be compared with a tolerance (`(a - b).abs() < 1e-9`).

A test function takes no arguments, and the harness enforces it:

```text
error: functions used as tests can not have any arguments
 --> i07_testarg.rs:2:1
  |
2 | / fn needs_input(x: i32) {
3 | |     assert!(x > 0);
4 | | }
  | |_^
```

For many inputs, loop over a table inside one test (the Rust counterpart of `pytest.mark.parametrize`) and include the input in the assertion message so a failure says which row broke.

## 3. Expecting panics and returning `Result`

Sometimes the correct behaviour *is* a panic (a documented precondition, such as dividing by zero). `#[should_panic]` passes the test only if the body panics; `expected = "text"` also requires that substring in the panic message, so the test cannot pass for the wrong reason:

```rust
#[test]
#[should_panic(expected = "division by zero")]
fn dividing_by_zero_panics() {
    divide(1, 0);
}
```

In the earlier run it printed `dividing_by_zero_panics - should panic ... ok`. This is `pytest.raises(ZeroDivisionError, match="division")`.

A test may also **return `Result<(), E>`**. Then you can use `?` inside it, and a returned `Err` fails the test (the error is printed with `Debug`):

```rust
#[test]
fn a_test_may_return_a_result() -> Result<(), String> {
    let (key, value) = parse_pair("mode=fast")?;   // `?` fails the test on Err
    assert_eq!((key, value), ("mode", "fast"));
    Ok(())
}
```

**What just happened:** the test body is ordinary error-handling code from [lesson 11](../01-basics/11_error_handling.md). If `parse_pair` returned `Err`, the test would fail with that error instead of an `unwrap` panic, which reads better. Note that `#[should_panic]` cannot be combined with a `Result`-returning test; use `assert!(matches!(result, Err(_)))` or `assert!(f().is_err())` to test an error value.

## 4. Where tests live: unit, integration, doc

Rust has three kinds of tests, and `cargo test` runs all three. I built a small crate `mathkit` with one of each; its real output:

```text
running 5 tests
test tests::larger_picks_the_bigger ... ok
test tests::divide_by_zero_panics - should panic ... ok
test tests::parse_works_with_question_mark ... ok
test tests::private_function_is_testable ... ok
test tests::slow_test ... ignored, slow, run with --ignored

test result: ok. 4 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/api.rs (target/debug/deps/api-50b2f5d1522f343e)

running 1 test
test public_api_works_together ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests mathkit

running 1 test
test src/lib.rs - larger (line 7) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Three sections, one per kind:

| Kind | Where | Sees | Typical use |
|---|---|---|---|
| **Unit** | `#[cfg(test)] mod tests` in the same file | private items too | one function or module in isolation |
| **Integration** | files in a `tests/` folder next to `src/` | **public API only**, like an outside user | several pieces working together |
| **Doc** | code blocks in `///` comments | public API only | keep the documentation honest |

The folder layout of a crate with integration tests (shown as text because this course's workspace keeps its fixed layout):

```text
mathkit/
├── Cargo.toml
├── src/
│   ├── lib.rs            # library code + #[cfg(test)] unit tests
│   └── bin/…             # optional binaries
├── tests/
│   ├── api.rs            # each file here is compiled as its OWN test crate
│   └── common/mod.rs     # shared helpers (a subfolder is not run as a test)
└── benches/
    └── speed.rs          # benchmarks (section 8)
```

Each file in `tests/` is a separate crate that depends on yours, so it starts with `use mathkit::…`. That is also why it cannot see private items:

```text
error[E0603]: function `double` is private
  --> tests/private.rs:1:14
   |
 1 | use mathkit::double;
   |              ^^^^^^ private function
   |
note: the function `double` is defined here
  --> src/lib.rs:36:1
   |
36 | fn double(x: i32) -> i32 {
   | ^^^^^^^^^^^^^^^^^^^^^^^^
```

**How to read it:** the module and privacy rules of [lesson 12](../01-basics/12_modules_crates_and_cargo.md) apply: an integration test is "just another user", so it can call only `pub` items. That makes it a useful check of your public API. Integration tests need a **library** crate (`src/lib.rs`); a binary-only crate cannot be imported. A common idiom is a thin `main.rs` that calls into `lib.rs`.

```mermaid
flowchart TD
    CT["cargo test"] --> U["Unit tests: #[cfg(test)] in src files"]
    CT --> I["Integration tests: files in tests/"]
    CT --> D["Doc tests: examples in /// comments"]
    U --> UP["Can reach private items"]
    I --> IP["Public API only"]
    D --> DP["Public API only, and they appear in the docs"]
```

## 5. Documentation and doc tests

Lines starting with `///` are **doc comments**: Markdown attached to the item below them. `//!` documents the enclosing item (a whole crate or module, at the top of a file). `cargo doc --open` turns them into HTML pages (the same style as the standard-library docs).

```rust
/// Returns the larger of two numbers.
///
/// # Examples
///
/// ```
/// use mathkit::larger;
/// assert_eq!(larger(3, 9), 9);
/// ```
pub fn larger(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
```

By convention the sections are `# Examples`, `# Panics` (when it can panic), `# Errors` (what an `Err` means) and `# Safety` (for `unsafe` functions). The code block is a **doc test**: `cargo test` compiles it as a tiny separate program and runs it, which is how the third section of the output above appeared. The effect is that **examples in the documentation cannot go stale**. Break the example (I changed the expected value to 3) and the real output is:

```text
running 1 test
test src/lib.rs - larger (line 7) ... FAILED

failures:

---- src/lib.rs - larger (line 7) stdout ----
Test executable failed (exit status: 101).

stderr:

thread 'main' panicked at /tmp/…/doctest_bundle_2024.rs:7:1:
assertion `left == right` failed
  left: 9
 right: 3
```

**What just happened:** a doc test is a normal test: a panic means failure, and the report names the item and the line (`line 7`) of the block. In the exercises and solutions crates of this course the doc tests really run: `cargo test -p solutions` includes them. A few useful details: lines starting with `# ` inside the block are compiled but hidden from the rendered docs (handy for setup); a block fenced as ` ```ignore ` is skipped and ` ```no_run ` is compiled but not executed; ` ```text ` is not Rust at all.

To build the docs yourself:

```text
$ cargo doc --no-deps
 Documenting mathkit v0.1.0 (~/…/mathkit)
    Checking mathkit v0.1.0 (~/…/mathkit)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.14s
   Generated ~/…/mathkit/target/doc/mathkit/index.html and 2 other files
```

`--no-deps` skips documenting your dependencies; `--open` opens the page. The rendered site lists the public items, their signatures and your Markdown, with the `# Examples` blocks syntax-highlighted.

## 6. `cargo fmt`: one style for everyone

`cargo fmt` rewrites your files into the standard layout (indentation, spacing, line breaks), so reviews are about logic rather than style. `cargo fmt --check` changes nothing and fails if anything would change (what CI uses). On an untidy file, `--check` prints the diff it would apply:

```text
Diff in src/bin/ugly.rs:1:
 fn main() {
-    let x=1 ;
-    let   y = vec![1,2,
-        3];
+    let x = 1;
+    let y = vec![1, 2, 3];
     println!("{x} {y:?}");
 }
```

**What just happened:** `-` lines are what is there, `+` lines what `cargo fmt` would produce. The tool is the Rust counterpart of `black`; it has very few options on purpose (an optional `rustfmt.toml`), so every project formats alike. Run it before every commit; many editors do it on save.

## 7. `cargo clippy`: a linter that teaches

Clippy is a collection of over seven hundred lints that catch bugs and unidiomatic code. Run `cargo clippy`; it takes the place of a code-review comment like "there is a simpler way". Here is a small program that works but irritates clippy:

```rust
fn total(values: &Vec<i32>) -> i32 {
    let mut sum = 0;
    for i in 0..values.len() {
        sum += values[i];
    }
    sum
}

fn main() {
    let v = vec![1, 2, 3];
    if v.len() > 0 {
        println!("{}", total(&v));
    }
}
```

```text
warning: writing `&Vec` instead of `&[_]` involves a new object where a slice will do
 --> src/bin/lints.rs:1:18
  |
1 | fn total(values: &Vec<i32>) -> i32 {
  |                  ^^^^^^^^^
  |
  = note: `#[warn(clippy::ptr_arg)]` on by default
help: change this to
  |
1 - fn total(values: &Vec<i32>) -> i32 {
1 + fn total(values: &[i32]) -> i32 {

warning: the loop variable `i` is only used to index `values`
 --> src/bin/lints.rs:3:14
  |
3 |     for i in 0..values.len() {
  |              ^^^^^^^^^^^^^^^
  |
  = note: `#[warn(clippy::needless_range_loop)]` on by default
help: consider using an iterator

warning: length comparison to zero
  --> src/bin/lints.rs:11:8
   |
11 |     if v.len() > 0 {
   |        ^^^^^^^^^^^ help: using `!is_empty` is clearer and more explicit: `!v.is_empty()`
   |
   = note: `#[warn(clippy::len_zero)]` on by default
```

(Trimmed: each warning also carries a link to its documentation page.) **What just happened:** all three are style and API lessons, covered properly in the next-but-one lesson (idiomatic Rust): take `&[T]`, not `&Vec<T>`; iterate instead of indexing; use `is_empty()`. Each lint has a name (`clippy::len_zero`) that you can look up in the [lint list](https://rust-lang.github.io/rust-clippy/master/index.html). To silence one on a specific item with a reason, write `#[allow(clippy::lint_name)]` above it, with a comment. This course's build runs `cargo clippy -- -D warnings`, which turns every warning into an error, as many teams do in CI.

## 8. Benchmarks: `cargo bench` and criterion (text only)

`cargo bench` runs benchmarks, but the built-in `#[bench]` attribute is still **unstable and nightly-only as of November 2026**. On stable Rust the standard choice is the third-party **criterion** crate, which runs a function many times, handles warm-up and statistics, and compares against the previous run. It is **not used here** (this course's workspace uses only the standard library), so the sketch below is not run:

```rust
// benches/speed.rs — NOT RUN HERE: needs `criterion` as a dev-dependency
use criterion::{criterion_group, criterion_main, Criterion};
use std::hint::black_box;

fn bench_sum(c: &mut Criterion) {
    let data: Vec<u64> = (0..10_000).collect();
    c.bench_function("sum 10k", |b| b.iter(|| black_box(&data).iter().sum::<u64>()));
}

criterion_group!(benches, bench_sum);
criterion_main!(benches);
```

```text
# Cargo.toml additions (not run here)
[dev-dependencies]
criterion = "0.8"   # current release as of November 2026: 0.8.x

[[bench]]
name = "speed"
harness = false      # criterion supplies its own main
```

`black_box` stops the optimiser from deleting the work you are measuring. Always benchmark with `cargo bench` (a release-like profile), never a debug build: debug Rust can be tens of times slower. The performance lesson of the advanced section returns to benchmarking.

## From Python

```python
# pytest: tests are functions named test_*; plain assert
def test_slugify():
    assert slugify("Hello, World!") == "hello-world"

import pytest
def test_divide_by_zero():
    with pytest.raises(ZeroDivisionError, match="division"):
        divide(1, 0)

@pytest.mark.parametrize("n, expected", [(1, "1st"), (12, "12th"), (23, "23rd")])
def test_ordinal(n, expected):
    assert ordinal(n) == expected

def larger(a, b):
    """Return the larger number.

    >>> larger(3, 9)
    9
    """
    return max(a, b)          # `python -m doctest` runs the example above
```

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_basic() {
        assert_eq!(slugify("Hello, World!"), "hello-world");
    }

    #[test]
    #[should_panic(expected = "division by zero")]
    fn divide_by_zero() {
        divide(1, 0);
    }

    #[test]
    fn ordinal_table() {
        for (n, expected) in [(1, "1st"), (12, "12th"), (23, "23rd")] {
            assert_eq!(ordinal(n), expected, "input {n}");
        }
    }
}
```

| Idea | Python | Rust |
|---|---|---|
| Discover tests | files `test_*.py`, functions `test_*` | `#[test]` attribute, anywhere |
| Assertion | `assert a == b` (pytest rewrites it) | `assert_eq!(a, b)` (needs `Debug` + `PartialEq`) |
| Expected exception | `pytest.raises` | `#[should_panic]` or check an `Err` |
| Parametrize | `@pytest.mark.parametrize` | loop over a table in one test |
| Fixtures | `@pytest.fixture` | plain helper functions; cleanup through `Drop` |
| Doctest | `>>>` in docstrings, `python -m doctest` | code blocks in `///`, run by `cargo test` |
| Formatter | `black`, `ruff format` | `cargo fmt` |
| Linter | `ruff`, `flake8` | `cargo clippy` |
| Docs | Sphinx, pdoc | `cargo doc` |
| Private code | not enforced | unit tests see it; integration tests do not |
| Tests run | sequentially by default | in parallel threads by default |

The mental-model shift: Python tests are separate files that import your code; Rust unit tests sit **next to** the code in the same file, compiled away in normal builds, and doc comments are executable. Many type-related tests that you write in Python ("what if it gets a string?") do not exist because the compiler already answers them.

## Visualize it

```mermaid
flowchart LR
    W["You edit code"] --> F["cargo fmt: layout"]
    F --> C["cargo clippy: suggestions"]
    C --> T["cargo test: unit, integration, doc"]
    T --> D["cargo doc: HTML pages"]
    D --> G["Commit or open a pull request"]
    T -->|"a test fails"| W
    C -->|"a warning appears"| W
```

**Reading the diagram:** the loop is the everyday workflow. Formatting and lints are fast checks that run first; tests are the real safety net; docs come out of the same comments that the doc tests check. Teams automate exactly this chain in continuous integration, using `cargo fmt --check`, `cargo clippy -- -D warnings` and `cargo test`.

## Common mistakes

- **Putting unit tests outside `#[cfg(test)]`.** Test helpers and imports then compile into your release build and raise "unused" warnings. Keep them in a `#[cfg(test)] mod tests`.
- **Forgetting `use super::*;`.** The tests module is a child module, so nothing is in scope automatically. Import what you test.
- **Tests that depend on each other or on run order.** Tests run in parallel threads. Give each its own data (and its own temp file), or run `cargo test -- --test-threads=1` while debugging.
- **`assert_eq!` on a type without `Debug` or `PartialEq`.** Add `#[derive(Debug, PartialEq)]`.
- **Comparing floats with `assert_eq!`.** Rounding makes it fragile. Compare with a tolerance.
- **A bare `#[should_panic]`.** It passes for any panic, including a typo-induced one. Add `expected = "..."`.
- **Expecting `println!` output from a passing test.** The harness captures it and shows it only for failures. Use `cargo test -- --nocapture` to see it.
- **Trying to test a binary crate from `tests/`.** Integration tests import a library. Move the logic to `lib.rs` and keep `main.rs` thin.
- **Silencing clippy everywhere with `#![allow(clippy::all)]`.** You lose the advice. Allow a single lint, on a single item, with a comment saying why.
- **Benchmarking a debug build.** The numbers are meaningless. Use `cargo bench` or `--release`.

## Interview corner

**Q1. How do you write and run tests in Rust? How do they differ from pytest?**

<details><summary>Answer</summary>

Mark a function `#[test]`; it passes if it returns and fails if it panics. Unit tests sit in a `#[cfg(test)] mod tests` in the same file and can see private items; `cargo test` finds and runs them in parallel. There is no external framework: the runner, assertion macros (`assert!`, `assert_eq!`) and filtering (`cargo test name`) are built in. Compared with pytest, there are no fixtures or parametrisation built in (use helper functions and loops), and the compiler eliminates many cases pytest tests would cover.
</details>

**Q2. What is the difference between unit and integration tests?**

<details><summary>Answer</summary>

Unit tests live inside the crate (`#[cfg(test)]` module) and can test private functions. Integration tests are files in `tests/`, each compiled as a separate crate that depends on yours, so they can use only the public API; they check that the pieces work together as an outside user would see them. They need a library target (`src/lib.rs`).
</details>

**Q3. What is a doc test, and why is it useful?**

<details><summary>Answer</summary>

A fenced code block in a `///` comment that `cargo test` compiles and runs. It keeps examples in the documentation correct (a stale example fails CI) and doubles as a usage test of the public API. Lines starting with `# ` are hidden in the rendered output; `ignore` and `no_run` change whether the block runs.
</details>

**Q4. How do you test that a function panics, and how do you test that it returns an error?**

<details><summary>Answer</summary>

For a panic, `#[should_panic(expected = "message part")]`. For an error value, call the function and assert on the `Result`: `assert!(f().is_err())`, `assert_eq!(f(), Err(MyError::Empty))`, or `matches!`. A test can also return `Result<(), E>` and use `?`, which fails the test on the first `Err`. Prefer returning `Result` from functions over panicking, so errors are testable values.
</details>

**Q5. What do `cargo fmt` and `cargo clippy` do, and how do you enforce them in CI?**

<details><summary>Answer</summary>

`cargo fmt` reformats code to the standard style; `cargo fmt --check` fails without changing files if anything is unformatted. `cargo clippy` lints for bugs and unidiomatic code; `cargo clippy -- -D warnings` turns warnings into errors. A CI pipeline typically runs `cargo fmt --check`, `cargo clippy -- -D warnings` and `cargo test`.
</details>

**Q6. Why isn't `cargo bench` enough on stable Rust, and what do people use?**

<details><summary>Answer</summary>

The built-in `#[bench]` harness is unstable and available only on nightly (as of November 2026). On stable, the `criterion` crate (a dev-dependency with `harness = false` benchmark targets) provides warm-up, statistics and comparisons with earlier runs. Use `std::hint::black_box` so the optimiser does not remove the measured work, and always measure optimised builds.
</details>

**Q7. Tests run in parallel by default. What problems does that cause and how do you handle them?**

<details><summary>Answer</summary>

Tests that share state (a file, an environment variable, a global, a port) can interfere with one another and become flaky. Give each test its own resources (unique temp paths), avoid global mutable state, or serialise with `cargo test -- --test-threads=1` for debugging. Captured output (`println!`) appears only for failures unless you pass `--nocapture`.
</details>

## Exercises

Open `09-rust/code/exercises/src/testing_docs_and_tooling.rs`, replace each `todo!()`, then run `cargo test -p exercises testing_docs_and_tooling` (from `09-rust/code`) until everything passes. The file contains the unit tests and doc tests for you to run and read: notice that the doc comments have `# Examples`, `# Errors` and `# Panics` sections, written in the style of this lesson. The finished helper `ordinal` is provided as a model.

### Exercise 1 — parse a percentage (easy)

`parse_percent(text) -> Result<u8, String>` accepts `"42"`, `"42%"` and `" 7 "`, and returns `Err` for non-numbers and for values above 100.

<details><summary>Solution</summary>

```rust
pub fn parse_percent(text: &str) -> Result<u8, String> {
    let digits = text.trim().trim_end_matches('%');
    let value: u8 = digits
        .parse()
        .map_err(|_| format!("not a whole number: {text:?}"))?;
    if value > 100 {
        return Err(format!("{value} is above 100"));
    }
    Ok(value)
}
```

Parsing into `u8` already rejects negatives and numbers above 255; the explicit check handles 101 to 255. `map_err` turns the parse error into our message type.
</details>

### Exercise 2 — average with a documented panic (easy)

`average(values: &[f64]) -> f64` returns the mean and **panics with a message containing "empty"** for an empty slice (the test uses `#[should_panic(expected = "empty")]`).

<details><summary>Solution</summary>

```rust
pub fn average(values: &[f64]) -> f64 {
    assert!(!values.is_empty(), "cannot average an empty slice");
    values.iter().sum::<f64>() / values.len() as f64
}
```

`assert!` with a message is a compact guard. The `# Panics` doc section tells callers about the precondition; returning an `Option` would be the alternative design.
</details>

### Exercise 3 — slugify (medium)

`slugify(title) -> String`: lowercase letters and digits are kept, every run of other characters becomes one `-`, and there is no `-` at either end.

<details><summary>Solution</summary>

```rust
pub fn slugify(title: &str) -> String {
    let mut slug = String::new();
    for ch in title.chars() {
        if ch.is_alphanumeric() {
            slug.extend(ch.to_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    if slug.ends_with('-') {
        slug.pop();
    }
    slug
}
```

Skipping a separator when the slug is empty avoids a leading dash; collapsing runs avoids doubles; the final `pop` removes a trailing dash. The test `"---"` gives `""`.
</details>

### Exercise 4 — a stack (medium)

Implement `push`, `pop` and `peek` on `Stack` (a `Vec<i32>` inside). `pop` and `peek` return `Option`.

<details><summary>Solution</summary>

```rust
pub fn push(&mut self, value: i32) {
    self.items.push(value);
}

pub fn pop(&mut self) -> Option<i32> {
    self.items.pop()
}

pub fn peek(&self) -> Option<&i32> {
    self.items.last()
}
```

`Vec::pop` and `Vec::last` already have the right shape. `peek` borrows (`&self`, `Option<&i32>`): the stack keeps ownership.
</details>

### Exercise 5 — Roman numerals with a `Result` test (hard)

`roman_to_int(text) -> Result<u32, String>`: convert `I V X L C D M` (with subtractive pairs such as `IV` and `CM`), returning `Err` for empty input or a bad letter. The test `ex5_roman_numerals` itself returns `Result` and uses `?`.

<details><summary>Solution</summary>

```rust
pub fn roman_to_int(text: &str) -> Result<u32, String> {
    if text.is_empty() {
        return Err("empty numeral".to_string());
    }
    let mut digits = Vec::new();
    for ch in text.chars() {
        let value = match ch {
            'I' => 1,
            'V' => 5,
            'X' => 10,
            'L' => 50,
            'C' => 100,
            'D' => 500,
            'M' => 1000,
            other => return Err(format!("not a Roman digit: {other:?}")),
        };
        digits.push(value);
    }
    let mut total = 0;
    for (i, &value) in digits.iter().enumerate() {
        if digits.get(i + 1).is_some_and(|&next| next > value) {
            total -= value;
        } else {
            total += value;
        }
    }
    Ok(total as u32)
}
```

A letter is subtracted when a larger one follows it (`IV` = -1 + 5). `total` is signed (`i32`) so intermediate values may dip below zero. Bonus (not checked): add your own `#[test]` for `"MMXXVI"` (2026).
</details>

## Recap

- A test is a `#[test]` function that passes unless it panics; unit tests go in `#[cfg(test)] mod tests` with `use super::*;`.
- Prefer `assert_eq!` (it prints both sides); the type needs `Debug` and `PartialEq`.
- `#[should_panic(expected = "...")]` tests panics; a test returning `Result<(), E>` may use `?`.
- Integration tests live in `tests/` and see only the public API; doc tests are the examples in `///` comments, run by `cargo test`.
- `cargo doc` builds HTML documentation from doc comments; write `# Examples`, `# Panics` and `# Errors` sections.
- `cargo fmt` fixes layout; `cargo clippy` suggests simpler code; CI runs `cargo fmt --check` and `cargo clippy -- -D warnings`.
- Benchmark on stable Rust with criterion, in a release-like build, using `black_box`.

## Go deeper

- [The Rust Book, chapter 11: Writing Automated Tests](https://doc.rust-lang.org/book/ch11-00-testing.html) — unit and integration tests, organisation and filtering.
- [The rustdoc book: Documentation tests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html) — hidden lines, `no_run`, `ignore`, and everything doc tests can do.
- [Rust API Guidelines: Documentation](https://rust-lang.github.io/api-guidelines/documentation.html) — the checklist for good crate docs (examples, `# Errors`, `# Panics`).
- [The Cargo Book: cargo test](https://doc.rust-lang.org/cargo/commands/cargo-test.html) — every flag, from `--nocapture` to `--test-threads`.
- [Clippy lint list](https://rust-lang.github.io/rust-clippy/master/index.html) — search any lint name and read why it exists, with examples.
- [rustfmt documentation](https://rust-lang.github.io/rustfmt/) — configuration options for `rustfmt.toml`.
- [The Criterion.rs book](https://bheisler.github.io/criterion.rs/book/) — benchmarking on stable Rust, statistics and plots.

**Next:** [lesson 08 — Strings, text and formatting deep dive](08_strings_text_and_formatting_deep_dive.md).
