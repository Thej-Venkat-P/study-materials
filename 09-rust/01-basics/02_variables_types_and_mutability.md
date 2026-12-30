# Variables, types and mutability — values that don't change unless you say so

**09 · Rust › Basics · Lesson 02** · ~75 min · Level: Core · Prerequisites: [Lesson 01 — Why Rust and setup](01_why_rust_and_setup.md) · updated: 2026-11-11

> **Run the example:** `cargo run -p examples --bin 02_variables_types_and_mutability` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises variables_types_and_mutability` · solutions in `code/solutions/src/variables_types_and_mutability.rs` (`cargo test -p solutions`)

## What you'll learn

- Declare variables with `let`, and explain why they are **immutable by default** and what `mut` changes.
- Use **shadowing** to re-use a name, and say how it differs from mutation.
- Define **constants** (`const`) and know when a `static` is the right tool.
- Choose between the integer types (`i8` … `i128`, `u8` … `u128`, `isize`, `usize`) and explain what happens on **overflow** in debug and in release builds.
- Use `f32`/`f64`, `bool` and `char`, and know how Rust's `char` differs from a Python string of length 1.
- Read and write type annotations, understand type inference, and convert numbers with **`as`** — including the ways `as` can silently change a value.

## Big picture

In Python a name is a sticky label: you can stick it on a number today and a string tomorrow, and every number is an arbitrary-size `int` object. Rust is **statically typed**: every value has one type, known when the program is compiled, and a type decides how many bytes the value takes and which operations are legal. In exchange you get speed and a whole class of mistakes caught before the program runs.

Rust also reverses a Python default. In Python, any variable can be reassigned. In Rust, a variable **cannot** be changed after it is set unless you wrote `mut`. The analogy: a Python variable is a whiteboard anyone can erase; a Rust variable is a printed label unless you explicitly bought a whiteboard. When you read code, the label kind tells you instantly what can change — and the compiler guarantees it.

| Idea | Python | Rust |
|---|---|---|
| Declare | `x = 5` | `let x = 5;` |
| Change later | `x = 6` | `let mut x = 5; x = 6;` |
| Integers | one `int`, unlimited size | many fixed-size types, e.g. `i32`, `u8`, `u64` |
| Decimal numbers | `float` (64-bit) | `f64` (default) and `f32` |
| Constants | convention: `MAX_USERS = 10` | `const MAX_USERS: u32 = 10;` — enforced |
| One character | a `str` of length 1 | `char` — a Unicode scalar value, 4 bytes |
| Check a type | at run time (`type(x)`) | at compile time |

## 1. `let`, immutability and `mut`

```rust
let apples = 3;          // immutable
let mut oranges = 3;     // mutable
oranges += 1;
println!("apples = {apples}, oranges = {oranges}");
```

```text
  apples = 3, oranges = 4
```

If you try to change `apples`:

```rust
fn main() {
    let score = 10;
    println!("score = {score}");
    score = 20;
    println!("score = {score}");
}
```

```text
error[E0384]: cannot assign twice to immutable variable `score`
 --> src/main.rs:4:5
  |
2 |     let score = 10;
  |         ----- first assignment to `score`
3 |     println!("score = {score}");
4 |     score = 20;
  |     ^^^^^^^^^^ cannot assign twice to immutable variable
  |
help: consider making this binding mutable
  |
2 |     let mut score = 10;
  |         +++
```

**What just happened:** the compiler shows the *first* assignment (line 2), the illegal *second* one (line 4), and the fix: `let mut score`. This error is your friend. Immutability tells a reader "this will never change", and it lets the compiler prove things about your program. A good habit: start with `let`, add `mut` only when the compiler asks.

`mut` allows changing the **value**, not the **type**: `let mut n = 5; n = "five";` is an error, because `n` is an integer for its whole life.

## 2. Shadowing

You may declare a new variable with the same name using `let` again. The new one **shadows** (hides) the old one:

```rust
let spaces = "   ";
let spaces = spaces.len();       // a different type, same name
println!("the text had {spaces} spaces");

let x = 5;
{
    let x = x * 2;               // shadows only inside this block
    println!("inner x = {x}");
}
println!("outer x = {x}");
```

```text
  the text had 3 spaces
  inner x = 10
  outer x = 5
```

**What just happened:** the second `spaces` is a brand-new variable (a number), while the first one (the text) is no longer reachable by that name. In the block, `x` is shadowed only until the closing brace; afterwards the outer `x` is back with the value 5.

Shadowing is *not* mutation:

| | `let mut x` then `x = …` | `let x` again (shadowing) |
|---|---|---|
| Same variable? | yes, same storage | no, a new variable |
| Can the type change? | no | yes |
| Old value still there? | no, overwritten | yes while in scope, but unreachable by name |
| Typical use | counters, accumulators | converting a value step by step: text → trimmed → parsed → number |

```mermaid
flowchart LR
    subgraph mut_["let mut count = 0"]
        direction LR
        a1["count = 0"] --> a2["count = 1"] --> a3["count = 2"]
    end
    subgraph shadow["let n = ...  (shadowing)"]
        direction LR
        b1["n: text<br/>(string)"] --> b2["n: trimmed text<br/>(string)"] --> b3["n: i32<br/>parsed"]
    end
```

Left: one variable, one type, its value changes. Right: three different variables that happen to share a name; each can have a different type, and none of them can be modified.

## 3. Constants and statics

A **constant** is a value that is fixed at compile time and never changes. Write it with `const`, an UPPER_SNAKE_CASE name and a **mandatory type**:

```rust
const SECONDS_PER_DAY: u32 = 24 * 60 * 60;
static LANGUAGE: &str = "Rust";

fn main() {
    println!("a day has {SECONDS_PER_DAY} seconds; language = {LANGUAGE}");
}
```

```text
  a day has 86400 seconds; language = Rust
```

| | `let` | `const` | `static` |
|---|---|---|---|
| Can be `mut`? | yes | never | yes, but only through `unsafe` (avoid) |
| Type annotation | optional | required | required |
| Value known at compile time? | no | yes | yes |
| Where it can live | inside functions | anywhere, including outside every function | anywhere |
| Has one fixed memory address? | n/a | no — copied wherever it is used | yes — one place for the whole program |

Use `const` for named numbers and fixed strings — it is what Python programmers write as `MAX_RETRIES = 5`, except that here nobody can reassign it. A `static` is for the rarer case where you need a single place in memory that lives for the whole program. When in doubt, use `const`.

## 4. Integer types

Python's `int` grows as needed. Rust integers have a **fixed size**, and you choose it in the type name: a letter for signed (`i`) or unsigned (`u`), then the number of bits.

| Type | Bits | Range |
|---|---|---|
| `i8` / `u8` | 8 | −128 … 127 / 0 … 255 |
| `i16` / `u16` | 16 | −32 768 … 32 767 / 0 … 65 535 |
| `i32` / `u32` | 32 | about ±2.1 billion / 0 … 4.29 billion |
| `i64` / `u64` | 64 | about ±9.2 × 10¹⁸ / 0 … 1.8 × 10¹⁹ |
| `i128` / `u128` | 128 | very large |
| `isize` / `usize` | the machine's pointer width (64 on most computers) | used for sizes and indices |

Signed types can be negative; unsigned cannot. The program prints the real limits:

```rust
println!("i8   {} .. {}", i8::MIN, i8::MAX);
println!("u8   {} .. {}", u8::MIN, u8::MAX);
println!("i32  {} .. {}", i32::MIN, i32::MAX);
println!("u64  {} .. {}", u64::MIN, u64::MAX);
println!("usize is {} bits wide on this machine", usize::BITS);
println!("literals: {} {} {} {} {}", 1_000_000, 0xff, 0o77, 0b1010, b'A');
```

```text
  i8   -128 .. 127
  u8   0 .. 255
  i32  -2147483648 .. 2147483647
  u64  0 .. 18446744073709551615
  usize is 64 bits wide on this machine
  literals: 1000000 255 63 10 65
```

**What just happened:** each type reports its own `MIN` and `MAX` (written `type::CONSTANT`). The last line shows literal syntax: underscores for readability (`1_000_000`), `0x` hexadecimal, `0o` octal, `0b` binary, and `b'A'`, a **byte literal** — the `u8` value of an ASCII character (65). If you do not choose, an integer literal defaults to **`i32`**, which is the right everyday choice. Use `usize` for lengths and indices (that is what `.len()` returns), `u8` for bytes, `u64`/`i64` when numbers can exceed 2 billion.

A literal that does not fit its type is rejected at compile time:

```rust
fn main() {
    let level: u8 = 256;
    println!("{level}");
}
```

```text
error: literal out of range for `u8`
 --> src/main.rs:2:21
  |
2 |     let level: u8 = 256;
  |                     ^^^
  |
  = note: the literal `256` does not fit into the type `u8` whose range is `0..=255`
  = note: `#[deny(overflowing_literals)]` on by default
```

## 5. Overflow: debug vs release

What happens when arithmetic leaves the type's range, such as `250u8 + 10`? Python never asks the question; Rust answers it explicitly.

```rust
fn main() {
    let mut level: u8 = 250;
    for _ in 0..10 {
        level += 1;
    }
    println!("level = {level}");
}
```

The `for` loop is [lesson 05](05_control_flow.md); it just repeats `level += 1` ten times. Run it with `cargo run` (dev profile):

```text
thread 'main' panicked at src/main.rs:4:9:
attempt to add with overflow
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

A **panic** stops the program immediately with a message and the exact line. Now the same program compiled with optimisations (`cargo run --release`; verified by compiling the same code with `rustc -O`):

```text
level = 4
```

**What just happened:** in a **debug** build, Rust checks every arithmetic operation and panics on overflow — a loud failure at the place of the bug. In a **release** build, those checks are off by default and the number silently **wraps around** (250 + 10 = 260, which is 260 − 256 = 4). The Rust Book documents this behaviour: the [integer overflow section](https://doc.rust-lang.org/book/ch03-02-data-types.html#integer-overflow) of its data types chapter. Relying on either behaviour is a bug. When you *want* a specific behaviour, say so with a method; the example program shows all four:

```rust
let level: u8 = 250;
println!("250 + 10 wrapping    = {}", level.wrapping_add(10));
println!("250 + 10 saturating  = {}", level.saturating_add(10));
println!("250 + 10 checked     = {:?}", level.checked_add(10));
println!("250 +  5 checked     = {:?}", level.checked_add(5));
println!("250 + 10 overflowing = {:?}", level.overflowing_add(10));
```

```text
  250 + 10 wrapping   = 4
  250 + 10 saturating = 255
  250 + 10 checked    = None
  250 +  5 checked    = Some(255)
  250 + 10 overflowing = (4, true)
```

| Method | Meaning |
|---|---|
| `wrapping_add` | wrap around, like a clock — always |
| `saturating_add` | stop at the largest (or smallest) value |
| `checked_add` | `Some(result)`, or `None` if it would overflow |
| `overflowing_add` | the wrapped result plus a `bool` saying whether it overflowed |

The same family exists for `sub`, `mul` and others. `checked_*` returns an `Option` — the "maybe a value" type — which [lesson 09](09_enums_and_pattern_matching.md) teaches in full; for now, `None` means "it did not fit".

```mermaid
flowchart TD
    op["a + b on fixed-size integers"] --> fit{"Result fits<br/>in the type?"}
    fit -->|yes| ok["the sum"]
    fit -->|no| prof{"Which build?"}
    prof -->|"dev (default)"| pan["panic: attempt to add with overflow"]
    prof -->|"release"| wrap["silently wraps around"]
    op --> explicit["wrapping_add / saturating_add<br/>checked_add / overflowing_add"]
    explicit --> chosen["behaviour you chose,<br/>same in every build"]
```

## 6. Floating-point numbers

Rust has `f32` (single precision) and `f64` (double precision, **the default**, and the same as Python's `float`).

```rust
let sum = 0.1 + 0.2;
println!("0.1 + 0.2 = {sum}  (equal to 0.3? {})", sum == 0.3);
println!("1.0 / 0.0 = {}", 1.0_f64 / 0.0);
let nan = f64::NAN;
let other_nan = f64::NAN;
println!("NaN == NaN? {}", nan == other_nan);
println!("f32 sees {}, f64 sees {}", 0.1_f32 + 0.2_f32, 0.1_f64 + 0.2);
```

```text
  0.1 + 0.2 = 0.30000000000000004  (equal to 0.3? false)
  1.0 / 0.0 = inf
  NaN == NaN? false
  f32 sees 0.3, f64 sees 0.30000000000000004
```

**What just happened:** floats behave exactly like Python's, because both follow the IEEE 754 standard: `0.1 + 0.2` is not exactly `0.3`, dividing a float by zero gives `inf` rather than an exception, and `NaN` ("not a number") is not equal even to itself. Compare floats with a tolerance — `(a - b).abs() < 1e-9` — never with `==`. The suffix in `1.0_f64` or `0.1_f32` sets the type of a literal.

Rust never mixes integers and floats implicitly:

```rust
fn main() {
    let apples: i32 = 3;
    let weight: f64 = 1.5;
    let total = apples * weight;
    println!("{total}");
}
```

```text
error[E0277]: cannot multiply `i32` by `f64`
   --> src/main.rs:4:24
    |
  4 |     let total = apples * weight;
    |                        ^ no implementation for `i32 * f64`
    |
    = help: the trait `Mul<f64>` is not implemented for `i32`
    ...
```

The compiler prints a long list of the types that *can* be multiplied; it is cut here. **How to read it:** "cannot multiply `i32` by `f64`" — convert one side yourself (section 8). Python would quietly promote the int; Rust makes the conversion visible.

**Integer division** truncates towards zero, and `%` takes the sign of the left operand. This differs from Python's `//` and `%`, which round towards negative infinity:

```rust
println!("7 / 2 = {}, -7 / 2 = {}", 7 / 2, -7 / 2);
println!("7 % 3 = {}, -7 % 3 = {}", 7 % 3, -7 % 3);
println!("(-7).rem_euclid(3) = {}", (-7_i32).rem_euclid(3));
```

```text
  7 / 2 = 3, -7 / 2 = -3
  7 % 3 = 1, -7 % 3 = -1
  (-7).rem_euclid(3) = 2
```

In Python, `-7 // 2` is `-4` and `-7 % 3` is `2`. `rem_euclid` gives Python's answer for the remainder. ([Lesson 03](03_compound_types_and_strings_intro.md) has a bit more arithmetic on tuples and arrays; the operators themselves are the same as Python's: `+ - * / %`, with no `**` — use `.pow()` and `.powi()`.)

## 7. `bool` and `char`

`bool` is `true` or `false` (lower-case, and not a number: `true + 1` is a compile error). A **`char`** is one Unicode *scalar value*, written with **single quotes**, and takes 4 bytes. Text in double quotes is a string ([lesson 03](03_compound_types_and_strings_intro.md)).

```rust
let crab = '🦀';
let letter = 'a';
println!("{crab} is one char but {} bytes in UTF-8", crab.len_utf8());
println!("size of a char = {} bytes, of a bool = {} byte", size_of::<char>(), size_of::<bool>());
println!("letter as u8 = {}, 98 as char = {}", letter as u8, 98_u8 as char);
println!("'é'.is_alphabetic() = {}", 'é'.is_alphabetic());
```

```text
  🦀 is one char but 4 bytes in UTF-8
  size of a char = 4 bytes, of a bool = 1 byte
  letter as u8 = 97, 98 as char = b
  'é'.is_alphabetic() = true
```

**What just happened:** `'🦀'` is a single `char`; encoded as UTF-8 text it takes 4 bytes. A `char` always takes 4 bytes in memory, which lets it hold any Unicode character; `bool` takes 1 byte. `as u8` turns an ASCII letter into its code (Python's `ord`), and `98_u8 as char` goes back (Python's `chr`). `size_of::<T>()` asks for the byte size of a type — the `::<T>` form is called the **turbofish**.

## 8. Type inference, annotations and `as` casts

The compiler works out most types for you (**inference**). You write annotations with `: type` when it cannot, or when you want a different type than the default:

```rust
let n = 42;                              // inferred: i32
let big: u64 = 10_000_000_000;           // annotation: too big for i32
let parsed = "17".parse::<i32>().unwrap(); // turbofish tells parse the target type
let ratio: f32 = 2.5;
println!("n = {n}, big = {big}, parsed = {parsed}, ratio = {ratio}");
```

```text
  n = 42, big = 10000000000, parsed = 17, ratio = 2.5
```

`parse` can produce *many* types (integers, floats, booleans, …), so without a hint the compiler refuses to guess:

```rust
fn main() {
    let guess = "42".parse().expect("not a number");
    println!("{guess}");
}
```

```text
error[E0284]: type annotations needed
    --> src/main.rs:2:9
     |
   2 |     let guess = "42".parse().expect("not a number");
     |         ^^^^^        ----- type must be known at this point
     |
     = note: cannot satisfy `<_ as FromStr>::Err == _`
     = note: the type must also implement `FromStr`
     ...
help: consider giving `guess` an explicit type
     |
   2 |     let guess: /* Type */ = "42".parse().expect("not a number");
     |              ++++++++++++
```

(Some lines of the real message are left out.) **How to read it:** "type annotations needed" is the compiler saying "I can't decide". Write `let guess: i32 = …` or `"42".parse::<i32>()`. You can also read `.unwrap()` / `.expect(..)` as "crash with a message if it failed"; error handling gets its own lesson later.

**Casting with `as`** converts between numeric types. It never fails — which means it can silently change the value:

```rust
let wide: i32 = 300;
let negative: i32 = -1;
let pi = 3.99_f64;
let huge = 1e10_f64;
println!("300 as u8    = {}", wide as u8);
println!("-1 as u32    = {}", negative as u32);
println!("3.99 as i32  = {}", pi as i32);
println!("-3.99 as i32 = {}", -pi as i32);
println!("1e10 as i32  = {}", huge as i32);
println!("NaN as i32   = {}", nan as i32);
println!("i64::from(7i32) = {}", i64::from(7_i32));
println!("u8::try_from(300).is_err() = {}", u8::try_from(300_i32).is_err());
```

```text
  300 as u8      = 44
  -1 as u32      = 4294967295
  3.99 as i32    = 3
  -3.99 as i32   = -3
  1e10 as i32    = 2147483647
  NaN as i32     = 0
  i64::from(7i32) = 7
  u8::try_from(300).is_err() = true
```

**What just happened:** integer-to-integer `as` keeps the low bits (300 is 256 + 44, so it becomes 44; −1 becomes the largest `u32`). Float-to-integer `as` truncates towards zero (3.99 → 3, −3.99 → −3), **saturates** when the number is too large (10¹⁰ → the largest `i32`), and turns NaN into 0. Because those results can hide bugs, prefer the conversions that say what they do:

```mermaid
flowchart TD
    q["Convert a number to another type"] --> lossless{"Can it ever<br/>lose information?"}
    lossless -->|no| from["T::from(x) or x.into()<br/>(i64::from(7i32))"]
    lossless -->|"yes, and I want an error"| tryf["T::try_from(x)<br/>returns Ok or Err"]
    lossless -->|"yes, and I accept truncation"| as_["x as T<br/>(never fails, may change value)"]
```

## From Python

```python
# Python: names are labels on objects; types are checked when a line runs
count = 0
count = count + 1          # rebinding is always allowed
count = "one"              # even to a different type
big = 2 ** 100             # ints never overflow
x = 0.1 + 0.2              # float
n = int("17")              # parse
c = chr(ord("a") + 1)      # next letter
```

```rust
// Rust: every variable has one fixed type; mutation is opt-in
let mut count = 0;
count += 1;                      // fine: count is mutable
// count = "one";                // error: the type cannot change
let big = 2_i128.pow(100);       // wide enough, but still fixed-size
let x = 0.1 + 0.2;               // f64, same value as in Python
let n: i32 = "17".parse().unwrap();
let c = (b'a' + 1) as char;      // next letter
```

| Python | Rust | Note |
|---|---|---|
| `x = 5` then `x = 6` | `let mut x = 5; x = 6;` | immutable unless `mut` |
| `x = 5` then `x = "five"` | `let x = 5; let x = "five";` | allowed only as *shadowing* |
| `int` (unbounded) | `i32`, `i64`, `u8`, … | overflow panics (debug) or wraps (release) |
| `float` | `f64` | identical IEEE-754 behaviour |
| `-7 // 2` → `-4` | `-7 / 2` → `-3` | `div_euclid` gives Python-style floor for positive divisors |
| `-7 % 3` → `2` | `-7 % 3` → `-1` | `rem_euclid(3)` → `2` |
| `int(x)` / `float(x)` | `x as i32` / `x as f64` | `as` never raises |
| `ord(c)` / `chr(n)` | `c as u32` / `char::from_u32(n)` or `n as char` for a `u8` | `as char` is only allowed from `u8` |
| `MAX = 5` (convention) | `const MAX: u32 = 5;` | enforced by the compiler |
| `type(x)` at run time | known at compile time | no need to ask |

**The mental-model shift.** Python decides everything at run time and is permissive: types change, numbers grow, mixing int and float works. Rust decides at compile time and is explicit: you say what may change (`mut`), how big a number is (`u8`, `i64`), and when a conversion happens (`as`, `from`, `try_from`). The payoff is that when the program compiles, a lot of mistakes are already ruled out — and `i32` arithmetic is as fast as C's, with no objects.

## Visualize it

Three pictures to carry away:

- **Mutation vs shadowing** (section 2): one variable whose value changes, versus several variables that share a name.
- **Overflow decision tree** (section 5): fits → fine; doesn't fit → panic in debug, silent wrap in release, unless you picked a method.
- **Conversion choices** (section 8): `from` for safe widening, `try_from` when you want an error, `as` when you accept truncation.

Reading the diagrams: in every case the Rust language forces a *decision* at the point where Python would have quietly decided for you.

## Common mistakes

- **Trying to reassign an immutable variable (E0384).** Python habits. → Add `mut` if the value really must change, or use shadowing if you are transforming it.
- **Using `mut` everywhere "to be safe".** It hides which values are actually stable. → Start immutable; let the compiler tell you.
- **Comparing floats with `==`.** `0.1 + 0.2 == 0.3` is `false`, as in Python. → Compare with a tolerance.
- **Mixing `i32` and `f64` in one expression (E0277).** → Convert explicitly: `apples as f64 * weight`.
- **Assuming `as` is safe.** `300 as u8` is 44 and `-1 as u32` is 4294967295, silently. → Use `try_from` when a wrong value would be a bug.
- **Relying on overflow behaviour.** Debug panics, release wraps — the same code behaves differently. → Choose `checked_`, `wrapping_`, `saturating_` explicitly or use a bigger type.
- **Dividing integers and expecting a fraction.** `7 / 2` is `3`. → Cast to `f64` first, as in exercise 4.
- **Writing a `const` without a type, or a `let` at file level.** Constants need a type, and plain `let` only lives inside functions. → `const NAME: type = value;`.
- **Single quotes for text.** `'hello'` is an error: single quotes are one `char`. → Use `"hello"` for strings.

## Interview corner

**Q1. Why are Rust variables immutable by default?**

<details><summary>Answer</summary>

Because most values never need to change, and knowing that is valuable: readers can tell at a glance what can change, the compiler can optimise, and in concurrent code immutable data can be shared without locks. `mut` makes the exceptions visible and deliberate.
</details>

**Q2. What is the difference between shadowing and `mut`?**

<details><summary>Answer</summary>

`mut` lets you change the value of one variable, which must keep its type. Shadowing (`let x = …` again) creates a new variable with the same name; the type may change, and the old variable becomes inaccessible. Shadowing lets you transform a value step by step and then keep it immutable.
</details>

**Q3. What happens on integer overflow in Rust?**

<details><summary>Answer</summary>

In debug builds Rust panics ("attempt to add with overflow"). In release builds, by default, it wraps around using two's complement without a panic (the behaviour is defined, not undefined as in C for signed integers). Don't depend on either: use `checked_*`, `wrapping_*`, `saturating_*` or `overflowing_*` — or a wider type — to state the behaviour you want.
</details>

**Q4. `const` vs `static` vs `let`?**

<details><summary>Answer</summary>

`let` is a local variable, immutable unless `mut`. `const` is a compile-time constant that is inlined wherever it is used and needs a type annotation. `static` is a single value with a fixed memory address for the entire program run; mutating one requires `unsafe`. Use `const` by default.
</details>

**Q5. What is the default integer and float type, and when would you pick another?**

<details><summary>Answer</summary>

`i32` and `f64`. Pick `usize` for indices and lengths, `u8` for bytes, `i64`/`u64` for values that may exceed ~2 billion (timestamps, IDs, file sizes), and `f32` for memory-bound data such as graphics or ML tensors where the precision is enough.
</details>

**Q6. How is Rust's `char` different from Python's one-character string?**

<details><summary>Answer</summary>

A Rust `char` is a single Unicode scalar value stored in 4 bytes, written with single quotes, and a distinct type from strings. A Python "character" is just a `str` of length 1. In Rust you cannot add a `char` to a string with `+`, and you cannot index a string to get a `char` ([lesson 03](03_compound_types_and_strings_intro.md)).
</details>

**Q7. When is `as` dangerous, and what are the alternatives?**

<details><summary>Answer</summary>

`as` never fails, so narrowing integer casts truncate bits, signed/unsigned casts reinterpret the value, and float-to-int casts truncate or saturate. Use `T::from(x)`/`x.into()` for conversions that cannot lose information and `T::try_from(x)` when they can, so the failure is a value you handle.
</details>

## Exercises

Open `09-rust/code/exercises/src/variables_types_and_mutability.rs`, replace each `todo!()` and run `cargo test -p exercises variables_types_and_mutability` (from `09-rust/code`) until all five tests pass. An unsolved exercise fails with "not yet implemented" — by design. Reference solutions: `09-rust/code/solutions/src/variables_types_and_mutability.rs` and below.

### Exercise 1 — Celsius to Fahrenheit (easy)

`celsius_to_fahrenheit(c: f64) -> f64`: `c * 9 / 5 + 32`. Hint: write the constants as floats (`9.0`); Rust will not mix integers and floats.

<details><summary>Solution</summary>

```rust
pub fn celsius_to_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}
```
Every operand is an `f64`, so the result is too. Writing `9` instead of `9.0` is error E0277 from section 6.
</details>

### Exercise 2 — trimmed length with shadowing (easy)

`trimmed_length(input: &str) -> usize`: the number of characters after removing spaces at both ends — `"  hello  "` gives `5`. Hint: use shadowing: `let text = input.trim();` then `let text = text.len();`.

<details><summary>Solution</summary>

```rust
pub fn trimmed_length(input: &str) -> usize {
    let text = input.trim();
    let text = text.len();
    text
}
```
The name `text` first holds a string slice, then a `usize`. (`input.trim().len()` is the shorter way once you do not need to practise shadowing; the course's clippy check is told to tolerate the longer form in the solution file.)
</details>

### Exercise 3 — saturating add (medium)

`saturating_add_u8(a: u8, b: u8) -> u8`: add two bytes, stopping at 255 instead of overflowing.

<details><summary>Solution</summary>

```rust
pub fn saturating_add_u8(a: u8, b: u8) -> u8 {
    a.saturating_add(b)
}
```
`a + b` would panic in a debug build for `250 + 10`; `saturating_add` states the behaviour you want and works the same in every build.
</details>

### Exercise 4 — percentage (medium)

`percent_of(part: u32, whole: u32) -> f64`: what percent of `whole` is `part`? `percent_of(1, 4)` is `25.0`. Hint: cast both numbers with `as f64` *before* dividing — `1 / 4` in integers is `0`.

<details><summary>Solution</summary>

```rust
pub fn percent_of(part: u32, whole: u32) -> f64 {
    part as f64 / whole as f64 * 100.0
}
```
Dividing two `u32`s would throw the fraction away; casting first keeps it. (If `whole` is 0 the result is `NaN` or `inf`, not a crash — floats do not panic.)
</details>

### Exercise 5 — next letter (medium)

`next_letter(c: char) -> char`: return the next letter of the alphabet. The input is always a lowercase ASCII letter from `'a'` to `'y'`. Hint: `char` → `u8` with `as`, add 1, and `u8` → `char` with `as`.

<details><summary>Solution</summary>

```rust
pub fn next_letter(c: char) -> char {
    (c as u8 + 1) as char
}
```
`c as u8` is Python's `ord`, and `… as char` is `chr`. Only a `u8` can be cast to `char` with `as`, because every `u8` is a valid character.
</details>

## Recap

- `let` is immutable by default; `mut` opts in to changing the **value** (never the type).
- Shadowing (`let x = …` again) makes a new variable, so the type may change; it is not mutation.
- `const NAME: Type = value;` for compile-time constants; `static` only when you need one fixed address.
- Integers have fixed sizes (default `i32`; `usize` for indices). Overflow panics in debug builds and wraps in release builds — choose `checked_`, `wrapping_`, `saturating_` or `overflowing_` explicitly.
- Floats are IEEE-754 like Python's; `f64` is the default; never compare with `==`. Integer `/` and `%` truncate towards zero.
- `char` is a 4-byte Unicode scalar in single quotes; `bool` is `true`/`false`.
- Types are inferred or annotated; `as` converts numerically but may change the value — prefer `from`/`try_from` when that matters.

## Go deeper

- [The Rust Book — 3.1 Variables and Mutability](https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html) — immutability, constants and shadowing, with the official examples.
- [The Rust Book — 3.2 Data Types](https://doc.rust-lang.org/book/ch03-02-data-types.html) — scalar types, literals and the overflow rules.
- [Rust by Example — Primitives](https://doc.rust-lang.org/rust-by-example/primitives.html) — runnable snippets for literals and types.
- [Rust by Example — Casting](https://doc.rust-lang.org/rust-by-example/types/cast.html) — what `as` does for every kind of numeric cast.
- [Rustlings — variables exercises](https://github.com/rust-lang/rustlings/tree/main/exercises/01_variables) — fix-the-error drills on `let`, `mut` and constants.
- [Rust error index — E0384](https://doc.rust-lang.org/error_codes/E0384.html) — the "assigned twice to an immutable variable" error.
- [Rust error index — E0277](https://doc.rust-lang.org/error_codes/E0277.html) — the "trait bound not satisfied" error behind the `i32 * f64` message.

**Next:** [lesson 03 — Compound types and strings](03_compound_types_and_strings_intro.md).
