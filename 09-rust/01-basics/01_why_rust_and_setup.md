# Why Rust, and setting it up — from `cargo new` to your first passing test

**09 · Rust › Basics · Lesson 01** · ~75 min · Level: Core · Prerequisites: the Python track of this course (you only need to be comfortable writing and running small programs) · updated: 2026-11-11

> **Run the example:** `cargo run -p examples --bin 01_why_rust_and_setup` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises why_rust_and_setup` · solutions in `code/solutions/src/why_rust_and_setup.rs` (`cargo test -p solutions`)

## What you'll learn

- Explain what problem Rust solves: **memory safety without a garbage collector**, with C-like speed.
- Describe the difference between an *interpreted* Python program and a *compiled* Rust program, and what that means for errors.
- Name the tools — `rustup`, `rustc`, `cargo`, `rust-analyzer` — and what each one does.
- Create, build, run, check and test a project with `cargo new / build / run / check / test`.
- Read the layout of a Cargo project and of this course's workspace (`examples`, `exercises`, `solutions`).
- Write `Hello, world!`, use `println!` placeholders, and read your first compiler errors.

## Big picture

Python is wonderful for getting ideas running fast. It also has two well-known costs: it is slow when a program does a lot of plain computation in a loop, and many mistakes (a misspelled variable, a wrong type passed to a function) only show up when that exact line runs — maybe in production, maybe at 3 a.m.

Languages like C and C++ are fast, but they hand you **manual memory management**: you ask for memory and you must remember to give it back, exactly once, and never touch it afterwards. Getting that wrong gives crashes and security holes. Java, Go and Python avoid the problem with a **garbage collector** (GC) — a runtime helper that finds unused memory — at the price of extra memory, background work and less predictable timing.

Rust's pitch is a third path:

| | C / C++ | Python / Java / Go | Rust |
|---|---|---|---|
| Speed | very fast | slower (interpreter or runtime) | very fast |
| Memory is freed by | you, by hand | a garbage collector | the compiler's rules (**ownership**, [lesson 06](06_ownership.md)) |
| Use-after-free / double-free possible? | yes | no | no (in safe code) |
| Mistakes are found | at runtime (or never) | mostly at runtime | mostly **at compile time** |
| Runtime needed | none | yes | none |

A physical analogy: Python is a restaurant kitchen with a helpful dishwasher who cleans up after you (the GC) — convenient, but he needs space and time. C is a kitchen where you clean everything yourself and nobody checks. Rust is a kitchen with a **strict inspector at the door**: nothing leaves the planning stage unless every dish has exactly one owner and every plate is accounted for. Cooking takes longer to *plan*, but the service is fast and nothing ever gets lost.

The cost is real: the compiler is strict, and early on you will argue with it. This lesson makes that argument friendly, and the whole track teaches you how to win it.

**Where you already meet Rust as a Python developer** (as of November 2026): several of the most widely used modern Python tools are written in Rust and are installed like any other Python tool:

- [Ruff](https://github.com/astral-sh/ruff) — a linter and code formatter, written in Rust.
- [uv](https://github.com/astral-sh/uv) — a package and project manager, written in Rust.
- [Polars](https://github.com/pola-rs/polars) — a DataFrame library whose query engine is written in Rust, with a Python API.
- [pydantic-core](https://github.com/pydantic/pydantic-core) — the validation engine inside Pydantic v2, written in Rust.

The pattern is the same each time: a Python-friendly surface over a fast Rust core. The last lessons of this track show how to build such a bridge yourself.

## 1. Compiled vs interpreted

When you run `python app.py`, the Python **interpreter** reads your code, turns it into bytecode and executes it, line by line, every time. Types are checked when a line runs.

Rust works the other way round. A program called the **compiler** (`rustc`) translates *all* your source code into a machine-code **binary** in advance. You then run that binary directly. Types, ownership and many other rules are checked during the translation, before the program exists at all.

```mermaid
flowchart LR
    subgraph py["Python"]
        direction LR
        p1["app.py"] --> p2["interpreter reads<br/>and runs it"] --> p3["errors appear<br/>when a line runs"]
    end
    subgraph rs["Rust"]
        direction LR
        r1["main.rs"] --> r2["rustc checks and<br/>translates everything"] --> r3["native binary"] --> r4["run it<br/>(no Rust needed)"]
    end
```

Consequences you will feel:

- **Errors move earlier.** A typo in a variable name that Python reports only when execution reaches the line is a compile error in Rust.
- **Running takes two steps** (compile, then run). `cargo run` does both for you.
- **The binary is self-contained.** You can copy it to a machine without Rust installed.
- **There is no REPL-style "just try it".** The fast feedback loop is `cargo check` (type-check only), which you will meet below.

## 2. Installing Rust with `rustup`

You install Rust with **rustup**, the official toolchain manager. Think of it as `pyenv` + `pip` for the compiler: it installs the compiler, lets you update it, and can hold several versions side by side.

The official instructions are on [rust-lang.org/tools/install](https://www.rust-lang.org/tools/install). On Linux and macOS the installer is one line (shown here as text — nothing in this lesson needs you to run it again if Rust is already installed):

```text
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

On Windows, download `rustup-init.exe` from the same page. Afterwards open a new terminal and check:

```text
rustc --version
cargo --version
```

This course was written against Rust 1.99 (edition 2024); newer versions keep working with it, because Rust promises backwards compatibility. Useful rustup commands:

| Command | What it does |
|---|---|
| `rustup update` | install the newest stable Rust |
| `rustup show` | show the installed toolchains |
| `rustup component add clippy rustfmt rust-analyzer` | add the linter, formatter and editor-support server (the default install already includes the first two) |
| `rustup doc --book` | open the offline copy of *The Rust Programming Language* |

**The tools at a glance:**

| Tool | Role | Python analogy |
|---|---|---|
| `rustc` | the compiler; you rarely call it directly | `python` itself, but ahead of time |
| `cargo` | build system, package manager, test runner — the tool you use all day | `pip` + `venv` + `pytest` + `build`, in one |
| `rustfmt` (`cargo fmt`) | formats code in the standard style | `black` |
| `clippy` (`cargo clippy`) | lints: suggests more idiomatic code | `ruff` / `flake8` |
| `rust-analyzer` | editor support: completion, inline errors, go-to-definition | Pylance / Jedi |

Install the `rust-analyzer` extension in your editor (in VS Code, search for "rust-analyzer"). It underlines errors as you type, which shortens the compiler argument a lot.

## 3. Hello, world — and what `cargo new` creates

```text
cargo new hello
cd hello
cargo run
```

`cargo new hello` creates a folder with exactly this (a Git repository is added too, if you are not already inside one):

```text
hello/
├── Cargo.toml        # the project manifest
├── .gitignore        # ignores the target/ folder
└── src/
    └── main.rs       # the program
```

`Cargo.toml` (real output of `cargo new` on Rust 1.99):

```toml
[package]
name = "hello"
version = "0.1.0"
edition = "2024"

[dependencies]
```

and `src/main.rs`:

```rust
fn main() {
    println!("Hello, world!");
}
```

`cargo run` compiles and starts it:

```text
   Compiling hello v0.1.0 (path/to/hello)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.07s
     Running `target/debug/hello`
Hello, world!
```

**What just happened:**
- `Cargo.toml` is the equivalent of `pyproject.toml`: the package name, version, and a `[dependencies]` list (empty — this course uses only the standard library).
- `edition = "2024"` picks a **language edition**. An edition is an occasional, opt-in bundle of small language changes; code written for different editions can be mixed in one program. You can ignore the details for now.
- `fn main()` is the **entry point** — the function Rust calls when the binary starts. Python has no equivalent requirement; a script just runs from the top.
- `println!` ends with `!` because it is a **macro**, not a function. A macro is code that writes code at compile time. For now: `println!` prints a line and understands placeholders (section 5). Forgetting the `!` is a classic first error — see section 6.
- The build went to `target/debug/hello`. The word **dev** in the output is the *build profile*, covered next.

## 4. The `cargo` commands you will use every day

```mermaid
flowchart TD
    src["your source code"] --> check["cargo check<br/>type-check only, fast"]
    src --> build["cargo build<br/>produce the binary"]
    build --> run["cargo run<br/>build, then start it"]
    src --> test["cargo test<br/>build and run the tests"]
    build --> rel["cargo build --release<br/>slow compile, fast program"]
```

| Command | What it does | When to use it |
|---|---|---|
| `cargo check` | runs the compiler's checks but produces no binary | constantly — it is the fast "does this compile?" loop |
| `cargo build` | compiles to `target/debug/` | when you only need the binary |
| `cargo run` | build + run | while developing |
| `cargo test` | build and run every `#[test]` function | after every change |
| `cargo build --release` / `cargo run --release` | compile with optimisations into `target/release/` | benchmarking and shipping |
| `cargo fmt`, `cargo clippy` | format, lint | before sharing code |

**Dev vs release.** The default **dev** profile compiles quickly and keeps extra safety checks (we will meet one in [lesson 02](02_variables_types_and_mutability.md): integer overflow panics). The **release** profile spends much more compile time on optimisation and removes some checks; the resulting program is often many times faster. When someone says "Rust is fast", they mean release builds. You can watch the profile in this lesson's example, which prints which one built it:

```rust
let profile = if cfg!(debug_assertions) {
    "dev (unoptimised, extra checks)"
} else {
    "release (optimised)"
};
println!("  built with the {profile} profile");
```

`cfg!(debug_assertions)` is `true` in the dev profile and `false` with `--release`. (The `if … else` produces a value here — that is [lesson 05](05_control_flow.md).)

## 5. `println!`, placeholders and the example program

`println!` takes a **format string**. Each `{}` is filled with the next argument; `{name}` takes a variable of that name directly; `{:?}` prints the *debug* form, which works for many built-in types such as lists. Write `{{` and `}}` to print literal braces.

Run the lesson's example (`cargo run -p examples --bin 01_why_rust_and_setup`, from `09-rust/code`):

```text
1. Hello, world
  Hello, world!

2. println! fills {} placeholders
  Rust 1.0 was released in 2015.
  2 + 3 = 5
  Debug format of a list: [1, 2, 3]

3. Which build profile produced this binary?
  built with the dev (unoptimised, extra checks) profile

4. A taste of safety: no reading past the end of a list
  primes = [2, 3, 5, 7], length 4
  primes.get(2)  = Some(5)
  primes.get(10) = None  <- "nothing there", not random memory
```

**What just happened:**
- Section 2 shows three placeholder styles. `{language}` and `{first_stable_year}` read variables by name; `{}` takes arguments in order (`2`, `3`, then `2 + 3`); `{:?}` printed the array `[1, 2, 3]` as a list.
- Section 3 reported the `dev` profile because we ran without `--release`. Run the same command with `--release` added and the line says `release (optimised)`.
- Section 4 asked an array for item `10` of a 4-item array using `.get(10)`. Instead of reading whatever happens to be in memory after the array (what C would do), Rust returned `None`, a value that means "nothing here". `Some(5)` is the wrapped answer when there *is* something. This `Some`/`None` pair is the `Option` type, the safe counterpart of Python's `None`; [lesson 09](09_enums_and_pattern_matching.md) covers it fully.

## 6. Your first compiler errors

Learning Rust means reading compiler messages, so start now. Rust's messages have a fixed shape: an **error code** (like `E0423`), the file and line, the code with the problem marked by `^`, a `help:` suggestion, and a pointer to a longer explanation (`rustc --explain E0423`, or the [error index](https://doc.rust-lang.org/error_codes/E0423.html)).

**Mistake 1 — forgetting the `!` of a macro.**

```rust
fn main() {
    println("Hello, world!");
}
```

```text
error[E0423]: cannot find function `println` in this scope
 --> src/main.rs:2:5
  |
2 |     println("Hello, world!");
  |     ^^^^^^^ not found in this scope
  |
  = note: a macro named `println` exists in another namespace
help: use `!` to invoke the macro
  |
2 |     println!("Hello, world!");
  |            +

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0423`.
```

**How to read it:** `2:5` means line 2, column 5. The compiler tells you a *macro* with that name exists and shows the exact fix: the `+` under the line marks the character to add.

**Mistake 2 — a misspelled variable.**

```rust
fn main() {
    let name = "Ferris";
    println!("Hello, {nmae}!");
}
```

```text
error[E0425]: cannot find value `nmae` in this scope
 --> src/main.rs:3:23
  |
3 |     println!("Hello, {nmae}!");
  |                       ^^^^
  |
help: a local variable with a similar name exists
  |
3 -     println!("Hello, {nmae}!");
3 +     println!("Hello, {name}!");
  |
```

**How to read it:** in Python this typo would be a `NameError` raised *when that line runs*. In Rust the program never gets built, and the compiler even guesses what you meant (`-` lines show the old text, `+` lines the suggestion). Mistakes of this kind cannot reach a user.

## 7. How this course's workspace is laid out

Single projects have one `Cargo.toml`. A **workspace** groups several packages under one manifest, so they share one build folder. This course's `09-rust/code/` is a workspace with three packages:

```text
09-rust/code/
├── Cargo.toml                 # the workspace: lists the three members
├── examples/
│   └── src/bin/
│       ├── 01_why_rust_and_setup.rs   # one runnable program per lesson
│       └── 06_ownership.rs
├── exercises/
│   └── src/
│       ├── lib.rs             # one `pub mod <lesson>;` line per lesson
│       └── why_rust_and_setup.rs      # YOUR exercises: todo!() bodies + tests
└── solutions/
    └── src/
        ├── lib.rs
        └── why_rust_and_setup.rs      # the same functions, solved
```

- `cargo run -p examples --bin 01_why_rust_and_setup` runs one example. (`-p` selects the package, `--bin` the program inside it; each file in `src/bin/` is a separate program.)
- `cargo test -p exercises why_rust_and_setup` runs only the tests whose path contains that name.
- `cargo test -p solutions` runs the finished versions, to prove they pass.

A **library** crate (`lib.rs`) has no `main`: it only offers functions to others — here, to the tests. A **binary** crate has a `main`. A package can contain both.

## 8. Your first test cycle

Each exercise is a function whose body is `todo!()`, a macro that compiles fine but panics (crashes with a message) when run. Open `exercises/src/why_rust_and_setup.rs`; the first function looks like this:

```rust
pub fn answer() -> i32 {
    todo!("return 42")
}
```

Running the tests *before* solving anything is meant to fail:

```text
---- why_rust_and_setup::tests::ex1_answer stdout ----

thread 'why_rust_and_setup::tests::ex1_answer' (1502264) panicked at exercises/src/why_rust_and_setup.rs:11:5:
not yet implemented: return 42
```

and ends with `test result: FAILED. 0 passed; 5 failed`. That is the starting line, not a problem: your job is to turn red into green.

Tests live in a `#[cfg(test)] mod tests` block under the functions. Each test is a function marked `#[test]` that calls your function and uses `assert_eq!(left, right)`; the test fails if the two differ. A *wrong* implementation gives a message that shows both sides. For example, a greeting that forgets the comma:

```rust
pub fn greet(name: &str) -> String {
    format!("Hello {name}")
}
```

```text
running 1 test
test tests::ex3_greet ... FAILED

---- tests::ex3_greet stdout ----

thread 'tests::ex3_greet' panicked at src/lib.rs:13:9:
assertion `left == right` failed
  left: "Hello Ferris"
 right: "Hello, Ferris!"
```

**How to read it:** `left` is what your function returned, `right` is what the test expected. Compare them character by character — here the comma and the exclamation mark are missing. The edit → `cargo test` → read → edit loop is the daily rhythm of Rust, and these five exercises exist only to practise it.

## From Python

| Task | Python | Rust |
|---|---|---|
| Run a program | `python app.py` | `cargo run` |
| Entry point | top of the file (optionally `if __name__ == "__main__":`) | `fn main()` |
| Print | `print(f"{a} + {b} = {a + b}")` | `println!("{a} + {b} = {}", a + b)` |
| Project metadata | `pyproject.toml` | `Cargo.toml` |
| Dependencies | `pip install x` into a venv | list under `[dependencies]`, then `cargo build` (a later lesson) |
| Tests | `pytest` finds `test_*` functions | `cargo test` runs `#[test]` functions |
| Format / lint | `black`, `ruff` | `cargo fmt`, `cargo clippy` |
| Where a typo is found | when the line runs | when you compile |
| Ship it | the interpreter plus your files | one native binary |

Side by side:

```python
# Python
name = "Ferris"
print(f"Hello, {name}!")
```

```rust
// Rust
fn main() {
    let name = "Ferris";
    println!("Hello, {name}!");
}
```

**The mental-model shift.** In Python you *write, run, then see what breaks*. In Rust you *write, then the compiler interrogates you, then the program runs and usually just works*. Expect to spend more time before the first run and much less time afterwards chasing runtime surprises. Treat compiler errors as a free code review rather than as a refusal: they are specific, point at the exact spot, and very often contain the fix.

## Visualize it

The two diagrams above carry the lesson. Together they say:

- Python checks *while running*; Rust checks *before the program exists* (diagram in section 1).
- Everything you do day to day goes through `cargo`, and `cargo check` is the fast path, `cargo build --release` the slow-but-fast-program path (diagram in section 4).

Reading the diagrams: if you only remember one thing, remember the order **check → build → run → test**, and that errors appear as early in that chain as the compiler can find them.

## Common mistakes

- **Running `rustc` by hand for everything.** It works for a single file, but `cargo` handles flags, dependencies and tests for you. → Use `cargo run`.
- **Forgetting the `!` in `println!`.** Macros need the bang (E0423, section 6). → Add `!`.
- **Judging speed with a dev build.** A dev binary can be many times slower than a release one. → Benchmark with `cargo run --release`.
- **Ending an expression with a semicolon and wondering why the return value vanished.** `todo!()` bodies get replaced by an expression such as `42`; adding `;` turns it into "nothing" ([lesson 04](04_functions_and_expressions.md) explains this error in detail). → Leave the semicolon off the last line you want returned.
- **Running `cargo test` from the wrong folder.** The workspace lives in `09-rust/code`. → `cd` there first.
- **Running `cargo test` with no filter and being surprised by failures in lessons you have not started.** Unsolved exercises are *meant* to fail. → Filter: `cargo test -p exercises why_rust_and_setup`.
- **Panicking over red text.** A wall of compiler output usually contains one real error at the top; fix that, re-run. → Read the first error first.
- **Not installing `rust-analyzer`.** You then see errors only when you compile. → Install the editor extension.

## Interview corner

**Q1. What problem does Rust solve, and how is it different from C++ and from Go?**

<details><summary>Answer</summary>

Rust gives C/C++-level performance with memory safety (no use-after-free, no double free, no data races in safe code) and without a garbage collector. C++ gives speed but leaves safety to the programmer; Go gives safety with a garbage collector and a runtime. Rust enforces safety at compile time through **ownership and borrowing**, so there is no runtime cost for it.
</details>

**Q2. Is Rust compiled or interpreted? What does that change for the developer?**

<details><summary>Answer</summary>

Compiled, ahead of time, to native machine code with no runtime or VM. The compiler checks types, ownership and borrowing before anything runs, so many bugs become compile errors, and the result is a standalone binary. The costs are longer build times and a stricter feedback loop than an interpreted language.
</details>

**Q3. What do `rustup`, `rustc` and `cargo` each do?**

<details><summary>Answer</summary>

`rustup` installs and updates Rust toolchains and components. `rustc` is the compiler that turns source into machine code. `cargo` is the build tool and package manager: it calls `rustc`, downloads dependencies, runs tests, and runs or releases the program.
</details>

**Q4. What is the difference between `cargo check`, `cargo build` and `cargo build --release`?**

<details><summary>Answer</summary>

`cargo check` runs the compiler's analysis without generating a binary, so it is the quickest way to find errors. `cargo build` produces an unoptimised debug binary with extra checks (such as integer-overflow panics) in `target/debug`. `cargo build --release` compiles with optimisations into `target/release`: slower to build, much faster to run.
</details>

**Q5. Why does `println!` have an exclamation mark?**

<details><summary>Answer</summary>

Because it is a macro, not a function. Macros are expanded at compile time and can do things functions cannot, such as taking a variable number of arguments and checking the format string against them while compiling. The `!` makes the difference visible at the call site.
</details>

**Q6. What is a Cargo workspace?**

<details><summary>Answer</summary>

A set of packages managed together under one root `Cargo.toml` that lists the members. They share a single `Cargo.lock` and a single `target/` directory, so shared dependencies are built once. This course uses one with `examples`, `exercises` and `solutions` packages.
</details>

**Q7. Name some Python tools written in Rust and say why Rust suits them.**

<details><summary>Answer</summary>

Ruff (linter/formatter), uv (package manager), Polars (DataFrames) and pydantic-core (validation) — as of November 2026. They need to be fast and to run without a heavy runtime, they work on large amounts of data or files, and Rust's safe parallelism lets them use all CPU cores. Python bindings (via PyO3) make them feel like normal Python packages.
</details>

## Exercises

Open `09-rust/code/exercises/src/why_rust_and_setup.rs`, replace each `todo!()` and run `cargo test -p exercises why_rust_and_setup` (from `09-rust/code`) until all five tests pass. Until you solve one, its test fails with "not yet implemented" — by design. Reference solutions are in `09-rust/code/solutions/src/why_rust_and_setup.rs` and below.

### Exercise 1 — the answer (easy)

`answer() -> i32`: return the number `42`. Hint: the last line of a function, written without a semicolon, is its return value.

<details><summary>Solution</summary>

```rust
pub fn answer() -> i32 {
    42
}
```
</details>

### Exercise 2 — add two numbers (easy)

`add(a: i32, b: i32) -> i32`: return the sum.

<details><summary>Solution</summary>

```rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}
```
`a + b` is an expression of type `i32`, which matches the declared return type.
</details>

### Exercise 3 — greet (easy)

`greet(name: &str) -> String`: return `"Hello, Ferris!"` for `"Ferris"`. Hint: `format!` works like `println!` but returns a `String` instead of printing.

<details><summary>Solution</summary>

```rust
pub fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}
```
</details>

### Exercise 4 — shout (medium)

`shout(text: &str) -> String`: upper-case `text` and add `"!"` — `"hi"` becomes `"HI!"`. Hint: `to_uppercase()` returns a new `String`.

<details><summary>Solution</summary>

```rust
pub fn shout(text: &str) -> String {
    format!("{}!", text.to_uppercase())
}
```
A `String` can be built by `format!`; the expression inside `{}` is any value that can be printed.
</details>

### Exercise 5 — banner (medium)

`banner(title: &str) -> String`: frame a title with `==` — `"Rust"` becomes `"== Rust =="`. An empty title gives `"==  =="` (two spaces).

<details><summary>Solution</summary>

```rust
pub fn banner(title: &str) -> String {
    format!("== {title} ==")
}
```
</details>

## Recap

- Rust gives C-like speed and memory safety with no garbage collector; the compiler enforces the rules, so many bugs never reach a running program.
- Python is interpreted and checked while running; Rust is compiled ahead of time and checked before it runs.
- `rustup` manages toolchains, `rustc` compiles, `cargo` is the tool you actually type: `new`, `check`, `build`, `run`, `test`.
- A project is `Cargo.toml` plus `src/main.rs`; the course workspace has `examples`, `exercises` and `solutions` packages.
- `println!` is a macro (note the `!`) with `{}`, `{name}` and `{:?}` placeholders.
- Dev builds are quick to compile and slow to run; `--release` builds are the reverse.
- Compiler errors have a code, a location, a marked span and usually a fix — read them top to bottom.

## Go deeper

- [The Rust Book — 1. Getting Started](https://doc.rust-lang.org/book/ch01-00-getting-started.html) — installation, hello world and a first Cargo project, in the official voice.
- [Rust by Example — Hello World](https://doc.rust-lang.org/rust-by-example/hello.html) — short runnable snippets, including the formatting placeholders.
- [The Cargo Book](https://doc.rust-lang.org/cargo/) — the full reference for every command and for `Cargo.toml`.
- [Rustlings](https://github.com/rust-lang/rustlings) — small broken programs you fix; ideal for the edit → test loop.
- [Rust error index — E0423](https://doc.rust-lang.org/error_codes/E0423.html) — the "macro used like a function" error from section 6.
- [Rust error index — E0425](https://doc.rust-lang.org/error_codes/E0425.html) — the "unresolved name" error from section 6.
- [Rust for Python Programmers (Microsoft)](https://microsoft.github.io/RustTraining/python-book/) — a course that maps Python habits onto Rust.

**Next:** [lesson 02 — Variables, types and mutability](02_variables_types_and_mutability.md).
