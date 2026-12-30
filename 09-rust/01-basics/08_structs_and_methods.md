# Structs and methods — grouping data and attaching behaviour

**09 · Rust › Basics · Lesson 08** · ~75 min · Level: Core · Prerequisites: [Lesson 06 — Ownership](06_ownership.md), [Lesson 07 — References and borrowing](07_references_and_borrowing.md) · updated: 2026-11-12

> **Run the example:** `cargo run -p examples --bin 08_structs_and_methods` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises structs_and_methods` · solutions in `code/solutions/src/structs_and_methods.rs` (`cargo test -p solutions`)

## What you'll learn

- Define **named**, **tuple** and **unit** structs and create values from them.
- Use **field init shorthand** and **struct update syntax** (`..base`) and know when the latter moves data.
- Write `impl` blocks with **associated functions** (like `new`) and **methods** taking `&self`, `&mut self` or `self`.
- Choose the right receiver for a method and read the error when you pick wrong.
- Add `#[derive(Debug, Clone, PartialEq)]` and print values with `{:?}` and `{:#?}`.
- Map Python classes and dataclasses onto Rust structs.

## Big picture

So far your values were single numbers, strings or tuples. Real programs group related data: a user has a name, an email and an age. A **struct** is a named bundle of fields — the Rust counterpart of a plain Python class that only holds data. An `impl` block then attaches **functions** to the type, which is how Rust does "methods".

An analogy: a struct is a **form with labelled boxes** (name, email, age). The `impl` block is the **list of things you can do with a filled-in form** — compute its total, mark it as paid, archive it.

Rust has no inheritance and no constructors as special syntax. Data lives in structs, behaviour in `impl` blocks (and later in *traits*, the intermediate section), and ownership rules from lessons 06–07 decide how methods may use `self`.

| Kind | Looks like | Use when |
|---|---|---|
| Named-field struct | `struct User { name: String, age: u32 }` | the default; fields have meaning |
| Tuple struct | `struct Meters(f64);` | wrapping one value to give it a distinct type |
| Unit struct | `struct Marker;` | a type with no data, only behaviour (rare) |

## 1. Named structs

```rust
struct User {
    name: String,
    email: String,
    age: u32,
    active: bool,
}

fn make_user(name: String, email: String) -> User {
    User {
        name,      // field init shorthand: same as `name: name`
        email,
        age: 18,
        active: true,
    }
}

let mut u1 = make_user(String::from("Asha"), String::from("asha@example.com"));
u1.age += 1;
```

Output from the example program:

```text
== 1. a named struct ==
  Asha <asha@example.com>, age 18
  after a birthday: 19
```

**What just happened:** you create a struct by naming every field (in any order) and read a field with a dot. `name,` alone is **field init shorthand** for `name: name`. Mutability belongs to the *binding*: `let mut u1` makes **all** fields changeable; there is no way to mark only one field `mut`. Leave off `mut` and an assignment is refused:

```rust
let p = Point { x: 1, y: 2 };
p.x = 10;
```

```text
error[E0594]: cannot assign to `p.x`, as `p` is not declared as mutable
 --> l08_notmut.rs:8:5
  |
8 |     p.x = 10;
  |     ^^^^^^^^ cannot assign
  |
help: consider changing this to be mutable
  |
7 |     let mut p = Point { x: 1, y: 2 };
  |         +++
```

**How to read it:** the first line names exactly what you tried (`p.x`) and why it failed (`p` is not `mut`); the `help:` shows the one-word fix. A struct also **must be built with every field**:

```text
error[E0063]: missing field `y` in initializer of `Point`
 --> l08_missing_field.rs:7:13
  |
7 |     let p = Point { x: 1 };
  |             ^^^^^ missing `y`
```

There is no default value and no `None`: if a field can be absent, its type must say so (`Option<T>`, [lesson 09](09_enums_and_pattern_matching.md)).

## 2. Struct update syntax

To build a value that is "like that one, except…", write `..base` last:

```rust
let u2 = User {
    name: String::from("Ben"),
    email: String::from("ben@example.com"),
    ..u1.clone()   // remaining fields (age, active) come from a clone of u1
};
println!("u2 = {u2:?}");
```

```text
== 2. struct update syntax ==
  u2 = User { name: "Ben", email: "ben@example.com", age: 19, active: true }
  u1 == u2? false
```

**What just happened:** `age` and `active` were taken from `u1`. The trap: the fields taken from the base are **moved** ([lesson 06](06_ownership.md)) unless they are `Copy`. Without the `.clone()`, taking the `email` out of `u1` leaves `u1` partly moved:

```text
error[E0382]: borrow of moved value: `u1.email`
  --> l08_update_move.rs:19:20
   |
14 |       let u2 = User {
   |  ______________-
15 | |         name: String::from("Ben"),
16 | |         ..u1
17 | |     };
   | |_____- value moved here
18 |       println!("{u2:?}");
19 |       println!("{}", u1.email);
   |                      ^^^^^^^^ value borrowed here after move
   |
   = note: move occurs because `u1.email` has type `String`, which does not implement the `Copy` trait
```

**How to read it:** the compiler tells you precisely *which field* (`u1.email`) was moved and where. Only the `email` moved, because `name` was overridden and `age` is `Copy`. (This `User` has no `active` field, to keep the case short.)

## 3. Tuple structs and unit structs

A **tuple struct** has fields without names; you reach them by position. Its great use is the **newtype pattern**: a one-field wrapper that makes two things with the same representation into different types, so you can't pass metres where seconds are expected.

```rust
struct Meters(f64);
struct Marker;           // unit struct: no fields

let d = Meters(12.5);
println!("{:?} -> inner value {}", d, d.0);
```

```text
== 3. tuple and unit structs ==
  Meters(12.5) -> inner value 12.5
  Marker
```

**What just happened:** `d.0` is the first (and only) field. `Meters` and a bare `f64` are *different types* even though they hold the same bits — mixing them up is a compile error. A unit struct occupies no memory; it is a name for "a thing with behaviour but no data" (you will meet them with traits).

## 4. Methods and associated functions

Behaviour goes in an `impl` block. Everything inside is an **associated function**. If the first parameter is `self` in some form, it's a **method** and you call it with a dot; otherwise it's called with `Type::name(…)`.

```rust
impl Rectangle {
    fn new(width: u32, height: u32) -> Rectangle {      // associated function
        Rectangle { width, height }
    }
    fn square(side: u32) -> Self {                      // `Self` = Rectangle
        Self::new(side, side)
    }
    fn area(&self) -> u32 {                             // reads
        self.width * self.height
    }
    fn grow(&mut self, by: u32) {                       // changes in place
        self.width += by;
        self.height += by;
    }
    fn into_square(self) -> Rectangle {                 // consumes
        let side = self.width.max(self.height);
        Rectangle::square(side)
    }
}
```

The three receivers are the borrowing rules from [lesson 07](07_references_and_borrowing.md) applied to the object:

| Receiver | Meaning | Short for | After the call |
|---|---|---|---|
| `&self` | read-only borrow | `self: &Self` | the caller still owns and can use the value |
| `&mut self` | exclusive borrow, may change fields | `self: &mut Self` | the caller still owns it, now changed |
| `self` | takes ownership | `self: Self` | the value is **moved** and unusable (unless `Copy`) |

```text
== 4. methods and associated functions ==
  area = 12
  can Rectangle { width: 5, height: 5 } hold Rectangle { width: 3, height: 4 }? true
  after grow(2): Rectangle { width: 5, height: 6 }, area 30
  into_square: Rectangle { width: 6, height: 6 }
```

**What just happened:** `r.area()` worked although `area` wants `&self`: Rust inserts the `&` (and `&mut`) for you at a method call — **automatic referencing** — so you rarely write `(&r).area()`. `grow(2)` turned `3×4` into `5×6` in place. `into_square` ate `r`: the value was *moved into* the method, so using `r` afterwards is an error:

```text
error[E0382]: use of moved value: `t`
  --> l08_self_consumed.rs:15:26
   |
12 |     let t = Ticket { id: 7 };
   |         - move occurs because `t` has type `Ticket`, which does not implement the `Copy` trait
13 |     let id = t.close();
   |                ------- `t` moved due to this method call
14 |     println!("closed {id}");
15 |     println!("again {}", t.close());
   |                          ^ value used here after move
   |
note: `Ticket::close` takes ownership of the receiver `self`, which moves `t`
  --> l08_self_consumed.rs:6:14
   |
 6 |     fn close(self) -> u32 {
   |              ^^^^
```

**How to read it:** the `note:` at the bottom is the key — it points to the method signature and says "takes ownership of the receiver `self`". Pick `&self` unless you have a reason; use `self` for transformations that make the old value pointless (`into_…`, builders).

```mermaid
flowchart TD
    Q{"What does the method do with the value?"}
    Q -->|"only reads it"| A["&self"]
    Q -->|"changes it in place"| B["&mut self"]
    Q -->|"turns it into something else<br/>or finishes with it"| C["self"]
    Q -->|"no value needed yet,<br/>creating one"| D["no self: associated function"]
```

## 5. Deriving Debug, Clone and PartialEq

A new struct can't be printed with `{:?}` or compared with `==`. Printing without `Debug`:

```text
error[E0277]: `Point` doesn't implement `Debug`
 --> l08_nodebug.rs:8:15
  |
8 |     println!("{p:?}");
  |               ^^^^^ `Point` cannot be formatted using `{:?}` because it doesn't implement `Debug`
  |
  = help: the trait `Debug` is not implemented for `Point`
help: consider annotating `Point` with `#[derive(Debug)]`
  |
1 + #[derive(Debug)]
2 | struct Point {
  |
```

**How to read it:** `E0277` means "a required **trait** is missing" (a trait is a set of capabilities; lesson 02 of the intermediate section). The compiler suggests the fix: `#[derive(...)]` asks it to generate the code for you.

| Derive | Gives you | Needs |
|---|---|---|
| `Debug` | `{:?}` and `{:#?}` output for programmers | all fields are `Debug` |
| `Clone` | `.clone()`: a deep copy, field by field | all fields are `Clone` |
| `PartialEq` | `==` and `!=`, comparing field by field | all fields are `PartialEq` |

```rust
#[derive(Debug, Clone, PartialEq)]
struct Rectangle { width: u32, height: u32 }

let small = Rectangle::new(1, 2);
println!("{small:?}");
println!("{small:#?}");
```

```text
== 5. Debug printing: {:?} vs {:#?} ==
  Rectangle { width: 1, height: 2 }
Rectangle {
    width: 1,
    height: 2,
}
  clone equals original: true
```

**What just happened:** `{:?}` prints on one line, `{:#?}` ("pretty") prints one field per line, which is much easier to read for nested data. Note that the `{{:?}}` in the example's heading is how you print a literal brace in a format string. `derive(Clone)` plus `==` confirmed the clone equals the original.

## 6. A method call is a function call

```rust
rect.area()               // method syntax
Rectangle::area(&rect)    // the same call written as a plain function
```

```text
== 6. a method call is sugar for a function call ==
  rect.area() = 42, Rectangle::area(&rect) = 42
```

`self` is just a first parameter with a special name. That is why the receiver choice (`&self`, `&mut self`, `self`) is the same decision you'd make for any function parameter in [lesson 07](07_references_and_borrowing.md).

## From Python

A Python class bundles data, construction and methods in one block. Rust splits them: **`struct`** for data, **`impl`** for functions, **derive** for boilerplate.

```python
from dataclasses import dataclass

@dataclass
class Rectangle:
    width: int
    height: int

    def area(self):
        return self.width * self.height

    def grow(self, by):
        self.width += by
        self.height += by

r = Rectangle(3, 4)
print(r)            # Rectangle(width=3, height=4)
r.grow(2)
print(r == Rectangle(5, 6))   # True
```

```rust
#[derive(Debug, Clone, PartialEq)]
struct Rectangle { width: u32, height: u32 }

impl Rectangle {
    fn new(width: u32, height: u32) -> Self { Self { width, height } }
    fn area(&self) -> u32 { self.width * self.height }
    fn grow(&mut self, by: u32) { self.width += by; self.height += by; }
}

let mut r = Rectangle::new(3, 4);
println!("{r:?}");                         // Rectangle { width: 3, height: 4 }
r.grow(2);
println!("{}", r == Rectangle::new(5, 6)); // true
```

| Python | Rust |
|---|---|
| `class` / `@dataclass` | `struct` + `impl`; `#[derive(...)]` plays the dataclass role |
| `__init__` | no special syntax: an associated function, by convention `new` |
| `self` is explicit, always the same | `&self`, `&mut self` or `self`: *how* the method uses the value is in the signature |
| `__repr__` | `#[derive(Debug)]` (or a hand-written `Debug`) |
| `__eq__` | `#[derive(PartialEq)]` |
| `copy.copy(obj)` / `deepcopy` | `#[derive(Clone)]` and `.clone()` |
| any attribute can be added or changed later | the field list is fixed; mutability is on the binding |
| inheritance | none: composition for data, traits for shared behaviour |
| `Optional` attribute defaulting to `None` | a field of type `Option<T>`, set explicitly |
| `namedtuple` / `NamedTuple` | tuple struct or a small named struct |

The mental-model shift: in Python an object is a bag you can reach into and mutate from anywhere. In Rust a struct value has **one owner**, and a method states in its signature whether it only looks, edits or consumes. Field privacy is also by module rather than by naming convention — [lesson 12](12_modules_crates_and_cargo.md).

## Visualize it

Memory picture of `let r = Rectangle::new(3, 4);` and of a `User` holding a `String`:

```mermaid
flowchart LR
    subgraph stackr["Stack: r (Rectangle)"]
        w["width = 3"]
        h["height = 4"]
    end
    subgraph stacku["Stack: u (User)"]
        n["name: ptr, len, cap"]
        a["age = 19"]
    end
    subgraph heap["Heap"]
        t["A | s | h | a"]
    end
    n --> t
```

**Reading the diagram:** a struct is laid out as its fields, side by side, in one block — `Rectangle` is 8 bytes of two `u32`s with no header and no hidden pointers. A `String` field is the usual pointer-length-capacity triple whose text lives on the heap. Because the struct *owns* its `String`, dropping a `User` drops the text too, and moving a `User` moves the ownership of everything inside (which is why `..u1` can leave it partly moved). Compare that with a Python object: a reference to a dictionary of references to other objects.

## Common mistakes

- **Forgetting `mut` on the binding (E0594 / E0596).** Even a method with `&mut self` needs `let mut x`. Declare the variable `mut`, not the field.
- **Initialising only some fields (E0063).** Every field must be given. Use `Option<T>` for "may be absent", or `..base` for defaults.
- **Using `..base` and then touching `base`.** Non-`Copy` fields move out of it. Clone the base, or only use fields you left in place.
- **Choosing `self` when `&self` is enough.** Callers lose their value after the call. Default to `&self`, then `&mut self`.
- **Calling an associated function with a dot (`r.new(…)`).** Without a `self` parameter it needs `Type::name(…)`.
- **Printing a struct without `Debug` (E0277).** Add `#[derive(Debug)]`.
- **Deriving `Copy` on a struct that owns a `String`.** Not possible: `Copy` needs every field to be `Copy` ([lesson 06](06_ownership.md)). Use `Clone`.
- **Recreating inheritance.** Resist it; put shared behaviour behind a trait and share data by composition.

## Interview corner

**Q1. What is the difference between a method and an associated function?**

<details><summary>Answer</summary>

Both are defined in an `impl` block. A method's first parameter is some form of `self` (`self`, `&self`, `&mut self`), so it is called with dot syntax on a value. An associated function has no `self` and is called through the type: `Rectangle::new(3, 4)`. Constructors are ordinary associated functions, conventionally named `new`.
</details>

**Q2. Explain `&self`, `&mut self` and `self`.**

<details><summary>Answer</summary>

`&self` borrows the value immutably (many callers can run it at once), `&mut self` borrows it exclusively so the method may change fields, and `self` takes ownership, so the value is moved into the call and the caller can't use it afterwards (unless it is `Copy`). They are the borrowing rules of [lesson 07](07_references_and_borrowing.md) applied to the receiver.
</details>

**Q3. What does `#[derive(Debug, Clone, PartialEq)]` do?**

<details><summary>Answer</summary>

It asks the compiler to generate implementations of those traits for the type, field by field. That gives `{:?}` formatting, `.clone()` and `==`. It requires each field's type to implement the trait too.
</details>

**Q4. What is the newtype pattern and why use it?**

<details><summary>Answer</summary>

A tuple struct with one field, such as `struct Meters(f64);`. It creates a distinct type with no runtime cost, so the type checker prevents mixing it with other `f64` quantities (seconds, dollars) and lets you attach methods or trait impls to a type you don't own.
</details>

**Q5. Why can `..base` in struct update syntax make `base` unusable?**

<details><summary>Answer</summary>

Fields not listed are taken from `base` by value. `Copy` fields are copied; others such as `String` are moved, leaving `base` partially moved (E0382 if you use that field later). Clone the base first if you need it again.
</details>

**Q6. Can you mark just one field of a struct as mutable?**

<details><summary>Answer</summary>

No. Mutability is a property of the binding (or of the reference): `let mut x` makes all fields changeable, `let x` none. For per-field interior mutability you would use `Cell`/`RefCell` (smart-pointer lesson).
</details>

## Exercises

Open `09-rust/code/exercises/src/structs_and_methods.rs`, replace each `todo!()`, then run `cargo test -p exercises structs_and_methods` (from `09-rust/code`) until all five tests pass. The struct definitions are provided. Reference solutions: `09-rust/code/solutions/src/structs_and_methods.rs`.

### Exercise 1 — new and area (easy)

`Rectangle::new(width, height)` builds a value; `area(&self)` returns `width * height`.

<details><summary>Solution</summary>

```rust
pub fn new(width: u32, height: u32) -> Rectangle {
    Rectangle { width, height }
}

pub fn area(&self) -> u32 {
    self.width * self.height
}
```
`new` has no `self`: it's an associated function. `area` only reads, so `&self`.
</details>

### Exercise 2 — can hold (easy)

`can_hold(&self, other: &Rectangle) -> bool`: true when both of `self`'s sides are at least as large as `other`'s.

<details><summary>Solution</summary>

```rust
pub fn can_hold(&self, other: &Rectangle) -> bool {
    self.width >= other.width && self.height >= other.height
}
```
Two shared borrows at once are fine; a rectangle can hold itself.
</details>

### Exercise 3 — scale in place (medium)

`scale(&mut self, factor: u32)`: multiply both sides by `factor`.

<details><summary>Solution</summary>

```rust
pub fn scale(&mut self, factor: u32) {
    self.width *= factor;
    self.height *= factor;
}
```
A `&mut self` method changes the caller's value; the caller needs `let mut r`.
</details>

### Exercise 4 — consume into a square (medium)

`into_square(self) -> Rectangle`: return a square whose side is the larger of the two sides.

<details><summary>Solution</summary>

```rust
pub fn into_square(self) -> Rectangle {
    let side = self.width.max(self.height);
    Rectangle::new(side, side)
}
```
Taking `self` by value means the rectangle is used up. Because both fields are `Copy`, the code reads them freely.
</details>

### Exercise 5 — update syntax (hard)

`with_port(base: &Config, port: u16) -> Config`: return a copy of `base` with a different port. The base must stay unchanged.

<details><summary>Solution</summary>

```rust
pub fn with_port(base: &Config, port: u16) -> Config {
    Config {
        port,
        ..base.clone()
    }
}
```
`base` is only borrowed, so we can't move its `String` out: clone it, then override `port`. `port,` is the field init shorthand.
</details>

## Recap

- `struct` groups named fields; tuple structs wrap values (newtypes); unit structs carry no data.
- Every field must be given; mutability belongs to the binding, not to single fields.
- `..base` fills the rest of a struct from another, **moving** non-`Copy` fields.
- `impl` holds associated functions (`Type::new`) and methods (`&self` reads, `&mut self` edits, `self` consumes).
- `#[derive(Debug, Clone, PartialEq)]` generates printing, copying and comparison; `{:#?}` pretty-prints.
- Rust has no inheritance: share behaviour with traits, data with composition.

## Go deeper

- [The Rust Book — 5. Using Structs to Structure Related Data](https://doc.rust-lang.org/book/ch05-00-structs.html) — defining, instantiating and the rectangle example.
- [The Rust Book — 5.3 Method Syntax](https://doc.rust-lang.org/book/ch05-03-method-syntax.html) — receivers and associated functions.
- [Rust by Example — Structures](https://doc.rust-lang.org/rust-by-example/custom_types/structs.html) — all three kinds, runnable.
- [Rust by Example — Derive](https://doc.rust-lang.org/rust-by-example/trait/derive.html) — the list of derivable traits.
- [std docs — the Debug trait](https://doc.rust-lang.org/std/fmt/trait.Debug.html) — what `{:?}` and `{:#?}` do.
- [Rust error index — E0382](https://doc.rust-lang.org/error_codes/E0382.html) — use of moved value (the `self` and `..base` cases).
- [Rust error index — E0277](https://doc.rust-lang.org/error_codes/E0277.html) — missing trait implementation.

**Next:** [lesson 09 — Enums and pattern matching](09_enums_and_pattern_matching.md).
