# Traits — describing what a type can do

**09 · Rust › Intermediate · Lesson 02** · ~75 min · Level: Core · Prerequisites: [Lesson 01 — Generics](01_generics.md), [Lesson 08 — Structs and methods](../01-basics/08_structs_and_methods.md), [Lesson 11 — Error handling](../01-basics/11_error_handling.md) · updated: 2026-11-12

> **Run the example:** `cargo run -p examples --bin i02_traits` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises traits` · solutions in `code/solutions/src/traits.rs` (`cargo test -p solutions`)

## What you'll learn

- **Define** a trait and **implement** it for your own types, using default methods.
- Write functions that accept "anything with this ability" using **trait bounds**, `impl Trait` and `where` clauses.
- **Derive** the common traits (`Debug`, `Clone`, `PartialEq`, `Hash`, `Default`, ordering) and know what each gives you.
- Implement `Display`, `From`/`Into`, `Default` and an operator trait (`Add`) by hand.
- Explain the **orphan rule** and what to do when it blocks you.
- Use a first **trait object** (`Box<dyn Trait>`) and say how it differs from a generic.

## Big picture

In [lesson 01](01_generics.md) a bare `T` could do nothing, and we added bounds such as `PartialOrd` to allow comparison. Those names are **traits**. A trait is a named set of methods — an *ability* or *contract*. A type that implements the trait promises to provide those methods.

An analogy: a **driving licence**. The licence does not say *who* you are or what car you drive; it says what you are allowed to do. A function that needs "anyone who can drive" accepts a van driver and a taxi driver alike, and never has to ask which vehicle it is.

| Concept | Role |
|---|---|
| `trait Shape { … }` | declares the abilities (method signatures, maybe default bodies) |
| `impl Shape for Square { … }` | a type proves it has them |
| `fn f<T: Shape>(x: &T)` | a function demands them |
| `Box<dyn Shape>` | a value of *some* type with them, chosen at run time |

Traits are the single most important idea in Rust's type system. Printing, comparing, copying, iterating, adding with `+` and closures are all traits; the next lessons (lifetimes aside) are built on them.

## 1. Defining and implementing a trait

```rust
trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;

    // A default method: implementors get it for free and may override it.
    fn describe(&self) -> String {
        format!("{} with area {:.2}", self.name(), self.area())
    }
}

struct Square { side: f64 }
struct Circle { radius: f64 }

impl Shape for Square {
    fn area(&self) -> f64 { self.side * self.side }
    fn name(&self) -> String { String::from("square") }
}

impl Shape for Circle {
    fn area(&self) -> f64 { std::f64::consts::PI * self.radius * self.radius }
    fn name(&self) -> String { String::from("circle") }
    fn describe(&self) -> String {          // override the default
        format!("round thing, radius {}", self.radius)
    }
}
```

```text
== 1. a trait with a default method ==
  square with area 4.00
  round thing, radius 1
```

**What just happened:** the `trait` block lists *signatures* (ending in `;`) that every implementor must supply, and one method with a body, the **default**. `Square` supplied only the two required methods and inherited `describe`, which calls the other two through `self`. `Circle` wrote its own `describe`, which replaces the default. The syntax `impl Trait for Type` reads like English. If you forget a required method, the compiler says so:

```text
error[E0046]: not all trait items implemented, missing: `name`
  --> i02_missing.rs:10:1
   |
 3 |     fn name(&self) -> String;
   |     ------------------------- `name` from trait
...
10 | impl Shape for Square {
   | ^^^^^^^^^^^^^^^^^^^^^ missing `name` in implementation
```

**How to read it:** the top pointer is the trait's declaration of `name`; the bottom pointer is the `impl` that lacks it. Add the method, or give the trait a default body.

One more rule: to call a trait's method, the trait must be **in scope** (`use`d). For traits defined in the same file, or in the *prelude* (the set of names Rust imports automatically, which includes `Clone`, `Default`, `Iterator`, `From`, `Into`, `ToString`), this is automatic; for others add `use some::Trait;`.

## 2. Using traits: bounds, `impl Trait` and `where`

A function that works with *any* `Shape` has three equivalent spellings:

```rust
fn print_area(shape: &impl Shape) {                 // 1. impl Trait in argument position
    println!("  area = {:.3}", shape.area());
}

fn total_area<T: Shape>(items: &[T]) -> f64 {       // 2. a named parameter with a bound
    let mut total = 0.0;
    for item in items { total += item.area(); }
    total
}

fn bigger_name<A, B>(a: &A, b: &B) -> String        // 3. a where clause
where
    A: Shape,
    B: Shape,
{
    if a.area() >= b.area() { a.name() } else { b.name() }
}
```

```text
== 2. trait bounds, impl Trait and where ==
  area = 4.000
  total_area of two squares = 10
  bigger_name = square
  returned impl Shape: square with area 1.00
```

**What just happened:** `&impl Shape` is shorthand for "a reference to some type `T` where `T: Shape`". Use the named form (`<T: Shape>`) when the *same* type must appear twice — in `total_area` the slice holds `T`s, all one type — or when the caller should be able to write the type with the turbofish. Use `where` when bounds get long: `T: Display + Clone + PartialOrd` plus a second parameter quickly becomes unreadable on one line. Combine bounds with `+`.

`impl Trait` also works in **return position**: `fn unit_square() -> impl Shape { Square { side: 1.0 } }`. The caller only knows it received "some `Shape`" and can use only `Shape` methods. It hides the concrete type — essential for returning closures and iterators (lessons 04 and 05) whose types you cannot even write. The function must still return *one* concrete type; returning a `Square` in one branch and a `Circle` in another is an error — that needs a trait object (section 6).

If you pass a type that lacks the ability, the error is E0277 and names the missing trait:

```rust
print_area(&5);
```

```text
error[E0277]: the trait bound `{integer}: Shape` is not satisfied
  --> i02_notimpl.rs:21:16
   |
21 |     print_area(&5);
   |     ---------- ^^ the trait `Shape` is not implemented for `{integer}`
   |     |
   |     required by a bound introduced by this call
   |
help: the trait `Shape` is implemented for `Square`
  --> i02_notimpl.rs:9:1
   |
 9 | impl Shape for Square {
   | ^^^^^^^^^^^^^^^^^^^^^
note: required by a bound in `print_area`
  --> i02_notimpl.rs:15:28
   |
15 | fn print_area(shape: &impl Shape) {
   |                            ^^^^^ required by this bound in `print_area`
```

**How to read it:** the `^^` marks the bad argument; `note: required by a bound` marks the bound that rejected it; and `help:` lists types that *do* implement the trait. Reading these three blocks tells you exactly what to implement or which argument to change.

## 3. Deriving the common traits

Many traits have an obvious implementation: compare field by field, copy every field, print the field names. The `#[derive(...)]` attribute asks the compiler to write it:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
struct Version {
    major: u32,
    minor: u32,
}
```

```text
== 3. derive ==
  Version { major: 1, minor: 4 } < Version { major: 1, minor: 10 } is true
  clone equals original: true
  default: Version { major: 0, minor: 0 }
  hashing: set size after inserting v1 twice = 1
  pretty debug:
Version {
    major: 1,
    minor: 10,
}
```

**What just happened:** `Debug` gave us `{:?}` and `{:#?}` (the pretty form); `Clone` gave `.clone()`; `PartialEq` and `Eq` gave `==`; `PartialOrd`/`Ord` gave `<` — comparing `major` first, then `minor`, so `1.4 < 1.10` (numbers, not text); `Hash` let the type go into a `HashSet` or be a `HashMap` key, where two inserts of an equal value left one entry; `Default` gave `Version::default()`, with every field at *its* default (0). All derived traits require every field to implement the trait too.

| Trait | Gives you | Python counterpart |
|---|---|---|
| `Debug` | `{:?}` developer printing | `__repr__` |
| `Display` | `{}` user printing, `.to_string()` (**never derived**) | `__str__` |
| `Clone` | `.clone()`, an explicit deep-ish copy | `copy.deepcopy` / `.copy()` |
| `Copy` | implicit bitwise copy on assignment (needs `Clone`) | immutables like `int` behave this way |
| `PartialEq`, `Eq` | `==`, `!=` | `__eq__` |
| `PartialOrd`, `Ord` | `<`, `>`, `.sort()`, `max()` | `__lt__` (`functools.total_ordering`) |
| `Hash` | usable as a hash key (needs `Eq`) | `__hash__` |
| `Default` | `T::default()`, `..Default::default()` | default arguments / `__init__()` with no args |

Why are there both `PartialEq` and `Eq`? Floating-point `NaN != NaN`, so `f64` is only *partially* equal — it implements `PartialEq` but not `Eq` (and so cannot be a `HashMap` key). Forgetting a derive gives E0369 with the exact fix:

```text
error[E0369]: binary operation `==` cannot be applied to type `Point`
 --> i02_nocopy.rs:9:22
  |
9 |     println!("{}", a == b);
  |                    - ^^ - Point
  |                    |
  |                    Point
  |
note: an implementation of `PartialEq` might be missing for `Point`
 --> i02_nocopy.rs:2:1
  |
2 | struct Point {
  | ^^^^^^^^^^^^ must implement `PartialEq`
help: consider annotating `Point` with `#[derive(PartialEq)]`
  |
2 + #[derive(PartialEq)]
3 | struct Point {
  |
```

## 4. Implementing std traits by hand: `Display`, `From`, `Add`

Some traits you must write yourself because only you know the right behaviour.

```rust
use std::fmt;
use std::ops::Add;

struct Celsius(f64);
struct Fahrenheit(f64);

impl fmt::Display for Celsius {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:.1} C", self.0)
    }
}

impl From<Fahrenheit> for Celsius {
    fn from(f: Fahrenheit) -> Celsius {
        Celsius((f.0 - 32.0) * 5.0 / 9.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point { x: i32, y: i32 }

impl Add for Point {
    type Output = Point;
    fn add(self, other: Point) -> Point {
        Point { x: self.x + other.x, y: self.y + other.y }
    }
}

let boiling: Celsius = Fahrenheit(212.0).into();
println!("{boiling}");
println!("{:?}", Celsius(21.55).to_string());
println!("{:?}", Point { x: 1, y: 2 } + Point { x: 10, y: 20 });
```

```text
== 4. Display, From/Into, Add ==
  212 F is 100.0 C
  to_string comes free with Display: "21.6 C"
  Point + Point = Point { x: 11, y: 22 }
```

**What just happened:**

- `Display::fmt` receives a **formatter** and writes into it with `write!`; once it exists, `{}` works and `.to_string()` exists for free (a blanket implementation: `impl<T: Display> ToString for T`).
- `From<Fahrenheit> for Celsius` defines a conversion. Implementing `From` gives you `Into` automatically, so `Fahrenheit(212.0).into()` works; the *annotation* `: Celsius` tells `into` the target. Rule: implement `From`, call `.into()`. (`From` is also what the `?` operator uses to convert errors, [lesson 11](../01-basics/11_error_handling.md).)
- `Add` is how Rust overloads `+`: `a + b` is just `Add::add(a, b)`. `type Output` names the result type. The other operators have traits too: `Sub`, `Mul`, `Neg`, `Index`, `AddAssign` for `+=`, ...
- `Default` has a one-line manual form as well: `impl Default for T { fn default() -> Self { … } }`, useful when the zero value is *not* all-zero (e.g. a port of 8080).

## 5. The orphan rule: who may implement what

You may implement a trait for a type **only if the trait or the type is defined in your own crate** (a crate is one compilation unit — one package of code). This is the **orphan rule**; it prevents two libraries from each providing a different `Display` for `Vec<i32>`, which would make the program's behaviour depend on which library was imported.

```rust
impl fmt::Display for Vec<i32> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "a vector")
    }
}
```

```text
error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate
 --> i02_orphan.rs:3:1
  |
3 | impl fmt::Display for Vec<i32> {
  | ^^^^^^^^^^^^^^^^^^^^^^--------
  |                       |
  |                       `Vec` is not defined in the current crate
  |
  = note: impl doesn't have any local type before any uncovered type parameters
  = note: for more information see https://doc.rust-lang.org/reference/items/implementations.html#orphan-rules
  = note: define and implement a trait or new type instead
```

**How to read it:** `Display` is foreign (std) and so is `Vec` — neither is ours, so we may not connect them. The last `note:` gives the two ways out: define **your own trait**, or wrap the foreign type in your own **newtype**: `struct Numbers(Vec<i32>);` and implement `Display for Numbers`. The newtype pattern costs nothing at run time and returns in the idiomatic-Rust lesson.

## 6. Trait objects: choosing the type at run time (a first look)

A generic `Vec<T>` holds items of *one* type. What if you want a list mixing squares and circles? Use a **trait object**: `dyn Shape` means "some value whose type implements `Shape`, found out at run time". Because its size is unknown, it lives behind a pointer — `Box<dyn Shape>` (a heap pointer, formally [lesson 06](06_smart_pointers_and_interior_mutability.md) of this section) or `&dyn Shape`.

```rust
let shapes: Vec<Box<dyn Shape>> = vec![
    Box::new(Square { side: 1.5 }),
    Box::new(Circle { radius: 2.0 }),
];
for s in &shapes {
    println!("{}", s.describe());
}
println!("{} bytes (a thin pointer is {})", size_of::<Box<dyn Shape>>(), size_of::<Box<Square>>());
```

```text
== 5. trait objects: different types, one list ==
  square with area 2.25
  round thing, radius 2
  Box<dyn Shape> is a fat pointer: 16 bytes (a thin one is 8)
```

**What just happened:** each item is a different struct, yet the loop treats them uniformly, and each call to `describe` finds the right version — the overridden one for the circle. A `Box<dyn Shape>` is a **fat pointer**: 16 bytes holding the address of the value *and* the address of a **vtable**, a small table of that type's method addresses. This is **dynamic dispatch**: one extra pointer hop per call, and the optimiser can no longer inline it. Generics use **static dispatch** (monomorphised, [lesson 01](01_generics.md)).

| | Generic `<T: Shape>` | Trait object `dyn Shape` |
|---|---|---|
| Method chosen | at compile time | at run time through a vtable |
| Mixed types in one collection | no (one `T`) | yes |
| Speed | fastest, inlinable | small indirection cost |
| Code size | one copy per type | one copy |
| Typical use | default choice | plugins, heterogeneous lists, hiding types |

Not every trait can be a trait object. A trait must be **dyn compatible** (older name: "object safe"): the compiler must be able to build a vtable for it. A method that returns `Self` breaks that, because the caller of `dyn Trait` does not know what `Self` is:

```text
error[E0038]: the trait `Cloneish` is not dyn compatible
  --> i02_notdyn.rs:14:28
   |
14 |     let items: Vec<Box<dyn Cloneish>> = vec![Box::new(A)];
   |                            ^^^^^^^^ `Cloneish` is not dyn compatible
   |
note: for a trait to be dyn compatible it needs to allow building a vtable
      for more information, visit <https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility>
  --> i02_notdyn.rs:2:28
   |
 1 | trait Cloneish {
   |       -------- this trait is not dyn compatible...
 2 |     fn duplicate(&self) -> Self;
   |                            ^^^^ ...because method `duplicate` references the `Self` type in its return type
   = help: consider moving `duplicate` to another trait
   = help: only type `A` implements `Cloneish`; consider using it directly instead.
```

Dispatch details (vtable layout, `where Self: Sized`, supertraits) are covered in an advanced lesson; for now remember the rule of thumb: **generics by default, `dyn` when you need a mix of types.**

## From Python

Python has two idioms for "anything with these methods": **duck typing** (just call the method) and, when you want it written down, **ABCs** or **`Protocol`**s.

```python
from abc import ABC, abstractmethod
from typing import Protocol

class Shape(ABC):                       # nominal: subclasses must opt in
    @abstractmethod
    def area(self) -> float: ...
    def describe(self) -> str:          # a "default method"
        return f"{self.name()} with area {self.area():.2f}"

class HasArea(Protocol):                # structural: anything with .area() fits
    def area(self) -> float: ...

def total_area(items: list[HasArea]) -> float:
    return sum(s.area() for s in items)
```

```rust
trait Shape {
    fn area(&self) -> f64;
    fn describe(&self) -> String { /* default */ String::new() }
}

fn total_area<T: Shape>(items: &[T]) -> f64 { /* ... */ 0.0 }
```

| Python | Rust |
|---|---|
| `ABC` + `@abstractmethod` | `trait` with required methods |
| concrete method on the ABC | default method in the trait |
| `class Square(Shape)` (inheritance) | `impl Shape for Square` (no inheritance: data and behaviour are separate) |
| `Protocol` (structural, checked by mypy only) | no structural typing: a type must explicitly `impl` the trait |
| duck typing (checked when the call runs) | bound `T: Trait` (checked when compiled) |
| `__repr__` / `__str__` | `Debug` / `Display` |
| `__eq__`, `__lt__`, `__hash__` | `PartialEq`, `PartialOrd`, `Hash` (usually derived) |
| `__add__` | `Add` |
| `__iter__` | `IntoIterator` ([lesson 05](05_iterators.md)) |
| a list of mixed objects | `Vec<Box<dyn Trait>>` |
| monkey-patching a method onto a class | impossible; the orphan rule governs who may implement what |

The mental-model shift: in Python you ask "does this object have `.area()`?" at the moment of the call, and a class gets behaviour by **inheriting**. In Rust a type gets behaviour by an explicit, separate **`impl Trait for Type`** block, which can even be written *after* the type exists (as long as the orphan rule allows) — there is no class hierarchy, and a trait's contract is checked before the program runs.

## Visualize it

```mermaid
flowchart TD
    T["trait Shape<br/>area, name, describe"]
    S["Square"]
    C["Circle"]
    T -.->|"impl Shape for"| S
    T -.->|"impl Shape for"| C
    S --> G["Generic: fn total_area of T<br/>compiler makes one copy per type"]
    C --> G
    S --> D["Trait object: Box of dyn Shape<br/>one list, vtable lookup at run time"]
    C --> D
```

**Reading the diagram:** the trait (top) is separate from the types; each `impl` is a dotted link saying "this type fulfils the contract". Below that, the same two types can be used in two ways. The **generic** route (left) resolves every call at compile time. The **trait-object** route (right) lets `Square` and `Circle` sit in one `Vec` and resolves calls through the vtable at run time.

## Common mistakes

- **Forgetting a required method (E0046).** The `impl` must provide every method without a default body. Read the "missing" list in the error.
- **Calling a trait method without the trait in scope.** For traits outside the prelude, add `use path::Trait;`. The error is "no method named … found", with a hint to import.
- **Deriving on a type with a non-conforming field.** `#[derive(Eq, Hash)]` fails if a field is an `f64`. Every field must implement the trait.
- **Trying to implement a foreign trait for a foreign type (E0117).** Wrap the type in a newtype, or define your own trait.
- **Returning two different types from `-> impl Trait`.** One function, one concrete type. Return `Box<dyn Trait>` for a run-time choice.
- **Reaching for `dyn Trait` first.** It works, but costs a pointer hop and loses inlining. Start with generics; use `dyn` for mixed collections.
- **Putting `Self`-returning methods in a trait you want as `dyn` (E0038).** Move them to another trait, or add `where Self: Sized` (see the advanced lesson).
- **Implementing `Into` instead of `From`.** `From` gives you `Into` for free; the reverse is not true. Implement `From`.
- **Printing with `{}` a type that only has `Debug`.** `{}` needs `Display`, which is never derived: write it, or use `{:?}`.

## Interview corner

**Q1. What is a trait, and how does it differ from an interface in Java or an ABC in Python?**

<details><summary>Answer</summary>

A trait is a set of method signatures (optionally with default bodies) that types implement in a separate `impl Trait for Type` block. Unlike inheritance, the implementation is not tied to the type's definition: you can implement your own trait for a std type, or a std trait for your type. Traits carry no data and give no subtype hierarchy; they are used as bounds on generics or as trait objects.
</details>

**Q2. Static vs dynamic dispatch — when do you use which?**

<details><summary>Answer</summary>

Generics (`T: Trait`, `impl Trait`) are monomorphised: calls are resolved at compile time, can be inlined, but produce a copy per type and require all types known at compile time. `dyn Trait` resolves calls through a vtable at run time, which allows heterogeneous collections and smaller code at the price of an indirect call. Default to generics; use `dyn` when types vary at run time.
</details>

**Q3. What is the orphan rule and why does it exist?**

<details><summary>Answer</summary>

A trait implementation is allowed only if the trait or the type is local to the current crate. It guarantees *coherence*: for any (trait, type) pair there is at most one implementation in the whole program, so adding a dependency cannot silently change behaviour. The workaround is a local newtype wrapper or a local trait.
</details>

**Q4. What do `From` and `Into` do, and which should you implement?**

<details><summary>Answer</summary>

`From<T> for U` defines a conversion from `T` to `U`; the standard library provides `impl<T, U: From<T>> Into<U> for T`, so you get `.into()` automatically. Implement `From`, and accept `impl Into<U>` in parameters when you want callers to pass either type. `?` also uses `From` to convert error types.
</details>

**Q5. Why are there `PartialEq` and `Eq`, `PartialOrd` and `Ord`?**

<details><summary>Answer</summary>

The "Partial" versions allow values that are not comparable to themselves or to each other — floating-point `NaN` is the standard case (`NaN != NaN`, and `NaN < 1.0` is false both ways). `Eq` and `Ord` promise a total, reflexive relation, and are required for things like `HashMap` keys, `BTreeMap` keys, and `.sort()`.
</details>

**Q6. What is `impl Trait` in return position useful for?**

<details><summary>Answer</summary>

It returns a value whose concrete type is hidden from the caller but known to the compiler (still static dispatch). It is the only way to return closures and long iterator chains without writing their unnameable types, and it keeps the public signature stable if the concrete type changes.
</details>

**Q7. What makes a trait not dyn compatible?**

<details><summary>Answer</summary>

Methods the compiler cannot build a vtable entry for: a method returning `Self` or taking `Self` by value in a way that needs the size, a method with generic type parameters, or an associated function without a `self` receiver (unless `where Self: Sized`). Such a trait is fine for generic bounds but cannot be written as `dyn Trait`.
</details>

## Exercises

Open `09-rust/code/exercises/src/traits.rs`, replace each `todo!()`, then run `cargo test -p exercises traits` (from `09-rust/code`) until all five tests pass. Each fails with "not yet implemented" until you write it. Reference solutions are in `09-rust/code/solutions/src/traits.rs`.

### Exercise 1 — a default method and an impl (easy)

The `Shape` trait has a default method `describe` with a `todo!()` body: return `"<name> with area <area>"` with the area to two decimals (`"square with area 4.00"`). Also implement `area` and `name` for `Square`. `Circle` is given as a worked example that overrides `describe`.

<details><summary>Solution</summary>

```rust
fn describe(&self) -> String {
    format!("{} with area {:.2}", self.name(), self.area())
}

impl Shape for Square {
    fn area(&self) -> f64 { self.side * self.side }
    fn name(&self) -> String { String::from("square") }
}
```
A default method can call the trait's other methods through `self` — it does not know the concrete type, only that it implements `Shape`.
</details>

### Exercise 2 — total area, statically dispatched (easy)

`total_area<T: Shape>(items: &[T]) -> f64`: add up the areas. The empty slice gives `0.0`.

<details><summary>Solution</summary>

```rust
pub fn total_area<T: Shape>(items: &[T]) -> f64 {
    let mut total = 0.0;
    for item in items {
        total += item.area();
    }
    total
}
```
The bound is the only thing that lets us call `.area()` on a `T`. All items are the same type here.
</details>

### Exercise 3 — describe a mixed list (medium)

`describe_all(shapes: &[Box<dyn Shape>]) -> Vec<String>`: the `describe()` of every shape, in order. The list can mix `Square`s and `Circle`s.

<details><summary>Solution</summary>

```rust
pub fn describe_all(shapes: &[Box<dyn Shape>]) -> Vec<String> {
    let mut out = Vec::new();
    for s in shapes {
        out.push(s.describe());
    }
    out
}
```
`s` is a `&Box<dyn Shape>`; method calls dereference automatically down to the trait object, and the vtable picks `Circle`'s override or the default.
</details>

### Exercise 4 — `From` and `Display` (medium)

Implement `From<Fahrenheit> for Celsius` (`(f - 32) * 5 / 9`) and `Display for Celsius` printing one decimal and `°C`, e.g. `100.0°C`.

<details><summary>Solution</summary>

```rust
impl From<Fahrenheit> for Celsius {
    fn from(f: Fahrenheit) -> Celsius {
        Celsius((f.0 - 32.0) * 5.0 / 9.0)
    }
}

impl fmt::Display for Celsius {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:.1}°C", self.0)
    }
}
```
The tests call `.into()` and `.to_string()`: both come for free from the two impls.
</details>

### Exercise 5 — `Add` and a multi-bound generic (hard)

Implement `Add` for `Vec2` (component-wise), then write `sum_all<T: Default + Copy + Add<Output = T>>(items: &[T]) -> T` so it works for `i32`, `f64` and `Vec2`, returning `T::default()` for an empty slice.

<details><summary>Solution</summary>

```rust
impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, other: Vec2) -> Vec2 {
        Vec2 { x: self.x + other.x, y: self.y + other.y }
    }
}

pub fn sum_all<T: Default + Copy + Add<Output = T>>(items: &[T]) -> T {
    let mut total = T::default();
    for &item in items {
        total = total + item;
    }
    total
}
```
`Default` supplies the starting value ("zero"), `Copy` lets us copy items out of the slice, and `Add<Output = T>` says `+` returns another `T`, so it can be stored back in `total`.
</details>

## Recap

- A **trait** is a set of method signatures (with optional default bodies); `impl Trait for Type` makes a type fulfil it.
- Functions demand abilities with **bounds**: `<T: A + B>`, `&impl Trait`, or a `where` clause; `impl Trait` can also be returned.
- `#[derive]` writes the obvious `Debug`, `Clone`, `PartialEq`, `Eq`, `Hash`, `PartialOrd`, `Ord` and `Default`; `Display` you write yourself.
- Implement `From` (you get `Into`), `Display` (you get `to_string`) and operator traits such as `Add`.
- The **orphan rule**: you may implement a trait only if the trait or the type is yours; use a newtype or your own trait otherwise.
- **Generics** dispatch statically (fast, one type per use); **`dyn Trait`** dispatches through a vtable (mixed types, small cost), and only for dyn-compatible traits.
- Python's ABCs, protocols and dunder methods map onto traits, but Rust checks them at compile time and has no inheritance.

## Go deeper

- [The Rust Book — 10.2 Traits: Defining Shared Behavior](https://doc.rust-lang.org/book/ch10-02-traits.html) — the canonical lesson, including bounds, `impl Trait` and blanket implementations.
- [The Rust Book — 18.2 Using Trait Objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html) — `dyn Trait` with a worked GUI example.
- [Rust by Example — Traits](https://doc.rust-lang.org/rust-by-example/trait.html) — runnable examples for derive, `dyn`, operator overloading and more.
- [Rust Reference — Implementations and the orphan rules](https://doc.rust-lang.org/reference/items/implementations.html) — the precise coherence rules behind E0117.
- [std docs — `std::fmt::Display`](https://doc.rust-lang.org/std/fmt/trait.Display.html) — how to implement `Display`, with the `Debug` comparison.
- [std docs — `std::convert::From`](https://doc.rust-lang.org/std/convert/trait.From.html) — `From`, `Into` and when to implement which.
- [Rust error index — E0277](https://doc.rust-lang.org/error_codes/E0277.html) — the "trait bound not satisfied" error.

**Next:** [lesson 03 — Lifetimes](03_lifetimes.md).
