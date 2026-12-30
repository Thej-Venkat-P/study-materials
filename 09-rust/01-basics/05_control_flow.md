# Control flow — `if`, loops and ranges that produce values

**09 · Rust › Basics · Lesson 05** · ~75 min · Level: Core · Prerequisites: [Lesson 02 — Variables, types and mutability](02_variables_types_and_mutability.md), [Lesson 04 — Functions and expressions](04_functions_and_expressions.md) · updated: 2026-11-12

> **Run the example:** `cargo run -p examples --bin 05_control_flow` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises control_flow` · solutions in `code/solutions/src/control_flow.rs` (`cargo test -p solutions`)

## What you'll learn

- Write `if` / `else if` / `else` and use `if` as an **expression** that produces a value.
- Choose between `loop`, `while` and `for`, and say what each is best at.
- Build ranges (`0..5`, `1..=5`) and combine them with `.rev()`, `.step_by()` and `.enumerate()`.
- Use `break` with a value, `continue`, and **loop labels** to leave nested loops.
- Read the compiler errors for a non-`bool` condition, mismatched `if` branches and a non-exhaustive `match`.
- Write a first `match` over numbers and ranges (the full story is [lesson 09](09_enums_and_pattern_matching.md)).

## Big picture

Control flow decides **which code runs, and how many times**. Python programmers already know the ideas — `if`, `while`, `for`, `break`, `continue`. Rust keeps all of them, and makes three changes that matter:

1. `if` is an **expression** ([lesson 04](04_functions_and_expressions.md)): it produces a value, so it replaces Python's `x if c else y`.
2. The condition must be a real `bool`. There is no "truthy" or "falsy": `if 0` and `if ""` do not compile.
3. `for` loops over anything that can produce a sequence of items (an *iterator*), and the most common source is a **range**.

An analogy: a road with signposts. `if` is a fork with two signs, `while` is a roundabout you leave when a condition fails, and `for` is a conveyor belt that hands you one item at a time until it is empty. `loop` is a roundabout with no exit sign — you must put a `break` somewhere.

| Need | Python | Rust |
|---|---|---|
| Choose one of two values | `x = a if c else b` | `let x = if c { a } else { b };` |
| Repeat while a condition holds | `while cond:` | `while cond { … }` |
| Repeat until I say stop | `while True:` | `loop { … }` |
| Visit each item | `for x in items:` | `for x in items { … }` |
| Count | `for i in range(5)` | `for i in 0..5` |
| Several-way choice | `match` (3.10+) | `match` (exhaustive) |

## 1. `if` as a statement and as an expression

The condition has **no parentheses** and the branches **always use braces**:

```rust
let temperature = 31;
let feel = if temperature > 30 { "hot" } else { "mild" };
println!("  {temperature} degrees feels {feel}");

let grade = |score: u32| {
    if score >= 90 {
        'A'
    } else if score >= 80 {
        'B'
    } else {
        'C'
    }
};
println!("  grades: {} {} {}", grade(95), grade(85), grade(40));
```

```text
  31 degrees feels hot
  grades: A B C
```

**What just happened:**
- `if temperature > 30 { "hot" } else { "mild" }` is one expression. Its value is the last expression of whichever branch ran (no semicolon — [lesson 04](04_functions_and_expressions.md)), and `let` stores it in `feel`. This is Rust's version of Python's conditional expression.
- `grade` is a **closure** (a small unnamed function stored in a variable; a later lesson explains them). Treat it as a function for now. Its body is only an `if … else if … else` chain, and because the chain is the last expression, it is the returned value.
- Every branch must produce the **same type**: all `char` here. That rule is the subject of the next two errors.

### The condition must be a `bool`

```rust
fn main() {
    let count = 3;
    if count {
        println!("non-zero");
    }
}
```

```text
error[E0308]: mismatched types
 --> l05_ifint.rs:3:8
  |
3 |     if count {
  |        ^^^^^ expected `bool`, found integer
```

**How to read it:** `expected bool, found integer`. Python would treat `3` as true. Rust refuses to guess what "true" means for a number, a string or a list; write the comparison you mean: `if count != 0`.

### All branches must have the same type

```rust
fn main() {
    let raining = true;
    let advice = if raining { "umbrella" } else { 0 };
    println!("{advice}");
}
```

```text
error[E0308]: `if` and `else` have incompatible types
 --> l05_ifbranches.rs:3:51
  |
3 |     let advice = if raining { "umbrella" } else { 0 };
  |                               ----------          ^ expected `&str`, found integer
  |                               |
  |                               expected because of this
```

**How to read it:** the first branch fixed the type as `&str`; the second branch produced an integer. The compiler must know the type of `advice` at compile time, so one `if` cannot yield a string in one branch and a number in the other (Python would happily do it).

### An `if` without `else` has no value

```rust
fn main() {
    let n = 7;
    let label = if n % 2 == 0 { "even" };
    println!("{label}");
}
```

```text
error[E0317]: `if` may be missing an `else` clause
 --> l05_noelse.rs:3:17
  |
3 |     let label = if n % 2 == 0 { "even" };
  |                 ^^^^^^^^^^^^^^^^------^^
  |                 |               |
  |                 |               found here
  |                 expected `&str`, found `()`
  |
  = note: `if` expressions without `else` evaluate to `()`
  = help: consider adding an `else` block that evaluates to the expected type
```

**How to read it:** when the condition is false and there is no `else`, the `if` must still evaluate to *something*, and that something is `()` (the unit value from lesson 04). `()` is not a `&str`, hence the error. A plain `if` *statement* that does not use its value is fine without `else`.

```mermaid
flowchart TD
    c{"condition: a bool"} -->|true| a["if-block: last expression is the value"]
    c -->|false| e{"is there an else?"}
    e -->|yes| b["else-block: must have the SAME type"]
    e -->|no| u["value is ()"]
```

## 2. `loop`: repeat until you `break`

`loop` repeats forever until it meets `break`. Its special power: **`break` can carry a value**, and then the whole `loop` is an expression:

```rust
let mut tries = 0;
let found = loop {
    tries += 1;
    if tries * tries > 50 {
        break tries; // the loop evaluates to this value
    }
};
println!("  first number whose square exceeds 50: {found}");
```

```text
  first number whose square exceeds 50: 8
```

**What just happened:** `tries` counts 1, 2, 3, … The first time `tries * tries` exceeds 50 is `8 * 8 = 64` (`7 * 7 = 49` does not). `break tries;` ends the loop and hands `8` to `found`. Python has no equivalent: you would assign to a variable and then `break`.

Only `loop` can break with a value. For `while` and `for` the loop might end without ever reaching a `break` (the condition simply becomes false), so there would be no value to return:

```rust
fn main() {
    let mut i = 0;
    let r = while i < 3 {
        i += 1;
        if i == 2 {
            break i;
        }
    };
    println!("{r:?}");
}
```

```text
error[E0571]: `break` with value from a `while` loop
 --> l05_breakval.rs:6:13
  |
3 |     let r = while i < 3 {
  |             ----------- you can't `break` with a value in a `while` loop
...
6 |             break i;
  |             ^^^^^^^ can only break with a value inside `loop` or breakable block
```

## 3. `while`: repeat while a condition holds

```rust
let mut n = 27u32;
let mut steps = 0;
while n != 1 {
    n = if n.is_multiple_of(2) { n / 2 } else { 3 * n + 1 };
    steps += 1;
}
println!("  Collatz steps from 27 down to 1: {steps}");
```

```text
  Collatz steps from 27 down to 1: 111
```

**What just happened:** this is the "Collatz" game: halve an even number, otherwise triple it and add one; it is famously believed (but not proved) to always reach 1. Starting from 27 it takes 111 steps. Notice the nested `if` *expression* on the right of `n =`: no temporary variable is needed. `n.is_multiple_of(2)` is a standard-library method on unsigned integers that answers "is `n` divisible by 2?" (`n % 2 == 0` also works, but clippy, Rust's linter, prefers the method form for unsigned numbers).

Use `while` when you **do not know in advance** how many repetitions you need.

## 4. `for` and ranges

`for` takes any value that can hand out items one at a time. The most common source is a **range**:

| Range | Items | Python |
|---|---|---|
| `0..5` | 0, 1, 2, 3, 4 (end **excluded**) | `range(0, 5)` |
| `1..=5` | 1, 2, 3, 4, 5 (end **included**) | `range(1, 6)` |
| `(1..=5).rev()` | 5, 4, 3, 2, 1 | `range(5, 0, -1)` |
| `(0..=10).step_by(2)` | 0, 2, 4, 6, 8, 10 | `range(0, 11, 2)` |

```rust
let mut exclusive = Vec::new();
for i in 0..5 {
    exclusive.push(i);
}
let inclusive: Vec<i32> = (1..=5).collect();
let countdown: Vec<i32> = (1..=5).rev().collect();
let evens: Vec<i32> = (0..=10).step_by(2).collect();
println!("  0..5      -> {exclusive:?}");
println!("  1..=5     -> {inclusive:?}");
println!("  rev       -> {countdown:?}");
println!("  step_by 2 -> {evens:?}");
println!("  len of 3..8 = {}, empty 5..5 = {}", (3..8).len(), (5..5).is_empty());
```

```text
  0..5      -> [0, 1, 2, 3, 4]
  1..=5     -> [1, 2, 3, 4, 5]
  rev       -> [5, 4, 3, 2, 1]
  step_by 2 -> [0, 2, 4, 6, 8, 10]
  len of 3..8 = 5, empty 5..5 = true
```

**What just happened:**
- `0..5` and `1..=5` are values of their own. `a..b` excludes `b`; `a..=b` includes it. The "half-open" form means `0..n` has exactly `n` items and `a..b` has `b - a`.
- `.collect()` gathers the items into a `Vec` (a growable list, [lesson 10](10_collections.md)); the type annotation `Vec<i32>` tells it what to build.
- `.rev()` runs a range backwards and `.step_by(n)` takes every n-th item. They are **methods on the range**, so a descending loop is `(1..=5).rev()`, not `5..1`.
- `3..8` has 5 items, and `5..5` is empty. A range whose start is above its end is also empty, not reversed: `for i in 5..1 { … }` runs zero times and `(5..1).collect::<Vec<i32>>()` is `[]`. (The same as `range(5, 1)` in Python.)

### Looping over a collection

```rust
let words = ["rust", "python", "c"];
for word in words {
    println!("  {word} has {} letters", word.len());
}
for (index, word) in words.iter().enumerate() {
    println!("  #{index}: {word}");
}
```

```text
  rust has 4 letters
  python has 6 letters
  c has 1 letters
  #0: rust
  #1: python
  #2: c
```

**What just happened:** `for word in words` visits each item of the array ([lesson 03](03_compound_types_and_strings_intro.md)). To get the position as well, call `.iter().enumerate()`, which yields `(index, item)` pairs that the `for` pattern `(index, word)` unpacks — exactly like Python's `for index, word in enumerate(words)`. (`.iter()` borrows the items instead of consuming them; lessons 06 and 07 explain why that matters.)

Choose `for` whenever you are visiting items or counting — it cannot run off the end or forget to increment a counter.

## 5. `break`, `continue` and labels

`break` leaves the loop; `continue` skips to the next round:

```rust
let mut odd_sum = 0;
for i in 1..=9 {
    if i % 2 == 0 {
        continue;
    }
    odd_sum += i;
}
println!("  sum of odd numbers up to 9: {odd_sum}");
```

```text
  sum of odd numbers up to 9: 25
```

**What just happened:** for even `i`, `continue` jumps back to the top; only odd values are added: 1 + 3 + 5 + 7 + 9 = 25.

By default `break` and `continue` affect the **innermost** loop. To leave an outer loop, give it a **label** — a name starting with an apostrophe — and name it in the `break`:

```rust
let mut pair = None;
'outer: for a in 1..10 {
    for b in a..10 {
        if a * b == 42 {
            pair = Some((a, b));
            break 'outer; // leaves BOTH loops
        }
    }
}
println!("  first pair with product 42: {pair:?}");
```

```text
  first pair with product 42: Some((6, 7))
```

**What just happened:** the loops try `a = 1, b = 1..9`, then `a = 2`, and so on. The first product equal to 42 is `6 * 7`. Without the label, `break` would only end the inner loop and the outer loop would carry on. `Some((6, 7))` is an `Option` — "a value, or nothing" — Rust's replacement for `None`/a value in Python; [lesson 09](09_enums_and_pattern_matching.md) teaches it. The variable starts as `None` (no pair found) and is set when one is found. Python has no labels; you would use a flag variable, a function with `return`, or `for … else`.

```mermaid
flowchart TD
    s["'outer: for a in 1..10"] --> i["for b in a..10"]
    i --> t{"a * b == 42"}
    t -->|no| n["next b"]
    n --> i
    t -->|yes| f["pair = Some of (a, b)"]
    f --> x["break 'outer: leave BOTH loops"]
```

## 6. A first look at `match`

`match` compares one value with a list of **patterns** and runs the first arm that fits. It is also an expression:

```rust
for roll in [1, 4, 6, 9] {
    let text = match roll {
        1 => "one",
        2..=5 => "a few",
        6 => "six",
        _ => "something else",
    };
    println!("  roll {roll}: {text}");
}
```

```text
  roll 1: one
  roll 4: a few
  roll 6: six
  roll 9: something else
```

**What just happened:** each arm is `pattern => value,`. `1` matches one number, `2..=5` matches a whole inclusive range, and `_` is the **wildcard** that matches anything left. `roll = 4` fits the `2..=5` arm; `9` falls through to `_`. Python's `match` (3.10+) looks similar but does not demand that you cover every case. Rust does:

```rust
fn main() {
    let dice: u8 = 4;
    let name = match dice {
        1 => "one",
        2 => "two",
        3 => "three",
    };
    println!("{name}");
}
```

```text
error[E0004]: non-exhaustive patterns: `0_u8` and `4_u8..=u8::MAX` not covered
 --> l05_match.rs:3:22
  |
3 |     let name = match dice {
  |                      ^^^^ patterns `0_u8` and `4_u8..=u8::MAX` not covered
  |
  = note: the matched value is of type `u8`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern, a match arm with multiple or-patterns as shown, or multiple match arms
  |
6 ~         3 => "three",
7 ~         0_u8 | 4_u8..=u8::MAX => todo!(),
  |
```

**How to read it:** a `u8` can be 0 to 255. The arms cover 1, 2 and 3, so the compiler names exactly what is missing: `0` and `4` up to the maximum. Adding `_ => …` fixes it. This is called **exhaustiveness checking**, and it is one of Rust's best features: [lesson 09](09_enums_and_pattern_matching.md) shows how it protects you when you add a new variant to an `enum`.

## From Python

```python
# Python
label = "hot" if temp > 30 else "mild"

for i in range(5):            # 0..5
    print(i)
for i in range(1, 6):         # 1..=5
    print(i)
for i, word in enumerate(words):
    print(i, word)

while n != 1:
    n = n // 2 if n % 2 == 0 else 3 * n + 1

found = None
for a in range(1, 10):
    for b in range(a, 10):
        if a * b == 42:
            found = (a, b)
            break
    if found:
        break
```

```rust
// Rust
let label = if temp > 30 { "hot" } else { "mild" };

for i in 0..5 { println!("{i}"); }
for i in 1..=5 { println!("{i}"); }
for (i, word) in words.iter().enumerate() { println!("{i} {word}"); }

while n != 1 {
    n = if n.is_multiple_of(2) { n / 2 } else { 3 * n + 1 };
}

let mut found = None;
'outer: for a in 1..10 {
    for b in a..10 {
        if a * b == 42 {
            found = Some((a, b));
            break 'outer;
        }
    }
}
```

| Python | Rust | Note |
|---|---|---|
| `if x:` (truthy) | `if x != 0 {` | the condition must be `bool` |
| `a if c else b` | `if c { a } else { b }` | one construct, usable anywhere a value fits |
| `while True:` | `loop { … }` | `loop` can `break value` |
| `range(1, 6)` | `1..=5` | `..` excludes the end, `..=` includes it |
| `range(5, 0, -1)` | `(1..=5).rev()` | reverse is a method call |
| `range(0, 11, 2)` | `(0..=10).step_by(2)` | |
| `enumerate(xs)` | `xs.iter().enumerate()` | yields `(index, item)` |
| `for … else` | no equivalent | use a flag, a function, or a labelled `break` |
| `break` out of two loops | `break 'outer;` | labels start with `'` |
| `match` (3.10+) | `match` | in Rust all cases must be covered |
| `x := y` in a condition | `if let`, `while let` | [lesson 09](09_enums_and_pattern_matching.md) |

**The mental-model shift.** In Python, control-flow keywords are *statements* that you must combine with assignments to get a result (`x = …` in each branch, a flag plus `break`). In Rust they are *expressions*: `let x = if …`, `let x = loop { … break v; }`, `let x = match …`. The value flows out of the construct, which is why branches have to agree on a type.

## Visualize it

The three flow diagrams in this lesson answer three questions:
- The **`if` flowchart** (section 1): which branch runs, and what the value is when there is no `else`.
- The **labelled-break flowchart** (section 5): where each arrow goes when the product matches.
- A **picture of the ranges**:

```text
 0..5      0  1  2  3  4  |
 1..=5        1  2  3  4  5
 3..8                   3  4  5  6  7  |
 5..5      (nothing: start == end)
                              ^ '|' marks the excluded end
```

Reading the picture: `..` stops *before* its end, `..=` stops *on* it. For an index loop over a list of length `n`, `0..n` is the natural range, because the last valid index is `n - 1`. When a loop does the wrong number of rounds, an off-by-one in the choice of `..` versus `..=` is the first suspect.

Reading the flowcharts: a loop is a path that returns to an earlier node until a condition sends it elsewhere; a labelled `break` is a long arrow that jumps out through several loops at once.

## Common mistakes

- **Using a number or string as the condition (E0308).** Python's truthiness habit. → Write the comparison: `if n != 0`, `if !s.is_empty()`.
- **Putting parentheses around the condition.** `if (x > 3) {` compiles but the compiler warns that the parentheses are unnecessary. → `if x > 3 {`.
- **Forgetting the braces.** `if x > 3 println!(…)` is a syntax error; braces are always required. → Use `{ … }`, even for one line.
- **Branches of different types (E0308).** One branch gives `&str`, another an integer. → Make them the same type, or convert one.
- **Using `if` without `else` as a value (E0317).** → Add an `else` branch that produces the same type.
- **Writing `for i in 5..1` to count down.** The range is empty: the body never runs. → `for i in (1..5).rev()`.
- **Mixing up `..` and `..=`.** `1..5` stops at 4. → Use `1..=5` when the end should be included.
- **Using `break value` inside `while` or `for` (E0571).** → Only `loop` can return a value; otherwise assign to a variable declared before the loop.
- **Writing a `match` that misses cases (E0004).** → Cover every value, or add `_ => …` as the last arm.
- **Using `loop` without any `break` or `return` inside.** It never ends. → Check that some path leaves the loop.

## Interview corner

**Q1. How is `if` in Rust different from `if` in Python?**

<details><summary>Answer</summary>

Rust's `if` is an expression: it yields the value of the branch that ran, so `let x = if c { 1 } else { 2 };` works and replaces the ternary operator. The condition must be a `bool` (no truthiness), needs no parentheses, and the branches always need braces. If the `if` is used as a value, all branches must have the same type and an `else` is required.
</details>

**Q2. When would you use `loop` instead of `while true`?**

<details><summary>Answer</summary>

`loop` expresses "repeat until I break" directly, and it can return a value with `break value`, which makes it an expression. The compiler also knows that code after a `loop` with no `break` is unreachable, and that a `loop` without `break` has type `!` (never returns). `while true` gets none of those benefits (and rustc warns "denote infinite loops with `loop`").
</details>

**Q3. What is the difference between `0..5` and `0..=5`?**

<details><summary>Answer</summary>

`0..5` is half-open: 0, 1, 2, 3, 4 — it excludes the end and has 5 items. `0..=5` is inclusive: 0 to 5, six items. Half-open ranges are convenient for indexing because `0..len` visits exactly the valid indexes.
</details>

**Q4. How do you break out of two nested loops?**

<details><summary>Answer</summary>

Label the outer loop (`'outer: for …`) and write `break 'outer;` in the inner loop; `continue 'outer;` also works. Alternatives are to move the nested loops into a function and `return`, or to use a flag variable, but a label is shorter and clearer.
</details>

**Q5. Which loops can `break` with a value, and why?**

<details><summary>Answer</summary>

Only `loop` (and labelled blocks). `while` and `for` can finish without executing a `break` (the condition turns false or the iterator runs out), so there is no value to give the loop expression; they always evaluate to `()`. Trying it is error E0571.
</details>

**Q6. What does "exhaustive" mean for `match`, and why is it useful?**

<details><summary>Answer</summary>

Every possible value of the matched type must be covered by some arm, otherwise the program does not compile (E0004). If you later add a variant to an enum, every `match` on it that lacks a wildcard becomes a compile error, so you cannot forget to handle the new case.
</details>

**Q7. `for x in v` versus `for x in v.iter()` — what is the difference?**

<details><summary>Answer</summary>

`for x in v` consumes the collection and gives you the items by value (for a `Vec` it moves it, so `v` cannot be used afterwards); `v.iter()` borrows and gives you references, leaving `v` usable. Ownership and borrowing are covered in lessons 06 and 07. For arrays of simple copyable values such as numbers either form works.
</details>

## Exercises

Open `09-rust/code/exercises/src/control_flow.rs`, replace each `todo!()` and run `cargo test -p exercises control_flow` (from `09-rust/code`) until all five tests pass. An unsolved exercise fails with "not yet implemented" — by design. Reference solutions: `09-rust/code/solutions/src/control_flow.rs` and below.

### Exercise 1 — sign word (easy)

`sign_word(n: i32) -> &'static str`: return `"negative"`, `"zero"` or `"positive"`. Use an `if` chain as the body, with no `return`.

<details><summary>Solution</summary>

```rust
pub fn sign_word(n: i32) -> &'static str {
    if n < 0 {
        "negative"
    } else if n == 0 {
        "zero"
    } else {
        "positive"
    }
}
```
The chain is the last expression of the function, so it is the return value; every branch is a `&str`.
</details>

### Exercise 2 — sum to n (easy)

`sum_to(n: u32) -> u32`: the sum 1 + 2 + … + n, with `sum_to(0) == 0`. Use a `for` loop over a range.

<details><summary>Solution</summary>

```rust
pub fn sum_to(n: u32) -> u32 {
    let mut total = 0;
    for i in 1..=n {
        total += i;
    }
    total
}
```
`1..=n` includes `n`. For `n = 0` the range is empty, so `total` stays 0.
</details>

### Exercise 3 — Collatz steps (medium)

`collatz_steps(n: u64) -> u32`: how many steps until `n` reaches 1 (halve when even, otherwise `3n + 1`)? `collatz_steps(6)` is 8 and `collatz_steps(1)` is 0. Use `while`.

<details><summary>Solution</summary>

```rust
pub fn collatz_steps(mut n: u64) -> u32 {
    let mut steps = 0;
    while n != 1 {
        n = if n.is_multiple_of(2) { n / 2 } else { 3 * n + 1 };
        steps += 1;
    }
    steps
}
```
The parameter is `mut` because the loop changes it ([lesson 04](04_functions_and_expressions.md)). The path for 6 is 6, 3, 10, 5, 16, 8, 4, 2, 1: eight steps.
</details>

### Exercise 4 — first power of two above (medium)

`first_power_of_two_above(limit: u32) -> u32`: the smallest power of two strictly greater than `limit` (`0` → 1, `1` → 2, `100` → 128). Use `loop` with `break value`.

<details><summary>Solution</summary>

```rust
pub fn first_power_of_two_above(limit: u32) -> u32 {
    let mut power = 1;
    loop {
        if power > limit {
            break power;
        }
        power *= 2;
    }
}
```
The `loop` is the last expression, so its break value is the function's result. The test is "strictly greater", so `limit = 1` gives 2, not 1.
</details>

### Exercise 5 — smallest factor pair (hard)

`smallest_factor_pair(target: u32) -> Option<(u32, u32)>`: find the first pair `a <= b`, with `a >= 2`, such that `a * b == target`, trying `a` upwards from 2 and `b` upwards from `a`. `42` → `Some((2, 21))`, `13` → `None`. Use nested `for` loops, a labelled `break`, and a variable declared before the loops.

<details><summary>Solution</summary>

```rust
pub fn smallest_factor_pair(target: u32) -> Option<(u32, u32)> {
    let mut result = None;
    'outer: for a in 2..target {
        for b in a..target {
            if a * b == target {
                result = Some((a, b));
                break 'outer; // leaves BOTH loops
            }
            if a * b > target {
                break; // only the inner loop: a bigger b only makes the product bigger
            }
        }
    }
    result
}
```
`result` starts as `None` and is set once a pair is found; `break 'outer` stops all searching. The plain `break` is an optimisation that stops the inner loop early. For a prime such as 13 no pair exists, so `None` is returned. For `target` below 4 both ranges are empty.
</details>

## Recap

- `if` is an expression: `let x = if c { a } else { b };`. The condition must be a `bool`; all branches must have the same type; without `else` the value is `()`.
- `loop` repeats until `break`, and only `loop` can `break` with a value; `while` repeats on a condition; `for` visits the items of an iterator.
- `a..b` excludes `b`, `a..=b` includes it; use `.rev()` and `.step_by(n)` for countdowns and strides; an inverted range is empty.
- `.iter().enumerate()` gives `(index, item)` pairs.
- `continue` skips to the next round; `break 'label` / `continue 'label` act on the labelled outer loop.
- `match` picks the first matching arm, is an expression, and must be exhaustive; `_` is the catch-all.
- Control-flow constructs produce values, so the value flows out of the construct rather than through assignments inside it.

## Go deeper

- [The Rust Book — 3.5 Control Flow](https://doc.rust-lang.org/book/ch03-05-control-flow.html) — `if`, the three loops, labels and ranges, in the official tutorial.
- [Rust by Example — Flow of Control](https://doc.rust-lang.org/rust-by-example/flow_control.html) — runnable examples of every construct, including nested loops with labels.
- [The Rust Reference — Loop expressions](https://doc.rust-lang.org/reference/expressions/loop-expr.html) — the precise rules for `loop`, `while`, `for`, `break` and `continue`.
- [std::ops::Range](https://doc.rust-lang.org/std/ops/struct.Range.html) — the type behind `a..b`, with its methods.
- [Rust error index — E0317](https://doc.rust-lang.org/error_codes/E0317.html) — an `if` without `else` used as a value.
- [Rust error index — E0004](https://doc.rust-lang.org/error_codes/E0004.html) — non-exhaustive `match`.
- [Rustlings — if exercises](https://github.com/rust-lang/rustlings/tree/main/exercises/03_if) — small broken programs to repair, to practise `if` expressions.

**Next:** [lesson 06 — Ownership](06_ownership.md).
