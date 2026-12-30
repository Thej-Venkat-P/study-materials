# Smart pointers and interior mutability — heap boxes, shared owners and run-time borrowing

**09 · Rust › Intermediate · Lesson 06** · ~75 min · Level: Core · Prerequisites: [Lesson 06 — Ownership](../01-basics/06_ownership.md), [Lesson 07 — References and borrowing](../01-basics/07_references_and_borrowing.md), [Lesson 02 — Traits](02_traits.md), [Lesson 03 — Lifetimes](03_lifetimes.md) · updated: 2026-11-12

> **Run the example:** `cargo run -p examples --bin i06_smart_pointers_and_interior_mutability` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises smart_pointers_and_interior_mutability` · solutions in `code/solutions/src/smart_pointers_and_interior_mutability.rs` (`cargo test -p solutions`)

## What you'll learn

- Use **`Box<T>`** to put a value on the heap and to build **recursive types**.
- Explain what makes a type a **smart pointer**: the `Deref` and `Drop` traits.
- Share one value between several owners with **`Rc<T>`** and read its **reference count**.
- Change data behind a shared reference with **`Cell<T>`** and **`RefCell<T>`**, and explain why the borrow checker moves to run time.
- Combine them as **`Rc<RefCell<T>>`**, and break reference cycles with **`Weak<T>`**.
- Choose between `Box`, `Rc`, `Arc`, `Cell`, `RefCell` and `Mutex` for a given problem.

## Big picture

So far every value had **exactly one owner**, and the compiler checked all borrowing before the program ran. That covers most programs. Some designs genuinely need more: a tree whose nodes point back to their parent, a graph where several edges share a node, a value that must be changed while many readers hold a reference to it. Rust's answer is a small family of **smart pointers** in the standard library. Each is an ordinary struct that *wraps* a value, behaves like a pointer, and adds one capability.

Analogy: a plain value is a book you own. `Box` is a book kept in a warehouse (heap) with a ticket in your pocket. `Rc` is a library book with a *loan counter*: it goes back on the shelf when the last borrower returns it. `RefCell` is a reading room with a sign-in desk: anyone may read together, one person may write, and a clerk **checks the rule while you stand there** instead of at the door.

| Type | Owners | Mutation | Rules checked | Thread-safe? |
|---|---|---|---|---|
| `T` | one | with `mut` | compile time | n/a |
| `Box<T>` | one | with `mut` | compile time | if `T` is |
| `Rc<T>` | many | none (read only) | compile time | **no** |
| `Cell<T>` | one | through `&self`, `Copy` values (get/set) | none needed | no |
| `RefCell<T>` | one | through `&self`, any value | **run time** | no |
| `Arc<T>` | many | none | compile time | **yes** |
| `Mutex<T>` | one | through `&self` after `lock()` | run time (blocking) | yes |

The last two rows are previewed at the end of this lesson and taught in the concurrency lesson of the advanced section.

## 1. `Box<T>`: a value on the heap

The stack holds values whose size the compiler knows; the heap holds anything else, reached through a pointer. A **`Box<T>`** is the simplest owner of heap data: a pointer that owns one `T` and frees it when the box goes out of scope ([lesson 06](../01-basics/06_ownership.md), ownership).

```rust
let boxed = Box::new(41);
println!("*boxed + 1 = {}", *boxed + 1);
```

```text
== 1. Box: one value on the heap ==
  *boxed + 1 = 42
```

**What just happened:** `Box::new(41)` allocated space for an `i32` on the heap and stored 41 there. `*boxed` follows the pointer to the value (the **dereference** operator, as with `&`). Boxing a single integer is pointless, though; you reach for `Box` in three situations:

1. A **recursive type**, whose size would otherwise be infinite (below).
2. A value so large you want to **move cheaply**: moving a `Box` copies one pointer, not the contents.
3. A **trait object**, `Box<dyn Trait>` (lessons 02 and 04), when you need different concrete types behind one type.

A linked list shows the first case. Try the obvious definition:

```rust
enum List {
    Cons(i32, List),
    Nil,
}
```

```text
error[E0072]: recursive type `List` has infinite size
 --> i06_recursive.rs:1:1
  |
1 | enum List {
  | ^^^^^^^^^
2 |     Cons(i32, List),
  |               ---- recursive without indirection
  |
help: insert some indirection (e.g., a `Box`, `Rc`, or `&`) to break the cycle
  |
2 |     Cons(i32, Box<List>),
  |               ++++    +
```

**How to read it:** a `Cons` would contain an `i32` and a whole `List`, which contains a `Cons`, which contains a `List`... The compiler cannot compute a size. "Recursive without indirection" is the key phrase: put a **pointer** in the middle and the size becomes fixed (a pointer is always the same size). The `help:` writes the fix for you:

```rust
enum List {
    Cons(i32, Box<List>),
    Nil,
}

fn sum(list: &List) -> i32 {
    match list {
        Cons(value, rest) => value + sum(rest),   // `rest` is &Box<List>, auto-deref to &List
        Nil => 0,
    }
}
```

```text
  list = Cons(1, Cons(2, Cons(3, Nil)))
  sum  = 6
  size_of::<Box<List>>() = 8 bytes (always one pointer)
```

**What just happened:** each `Cons` cell now holds a number and an 8-byte pointer to the next cell, so every cell has a known size. `sum` recurses down the chain; `Nil` ends it. Python parallel: in Python every list element is *already* a pointer to a heap object, so you never notice. Rust makes the pointer visible, and you choose where to pay for it.

```mermaid
flowchart LR
    subgraph stack["Stack"]
        S["list: Cons(1, ptr)"]
    end
    subgraph heap["Heap"]
        H1["Cons(2, ptr)"]
        H2["Cons(3, ptr)"]
        H3["Nil"]
    end
    S --> H1
    H1 --> H2
    H2 --> H3
```

## 2. What makes a pointer "smart": `Deref` and `Drop`

Two traits turn an ordinary struct into a smart pointer.

- **`Deref`** says what `*x` (and `&x` coercion) gives you, so the wrapper can be used like the thing inside.
- **`Drop`** says what to do when the value is destroyed.

You can write both. Here is a minimal wrapper that derefs to its contents:

```rust
struct MyBox<T>(T);

impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}

fn shout(text: &str) -> String { text.to_uppercase() }

let name = MyBox(String::from("ferris"));
println!("shout(&name) = {}", shout(&name));
println!("name.len() = {}", name.len());
```

```text
== 2. Deref: smart pointers act like references ==
  shout(&name) = FERRIS
  name.len() = 6
```

**What just happened:** `shout` wants a `&str`, and we passed `&MyBox<String>`. The compiler applies **deref coercion**: `&MyBox<String>` becomes `&String` (our `Deref`), which becomes `&str` (`String` also implements `Deref`). Likewise `name.len()` finds `String::len` by dereferencing automatically. This is why you can hand a `&Box<T>`, `&Rc<T>` or `&String` to a function that takes `&T` or `&str`.

`Drop` runs cleanup code when an owner goes away, in reverse order of creation. You never call `drop` directly as a method; the compiler inserts it, and `std::mem::drop(x)` (usually written `drop(x)`) simply takes ownership early so that it happens now.

```rust
struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) { println!("  dropping {}", self.0); }
}

let _a = Noisy("a");
{
    let _b = Noisy("b");
    println!("  inner scope ends");
}
let c = Noisy("c");
drop(c);
println!("  main part continues");
```

```text
== 3. Drop: cleanup when the owner goes away ==
  inner scope ends
  dropping b
  dropping c
  main part continues
```

**What just happened:** `b` died at the closing brace of its scope, `c` died at the explicit `drop(c)`, and `a` is still alive. It is dropped when `main` returns: the very last line of the example's output is `dropping a`. This is **RAII** (resources are freed when their owner goes out of scope), the same guarantee that a file closes itself or a lock releases itself in Rust. The next-but-one lesson revisits it as a design pattern.

## 3. `Rc<T>`: shared ownership with a counter

Sometimes a value really has several owners and none is "the" owner: two list heads sharing a tail, several widgets reading one configuration. **`Rc<T>`** (reference counted) allows this. `Rc::clone(&x)` does **not** copy the value; it hands out another pointer and increments a counter. When the counter reaches zero, the value is dropped.

```rust
let shared = Rc::new(String::from("shared text"));
println!("after new:      strong = {}", Rc::strong_count(&shared));
let second = Rc::clone(&shared);
{
    let third = Rc::clone(&shared);
    println!("two more:       strong = {}", Rc::strong_count(&shared));
}
println!("inner scope over: strong = {}", Rc::strong_count(&shared));
drop(second);
println!("dropped second: strong = {}", Rc::strong_count(&shared));
```

```text
== 4. Rc: shared ownership with a counter ==
  after new:      strong = 1
  two more:       strong = 3 (third = shared text)
  inner scope over: strong = 2
  dropped second: strong = 1
```

**What just happened:** the counter went 1 → 3 (two clones) → 2 (`third` left its scope) → 1 (`second` dropped). The `String` itself was allocated once. Prefer writing `Rc::clone(&x)` over `x.clone()`: it tells the reader "cheap pointer copy", not "deep copy".

An `Rc` gives out only **shared** references. The reason is the borrowing rule from [lesson 07](../01-basics/07_references_and_borrowing.md): with several owners you cannot promise that nobody else is reading while you write.

```rust
let shared = Rc::new(vec![1, 2, 3]);
let other = Rc::clone(&shared);
shared.push(4);
```

```text
error[E0596]: cannot borrow data in an `Rc` as mutable
 --> i06_rcmut.rs:6:5
  |
6 |     shared.push(4);
  |     ^^^^^^ cannot borrow as mutable
  |
  = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Rc<Vec<i32>>`
```

**How to read it:** `Rc` implements `Deref` (read) but deliberately not `DerefMut` (write). To mutate shared data you need the next tool.

Also note that `Rc` is **single-threaded**: its counter is a plain integer, not atomic. The compiler enforces this:

```rust
let data = Rc::new(5);
let handle = thread::spawn(move || println!("{data}"));
```

```text
error[E0277]: `Rc<i32>` cannot be sent between threads safely
   --> i06_rcsend.rs:6:32
    |
  6 |     let handle = thread::spawn(move || println!("{data}"));
    |                  ------------- -------^^^^^^^^^^^^^^^^^^^
    |                  |             |
    |                  |             `Rc<i32>` cannot be sent between threads safely
    |                  |             within this `{closure@i06_rcsend.rs:6:32: 6:39}`
    |                  required by a bound introduced by this call
    |
    = help: within `{closure@i06_rcsend.rs:6:32: 6:39}`, the trait `Send` is not implemented for `Rc<i32>`
note: required because it's used within this closure
   --> i06_rcsend.rs:6:32
    |
  6 |     let handle = thread::spawn(move || println!("{data}"));
    |                                ^^^^^^^
note: required by a bound in `spawn`
   --> ~/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/functions.rs:128:8
```

**How to read it:** `Send` is a marker trait meaning "safe to move to another thread". `Rc` is not `Send`, so `thread::spawn` refuses it. The thread-safe sibling is `Arc` (section 8). The compiler turned a data race into a compile error.

## 4. Interior mutability: `Cell` and `RefCell`

Rust's rule is "shared XOR mutable", enforced at compile time. **Interior mutability** is a controlled escape hatch: a type that lets you change its contents through a **shared** reference (`&self`), because it enforces safety some other way. It is safe by construction: the type's own methods guarantee nobody can see a half-changed value.

**`Cell<T>`** is the simplest. It never hands out a reference to the inside; you only `get` a copy out and `set` a new value in, so no one can hold a stale reference. That works for `Copy` types.

```rust
let visits = Cell::new(0);
let log_visit = || visits.set(visits.get() + 1);   // captures only a shared &visits
log_visit();
log_visit();
log_visit();
println!("visits = {}", visits.get());
```

```text
== 5. Cell: change a Copy value through &self ==
  visits = 3
```

**What just happened:** `log_visit` is a plain `Fn` closure (it only captures `&visits`), yet it changed the count. That is only possible because `Cell::set` takes `&self`. A `Cell` holding something that is not `Copy`, such as a `String`, has no `get`:

```rust
let c = Cell::new(String::from("hi"));
let peek = c.get();
```

```text
error[E0599]: the method `get` exists for struct `Cell<String>`, but its trait bounds were not satisfied
   --> i06_cellstring.rs:5:18
    |
  5 |     let peek = c.get();
    |                  ^^^
    |
   ::: ~/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/string.rs:353:1
    |
353 | pub struct String {
    | ----------------- doesn't satisfy `String: Copy`
    |
    = note: the following trait bounds were not satisfied:
            `String: Copy`
```

**How to read it:** copying a `String` out would duplicate ownership of its heap buffer, so `get` requires `Copy`. For non-`Copy` data (`Vec`, `String`, your structs) use `RefCell` (or `Cell::take`/`replace`, which swap values rather than copy).

**`RefCell<T>`** lets you borrow the contents with `.borrow()` (a shared reference) and `.borrow_mut()` (a mutable one) through `&self`. The one-writer-or-many-readers rule still holds, but it is **counted at run time**: the `RefCell` keeps a tally of live borrows and breaks the rule by **panicking**, not by refusing to compile.

```rust
let cell = RefCell::new(vec![1, 2, 3]);
cell.borrow_mut().push(4);
{
    let a = cell.borrow();
    let b = cell.borrow();
    println!("two readers at once: {} and {}", a.len(), b.len());
}
println!("try_borrow_mut while free: {}", cell.try_borrow_mut().is_ok());
let reader = cell.borrow();
println!("try_borrow_mut with a reader alive: {}", cell.try_borrow_mut().is_ok());
```

```text
== 6. RefCell: borrow rules checked at run time ==
  two readers at once: 4 and 4
  try_borrow_mut while free: true
  try_borrow_mut with a reader alive: false
```

**What just happened:** `borrow_mut()` returned a temporary guard that ended at the semicolon. Two `borrow()` guards could coexist. While a read guard (`reader`) was alive, asking for a mutable borrow failed; `try_borrow_mut()` reports that as `Err` instead of panicking. The guards, `Ref` and `RefMut`, are RAII values: the borrow ends when the guard is dropped. The ordinary methods panic. Here is the real thing:

```rust
let cell = RefCell::new(vec![1, 2, 3]);
let first = cell.borrow();
println!("first item: {}", first[0]);
cell.borrow_mut().push(4); // a reader is still alive
println!("unreachable: {first:?}");
```

```text
first item: 1

thread 'main' (2851753) panicked at i06_borrowmut.rs:7:10:
RefCell already borrowed
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

**How to read it:** this program **compiled**. The mistake is the same one that E0502 catches at compile time for ordinary references; with `RefCell` it surfaces when the line runs (the number in parentheses is a thread id and varies). That is the trade: more flexibility, and in exchange the guarantee moves from "never happens" to "panics if you get it wrong". The fix is to drop the reader first (end its scope, or `drop(first)`) or keep guards short-lived.

```mermaid
flowchart TD
    A["Need to change data through &self"] --> B{"Is the value Copy and small"}
    B -->|"yes"| C["Cell: get and set, no borrows"]
    B -->|"no"| D["RefCell: borrow and borrow_mut"]
    D --> E["Rule checked at run time"]
    E --> F["Broken rule means panic, or Err from try_borrow_mut"]
```

## 5. `Rc<RefCell<T>>`: shared and mutable

Put the two together: `Rc` gives many owners, `RefCell` lets any of them change the contents.

```rust
let account = Rc::new(RefCell::new(100));
let owner_a = Rc::clone(&account);
let owner_b = Rc::clone(&account);
*owner_a.borrow_mut() += 50;
*owner_b.borrow_mut() -= 30;
println!("balance seen by everyone: {}", account.borrow());
```

```text
== 7. Rc<RefCell<T>>: shared and mutable ==
  balance seen by everyone: 120
```

**What just happened:** 100 + 50 - 30 = 120, visible through all three handles because they share one `RefCell`. Each `borrow_mut()` guard lived for one statement, so the checks never collided. This pattern is the Rust spelling of "an ordinary Python object that several variables refer to and mutate". Use it when you really need it (graphs, observers, shared caches in single-threaded code), but try plain ownership and `&mut` first: `Rc<RefCell<T>>` moves bugs from compile time to run time.

## 6. Reference cycles and `Weak<T>`

Reference counting has one famous weakness: if A holds an `Rc` to B and B holds an `Rc` to A, neither count ever reaches zero. The program is memory-safe, but the memory is **leaked**.

```rust
struct Ring { name: &'static str, next: RefCell<Option<Rc<Ring>>> }
// (with a Drop impl that prints "dropping Ring <name>")

let one = Rc::new(Ring { name: "one", next: RefCell::new(None) });
let two = Rc::new(Ring { name: "two", next: RefCell::new(Some(Rc::clone(&one))) });
*one.next.borrow_mut() = Some(Rc::clone(&two));   // one -> two -> one
println!("strong counts: one = {}, two = {}", Rc::strong_count(&one), Rc::strong_count(&two));
```

```text
== 9. a reference cycle leaks (no Weak involved) ==
  strong counts: one = 2, two = 2
  scope over: no 'dropping' line was printed, both Rings leaked
```

**What just happened:** each `Ring` is referenced by its variable *and* by the other ring, so both counts are 2. When the variables leave their scope the counts fall to 1, not 0, so `Drop` never runs. Python has the same cycle but cleans it with a separate cycle-detecting garbage collector; Rust has no collector, so you design cycles away.

The tool for that is **`Weak<T>`**: a pointer that does **not** keep the value alive. `Rc::downgrade(&rc)` makes one, and `weak.upgrade()` returns `Option<Rc<T>>`: `Some` if the value still lives, `None` if it was dropped. The classic use is a tree: parents **own** children (`Rc`), children **observe** their parent (`Weak`).

```rust
struct Node {
    name: &'static str,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}
// leaf starts without a parent; branch is created in an inner scope and adopts it
*leaf.parent.borrow_mut() = Rc::downgrade(&branch);
```

```text
== 8. Weak: a parent link that does not keep the parent alive ==
  leaf parent before: None
  leaf parent now:    Some("branch")
  branch: strong = 1, weak = 1
  leaf:   strong = 2, weak = 0
  branch has 1 child(ren)
  branch went out of scope; leaf parent: None
  leaf strong = 1
```

**What just happened:** `branch` has one strong owner (its variable) and one weak pointer (the leaf's `parent`). `leaf` has two strong owners (its own variable and `branch`'s children list). When `branch`'s scope ended, its strong count hit 0 and it was freed, even though a weak pointer to it remained; `upgrade()` then returned `None`, and `leaf`'s count fell back to 1. No cycle, no leak, and no dangling pointer: `Weak` cannot be used without checking.

```mermaid
flowchart TD
    B["branch (strong 1, weak 1)"]
    L["leaf (strong 2, weak 0)"]
    B -->|"Rc strong: owns"| L
    L -.->|"Weak: observes"| B
```

## 7. Choosing the right tool

```mermaid
flowchart TD
    Q["Who owns the value"] --> O1["One owner"]
    Q --> O2["Several owners"]
    O1 --> P1["Plain value or Box for heap, recursion or dyn"]
    O2 --> T{"Across threads"}
    T -->|"no"| R["Rc, with RefCell if mutation is needed"]
    T -->|"yes"| A["Arc, with Mutex if mutation is needed"]
    R --> W["Use Weak for back-pointers"]
    A --> W
```

## 8. A preview: `Arc` and `Mutex`

`Arc<T>` is `Rc<T>` with an **atomic** counter (safe to update from several threads, slightly slower). `Mutex<T>` is `RefCell<T>`'s thread-safe sibling: instead of panicking on a clash, `lock()` makes the second thread **wait** its turn. Together, `Arc<Mutex<T>>` is the multi-threaded `Rc<RefCell<T>>`.

```rust
let total = Arc::new(Mutex::new(0));
let mut handles = Vec::new();
for i in 1..=4 {
    let total = Arc::clone(&total);
    handles.push(thread::spawn(move || { *total.lock().unwrap() += i; }));
}
for h in handles { h.join().unwrap(); }
println!("sum of 1..=4 computed by 4 threads: {}", total.lock().unwrap());
```

```text
== 10. Arc + Mutex: the thread-safe versions (preview) ==
  sum of 1..=4 computed by 4 threads: 10
```

**What just happened:** every thread got its own `Arc` clone (moved into the closure, as in [lesson 04](04_closures.md)) and took the lock to add its number. Threads, `Send`/`Sync` and lock pitfalls are the subject of the concurrency lesson in the advanced section; here the point is only the family resemblance.

## From Python

In CPython **every object is already reference counted**, and every variable is a shared, mutable reference. Rust makes both properties explicit and optional.

```python
import sys, weakref

a = [1, 2]
b = a                             # two names, one list; no copy
b.append(3)
print(a, sys.getrefcount(a) - 1)  # [1, 2, 3] 2   (the extra 1 is the call's own argument)

class N:
    def __init__(self, n): self.n = n; self.other = None
    def __del__(self): print("freed", self.n)

x, y = N("x"), N("y")
x.other, y.other = y, x           # a cycle
del x, y
print("after del: nothing freed yet")
import gc; gc.collect()           # the cycle collector frees both: prints "freed x" then "freed y"

p = N("p"); w = weakref.ref(p)
print(w() is p); del p; print(w())   # True, then "freed p", then None
```

```rust
let a = Rc::new(RefCell::new(vec![1, 2]));
let b = Rc::clone(&a);               // explicit: two owners, one Vec
b.borrow_mut().push(3);
println!("{:?} {}", a.borrow(), Rc::strong_count(&a));   // [1, 2, 3] 2
```

| Idea | Python | Rust |
|---|---|---|
| Sharing | automatic: every assignment shares | explicit: `Rc::clone`, `Arc::clone` |
| Mutation of shared data | always allowed | needs `RefCell`/`Cell`/`Mutex` |
| Reference count | `sys.getrefcount` (plus a cycle collector) | `Rc::strong_count`, no collector |
| Cycles | collected by `gc` | leak unless you use `Weak` |
| Weak reference | `weakref.ref(obj)()` returns `None` when gone | `weak.upgrade()` returns `Option<Rc<T>>` |
| Destructor | `__del__` (timing not guaranteed in cycles) | `Drop`, exactly at scope end |
| Heap allocation | everything | opt in with `Box`/`Rc` |
| Thread safety | the GIL protects refcounts | `Rc` is not `Send`; use `Arc` |

The mental-model shift: in Python, sharing and mutation are the default and you add care when it hurts. In Rust, **unique ownership is the default**, and every step toward "shared" or "mutable through a shared handle" is a visible type (`Rc`, `RefCell`, `Arc`, `Mutex`) that tells the reader which guarantee you gave up and who checks it now.

## Visualize it

```mermaid
flowchart LR
    subgraph before["Plain references: checked before the program runs"]
        C1["Compiler: one writer or many readers"]
    end
    subgraph after["RefCell: checked while the program runs"]
        C2["Counter: live readers and writers"]
        C3["Break the rule: panic"]
        C2 --> C3
    end
    before -->|"need more flexibility"| after
```

**Reading the diagram:** both sides enforce the same rule: many readers or one writer. The left side refuses to compile if you break it; the right side lets the program build and **panics** at the moment of the violation. `RefCell` is therefore not a way around the rule, only a way to *postpone the check* when the compiler cannot prove your code is safe (but you can).

## Common mistakes

- **Reaching for `Rc<RefCell<T>>` by default.** It feels like Python, but it trades compile-time errors for run-time panics. Try ownership, `&`/`&mut` and restructuring first.
- **Holding a `borrow()` guard while calling `borrow_mut()` (`BorrowMutError` panic).** The guard lives to the end of its scope, not its last use. Keep guards in a small block, or copy the value out first.
- **Two `borrow_mut()` guards on the same cell alive together.** `let x = a.borrow_mut(); let y = a.borrow_mut();` panics, and so does a function that locks the same cell its caller already holds. Keep guards short and never pass a live guard into code that may touch the cell again.
- **Creating a cycle with `Rc`.** Parent-to-child as `Rc`, child-to-parent as `Weak`. A leak is not a memory-safety bug, which is why the compiler cannot stop it.
- **Calling `x.clone()` on an `Rc` and thinking it copies the data.** It only bumps the counter. Write `Rc::clone(&x)` to make that clear, and use `(*x).clone()` or `x.as_ref().clone()` when you really want a deep copy.
- **Using `Rc` across threads.** The compiler refuses (E0277, `Send`). Use `Arc`, and `Mutex` for mutation.
- **Boxing everything.** `Box<i32>` costs an allocation and an indirection for nothing. Box for recursion, large moves and trait objects.
- **Trying `Cell<String>::get`.** `get` needs `Copy`. Use `RefCell`, or `Cell::take`/`replace`.
- **Forgetting that `Weak::upgrade` can return `None`.** Handle both cases; do not `unwrap` unless a dead parent is truly impossible.

## Interview corner

**Q1. What is a smart pointer in Rust? Name some.**

<details><summary>Answer</summary>

A struct that owns data behind a pointer and implements `Deref` (so it acts like a reference) and usually `Drop` (cleanup). Examples: `Box<T>`, `Rc<T>`, `Arc<T>`, `Ref<T>` and `RefMut<T>` (from `RefCell`), `MutexGuard<T>`, `String` and `Vec<T>` (which own heap buffers).
</details>

**Q2. When do you need `Box<T>`?**

<details><summary>Answer</summary>

For recursive types (the compiler needs a finite size), to store a trait object (`Box<dyn Trait>`), to move a large value without copying it, and when a value must live on the heap with a single owner. The box frees the value when it goes out of scope.
</details>

**Q3. Explain `Rc` versus `Arc`.**

<details><summary>Answer</summary>

Both give shared ownership with a reference count and free the value when the last owner goes. `Rc` uses a non-atomic counter and is single-threaded (not `Send`). `Arc` uses atomic operations, so it can be shared between threads, at a small cost. Neither allows mutation of the contents by itself.
</details>

**Q4. What is interior mutability, and how do `Cell` and `RefCell` differ?**

<details><summary>Answer</summary>

Changing a value through a shared reference (`&self`). `Cell<T>` moves whole values in and out (`get` needs `Copy`, `set`, `replace`, `take`) and never hands out references, so it needs no checks. `RefCell<T>` hands out `Ref`/`RefMut` guards and tracks them at run time: breaking "many readers or one writer" panics (or returns `Err` from `try_borrow*`). Both are single-threaded; the thread-safe counterparts are `Mutex` and `RwLock` (and atomics).
</details>

**Q5. How can Rust leak memory if it is memory safe? How do you avoid it?**

<details><summary>Answer</summary>

Leaking is not undefined behaviour, so safe code may do it. The usual way is an `Rc` cycle (A owns B, B owns A): the counts never reach zero. Avoid it with `Weak<T>` for back-pointers (a child's link to its parent) and by keeping ownership acyclic.
</details>

**Q6. What does `Rc::downgrade` / `upgrade` do?**

<details><summary>Answer</summary>

`downgrade` creates a `Weak<T>` and increments the *weak* count, not the strong count, so it does not keep the value alive. `upgrade` returns `Option<Rc<T>>`: `Some` (and a new strong reference) if the value is still alive, `None` if all strong owners are gone.
</details>

**Q7. Why is `RefCell` not a violation of Rust's borrowing rules?**

<details><summary>Answer</summary>

The rules still hold; only *when* they are checked changes. `RefCell` counts active borrows and panics on a violation, so no two conflicting references to the same data ever coexist. The cost is a small run-time check and a possible panic instead of a compile error.
</details>

## Exercises

Open `09-rust/code/exercises/src/smart_pointers_and_interior_mutability.rs`, replace each `todo!()`, then run `cargo test -p exercises smart_pointers_and_interior_mutability` (from `09-rust/code`) until all six tests pass (exercise 4 has two tests, exercise 5 two functions).

### Exercise 1 — sum a boxed list (easy)

`list_sum(list: &List) -> i32` adds up every value in a `Box`-linked list. `list_from` builds a list for you.

<details><summary>Solution</summary>

```rust
pub fn list_sum(list: &List) -> i32 {
    match list {
        List::Cons(value, rest) => value + list_sum(rest),
        List::Nil => 0,
    }
}
```

`rest` is a `&Box<List>`; deref coercion turns it into `&List` for the recursive call.
</details>

### Exercise 2 — watch the count (easy)

`rc_counts() -> (usize, usize, usize)`: create an `Rc`, then clone it twice, then drop one clone, and return the strong count at the three moments.

<details><summary>Solution</summary>

```rust
pub fn rc_counts() -> (usize, usize, usize) {
    let a = Rc::new(String::from("shared"));
    let first = Rc::strong_count(&a);
    let b = Rc::clone(&a);
    let c = Rc::clone(&a);
    let second = Rc::strong_count(&a);
    drop(b);
    let third = Rc::strong_count(&a);
    drop(c);
    (first, second, third)
}
```

The result is `(1, 3, 2)`. The second `drop(c)` is only there so that both clones are used.
</details>

### Exercise 3 — a counter behind `&self` (medium)

Implement `Visits::visit(&self) -> u32` so it increments and returns the total, using the `Cell` field. The signature says `&self`, so `mut` is not available.

<details><summary>Solution</summary>

```rust
pub fn visit(&self) -> u32 {
    self.count.set(self.count.get() + 1);
    self.count.get()
}
```

`Cell<u32>` is `Copy`-friendly: read a copy, write the new value.
</details>

### Exercise 4 — transfer between shared accounts (medium)

`transfer(from, to, amount) -> Result<(), String>` moves money between two `Rc<RefCell<i64>>` balances, returning `Err` (and changing nothing) if funds are insufficient. A transfer from an account to itself must not panic.

<details><summary>Solution</summary>

```rust
pub fn transfer(
    from: &Rc<RefCell<i64>>,
    to: &Rc<RefCell<i64>>,
    amount: i64,
) -> Result<(), String> {
    if *from.borrow() < amount {
        return Err(format!("insufficient funds: have {}, need {amount}", from.borrow()));
    }
    // Subtract and add in separate statements so the two borrows never overlap
    // (this also makes a transfer from an account to itself safe).
    *from.borrow_mut() -= amount;
    *to.borrow_mut() += amount;
    Ok(())
}
```

If the code held `from.borrow_mut()` in a variable while taking `to.borrow_mut()`, the self-transfer test would panic with `already borrowed`. Short-lived guards are the cure.
</details>

### Exercise 5 — a tree with weak parents (hard)

Implement `add_child(parent, value) -> Rc<Node>` (create the child, push it onto the parent's `children`, and set the child's `parent` to a `Weak`), and `depth(node) -> usize`, the number of ancestors above a node.

<details><summary>Solution</summary>

```rust
pub fn add_child(parent: &Rc<Node>, value: i32) -> Rc<Node> {
    let child = new_node(value);
    parent.children.borrow_mut().push(Rc::clone(&child));
    *child.parent.borrow_mut() = Rc::downgrade(parent);
    child
}

pub fn depth(node: &Rc<Node>) -> usize {
    match node.parent.borrow().upgrade() {
        Some(parent) => 1 + depth(&parent),
        None => 0,
    }
}
```

The test checks that the root's strong count stays 1: the child's `Weak` link does not count as ownership.
</details>

## Recap

- `Box<T>` is single ownership on the heap: use it for recursive types, big moves and trait objects.
- A smart pointer is a struct with `Deref` (acts like a reference) and `Drop` (cleans up at scope end).
- `Rc<T>` shares ownership with a counter; `Rc::clone` copies the pointer, never the data. It is read-only and not thread-safe.
- `Cell<T>` (copy in/out) and `RefCell<T>` (guards) change data through `&self`; `RefCell` checks borrowing at run time and panics on a violation.
- `Rc<RefCell<T>>` means shared and mutable, with the checks moved to run time: use sparingly.
- `Rc` cycles leak; use `Weak<T>` for back-pointers and call `upgrade()`, which returns an `Option`.
- Across threads the pair becomes `Arc<Mutex<T>>`.

## Go deeper

- [The Rust Book, chapter 15: Smart Pointers](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html) — the official walkthrough of `Box`, `Deref`, `Drop`, `Rc` and `RefCell`.
- [The Rust Book: Reference Cycles Can Leak Memory](https://doc.rust-lang.org/book/ch15-06-reference-cycles.html) — the tree-with-`Weak` example in more detail.
- [std::rc module documentation](https://doc.rust-lang.org/std/rc/index.html) — `Rc`, `Weak`, and the rules for cloning and counts.
- [std::cell module documentation](https://doc.rust-lang.org/std/cell/index.html) — when to use `Cell`, `RefCell` and `OnceCell`, with the exact safety argument.
- [Rust by Example: Rc](https://doc.rust-lang.org/rust-by-example/std/rc.html) — a short runnable example of counts going up and down.
- [The Rust Book, chapter 16.3: Shared-State Concurrency](https://doc.rust-lang.org/book/ch16-03-shared-state.html) — `Arc<Mutex<T>>`, the thread-safe counterpart previewed here.
- [Too Many Linked Lists](https://rust-unofficial.github.io/too-many-lists/) — a free book that builds lists with `Box`, `Rc` and `unsafe`, and teaches why ownership makes them hard.

**Next:** [lesson 07 — Testing, docs and tooling](07_testing_docs_and_tooling.md).
