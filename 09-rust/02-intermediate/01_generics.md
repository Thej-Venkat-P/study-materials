# Generics — one definition, many types, no run-time cost

**09 · Rust › Intermediate · Lesson 01** · ~75 min · Level: Core · Prerequisites: [Lesson 08 — Structs and methods](../01-basics/08_structs_and_methods.md), [Lesson 09 — Enums and pattern matching](../01-basics/09_enums_and_pattern_matching.md), [Lesson 10 — Collections](../01-basics/10_collections.md) · updated: 2026-11-12

> **Run the example:** `cargo run -p examples --bin i01_generics` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises generics` · solutions in `code/solutions/src/generics.rs` (`cargo test -p solutions`)

## What you'll learn

- Write **generic functions, structs and enums** with type parameters such as `<T>`.
- Add **trait bounds** (`T: PartialOrd + Copy`) so a generic function may use operations on `T`.
- Explain **monomorphisation**: why generic Rust code costs nothing at run time.
- Read the errors **E0369**, **E0277**, **E0308** and **E0282** that generics produce.
- Use **const generics** (`[T; N]`) to be generic over a value, not just a type.
- Contrast Rust generics with Python's duck typing and `TypeVar`.

## Big picture

Look at the standard library you already use: `Vec<i32>`, `Vec<String>`, `Option<u8>`, `Result<f64, ParseFloatError>`. Nobody wrote a separate `VecOfI32` type. `Vec<T>` is a **template**: a single definition with a hole `T` in it, filled in with a real type wherever it is used. Such a template is called **generic** code, and `T` is a **type parameter**.

An analogy: a **cookie cutter**. The cutter (the generic definition) has one shape; the dough (the concrete type) can be gingerbread or chocolate. You do not carve a new cutter for every dough.

Why bother? Without generics you copy-paste `largest_i32`, `largest_f64`, `largest_char`... or you give up type checking, as Python does (everything is "an object"). Generics give you one function, checked by the compiler for *every* type it is used with.

| | One function per type | Dynamic typing (Python) | Generics (Rust) |
|---|---|---|---|
| Code written | many copies | one | one |
| Wrong type caught | at compile time | at run time | at compile time |
| Run-time cost | none | a type check on every operation | none |

Generics are the base of the next lessons: **traits** ([lesson 02](02_traits.md)) say *what a type can do*, and almost every trait bound you will write is a generic bound.

## 1. A generic function

Here is the repeated-code problem. Finding the largest item of a slice looks the same for integers, floats and characters. With a **type parameter** it is written once:

```rust
fn largest<T: PartialOrd + Copy>(items: &[T]) -> T {
    let mut best = items[0];
    for &item in items {
        if item > best {
            best = item;
        }
    }
    best
}

println!("{}", largest(&[3, 9, 4]));
println!("{}", largest(&[1.5, -2.0, 0.25]));
println!("{}", largest(&['x', 'b', 'z']));
```

```text
== 1. a generic function, three types ==
  largest of ints   = 9
  largest of floats = 1.5
  largest of chars  = z
```

**What just happened:** `<T: PartialOrd + Copy>` after the function name **declares** a type parameter `T` and restricts it with a **trait bound** (traits are the next lesson; for now read it as a *requirement*). `PartialOrd` means "values can be compared with `<` and `>`"; `Copy` means "values can be duplicated cheaply", which we need for `items[0]` and `for &item`. The caller never writes `T`: the compiler works it out from the argument (`&[i32]` gives `T = i32`). That filling-in is called **inference**.

You may sometimes need to name the type yourself. The syntax is `::<Type>`, nicknamed the **turbofish**:

```rust
println!("{}", type_name::<Vec<f32>>());
```

```text
== 2. the compiler fills in T ==
  describe(&5)       = i32
  describe(&5u8)     = u8
  describe(&"hi")    = &str
  describe(&vec![1]) = alloc::vec::Vec<i32>
  turbofish: alloc::vec::Vec<f32>
```

**What just happened:** `describe` is `fn describe<T>(_value: &T) -> &'static str { type_name::<T>() }`. It shows what `T` became in each call: a bare `5` defaults to `i32`, `5u8` forces `u8`, and `vec![1]` is a `Vec<i32>`. `std::any::type_name` prints the full path, hence `alloc::vec::Vec` (that is where `Vec` really lives). Here the turbofish is the only way to say which `T` to look up, because there is no value to infer it from.

## 2. Why the bound is required — E0369 and E0277

What if we leave the bound out? A bare `T` can be *anything*, so the compiler assumes it supports **nothing** — not even `>`:

```rust
fn largest<T>(items: &[T]) -> &T {
    let mut best = &items[0];
    for item in items {
        if item > best {
            best = item;
        }
    }
    best
}
```

```text
error[E0369]: binary operation `>` cannot be applied to type `&T`
 --> i01_nobound.rs:4:17
  |
4 |         if item > best {
  |            ---- ^ ---- &T
  |            |
  |            &T
  |
help: consider restricting type parameter `T` with trait `PartialOrd`
  |
1 | fn largest<T: std::cmp::PartialOrd>(items: &[T]) -> &T {
  |             ++++++++++++++++++++++
```

**How to read it:** the compiler checks a generic function **once, in general**, for every `T` that could exist — not once per call. So it only lets you use what the bounds promise. The `help:` is the fix, word for word. Note that this is a difference from C++ templates, which are checked only when instantiated.

Printing has the same rule. `println!("{}", value)` needs the `Display` trait:

```rust
fn show<T>(value: T) {
    println!("{}", value);
}
```

```text
error[E0277]: `T` doesn't implement `std::fmt::Display`
 --> i01_nodisplay.rs:2:20
  |
2 |     println!("{}", value);
  |               --   ^^^^^ `T` cannot be formatted with the default formatter
  |               |
  |               required by this formatting parameter
  |
  = note: in format strings you may be able to use `{:?}` (or `{:#?}` for pretty-print) instead
help: consider restricting type parameter `T` with trait `Display`
  |
1 | fn show<T: std::fmt::Display>(value: T) {
  |          +++++++++++++++++++
```

**How to read it:** E0277 means "the trait bound is not satisfied". The fix is again in `help:`: `T: std::fmt::Display`. Bounds are the **contract** between the generic function and its callers: the function promises to use only these abilities; the caller promises that the type has them.

## 3. Generic structs and `impl` blocks

A struct can have type parameters too, and so can its `impl` block. The `T` after `impl` *declares* the parameter; the `T` after the struct name *uses* it:

```rust
#[derive(Debug)]
struct Pair<T> {
    first: T,
    second: T,
}

impl<T> Pair<T> {
    fn swapped(self) -> Pair<T> {
        Pair { first: self.second, second: self.first }
    }
}

// Methods for ONE concrete type only:
impl Pair<f64> {
    fn sum(&self) -> f64 {
        self.first + self.second
    }
}
```

```text
== 3. generic structs ==
  before: Pair { first: 1, second: 2 }
  after swapped(): Pair { first: 2, second: 1 }
  words swapped:   Pair { first: "right", second: "left" }
  sum() exists only on Pair<f64>: 0.75
  two parameters: age = 30
```

**What just happened:** the same `swapped` works on `Pair<i32>` and `Pair<&str>` because it never looks inside the values. `sum` is defined in `impl Pair<f64>`, so it exists *only* for pairs of `f64`; calling it on `Pair<&str>` would be an error "no method named `sum`". A struct may have several parameters (`Labelled<L, V>` in the example holds a label of one type and a value of another). By convention parameters are single capital letters: `T` (type), `E` (error), `K`/`V` (key/value).

A single `T` means *both* fields have the same type. Mixing types is refused:

```rust
let p = Pair { first: 1, second: "two" };
```

```text
error[E0308]: mismatched types
 --> i01_mixed.rs:7:38
  |
7 |     let p = Pair { first: 1, second: "two" };
  |                                      ^^^^^ expected integer, found `&str`
```

**How to read it:** the compiler fixed `T` from the first field (an integer) and then met a `&str`. If you want two types, declare `Pair<A, B>`.

## 4. Generic enums

Enums take parameters in exactly the same way — you have been using two since [lesson 09](../01-basics/09_enums_and_pattern_matching.md):

```rust
enum Option<T> { Some(T), None }
enum Result<T, E> { Ok(T), Err(E) }

enum Either<L, R> {
    Left(L),
    Right(R),
}
```

```text
== 4. generic enums ==
  Left(7) and Right("seven")
  Option<T> is the same idea: Some(3)
```

**What just happened:** `Either<i32, String>` has two variants, one carrying an `i32` and the other a `String`. When a variant doesn't mention every parameter (`Either::Left(7)` knows `L` but not `R`) you must tell the compiler the other one, which is why the example annotates `let a: Either<i32, String> = …`. Forgetting that gives the next error.

## 5. When inference cannot decide — E0282

```rust
let items = Vec::new();
println!("{}", items.len());
```

```text
error[E0282]: type annotations needed for `Vec<_>`
 --> i01_infer.rs:2:9
  |
2 |     let items = Vec::new();
  |         ^^^^^   ---------- type must be known at this point
  |
help: consider giving `items` an explicit type, where the type for type parameter `T` is specified
  |
2 |     let items: Vec<T> = Vec::new();
  |              ++++++++
```

**How to read it:** an empty `Vec` could hold anything, and nothing later in the program says what. Rust never guesses. Either push a value (`items.push(1u8)`), or write the type: `let items: Vec<u8> = Vec::new();` or `Vec::<u8>::new()`. The `help:` shows `Vec<T>` as a placeholder — you put a real type there.

## 6. Monomorphisation: why generics are free

How can one function work for every type *and* be as fast as hand-written copies? Because the compiler **writes the copies for you**. For each concrete type a generic is used with, it generates a specialised version. This is called **monomorphisation** ("making single-shaped").

```mermaid
flowchart LR
    G["fn largest of T<br/>one generic definition"]
    C1["largest for i32<br/>ordinary compiled function"]
    C2["largest for f64<br/>ordinary compiled function"]
    C3["largest for char<br/>ordinary compiled function"]
    G -->|"used with i32"| C1
    G -->|"used with f64"| C2
    G -->|"used with char"| C3
```

After compilation there is **no `T` left**: three normal functions, each with the comparison instructions for its own type, which the optimiser can inline. Calling `largest(&[1.5, 2.5])` costs the same as calling a function written only for `f64`.

You can see the specialisation in the memory sizes. A `Pair<u8>` and a `Pair<u64>` are different types with different layouts:

```rust
println!("{}", size_of::<Pair<u8>>());
println!("{}", size_of::<Pair<u64>>());
println!("{}", size_of::<Option<u8>>());
println!("{}", size_of::<Option<&u8>>());
```

```text
== 5. monomorphisation: separate machine code per type ==
  size_of::<Pair<u8>>()  = 2
  size_of::<Pair<u64>>() = 16
  size_of::<Option<u8>>()  = 2
  size_of::<Option<&u8>>() = 8
```

**What just happened:** two `u8` take 2 bytes, two `u64` take 16. `Option<u8>` needs a byte for "is there a value?" plus the byte of data — 2 bytes — but `Option<&u8>` is only 8 bytes, the size of a bare reference: a reference can never be null, so Rust uses the null address to mean `None`. The generic `Option<T>` is thus compiled into a *different, tightly packed* layout for each `T`. That is not possible with one-size-fits-all code.

The trade-offs of monomorphisation:

| | Effect |
|---|---|
| Speed | as fast as hand-written specialised code; calls can be inlined |
| Binary size | grows with the number of distinct types used ("code bloat") |
| Compile time | longer, since more code is generated |
| Flexibility | all types must be known at compile time (for run-time choice see *trait objects*, [lesson 02](02_traits.md)) |

## 7. Const generics: generic over a value

Sometimes the thing that varies is not a type but a **number** — typically an array length. Remember that `[i32; 3]` and `[i32; 5]` are different types ([lesson 03](../01-basics/03_compound_types_and_strings_intro.md)). A **const generic** parameter lets one function accept both:

```rust
fn sum_array<const N: usize>(values: [i32; N]) -> i32 {
    let mut total = 0;
    for v in values {
        total += v;
    }
    total
}

struct Buffer<T, const N: usize> {
    data: [T; N],
}
```

```text
== 6. const generics ==
  sum_array([1, 2, 3])    = 6
  sum_array([10; 5])      = 50
  Buffer<u8, 16> holds 16 bytes
  size_of::<Buffer<u32, 4>>() = 16
```

**What just happened:** `const N: usize` declares a parameter whose value is a number known at compile time; `N` is inferred from the array's length (3, then 5). `Buffer<u8, 16>` and `Buffer<u32, 4>` are distinct types, and `Buffer<u32, 4>` takes 4 × 4 = 16 bytes. Monomorphisation applies here as well: each `N` gets its own compiled copy. Const generics were stabilised for the simplest cases (integers, `bool`, `char`) in Rust 1.51; expressions such as `N + 1` in types are still not available on stable Rust.

## From Python

Python code is *already* generic in the loosest sense: a function accepts any object that happens to support the operations you use (**duck typing**).

```python
def largest(items):
    best = items[0]
    for item in items:
        if item > best:
            best = item
    return best

largest([3, 9, 4])          # 9
largest(["b", "z", "a"])    # 'z'
largest([3, "z"])           # TypeError — but only when this line RUNS
```

When you do want types, Python offers `TypeVar` and `Generic` for *type checkers* such as mypy and pyright:

```python
from typing import TypeVar, Sequence

T = TypeVar("T")                      # on Python 3.12+: def first[T](xs: Sequence[T]) -> T

def first(xs: Sequence[T]) -> T:
    return xs[0]
```

```rust
fn first<T: Copy>(xs: &[T]) -> T {
    xs[0]
}
```

| Idea | Python | Rust |
|---|---|---|
| Works for many types | automatically (duck typing) | by declaring `<T>` |
| What `T` may do | whatever the body tries, checked when executed | only what the bounds promise, checked when compiled |
| Type annotations | optional hints, ignored when the program runs | the real type system, always enforced |
| Cost | every operation looks up the type at run time | none: monomorphised to concrete code |
| `list[int]` vs `list[str]` | same object at run time (the type argument is erased) | different types with different machine code |
| Mixed-type list `[1, "a"]` | fine | `Vec<T>` has one `T` — use an enum to mix |
| Which types fit | any that "quacks" | any that implements the bounds ([lesson 02](02_traits.md)) |

The mental-model shift: in Python, **the call decides** whether a type is acceptable, at the moment it runs. In Rust, **the signature decides**, before the program exists. You trade a little freedom (you must name the abilities you need) for errors found early and speed.

## Visualize it

```mermaid
flowchart TD
    D["Generic definition<br/>struct Pair of T"]
    D --> I["You write Pair of i32"]
    D --> W["You write Pair of String"]
    I --> M["Compiler: monomorphise"]
    W --> M
    M --> A["Pair_i32: 8 bytes, no T"]
    M --> B["Pair_String: 48 bytes, no T"]
    B --> R["Run time: plain code, no type checks"]
    A --> R
```

**Reading the diagram:** everything generic happens on the *left*, at compile time. By the time the program runs (bottom), `T` has been replaced everywhere by concrete types and each version has its own layout; the machine never learns that a template existed. Python is the mirror image: the template (duck typing) *is* the run-time behaviour.

## Common mistakes

- **Using an operator on a bare `T` (E0369).** The compiler assumes `T` can do nothing. Add the trait that provides the operation: `T: PartialOrd` for `<`, `T: std::ops::Add<Output = T>` for `+`, `T: Display` for `{}`.
- **Forgetting `Copy` or cloning when moving items out of a slice.** `let best = items[0];` for a non-`Copy` `T` is an error "cannot move out of index". Either bound `T: Copy`, or return/hold a reference (`&T`), or bound `T: Clone` and call `.clone()`.
- **Writing `Pair<T>` when you meant two types.** One `T` forces both fields to match (E0308). Use `Pair<A, B>`.
- **Writing `impl Pair<T>` instead of `impl<T> Pair<T>`.** Without the first `<T>` the compiler thinks `T` is a concrete type called `T` and complains it cannot find it.
- **Leaving an empty collection un-annotated (E0282).** `Vec::new()` or `"5".parse()` have nothing to infer from: annotate, or use the turbofish (`"5".parse::<i32>()`).
- **Over-constraining.** `T: Copy + Debug + PartialOrd + Display` "just in case" excludes callers for no reason. Add only the bounds the body needs.
- **Making everything generic.** A function that is only ever called with `i32` gains nothing from `<T>`. Generalise when a second type actually appears.
- **Assuming a generic is checked per call like in C++.** Rust checks the body against the *bounds*, so an error is reported at the definition, not at some far-away use.

## Interview corner

**Q1. What is monomorphisation and what does it cost?**

<details><summary>Answer</summary>

At compile time Rust generates a separate, specialised copy of each generic function or type for every concrete type argument it is used with. Run-time speed equals hand-written specialised code (no dispatch, easy inlining). The costs are a larger binary and longer compile times.
</details>

**Q2. Why must you write trait bounds on a generic function?**

<details><summary>Answer</summary>

Rust type-checks a generic body once, for all possible `T`, instead of per instantiation. A bare `T` supports no operations, so the bounds are the explicit list of what the body may do with `T`. That also makes errors appear at the definition, and makes the signature a readable contract.
</details>

**Q3. How do Rust generics differ from Python's `TypeVar` and duck typing?**

<details><summary>Answer</summary>

Python's type arguments are hints for external checkers and are erased at run time; the interpreter checks behaviour only when a line executes. Rust's generics are part of the compiled program: types are checked before it runs, and each instantiation becomes its own optimised code, so there is no run-time cost.
</details>

**Q4. Why is `size_of::<Option<&T>>()` equal to the size of a pointer?**

<details><summary>Answer</summary>

A reference is never null, so the all-zero address is free to represent `None`. The compiler uses this *niche* instead of storing a separate tag. The same happens for `Option<Box<T>>`. `Option<u8>` has no spare bit pattern, so it needs an extra tag byte.
</details>

**Q5. What are const generics, and when are they useful?**

<details><summary>Answer</summary>

Parameters whose value (an integer, `bool` or `char`) is known at compile time, written `const N: usize`. They let a function or type be generic over an array length, e.g. `fn f<const N: usize>(a: [i32; N])` or `struct Matrix<const R: usize, const C: usize>`. They avoid heap allocation and let the compiler reject dimension mismatches.
</details>

**Q6. What is the difference between `impl<T> Pair<T>` and `impl Pair<f64>`?**

<details><summary>Answer</summary>

The first defines methods for every `Pair<T>` (the `<T>` after `impl` introduces the parameter). The second defines methods only for pairs of `f64`; it is how a type offers extra functions to specific instantiations, such as `sum` here.
</details>

**Q7. What does the turbofish `::<>` do?**

<details><summary>Answer</summary>

It supplies a generic argument explicitly where inference has nothing to go on: `"5".parse::<i32>()`, `Vec::<u8>::new()`, `iter.collect::<Vec<_>>()`. An `_` placeholder lets the compiler infer the rest.
</details>

## Exercises

Open `09-rust/code/exercises/src/generics.rs`, replace each `todo!()`, then run `cargo test -p exercises generics` (from `09-rust/code`) until all five tests pass. Each fails with "not yet implemented" until you write it. Reference solutions are in `09-rust/code/solutions/src/generics.rs`.

### Exercise 1 — largest (easy)

`largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T>`: the biggest item, or `None` for an empty slice (no panic, unlike the example).

<details><summary>Solution</summary>

```rust
pub fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    let mut best = *items.first()?;
    for &item in items {
        if item > best {
            best = item;
        }
    }
    Some(best)
}
```
`items.first()` returns `Option<&T>`; `?` returns `None` early for an empty slice ([lesson 11](../01-basics/11_error_handling.md)), and `*` copies the item out.
</details>

### Exercise 2 — a generic `Pair` (medium)

Implement `Pair::new`, `Pair::swapped` (consumes the pair) and `larger(&self) -> &T`, which lives in a *second* `impl` block that requires `T: PartialOrd`. On a tie, return the first.

<details><summary>Solution</summary>

```rust
impl<T> Pair<T> {
    pub fn new(first: T, second: T) -> Self {
        Pair { first, second }
    }

    pub fn swapped(self) -> Pair<T> {
        Pair { first: self.second, second: self.first }
    }
}

impl<T: PartialOrd> Pair<T> {
    pub fn larger(&self) -> &T {
        if self.second > self.first { &self.second } else { &self.first }
    }
}
```
Splitting the `impl` means `new` and `swapped` work for *every* `T`, while `larger` is available only when `T` can be compared. Returning `&T` avoids needing `Copy` or `Clone`.
</details>

### Exercise 3 — count equal (easy)

`count_equal<T: PartialEq>(items: &[T], target: &T) -> usize`: how many items equal `target`. It must work for `String`s too (so no `Copy`).

<details><summary>Solution</summary>

```rust
pub fn count_equal<T: PartialEq>(items: &[T], target: &T) -> usize {
    let mut n = 0;
    for item in items {
        if item == target {
            n += 1;
        }
    }
    n
}
```
Looping over `&[T]` yields `&T`, and `&T == &T` compares the values behind the references, so `PartialEq` is all we need.
</details>

### Exercise 4 — a generic stack (medium)

Implement `Stack<T>` over a `Vec<T>`: `new`, `push`, `pop`, `peek` (returns `Option<&T>`), `len`, `is_empty`.

<details><summary>Solution</summary>

```rust
impl<T> Stack<T> {
    pub fn new() -> Self { Stack { items: Vec::new() } }
    pub fn push(&mut self, item: T) { self.items.push(item); }
    pub fn pop(&mut self) -> Option<T> { self.items.pop() }
    pub fn peek(&self) -> Option<&T> { self.items.last() }
    pub fn len(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
}
```
The stack has *no* bounds on `T`: it only stores and returns values, never inspects them. `peek` hands out a borrow so that even non-`Copy` items can be looked at without removing them. (Clippy asks for `is_empty` next to `len`, which is why it is included.)
</details>

### Exercise 5 — reverse any array (hard)

`reversed<T: Copy, const N: usize>(array: [T; N]) -> [T; N]`: return the array with its elements in the opposite order. It must work for every length, including 0.

<details><summary>Solution</summary>

```rust
pub fn reversed<T: Copy, const N: usize>(array: [T; N]) -> [T; N] {
    let mut out = array;
    out.reverse();
    out
}
```
Arrays of `Copy` items are themselves `Copy`, so `let mut out = array;` makes an independent copy to modify. `reverse` is a slice method that works in place; the array coerces to a slice automatically.
</details>

## Recap

- A **type parameter** (`<T>`) turns one definition into a template for many types; functions, structs, enums and `impl` blocks can all have them.
- A bare `T` can do nothing; **trait bounds** (`T: PartialOrd + Copy`) list what the body may use. Missing ones give E0369 or E0277, and the `help:` line names the fix.
- The compiler **infers** `T` from the arguments; when it cannot, annotate or use the turbofish (E0282).
- `impl<T> Type<T>` covers all `T`; `impl Type<f64>` adds methods for one concrete type.
- **Monomorphisation** compiles one specialised copy per concrete type: generics cost nothing at run time, but can grow the binary.
- **Const generics** (`const N: usize`) make code generic over array lengths and other compile-time constants.
- Python's duck typing decides at the call, at run time; Rust decides at the signature, at compile time.

## Go deeper

- [The Rust Book — 10.1 Generic Data Types](https://doc.rust-lang.org/book/ch10-01-syntax.html) — the canonical introduction, including the performance note on monomorphisation.
- [Rust by Example — Generics](https://doc.rust-lang.org/rust-by-example/generics.html) — short runnable examples of generic functions, structs, impls and bounds.
- [Rust Reference — Generic parameters](https://doc.rust-lang.org/reference/items/generics.html) — the precise rules, including const generics.
- [std docs — `std::any::type_name`](https://doc.rust-lang.org/std/any/fn.type_name.html) — the function used in the example, with the caveat that output text is not guaranteed stable.
- [Rust error index — E0369](https://doc.rust-lang.org/error_codes/E0369.html) — binary operation on a type that does not support it.
- [Rust error index — E0282](https://doc.rust-lang.org/error_codes/E0282.html) — type annotations needed.
- [Python typing docs — generics](https://docs.python.org/3/library/typing.html#generics) — the Python side: `TypeVar`, `Generic` and the new `def f[T]` syntax.

**Next:** [lesson 02 — Traits](02_traits.md).
