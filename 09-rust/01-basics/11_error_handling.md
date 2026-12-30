# Error handling — Result, `?` and your own error types

**09 · Rust › Basics · Lesson 11** · ~75 min · Level: Core · Prerequisites: [Lesson 08 — Structs and methods](08_structs_and_methods.md), [Lesson 09 — Enums and pattern matching](09_enums_and_pattern_matching.md), [Lesson 10 — Collections](10_collections.md) · updated: 2026-11-12

> **Run the example:** `cargo run -p examples --bin 11_error_handling` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises error_handling` · solutions in `code/solutions/src/error_handling.rs` (`cargo test -p solutions`)

## What you'll learn

- Tell **recoverable** errors (`Result`) from **bugs** (`panic!`), and choose between them.
- Return and match on `Result<T, E>`, and use `unwrap`, `expect` and `unwrap_or` knowingly.
- Propagate errors with the **`?` operator** and read the two errors it commonly causes.
- Define a **custom error enum** that implements `Display` and `std::error::Error`.
- Convert between error types with **`From`** and `map_err`.
- Translate Python's `try`/`except` into Rust.

## Big picture

Things go wrong: a file is missing, text isn't a number, the network drops. A language needs a story for that. Python raises **exceptions**: an invisible second return path that jumps up the call stack until something catches it. Nothing in a function's signature says it can raise.

Rust has **no exceptions**. Instead:

- **Recoverable** failures (bad input, missing file) are ordinary *values*: a function returns `Result<T, E>`, an enum ([lesson 09](09_enums_and_pattern_matching.md)) that is either `Ok(value)` or `Err(error)`. The type shows that failure is possible, and the compiler warns if you ignore it.
- **Unrecoverable** failures — bugs, broken invariants — call `panic!`, which prints a message and stops the thread (by default the program).

An analogy: a delivery either arrives (`Ok(parcel)`) or comes back with a **returned-to-sender slip** (`Err(reason)`). You must open the envelope to find out which, and the slip tells you why.

| | Python | Rust |
|---|---|---|
| Report a recoverable failure | `raise ValueError(...)` | `return Err(...)` |
| Handle it | `try / except` | `match`, `if let`, or `?` to pass it up |
| Does the signature show it can fail? | no | yes: `-> Result<T, E>` |
| Ignoring an error | silent until it blows up | compiler warning for an unused `Result` |
| A bug | an uncaught exception | `panic!` (also `unwrap` on `None`/`Err`, index out of range) |

## 1. `Result<T, E>` and `match`

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

`T` is the success type and `E` the error type. `str::parse` returns one:

```rust
for text in ["42", "forty-two", ""] {
    match text.parse::<i32>() {
        Ok(n) => println!("{text:?} -> Ok({n})"),
        Err(e) => println!("{text:?} -> Err({e})"),
    }
}
```

```text
== 1. Result<T, E> is an enum: Ok or Err ==
  "42" -> Ok(42)
  "forty-two" -> Err(invalid digit found in string)
  "" -> Err(cannot parse integer from empty string)
```

**What just happened:** `parse::<i32>()` returned `Result<i32, ParseIntError>`. A `match` has to handle both variants; printing the error with `{e}` used its **`Display`** text (a human-readable message). If you drop a `Result` without looking at it, the compiler complains:

```text
warning: unused `Result` that must be used
 --> l11_unused.rs:2:5
  |
2 |     "7".parse::<i32>();
  |     ^^^^^^^^^^^^^^^^^^
  |
  = note: this `Result` may be an `Err` variant, which should be handled
  = note: `#[warn(unused_must_use)]` (part of `#[warn(unused)]`) on by default
help: use `let _ = ...` to ignore the resulting value
  |
2 |     let _ = "7".parse::<i32>();
  |     +++++++
```

**How to read it:** this is a *warning*, not an error, but it points at a real bug: you called something that can fail and never looked at the outcome.

## 2. Getting the value out: `unwrap`, `expect` and friends

`Result` (and `Option`) have helper methods for the common cases:

```rust
let good: Result<i32, ParseIntError> = "7".parse();
let bad: Result<i32, ParseIntError> = "x".parse();
good.clone().unwrap_or(0)       // 7        bad.clone().unwrap_or(0)  // 0: a fallback
good.clone().ok()               // Some(7)  bad.clone().ok()          // None: drop the error
good.clone().map(|n| n * 6)     // Ok(42)   change the Ok value, pass Err through
```

```text
== 2. getting the value out ==
  unwrap_or: 7 and 0
  ok(): Some(7) and None
  map: Ok(42)
  is_ok / is_err: true true
  unwrap() on Ok: 7
```

**`unwrap()`** returns the `Ok` value or **panics**; **`expect("message")`** does the same with your message. Real output from a failing run:

```rust
let n: i32 = "abc".parse().unwrap();
```

```text
thread 'main' panicked at l11_unwrap.rs:2:32:
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

```rust
let n: i32 = "abc".parse().expect("the config port must be a number");
```

```text
thread 'main' panicked at l11_expect.rs:2:32:
the config port must be a number: ParseIntError { kind: InvalidDigit }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

(The thread id in parentheses that Rust prints after `'main'` is omitted.) **How to read it:** a panic names the file, line and column, and then the message; `expect` lets you say what you *assumed*, which is far more useful than `unwrap`'s generic text.

**When is `unwrap`/`expect` acceptable?**
- In examples, quick scripts and **tests**, where a crash is the right failure.
- When you have **proved** the failure is impossible — e.g. `"42".parse::<i32>().expect("literal is a valid number")` — and the message states why. A panic then means a bug in your reasoning.
- Never for input you don't control (files, users, the network): return a `Result` instead.

**When to `panic!`:** for violated invariants and programmer mistakes, such as an index out of range or an `unreachable!()` branch. A panic unwinds the stack, running `drop` for each owner on the way ([lesson 06](06_ownership.md)).

## 3. The `?` operator: propagate and move on

A function that calls several fallible functions would end up as a ladder of `match`es. The **`?` operator** collapses each into one character: *on `Ok(v)`, give me `v`; on `Err(e)`, return `Err(e)` from the current function right now.*

```rust
fn add_strings(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.parse()?;   // on Err: return it from add_strings right here
    let y: i32 = b.parse()?;
    Ok(x + y)
}
```

```text
== 3. the ? operator ==
  add_strings("20", "22") = Ok(42)
  add_strings("20", "x")  = Err(ParseIntError { kind: InvalidDigit })
  first_number(&[]) = Err("the list is empty")
  first_number(&["9"]) = Ok(9)
  first_number(&["z"]) = Err("bad number \"z\": invalid digit found in string")
```

```mermaid
flowchart TD
    A["expression ending in ?"] --> B{"Ok or Err?"}
    B -->|"Ok(v)"| C["the expression evaluates to v, execution continues"]
    B -->|"Err(e)"| D["convert e with From, then return Err from the function"]
```

**What just happened:** the second call failed at `b.parse()?`, so `add_strings` returned immediately with the error; the line `Ok(x + y)` never ran. Notice the output `Err(ParseIntError { kind: InvalidDigit })` is the **Debug** form (`{:?}`), meant for programmers; the **Display** form (`{}`) is the friendly sentence. `?` also works on `Option` inside a function that returns `Option` ([lesson 09](09_enums_and_pattern_matching.md)'s `parse_pair`).

`?` can only be used in a function whose return type can carry the failure. In `main` (which returns `()`):

```rust
fn main() {
    let n: i32 = "42".parse()?;
    println!("{n}");
}
```

```text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> l11_q_in_unit.rs:2:30
  |
1 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
2 |     let n: i32 = "42".parse()?;
  |                              ^ cannot use the `?` operator in a function that returns `()`
  |
help: consider adding return type
  |
1 ~ fn main() -> Result<(), Box<dyn std::error::Error>> {
2 |     let n: i32 = "42".parse()?;
3 |     println!("{n}");
4 +     Ok(())
  |
```

**How to read it:** `?` needs somewhere to send the error. The `help:` shows the standard fix: `main` may itself return a `Result` (a `main` that returns `Err` prints the error and exits with a failure code). `Box<dyn Error>` means "any error, boxed"; both `Box` and `dyn` get their own lessons later.

## 4. Converting errors: `From`, `map_err`, `ok_or`

A function can fail in different ways, and its return type names **one** error type. When `?` meets an error of a different type, it calls `From::from` to convert. If no conversion exists:

```rust
fn double(text: &str) -> Result<i32, String> {
    let n: i32 = text.parse()?;
    Ok(n * 2)
}
```

```text
error[E0277]: `?` couldn't convert the error to `String`
 --> l11_q_convert.rs:2:30
  |
1 | fn double(text: &str) -> Result<i32, String> {
  |                          ------------------- expected `String` because of this
2 |     let n: i32 = text.parse()?;
  |                       -------^ the trait `From<ParseIntError>` is not implemented for `String`
  |                       |
  |                       this can't be annotated with `?` because it has type `Result<_, ParseIntError>`
  |
  = note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait
```

(The list of `From` impls that `String` *does* have is cut.) **How to read it:** the function promises `String` errors, but `parse` produced a `ParseIntError`, and nothing converts one to the other. Three ways to fix it:

1. **`map_err`** — convert at the call site: `text.parse::<i32>().map_err(|e| e.to_string())?`. The example's `first_number` does this with a formatted message.
2. **`ok_or`** — turn an `Option` into a `Result`: `items.first().ok_or("the list is empty")?`.
3. **Implement `From`** for your own error type (next section), and `?` converts automatically.

## 5. A custom error type

For a library or any non-trivial program, define an **enum with one variant per failure**, so callers can `match` on what went wrong. To be a good error it should implement:
- `Debug` (usually `#[derive(Debug)]`),
- `Display` — the human-readable message (`std::fmt::Display`),
- `std::error::Error` — a marker trait that says "this is an error"; all its methods have defaults, so `impl Error for AgeError {}` is enough.

```rust
#[derive(Debug)]
enum AgeError {
    NotANumber(ParseIntError),
    TooYoung(u32),
    TooOld(u32),
}

impl fmt::Display for AgeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AgeError::NotANumber(e) => write!(f, "not a number ({e})"),
            AgeError::TooYoung(n) => write!(f, "{n} is too young (minimum 18)"),
            AgeError::TooOld(n) => write!(f, "{n} is too old (maximum 120)"),
        }
    }
}

impl Error for AgeError {}

impl From<ParseIntError> for AgeError {
    fn from(e: ParseIntError) -> Self { AgeError::NotANumber(e) }
}

fn parse_age(text: &str) -> Result<u32, AgeError> {
    let age: u32 = text.trim().parse()?;       // ParseIntError -> AgeError via From
    if age < 18 { return Err(AgeError::TooYoung(age)); }
    if age > 120 { return Err(AgeError::TooOld(age)); }
    Ok(age)
}
```

```text
== 4. a custom error type ==
  "30" -> valid age 30
  " 17 " -> error: 17 is too young (minimum 18)  |  debug: TooYoung(17)
  "200" -> error: 200 is too old (maximum 120)  |  debug: TooOld(200)
  "abc" -> error: not a number (invalid digit found in string)  |  debug: NotANumber(ParseIntError { kind: InvalidDigit })
```

**What just happened:** `parse_age` reports three different failures as one type. `{e}` calls `Display`, `{e:?}` calls the derived `Debug`. The `?` after `parse()` found that the error type (`ParseIntError`) differs from the function's (`AgeError`), so it called our `From` impl — that single conversion is what makes `?` ergonomic. The `NotANumber(ParseIntError)` variant keeps the original error inside, so no information is lost.

When a function can fail with several unrelated error types and you don't want to define an enum, return `Result<T, Box<dyn Error>>`; `?` boxes any error that implements `Error`:

```text
== 5. Box<dyn Error> accepts any error ==
  Ok(35)
  Err("10 is too young (minimum 18)")
  Err("invalid digit found in string")
```

Writing all this boilerplate by hand is why the community crates **`thiserror`** (generates `Display`/`Error`/`From` from attributes, for libraries) and **`anyhow`** (a ready-made flexible error type with context messages, for applications) are so popular. They are **not used in this lesson** because they are third-party crates; the later projects section introduces them.

## From Python

```python
def parse_age(text):
    try:
        age = int(text.strip())
    except ValueError as e:
        raise AgeError(f"not a number ({e})") from e
    if age < 18:
        raise AgeError(f"{age} is too young")
    return age

try:
    parse_age("abc")
except AgeError as e:
    print("error:", e)
finally:
    print("done")
```

```rust
fn parse_age(text: &str) -> Result<u32, AgeError> {
    let age: u32 = text.trim().parse()?;      // error converted by From, returned early
    if age < 18 {
        return Err(AgeError::TooYoung(age));
    }
    Ok(age)
}

match parse_age("abc") {
    Ok(age) => println!("age {age}"),
    Err(e) => println!("error: {e}"),
}
// no `finally`: cleanup runs automatically when values are dropped (lesson 06)
```

| Python | Rust |
|---|---|
| `raise ValueError("…")` | `return Err(MyError::Invalid("…"))` |
| `try: … except E as e:` | `match result { Ok(v) => …, Err(e) => … }` |
| an exception propagates automatically | propagation is explicit: `?` (one character, visible) |
| `raise X from e` (chaining) | wrap the source in a variant, or `Error::source()`; `anyhow` adds context |
| `except (A, B):` | one error enum with a variant per cause |
| exception class hierarchy | an `enum`; `match` replaces `isinstance` |
| `finally` / `with` | RAII `drop` ([lesson 06](06_ownership.md)) |
| `assert` / uncaught exception | `assert!`, `panic!`, `unwrap` |
| `None` as "error" return | `Option<T>` for absence, `Result<T, E>` for failure with a reason |

The mental-model shift: **in Python errors are control flow — hidden jumps; in Rust they are values** returned like any other, visible in each signature, and forced into view by the type checker. The cost is a little typing (`?`); the benefit is that you can read a function's signature and know whether, and how, it can fail.

## Visualize it

```mermaid
flowchart LR
    main["main"] --> run["run()"]
    run --> parse["parse_age(text)"]
    parse --> p["text.parse()"]
    p -. "Err(ParseIntError)" .-> parse
    parse -. "? converts to AgeError and returns Err" .-> run
    run -. "match or ? decides what happens" .-> main
```

**Reading the diagram:** a failure starts deep in the call chain as a value and travels **upward through return values**, one function at a time — each hop is a visible `?` in the source. At any level you may stop it (`match`, `unwrap_or`), translate it (`map_err`, `From`) or pass it on. Compare Python, where the exception would skip all the intermediate functions without a trace in their code. A panic is different: it unwinds the stack on its own and is not meant to be caught in normal programs.

## Common mistakes

- **`unwrap()` on user input, files or the network.** One bad value crashes the program. Return `Result` and use `?`.
- **Using `unwrap()` where `expect("why")` would document the assumption.** The message is what you'll read at 2 a.m.
- **Using `?` in a function returning `()` (E0277).** Change the return type to `Result<(), E>` (and end with `Ok(())`).
- **Mismatched error types with `?` (E0277: "couldn't convert the error").** Implement `From`, use `map_err`, or return `Box<dyn Error>`.
- **Ignoring a `Result`.** The `unused_must_use` warning is a real bug report. Handle it, or write `let _ = …` knowing what you drop.
- **Using `String` as the error type everywhere.** It loses structure: callers can't `match` on the cause. Use an enum for libraries.
- **Panicking for expected failures.** A missing file is not a bug; a negative array length is. Panic only for the latter.
- **Forgetting the `Ok(())` at the end** of a function returning `Result<(), E>`. The last expression must be a `Result`.
- **Implementing `Error` but not `Display`.** Both `Debug` and `Display` are required for `Error`; the compiler says so.

## Interview corner

**Q1. How does Rust handle errors without exceptions?**

<details><summary>Answer</summary>

Recoverable errors are values of type `Result<T, E>` (`Ok` or `Err`); absence is `Option<T>`. Unrecoverable bugs use `panic!`. Because errors are ordinary return values, signatures show which functions can fail, the compiler warns about ignored `Result`s, and there is no hidden control flow.
</details>

**Q2. When should you use `panic!` / `unwrap` and when `Result`?**

<details><summary>Answer</summary>

Use `Result` for failures a caller could reasonably handle (bad input, I/O). Use `panic!`, `expect` or `unwrap` for bugs and violated invariants, in tests and prototypes, or where failure is impossible and you can say why in an `expect` message. Library code should almost never panic on input it was given.
</details>

**Q3. What does the `?` operator do?**

<details><summary>Answer</summary>

On `Ok(v)` (or `Some(v)`) it evaluates to `v`; on `Err(e)` (or `None`) it returns early from the enclosing function with `Err(From::from(e))` (or `None`). The enclosing function's return type must be compatible: `Result`, `Option`, or another type implementing the same machinery.
</details>

**Q4. What must a type implement to be a proper error type?**

<details><summary>Answer</summary>

`std::error::Error`, which requires `Debug` and `Display`. Usually derive `Debug`, hand-write `Display` for the message, and add `impl Error for MyError {}`. Implement `From<OtherError>` so `?` can convert other errors into yours.
</details>

**Q5. What is `Box<dyn Error>` and why use it?**

<details><summary>Answer</summary>

A heap-allocated trait object that can hold any type implementing `Error`. Returning `Result<T, Box<dyn Error>>` lets one function use `?` on several unrelated error types without defining a combined enum. The price: callers can't `match` on the concrete error without downcasting, so it suits application code more than libraries.
</details>

**Q6. `map_err` vs `From` — when do you use which?**

<details><summary>Answer</summary>

`map_err(|e| …)` converts at one call site, useful for one-off conversions or adding context. `impl From<A> for B` defines the conversion once, and then `?` applies it everywhere automatically. Use `From` for conversions you want everywhere in a module or crate.
</details>

**Q7. What happens to values when a panic occurs?**

<details><summary>Answer</summary>

By default the panic unwinds the stack of that thread, calling `drop` on each live value so resources are released, then the thread ends (and a panic in `main`'s thread ends the program). A build may be set to `abort` instead, which skips the unwinding.
</details>

## Exercises

Open `09-rust/code/exercises/src/error_handling.rs`, replace each `todo!()`, then run `cargo test -p exercises error_handling` (from `09-rust/code`) until all five tests pass. Reference solutions: `09-rust/code/solutions/src/error_handling.rs`.

### Exercise 1 — return the error (easy)

`parse_number(s: &str) -> Result<i32, ParseIntError>`: trim spaces, then parse; return the `Result` to the caller.

<details><summary>Solution</summary>

```rust
pub fn parse_number(s: &str) -> Result<i32, ParseIntError> {
    s.trim().parse()
}
```
`parse` already returns the right `Result`; the expected type comes from the signature.
</details>

### Exercise 2 — the `?` operator (easy)

`sum_strs(a: &str, b: &str) -> Result<i32, ParseIntError>`: parse both strings and add them.

<details><summary>Solution</summary>

```rust
pub fn sum_strs(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.trim().parse()?;
    let y: i32 = b.trim().parse()?;
    Ok(x + y)
}
```
Each `?` returns early on the first bad number.
</details>

### Exercise 3 — a String error (medium)

`safe_sqrt(x: f64) -> Result<f64, String>`: `Err("negative input")` for negative numbers, otherwise the square root.

<details><summary>Solution</summary>

```rust
pub fn safe_sqrt(x: f64) -> Result<f64, String> {
    if x < 0.0 {
        Err(String::from("negative input"))
    } else {
        Ok(x.sqrt())
    }
}
```
`if`/`else` is an expression, so each branch produces one of the two `Result` variants.
</details>

### Exercise 4 — From and `?` together (medium)

The enum `AgeError { NotANumber, TooOld(u32) }` is given. Implement `From<ParseIntError> for AgeError` (every parse failure becomes `NotANumber`) and `parse_age(s) -> Result<u32, AgeError>`, which trims, parses with `?`, and returns `TooOld(age)` above 150.

<details><summary>Solution</summary>

```rust
impl From<ParseIntError> for AgeError {
    fn from(_e: ParseIntError) -> Self {
        AgeError::NotANumber
    }
}

pub fn parse_age(s: &str) -> Result<u32, AgeError> {
    let age: u32 = s.trim().parse()?;
    if age > 150 {
        return Err(AgeError::TooOld(age));
    }
    Ok(age)
}
```
`"-3"` fails to parse as `u32`, so it also becomes `NotANumber`. The underscore in `_e` tells the compiler the parameter is deliberately unused.
</details>

### Exercise 5 — Display (hard)

Implement `fmt::Display` for `AgeError`: `NotANumber` prints `not a number`; `TooOld(n)` prints `age <n> is too old (max 150)`.

<details><summary>Solution</summary>

```rust
impl fmt::Display for AgeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AgeError::NotANumber => write!(f, "not a number"),
            AgeError::TooOld(n) => write!(f, "age {n} is too old (max 150)"),
        }
    }
}
```
`write!` writes into the formatter and returns the `fmt::Result` that `fmt` must return. Implementing `Display` also gives you `.to_string()`.
</details>

## Recap

- Recoverable failure is a **value**: `Result<T, E>` (`Ok`/`Err`); absence is `Option<T>`; bugs are `panic!`.
- `unwrap`/`expect` panic on `Err`: fine in tests and for proven-impossible cases (with an `expect` message), wrong for untrusted input.
- `?` unwraps `Ok` or returns the `Err` early, converting it with `From`; it needs a function returning `Result`/`Option`.
- Fix mismatched error types with `From`, `map_err`, `ok_or` or `Box<dyn Error>`.
- A good custom error is an enum implementing `Debug`, `Display` and `Error`, plus `From` impls for the errors it wraps.
- `thiserror` and `anyhow` remove the boilerplate (later; not used yet).

## Go deeper

- [The Rust Book — 9. Error Handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html) — panic vs `Result`, `?`, and guidelines on when to panic.
- [Rust by Example — Error handling](https://doc.rust-lang.org/rust-by-example/error.html) — many small examples, including custom errors and `Box<dyn Error>`.
- [std docs — Result](https://doc.rust-lang.org/std/result/enum.Result.html) — all the combinators (`map`, `and_then`, `ok_or`, `unwrap_or_else`, …).
- [std docs — std::error::Error](https://doc.rust-lang.org/std/error/trait.Error.html) — the trait, `source()` and chaining.
- [Rust error index — E0277](https://doc.rust-lang.org/error_codes/E0277.html) — the missing-trait error behind both `?` failures in this lesson.
- [Rust API Guidelines — Error types](https://rust-lang.github.io/api-guidelines/interoperability.html#error-types-are-meaningful-and-well-behaved-c-good-err) — what a well-behaved error type looks like.
- [Rust for Python Programmers (Microsoft)](https://microsoft.github.io/RustTraining/python-book/) — a whole course mapping Python concepts, including exceptions, onto Rust.

**Next:** [lesson 12 — Modules, crates and Cargo](12_modules_crates_and_cargo.md).
