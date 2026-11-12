# Advanced traits — associated types, operators, supertraits and the orphan rule

**09 · Rust › Advanced · Lesson 03** · ~75 min · Level: Core · Prerequisites: [Lesson 01 — Generics](../02-intermediate/01_generics.md), [Lesson 02 — Traits](../02-intermediate/02_traits.md), [Lesson 05 — Iterators](../02-intermediate/05_iterators.md) · updated: 2026-11-13

> **Run the example:** `cargo run -p examples --bin a03_advanced_traits` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises advanced_traits` · solutions in `code/solutions/src/advanced_traits.rs` (`cargo test -p solutions`)

## What you'll learn

- Choose between an **associated type** and a **generic parameter** on a trait, and say what each allows.
- Overload operators (`+`, `*`, `-x`) by implementing the traits in **`std::ops`**, including a different right-hand-side type.
- Build trait hierarchies with **supertraits**.
- Disambiguate same-named methods with **fully qualified syntax** (`<Type as Trait>::method`).
- Write a **blanket implementation** (`impl<T: Bound> Trait for T`) and recognise **marker traits**.
- Explain the **orphan rule** and work around it with the **newtype pattern**.

## Big picture

The intermediate traits lesson taught the core: a trait is a set of methods a type promises to have, and you can use it as a bound or as `dyn Trait`. Real libraries go further. `Iterator` has a type inside it. `a + b` is a trait call. `ToString` is implemented for *every* type that can be displayed, without anyone writing `impl ToString for i32`. This lesson explains those mechanisms, so the standard library stops looking like magic.

Analogy: a trait is a **job description**. Associated types are blanks the employee fills in once ("the tool you use is ___"). A generic parameter is a job that can be done *for several clients* ("translate into ___"), so one person may hold it several times. A supertrait is a prerequisite ("to be a pilot you must first be a licensed passenger"). A blanket impl is a rule posted to all staff ("everyone who can speak can also shout").

| Feature | Syntax | Lets you |
|---|---|---|
| Associated type | `trait T { type Item; }` | tie one output type to each implementor |
| Generic trait | `trait T<Rhs> { }` | implement the same trait several times for one type |
| Default type parameter | `trait Add<Rhs = Self>` | make the common case short |
| Supertrait | `trait A: B + C` | require other traits first |
| Fully qualified syntax | `<X as T>::f()` | pick one of several same-named functions |
| Blanket impl | `impl<T: B> A for T` | give a capability to all types with a bound |
| Newtype | `struct W(Vec<String>);` | implement a foreign trait for a foreign type indirectly |

## 1. Associated types versus generic parameters

Here is a trait with an **associated type**: a placeholder type that each implementor must name.

```rust
trait Stream {
    type Item;
    fn next_item(&mut self) -> Option<Self::Item>;
}

struct Evens(u32);

impl Stream for Evens {
    type Item = u32;
    fn next_item(&mut self) -> Option<u32> {
        self.0 += 2;
        Some(self.0)
    }
}
```

This is exactly how `Iterator` is defined (`type Item;` and `fn next(&mut self) -> Option<Self::Item>`), which you used in the iterators lesson without seeing it. Compare with a **generic trait**, where the type is a parameter of the trait itself:

```rust
trait ConvertTo<T> {
    fn convert(&self) -> T;
}

impl ConvertTo<f64> for Celsius { /* ... */ }
impl ConvertTo<String> for Celsius { /* ... */ }
```

```text
== 1. associated type vs generic parameter ==
  Evens yields Some(2) then Some(4) (one Item type: u32)
  Celsius converts to f64 212 and to String "100.0 degrees C" (one impl per target)
```

**What just happened:** `Evens` yields `u32` and only `u32`; a caller writing `evens.next_item()` never has to say which `Item` it means, because there is only one. `Celsius` implements `ConvertTo` twice, once per target type, and the caller picks one by writing a type annotation (`let as_f: f64 = c.convert();`). Both designs are right for different jobs. The rule of thumb:

- **Associated type**: "for a given implementor there is *one natural answer*" (an iterator has one item type; a `Deref` has one target).
- **Generic parameter**: "the same type can reasonably do this *for several* `T`" (convert to several targets; `From<A>` and `From<B>` for one type).

What does an associated type buy you? Look at the error when you try to implement it twice:

```rust
impl Container for Nums { type Item = i32;    /* ... */ }
impl Container for Nums { type Item = String; /* ... */ }
```

```text
error[E0119]: conflicting implementations of trait `Container` for type `Nums`
  --> a03_assoc_generic.rs:15:1
   |
 8 | impl Container for Nums {
   | ----------------------- first implementation here
...
15 | impl Container for Nums {
   | ^^^^^^^^^^^^^^^^^^^^^^^ conflicting implementation for `Nums`

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0119`.
```

**How to read it:** `E0119`, "conflicting implementations": the compiler allows only one `Container` per type, so `Item` is *determined by the type*. This is the point: callers and generic functions can write `Container<Item = i32>` or just `C::Item` without extra parameters, and inference never has to guess.

## 2. Operator overloading with `std::ops`

In Rust, `a + b` is sugar for `Add::add(a, b)`. Every operator has a trait in **`std::ops`** (`Add`, `Sub`, `Mul`, `Div`, `Neg`, `Index`, `AddAssign`, ...), and you overload it by implementing the trait. Python has the same idea in dunder methods (`__add__`).

```rust
use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point { x: i32, y: i32 }

impl Add for Point {
    type Output = Point;
    fn add(self, rhs: Point) -> Point {
        Point { x: self.x + rhs.x, y: self.y + rhs.y }
    }
}
```

The definition of the trait in the standard library is:

```rust
trait Add<Rhs = Self> {
    type Output;
    fn add(self, rhs: Rhs) -> Self::Output;
}
```

Two features from this lesson are on one line. `Rhs = Self` is a **default type parameter**: if you write `impl Add for Point` without saying what is on the right-hand side, it means `Add<Point>`. `type Output` is an associated type: the result of `+` need not be the same type as the inputs. Use both to add values of *different* types:

```rust
struct Millimeters(u32);
struct Meters(u32);

impl Add<Meters> for Millimeters {
    type Output = Millimeters;
    fn add(self, rhs: Meters) -> Millimeters {
        Millimeters(self.0 + rhs.0 * 1000)
    }
}

impl Mul<i32> for Point { /* scale by a number */ }
```

```text
== 2. operator overloading ==
  Point + Point = Point { x: 11, y: 22 }
  Point * 3     = Point { x: 33, y: 66 }
  500 mm + 2 m  = Millimeters(2500)
```

**What just happened:** `Point + Point` used the default `Rhs = Self`. `Millimeters(500) + Meters(2)` used `Add<Meters>`, so the units line up and the result is in millimetres. `Point * 3` is `Mul<i32>` for `Point`. Notice that `add` takes `self` **by value**; because `Point` is `Copy`, using `p` afterwards is fine. For a non-`Copy` type such as a big matrix you would also implement `Add<&Matrix> for &Matrix` so that `&a + &b` does not consume the operands.

Two limits to remember. You can overload only the operators that have traits (not `=`, `&&`, `||`, or `?` in the general sense). And the orphan rule (section 6) forbids implementing `Add` between two foreign types.

## 3. Supertraits: a trait that requires other traits

A **supertrait** is a trait your trait builds on. Write it with a colon: `trait Greeter: Named + Display` means "to implement `Greeter`, a type must already implement `Named` and `Display`". In return, the default methods of `Greeter` may call methods from both.

```rust
trait Named { fn name(&self) -> String; }

trait Greeter: Named + fmt::Display {
    fn greet(&self) -> String {
        format!("Hello, {}! ({})", self.name(), self)
    }
}
```

```text
== 3. supertraits ==
  Hello, R2! (robot model 2)
```

**What just happened:** `greet` used `self.name()` from `Named` and formatted `self` with `{}` from `Display`. Neither is a method of `Greeter`: the supertrait bound makes them available. Supertraits are the Rust way to do "inheritance of behaviour": `Eq: PartialEq`, `Ord: Eq + PartialOrd`, and `Error: Debug + Display` are all supertrait relationships. Note that this is *not* inheritance of data, and a `Greeter` is not a subclass of anything. If a type forgets a prerequisite:

```text
error[E0277]: `Robot` doesn't implement `std::fmt::Display`
  --> a03_supertrait.rs:21:18
   |
21 | impl Greeter for Robot {}
   |                  ^^^^^ unsatisfied trait bound
   |
help: the trait `std::fmt::Display` is not implemented for `Robot`
  --> a03_supertrait.rs:13:1
   |
13 | struct Robot;
   | ^^^^^^^^^^^^
note: required by a bound in `Greeter`
  --> a03_supertrait.rs:7:24
   |
 7 | trait Greeter: Named + Display {
   |                        ^^^^^^^ required by this bound in `Greeter`

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0277`.
```

**How to read it:** `E0277`, "unsatisfied trait bound": the error points at `impl Greeter for Robot {}` and names the missing `Display`. The last note says where the requirement is declared: in the `trait Greeter: Named + Display` line.

## 4. Fully qualified syntax

Nothing stops a type from having several methods with the same name: one inherent, and one from each trait it implements.

```rust
trait Pilot  { fn fly(&self) -> String; }
trait Wizard { fn fly(&self) -> String; }
struct Human;
impl Pilot for Human  { /* "captain speaking" */ }
impl Wizard for Human { /* "Up!" */ }
impl Human { fn fly(&self) -> String { "flapping arms".to_string() } }
```

```text
== 4. fully qualified syntax ==
  h.fly()           = flapping arms
  Pilot::fly(&h)    = captain speaking
  Wizard::fly(&h)   = Up!
```

**What just happened:** a plain `h.fly()` calls the **inherent** method (the one written directly in `impl Human`); it always wins. To call a trait's version, name the trait: `Pilot::fly(&h)` works because the argument `&h` tells the compiler which type. The long form `<Human as Wizard>::fly(&h)` is **fully qualified syntax**: "treat `Human` as a `Wizard` and call `fly`".

Functions *without* a `self` have no argument for the compiler to inspect, so the trait name alone is not enough:

```rust
trait Animal { fn baby_name() -> String; }
struct Dog;
impl Dog    { fn baby_name() -> String { "Spot".to_string() } }
impl Animal for Dog { fn baby_name() -> String { "puppy".to_string() } }

println!("{}", <Dog>::baby_name());   // inherent: Spot
println!("{}", Animal::baby_name());  // which type?
```

```text
error[E0790]: cannot call associated function on trait without specifying the corresponding `impl` type
  --> a03_ambiguous.rs:21:20
   |
 2 |     fn baby_name() -> String;
   |     ------------------------- `Animal::baby_name` defined here
...
21 |     println!("{}", Animal::baby_name());
   |                    ^^^^^^^^^^^^^^^^^^^ cannot call associated function of trait
   |
help: use the fully-qualified path to the only available implementation
   |
21 |     println!("{}", <Dog as Animal>::baby_name());
   |                    +++++++       +

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0790`.
```

**How to read it:** `E0790`: "cannot call associated function on trait without specifying the corresponding `impl` type". `Animal::baby_name()` has no `self` to reveal the type, so write `<Dog as Animal>::baby_name()`, which prints `puppy`. The first line compiles and prints `Spot`. The general form is `<Type as Trait>::function(args)`, and you will rarely need it except in generic code and for same-named methods.

## 5. Blanket implementations and marker traits

A **blanket implementation** implements a trait for *every* type that meets a bound:

```rust
trait Describe { fn describe(&self) -> String; }

impl<T: fmt::Debug> Describe for T {
    fn describe(&self) -> String { format!("<<{:?}>>", self) }
}
```

```text
== 5. blanket impls and marker traits ==
  42.describe()        = <<42>>
  "hi".describe()      = <<"hi">>
  vec![1, 2].describe() = <<[1, 2]>>
```

**What just happened:** we never wrote `impl Describe for i32`, `for &str` or `for Vec<i32>`. The single `impl<T: Debug> Describe for T` covers all of them, today and for any future type that implements `Debug`. The standard library does this everywhere: `impl<T: Display> ToString for T` is why every displayable value has `.to_string()`, and `impl<T, U: From<T>> Into<U> for T` is why implementing `From` gives you `Into` for free.

Blanket impls have a cost: **coherence** (the rule that at most one impl may apply to a type). With the `Describe` impl above, nobody can later write a specific `impl Describe for MyType` if `MyType: Debug`, because it would overlap (E0119 again). Library authors choose blanket impls carefully because adding one later is a breaking change for users.

A **marker trait** has no methods. It only labels a type, so that functions can demand the label:

```rust
trait Validated {}
struct CleanInput;
impl Validated for CleanInput {}

fn store<T: Validated>(_value: &T) -> &'static str { "stored a validated value" }
```

```text
  stored a validated value
  i32 is Copy
```

**What just happened:** `store` accepts only types that opted in, so unvalidated data cannot be passed by mistake. The standard library's markers include **`Copy`** (cheap bitwise duplication), **`Send`** and **`Sync`** (thread safety, concurrency lesson of this section), **`Sized`** (size known at compile time) and **`Eq`** (equality is total). Some are **auto traits**: the compiler implements `Send` and `Sync` for you when all fields have them. Implementing `Send` yourself needs `unsafe`, covered in the unsafe lesson of this section.

## 6. The orphan rule and the newtype pattern

You may implement a trait for a type only if **at least one of the two is defined in your crate**. This is the **orphan rule**, and it is what stops two libraries from supplying conflicting implementations of the same trait for the same type. Try to give `Vec<String>` a `Display`:

```rust
impl fmt::Display for Vec<String> { /* ... */ }
```

```text
error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate
 --> a03_orphan.rs:3:1
  |
3 | impl fmt::Display for Vec<String> {
  | ^^^^^^^^^^^^^^^^^^^^^^-----------
  |                       |
  |                       `Vec` is not defined in the current crate
  |
  = note: impl doesn't have any local type before any uncovered type parameters
  = note: for more information see https://doc.rust-lang.org/reference/items/implementations.html#orphan-rules
  = note: define and implement a trait or new type instead

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0117`.
```

**How to read it:** `E0117`: "only traits defined in the current crate can be implemented for types defined outside of the crate". `Display` comes from `std`, `Vec` comes from `std`; neither is ours. The last note offers the way out: "define and implement a trait or new type instead". The **newtype pattern** wraps the foreign type in a one-field tuple struct that *is* ours:

```rust
struct Wrapper(Vec<String>);

impl fmt::Display for Wrapper {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[{}]", self.0.join(", "))
    }
}
```

```text
== 6. the newtype pattern ==
  Wrapper displays as [a, b]
```

**What just happened:** `Wrapper` is a local type, so the impl is allowed. A newtype costs nothing at run time (the wrapper has the same layout as the one field, see the memory-layout lesson). The price is ergonomics: `Wrapper` does not automatically have `Vec`'s methods. Implement `Deref` (smart-pointers lesson) if you want them forwarded, or only the few you need. Newtypes are also the way to get *type safety* for plain numbers (`struct UserId(u64);` cannot be mixed up with `OrderId(u64)`).

```mermaid
flowchart TD
    Q["Want: impl Trait for Type"] --> A{"Is the trait local?"}
    A -->|Yes| OK["Allowed"]
    A -->|No| B{"Is the type local?"}
    B -->|Yes| OK
    B -->|No| N["Orphan rule: E0117"]
    N --> W["Wrap in a local newtype, or define your own trait"]
    W --> OK
```

## From Python

| Python | Rust |
|---|---|
| `__add__`, `__mul__`, `__neg__` | `impl Add`, `impl Mul`, `impl Neg` (`std::ops`) |
| `__radd__` (reflected: `3 + p`) | a separate `impl Add<Point> for i32`, allowed because `Point` is local |
| `class A(B, C)` (inherit methods and data) | `trait A: B + C` (requires behaviour; no data) |
| `super().method()`, MRO to pick a method | `<Type as Trait>::method(...)` names the exact one |
| `typing.Protocol` (structural, checked by type checkers) | a trait (nominal: the type must declare `impl`) |
| monkey-patching a method onto `list` | not allowed: use a newtype or an extension trait |
| duck typing | trait bounds: `T: Display` states what the function uses |

**The mental shift:** in Python you can add behaviour to any class at any time (`list.shout = ...`), and conflicts are resolved at run time by the MRO. In Rust the *compiler* guarantees that for every type and trait there is at most one implementation, and the orphan rule is the price. In return, adding `use some_crate::Trait` can never silently change what an existing line does.

An **extension trait** is the idiomatic cousin of monkey-patching: define your own trait, and give it a blanket implementation for a foreign type (`trait StrExt { fn is_shouting(&self) -> bool; } impl StrExt for str { ... }`). Calls such as `"HI".is_shouting()` then work wherever your trait is in scope.

## Visualize it

```mermaid
flowchart BT
    Eq["Eq"] --> PEq["PartialEq"]
    Ord["Ord"] --> Eq
    Ord --> PO["PartialOrd"]
    PO --> PEq
    Err["Error"] --> Dbg["Debug"]
    Err --> Disp["Display"]
    Greeter["Greeter (ours)"] --> Named["Named (ours)"]
    Greeter --> Disp
```

**Reading the diagram:** an arrow means "has this supertrait". To implement `Ord` a type needs `Eq` and `PartialOrd`, which in turn need `PartialEq`; that is why `#[derive(PartialOrd, Ord)]` is always accompanied by `PartialEq, Eq`. `std::error::Error` requires `Debug` and `Display`, which is why custom error types derive or implement both. Our own `Greeter` slots into the same system. Supertraits form a graph of *requirements*, not a class tree: nothing is inherited except the right to call the supertrait's methods.

## Common mistakes

- **Using a generic parameter where an associated type fits.** Every caller then has to annotate types (`Iterator<T>` would be awful). If an implementor has only one sensible answer, use `type Item;`.
- **Using an associated type where several impls are needed.** You get E0119. Make the type a parameter of the trait (`ConvertTo<T>`) instead.
- **Forgetting that `a + b` moves `a` and `b`.** Non-`Copy` operands are consumed. Implement the trait for references (`impl Add<&M> for &M`) or derive `Clone`/`Copy` when sensible.
- **Overloading operators for unrelated meanings.** `+` on a `Request` that sends it, or `*` meaning "cross product" in one place and "dot product" in another, surprises readers. Operators should keep their mathematical meaning.
- **Expecting supertraits to behave like class inheritance.** A supertrait only *requires* methods; it does not give you fields or default state.
- **Calling `Trait::method()` on a function without `self` and getting E0790.** Spell it `<Type as Trait>::method()`.
- **Adding a blanket impl to a published crate.** It can conflict with downstream impls; it is a breaking change. Prefer narrow impls in public APIs.
- **Fighting the orphan rule with a global workaround.** There isn't one. Wrap in a newtype, define a local trait, or implement the trait for a local type that holds the foreign one.
- **Wrapping and then forgetting the methods.** A newtype hides the inner type's methods; forward the ones you need (or `Deref`) deliberately.

## Interview corner

**Q1. Associated type versus generic parameter on a trait: when do you use which?**

<details><summary>Answer</summary>

An associated type when each implementing type has exactly one natural choice (`Iterator::Item`, `Deref::Target`, the `Output` of an operator): the impl names it once and callers do not have to. A generic parameter when one type may implement the trait several times for different parameters (`From<T>`, `Add<Rhs>`, `ConvertTo<T>`). Associated types also keep bounds shorter: `T: Iterator<Item = u32>` rather than an extra type parameter.
</details>

**Q2. What does `impl Add for Point` actually mean, given `trait Add<Rhs = Self>`?**

<details><summary>Answer</summary>

The default type parameter `Rhs = Self` fills in `Point`, so it is `impl Add<Point> for Point`. You can supply another type (`impl Add<Meters> for Millimeters`) to add mixed types, and `Output` says what `+` returns.
</details>

**Q3. What is the orphan rule, and why does it exist?**

<details><summary>Answer</summary>

A trait impl is allowed only if the trait or the type is local to your crate. Without it two dependencies could both implement the same foreign trait for the same foreign type, and the program would have two conflicting impls with no way to choose; Rust guarantees coherence (at most one impl) instead. The workarounds are a newtype wrapper or your own trait.
</details>

**Q4. What is a blanket implementation? Give a standard-library example.**

<details><summary>Answer</summary>

An impl for all types satisfying a bound: `impl<T: Display> ToString for T` gives every `Display` type `to_string()`; `impl<T, U: From<T>> Into<U> for T` gives `Into` for every `From`. They add behaviour to many types at once, but they use up the coherence budget (no overlapping impl can be added), so public libraries add them with care.
</details>

**Q5. How do you call a specific trait's method when a type has several with the same name?**

<details><summary>Answer</summary>

`Trait::method(&value)` when there is a `self` argument that identifies the type, or fully qualified syntax `<Type as Trait>::method(...)` otherwise (for example functions without `self`). A plain `value.method()` prefers an inherent method over trait methods.
</details>

**Q6. What is a supertrait, and is it inheritance?**

<details><summary>Answer</summary>

`trait B: A` says any `B` implementor must also implement `A`, and `B`'s methods may use `A`'s. It is a requirement on the implementing type, not inheritance of data or code: there are no fields, and a type implements both traits separately. `Ord: Eq + PartialOrd` is the classic example.
</details>

**Q7. What is the newtype pattern, and does it cost anything at run time?**

<details><summary>Answer</summary>

A tuple struct with one field, `struct Meters(f64);`. It creates a distinct type for type safety (units, ids) or to implement foreign traits on foreign types around the orphan rule. It has the same size and layout as the wrapped value (with the usual note that layout details are not guaranteed for `repr(Rust)`), so there is no run-time cost; you only pay in forwarding the methods you need.
</details>

## Exercises

Open `09-rust/code/exercises/src/advanced_traits.rs`, replace each `todo!()`, then run `cargo test -p exercises advanced_traits` (from `09-rust/code`) until all seven tests pass.

### Exercise 1 — a countdown iterator (easy)

Finish `impl Iterator for Countdown`: `Countdown(3)` should yield 3, 2, 1 and then stop. The associated type `Item = u32` is already written.

<details><summary>Solution</summary>

```rust
impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 {
            None
        } else {
            let current = self.0;
            self.0 -= 1;
            Some(current)
        }
    }
}
```

Returning `None` is what ends a `for` loop and `collect()`. Once `next` is written, every iterator adapter (`map`, `sum`, `count`, ...) works for free, because they are default methods of the `Iterator` trait.
</details>

### Exercise 2 — overload `+`, `*` and unary `-` (medium)

Implement `Add<Meters> for Millimeters` (1 m is 1000 mm), and `Add`, `Mul<f64>` and `Neg` for `Vec2`. Several functions in the file are `todo!()`; there are two tests.

<details><summary>Solution</summary>

```rust
impl Add<Meters> for Millimeters {
    type Output = Millimeters;

    fn add(self, rhs: Meters) -> Millimeters {
        Millimeters(self.0 + rhs.0 * 1000)
    }
}

impl Add for Vec2 {
    type Output = Vec2;

    fn add(self, rhs: Vec2) -> Vec2 {
        Vec2 { x: self.x + rhs.x, y: self.y + rhs.y }
    }
}

impl Mul<f64> for Vec2 {
    type Output = Vec2;

    fn mul(self, k: f64) -> Vec2 {
        Vec2 { x: self.x * k, y: self.y * k }
    }
}

impl Neg for Vec2 {
    type Output = Vec2;

    fn neg(self) -> Vec2 {
        Vec2 { x: -self.x, y: -self.y }
    }
}
```

`Vec2` is `Copy`, so `-(a + b) * 0.5` in the test is fine even though every operator takes its operands by value.
</details>

### Exercise 3 — a default method that uses two supertraits (medium)

In `trait Report: Shape + Named`, write the default method `report`, returning for example `"square: 9.0"` (name, colon, space, area with one decimal).

<details><summary>Solution</summary>

```rust
pub trait Report: Shape + Named {
    fn report(&self) -> String {
        format!("{}: {:.1}", self.name(), self.area())
    }
}
```

`Square` and `Circle` need only an empty `impl Report for ...`: the default method does the work. `{:.1}` formats a float with one decimal.
</details>

### Exercise 4 — a blanket implementation (medium)

Fill in `impl<T: fmt::Display> Shout for T`: `"hello".shout()` is `"HELLO!"`, `42.shout()` is `"42!"`.

<details><summary>Solution</summary>

```rust
impl<T: fmt::Display> Shout for T {
    fn shout(&self) -> String {
        format!("{}!", self.to_string().to_uppercase())
    }
}
```

`to_string` is itself provided by a blanket impl over `Display`, so the bound on `T` is all we need. The test calls `shout` on a `&str`, an integer, a `String` and a float.
</details>

### Exercise 5 — three methods called `fly` (medium)

`all_flies(h: &Human) -> [String; 3]` returns the results in the order Pilot, Wizard, inherent. Use fully qualified calls where needed.

<details><summary>Solution</summary>

```rust
pub fn all_flies(h: &Human) -> [String; 3] {
    [Pilot::fly(h), Wizard::fly(h), h.fly()]
}
```

`Pilot::fly(h)` and `Wizard::fly(h)` work because `h` identifies the type. Plain `h.fly()` resolves to the inherent method, which always has priority.
</details>

### Exercise 6 — a newtype with `Display` (hard)

`Csv(Vec<String>)` must print as `a,b,c` (no spaces; empty list gives an empty string). Implement `Display` for it.

<details><summary>Solution</summary>

```rust
impl fmt::Display for Csv {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0.join(","))
    }
}
```

The wrapper is local, so the orphan rule is satisfied. `to_string()` in the tests comes from the blanket `ToString` impl, which this `Display` impl unlocks.
</details>

## Recap

- An **associated type** is chosen once per implementor (`Iterator::Item`); a **generic parameter** lets one type implement a trait many times (`From<T>`).
- Operators are traits in `std::ops`; `Add<Rhs = Self>` has a default type parameter and an associated `Output`.
- A **supertrait** (`trait A: B + C`) requires other traits and lets default methods use them; it is not data inheritance.
- Use **fully qualified syntax** `<Type as Trait>::f()` when names collide or when there is no `self` to infer from; plain `x.f()` prefers the inherent method.
- **Blanket impls** (`impl<T: Bound> Trait for T`) give a capability to all matching types and use up the coherence budget.
- **Marker traits** (`Copy`, `Send`, `Sync`, `Sized`) carry meaning without methods.
- The **orphan rule** allows an impl only if the trait or the type is yours; the **newtype** pattern is the standard way around it.

## Go deeper

- [The Rust Book, chapter 20.2: Advanced Traits](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html) — associated types, default parameters, operator overloading, supertraits, newtypes and fully qualified syntax.
- [The Rust Reference: Implementations and the orphan rule](https://doc.rust-lang.org/reference/items/implementations.html) — the precise coherence and orphan rules.
- [std::ops module documentation](https://doc.rust-lang.org/std/ops/index.html) — every operator trait with examples.
- [Rust by Example: Operator overloading](https://doc.rust-lang.org/rust-by-example/trait/ops.html) — a short, runnable walkthrough.
- [Rust API Guidelines: Future proofing](https://rust-lang.github.io/api-guidelines/future-proofing.html) — why sealed traits and careful blanket impls matter for library authors.
- [Effective Rust: Item 10, familiarize yourself with standard traits](https://effective-rust.com/std-traits.html) — which standard traits to implement and how they relate.
- [Rust for Python Programmers: traits and protocols](https://microsoft.github.io/RustTraining/python-book/) — Microsoft's free guide, useful for the Python-side comparison.

**Next:** [lesson 04 — Dispatch and memory layout](04_dispatch_and_memory_layout.md).
