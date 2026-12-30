# Unsafe Rust and FFI — the five superpowers, safe wrappers and talking to C

**09 · Rust › Advanced · Lesson 06** · ~45 min · Level: Stretch · Prerequisites: [Lesson 07 — References and borrowing](../01-basics/07_references_and_borrowing.md), [Lesson 06 — Smart pointers and interior mutability](../02-intermediate/06_smart_pointers_and_interior_mutability.md), [Lesson 04 — Dispatch and memory layout](04_dispatch_and_memory_layout.md) · updated: 2026-11-13

> **Run the example:** `cargo run -p examples --bin a06_unsafe_rust_and_ffi` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises unsafe_rust_and_ffi` · solutions in `code/solutions/src/unsafe_rust_and_ffi.rs` (`cargo test -p solutions`)

## What you'll learn

- Name the **five things `unsafe` allows**, and what `unsafe` does *not* switch off.
- Create and dereference **raw pointers**, and read error `E0133`.
- Write an **`unsafe fn`** with a `# Safety` contract and wrap it in a **safe abstraction** (`split_at_mut`).
- Call C functions with **`unsafe extern "C"`** and export a Rust function with **`#[unsafe(no_mangle)] extern "C"`** (edition 2024 syntax).
- Explain how Python reaches Rust code (`ctypes`, PyO3) and what **Miri** checks.

## Big picture

Everything so far was **safe Rust**: the compiler proves that your program has no dangling pointers, data races or out-of-bounds writes. But the compiler is conservative, and some correct programs cannot be proven correct by it: a function that splits one slice into two mutable halves, a call into a C library, a data structure with raw pointers. For these, Rust has an escape hatch, the keyword **`unsafe`**. It says: "inside this block *I*, the programmer, take responsibility for the rules the compiler cannot check."

Analogy: safe Rust is a lift with automatic doors and sensors. `unsafe` is the maintenance panel: you may bypass a sensor, and you had better know exactly why it is safe, because now nothing stops you from getting hurt. Good practice is to keep the panel small and put a sign on it (a `// SAFETY:` comment).

| | Safe Rust | `unsafe` block |
|---|---|---|
| Borrow checker, type checker | on | **still on** |
| Dangling pointers, races, out-of-bounds | impossible | you must prevent them |
| Extra abilities | none | the five superpowers below |
| Result of a mistake | compile error or panic | **undefined behaviour** (UB) |

**Undefined behaviour** means the language makes no promise at all: the program may crash, give wrong answers, or appear to work until a different compiler version breaks it. It is worse than a panic, which is predictable.

## 1. The five superpowers

`unsafe` unlocks exactly five operations (the Rust Book lists them):

1. **Dereference a raw pointer.**
2. **Call an `unsafe` function** (including C functions).
3. **Access or modify a mutable `static` variable.**
4. **Implement an `unsafe` trait** (such as `Send` or `Sync`; see the concurrency lesson).
5. **Access fields of a `union`.**

Nothing else changes: the borrow checker still checks every reference, types are still checked. `unsafe` does not turn Rust into C.

## 2. Raw pointers

A **raw pointer** is `*const T` or `*mut T`: just an address, with none of a reference's guarantees. It may be null, dangling or unaligned, and nothing tracks its lifetime or aliasing. Making one is safe; *using* it is not.

```rust
let mut number = 5;
let read_only = &number as *const i32;
let read_write = &mut number as *mut i32;
println!("  created two raw pointers without unsafe");
unsafe {
    *read_write += 10;
    println!("  read through the other pointer: {}", *read_only);
}
```

```text
== 1. raw pointers: making them is safe, using them is not ==
  created two raw pointers without unsafe
  read through the other pointer: 15
  a null pointer is_null() = true
```

**What just happened:** casting a reference to a raw pointer needs no `unsafe`. We got a `*const` and a `*mut` to the same variable, which safe code could never hold at once (one writer XOR many readers, basics [lesson 07](../01-basics/07_references_and_borrowing.md)). Dereferencing them needed `unsafe`. Without it:

```text
error[E0133]: dereference of raw pointer is unsafe and requires unsafe block
 --> a06_deref.rs:4:20
  |
4 |     println!("{}", *p);
  |                    ^^ dereference of raw pointer
  |
  = note: raw pointers may be null, dangling or unaligned; they can violate aliasing rules and cause data races: all of these are undefined behavior

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0133`.
```

**How to read it:** `E0133`: "dereference of raw pointer is unsafe and requires unsafe block". The note spells out why: "raw pointers may be null, dangling or unaligned; they can violate aliasing rules and cause data races: all of these are undefined behavior". That list is exactly your checklist whenever you write `unsafe`: is it non-null? valid for the whole access? aligned? no conflicting access at the same time?

## 3. `unsafe fn`, contracts and `SAFETY` comments

A function is marked `unsafe fn` when calling it can cause UB unless the caller meets a condition that the compiler cannot check. The condition is written in a `# Safety` section of its doc comment, and each call site gets a `// SAFETY:` comment saying why the condition holds there.

```rust
/// # Safety
/// `ptr.add(index)` must point inside one allocated object to an initialised `i32`.
unsafe fn read_at(ptr: *const i32, index: usize) -> i32 {
    // SAFETY: the caller upholds the contract above.
    unsafe { *ptr.add(index) }
}

let data = [10, 20, 30];
// SAFETY: index 2 is in bounds of `data`, which is initialised.
println!("  read_at(data, 2) = {}", unsafe { read_at(data.as_ptr(), 2) });
```

```text
== 2. an unsafe fn and its caller's promise ==
  read_at(data, 2) = 30
```

**What just happened:** `read_at` does no bounds check; asking for index 3 would read memory beyond the array, which is UB. The *caller* promises, in writing, that index 2 is fine. Since Rust 2024 the body of an `unsafe fn` is itself *not* automatically unsafe (the `unsafe_op_in_unsafe_fn` lint warns): each dangerous operation still sits in its own `unsafe { }` block, so a reviewer can see exactly which lines carry a proof obligation. Clippy has a lint (`missing_safety_doc`) that insists on the `# Safety` section for public `unsafe fn`s.

Mutable statics are the third superpower, and the one that edition 2024 fences in most tightly:

```text
error: creating a shared reference to mutable static
 --> a06_static_mut.rs:5:24
  |
5 |         println!("{}", COUNTER);
  |                        ^^^^^^^ shared reference to mutable static
  |
  = note: shared references to mutable statics are dangerous; it's undefined behavior if the static is mutated or if a mutable reference is created for it while the shared reference lives
  = help: use a type that relies on "interior mutability" instead; to read more on this, visit <https://doc.rust-lang.org/reference/interior-mutability.html>
  = note: for more information, see <https://doc.rust-lang.org/edition-guide/rust-2024/static-mut-references.html>
  = note: `#[deny(static_mut_refs)]` (part of `#[deny(rust_2024_compatibility)]`) on by default

error: aborting due to 1 previous error
```

**How to read it:** a `static mut` is a global that any code may change, and taking a reference to it (here `println!` borrows it) is denied by default in edition 2024 (`static_mut_refs`). The `help:` points to the real answer: use interior mutability (`AtomicU32`, `Mutex`, `OnceLock`) instead of `static mut`. You will almost never need `static mut`.

## 4. A safe abstraction over unsafe code: `split_at_mut`

The best use of `unsafe` is to build a **safe function** whose internals the compiler cannot verify but a human can. The classic example is `split_at_mut`: split one `&mut [T]` into two non-overlapping mutable halves. Try writing it in safe Rust:

```rust
fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    assert!(mid <= len);
    (&mut values[..mid], &mut values[mid..])
}
```

```text
error[E0499]: cannot borrow `*values` as mutable more than once at a time
 --> a06_split.rs:4:31
  |
1 | fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
  |                         - let's call the lifetime of this reference `'1`
...
4 |     (&mut values[..mid], &mut values[mid..])
  |     --------------------------^^^^^^--------
  |     |     |                   |
  |     |     |                   second mutable borrow occurs here
  |     |     first mutable borrow occurs here
  |     returning this value requires that `*values` is borrowed for `'1`
  |
  = help: use `.split_at_mut(position)` to obtain two mutable non-overlapping sub-slices

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0499`.
```

**How to read it:** `E0499`, two mutable borrows of `*values`. We know the ranges `..mid` and `mid..` never overlap, but the borrow checker sees two borrows of the *whole* slice. (Notice the help: the standard library already provides `.split_at_mut`, written exactly the way we do next.) The unsafe version:

```rust
fn split_at_mut_demo(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    assert!(mid <= len);
    let ptr = values.as_mut_ptr();
    // SAFETY: both ranges are in bounds, do not overlap, and come from one unique borrow.
    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}
```

```text
== 3. a safe abstraction: split_at_mut ==
  after writing through both halves: [100, 2, 300, 4, 5]
```

**What just happened:** the function itself is *safe* to call: its signature promises nothing the body does not guarantee. The `assert!` establishes the precondition (`mid <= len`) that makes the unsafe block sound; whatever a caller passes, the worst outcome is a panic, never UB. That is the pattern behind `Vec`, `String`, `Rc` and `Mutex` in the standard library: a small, reviewed core of `unsafe`, wrapped in an API that cannot be misused. Your job when writing such code is to state the invariant and make sure every public path preserves it.

```mermaid
flowchart TD
    U["Your safe code"] --> S["Safe API: checks preconditions"]
    S --> B["Small unsafe block with a SAFETY comment"]
    B --> R["Raw pointers, FFI, hardware"]
    S -.->|"a bug here is UB for every user"| X["Audit this layer carefully"]
```

## 5. Calling C: `unsafe extern "C"`

**FFI** (foreign function interface) lets Rust call code written in another language and be called by it. The common denominator is the **C ABI**: how arguments are passed in registers and how names appear in the binary. Every Rust program already links the C library, so we can call functions such as `abs`, `strlen` and `qsort` with no extra crate. Edition 2024 requires the block to be written `unsafe extern`, and lets you mark an item **`safe`** when *any* arguments are fine:

```rust
unsafe extern "C" {
    safe fn abs(x: c_int) -> c_int;
    unsafe fn strlen(s: *const c_char) -> usize;
}
```

```text
== 4. calling C ==
  abs(-7) = 7
  strlen("hello, C") = 8
```

**What just happened:** `abs` takes any integer, so it is declared `safe` and called like a normal function. `strlen` reads memory until it finds a zero byte, so a bad pointer is UB: it stays `unsafe`, and we pass it a pointer from a **`CString`**, which owns a NUL-terminated buffer (Rust `String`s are *not* NUL-terminated and may contain zeros, so you must convert). Forget the `safe`/`unsafe` marking and the compiler insists:

```text
error[E0133]: call to unsafe function `abs` is unsafe and requires unsafe block
 --> a06_extern.rs:8:20
  |
8 |     println!("{}", abs(-3));
  |                    ^^^^^^^ call to unsafe function
  |
  = note: consult the function's documentation for information on how to avoid undefined behavior

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0133`.
```

**How to read it:** without `safe`, every item in an `unsafe extern` block counts as unsafe to call. The note gives the right advice: read the function's documentation, because *you* are asserting its contract. Use the C-compatible types from `std::ffi` (`c_int`, `c_char`, `c_void`) rather than guessing that a C `int` is `i32`.

A C function can also call **back** into Rust. `qsort` sorts an array using a comparison function you give it:

```rust
extern "C" fn compare_ints(a: *const c_void, b: *const c_void) -> c_int {
    // SAFETY: qsort calls us with pointers to two valid, aligned `i32` elements.
    let (a, b) = unsafe { (*(a as *const i32), *(b as *const i32)) };
    a.cmp(&b) as c_int
}
```

```text
== 5. passing a Rust callback to C ==
  qsort result: [3, 7, 19, 25, 42]
```

**What just happened:** C's `qsort` knows nothing about Rust types; it sorted raw bytes and called our `extern "C"` function, which gave the cast-back-to-`i32` comparison. The unsafe call carries three promises, all in the `SAFETY` comment: the pointer and count match the array, the element size is right, and the callback behaves. One more rule: **a panic must never cross an `extern "C"` boundary**; since Rust 1.81 it aborts the process, so keep callbacks panic-free.

## 6. Exporting Rust to other languages

To let C (or Python) call *your* function you need two things: the C calling convention, and a **stable, unmangled name**. Rust normally mangles symbol names, so `#[no_mangle]` turns that off. Because a duplicate exported name can break the program in ways the compiler cannot see, **edition 2024 writes it `#[unsafe(no_mangle)]`**:

```rust
#[unsafe(no_mangle)]
pub extern "C" fn rust_add(a: c_int, b: c_int) -> c_int {
    a + b
}
```

```text
== 6. exporting a Rust function ==
  rust_add(2, 3) = 5
  through a C-ABI function pointer: 42
```

**What just happened:** `rust_add` is a normal Rust function that also has a C-visible name. Here we just called it from Rust (and through an `extern "C" fn` pointer) because this course builds no shared library. To expose it you would set `crate-type = ["cdylib"]` in `Cargo.toml` and build a `.so`/`.dylib`/`.dll`. Types that cross the boundary must have a defined layout: integers, floats, raw pointers, `#[repr(C)]` structs (previous lesson), never `String`, `Vec` or `Option<Box<T>>` by value.

## From Python

| Python | Rust |
|---|---|
| no raw memory access (except `ctypes`, `memoryview`, C extensions) | raw pointers in `unsafe` |
| `ctypes.CDLL("libc.so.6").abs(-3)` | `unsafe extern "C" { safe fn abs(x: c_int) -> c_int; }` |
| `ctypes.CDLL("./libmine.so").rust_add(2, 3)` | `#[unsafe(no_mangle)] pub extern "C" fn rust_add` built as a `cdylib` |
| writing a C extension module (manual refcounts) | **PyO3**: Rust functions become Python modules, with safe wrappers around the C API (a later lesson) |
| segfault from a C extension | UB inside an `unsafe` block |

**How Python calls Rust** (explained here, not run, because we build no shared library): compile the crate as a `cdylib` exporting `extern "C"` functions, load it with `ctypes.CDLL(path)`, set `rust_add.argtypes = [c_int, c_int]` and `restype = c_int`, then call it. ctypes works but has you hand-write the type declarations on both sides. **PyO3** (with **maturin** to build and publish wheels) generates the glue and converts types for you; it is the usual route for real projects (a later lesson of this section).

**The mental shift:** in Python, safety is the runtime's job and you can never corrupt memory from pure Python. In Rust, safety is the compiler's job *by default*, and `unsafe` hands a small slice of it back to you. Most Rust programmers write little or no `unsafe`; they use libraries whose authors did.

## Visualize it

```mermaid
flowchart LR
    subgraph rust["Rust (safe)"]
        A["Your program"]
    end
    subgraph boundary["unsafe boundary"]
        B["extern C declarations, raw pointers, SAFETY comments"]
    end
    subgraph other["C library or Python via ctypes"]
        C["abs, strlen, qsort, your cdylib"]
    end
    A --> B
    B --> C
    C -.->|"callback: extern C fn"| B
```

**Reading the diagram:** the middle box is the only place where the compiler stops checking. Everything on the left is proven safe; everything on the right is outside Rust's knowledge. The art of FFI is keeping that middle layer thin, wrapped in a safe API, and documented. Callbacks flow back through the same boundary, which is why they need `extern "C"` and must not panic.

## Common mistakes

- **Thinking `unsafe` switches off the borrow checker.** It does not: only the five operations listed above are unlocked. References inside `unsafe` blocks are still checked.
- **Large `unsafe` blocks.** Wrap only the one operation that needs it, so a reviewer sees precisely what you are promising.
- **No `SAFETY` comment.** If you cannot write one sentence that justifies the block, the block is probably wrong.
- **Creating `&mut` aliases from raw pointers.** Two live `&mut` to the same data is UB even if you never use both at once; keep to `*mut` or the disjoint-slices pattern above.
- **Passing a Rust `String` or `&str` to C.** Not NUL-terminated. Use `CString` and `as_ptr()`, and keep the `CString` alive for the whole call (never `CString::new(..).unwrap().as_ptr()` as a temporary).
- **Assuming a C `int` is `i32`.** Use `std::ffi::c_int` and friends.
- **Panicking in an `extern "C"` function.** It aborts the process. Catch errors and return an error code.
- **Using `static mut`.** Use atomics, `Mutex` or `OnceLock`; edition 2024 denies references to it by default.
- **Writing `unsafe` to "make it compile".** If the borrow checker rejects your code, first restructure the safe code (split a struct, use indices, use `RefCell`). Reach for `unsafe` only after that.

## Interview corner

**Q1. What does `unsafe` actually allow?**

<details><summary>Answer</summary>

Five things: dereferencing raw pointers, calling unsafe functions (including foreign ones), accessing or modifying mutable statics, implementing unsafe traits, and accessing union fields. It does not disable the borrow checker or type checking. Inside `unsafe` you must uphold the invariants yourself; violating them is undefined behaviour.
</details>

**Q2. What is undefined behaviour, and why is it worse than a panic?**

<details><summary>Answer</summary>

UB means the program violates the language's rules (out-of-bounds access, invalid references, data races, bad enum values) and the compiler is allowed to assume it never happens, so anything may occur: crashes, silent corruption, or "working" code that breaks after an optimisation or compiler update. A panic is a defined, predictable stop.
</details>

**Q3. What is a "safe abstraction over unsafe code"? Give an example.**

<details><summary>Answer</summary>

A function or type whose public API is safe to use because the unsafe internals enforce the needed invariants. `slice::split_at_mut` checks `mid <= len` and then builds two non-overlapping slices with `from_raw_parts_mut`; `Vec`, `Rc` and `Mutex` work the same way. The unsafe part is small and auditable, and users cannot trigger UB through the API.
</details>

**Q4. How do you call a C function from Rust, and what changed in edition 2024?**

<details><summary>Answer</summary>

Declare it in an `extern "C"` block using C-compatible types (`c_int`, `*const c_char`) and call it inside `unsafe`. Edition 2024 requires the block to be `unsafe extern "C"` and allows marking individual items `safe` when no argument can cause UB. Exported functions use `#[unsafe(no_mangle)] pub extern "C" fn`.
</details>

**Q5. How does Python call into Rust code?**

<details><summary>Answer</summary>

Either through the C ABI: build the Rust crate as a `cdylib` exporting `extern "C"` functions and load it with `ctypes`, declaring `argtypes` and `restype`; or with PyO3 and maturin, which generate a proper Python extension module and convert types and exceptions for you.
</details>

**Q6. What is Miri?**

<details><summary>Answer</summary>

An interpreter for Rust's mid-level IR that runs your program (and tests) while checking for undefined behaviour: out-of-bounds access, use after free, invalid pointer provenance, aliasing violations, data races and uninitialised reads. It is slow, so it is used on tests of unsafe code (`cargo miri test`), and it needs the nightly toolchain's `miri` component (not installed in this course's environment, so it is explained here only).
</details>

## Exercises

Open `09-rust/code/exercises/src/unsafe_rust_and_ffi.rs`, replace each `todo!()`, then run `cargo test -p exercises unsafe_rust_and_ffi` (from `09-rust/code`) until all six tests pass. Give every `unsafe` block you write a `// SAFETY:` comment.

### Exercise 1 — your own `split_at_mut` (hard)

`my_split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32])`: panic if `mid > len` (the test expects the message `mid out of range`), otherwise split into two independent mutable halves.

<details><summary>Solution</summary>

```rust
pub fn my_split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    assert!(mid <= len, "mid out of range");
    let ptr = values.as_mut_ptr();
    // SAFETY: `ptr` points to `len` valid, initialised i32s that we hold a unique borrow of.
    // The two ranges [0, mid) and [mid, len) are in bounds (mid <= len) and do not overlap,
    // so the two &mut slices never alias.
    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}
```

The assertion is what makes the unsafe block sound. `from_raw_parts_mut` is unsafe because it trusts the pointer and length; both halves are in bounds and disjoint.
</details>

### Exercise 2 — `strlen` through the C library (medium)

`c_strlen(text: &str) -> Option<usize>`: call C's `strlen` (declared for you in the file) and return `None` when the text contains an interior NUL byte.

<details><summary>Solution</summary>

```rust
pub fn c_strlen(text: &str) -> Option<usize> {
    let c = CString::new(text).ok()?;
    // SAFETY: `c` is a valid NUL-terminated C string that outlives the call.
    Some(unsafe { strlen(c.as_ptr()) })
}
```

`CString::new` fails for interior zeros, which is the `None` case; its `?` converts the failure. The `CString` is a named variable, so its buffer lives through the call. `strlen` counts bytes, not characters: `"héllo"` is 6.
</details>

### Exercise 3 — sum with a raw pointer (easy)

`sum_via_raw(values: &[i32]) -> i32`: walk the slice with `as_ptr()` and `add(i)`, dereferencing in an `unsafe` block.

<details><summary>Solution</summary>

```rust
pub fn sum_via_raw(values: &[i32]) -> i32 {
    let ptr = values.as_ptr();
    let mut total = 0;
    for i in 0..values.len() {
        // SAFETY: `i < values.len()`, so `ptr.add(i)` stays inside the slice, which is valid
        // and initialised for the whole call.
        total += unsafe { *ptr.add(i) };
    }
    total
}
```

In real code `values.iter().sum()` is better, with no `unsafe`; the exercise exists to practise stating *why* the pointer arithmetic stays in bounds (`i < len`).
</details>

### Exercise 4 — an `unsafe fn` and its safe wrapper (medium)

Implement `unsafe fn read_at(ptr, index)` (no checks, documented `# Safety`) and `checked_read(values, index) -> Option<i32>`, a safe function that checks the bounds and then calls it.

<details><summary>Solution</summary>

```rust
pub unsafe fn read_at(ptr: *const i32, index: usize) -> i32 {
    // SAFETY: the caller upholds the contract in the `# Safety` section above.
    unsafe { *ptr.add(index) }
}

pub fn checked_read(values: &[i32], index: usize) -> Option<i32> {
    if index >= values.len() {
        return None;
    }
    // SAFETY: `index < values.len()`, so the pointer is in bounds of the slice, which is
    // aligned and initialised.
    Some(unsafe { read_at(values.as_ptr(), index) })
}
```

The contract of `read_at` is discharged in `checked_read` by the bounds check. A caller of `checked_read` can never cause UB; that is what makes it a safe abstraction. (The standard library's `slice::get` does the same.)
</details>

## Recap

- `unsafe` unlocks five operations: dereference raw pointers, call unsafe functions, use mutable statics, implement unsafe traits, access union fields. The borrow checker keeps running.
- A mistake inside `unsafe` is **undefined behaviour**, not a panic.
- Create raw pointers freely; dereference them only when valid, aligned, non-null and unaliased; justify each block with `// SAFETY:`.
- Write `unsafe fn` with a `# Safety` doc section, and wrap it in a **safe** function that enforces the contract (`split_at_mut`).
- Call C with `unsafe extern "C"` (mark `safe fn` only when any argument is fine) and `std::ffi` types; use `CString` for text.
- Export with `#[unsafe(no_mangle)] pub extern "C" fn` and C-compatible types; never let a panic cross the boundary.
- Python reaches Rust through `ctypes` or PyO3; Miri checks unsafe code for UB.

## Go deeper

- [The Rust Book, chapter 20.1: Unsafe Rust](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html) — the five superpowers, raw pointers, `extern` and safe abstractions.
- [The Rustonomicon](https://doc.rust-lang.org/nomicon/) — the official guide to writing unsafe code correctly, from aliasing to FFI.
- [The Rust Reference: Unsafety](https://doc.rust-lang.org/reference/unsafety.html) — exactly which operations are unsafe.
- [The Rust Reference: List of undefined behavior](https://doc.rust-lang.org/reference/behavior-considered-undefined.html) — what you must never do inside `unsafe`.
- [The Rust Edition Guide: Unsafe extern blocks](https://doc.rust-lang.org/edition-guide/rust-2024/unsafe-extern.html) — the edition 2024 `unsafe extern` and `safe fn` change.
- [Miri on GitHub](https://github.com/rust-lang/miri) — the interpreter that detects undefined behaviour, with install and usage instructions.
- [PyO3 user guide](https://pyo3.rs/) — the safe way to expose Rust to Python (the topic of a later lesson).

**Next:** [lesson 07 — Performance and profiling](07_performance_and_profiling.md).
