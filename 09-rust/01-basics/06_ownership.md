# Ownership — who owns a value, and when it is freed

**09 · Rust › Basics · Lesson 06** · ~75 min · Level: Core · Prerequisites: Rust lessons 01–05 of the [Rust track](../README.md) (setup, variables, types, functions, control flow) · updated: 2026-11-10

> **Run the example:** `cargo run -p examples --bin 06_ownership` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises ownership` · solutions in `code/solutions/src/ownership.rs` (`cargo test -p solutions`)

## What you'll learn

- What the **stack** and the **heap** are, and why the difference matters.
- Rust's three **ownership rules** — the whole system fits in three sentences.
- What a **move** is, why `let b = a;` can make `a` unusable, and how to read error **E0382**.
- When to **clone**, and which types are simply **copied**.
- How ownership flows into and out of functions.
- How **drop** frees memory (and other resources) automatically, without a garbage collector.
- How all of this compares with what Python does.

## Big picture

Every program must eventually give memory back. Languages take one of three approaches:
- **Manual (C, C++):** you call `free` yourself. That's fast, but forgetting causes leaks, and freeing twice — or using memory after freeing it — causes crashes and security holes.
- **Garbage collection (Python, Java, Go):** the runtime tracks what's still reachable and frees the rest. That's safe and convenient, but it costs extra memory and CPU, and you don't control *when* things are freed.
- **Ownership (Rust):** the compiler enforces simple rules about who owns each value, and inserts the "free" call itself at exactly the right place. It's safe like a garbage collector and fast like C — the price is learning the rules.

A physical analogy: a **book** can be in only one person's hands at a time. If you *give* it to a friend, you no longer have it — you can't read it, and you're not responsible for returning it to the library. If you want you both to have it, you must *photocopy* it, which costs time and paper. When the last holder is done, the book goes back. In Rust, *giving* is a **move**, *photocopying* is a **clone**, and *going back to the library* is a **drop**.

Ownership is the idea that makes Rust Rust: borrowing, lifetimes and smart pointers (the next lessons) are all built on it.

## 1. The stack and the heap

A running program keeps data in two regions of memory:

- The **stack** holds values whose size is known at compile time — integers, booleans, characters, fixed-size arrays — plus the *fixed-size part* of everything else. Pushing and popping is extremely fast, and a function's stack values disappear automatically when it returns.
- The **heap** holds data whose size is only known at run time, or that can grow — the characters of a `String`, the items of a `Vec`. Allocating means asking the allocator for space and getting back an address (a pointer).

A `String` is both. Its stack part is three numbers — a pointer to the heap buffer, the length and the capacity — and its text lives on the heap:

```rust
let s1 = String::from("hello");
```

```mermaid
flowchart LR
    subgraph stack["Stack: s1"]
        p["ptr"]
        l["len = 5"]
        c["capacity = 5"]
    end
    subgraph heap["Heap"]
        h["h | e | l | l | o"]
    end
    p --> h
```

Freeing the stack part is automatic. Freeing the heap part is the hard problem every language solves differently — and the one ownership solves at compile time.

## 2. The three ownership rules

1. Each value in Rust has an **owner** (a variable, a field, a collection slot…).
2. There can only be **one owner at a time**.
3. When the owner goes **out of scope**, the value is **dropped** (its memory is freed).

That's all. Everything else in this lesson follows from these three sentences.

## 3. Moves: assignment transfers ownership

```rust
let s1 = String::from("hello");
let s2 = s1;          // the String's ownership MOVES from s1 to s2
println!("{s2}");     // fine
// println!("{s1}");  // compile error — see below
```

`let s2 = s1;` copies only the three stack numbers (pointer, length, capacity), so `s2` points at the *same* heap buffer. If both stayed valid, both would try to free that buffer at the end of the scope — a **double free**. Rust prevents that by declaring `s1` invalid after the move:

```mermaid
flowchart LR
    s1["s1 (moved, unusable)"]
    s2["s2: ptr, len 5, cap 5"]
    h["heap: h e l l o"]
    s2 --> h
    s1 -. was .-> h
    style s1 fill:#eeeeee,stroke:#999999,color:#777777
```

If you uncomment the last line, the compiler (Rust 1.99) says:

```text
error[E0382]: borrow of moved value: `s1`
 --> src/main.rs:4:16
  |
2 |     let s1 = String::from("hello");
  |         -- move occurs because `s1` has type `String`, which does not implement the `Copy` trait
3 |     let s2 = s1;
  |              -- value moved here
4 |     println!("{s1}, world");
  |                ^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let s2 = s1.clone();
  |                ++++++++
```

**How to read it:** the compiler points at three places — where the value was created, where it was moved, and where you tried to use it afterwards. (It says *borrow* because `println!` only borrows its arguments; you'll meet borrowing in [lesson 07](07_references_and_borrowing.md).) Rust's error messages are detailed on purpose — read them top to bottom; they usually contain the fix.

## 4. Clone: an explicit deep copy

When you really want two independent values, ask for a copy of the heap data with `.clone()`:

```rust
let s2 = String::from("hello");
let s3 = s2.clone();          // new heap buffer with the same bytes
println!("{s2} and {s3}");    // both usable
```

```mermaid
flowchart LR
    s2["s2"] --> h1["heap: h e l l o"]
    s3["s3 = s2.clone()"] --> h2["heap: h e l l o (separate copy)"]
```

The example program prints both heap addresses to prove they differ. Cloning costs time and memory proportional to the data, which is why Rust makes you write it explicitly. If you see `.clone()`, you know a copy is happening.

## 5. Copy types: when assignment just copies

Some types are so small and simple that copying is as cheap as moving, and there's no heap data to double-free. These types implement the **`Copy`** trait, and assignment copies them; the original stays usable:

```rust
let a = 5;
let b = a;              // i32 is Copy: a is copied
println!("{a} {b}");    // both fine
```

**Copy types:** all integers and floats, `bool`, `char`, shared references `&T`, and tuples or arrays made only of Copy types (e.g. `(i32, bool)`, `[u8; 4]`).

**Not Copy:** `String`, `Vec<T>`, `Box<T>` — anything that owns heap memory or another resource. A type can be `Copy` only if copying its bits is a complete, safe copy.

## 6. Ownership and functions

Passing a value to a function works exactly like assignment — it **moves** (or copies, for Copy types). Returning a value moves it **out** to the caller:

```rust
fn takes_ownership(s: String) {
    println!("{s}");
}                                  // s goes out of scope here and is dropped

fn gives_back(s: String) -> String {
    let mut s = s;                 // we own it, so we may make it mutable
    s.push_str(" (returned)");
    s                              // ownership moves back to the caller
}

fn main() {
    let s3 = String::from("hello");
    takes_ownership(s3);           // s3 moved in — unusable from here on
    let back = gives_back(String::from("a value"));
    println!("{back}");
}
```

```mermaid
sequenceDiagram
    participant main
    participant f as takes_ownership
    main->>f: s3 (ownership moves)
    Note over main: s3 can no longer be used here
    f-->>f: uses s, then drops it at the closing brace
```

Passing ownership back and forth for every function call would be tedious. That's exactly the problem **borrowing** (`&s`, [lesson 07](07_references_and_borrowing.md)) solves: functions can *use* a value without taking ownership.

## 7. Drop: freeing at the end of the scope

When an owner goes out of scope, Rust calls `drop` on the value — for a `String` that frees its heap buffer. Values are dropped in **reverse order of declaration**, and you can watch it happen by giving a type a custom `Drop`:

```rust
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("dropping {}", self.0);
    }
}

fn main() {
    let _first = Noisy("first");
    let _second = Noisy("second");
}   // prints "dropping second", then "dropping first"
```

This pattern — **acquire a resource when a value is created, release it when the value is dropped** — is called **RAII** (Resource Acquisition Is Initialization). It works for far more than memory:
- a `File` closes when dropped;
- a `MutexGuard` unlocks when dropped;
- a network connection shuts down when dropped.

You never forget to clean up, and cleanup happens at a predictable moment. You can also drop early by calling `drop(value)`.

## From Python

Python and Rust disagree about what `b = a` means:

```python
a = [1, 2, 3]
b = a            # b and a are two names for the SAME list
b.append(4)
print(a)         # [1, 2, 3, 4]: the change is visible "through" a
c = list(a)      # an explicit (shallow) copy
del a            # removes the NAME a; the list lives on, because b still refers to it
```

```rust
let a = vec![1, 2, 3];
let b = a;             // ownership MOVES to b; the name a is now unusable
// println!("{a:?}");  // error[E0382]: borrow of moved value: `a`
let c = b.clone();     // an explicit deep copy
drop(b);               // free b's buffer right now; c is unaffected
println!("{c:?}");
```

| Idea | Python | Rust |
|---|---|---|
| Who frees memory | a reference count plus a cycle-detecting garbage collector, at runtime | the single owner, at a point fixed at compile time |
| `b = a` for a list or string | both names share one object | ownership moves; `a` becomes unusable |
| Explicit copy | `list(x)`, `x.copy()`, `copy.deepcopy(x)` | `x.clone()` |
| Numbers and booleans | immutable objects, shared freely | `Copy` types, copied on assignment |
| Deterministic cleanup | `with open(...) as f:` | automatic: `drop` at the end of scope (RAII) |
| Shared ownership | the default for everything | opt-in with `Rc<T>` / `Arc<T>` (a later lesson) |

The trade-off in one line: Python shares by default and pays at runtime to track sharing; Rust has one owner by default, checks it at compile time, and makes sharing explicit.

## Visualize it

The diagrams above show the three situations to recognise on sight:
- a **move** — one owner, the old name greyed out;
- a **clone** — two owners, two heap buffers;
- **ownership flowing into a function** — dropped when it returns.

The example program (`cargo run -p examples --bin 06_ownership`) makes them observable: it prints the two heap addresses after a clone, and shows the drop order (`second` before `first`) as a scope ends.

## Common mistakes

Compiler errors you'll meet, in plain words:

- **E0382 — use or borrow of a moved value.** You used a variable after giving its value away (by assignment, a function call or a `for` loop). Fixes: use the new owner; borrow instead of moving ([lesson 07](07_references_and_borrowing.md)); or `.clone()` if you truly need two copies.
- **Cloning everything to silence the compiler.** It compiles, but it hides unnecessary copies and usually means a borrow was wanted. Clone deliberately, not reflexively.
- **Expecting `let b = a;` to copy a `String` or `Vec`.** Only `Copy` types are copied; everything else moves.
- **Forgetting that `for x in v` consumes the vector.** After the loop, `v` is gone. Write `for x in &v` to borrow instead (lesson 07).
- **E0507 — cannot move out of an index.** `let s = v[0];` would leave a hole in the vector, so Rust refuses. Use `v[0].clone()`, `v.remove(0)`, or borrow with `&v[0]`.
- **Partial moves.** Moving one field out of a struct or tuple leaves the whole value partly moved, so you can't use it as a whole afterwards.

## Interview corner

**Q1. State Rust's ownership rules.**

<details><summary>Answer</summary>

Each value has exactly one owner at a time; ownership can be moved; when the owner goes out of scope, the value is dropped (freed). The compiler checks all of this, so memory is freed exactly once and never used after being freed — with no garbage collector.
</details>

**Q2. Move vs Copy vs Clone?**

<details><summary>Answer</summary>

A **move** transfers ownership (copying only the small stack part) and invalidates the source. A **Copy** type (integers, bool, char, `&T`, tuples and arrays of Copy types) is duplicated bit-for-bit on assignment, and both stay valid. A **clone** is an explicit, possibly expensive deep copy (`.clone()`) that creates a second independent owner — for example, a new heap buffer.
</details>

**Q3. How does Rust free memory without a garbage collector?**

<details><summary>Answer</summary>

The compiler knows statically where each owner goes out of scope and inserts the `drop` call there. Because ownership is unique (or explicitly shared through `Rc`/`Arc`, which count references), there's no need to scan the heap at runtime. That gives deterministic, zero-overhead cleanup.
</details>

**Q4. Why isn't `String` `Copy`?**

<details><summary>Answer</summary>

Copying its bits would duplicate the pointer, not the text, giving two owners of one heap buffer and a double free when both are dropped. A real copy needs a new allocation, which is expensive, so Rust makes it explicit via `Clone`. A type that implements `Drop` can never be `Copy`.
</details>

**Q5. What is RAII? Give two examples in Rust.**

<details><summary>Answer</summary>

Resource Acquisition Is Initialization: a resource is tied to a value's lifetime and released in its `drop`. Examples: `File` closes its handle when dropped, `MutexGuard` releases the lock when dropped, and `Vec`/`String` free their heap buffers.
</details>

**Q6. A `String` is passed to a function that doesn't return it. What happens to it?**

<details><summary>Answer</summary>

Ownership moved into the function's parameter. When the function returns, the parameter goes out of scope and the `String` is dropped (its buffer freed). The caller can no longer use the original variable.
</details>

## Exercises

Open `09-rust/code/exercises/src/ownership.rs`, replace each `todo!()`, then run `cargo test -p exercises ownership` (from `09-rust/code`) until all five tests pass. Each test fails with "not yet implemented" until you've written that function. Reference solutions are in `09-rust/code/solutions/src/ownership.rs` (`cargo test -p solutions`); they're also below.

### Exercise 1 — take and return (easy)

`take_and_return(s: String) -> String`: you own `s`. Append `"!"` and give it back.

<details><summary>Solution</summary>

```rust
pub fn take_and_return(s: String) -> String {
    let mut s = s;   // re-bind as mutable: we own it
    s.push('!');
    s
}
```
</details>

### Exercise 2 — make copies (easy)

`make_copies(s: String, n: usize) -> Vec<String>`: return `n` copies of `s`, cloning only `n - 1` times and moving the original in last.

<details><summary>Solution</summary>

```rust
pub fn make_copies(s: String, n: usize) -> Vec<String> {
    let mut out = Vec::with_capacity(n);
    if n == 0 {
        return out; // `s` is dropped here
    }
    for _ in 1..n {
        out.push(s.clone());
    }
    out.push(s); // the original moves into the vector — no clone wasted
    out
}
```
</details>

### Exercise 3 — keep the longer string (medium)

`longest_owned(a: String, b: String) -> String`: return the longer one (the first on a tie). The other is dropped automatically.

<details><summary>Solution</summary>

```rust
pub fn longest_owned(a: String, b: String) -> String {
    if b.len() > a.len() { b } else { a }
}
```
`if` is an expression, so it can return whichever owned value wins; the loser is dropped at the end of the function.
</details>

### Exercise 4 — swap a pair (medium)

`swap_pair(pair: (String, i32)) -> (i32, String)`: take the tuple apart and rebuild it in the other order.

<details><summary>Solution</summary>

```rust
pub fn swap_pair(pair: (String, i32)) -> (i32, String) {
    let (text, number) = pair; // the String moves out; the i32 is copied
    (number, text)
}
```
</details>

### Exercise 5 — consume a vector (medium)

`concat_all(parts: Vec<String>) -> String`: join the strings with single spaces, consuming the vector.

<details><summary>Solution</summary>

```rust
pub fn concat_all(parts: Vec<String>) -> String {
    let mut out = String::new();
    for part in parts {            // by value: each String moves out of the vector
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&part);       // borrow `part` to copy its text into `out`
    }
    out
}
```
Idiomatic alternative once you know iterators: `parts.join(" ")`.
</details>

## Recap

- Stack: fixed-size, automatic. Heap: dynamic, needs a policy for freeing — Rust's policy is ownership.
- Three rules: one owner; ownership can move; the value is dropped when its owner goes out of scope.
- `let b = a;` **moves** non-`Copy` values; using `a` afterwards is error E0382.
- `.clone()` makes an explicit deep copy; `Copy` types (integers, bool, char, …) are copied implicitly.
- Function arguments move in, return values move out; borrowing (next lesson) avoids the shuffling.
- `drop` runs at the end of scope in reverse declaration order — RAII cleans up memory, files and locks deterministically.

## Go deeper

- [The Rust Book — 4.1 What Is Ownership?](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html) — the canonical explanation, with stack/heap diagrams.
- [Rust by Example — Ownership and moves](https://doc.rust-lang.org/rust-by-example/scope/move.html) — short runnable examples.
- [Rustlings — move semantics exercises](https://github.com/rust-lang/rustlings/tree/main/exercises/06_move_semantics) — small "fix the compiler error" drills.
- [Comprehensive Rust (Google) — Ownership](https://google.github.io/comprehensive-rust/memory-management/ownership.html) — a concise course page with speaker notes.
- [Rust error index — E0382](https://doc.rust-lang.org/error_codes/E0382.html) — every way to hit "use of moved value", and the fixes.
- [Rust for Python Programmers (Microsoft)](https://microsoft.github.io/RustTraining/python-book/) — a whole course mapping Python concepts onto Rust.

**Next:** [lesson 07 — References and borrowing](07_references_and_borrowing.md).
