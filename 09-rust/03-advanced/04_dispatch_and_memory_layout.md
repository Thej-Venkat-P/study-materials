# Dispatch and memory layout — how generics, trait objects and types look in memory

**09 · Rust › Advanced · Lesson 04** · ~75 min · Level: Core · Prerequisites: [Lesson 01 — Generics](../02-intermediate/01_generics.md), [Lesson 02 — Traits](../02-intermediate/02_traits.md), [Lesson 06 — Smart pointers and interior mutability](../02-intermediate/06_smart_pointers_and_interior_mutability.md), [Lesson 03 — Advanced traits](03_advanced_traits.md) · updated: 2026-11-13

> **Run the example:** `cargo run -p examples --bin a04_dispatch_and_memory_layout` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises dispatch_and_memory_layout` · solutions in `code/solutions/src/dispatch_and_memory_layout.rs` (`cargo test -p solutions`)

## What you'll learn

- Explain **static dispatch** (monomorphisation) and **dynamic dispatch** (vtables), and choose between them.
- Draw a **fat pointer** and say why `&dyn Trait` is twice the size of `&T`.
- Recognise **dyn-compatible** traits (formerly "object safe") and read error `E0038`.
- Measure `size_of` and `align_of`, and explain padding and field reordering.
- Explain **niche optimisation**: why `Option<&T>` and `Option<Box<T>>` cost nothing extra.
- Use `#[repr(C)]`, and recognise **zero-sized types** and why `Sized` matters.

## Big picture

Python hides two questions entirely: *how does a call find the right method?* and *how many bytes does a value occupy?* Rust makes both visible, because you can choose. A generic function is compiled once per type (fast, bigger binary); a `dyn Trait` call goes through a table (one copy, a small cost per call, and values of different types can sit in one list). On the memory side, the compiler lays out your structs and enums; knowing the rules lets you predict sizes, understand why `Option<Box<T>>` is free, and talk to C.

Analogy: **static dispatch** is printing one custom instruction card per customer: the staff never has to look anything up, but you print many cards. **Dynamic dispatch** is one card that says "look up your phone number in the directory at the desk": one card, one extra lookup each time.

| | Static (`T: Trait`, `impl Trait`) | Dynamic (`&dyn Trait`, `Box<dyn Trait>`) |
|---|---|---|
| Resolved | at compile time | at run time, through a vtable |
| Code size | one copy per type used | one copy |
| Call cost | direct (can be inlined) | indirect call, no inlining |
| Mixed types in one `Vec` | no | **yes** |
| Needs trait to be | anything | dyn compatible |

> **Layout caveat, stated once.** All sizes below were measured on a 64-bit Linux machine with Rust 1.99. The layout of ordinary Rust types (`repr(Rust)`) is **not guaranteed**: the compiler may reorder fields and change sizes between versions and targets. Only what the Reference promises (such as `repr(C)` and the fact that a reference to a sized type has pointer size) is stable. Never write code that depends on an unguaranteed number; do use the numbers to build intuition.

## 1. Static dispatch: monomorphisation

A generic function does not exist as one piece of machine code. For every concrete type you call it with, the compiler writes out a specialised copy. This is called **monomorphisation**.

```rust
trait Shape { fn area(&self) -> f64; }

fn area_static<T: Shape>(shape: &T) -> f64 {
    shape.area()
}
```

```text
== 1. static and dynamic dispatch ==
  static: 12 and 6
  dyn:    12 and 6
  mixed list of 2 shapes, total area 13
```

**What just happened:** `area_static(&circle)` and `area_static(&rect)` are two different functions in the binary, `area_static::<Circle>` and `area_static::<Rect>`. Each one calls the right `area` directly, so the optimiser can inline it, even down to nothing. That is what **zero-cost abstraction** means: a generic or an iterator chain compiles to the code you would have written by hand. The cost is paid elsewhere: more machine code (binary size and compile time), and a limit that all items in a `Vec<T>` must be the same `T`.

`impl Trait` in argument position (`fn f(x: &impl Shape)`) is shorthand for the same thing.

## 2. Dynamic dispatch and the vtable

Sometimes you want a list of *different* shapes. `Vec<T>` can hold only one `T`, so write `Vec<Box<dyn Shape>>`: a **trait object** is "some value that implements `Shape`; I will find out which at run time".

```rust
fn area_dyn(shape: &dyn Shape) -> f64 { shape.area() }

let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle(1.0)), Box::new(Rect(2.0, 5.0))];
let total: f64 = shapes.iter().map(|s| s.area()).sum();
```

The output is the third and fourth lines of the block above. **What just happened:** `area_dyn` exists once. The call `shape.area()` inside it cannot be resolved at compile time, because the concrete type is unknown, so the compiler uses a **vtable** (virtual table): a small read-only table, created once per (type, trait) pair, containing the pointer to each trait method, plus the type's size, alignment and its `drop` function. A `&dyn Shape` carries a pointer to that table next to the pointer to the data.

## 3. Fat pointers

A reference to a type whose size is known at compile time is a single machine word: the address. But `[u8]`, `str` and `dyn Shape` have no fixed size (**dynamically sized types**, DSTs). A pointer to one needs extra information, so it becomes a **fat pointer** of two words:

- `&[T]` and `&str`: address + **length**.
- `&dyn Trait` and `Box<dyn Trait>`: address + **vtable pointer**.

```rust
println!("  &u8             = {} bytes", size_of::<&u8>());
println!("  &[u8]           = {} bytes (pointer + length)", size_of::<&[u8]>());
println!("  &dyn Shape      = {} bytes (pointer + vtable)", size_of::<&dyn Shape>());
```

```text
== 2. thin and fat pointers ==
  usize           = 8 bytes
  &u8             = 8 bytes
  &[u8]           = 16 bytes (pointer + length)
  &str            = 16 bytes
  &dyn Shape      = 16 bytes (pointer + vtable)
  Box<dyn Shape>  = 16 bytes
  Box<i32>        = 8 bytes
  Rc<i32>         = 8 bytes
  String / Vec<u8> = 24 / 24 bytes (pointer, capacity, length)
  size_of_val through a vtable: Circle 8 bytes, Rect 16 bytes
  size_of_val(&dyn Debug holding a &str) = 16
```

**What just happened:** every pointer to a sized type is 8 bytes (one `usize`); every pointer to an unsized one is 16. `String` and `Vec<u8>` are three words: a pointer to the heap buffer, a capacity, a length. `size_of_val` asks a *value* for its size: through a `&dyn Shape` it reports 8 for the circle (one `f64`) and 16 for the rectangle (two), which proves the size is read from the vtable at run time. The last line is the size of the `&str` inside the `dyn Debug`, not of the text.

```mermaid
flowchart LR
    subgraph stack["Stack: a fat pointer, 16 bytes"]
        F1["data pointer"]
        F2["vtable pointer"]
    end
    subgraph heap["Heap or stack: the value"]
        D["Rect: 2.0, 5.0"]
    end
    subgraph rodata["Read-only memory: vtable for Rect as Shape"]
        V1["drop function"]
        V2["size: 16, align: 8"]
        V3["area function"]
    end
    F1 --> D
    F2 --> V1
    V3 -.-> D
```

**Reading the diagram:** the fat pointer on the left holds two addresses. Calling `area` means: load the vtable pointer, fetch the `area` entry, call it with the data pointer. Two shapes of different types give fat pointers with different vtable pointers but the same 16-byte size, which is why a `Vec<Box<dyn Shape>>` is a plain array of equal-sized elements.

Because a DST has no known size, you can only hold it behind a pointer. The marker trait **`Sized`** is implemented automatically for every type with a known size, and generic parameters are implicitly `T: Sized`; write `T: ?Sized` to also accept `str`, `[T]` and `dyn Trait` (that is how `&str` can be passed where a `&T` generic is declared). Trying to take a DST by value:

```text
error[E0277]: the size for values of type `(dyn Debug + 'static)` cannot be known at compilation time
 --> a04_unsized.rs:3:17
  |
3 | fn show(_value: dyn Debug) {}
  |                 ^^^^^^^^^ doesn't have a size known at compile-time
  |
  = help: the trait `Sized` is not implemented for `(dyn Debug + 'static)`
help: you can use `impl Trait` as the argument type
  |
3 - fn show(_value: dyn Debug) {}
3 + fn show(_value: impl Debug) {}
  |
help: function arguments must have a statically known size, borrowed types always have a known size
  |
3 | fn show(_value: &dyn Debug) {}
  |                 +

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0277`.
```

**How to read it:** "the size for values of type `dyn Debug` cannot be known at compilation time": a function argument lives on the stack, so its size must be known. The second `help:` gives the fix: put it behind a pointer, `&dyn Debug` (or `Box<dyn Debug>`), or use `impl Debug` for static dispatch.

## 4. Dyn compatibility (formerly object safety)

Not every trait can become a trait object. To build a vtable, every method must have one fixed signature. A trait is **dyn compatible** when none of its methods break that. The main rules (see the Reference for the full list):

- No method may return `Self` (the caller would not know the size).
- No method may have generic type parameters (there would be infinitely many vtable entries).
- The trait must not require `Self: Sized`, and has no associated constants.
- The receiver must be `&self`, `&mut self`, `self: Box<Self>` and similar (a by-value `self` method is allowed in the trait, but cannot be called through a `dyn` unless the receiver is `self: Box<Self>`).

```rust
trait Cloner { fn duplicate(&self) -> Self; }
let items: Vec<Box<dyn Cloner>> = vec![Box::new(A)];
```

```text
error[E0038]: the trait `Cloner` is not dyn compatible
  --> a04_notdyn.rs:14:28
   |
14 |     let items: Vec<Box<dyn Cloner>> = vec![Box::new(A)];
   |                            ^^^^^^ `Cloner` is not dyn compatible
   |
note: for a trait to be dyn compatible it needs to allow building a vtable
      for more information, visit <https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility>
  --> a04_notdyn.rs:2:28
   |
 1 | trait Cloner {
   |       ------ this trait is not dyn compatible...
 2 |     fn duplicate(&self) -> Self;
   |                            ^^^^ ...because method `duplicate` references the `Self` type in its return type
   = help: consider moving `duplicate` to another trait
   = help: only type `A` implements `Cloner`; consider using it directly instead.

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0038`.
```

**How to read it:** `E0038`: "the trait `Cloner` is not dyn compatible". The note names the exact cause: "method `duplicate` references the `Self` type in its return type". That is why `Clone` itself cannot be used as `dyn Clone`. The second kind of failure:

```rust
trait Logger { fn log<T: Debug>(&self, value: T); }
fn use_it(l: &dyn Logger) { l.log(1); }
```

```text
error[E0038]: the trait `Logger` is not dyn compatible
  --> a04_generic_method.rs:15:15
   |
15 | fn use_it(l: &dyn Logger) {
   |               ^^^^^^^^^^ `Logger` is not dyn compatible
   |
note: for a trait to be dyn compatible it needs to allow building a vtable
      for more information, visit <https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility>
  --> a04_generic_method.rs:4:8
   |
 3 | trait Logger {
   |       ------ this trait is not dyn compatible...
 4 |     fn log<T: Debug>(&self, value: T);
   |        ^^^ ...because method `log` has generic type parameters
   = help: consider moving `log` to another trait
   = help: only type `Console` implements `Logger`; consider using it directly instead.

error[E0038]: the trait `Logger` is not dyn compatible
  --> a04_generic_method.rs:20:12
   |
20 |     use_it(&Console);
   |            ^^^^^^^^ `Logger` is not dyn compatible
   |
note: for a trait to be dyn compatible it needs to allow building a vtable
      for more information, visit <https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility>
  --> a04_generic_method.rs:4:8
   |
 3 | trait Logger {
   |       ------ this trait is not dyn compatible...
 4 |     fn log<T: Debug>(&self, value: T);
   |        ^^^ ...because method `log` has generic type parameters
   = help: consider moving `log` to another trait
   = help: only type `Console` implements `Logger`; consider using it directly instead.

error: aborting due to 2 previous errors

For more information about this error, try `rustc --explain E0038`.
```

**How to read it:** same error code, different cause: "method `log` has generic type parameters". Notice the two `help:` lines: *move `log` to another trait*, or *use `Console` directly*. A third way out: mark a method `where Self: Sized`, which excludes it from the vtable (callable only on concrete types) while the rest of the trait stays dyn compatible. Many standard traits do exactly this: `Iterator` is dyn compatible even though adapters such as `map` are generic, because they are all `where Self: Sized`.

## 5. Measuring sizes, alignment and padding

`std::mem::size_of::<T>()` gives the size of a type in bytes, and `align_of::<T>()` its **alignment**: the address of a `T` must be a multiple of it (a `u32` needs a multiple of 4). To keep every field aligned, the compiler inserts **padding** (unused bytes). A struct's size is rounded up to a multiple of its alignment.

```rust
struct Reordered { a: u8, b: u32, c: u8 }

#[repr(C)]
struct CLayout { a: u8, b: u32, c: u8 }
```

```text
== 3. field order: repr(Rust) versus repr(C) ==
  struct { u8, u32, u8 }: repr(Rust) size 8, align 4
  same with repr(C)      : size 12, align 4
  repr(C) offsets: a = 0, b = 4, c = 8
```

**What just happened:** with **`#[repr(C)]`** the fields stay in declaration order, as C compilers do: `a` at offset 0, three bytes of padding, `b` at 4, `c` at 8, then three bytes of tail padding to reach a multiple of 4: 12 bytes. The default `repr(Rust)` is free to **reorder** fields, and here it put the `u32` first and the two bytes after it: 4 + 1 + 1 = 6, rounded to 8. Rust saved four bytes with no effort from you. `offset_of!(Type, field)` (stable since Rust 1.77) reports where a field sits.

Use `repr(C)` when you need a layout that is stable and C-compatible: passing structs to C functions (unsafe lesson of this section), file or network formats, and shared memory. Other attributes exist: `repr(transparent)` (a wrapper with the same layout as its single field, the guarantee you want for newtypes in FFI), `repr(packed)` (no padding; taking references to its fields is dangerous) and `repr(align(N))`. As a rule of thumb for performance: in your own `repr(Rust)` types, you need not order fields by hand.

## 6. Niche optimisation

A **niche** is a bit pattern that a type can never hold. A reference or `Box` is never null; a `bool` is only ever 0 or 1; a `char` is never above `0x10FFFF`. The compiler uses such impossible values to store an enum's variant, so the enum needs **no extra tag byte**. The famous case: `Option<&T>` and `Option<Box<T>>` use the null pointer for `None`.

```text
== 4. niche optimisation ==
  Option<&i32>      = 8 bytes (same as &i32 = 8)
  Option<Box<i32>>  = 8 bytes
  Option<NonZeroU32> = 4 bytes, Option<u32> = 8 bytes
  Option<bool>      = 1 byte, Option<char> = 4 bytes
  Option<String>    = 24 bytes (String is 24)
```

**What just happened:** `Option<Box<i32>>` is exactly as big as `Box<i32>`: `None` is "the null pointer", `Some` is any other address. That is why Rust code uses `Option<Box<T>>` for a nullable owning pointer at no cost, and why a linked list of `Option<Box<Node>>` is compact. `u32` has no impossible value, so `Option<u32>` needs a tag, which with alignment becomes 4 + 4 = 8 bytes; **`NonZeroU32`** (a `u32` that is never 0) restores the niche and gives `Option<NonZeroU32>` in 4 bytes. `Option<bool>` and `Option<char>` use invalid bit patterns, and `Option<String>` is as big as `String` because a `String` contains values that can never occur — its buffer pointer is never null, and its capacity never exceeds `isize::MAX` — so the compiler can encode `None` in one of those spare patterns. Which niche the compiler picks is an implementation detail, but the outcome for references, `Box`, `Rc`, `NonZero*`, `bool`, `char` and enums with spare tag values is stable enough to rely on for *intuition*, and the `Option<&T>` case is guaranteed for FFI.

## 7. Enum layout and zero-sized types

An enum must hold *one* variant at a time, so its size is: the largest variant, plus a **tag** that says which variant it is (unless a niche can hide the tag), rounded to the alignment.

```text
== 5. enum layout ==
  Direction (4 unit variants) = 1 byte
  Message { Quit, Move{i32,i32}, Write(String) } = 24 bytes
  Result<u8, u8> = 2 bytes, Option<u64> = 16 bytes
```

**What just happened:** a fieldless enum with four variants needs only a one-byte tag. `Result<u8, u8>` is a tag plus a byte. `Option<u64>` is 16 bytes: an 8-byte tag slot (padded for alignment) plus the value; no niche exists in a `u64`. `Message` is 24 bytes: its biggest variant holds a `String` (24 bytes), and the tag for the other variants hides in a niche inside the `String`. So the real lesson is to measure before guessing, and to remember that one huge variant makes *every* value of the enum big (a common reason to `Box` the large variant, which Clippy even warns about as `large_enum_variant`).

A **zero-sized type** (ZST) has no data at all and takes no memory: `()`, a unit struct, an empty array, and `PhantomData<T>`.

```text
== 6. zero-sized types ==
  () = 0, Marker = 0, [u8; 0] = 0
  PhantomData<String> = 0
  Typed<String> = 4 bytes (same as u32 = 4)
```

**What just happened:** `Marker` and `()` carry only type information. `PhantomData<T>` tells the compiler "this struct logically relates to a `T`" without storing one; `Typed<String>` is just the `u32`. ZSTs are the basis of marker types and of the *typestate* pattern (a type parameter such as `Door<Open>` versus `Door<Closed>` that makes illegal states unrepresentable), and the standard library uses them: `HashSet<T>` is a `HashMap<T, ()>`, and `Vec<()>` never allocates. They cost nothing at run time, which is zero-cost abstraction again.

## From Python

| Python | Rust |
|---|---|
| every call is dynamic: method looked up on the object at run time | `&dyn Trait` does that; generics (`T: Trait`) resolve at compile time |
| `list[Shape]` holds any shapes | `Vec<Box<dyn Shape>>`; a plain `Vec<T>` holds one concrete type |
| `sys.getsizeof(x)`, object header, refcount, `__dict__` | `size_of::<T>()`: exactly the bytes of the value, nothing hidden |
| `None` is an object; `Optional[X]` costs a pointer | `Option<&T>` is the same size as `&T` |
| `ctypes.Structure` with `_fields_` (C layout) | `#[repr(C)] struct` |
| `typing.Protocol`, duck typing | trait + bound: static; `dyn Trait`: dynamic |

In Python `sys.getsizeof(1)` is 28 bytes and a list of a million ints is a million pointers to separate heap objects. A Rust `Vec<i32>` of a million is 4 000 000 bytes, contiguous, and a `Vec<Option<Box<i32>>>` is 8 bytes per element. That compactness (plus no interpreter dispatch) is a large part of why Rust is fast, and why a layout lesson exists at all.

**The mental shift:** Python gives you only dynamic dispatch and pays for it everywhere. Rust makes the cost a *choice at each call site*: default to generics, use `dyn Trait` when you need a heterogeneous collection, a plugin-style API, or want to limit code size and compile time.

## Visualize it

```mermaid
flowchart TD
    A["Need to call a trait method"] --> B{"Is the set of concrete types known and small?"}
    B -->|"Yes, one type per call site"| S["Generic or impl Trait: static dispatch"]
    B -->|"No: mixed or open-ended"| C{"Is the trait dyn compatible?"}
    C -->|"Yes"| D["Box dyn Trait or &dyn Trait"]
    C -->|"No: Self return or generics"| E["Use where Self: Sized on those methods, or an enum of the types"]
    S --> F["Faster calls and inlining; bigger binary"]
    D --> G["Smaller binary; one indirect call; fat pointer"]
```

**Reading the diagram:** start from "do I know the types?". If you do, generics win. If you need a list of unrelated types, `dyn` is the tool, provided the trait can be made into a vtable. If the set of types is *closed* (you know all of them), a plain `enum` with a `match` is often better than both: no vtable, no allocation, and the compiler checks every case.

## Common mistakes

- **Using `Box<dyn Trait>` everywhere "to be flexible".** You lose inlining and pay an allocation per value. Start with generics; reach for `dyn` when you need mixed types.
- **Expecting `Vec<T>` to hold several types.** Generics are decided at compile time. Use `Vec<Box<dyn Trait>>` or an enum.
- **Writing a trait with a generic method or a `-> Self` method and then wanting `dyn`.** E0038. Add `where Self: Sized`, move the method to another trait, or redesign.
- **Passing an unsized type by value** (`fn f(x: dyn Trait)`, `fn f(s: str)`). Use a reference or a `Box`.
- **Hard-coding `size_of` results.** `repr(Rust)` layout can change between compiler versions; assert on relations (`size_of::<Option<Box<T>>>() == size_of::<Box<T>>()` is stable in practice) only in tests, and use `repr(C)` where the layout matters.
- **Using `repr(C)` or `repr(packed)` "for speed".** `repr(C)` often makes structs larger; `packed` can create unaligned references (undefined behaviour). Use them only for a layout requirement.
- **Ignoring enum variant size.** One large variant bloats every value; `Box` it.
- **Thinking `Option<T>` always adds a byte.** Often it adds nothing (niche) and sometimes a whole word (`Option<u64>`). Measure.
- **Believing monomorphisation is free.** Many copies of a big generic function inflate the binary and compile time; extract a non-generic inner function when the generic part is tiny.

## Interview corner

**Q1. What is the difference between static and dynamic dispatch in Rust?**

<details><summary>Answer</summary>

Static dispatch (generics, `impl Trait`) generates a specialised copy of the code per concrete type (monomorphisation), so calls are direct and can be inlined; the cost is code size. Dynamic dispatch (`dyn Trait`) uses one copy and finds the method through a vtable pointer at run time: one indirect call, no inlining, but it allows heterogeneous collections and keeps the binary small.
</details>

**Q2. What is a fat pointer? What is inside a `&dyn Trait`?**

<details><summary>Answer</summary>

A pointer with extra metadata, two words wide. For slices and `str` the metadata is the length; for `dyn Trait` it is a pointer to the vtable, which holds the `drop` function, the size and alignment of the concrete type, and the trait's method pointers. `Box<dyn Trait>` is a fat pointer too.
</details>

**Q3. Which traits are dyn compatible, and why isn't `Clone`?**

<details><summary>Answer</summary>

A trait can be a trait object if every method has a signature that fits a vtable: no `Self` in the return type (or as an argument), no generic type parameters, a receiver such as `&self`, and no `Self: Sized` supertrait. `Clone::clone` returns `Self`, whose size is unknown behind `dyn`, so `dyn Clone` is rejected (E0038). Methods marked `where Self: Sized` are excluded from the vtable and do not spoil compatibility.
</details>

**Q4. Why is `Option<Box<T>>` the same size as `Box<T>`?**

<details><summary>Answer</summary>

Niche optimisation: a `Box` is never null, so the compiler represents `None` as the null pointer and needs no tag. The same applies to `Option<&T>`, `Option<Rc<T>>` and `Option<NonZeroU32>`. Types without an impossible value, such as `u32`, need a separate tag and padding.
</details>

**Q5. What does `#[repr(C)]` do, and when do you need it?**

<details><summary>Answer</summary>

It fixes the layout of a struct or enum to the C rules: fields in declaration order with C-style padding. The default `repr(Rust)` layout is unspecified and may reorder fields to save space. You need `repr(C)` when sharing data with C or other languages, mapping a binary format, or when your code relies on field offsets; `repr(transparent)` is for single-field wrappers.
</details>

**Q6. What is a zero-sized type used for?**

<details><summary>Answer</summary>

Types that carry meaning only at compile time: unit structs as markers, `PhantomData<T>` to record a type relationship (and variance, drop-check) without storing data, typestate parameters, and `()` itself (`HashSet<T>` is `HashMap<T, ()>`). They occupy no memory and add no run-time cost.
</details>

**Q7. What does `Sized` mean, and what is `?Sized`?**

<details><summary>Answer</summary>

`Sized` means the size is known at compile time; it is implicit on every generic parameter and on local variables. Types like `str`, `[T]` and `dyn Trait` are unsized and exist only behind pointers. `T: ?Sized` relaxes the implicit bound, so a generic function can accept `&str` or `&dyn Trait` as `&T`.
</details>

## Exercises

Open `09-rust/code/exercises/src/dispatch_and_memory_layout.rs`, replace each `todo!()`, then run `cargo test -p exercises dispatch_and_memory_layout` (from `09-rust/code`) until all six tests pass. The layout tests compare with `size_of::<usize>()`, so they hold on 32-bit and 64-bit targets.

### Exercise 1 — total area, static dispatch (easy)

`total_area_static<T: Shape>(items: &[T]) -> f64`: add up the areas of a slice of one concrete shape type.

<details><summary>Solution</summary>

```rust
pub fn total_area_static<T: Shape>(items: &[T]) -> f64 {
    items.iter().map(|item| item.area()).sum()
}
```

The compiler generates `total_area_static::<Square>` and `total_area_static::<Circle>` as separate functions, each calling `area` directly.
</details>

### Exercise 2 — total area, dynamic dispatch (easy)

`total_area_dyn(items: &[Box<dyn Shape>]) -> f64`: the same, for a list that can mix circles and squares.

<details><summary>Solution</summary>

```rust
pub fn total_area_dyn(items: &[Box<dyn Shape>]) -> f64 {
    items.iter().map(|item| item.area()).sum()
}
```

The body is identical; only the type changed. `item.area()` now goes through each box's vtable.
</details>

### Exercise 3 — a factory that returns trait objects (medium)

`make_shape(kind: &str, size: f64) -> Option<Box<dyn Shape>>`: `"circle"` makes a `Circle` with that radius, `"square"` a `Square` with that side, anything else `None`.

<details><summary>Solution</summary>

```rust
pub fn make_shape(kind: &str, size: f64) -> Option<Box<dyn Shape>> {
    match kind {
        "circle" => Some(Box::new(Circle(size))),
        "square" => Some(Box::new(Square(size))),
        _ => None,
    }
}
```

Each arm boxes a *different* concrete type, but both coerce to `Box<dyn Shape>`. That is the use case static dispatch cannot cover: the return type does not depend on the type of the arguments.
</details>

### Exercise 4 — measure fat pointers (easy)

`pointer_sizes() -> (usize, usize, usize)`: the sizes of `&u8`, `&[u8]` and `&dyn Debug`.

<details><summary>Solution</summary>

```rust
pub fn pointer_sizes() -> (usize, usize, usize) {
    (
        size_of::<&u8>(),
        size_of::<&[u8]>(),
        size_of::<&dyn Debug>(),
    )
}
```

On 64-bit this returns `(8, 16, 16)`: one word, then two fat pointers of two words (address plus length, address plus vtable).
</details>

### Exercise 5 — find the niche (medium)

`niche_sizes() -> (usize, usize)`: the sizes of `Option<Box<i32>>` and `Option<u32>`. Before running the test, predict which one is free.

<details><summary>Solution</summary>

```rust
pub fn niche_sizes() -> (usize, usize) {
    (size_of::<Option<Box<i32>>>(), size_of::<Option<u32>>())
}
```

`Option<Box<i32>>` is one word (null means `None`); `Option<u32>` is 8 bytes (a 4-byte tag slot plus the 4-byte value) because `u32` has no impossible value.
</details>

### Exercise 6 — the layout of a `repr(C)` struct (hard)

For `#[repr(C)] struct Header { a: u8, b: u32, c: u16 }`, `header_layout()` returns `(offset of b, offset of c, size, alignment)`. Work out the answer by hand first (padding!), then confirm it with `offset_of!`, `size_of` and `align_of`.

<details><summary>Solution</summary>

```rust
pub fn header_layout() -> (usize, usize, usize, usize) {
    (
        offset_of!(Header, b),
        offset_of!(Header, c),
        size_of::<Header>(),
        align_of::<Header>(),
    )
}
```

By hand: `a` at 0; `b` needs a multiple of 4, so it sits at 4 (three padding bytes); `c` follows at 8 (alignment 2) and ends at 10; the size is rounded up to a multiple of the largest alignment (4), so 12. The answer is `(4, 8, 12, 4)`.
</details>

## Recap

- Generics are **monomorphised**: one specialised copy per type, direct calls, inlining, bigger binaries. This is Rust's zero-cost abstraction.
- `dyn Trait` uses a **vtable**: one copy of the code, an indirect call, and values of different types behind one type.
- A pointer to an unsized type (`str`, `[T]`, `dyn Trait`) is a **fat pointer**: address plus length or vtable (two words).
- A trait is **dyn compatible** only if its methods fit a vtable: no `Self` return, no generic methods; `where Self: Sized` opts a method out (E0038).
- `size_of`, `align_of` and `offset_of!` measure layout; padding makes fields aligned; `repr(Rust)` may reorder fields and is unguaranteed, `repr(C)` is ordered and C-compatible.
- **Niches** make `Option<&T>`, `Option<Box<T>>`, `Option<NonZeroU32>` the same size as the inner type.
- Zero-sized types (`()`, unit structs, `PhantomData`) occupy no memory and carry type-level meaning.

## Go deeper

- [The Rust Book, chapter 18.2: Using Trait Objects That Allow for Values of Different Types](https://doc.rust-lang.org/book/ch18-02-trait-objects.html) — dynamic dispatch and the dyn-compatibility rules in the official text.
- [The Rust Reference: Type layout](https://doc.rust-lang.org/reference/type-layout.html) — what is and is not guaranteed: size, alignment, `repr(C)`, `repr(transparent)`.
- [The Rust Reference: Dyn compatibility](https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility) — the exact list of rules behind error E0038.
- [The Rustonomicon: Exotically sized types](https://doc.rust-lang.org/nomicon/exotic-sizes.html) — DSTs, ZSTs and empty types.
- [Rust Performance Book: Type sizes](https://nnethercote.github.io/perf-book/type-sizes.html) — measuring and shrinking types, with the `large_enum_variant` advice.
- [std::mem::size_of documentation](https://doc.rust-lang.org/std/mem/fn.size_of.html) — the exact guarantees and a table of sizes and layouts.
- [Rust by Example: Traits, dyn](https://doc.rust-lang.org/rust-by-example/trait/dyn.html) — a short runnable example of returning trait objects.

**Next:** [lesson 05 — Macros](05_macros.md).
