# Enums and pattern matching — one type, several shapes, no null

**09 · Rust › Basics · Lesson 09** · ~75 min · Level: Core · Prerequisites: [Lesson 05 — Control flow](05_control_flow.md), [Lesson 06 — Ownership](06_ownership.md), [Lesson 08 — Structs and methods](08_structs_and_methods.md) · updated: 2026-11-12

> **Run the example:** `cargo run -p examples --bin 09_enums_and_pattern_matching` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises enums_and_pattern_matching` · solutions in `code/solutions/src/enums_and_pattern_matching.rs` (`cargo test -p solutions`)

## What you'll learn

- Define an **enum** whose variants carry different data, and create values of it.
- Explain why Rust has no `null` and how `Option<T>` replaces it.
- Write `match` expressions, and say why the compiler insists they are **exhaustive**.
- Use binding patterns, ranges, `|`, `@` and **guards** (`if` conditions on an arm).
- Choose between `match`, `if let`, `let … else`, `while let` and `matches!`.
- Read errors **E0004** (missing case), **E0277** (adding an `Option`) and **E0308** (a `let … else` that doesn't diverge).

## Big picture

Often a value is "one of several kinds". A message is *quit*, or *move to (x, y)*, or *write some text*. A lookup *found something* or *found nothing*. A parse *worked* or *failed with a reason*. Python models this with `None`, class hierarchies, or tagged tuples, and nothing checks that you handled every case.

A Rust **enum** (short for *enumeration*; in theory it's called a *sum type* or *tagged union*) lists the possible variants, and each variant can hold its own data. Then `match` takes a value apart, and the compiler **checks that you covered every variant**. Add a variant later and every `match` that forgot it stops compiling — the compiler gives you the to-do list.

An analogy: a **parcel sorting machine**. Each parcel is *letter*, *box* or *tube*, and each kind has its own measurements. The machine has one chute per kind, and an inspector refuses to switch it on if any kind has no chute.

| Idea | Python | Rust |
|---|---|---|
| "No value" | `None`, which any variable may hold | `Option<T>`: `Some(value)` or `None`, in the type |
| "One of several kinds" | subclasses, `Enum`, tagged tuples | `enum` with data in variants |
| Branch on the kind | `if/elif`, `match` (3.10+), not checked for completeness | `match`, checked for completeness |
| Success or failure | exceptions | `Result<T, E>` ([lesson 11](11_error_handling.md)): also an enum |

## 1. Enums with data

```rust
#[derive(Debug)]
enum Message {
    Quit,                       // no data
    Move { x: i32, y: i32 },    // named fields, like a struct
    Write(String),              // one unnamed field
    Color(u8, u8, u8),          // several unnamed fields
}
```

A value is always exactly one variant, built with `Message::Variant…`. The `match` below takes it apart:

```rust
fn describe(msg: &Message) -> String {
    match msg {
        Message::Quit => String::from("quit"),
        Message::Move { x, y } => format!("move to ({x}, {y})"),
        Message::Write(text) => format!("write {text:?}"),
        Message::Color(r, g, b) => format!("colour #{r:02x}{g:02x}{b:02x}"),
    }
}
```

```text
== 1. enums: one type, several shapes of data ==
  Quit -> quit
  Move { x: 3, y: -4 } -> move to (3, -4)
  Write("hi") -> write "hi"
  Color(255, 128, 0) -> colour #ff8000
```

**What just happened:** all four values have the *same type*, `Message`, so they fit in one array and one function parameter. Each `match` arm has a **pattern** on the left of `=>` and an expression on the right. A pattern both *tests* the variant and *binds* its data to new names: in `Message::Move { x, y }` the names `x` and `y` now hold the two numbers (as references, because we matched on `&Message`). `{r:02x}` formats a number as two-digit lowercase hexadecimal. The whole `match` is an expression, so the chosen arm's value is the function's result — as with `if` in [lesson 05](05_control_flow.md).

An enum value is as large as its biggest variant plus a small tag saying which variant it is:

```mermaid
flowchart LR
    subgraph v["one Message value in memory"]
        tag["tag: which variant"]
        data["data of that variant only"]
    end
    tag --> q["0 = Quit: no data"]
    tag --> m["1 = Move: x, y"]
    tag --> w["2 = Write: String"]
    tag --> c["3 = Color: r, g, b"]
```

## 2. `Option<T>` — no null

Tony Hoare called inventing the null reference his "billion-dollar mistake": any reference might secretly be null, so any use might crash. Rust has **no null**. The idea "there might be no value" is an ordinary enum in the standard library:

```rust
enum Option<T> {
    None,
    Some(T),
}
```

`T` is a placeholder for any type (generics, a later lesson). `Some(5)` is an `Option<i32>`; `None` is "nothing here". `Option` is in the prelude, so you write `Some` and `None` without a path.

```rust
let names = ["ada", "grace"];
let first = names.first();       // Option<&&str>: arrays may be empty
let none = names.get(9);         // None: no element 9
println!("first = {first:?}, get(9) = {none:?}");
match names.get(1) {
    Some(name) => println!("got {name}"),
    None => println!("nothing there"),
}
println!("{}", names.get(9).copied().unwrap_or("nobody"));
println!("{:?}", names.first().map(|n| n.len()));
```

```text
== 2. Option<T>: a value that might be missing ==
  first = Some("ada"), get(9) = None
  got grace
  unwrap_or: nobody
  map: Some(3)
```

**What just happened:** `first()` and `get(i)` return an `Option` instead of crashing or returning a sentinel. You can't use the contents without first saying what happens in the `None` case. `unwrap_or(default)` supplies a fallback; `map` applies a function to the inside *if* there is one and passes `None` through. (`.copied()` turns `Option<&&str>` into `Option<&str>`; `|n| n.len()` is a closure, a small unnamed function — the closures lesson explains them.)

Because `Option<i32>` is a *different type* from `i32`, the compiler stops you using one as the other:

```rust
let x: i32 = 5;
let y: Option<i32> = Some(3);
let total = x + y;
```

```text
error[E0277]: cannot add `Option<i32>` to `i32`
   --> l09_option_add.rs:4:19
    |
  4 |     let total = x + y;
    |                   ^ no implementation for `i32 + Option<i32>`
    |
    = help: the trait `Add<Option<i32>>` is not implemented for `i32`
```

(The real message continues with a long list of the types that *can* be added; it points into the standard-library source and is cut here.)

**How to read it:** "no implementation for `i32 + Option<i32>`" says that adding the two is undefined. The fix is to deal with the missing case first: `match y { Some(n) => x + n, None => x }`, or `x + y.unwrap_or(0)`. This is exactly how Rust removes `None`-related crashes: the type tells you which values may be absent, and everywhere else you *cannot* hit one.

## 3. `match` is exhaustive

Every possible value must be covered. Forget a variant and the program does not compile:

```rust
enum Shape {
    Circle(f64),
    Square(f64),
    Triangle(f64, f64),
}

fn area(s: &Shape) -> f64 {
    match s {
        Shape::Circle(r) => 3.14 * r * r,
        Shape::Square(a) => a * a,
    }
}
```

```text
error[E0004]: non-exhaustive patterns: `&Shape::Triangle(_, _)` not covered
  --> l09_nonexhaustive.rs:8:11
   |
 8 |     match s {
   |           ^ pattern `&Shape::Triangle(_, _)` not covered
   |
note: `Shape` defined here
  --> l09_nonexhaustive.rs:1:6
   |
 1 | enum Shape {
   |      ^^^^^
...
 4 |     Triangle(f64, f64),
   |     -------- not covered
   = note: the matched value is of type `&Shape`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
10 ~         Shape::Square(a) => a * a,
11 ~         &Shape::Triangle(_, _) => todo!(),
   |
```

**How to read it:** the headline names the missing case: `Triangle(_, _)` (`_` means "any value, ignored"). The `note:` points at the variant in the definition, and the `help:` gives a ready-made arm. If you don't care about the rest, end with a **catch-all arm**: `_ => …` ignores the value, `other => …` binds it. Use a catch-all sparingly: it also silences the error that would tell you when you add a new variant later.

## 4. Patterns: ranges, `|`, bindings and guards

Patterns work on numbers, characters, tuples, structs and references too, not only on enums.

```rust
fn classify(n: i32) -> &'static str {
    match n {
        i32::MIN..=-1 => "negative",          // a range pattern
        0 => "zero",
        x if x % 2 == 0 => "positive even",   // a guard: the arm applies only if the condition holds
        1 | 3 | 5 | 7 | 9 => "small odd",     // `|` means "or"
        _ => "large odd",
    }
}

let age = 42;
match age {
    a @ 0..=17 => println!("{a}: minor"),    // `a @ pattern` binds the value AND tests it
    a @ 18..=64 => println!("{a}: adult"),
    a => println!("{a}: senior"),
}
let pair = (3, -3);
match pair {
    (0, y) => println!("on the y axis at {y}"),
    (x, 0) => println!("on the x axis at {x}"),
    (x, y) if x == -y => println!("opposites: {x} and {y}"),
    _ => println!("somewhere else"),
}
```

```text
== 3. match: exhaustive, guards, ranges, bindings ==
  classify(-7) = negative
  classify(0) = zero
  classify(4) = positive even
  classify(7) = small odd
  classify(11) = large odd
  42: adult
  opposites: 3 and -3
```

**What just happened:** arms are tried **top to bottom** and the first match wins, so order matters: `4` hits the guard arm before `1 | 3 | …` is considered, and `7` fails the even guard and lands in `small odd`. For a *guard*, the compiler can't prove that the guard covers anything, so the final `_` is still needed. The tuple `(3, -3)` skips the first two arms (neither side is 0) and is caught by the guard.

## 5. `if let`, `let … else`, `while let`, `matches!`

A full `match` is heavy when you care about one case. Rust has shorthand:

| Form | Use it when | Example |
|---|---|---|
| `if let PATTERN = value { … } else { … }` | you care about one pattern | `if let Some(n) = maybe { … }` |
| `let PATTERN = value else { … };` | you want the happy path to continue unindented, and the failure to leave | `let Some(x) = opt else { return None };` |
| `while let PATTERN = value { … }` | loop for as long as the pattern matches | `while let Some(top) = stack.pop() { … }` |
| `matches!(value, PATTERN)` | you only want a `bool` | `matches!(m, Message::Move { .. })` |

```rust
fn parse_pair(s: &str) -> Option<(i32, i32)> {
    let (left, right) = s.split_once(',')?;   // `?` returns None early (lesson 11 explains it)
    let (Ok(a), Ok(b)) = (left.trim().parse(), right.trim().parse()) else {
        return None; // the else branch must leave the function
    };
    Some((a, b))
}
```

```text
== 4. if let and let-else ==
  if let: got 7
  parse_pair("3, 4")  = Some((3, 4))
  parse_pair("3;4")   = None
  parse_pair("3,x")   = None
== 5. while let and matches! ==
  popped 3
  popped 2
  popped 1
  is a Move? true
  small number? true
```

**What just happened:** `split_once(',')` returns `Option<(&str, &str)>`; the `?` ends the function with `None` when there is no comma. `.parse()` returns a `Result` (`Ok(n)` or `Err(_)`), and the tuple pattern `(Ok(a), Ok(b))` succeeds only if *both* parsed; otherwise the `else` branch runs — and because it must not fall through, it has to `return`, `break`, `continue` or `panic!`. `Vec::pop` returns `Option<T>`, so `while let Some(top) = stack.pop()` loops until the vector is empty. Leave the `else` block without leaving the function and you get:

```text
error[E0308]: `else` clause of `let...else` does not diverge
 --> l09_letelse.rs:3:30
  |
3 |       let Some(n) = input else {
  |  ______________________________^
4 | |         println!("nothing");
5 | |     };
  | |_____^ expected `!`, found `()`
  |
  = note:   expected type `!`
          found unit type `()`
  = help: try adding a diverging expression, such as `return` or `panic!(..)`
  = help: ...or use `match` instead of `let...else`
```

**How to read it:** `!` is the "never" type of expressions that don't finish normally (`return`, `break`, `panic!`). The `help:` lines say it all: add one of those, or use a `match`.

`Result<T, E>` is also an enum — `Ok(T)` or `Err(E)` — and the same tools work on it:

```text
== 6. Result is an enum too ==
  "42" parsed to 42
  "forty-two" failed: invalid digit found in string
```

## From Python

```python
def describe(msg):
    match msg:                          # structural pattern matching (Python 3.10+)
        case ("quit",):
            return "quit"
        case ("move", x, y):
            return f"move to ({x}, {y})"
        case _:                         # nothing forces you to write this; a forgotten case returns None
            return None

def first_or_none(items):
    return items[0] if items else None  # caller must remember to check for None

n = first_or_none([])
print(n + 1)                            # TypeError at runtime
```

```rust
fn first_or_none(items: &[i32]) -> Option<i32> {
    items.first().copied()
}

match first_or_none(&[]) {
    Some(n) => println!("{}", n + 1),
    None => println!("nothing"),         // the compiler requires this arm
}
```

| Python | Rust |
|---|---|
| `None` (a value any variable can hold) | `Option<T>` with `None`; absence is part of the type |
| `x is None` / `if x:` | `x.is_none()`, `if let Some(v) = x`, or `match` |
| `x or default` / `x if x is not None else d` | `x.unwrap_or(d)` |
| `x.name if x else None` | `x.map(\|p\| p.name)` |
| `enum.Enum` constants (no data) | `enum` whose variants *can* carry data |
| a class hierarchy plus `isinstance` | one `enum` plus `match` |
| `match` statement, not exhaustive | `match` expression, **must be exhaustive** |
| `while (item := stack.pop()) is not None` | `while let Some(item) = stack.pop()` |
| `raise` / `except` | `Result<T, E>` with `Ok`/`Err` ([lesson 11](11_error_handling.md)) |

The mental-model shift: in Python "might be missing" and "which kind is it" are **runtime conventions** you must remember. In Rust they are **types**, and the compiler makes you handle each case before the program runs.

## Visualize it

```mermaid
flowchart TD
    V["value: Option of i32"]
    V --> S["Some(n)"]
    V --> N["None"]
    S --> A1["arm 1: use n"]
    N --> A2["arm 2: fallback"]
    A1 --> R["result"]
    A2 --> R
```

**Reading the diagram:** a `match` is a switch that **splits the possibilities** by variant and then **merges** them again into one result. Both arms must produce the same type (here: the type of `result`), and *every* outgoing branch needs an arm. Delete one box and the compiler reports E0004 for the missing branch. For this reason `match` and enums are the Rust tool for modelling state machines — a state is a variant, and a transition is a function from one `match` to the next.

## Common mistakes

- **Reaching for `unwrap()` on every `Option`.** It panics on `None` ([lesson 11](11_error_handling.md) covers when that is OK). Prefer `match`, `if let`, `unwrap_or` or `?`.
- **A catch-all `_` arm everywhere.** It silences the exhaustiveness check, so a newly added variant goes unhandled. List the variants explicitly when the code should change with them.
- **Wrong arm order.** The first matching arm wins: a broad pattern above a specific one makes the specific one unreachable (the compiler warns).
- **Forgetting that a guard doesn't count for exhaustiveness.** `x if x > 0` and `x if x <= 0` still need a final `_` for the compiler.
- **`let … else` whose `else` falls through (E0308).** The block must `return`, `break`, `continue` or `panic!`.
- **Comparing an enum with `==` without deriving `PartialEq`.** Either `#[derive(PartialEq)]` or use `matches!`.
- **Using `if let` where several cases matter.** It hides the other variants; use `match` so the compiler checks them.
- **Trying to treat `Option<i32>` as `i32` (E0277).** Handle the `None` case first.

## Interview corner

**Q1. How does Rust handle the absence of a value without null?**

<details><summary>Answer</summary>

With the `Option<T>` enum: `Some(value)` or `None`. Because `Option<T>` is a different type from `T`, you can't use a possibly-missing value as if it were present; you must `match` or call a method like `unwrap_or`, which removes the whole class of null-dereference errors from safe code.
</details>

**Q2. Why must a `match` be exhaustive, and why is that useful?**

<details><summary>Answer</summary>

The compiler checks that every possible value of the scrutinee is handled (E0004). When you add a variant to an enum, every `match` that doesn't cover it fails to compile, so you can't forget to update them. It is the main refactoring-safety tool of Rust enums.
</details>

**Q3. What are the differences between `if let`, `let … else` and `match`?**

<details><summary>Answer</summary>

`match` handles all cases and is checked for exhaustiveness. `if let` tests one pattern and ignores or lumps the rest into `else`. `let … else` binds on success and requires the `else` block to diverge (return, break, continue, panic), keeping the happy path flat — useful for early returns.
</details>

**Q4. What is a match guard and does it affect exhaustiveness?**

<details><summary>Answer</summary>

An `if` condition after a pattern (`x if x % 2 == 0 => …`). The arm is taken only if both pattern and guard succeed. The compiler does not reason about guards, so an arm with a guard is not considered to cover its pattern: you still need an unguarded arm for completeness.
</details>

**Q5. How is a Rust enum different from a C or Python enum?**

<details><summary>Answer</summary>

A C or Python enum is a set of named constants. A Rust enum is a *sum type*: each variant can carry its own data (`Move { x, y }`, `Write(String)`), stored as a tag plus the data of the active variant, and `match` can safely extract that data. `Option` and `Result` are ordinary enums.
</details>

**Q6. What is the size of an enum value?**

<details><summary>Answer</summary>

The size of the largest variant plus space for the tag, rounded for alignment. The compiler may store the tag inside "niches" (unused bit patterns) — for example `Option<&T>` and `Option<Box<T>>` are the size of a plain pointer, because `None` is represented by the null bit pattern that a valid reference never uses. (Details: the advanced memory-layout lesson.)
</details>

## Exercises

Open `09-rust/code/exercises/src/enums_and_pattern_matching.rs`, replace each `todo!()`, then run `cargo test -p exercises enums_and_pattern_matching` (from `09-rust/code`) until all five tests pass. Reference solutions: `09-rust/code/solutions/src/enums_and_pattern_matching.rs`.

### Exercise 1 — area of a shape (easy)

`area(shape: &Shape) -> f64` for `Circle(radius)`, `Rect { width, height }` and `Triangle(base, height)`.

<details><summary>Solution</summary>

```rust
pub fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(radius) => std::f64::consts::PI * radius * radius,
        Shape::Rect { width, height } => width * height,
        Shape::Triangle(base, height) => 0.5 * base * height,
    }
}
```
One arm per variant; the compiler would refuse the function if one were missing.
</details>

### Exercise 2 — classify a number (easy)

`classify(n: i32) -> &'static str`: `"negative"`, `"zero"`, `"even"` or `"odd"`.

<details><summary>Solution</summary>

```rust
pub fn classify(n: i32) -> &'static str {
    match n {
        i32::MIN..=-1 => "negative",
        0 => "zero",
        x if x % 2 == 0 => "even",
        _ => "odd",
    }
}
```
The guard handles "even"; whatever is left (positive and odd) falls to `_`.
</details>

### Exercise 3 — safe divide (medium)

`safe_divide(a: i32, b: i32) -> Option<i32>`: `None` when `b` is 0.

<details><summary>Solution</summary>

```rust
pub fn safe_divide(a: i32, b: i32) -> Option<i32> {
    if b == 0 { None } else { Some(a / b) }
}
```
The type of the return value now tells callers that dividing can fail.
</details>

### Exercise 4 — parse a pair (medium)

`parse_pair(s: &str) -> Option<(i32, i32)>`: `"3,4"` gives `Some((3, 4))`, spaces around the numbers are allowed, anything else gives `None`.

<details><summary>Solution</summary>

```rust
pub fn parse_pair(s: &str) -> Option<(i32, i32)> {
    let (left, right) = s.split_once(',')?;
    let (Ok(a), Ok(b)) = (left.trim().parse(), right.trim().parse()) else {
        return None;
    };
    Some((a, b))
}
```
The compiler infers `i32` for both parses from the return type. `let … else` keeps the success path unindented.
</details>

### Exercise 5 — sum until zero (hard)

`sum_until_zero(stack: Vec<i32>) -> i32`: pop numbers off the **end** of the vector and add them; stop at the first `0` popped or when the vector is empty.

<details><summary>Solution</summary>

```rust
pub fn sum_until_zero(mut stack: Vec<i32>) -> i32 {
    let mut total = 0;
    while let Some(top) = stack.pop() {
        if top == 0 {
            break;
        }
        total += top;
    }
    total
}
```
`pop` returns `Option<i32>`; `while let` ends by itself when it returns `None`. For `[0, 4, 5]` the pops are 5, 4, 0, so the sum is 9.
</details>

## Recap

- An `enum` is one type with several variants; each variant may carry its own data.
- Rust has no null: `Option<T>` (`Some`/`None`) puts "might be missing" into the type, and `Result<T, E>` does the same for "might fail".
- `match` must cover every case (E0004); arms are tried top to bottom.
- Patterns can bind data, use ranges and `|`, bind with `@`, and add `if` guards.
- `if let`, `let … else`, `while let` and `matches!` are shorthand for one-pattern matches; the `else` of `let … else` must diverge.
- Prefer explicit variants over `_` where the code should react to new variants.

## Go deeper

- [The Rust Book — 6. Enums and Pattern Matching](https://doc.rust-lang.org/book/ch06-00-enums.html) — defining enums, `Option`, `match`, `if let`.
- [The Rust Book — 19. Patterns and Matching](https://doc.rust-lang.org/book/ch19-00-patterns.html) — every pattern form, including guards and `@`.
- [Rust by Example — Enums](https://doc.rust-lang.org/rust-by-example/custom_types/enum.html) — runnable enum examples.
- [Rust by Example — Flow control: match](https://doc.rust-lang.org/rust-by-example/flow_control/match.html) — destructuring tuples, enums, structs and guards.
- [std docs — Option](https://doc.rust-lang.org/std/option/enum.Option.html) — every method (`map`, `unwrap_or`, `ok_or`, …).
- [Rust error index — E0004](https://doc.rust-lang.org/error_codes/E0004.html) — the non-exhaustive match error.
- [Rust error index — E0308](https://doc.rust-lang.org/error_codes/E0308.html) — mismatched types (the `let … else` case).

**Next:** [lesson 10 — Collections](10_collections.md).
