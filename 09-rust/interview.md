# Rust interview questions — from ownership to PyO3

**09 · Rust › Interview bank** · 55 questions · Level: Core · updated: 2026-11-26

**How to use this.** Read a question and answer it **aloud** before opening the answer, as if an interviewer were waiting. For "does this compile?" questions, decide first and then compare; the compiler's real message is quoted. Each answer ends with the lesson that teaches the topic: if your answer was shaky, revisit that lesson and run its example. Every code snippet below was compiled with Rust 1.99 (edition 2024) while writing this bank; the error codes are the real ones.

**Groups:** [Ownership](#ownership) (Q1–Q5) · [Borrowing](#borrowing) (Q6–Q10) · [Lifetimes](#lifetimes) (Q11–Q14) · [Traits and generics](#traits-and-generics) (Q15–Q20) · [Closures and iterators](#closures-and-iterators) (Q21–Q22) · [Send and Sync](#send-and-sync) (Q23–Q25) · [Smart pointers](#smart-pointers) (Q26–Q29) · [Errors](#errors) (Q30–Q32) · [Async](#async) (Q33–Q35) · [Unsafe and FFI](#unsafe-and-ffi) (Q36–Q38) · [Performance](#performance) (Q39–Q41) · [Python interop](#python-interop) (Q42–Q43) · [Data structures for DSA](#data-structures-for-dsa) (Q44–Q55) · [Where to practise](#where-to-practise)

---

## Ownership

**Q1. What are the ownership rules, and what problem do they solve?**

<details><summary>Answer</summary>

Every value has exactly one **owner**; there can be only one owner at a time; when the owner goes out of scope the value is **dropped** (its memory freed, its destructor run). Assigning or passing a non-`Copy` value **moves** ownership.

The rules give memory safety without a garbage collector: no double free (one owner frees), no use after free (a moved-from name cannot be used), no leaks in the normal case (scope end frees). The cost is paid at compile time, not at run time.

Lesson: [Ownership](01-basics/06_ownership.md)
</details>

**Q2. Does this compile? What are `Copy`, `Clone` and a move?**

```rust
fn main() {
    let a = String::from("hi");
    let b = a;
    println!("{a} {b}");
}
```

<details><summary>Answer</summary>

No: `error[E0382]: borrow of moved value: a`. `let b = a` **moves** the `String` (pointer, length, capacity are copied bitwise and `a` is invalidated), so `a` cannot be used.

- **Copy**: a marker for types that are duplicated by a plain bit copy on assignment (`i32`, `bool`, `char`, `&T`, tuples of Copy types). Copy types are never moved.
- **Clone**: an explicit, possibly expensive deep copy via `.clone()`.
- **Move**: the default for everything else.

`let b = a.clone();` fixes the example. Lesson: [Ownership](01-basics/06_ownership.md)
</details>

**Q3. In what order are values dropped, and what is RAII?**

```rust
struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}
fn main() {
    let _a = Noisy("a");
    let _b = Noisy("b");
    println!("end of main");
}
```

<details><summary>Answer</summary>

It prints `end of main`, `drop b`, `drop a`. Local variables are dropped in **reverse order of declaration** when the scope ends (struct fields are dropped in declaration order).

**RAII** (resource acquisition is initialisation) ties a resource's lifetime to a value's: a `File` closes, a `MutexGuard` unlocks and a `Box` frees when it is dropped, so cleanup cannot be forgotten and also runs on early `return` and `?`. Python's `with` blocks do this by hand; Rust does it by scope.

Lesson: [Ownership](01-basics/06_ownership.md), and [Smart pointers](02-intermediate/06_smart_pointers_and_interior_mutability.md) for `Drop`.
</details>

**Q4. Why is `String` not `Copy`?**

<details><summary>Answer</summary>

A `String` owns heap memory. A bitwise copy would give two owners of one buffer, and both would free it when dropped (a **double free**). The compiler forbids `Copy` on any type that implements `Drop` or owns such a resource. Making a real copy requires allocating a second buffer, which is what `.clone()` does, and Rust makes that cost visible in the source.

Lesson: [Ownership](01-basics/06_ownership.md)
</details>

**Q5. How do you let a function use a value without giving it away?**

<details><summary>Answer</summary>

Three options, in order of preference: **borrow** it (`fn len(s: &str)` / `&mut` if it must change); **clone** it when the function really needs its own copy; or **return it** back to the caller (clumsy, which is why borrowing exists). Taking ownership (`fn consume(s: String)`) is right when the function stores or consumes the value, such as a constructor or a builder step.

Lesson: [Ownership](01-basics/06_ownership.md), [References and borrowing](01-basics/07_references_and_borrowing.md)
</details>

## Borrowing

**Q6. State the borrowing rules and the reason for them.**

<details><summary>Answer</summary>

At any moment you may have **either** any number of shared references (`&T`) **or** exactly one mutable reference (`&mut T`), never both; and every reference must be valid for as long as it is used.

Reason: "many readers xor one writer" is exactly the condition under which data races, iterator invalidation and use-after-free cannot happen. The same rule prevents a single-threaded bug (pushing to a `Vec` while iterating it) and a multi-threaded one (two threads writing one value).

Lesson: [References and borrowing](01-basics/07_references_and_borrowing.md)
</details>

**Q7. Why does this not compile?**

```rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4);
    println!("{first}");
}
```

<details><summary>Answer</summary>

`error[E0502]: cannot borrow v as mutable because it is also borrowed as immutable`. `first` points into the vector's buffer; `push` may reallocate and move that buffer, leaving `first` dangling. In C++ this is silent undefined behaviour; in Python, a list of references hides the issue. Fixes: finish using `first` before the `push`, copy the value (`let first = v[0];`, since `i32` is `Copy`), or push first.

Lesson: [References and borrowing](01-basics/07_references_and_borrowing.md)
</details>

**Q8. How does Rust prevent dangling references?**

<details><summary>Answer</summary>

By tracking **lifetimes**: the compiler checks that a reference never outlives the value it points to. Returning a reference to a local variable is rejected (`E0515: cannot return value referencing local variable`); a function that returns a reference must be able to say which input it borrows from (`E0106: missing lifetime specifier` when it cannot).

Lesson: [References and borrowing](01-basics/07_references_and_borrowing.md), [Lifetimes](02-intermediate/03_lifetimes.md)
</details>

**Q9. What is the difference between `String`, `&String`, `&str` and a slice?**

<details><summary>Answer</summary>

`String` is an owned, growable, heap-allocated UTF-8 buffer. `&str` is a **string slice**: a borrowed view (pointer plus length) into UTF-8 bytes that live elsewhere (a `String`, or a literal in the binary). `&String` is a reference to the owner; it auto-converts to `&str` (deref coercion), so **function parameters should take `&str`**, which accepts both. A slice in general (`&[T]`, `&str`) is a borrowed contiguous range; it is a "fat pointer" carrying a length.

Lesson: [Collections](01-basics/10_collections.md), [Strings deep dive](02-intermediate/08_strings_text_and_formatting_deep_dive.md)
</details>

**Q10. Does this compile? (Non-lexical lifetimes)**

```rust
fn main() {
    let mut v = vec![1];
    let r = &v[0];
    println!("{r}");
    v.push(2);
    println!("{}", v.len());
}
```

<details><summary>Answer</summary>

Yes; it prints `1` and `2`. Since Rust 2018 a borrow lasts only until its **last use**, not until the end of the block (non-lexical lifetimes). `r` is last used in the first `println!`, so the borrow has ended when `push` runs. Move the `println!("{r}")` after the `push` and you get Q7's error.

Lesson: [References and borrowing](01-basics/07_references_and_borrowing.md)
</details>

## Lifetimes

**Q11. What is a lifetime, and why does `longest` need annotations?**

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}
fn main() {
    println!("{}", longest("ab", "abc"));
}
```

<details><summary>Answer</summary>

A lifetime is the region of code during which a reference is valid. Without `'a` the signature `fn longest(x: &str, y: &str) -> &str` fails with `E0106: missing lifetime specifier`: the result borrows from *one* of the arguments but the compiler cannot tell which. `'a` says "the result is valid for as long as **both** inputs are", so the result cannot outlive the shorter-lived input.

Lifetime annotations do not change how long anything lives; they describe relationships so the compiler can check callers.

Lesson: [Lifetimes](02-intermediate/03_lifetimes.md)
</details>

**Q12. What are the lifetime elision rules?**

<details><summary>Answer</summary>

Rules the compiler applies so common signatures need no annotations: (1) each reference parameter gets its own lifetime; (2) if there is exactly one input lifetime, it is given to all output references; (3) if one input is `&self` or `&mut self`, its lifetime is given to all outputs. If the output lifetimes are still undetermined, you must write them (as in `longest`, which has two inputs and no `self`).

Lesson: [Lifetimes](02-intermediate/03_lifetimes.md)
</details>

**Q13. What does `'static` mean? Is `T: 'static` "lives forever"?**

<details><summary>Answer</summary>

`&'static T` is a reference that is valid for the whole program (string literals live in the binary; leaked boxes). The **bound** `T: 'static` is weaker and often misunderstood: it means the type contains no **non-static borrows**, so a value of that type *can* live as long as needed. `String` and `Vec<i32>` satisfy `'static` although they are dropped normally. `tokio::spawn` and `thread::spawn` require `'static` because the new task may outlive the caller's stack frame.

Lesson: [Lifetimes](02-intermediate/03_lifetimes.md)
</details>

**Q14. When does a struct need a lifetime parameter?**

```rust
struct Parser<'a> {
    input: &'a str,
}
impl<'a> Parser<'a> {
    fn first_word(&self) -> &'a str {
        self.input.split(' ').next().unwrap_or("")
    }
}
fn main() {
    let text = String::from("hello world");
    let word = Parser { input: &text }.first_word();
    println!("{word}");
}
```

<details><summary>Answer</summary>

When it **holds a reference**: the parameter says "this struct cannot outlive the data it borrows". Returning `&'a str` (not `&str` tied to `&self`) lets `first_word`'s result outlive the `Parser` value itself, as the example shows (the temporary `Parser` is gone, `word` is still valid). If the struct owns its data (`String`), no lifetime is needed, which is simpler; borrow in structs only when avoiding the copy matters.

Lesson: [Lifetimes](02-intermediate/03_lifetimes.md)
</details>

## Traits and generics

**Q15. What is monomorphisation and what does it cost?**

<details><summary>Answer</summary>

For a generic function like `fn largest<T: PartialOrd>(xs: &[T])` the compiler generates a separate, fully specialised copy for each concrete type used (`largest::<i32>`, `largest::<f64>`). Calls are direct and can be inlined, so generics are **zero-cost at run time**. The price is compile time and binary size (code bloat) when many types are instantiated.

Lesson: [Generics](02-intermediate/01_generics.md), [Dispatch and memory layout](03-advanced/04_dispatch_and_memory_layout.md)
</details>

**Q16. How is a trait different from an interface in Java or an ABC in Python?**

<details><summary>Answer</summary>

Traits are implemented **separately from the type**: you can `impl MyTrait for i32`, subject to the orphan rule (Q20). They can provide default methods, have associated types and constants, and are used for static dispatch through generics as well as dynamic dispatch through `dyn`. They are not inheritance: there are no fields, no subclassing; reuse comes from composition plus trait bounds. Python's duck typing checks at run time; traits check at compile time.

Lesson: [Traits](02-intermediate/02_traits.md)
</details>

**Q17. `impl Trait` versus `dyn Trait`: when do you pick which?**

```rust
use std::fmt::Display;

fn show_static(x: impl Display) -> String {
    format!("<{x}>")
}
fn show_dynamic(items: &[Box<dyn Display>]) -> Vec<String> {
    items.iter().map(|i| format!("<{i}>")).collect()
}
fn main() {
    println!("{}", show_static(5));
    let mixed: Vec<Box<dyn Display>> = vec![Box::new(1), Box::new("two"), Box::new(3.5)];
    println!("{:?}", show_dynamic(&mixed));
}
```

<details><summary>Answer</summary>

`impl Trait` in argument position is **static dispatch**: one specialised copy per concrete type, fastest, but a collection must hold one type. `dyn Trait` is **dynamic dispatch** through a pointer plus a vtable: one compiled function, heterogeneous collections (`Vec<Box<dyn Display>>` holds an `i32`, a `&str` and an `f64` together) and plugin-style designs, at the cost of an indirect call and no inlining. Default to generics or `impl Trait`; reach for `dyn` when you need different types in one container or want to cut code size.

Lesson: [Traits](02-intermediate/02_traits.md), [Dispatch and memory layout](03-advanced/04_dispatch_and_memory_layout.md)
</details>

**Q18. What makes a trait *dyn-compatible* (formerly "object safe")?**

<details><summary>Answer</summary>

A trait can be used as `dyn Trait` only if the compiler can build a vtable for it: its methods must not return `Self` or be generic over types (the concrete size or instantiation would be unknown), must have a receiver (`&self`, `&mut self`, `self: Box<Self>`...) unless excluded with `where Self: Sized`, and the trait must not require `Self: Sized`. `Clone` is the classic example of a trait you cannot use as `dyn Clone` (its `clone` returns `Self`).

Lesson: [Advanced traits](03-advanced/03_advanced_traits.md)
</details>

**Q19. Associated type or generic parameter?**

```rust
trait Container {
    type Item;
    fn first(&self) -> Option<&Self::Item>;
}
struct Words(Vec<String>);
impl Container for Words {
    type Item = String;
    fn first(&self) -> Option<&String> {
        self.0.first()
    }
}
fn main() {
    println!("{:?}", Words(vec!["a".into()]).first());
}
```

<details><summary>Answer</summary>

Use an **associated type** when each implementing type has exactly one natural choice (an iterator has one `Item` type: `impl Iterator for Words { type Item = String }`). Callers then write `I: Iterator<Item = u32>` instead of carrying an extra parameter everywhere. Use a **generic parameter** when one type may implement the trait several ways, such as `impl From<A> for T` and `impl From<B> for T`, or `Add<Rhs>`.

Lesson: [Advanced traits](03-advanced/03_advanced_traits.md)
</details>

**Q20. What is the orphan rule, and how does the newtype pattern get around it?**

<details><summary>Answer</summary>

You may implement a trait for a type only if **either the trait or the type is defined in your crate**. This stops two crates from implementing the same foreign trait for the same foreign type (coherence). To implement, say, `Display` for `Vec<String>` you wrap it: `struct Names(Vec<String>);` and implement `Display for Names`. The wrapper costs nothing at run time. Implement `Deref` if you also want the inner type's methods.

Lesson: [Advanced traits](03-advanced/03_advanced_traits.md), [Idiomatic Rust and patterns](02-intermediate/09_idiomatic_rust_and_patterns.md)
</details>

## Closures and iterators

**Q21. What are `Fn`, `FnMut` and `FnOnce`?**

<details><summary>Answer</summary>

Three traits describing how a closure uses what it captured. `FnOnce` can be called once (it may move a captured value out); `FnMut` may be called many times and may mutate captured state; `Fn` may be called many times and only reads. Every closure implements the most permissive trait its body allows, and `Fn` implies `FnMut` implies `FnOnce`. Accept the **weakest** bound you can (`FnOnce` if you call once). `move` forces capture by value (needed to send a closure to another thread) but does not change which trait it implements.

Lesson: [Closures](02-intermediate/04_closures.md)
</details>

**Q22. Are iterator chains slower than loops? What does "lazy" mean here?**

```rust
fn main() {
    let total: u64 = (1..=1_000u64)
        .filter(|n| n % 3 == 0)
        .map(|n| n * n)
        .sum();
    println!("{total}");
}
```

<details><summary>Answer</summary>

No: in release builds the chain is compiled into a loop as tight as a hand-written one (zero-cost abstraction); in **debug** builds each adapter is a real call and chains can be slower. **Lazy** means `filter` and `map` do nothing when called; they build an iterator. Work happens only when a **consumer** (`sum`, `collect`, `for`) pulls items, one item at a time through the whole chain, with no intermediate `Vec`.

Lesson: [Iterators](02-intermediate/05_iterators.md), [Performance and profiling](03-advanced/07_performance_and_profiling.md)
</details>

## Send and Sync

**Q23. What do `Send` and `Sync` mean?**

<details><summary>Answer</summary>

Marker traits, implemented automatically by the compiler. `T: Send` means a value of `T` can be **moved to another thread**. `T: Sync` means `&T` can be **shared between threads**; equivalently, `T: Sync` exactly when `&T: Send`. Most types are both. They are `unsafe` traits: writing `unsafe impl Send` is a promise you must keep. `thread::spawn` requires its closure to be `Send`, which is how the compiler rejects thread-unsafe sharing.

Lesson: [Concurrency: threads and channels](03-advanced/01_concurrency_threads_and_channels.md)
</details>

**Q24. Why can't you send an `Rc` to another thread, and what do you use instead?**

```rust
use std::rc::Rc;
use std::thread;

fn main() {
    let r = Rc::new(5);
    thread::spawn(move || println!("{r}")).join().unwrap();
}
```

<details><summary>Answer</summary>

This fails with `error[E0277]: Rc<i32> cannot be sent between threads safely`. `Rc` updates its reference count with plain (non-atomic) arithmetic; two threads cloning or dropping at once could corrupt the count and cause a double free. `Arc` uses atomic operations and is `Send + Sync` when its contents are. Use `Arc<T>` for shared ownership across threads, `Arc<Mutex<T>>` when the data must also change.

Lesson: [Concurrency: threads and channels](03-advanced/01_concurrency_threads_and_channels.md), [Smart pointers](02-intermediate/06_smart_pointers_and_interior_mutability.md)
</details>

**Q25. What kind of concurrency bug does Rust prevent: data races or race conditions?**

<details><summary>Answer</summary>

**Data races** (unsynchronised access to the same memory where at least one is a write) are impossible in safe Rust, because `Send`/`Sync` and the borrowing rules forbid them. **Race conditions** (the outcome depends on timing, such as two tasks doing read-then-write on a counter under two separate lock acquisitions) are logic errors and remain possible. Deadlocks and lost updates are likewise yours to avoid; do the whole read-modify-write under one lock.

Lesson: [Concurrency: threads and channels](03-advanced/01_concurrency_threads_and_channels.md); a worked example is the `INCR` command in [Project 03](04-projects/03_concurrent_server_or_scraper.md).
</details>

## Smart pointers

**Q26. When do you need `Box<T>`?**

<details><summary>Answer</summary>

When you need a value on the **heap** with a single owner: (1) **recursive types** such as a linked list or tree node, because the compiler must know every type's size and a node that directly contains itself would be infinite (`Box` is one pointer wide); (2) **trait objects** (`Box<dyn Trait>`); (3) moving a large value without copying it. A `Box` frees its contents when dropped.

Lesson: [Smart pointers and interior mutability](02-intermediate/06_smart_pointers_and_interior_mutability.md)
</details>

**Q27. `Rc` versus `Arc`, and what is `Weak` for?**

<details><summary>Answer</summary>

Both give **shared ownership** with a reference count; the value is dropped when the last owner goes. `Rc` is for one thread (cheap, non-atomic count); `Arc` is thread-safe (atomic count, slightly slower). Two `Rc`s that point at each other form a **reference cycle** and never reach zero (a memory leak, which is safe, just wasteful). `Weak` is a non-owning pointer that does not keep the value alive; `upgrade()` returns `Option<Rc<T>>`. Use it for back-pointers such as child to parent.

Lesson: [Smart pointers and interior mutability](02-intermediate/06_smart_pointers_and_interior_mutability.md)
</details>

**Q28. What is interior mutability? What happens on a double `borrow_mut`?**

```rust
use std::cell::RefCell;

fn main() {
    let cell = RefCell::new(vec![1]);
    let guard = cell.borrow_mut();
    println!("second borrow ok? {}", cell.try_borrow_mut().is_ok());
    drop(guard);
    cell.borrow_mut().push(2);
    println!("{:?}", cell.borrow());
}
```

<details><summary>Answer</summary>

Interior mutability lets you change data through a shared reference by moving the borrow check from compile time to **run time**. `Cell<T>` copies values in and out; `RefCell<T>` hands out `Ref`/`RefMut` guards and counts them. Breaking the rules compiles but **panics** (`already borrowed: BorrowMutError`) when you call `borrow_mut` twice at once; `try_borrow_mut` returns an `Err` instead. The example prints `second borrow ok? false` and then `[1, 2]`. The thread-safe equivalents are `Mutex` and `RwLock`. Typical pairing: `Rc<RefCell<T>>` (single thread) or `Arc<Mutex<T>>` (threads).

Lesson: [Smart pointers and interior mutability](02-intermediate/06_smart_pointers_and_interior_mutability.md)
</details>

**Q29. What do `Deref` and `Drop` do?**

<details><summary>Answer</summary>

`Deref` lets a type behave like a reference to its contents, so `*b` works on a `Box<T>` and **deref coercion** converts `&String` to `&str` and `&Box<T>` to `&T` automatically at function calls. `Drop` runs cleanup code when a value goes out of scope; you cannot call `drop` on a value's own method directly, but `std::mem::drop(x)` moves `x` into a function that ends immediately. Together they make smart pointers feel like plain references.

Lesson: [Smart pointers and interior mutability](02-intermediate/06_smart_pointers_and_interior_mutability.md)
</details>

## Errors

**Q30. `panic!` or `Result`?**

<details><summary>Answer</summary>

Use `Result<T, E>` for failures a caller can reasonably handle (missing file, bad input, network error); use `panic!` (and `unwrap`/`expect`/indexing) for **bugs**: broken invariants and states that should be impossible, or in quick prototypes and tests. A panic unwinds (or aborts, per profile) the thread; it is not an exception system to catch routinely. Libraries should almost never panic on bad input from users. `expect("reason")` documents why an `unwrap` is believed safe.

Lesson: [Error handling](01-basics/11_error_handling.md)
</details>

**Q31. What does the `?` operator do?**

```rust
use std::num::ParseIntError;

fn parse_double(s: &str) -> Result<i32, ParseIntError> {
    let n = s.trim().parse::<i32>()?;
    Ok(n * 2)
}
fn main() {
    println!("{:?} {:?}", parse_double(" 21 "), parse_double("x").is_err());
}
```

<details><summary>Answer</summary>

On `Ok(v)` it unwraps to `v`; on `Err(e)` it **returns early** from the function with `Err(From::from(e))`. The `From` conversion is what lets one function that returns your own error type use `?` on `io::Error`, `ParseIntError` and others, if you implement `From` for each. It also works on `Option` (returning `None`). The function's return type must be compatible (`Result` or `Option`), which is why `?` does not compile in a `main` that returns `()`.

Lesson: [Error handling](01-basics/11_error_handling.md)
</details>

**Q32. `thiserror` or `anyhow`? And `Option` or `Result`?**

<details><summary>Answer</summary>

`thiserror` generates `Display`, `Error` and `From` for your own error **enum**; it suits **libraries**, where callers want to match on variants. `anyhow::Error` is one opaque error type with context messages and a printable chain; it suits **applications** and `main`. `Option<T>` means "a value may be absent" with no error to explain (a lookup that finds nothing); `Result<T, E>` means "this operation can fail, and here is why". Convert with `ok_or(err)` and `.ok()`.

Lesson: [Error handling](01-basics/11_error_handling.md); both crates used together in [Project 01](04-projects/01_cli_tool.md)
</details>

## Async

**Q33. What is a future, and why does an `async fn` do nothing until awaited?**

<details><summary>Answer</summary>

A future is a value implementing `Future`, whose `poll` method returns `Ready(value)` or `Pending`. Calling an `async fn` only builds the state machine; no code runs until a runtime **polls** it (`.await` inside another future, or `spawn`). Python coroutines are lazy in the same way. Forgetting `.await` gives a compiler warning ("unused implementer of Future that must be used") and a value of type `impl Future`, not the result.

Lesson: [Async Rust and Tokio](03-advanced/02_async_rust_and_tokio.md)
</details>

**Q34. Why is blocking inside async code a bug, and how do you fix it?**

<details><summary>Answer</summary>

Async tasks are scheduled **cooperatively**: a task yields only at `.await`. A blocking call (`std::thread::sleep`, heavy computation, synchronous file or network I/O) holds its worker thread, so every task on that thread stalls; with few workers the whole server freezes. The compiler cannot detect it. Fix: use the async version (`tokio::time::sleep`, `tokio::fs`), or move the work to a thread pool with `tokio::task::spawn_blocking` (or rayon for CPU-heavy work) and await the result.

Lesson: [Async Rust and Tokio](03-advanced/02_async_rust_and_tokio.md)
</details>

**Q35. Why does holding a `std::sync::MutexGuard` across an `.await` fail inside `tokio::spawn`?**

<details><summary>Answer</summary>

`tokio::spawn` needs the future to be `Send` because the task may resume on another worker thread. A `std` `MutexGuard` is not `Send` (it must be released on the locking thread), so the compiler reports `future cannot be sent between threads safely ... used across an await`. Keep the critical section synchronous and drop the guard before awaiting (copy out what you need), or use `tokio::sync::Mutex`, whose guard may live across `.await`.

Lesson: [Async Rust and Tokio](03-advanced/02_async_rust_and_tokio.md); the real error message is shown in [Project 03](04-projects/03_concurrent_server_or_scraper.md)
</details>

## Unsafe and FFI

**Q36. What does `unsafe` allow, and what does it not switch off?**

```rust
fn main() {
    let x = 10;
    let p = &x as *const i32;
    let y = unsafe { *p };
    println!("{y}");
}
```

<details><summary>Answer</summary>

Five extra abilities: dereference a **raw pointer** (as above), call an `unsafe` function (including FFI), access or modify a **mutable static**, implement an `unsafe` trait (`Send`, `Sync`), and access fields of a **union**. It does **not** turn off the borrow checker or type checking; those still apply to references. Creating a raw pointer is safe; only dereferencing is not. `unsafe` marks code whose safety the *programmer* must prove.

Lesson: [Unsafe Rust and FFI](03-advanced/06_unsafe_rust_and_ffi.md)
</details>

**Q37. What is a safe abstraction over unsafe code, and what does "unsound" mean?**

<details><summary>Answer</summary>

A function or type whose safe API cannot be misused to cause undefined behaviour, even though its implementation contains `unsafe` blocks (`Vec`, `Mutex` and `String` all do). Keep the `unsafe` region small, document the invariants in a `// SAFETY:` comment, and test under Miri, an interpreter that detects undefined behaviour. A safe function that can cause UB through some legal call is **unsound**, which is a bug in the library, not in the caller.

Lesson: [Unsafe Rust and FFI](03-advanced/06_unsafe_rust_and_ffi.md)
</details>

**Q38. How do you call C from Rust, and what does `#[repr(C)]` do?**

<details><summary>Answer</summary>

Declare the foreign function in an `unsafe extern "C"` block (edition 2024 syntax; plain `extern "C"` before) and link the library. Every call is `unsafe`, since the compiler cannot check C (edition 2024 lets you mark an item `safe fn` inside the block when you have checked it is always safe to call). For structs shared with C, `#[repr(C)]` fixes the field order and padding to C's rules, because Rust's default layout is unspecified and may reorder fields. Wrap the raw calls in a safe function that checks arguments and converts types (`CString`/`CStr` for strings). For going the other way, `#[unsafe(no_mangle)] pub extern "C" fn` (edition 2024 syntax; `#[no_mangle]` before) exports a function.

Lesson: [Unsafe Rust and FFI](03-advanced/06_unsafe_rust_and_ffi.md)
</details>

## Performance

**Q39. Why must you benchmark `--release`, and what does criterion add?**

<details><summary>Answer</summary>

Debug builds use `opt-level = 0`: no inlining, no vectorisation, overflow checks on, so Rust can be 10x to 100x slower and iterator chains are hit hardest. `cargo build --release` enables optimisation. A single timing is noisy; **criterion** runs many iterations, warms up, reports a confidence interval and compares against the previous run. Use `std::hint::black_box` so the optimiser cannot delete the work you are measuring.

Lesson: [Performance and profiling](03-advanced/07_performance_and_profiling.md)
</details>

**Q40. How do you find *why* a program is slow?**

<details><summary>Answer</summary>

Profile, do not guess. Build with debug symbols in release (`debug = true` in the release profile), then use a sampling profiler such as `perf` with a **flamegraph** (`cargo flamegraph`): the widest boxes are where time goes. Check allocation counts next, since heap allocation in a hot loop is a common cost. Fix the biggest box, then measure again with criterion.

Lesson: [Performance and profiling](03-advanced/07_performance_and_profiling.md)
</details>

**Q41. Name ways to avoid needless allocation.**

<details><summary>Answer</summary>

Take `&str` and `&[T]` instead of `String` and `Vec<T>` in parameters; return borrowed data when the caller's data outlives the result (Project 01's `Match<'a>`); pre-size collections with `Vec::with_capacity` or `String::with_capacity`; reuse a buffer across loop iterations (`buf.clear()`); avoid `.clone()` to appease the borrow checker; use iterators instead of collecting intermediate `Vec`s; and prefer `&[u8]` or `Cow<str>` when data is only sometimes modified.

Lesson: [Performance and profiling](03-advanced/07_performance_and_profiling.md), [Project 01](04-projects/01_cli_tool.md)
</details>

## Python interop

**Q42. How would you speed up a slow Python function with Rust, and how does the pieces fit together?**

<details><summary>Answer</summary>

Profile first to confirm the function is the bottleneck. Write the hot path as a Rust function in a crate with `crate-type = ["cdylib"]`, annotate it with PyO3's `#[pyfunction]` and `#[pymodule]`, and build and install it into the virtual environment with `maturin develop --release`; Python then simply `import`s it. PyO3 generates argument conversion, exception mapping (`Result::Err` becomes a Python exception) and reference counting. Examples in the wild: Polars, pydantic-core, ruff, tokenizers.

Lesson: [Rust and Python interop](03-advanced/08_rust_and_python_interop.md)
</details>

**Q43. What are the costs and limits of calling Rust from Python? How do you get real parallelism?**

<details><summary>Answer</summary>

Each call converts arguments and results between Python objects and Rust types, and collections are **copied**, so many tiny calls can be slower than staying in Python; pass whole batches or zero-copy buffers (NumPy arrays, `bytes`, Arrow) and loop in Rust. For CPU-bound Rust code, **release the GIL** around the work (`py.detach(|| ...)`, called `allow_threads` before PyO3 0.26) so Python threads can run it in parallel; the closure may not touch Python objects, and the compiler enforces that. Keep core logic in plain Rust, test it with `cargo test`, and test the Python-facing layer with pytest.

Lesson: [Rust and Python interop](03-advanced/08_rust_and_python_interop.md)
</details>

## Data structures for DSA

**Q44. What does each std collection cost, and how do you choose in a LeetCode problem?**

<details><summary>Answer</summary>

`Vec`: index O(1), push O(1) amortised, insert or remove in the middle O(n). `VecDeque`: O(1) at both ends. `HashMap`/`HashSet`: O(1) average, random order. `BTreeMap`/`BTreeSet`: O(log n), sorted, with `range`. `BinaryHeap`: push and pop O(log n), peek O(1). Choose by the operations the problem needs (lookup by key, nearest at or before, smallest next, push and pop at an end), not by the story; then check the O() against the input size (10^5 elements rules out O(n^2)).

Lesson: [Complexity and DSA in Rust](05-data-structures/01_complexity_and_dsa_in_rust.md), [Choosing the right structure](05-data-structures/13_choosing_the_right_structure.md)
</details>

**Q45. How do `usize` and `i32` interact in LeetCode solutions, and what goes wrong?**

<details><summary>Answer</summary>

LeetCode signatures use `i32`; indices must be `usize`, and Rust never converts silently, so you cast with `as` at the boundary. Subtracting on a `usize` below zero panics in debug builds and wraps in release (`r - 1` on row 0). Do arithmetic that may go negative in `i64`/`isize`, or use `checked_sub`, `abs_diff` and `checked_add_signed`. Sums of many `i32` values overflow: accumulate in `i64`.

Lesson: [Complexity and DSA in Rust](05-data-structures/01_complexity_and_dsa_in_rust.md), [Graphs, union-find and arenas](05-data-structures/11_graphs_union_find_and_arenas.md)
</details>

**Q46. What is the Rust equivalent of Python's `bisect_left` and `bisect_right`?**

<details><summary>Answer</summary>

`slice::partition_point(|x| x < target)` returns the first index whose element is not less than the target, which is `bisect_left`; with `<= target` it is `bisect_right`. `binary_search` returns `Result<usize, usize>`: `Ok(i)` for a hit (any one of equal elements) and `Err(i)` for the insertion point. Both need a sorted slice, and both are O(log n). Keeping a `Vec` sorted costs O(n) per insert because of the shift.

Lesson: [Binary search and sorted vecs](05-data-structures/03_binary_search_and_sorted_vecs.md)
</details>

**Q47. Why is `HashMap` iteration order unspecified, and how do you get a stable order?**

<details><summary>Answer</summary>

The default hasher (SipHash 1-3) is seeded randomly per map to resist hash-flooding attacks, so the layout, and with it the iteration order, differs between runs. For a stable order sort the keys before printing or comparing, use `BTreeMap` (sorted), or keep insertion order with `IndexMap` (a crate) or a `Vec` of keys plus a `HashMap` of positions. A faster custom `Hasher` through `BuildHasherDefault` trades the attack resistance for speed.

Lesson: [HashMap and HashSet internals](05-data-structures/05_hashmap_and_hashset_internals.md)
</details>

**Q48. How do you answer floor and ceiling queries, and what can `std` not do?**

<details><summary>Answer</summary>

`BTreeMap::range(..=x).next_back()` is the floor (greatest key at or below `x`) and `range(x..).next()` the ceiling, both O(log n); use `Excluded` bounds for strictly below or above. `first_key_value`, `pop_first` and `split_off` cover the ends. `std` has no rank/select (the k-th smallest, or the position of a key): combine a Fenwick tree over compressed values, or use a crate.

Lesson: [BTreeMap and BTreeSet](05-data-structures/06_btreemap_and_btreeset_sorted_containers.md)
</details>

**Q49. Implement a min-heap in Rust. What do you do for floats or structs?**

<details><summary>Answer</summary>

`BinaryHeap` is a max-heap, so push `Reverse(x)` (or `Reverse((priority, item))`: tuples compare field by field, so the priority goes first). A struct needs `Ord`, `PartialOrd`, `Eq`, `PartialEq` implemented consistently, usually by comparing one field. `f64` is not `Ord` because of NaN; wrap it with a `total_cmp` comparison or use `OrderedFloat` (a crate). There is no decrease-key: push a new entry and skip stale ones when they pop.

Lesson: [Heaps and priority queues](05-data-structures/08_heaps_and_priority_queues.md)
</details>

**Q50. Why is a linked list hard in Rust, and how do you reverse one?**

<details><summary>Answer</summary>

A node must own the next node, so LeetCode's list is `Option<Box<ListNode>>` and a `Box` list can never have a cycle or a second owner. Shared or doubly linked structures need `Rc<RefCell<…>>` with `Weak`, or an index arena. To reverse: loop with `prev` and `cur`; `cur = node.next.take()` detaches the rest, `node.next = prev` re-points, `prev = Some(node)`. `Option::take` is the tool because you cannot move out of a borrow and leave a hole. O(n) time, O(1) space.

Lesson: [Linked lists in Rust](05-data-structures/09_linked_lists_in_rust.md)
</details>

**Q51. Explain LeetCode's `Option<Rc<RefCell<TreeNode>>>`, and how you would write your own tree instead.**

<details><summary>Answer</summary>

`Rc` shares ownership, `RefCell` allows mutation through the shared pointer with run-time borrow checks (a violation panics), `Option` marks a missing child. Reading is `node.borrow().val`, descending is `.clone()` of the child (a counter bump, not a deep copy). For your own tree prefer `Option<Box<Node>>` (single owner, compile-time checks) or an arena `Vec<Node>` with `usize` links, which also gives parent pointers without `Weak`.

Lesson: [Trees in Rust](05-data-structures/10_trees_in_rust.md)
</details>

**Q52. How do you traverse a tree or graph iteratively, and why would you?**

<details><summary>Answer</summary>

Replace the call stack with a `Vec` stack for depth-first order, or a `VecDeque` queue for breadth-first order; for inorder, walk left pushing nodes, pop and visit, then go right. Rust has no recursion-depth exception: a chain of a few hundred thousand nodes can overflow the thread's stack and abort the process, so unbounded depth needs an explicit stack. In BFS, read `queue.len()` once per level to process a level at a time.

Lesson: [Trees in Rust](05-data-structures/10_trees_in_rust.md), [Graphs, union-find and arenas](05-data-structures/11_graphs_union_find_and_arenas.md)
</details>

**Q53. Write Dijkstra in Rust. What are the common mistakes?**

<details><summary>Answer</summary>

Adjacency list `Vec<Vec<(usize, i64)>>`, `dist: Vec<Option<i64>>` and a `BinaryHeap<Reverse<(i64, usize)>>` (distance first). Pop the smallest; skip it if `d > dist[u]` (a stale entry); relax each edge, pushing improved distances. O((V + E) log V). Mistakes: forgetting `Reverse`, putting the node before the distance in the tuple, using `i32` sums that overflow, negative weights (use Bellman-Ford), and not skipping stale entries.

Lesson: [Graphs, union-find and arenas](05-data-structures/11_graphs_union_find_and_arenas.md), [Heaps and priority queues](05-data-structures/08_heaps_and_priority_queues.md)
</details>

**Q54. What is the arena pattern, and when do you use it instead of `Rc<RefCell<…>>`?**

<details><summary>Answer</summary>

Store all nodes in a `Vec` and link them with indices (`usize` or a newtype). It removes per-node allocation, cannot leak through cycles, makes parent links and graphs trivial and drops in one go. Use it for graphs, doubly linked lists, LRU caches and trees with parents. Hazards: an index is only valid for its own arena and can go stale after removals, and two `&mut` into one `Vec` conflict (copy values out, keep indices, `split_at_mut` or `get_disjoint_mut`).

Lesson: [Graphs, union-find and arenas](05-data-structures/11_graphs_union_find_and_arenas.md), [Linked lists in Rust](05-data-structures/09_linked_lists_in_rust.md)
</details>

**Q55. Which borrow-checker errors do DSA programs hit most, and what are the fixes?**

<details><summary>Answer</summary>

Mutating a `Vec` while iterating it (E0502): collect the changes first, loop by index, or use `retain`. Reading a `HashMap` entry and then inserting (E0502): copy or clone the value out first, or use the entry API. Moving a `String` out of a `Vec` by index (E0507): borrow, `clone`, `mem::take` or `swap_remove`. Two `&mut` into one `Vec` (E0499): `swap`, `split_at_mut` or `get_disjoint_mut`. A memo borrowed across a recursive `&mut self` call: return early from a copied value before recursing. Store indices, not references, inside structures.

Lesson: [Choosing the right structure](05-data-structures/13_choosing_the_right_structure.md)
</details>

## Where to practise

- Work through the [exercises](README.md#curriculum) of each lesson; every one has a `cargo test` check.
- Build the three [projects](04-projects/01_cli_tool.md): they cover errors, testing, ownership of real data, and concurrency.
- [Rustlings](https://github.com/rust-lang/rustlings) — small broken programs that you fix until they compile; very good for borrow-checker fluency.
- [Exercism: Rust track](https://exercism.org/tracks/rust) — graded exercises with mentor feedback.
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/) — short runnable examples for quick revision before an interview.
- [Rust quiz (dtolnay)](https://dtolnay.github.io/rust-quiz/) — tricky "what does this print" puzzles for the advanced questions.
