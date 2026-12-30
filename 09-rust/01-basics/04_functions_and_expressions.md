# Functions and expressions — everything is a value, and the last line is the answer

**09 · Rust › Basics · Lesson 04** · ~75 min · Level: Core · Prerequisites: [Lesson 02 — Variables, types and mutability](02_variables_types_and_mutability.md), [Lesson 03 — Compound types and strings](03_compound_types_and_strings_intro.md) · updated: 2026-11-11

> **Run the example:** `cargo run -p examples --bin 04_functions_and_expressions` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises functions_and_expressions` · solutions in `code/solutions/src/functions_and_expressions.rs` (`cargo test -p solutions`)

## What you'll learn

- Write functions with typed parameters and a return type, and call them.
- Tell **statements** from **expressions**, and say why that distinction decides what a function returns.
- Use the rule "the last expression, without a semicolon, is the return value" — and read the error you get when you add the semicolon.
- Use blocks `{ … }` as expressions, and `return` for early exits.
- Explain the unit type `()` and the never type `!`.
- Document functions with `///` doc comments.

## Big picture

In Python a function returns a value only when it reaches a `return` statement; otherwise it returns `None`. Rust is built around a different idea: **almost everything is an expression** — a piece of code that *produces a value*. A function body is a block, a block's value is its last expression, and so a function usually returns simply by *ending with a value*.

An analogy: think of a recipe card. In Python's style, the last step says "RETURN: hand over the dish". In Rust's style, the card simply *ends* with the dish on the plate — whatever you finish with is what you serve. A step that ends with a semicolon is a "do this" step (it consumes its result); a step with no semicolon at the end is "and this is the result".

| | Python | Rust |
|---|---|---|
| Define | `def add(a, b):` | `fn add(a: i32, b: i32) -> i32 {` |
| Parameter types | optional hints | **required** |
| Return type | optional hint | required (unless it returns nothing) |
| Return a value | `return a + b` | `a + b` (last line, no `;`) — or `return a + b;` |
| Returns nothing | `None` | `()` (unit) |
| Default / keyword arguments | yes | **no**; no overloading either |
| Define after use | `def` must run before the call | order does not matter |

## 1. Defining and calling functions

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn area(width: f64, height: f64) -> f64 {
    width * height
}

fn min_max(a: i32, b: i32) -> (i32, i32) {
    if a < b { (a, b) } else { (b, a) }
}

println!("add(2, 3) = {}", add(2, 3));
println!("area(3.0, 4.5) = {}", area(3.0, 4.5));
println!("min_max(9, 4) = {:?}", min_max(9, 4));
println!("defined AFTER main, called from main: {}", defined_later(5));
```

```text
  add(2, 3) = 5
  area(3.0, 4.5) = 13.5
  min_max(9, 4) = (4, 9)
  defined AFTER main, called from main: 25
```

**What just happened:**
- `fn name(parameter: Type, …) -> ReturnType { body }` is the whole syntax. Every parameter needs a type; the arrow `->` introduces the return type. Rust's naming style is `snake_case` for functions and variables, as in Python.
- Two numbers go in, one comes out. A function can return **several values** by returning a tuple: `min_max` returns `(i32, i32)` ([lesson 03](03_compound_types_and_strings_intro.md)).
- `defined_later` is written *below* `main` in the file and still works: Rust reads the whole file before compiling, so order of definition is irrelevant. (In Python, calling a function before its `def` has run is a `NameError`.)
- The body of `min_max` is a single `if … else …` that produces a value, with no `return`. We will meet `if` fully in [lesson 05](05_control_flow.md); here it just shows that `if` is an expression.

```mermaid
flowchart LR
    sig["fn area(width: f64, height: f64) -> f64"] --> parts
    subgraph parts["anatomy of a function"]
        direction TB
        n["name: area"]
        p["parameters: width and height,<br/>each with a type"]
        r["return type after the arrow: f64"]
        b["body: a block whose last expression<br/>is the returned value"]
    end
```

The compiler checks every call against this signature. Forgetting a parameter type or an argument is a compile error, not a runtime surprise:

```rust
fn double(x) -> i32 {
    x * 2
}

fn main() {
    println!("{}", double(4));
}
```

```text
error: expected one of `:`, `@`, or `|`, found `)`
 --> src/main.rs:1:12
  |
1 | fn double(x) -> i32 {
  |            ^ expected one of `:`, `@`, or `|`
  |
help: if this is a parameter name, give it a type
  |
1 | fn double(x: TypeName) -> i32 {
  |            ++++++++++
help: if this is a type, explicitly ignore the parameter name
  |
1 | fn double(_: x) -> i32 {
  |           ++
```

**How to read it:** the parser found `x` and expected a `:` and a type. The first `help:` is what you want: a parameter needs a type. And wrong argument counts:

```rust
fn area(width: f64, height: f64) -> f64 {
    width * height
}

fn main() {
    println!("{}", area(3.0));
}
```

```text
error[E0061]: this function takes 2 arguments but 1 argument was supplied
 --> src/main.rs:6:20
  |
6 |     println!("{}", area(3.0));
  |                    ^^^^----- argument #2 of type `f64` is missing
  |
note: function defined here
 --> src/main.rs:1:4
  |
1 | fn area(width: f64, height: f64) -> f64 {
  |    ^^^^             -----------
help: provide the argument
  |
6 |     println!("{}", area(3.0, /* f64 */));
  |                            +++++++++++
```

**How to read it:** Rust has no default arguments, so every call must supply every argument; the compiler points to the missing one and to the definition.

## 2. Statements and expressions

This is *the* concept of the lesson.

- A **statement** performs an action and produces **no value**. `let y = 6;` is a statement. A function definition is also an item, not a value.
- An **expression** evaluates to a **value**. `5`, `a + b`, `add(2, 3)`, `if … else …` and a `{ … }` block are all expressions.

Putting a semicolon after an expression turns it into a statement: "evaluate it and throw the result away". That is why this fails:

```rust
fn main() {
    let x = (let y = 6);
    println!("{x}");
}
```

```text
error: expected expression, found `let` statement
 --> src/main.rs:2:14
  |
2 |     let x = (let y = 6);
  |              ^^^
  |
  = note: only supported directly in conditions of `if` and `while` expressions
```

(The compiler also prints an unrelated warning about the parentheses, left out here.) **How to read it:** `let y = 6` is a statement, so it has no value that `x` could receive. In C or Python-with-walrus you can write `x = (y = 6)`; in Rust you cannot.

### Blocks are expressions

A block `{ … }` runs its statements in order, then yields the value of its **last expression**, if it has one without a trailing semicolon:

```rust
let y = {
    let x = 3;      // a statement inside the block
    x + 1           // the block's value: no semicolon
};
println!("the block evaluated to {y}");

let with_semicolon = {
    let x = 3;
    log(&format!("x is {x}"));   // ends with `;`, so the block has no value
};
println!("with a semicolon the block is {with_semicolon:?}");
```

```text
  the block evaluated to 4
    [log] x is 3
  with a semicolon the block is ()
```

**What just happened:** the first block ends in `x + 1` with no semicolon, so `y` is `4`. The second block ends in a statement (a call followed by `;`), so it has no value, and the variable receives `()` — the **unit** value, printed as `()`. Blocks also give `let` a private workspace: `x` exists only inside the braces.

```mermaid
flowchart TD
    start["enter block"] --> st["run each statement, in order<br/>(each ends with ;)"]
    st --> last{"Is the final line an<br/>expression WITHOUT ;"}
    last -->|yes| val["the block's value is that expression"]
    last -->|"no, it ends with ;"| unit["the block's value is ()"]
```

## 3. The last expression is the return value

Because a function body is a block, **the last expression, with no semicolon, is what the function returns**. Adding a semicolon is the most common mistake for Python programmers:

```rust
fn plus_one(x: i32) -> i32 {
    x + 1;
}

fn main() {
    println!("{}", plus_one(5));
}
```

```text
error[E0308]: mismatched types
 --> src/main.rs:1:24
  |
1 | fn plus_one(x: i32) -> i32 {
  |    --------            ^^^ expected `i32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
2 |     x + 1;
  |          - help: remove this semicolon to return this value
```

**How to read it:** the declared return type is `i32`, but because of the semicolon the body ends with a statement, so it "implicitly returns `()`". The compiler even points at the semicolon to remove. Whenever you see "expected `T`, found `()`" in a function, look for a stray semicolon on the last line.

## 4. Early `return`

`return value;` leaves the function immediately, from anywhere — useful for special cases at the top:

```rust
fn safe_divide(a: i32, b: i32) -> i32 {
    if b == 0 {
        return 0;     // early exit
    }
    a / b             // the normal result
}

println!("safe_divide(10, 2) = {}", safe_divide(10, 2));
println!("safe_divide(10, 0) = {}", safe_divide(10, 0));
```

```text
  safe_divide(10, 2) = 5
  safe_divide(10, 0) = 0
```

**What just happened:** with `b == 0` the `return` runs and the function ends; the division never happens. Otherwise the last line is the result. The usual Rust style: use `return` for **early exits**, and end with a plain expression for the main result — rather than writing `return` on the last line too. (Integer division by zero would panic, which is what the early return prevents.)

## 5. Unit `()` and the never type `!`

A function with no `->` returns **`()`** (unit), the empty tuple. Python returns `None` in that case.

```rust
fn log(message: &str) {
    println!("    [log] {message}");
}

let result = log("hello");
println!("log returned {result:?}");
```

```text
    [log] hello
  log returned ()
```

A function that **never returns** — it always panics, or loops forever — has the **never type**, written `!`. It fits anywhere, because code after it cannot run:

```rust
fn give_up(reason: &str) -> ! {
    panic!("giving up: {reason}")
}

fn checked(value: i32, allowed: bool) -> i32 {
    if allowed { value } else { give_up("not allowed") }
}

println!("checked(7, true) = {}", checked(7, true));
```

```text
  checked(7, true) = 7
```

**What just happened:** both branches of `if` must have the same type: `value` is `i32` and `give_up(..)` is `!`, which counts as "any type", so the whole `if` is an `i32`. `panic!` is the macro that stops the program with a message (like raising an exception you never catch); later lessons handle errors more gracefully.

## 6. Mutable parameters, and functions as values

Parameters are variables, so they are **immutable** unless you write `mut`. A `mut` parameter changes only the function's own local copy (for plain numbers):

```rust
fn count_down(mut n: u32) -> u32 {
    while n > 3 {
        n -= 1;
    }
    n
}

println!("count_down(10) = {}", count_down(10));
```

```text
  count_down(10) = 3
```

(`while` is [lesson 05](05_control_flow.md).) The caller's variable is unaffected: passing a number copies it, as [lesson 06](06_ownership.md) will explain. Functions are also **values**: you can store one in a variable or pass it to another function; its type is written `fn(i32, i32) -> i32`:

```rust
let operation: fn(i32, i32) -> i32 = add;
println!("operation(10, 20) = {}", operation(10, 20));
```

```text
  operation(10, 20) = 30
```

This is the same as passing a function around in Python. A later lesson extends the idea to closures (functions that capture variables).

## 7. Comments and doc comments

```rust
// A normal comment: ignored by the compiler.

/// A doc comment: describes the item below it. Shown by `cargo doc`
/// and by editors when you hover over the function.
fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

- `//` starts an ordinary comment.
- `///` starts a **doc comment** attached to the next item (it is Markdown). It is Rust's counterpart to a Python docstring, but it sits **above** the function rather than inside it.
- `//!` documents the *enclosing* item and is used at the top of a file or module — the exercise files in this course start with `//!` lines.
- `cargo doc --open` builds HTML documentation from these comments, as the standard library's docs are built. A later lesson shows that code examples inside doc comments are even run as tests.

## From Python

```python
# Python
def add(a, b):
    return a + b

def safe_divide(a, b):
    if b == 0:
        return 0
    return a // b

def log(message):
    print(f"[log] {message}")      # returns None

y = (lambda: (x := 3) + 1)()       # blocks are not expressions in Python
```

```rust
// Rust
fn add(a: i32, b: i32) -> i32 {
    a + b                           // no `return`, no `;`
}

fn safe_divide(a: i32, b: i32) -> i32 {
    if b == 0 {
        return 0;
    }
    a / b
}

fn log(message: &str) {             // returns () — no arrow needed
    println!("[log] {message}");
}

let y = {                           // a block IS an expression
    let x = 3;
    x + 1
};
```

| Python | Rust | Note |
|---|---|---|
| `def f(a, b):` | `fn f(a: i32, b: i32) -> i32` | types required in the signature |
| `return x` | `x` (last line) or `return x;` | the last expression, no semicolon, is the value |
| falls off the end → `None` | falls off the end → `()` | a semicolon on the last line discards the value |
| `def f(a, b=10)` | not possible | pass every argument; use separate functions or a struct |
| `f(b=2, a=1)` | not possible | arguments are positional only |
| `*args`, `**kwargs` | not possible | pass a slice, a `Vec` or a struct |
| two functions, same name | not possible | no overloading |
| `x = 1 if c else 2` | `let x = if c { 1 } else { 2 };` | `if` is an expression |
| docstring inside the function | `///` above the function | Markdown, rendered by `cargo doc` |
| call before `def` runs → error | order does not matter | the compiler sees the whole file |

**The mental-model shift.** In Python, "statement" and "value" are mostly separate worlds: `if` and `for` are statements, and only `return` gives a value back. In Rust, `if`, `match` and blocks all produce values, and the semicolon is the switch between "use this value" and "discard it". Once that clicks, much Rust code reads like a chain of values flowing out of the last line of each block.

## Visualize it

The two diagrams that matter:
- The **function anatomy** diagram (section 1): name, typed parameters, return type, body.
- The **block** flowchart (section 2): statements run in order, and the last line decides whether the block has a value or is `()`.

Reading the block diagram: the semicolon is the whole difference between `x + 1` (a value that flows out of the block) and `x + 1;` (a value that is computed and thrown away, leaving `()`). If a function complains that it expected `i32` but found `()`, trace the last line through this diagram.

## Common mistakes

- **A semicolon on the last line of a function (E0308).** The body then returns `()`. → Remove the semicolon from the line that should be returned (section 3).
- **Missing parameter types.** `fn double(x)` does not parse. → Write `fn double(x: i32)`.
- **Wrong number of arguments (E0061).** Rust has no default or keyword arguments. → Pass everything, in order.
- **Putting `return` on the last line out of habit.** It works, but it is unidiomatic, and clippy will say so. → End with the expression; save `return` for early exits.
- **Writing `let` inside an expression position** (`let x = (let y = 6);`). → `let` is a statement; use a block expression `{ let y = 6; y }` instead.
- **Forgetting that a function's return type must match every path.** If one branch returns `i32` and another `&str`, the compiler complains ([lesson 05](05_control_flow.md)). → Make all branches the same type.
- **Using `lambda`-style one-liners to avoid a function.** Closures exist but are a later topic. → Write a small named function first.
- **Modifying a parameter without `mut`.** Parameters are immutable. → Add `mut` to the parameter (and remember it changes only the local copy).
- **Expecting a function defined below `main` to need a forward declaration.** It does not.

## Interview corner

**Q1. What is the difference between a statement and an expression in Rust?**

<details><summary>Answer</summary>

An expression evaluates to a value (`1 + 2`, `f(x)`, `if … { a } else { b }`, a `{}` block). A statement performs an action and has no value (`let x = 5;`, or any expression followed by a semicolon). Rust's grammar is expression-oriented, so most constructs, including `if`, `match` and blocks, can be used where a value is expected.
</details>

**Q2. What does this function return, and will it compile? `fn f(x: i32) -> i32 { x + 1; }`**

<details><summary>Answer</summary>

It does not compile (E0308, mismatched types: expected `i32`, found `()`). The semicolon turns `x + 1` into a statement, so the body's last element is not an expression and the function implicitly returns `()`. Removing the semicolon fixes it.
</details>

**Q3. When do you use `return` in Rust?**

<details><summary>Answer</summary>

For early exits — leaving the function from the middle of its body or from inside a loop. The normal result is written as the final expression of the body without `return` and without a semicolon.
</details>

**Q4. What is `()`, and what is `!`?**

<details><summary>Answer</summary>

`()` is the unit type with exactly one value, also written `()`; it is what functions with no declared return type, and blocks ending in a statement, evaluate to. `!` is the never type, for expressions that never produce a value (`panic!`, `loop {}` without `break`, `return`, `std::process::exit`); it can be coerced into any other type.
</details>

**Q5. Does Rust support default arguments, keyword arguments or function overloading?**

<details><summary>Answer</summary>

No to all three. Alternatives: separate functions with different names, `Option` parameters, a struct of settings, or the builder pattern (a later lesson). The benefit is that every call site is unambiguous and the signature fully describes how to call the function.
</details>

**Q6. Why can a Rust function be called before it is defined in the file?**

<details><summary>Answer</summary>

Because items (functions, structs, constants) are collected from the whole module before the function bodies are type-checked, so their order in the file does not matter. Python, by contrast, binds the name `def` creates only when that line executes.
</details>

## Exercises

Open `09-rust/code/exercises/src/functions_and_expressions.rs`, replace each `todo!()` and run `cargo test -p exercises functions_and_expressions` (from `09-rust/code`) until all five tests pass. An unsolved exercise fails with "not yet implemented" — by design. Reference solutions: `09-rust/code/solutions/src/functions_and_expressions.rs` and below.

### Exercise 1 — plus one (easy)

`plus_one(x: i32) -> i32`: return `x + 1`. Mind the semicolon.

<details><summary>Solution</summary>

```rust
pub fn plus_one(x: i32) -> i32 {
    x + 1
}
```
With `x + 1;` the build fails with E0308 as shown in section 3.
</details>

### Exercise 2 — clamp (easy)

`clamp_to_range(value: i32, low: i32, high: i32) -> i32`: return `low` if `value` is below it, `high` if above it, otherwise `value`.

<details><summary>Solution</summary>

```rust
pub fn clamp_to_range(value: i32, low: i32, high: i32) -> i32 {
    if value < low {
        return low;
    }
    if value > high {
        return high;
    }
    value
}
```
Two early returns handle the special cases; the plain `value` at the end is the normal result.
</details>

### Exercise 3 — FizzBuzz word (medium)

`fizzbuzz_word(n: u32) -> String`: `"FizzBuzz"` for multiples of 15, `"Fizz"` for multiples of 3, `"Buzz"` for multiples of 5, otherwise the number as text (`14` → `"14"`).

<details><summary>Solution</summary>

```rust
pub fn fizzbuzz_word(n: u32) -> String {
    if n.is_multiple_of(15) {
        "FizzBuzz".to_string()
    } else if n.is_multiple_of(3) {
        "Fizz".to_string()
    } else if n.is_multiple_of(5) {
        "Buzz".to_string()
    } else {
        n.to_string()
    }
}
```
The whole `if … else if … else` chain is one expression and every branch is a `String`, so it is the function's value. Order matters: test 15 first. (`n % 15 == 0` works too; recent clippy versions suggest `is_multiple_of` for unsigned numbers.)
</details>

### Exercise 4 — discounted total (medium)

`discounted_total(price: f64, quantity: u32, discount_percent: f64) -> f64`: `discounted_total(10.0, 3, 10.0)` is `27.0`. Write a small private helper function and call it.

<details><summary>Solution</summary>

```rust
fn subtotal(price: f64, quantity: u32) -> f64 {
    price * quantity as f64
}

pub fn discounted_total(price: f64, quantity: u32, discount_percent: f64) -> f64 {
    subtotal(price, quantity) * (1.0 - discount_percent / 100.0)
}
```
`quantity as f64` converts the count so it can be multiplied with a float ([lesson 02](02_variables_types_and_mutability.md)). Splitting out `subtotal` shows that functions compose and that order of definition does not matter.
</details>

### Exercise 5 — greatest common divisor (hard)

`gcd(a: u64, b: u64) -> u64`: Euclid's algorithm as a recursive function — `gcd(a, 0)` is `a`, otherwise `gcd(b, a % b)`. `gcd(12, 18)` is `6`.

<details><summary>Solution</summary>

```rust
pub fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}
```
A function may call itself; the `if` expression is the entire body. Each call makes the second number smaller, so the recursion ends.
</details>

## Recap

- `fn name(param: Type, …) -> ReturnType { … }`: parameters and return types are mandatory in the signature; no defaults, keywords or overloading.
- **Expressions** produce values; **statements** do not. A semicolon turns an expression into a statement.
- A block's value is its last expression without a semicolon; a function body is a block, so that is the return value.
- "expected `T`, found `()`" on a function almost always means a stray semicolon on the last line.
- `return` is for early exits; `()` is "no value"; `!` is "never returns".
- Parameters are immutable unless `mut`; functions are values of type `fn(A) -> B`.
- `///` documents the item below, `//!` the enclosing one; `cargo doc` renders them.

## Go deeper

- [The Rust Book — 3.3 Functions](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html) — parameters, statements vs expressions and return values.
- [Rust by Example — Functions](https://doc.rust-lang.org/rust-by-example/fn.html) — runnable function examples, including diverging functions (`!`).
- [Rust by Example — Expressions](https://doc.rust-lang.org/rust-by-example/expression.html) — blocks as expressions and the effect of the semicolon.
- [Rustlings — functions exercises](https://github.com/rust-lang/rustlings/tree/main/exercises/02_functions) — small broken functions to repair.
- [The Rust Reference — Statements and expressions](https://doc.rust-lang.org/reference/statements-and-expressions.html) — the precise rules behind section 2.
- [Rust error index — E0308](https://doc.rust-lang.org/error_codes/E0308.html) — "mismatched types", the error behind the stray semicolon.
- [Rust error index — E0061](https://doc.rust-lang.org/error_codes/E0061.html) — wrong number of arguments.

**Next:** [lesson 05 — Control flow](05_control_flow.md).
