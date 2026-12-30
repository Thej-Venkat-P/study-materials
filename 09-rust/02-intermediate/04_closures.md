# Closures — small functions that remember their surroundings

**09 · Rust › Intermediate · Lesson 04** · ~75 min · Level: Core · Prerequisites: [Lesson 02 — Traits](02_traits.md), [Lesson 03 — Lifetimes](03_lifetimes.md), [Lesson 07 — References and borrowing](../01-basics/07_references_and_borrowing.md) · updated: 2026-11-12

> **Run the example:** `cargo run -p examples --bin i04_closures` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises closures` · solutions in `code/solutions/src/closures.rs` (`cargo test -p solutions`)

## What you'll learn

- Write **closures** (`|x| x + 1`) and pass them to functions.
- Explain the three **capture modes**: shared borrow, mutable borrow, and `move`.
- Choose between the traits **`Fn`**, **`FnMut`** and **`FnOnce`**, and say how the compiler decides.
- **Return** closures with `impl Fn` and `Box<dyn Fn>`.
- Read the errors **E0502**, **E0382**, **E0507**, **E0373** and the "no two closures have the same type" error.
- Translate Python lambdas and closures, including the late-binding surprise.

## Big picture

A **closure** is an anonymous function that can use variables from the place where it was written. Plain functions (`fn`) cannot see the variables around them; closures can. Think of a closure as a **sticky note with an instruction that also carries a few of your belongings**: "add `offset` to the number" — and the note remembers which `offset`.

Closures are everywhere in Rust: sorting by a key, `Option::map`, iterator chains (next lesson), thread bodies, callbacks. In Python you already use `lambda` and nested functions this way; Rust adds one thing, driven by ownership: *how* the closure holds what it captures — by borrowing, by mutable borrowing, or by taking ownership.

| | `fn` item | closure |
|---|---|---|
| Name | named | anonymous (can be stored in a variable) |
| Sees outer variables | no | yes (captures them) |
| Types of parameters | must be written | usually inferred |
| Type | a function | its own unique, unnameable type |
| Speed | direct call | direct call too: usually inlined |

## 1. Closure syntax

```rust
let add = |a, b| a + b;                        // types inferred from the first call
let add_typed = |a: i32, b: i32| -> i32 { a + b };
let square = |x: i32| x * x;
println!("{}", add(2, 3));
println!("{}", apply(|x| x + 100, 1));        // passed straight to a function
```

```text
== 1. closure syntax ==
  add(2, 3) = 5
  add_typed(4, 5) = 9
  square(7) = 49
  as an argument: apply(|x| x + 100, 1) = 101
```

**What just happened:** the parameters go between vertical bars `|…|`, followed by the body. A single expression needs no braces; a block (with `{ }`) is allowed when you need statements, and the return type (`-> i32`) is optional. Unlike a `fn`, a closure's parameter and return types are **inferred** from how it is used — the first call to `add` fixes `a` and `b` to `i32`; a second call with a different type would be an error. `apply` is an ordinary function taking `F: Fn(i32) -> i32`, which section 5 explains.

## 2. Capturing: borrow, mutable borrow, move

What makes a closure a closure is that it **captures** variables from its environment. The compiler picks the *least demanding* way that still works, looking at what the body does with each variable:

```rust
let name = String::from("Ada");
let greet = || println!("hello, {name}");   // only reads `name`: shared borrow
greet();
greet();
println!("{name}");                         // still ours
```

```text
== 2. capture by shared reference ==
  hello, Ada
  hello, Ada
  `name` is still ours: Ada
```

If the body *changes* a captured variable, the closure holds a **mutable borrow**, so the closure variable itself must be declared `mut` (calling it changes its inner state):

```rust
let mut count = 0;
let mut inc = || count += 1;      // mutable borrow of `count`
inc();
inc();
call_twice(&mut inc);             // lend the closure out mutably
println!("{count}");
```

```text
== 3. capture by mutable reference ==
  count after four calls = 4
```

**What just happened:** `inc` borrowed `count` mutably; the two direct calls and the two calls inside `call_twice` bumped it to 4. The borrowing rules from [lesson 07](../01-basics/07_references_and_borrowing.md) apply to the closure's captures like to any other borrow. So while `inc` is still going to be used, you cannot touch `count` yourself:

```rust
let mut count = 0;
let mut inc = || count += 1;
println!("count = {count}");
inc();
```

```text
error[E0502]: cannot borrow `count` as immutable because it is also borrowed as mutable
 --> i04_e0502.rs:4:24
  |
3 |     let mut inc = || count += 1;
  |                   -- ----- first borrow occurs due to use of `count` in closure
  |                   |
  |                   mutable borrow occurs here
4 |     println!("count = {count}");
  |                        ^^^^^ immutable borrow occurs here
5 |     inc();
  |     --- mutable borrow later used here
```

**How to read it:** the closure *is* the mutable borrow: the first label says "first borrow occurs due to use of `count` in closure", and the last label shows the later call that keeps it alive. Move the `println!` after the last call of `inc` and it compiles (the "last use" rule, lesson 07).

The third mode is **`move`**: put the keyword in front of the bars and the closure takes **ownership** of everything it uses.

```rust
let text = String::from("moved in");
let consume = move || text.len();
println!("{}, {}", consume(), consume());

let n = 10;
let uses_n = move || n * 2;          // i32 is Copy: the closure gets its own copy
println!("{} / {}", n, uses_n());
```

```text
== 4. capture by move ==
  consume() = 8, again = 8
  n is still usable after a move closure: 10 / 20
```

**What just happened:** `text` now belongs to the closure; `consume` can still be called twice because the *body* only reads it. A `Copy` value like `n` is copied in, so the original is still usable. A `String` is not: using `text` after the `move` is E0382 from [lesson 06](../01-basics/06_ownership.md), with the closure as the new owner:

```text
error[E0382]: borrow of moved value: `s`
 --> i04_moved.rs:5:16
  |
2 |     let s = String::from("hello");
  |         - move occurs because `s` has type `String`, which does not implement the `Copy` trait
3 |     let show = move || println!("{s}");
  |                -------            - variable moved due to use in closure
  |                |
  |                value moved into closure here
4 |     show();
5 |     println!("{s}");
  |                ^ value borrowed here after move
```

When do you need `move`? Whenever the closure must **outlive** the variables it uses: returned from a function (section 6) or sent to another thread (section 8).

```mermaid
flowchart TD
    Q["What does the closure body do with a captured variable?"]
    R["Only reads it"]
    W["Changes it"]
    M["Moves it out, for example returns it or drops it"]
    RR["Captured by shared borrow"]
    WW["Captured by mutable borrow"]
    MM["Captured by value"]
    F["Closure is Fn, FnMut and FnOnce"]
    FM["Closure is FnMut and FnOnce"]
    FO["Closure is FnOnce only"]
    Q --> R --> RR --> F
    Q --> W --> WW --> FM
    Q --> M --> MM --> FO
```

## 3. `Fn`, `FnMut` and `FnOnce`

Every closure implements one or more of three traits, depending on **what its body does** to what it captured (not on whether you wrote `move`):

| Trait | Body... | Can be called | Notes |
|---|---|---|---|
| `Fn` | only reads captures | any number of times, even at once (`&self`) | the most general to *call*, the most restrictive to *be* |
| `FnMut` | modifies captures | any number of times, one at a time (`&mut self`) | needs `mut` binding |
| `FnOnce` | moves a capture out (consumes it) | **once** (`self`) | every closure is at least `FnOnce` |

They are nested: every `Fn` is also `FnMut`, and every `FnMut` is also `FnOnce`. A function declares the **weakest** trait it needs, so it accepts the most closures:

```rust
fn apply<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 { f(x) }
fn call_twice<F: FnMut()>(mut f: F) { f(); f(); }
fn run_once<F: FnOnce() -> String>(f: F) -> String { f() }

let owned = String::from("handed over");
let give_away = move || owned;           // returns the captured String
println!("{}", run_once(give_away));

let mut log = Vec::new();
let mut push_log = |s: &str| log.push(s.to_string());
push_log("a");
push_log("b");
println!("{log:?}");
```

```text
== 5. Fn, FnMut, FnOnce ==
  run_once -> handed over
  log = ["a", "b"]
```

**What just happened:** `give_away` hands its `String` to the caller, so it can run only once: it is `FnOnce`. `push_log` mutates `log` and is `FnMut`. Rule of thumb for writing your own APIs: **ask for `FnOnce` if you call it once, `FnMut` if you call it repeatedly, `Fn` if you also need to call it from several places at once** (for example from many threads). Plain functions (`fn`) implement all three.

What if the types disagree? Calling a once-only closure twice:

```rust
let s = String::from("hello");
let give = move || s;
let a = give();
let b = give();
```

```text
error[E0382]: use of moved value: `give`
 --> i04_once.rs:5:13
  |
4 |     let a = give();
  |             ------ `give` moved due to this call
5 |     let b = give();
  |             ^^^^ value used here after move
  |
note: closure cannot be invoked more than once because it moves the variable `s` out of its environment
 --> i04_once.rs:3:24
  |
3 |     let give = move || s;
  |                        ^
note: this value implements `FnOnce`, which causes it to be moved when called
 --> i04_once.rs:4:13
  |
4 |     let a = give();
  |             ^^^^
```

And passing such a closure to a function that wants `Fn`:

```rust
fn call_twice<F: Fn()>(f: F) { f(); f(); }
call_twice(move || drop(s));
```

```text
error[E0507]: cannot move out of `s`, a captured variable in an `Fn` closure
 --> i04_notfn.rs:8:29
  |
7 |     let s = String::from("hello");
  |         -   --------------------- move occurs because `s` has type `String`, which does not implement the `Copy` trait
8 |     call_twice(move || drop(s));
  |                -------      ^ `s` is moved here
  |                |
  |                captured by this `Fn` closure
  |
help: `Fn` and `FnMut` closures require captured values to be able to be consumed multiple times, but `FnOnce` closures may consume them only once
 --> i04_notfn.rs:1:18
  |
1 | fn call_twice<F: Fn()>(f: F) {
  |                  ^^^^
```

**How to read them:** both say the same thing from two sides. The body *consumes* `s`, so the closure is only `FnOnce`; a caller that wants to call it repeatedly (the `Fn` bound, or calling twice) cannot have that. Either loosen the bound to `FnOnce`, or change the closure so it does not consume its capture (clone, or borrow).

## 4. Returning closures

A closure's type has no name, so you cannot write it in a signature. Two ways out:

```rust
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n                 // `move`: n must live inside the closure
}

fn make_counter() -> impl FnMut() -> u32 {
    let mut count = 0;
    move || {
        count += 1;
        count
    }
}
```

```text
== 6. returning closures ==
  add5(1) = 6, add10(1) = 11
  counters: 1 2 3 | other: 1
```

**What just happened:** `impl Fn(i32) -> i32` means "some closure type that implements `Fn`"; the caller can call it but does not know what it is ([lesson 02](02_traits.md), `impl Trait` in return position). `move` is required: without it the closure would borrow `n`, a local that dies when `make_adder` returns (the dangling-reference problem from [lesson 03](03_lifetimes.md)). Each call of `make_counter` creates a closure with its **own private `count`**, which is why the second counter starts again at 1.

`impl Fn` allows only **one** concrete closure type. If different branches return different closures, even two textually similar ones, you get an error:

```rust
fn pick(factor: i32, double: bool) -> impl Fn(i32) -> i32 {
    if double { move |x| x * factor } else { move |x| x + factor }
}
```

```text
error[E0308]: `if` and `else` have incompatible types
 --> i04_two.rs:5:9
  |
2 | /     if double {
3 | |         move |x| x * factor
  | |         -------------------
  | |         |
  | |         the expected closure
  | |         expected because of this
4 | |     } else {
5 | |         move |x| x + factor
  | |         ^^^^^^^^^^^^^^^^^^^ expected closure, found a different closure
6 | |     }
  | |_____- `if` and `else` have incompatible types
  |
  = note: expected closure `{closure@i04_two.rs:3:9: 3:17}`
             found closure `{closure@i04_two.rs:5:9: 5:17}`
  = note: no two closures, even if identical, have the same type
  = help: consider boxing your closure and/or using it as a trait object
```

**How to read it:** every closure expression creates its own type. The fix, in `help:`, is a **boxed trait object**: `Box<dyn Fn(i32) -> i32>` — one type that can hold any such closure on the heap, at the price of a pointer indirection (trait objects, lesson 02). It is also how you store *different* closures in one collection:

```rust
type Op = Box<dyn Fn(i32) -> i32>;
let ops: Vec<(&str, Op)> = vec![
    ("double", Box::new(|x| x * 2)),
    ("negate", Box::new(|x| -x)),
    ("add 7", Box::new(|x| x + 7)),
];
for (label, op) in &ops {
    println!("{label}(6) = {}", op(6));
}
```

```text
  double(6) = 12
  negate(6) = -6
  add 7(6) = 13
```

(The `type Op = …` alias just gives a long type a short name.) Use `impl Fn` by default and `Box<dyn Fn>` when the closure type must vary at run time.

## 5. Closures in the standard library (a preview)

The standard library is full of methods that take closures. These preview iterators, which are the next lesson:

```rust
people.sort_by_key(|p| p.age);
let names: Vec<&str> = people.iter().map(|p| p.name).collect();
let fallback = lookup("zz").unwrap_or_else(|| String::from("computed only when needed"));
nums.retain(|n| n % 2 == 0);
```

```text
== 7. closures in the standard library ==
  sorted by age: ["Bo", "Al", "Cleo"]
  unwrap_or_else: computed only when needed
  retain evens: [2, 4, 6]
```

**What just happened:** `sort_by_key` calls the closure for each element to get a sort key; `map(|p| p.name)` turns each person into a name; `unwrap_or_else` runs its closure **only if** the `Option` is `None` (so the expensive default isn't built needlessly); `retain` keeps the elements for which the closure returns `true`.

## 6. Closures are zero-cost

A closure is not a heap object with a function pointer, like a Python function. The compiler turns it into an anonymous **struct holding the captured values**, with a method that is the body:

```rust
let nothing = || 1;
let with_i32 = move || one_i32;                   // captures an i32
let with_string = move || one_str.len();          // captures a String
println!("{}", size_of_val(&nothing));
println!("{}", size_of_val(&with_i32));
println!("{}", size_of_val(&with_string));
```

```text
== 8. closures are plain structs: zero cost ==
  size of a closure capturing nothing:    0
  size of a closure capturing an i32:     4
  size of a closure capturing a String:   24
```

**What just happened:** a closure that captures nothing takes **0 bytes**; one capturing an `i32` is 4 bytes; one capturing a `String` is 24 bytes (the `String`'s pointer, capacity and length). Because each closure has its own type, a generic function `F: Fn(i32) -> i32` is monomorphised ([lesson 01](01_generics.md)) per closure, and the call is usually inlined to nothing. Only `Box<dyn Fn>` adds a pointer hop.

## 7. `move` and threads (a preview)

A new thread may keep running after the function that started it returns, so it cannot borrow that function's locals. The compiler enforces this with `thread::spawn(...)`:

```rust
let v = vec![1, 2, 3];
let handle = thread::spawn(|| {
    println!("{v:?}");
});
handle.join().unwrap();
```

```text
error[E0373]: closure may outlive the current function, but it borrows `v`, which is owned by the current function
 --> i04_thread.rs:5:32
  |
5 |     let handle = thread::spawn(|| {
  |                                ^^ may outlive borrowed value `v`
6 |         println!("{v:?}");
  |                    - `v` is borrowed here
  |
note: function requires argument type to outlive `'static`
 --> i04_thread.rs:5:18
  |
5 |     let handle = thread::spawn(|| {
  |  __________________^
6 | |         println!("{v:?}");
7 | |     });
  | |______^
  |
help: to force the closure to take ownership of `v` (and any other referenced variables), use the `move` keyword
  |
5 |     let handle = thread::spawn(move || {
  |                                ++++
```

**How to read it:** `thread::spawn` requires its closure to be `'static` ([lesson 03](03_lifetimes.md): it holds no short-lived borrows), and the closure borrows `v`. The `help:` gives the one-word fix, and the working version of the example moves a `String` into the thread:

```rust
let words = String::from("one two three");
let handle = thread::spawn(move || words.split(' ').count());
println!("{}", handle.join().unwrap());
```

```text
== 9. move into a thread (preview) ==
  the thread returned 3
```

Threads, channels and `Arc` are the subject of an advanced lesson; the takeaway for now is: **`move` hands the closure ownership so it can go where the borrowed variables cannot follow.**

## From Python

Python's `lambda` is a single-expression anonymous function; `def` inside `def` gives full closures. Both capture by **variable**, not by value, and the capture is shared and mutable (with `nonlocal` for rebinding).

```python
fns = []
for i in range(3):
    fns.append(lambda x: x + i)         # captures the VARIABLE i, not its current value
print([f(10) for f in fns])             # [12, 12, 12]  — all see the final i == 2

fixed = []
for i in range(3):
    fixed.append(lambda x, i=i: x + i)  # default argument freezes the current value
print([f(10) for f in fixed])           # [10, 11, 12]

def make_counter():
    count = 0
    def counter():
        nonlocal count                  # needed to REBIND an outer variable
        count += 1
        return count
    return counter
c = make_counter()
print(c(), c(), c())                    # 1 2 3
```

```rust
let mut fns: Vec<Box<dyn Fn(i32) -> i32>> = Vec::new();
for i in 0..3 {
    fns.push(Box::new(move |x| x + i));   // each closure gets its OWN copy of i
}
// fns[0](10) == 10, fns[1](10) == 11, fns[2](10) == 12
```

| Idea | Python | Rust |
|---|---|---|
| Syntax | `lambda x: x + 1` (one expression) / nested `def` | `|x| x + 1`, or `|x| { ...statements... }` |
| What is captured | variables (by reference to a cell) | per variable: `&`, `&mut`, or by value — chosen by the compiler, forced by `move` |
| Loop-variable surprise ("late binding") | yes: `[12, 12, 12]` | no: `move` copies each `i` (the borrow checker would reject the other version) |
| Mutating captured state | `nonlocal` | `let mut` variable and `FnMut` |
| Returning a closure | just return it | `impl Fn…` (or `Box<dyn Fn…>`), with `move` |
| Calling twice | always fine | depends: `Fn`/`FnMut` yes, `FnOnce` once |
| Cost | heap object, call overhead | plain struct, usually inlined |
| Statements inside | not in a `lambda` | any block |

The mental-model shift: a Python closure always shares the outer variable, and it lives as long as anything references the closure. A Rust closure **decides at compile time how it holds each variable**, and the borrow checker enforces the consequences — which is why the late-binding trap does not exist (the loop-variable version is either a `move` copy, or a compile error). The traits `Fn`, `FnMut`, `FnOnce` make "may I call this again, and may it run concurrently?" part of the type.

## Visualize it

```mermaid
flowchart TD
    subgraph hierarchy["Closure traits: each is a subset of the next"]
        direction TB
        A["Fn: reads captures"] --> B["FnMut: may change captures"] --> C["FnOnce: may consume captures"]
    end
    subgraph accept["What a parameter bound accepts"]
        P1["F: Fn accepts only Fn"]
        P2["F: FnMut accepts Fn and FnMut"]
        P3["F: FnOnce accepts all closures"]
    end
    hierarchy --> accept
```

**Reading the diagram:** read the upper box from top to bottom as "everything that is `Fn` is also `FnMut` is also `FnOnce`". The lower box flips it around for *parameters*: the weaker the bound you demand (`FnOnce`), the more closures a caller may pass. That is why library code asks for the weakest trait it can: `Option::map` wants `FnOnce`, `sort_by_key` wants `FnMut`, and `thread::spawn` wants `FnOnce + Send + 'static`.

## Common mistakes

- **Reading a captured variable while a mutable-capturing closure is still alive (E0502).** The closure holds the borrow until its last call. Call the closure first, or print after.
- **Using a variable after a `move` closure took it (E0382).** Clone it before the closure, or only move what you need (`let n = name.clone(); move || …`), or avoid `move` if the closure doesn't need to outlive.
- **Forgetting `mut` on a closure that mutates its captures.** `let inc = || count += 1; inc();` fails: "cannot borrow `inc` as mutable". Write `let mut inc`.
- **Demanding `Fn` when `FnMut` or `FnOnce` would do.** A bound that is too strict rejects closures that mutate or consume captures (E0507). Use the weakest trait you need.
- **Returning a closure without `move`.** It would borrow locals of the function that has already returned. Add `move`.
- **Returning two different closures from `-> impl Fn`.** One function, one concrete type. Use `Box<dyn Fn…>`.
- **Spawning a thread with a borrowing closure (E0373).** `thread::spawn` needs `move`.
- **Believing `move` makes a closure `FnOnce`.** The trait depends on what the body *does*; `move` only changes how it captures. A `move` closure that merely reads is still `Fn`.
- **Cloning inside a hot closure to silence the borrow checker.** It compiles but allocates on every call; restructure so the closure borrows.

## Interview corner

**Q1. What is a closure in Rust, and what makes it different from a function?**

<details><summary>Answer</summary>

An anonymous function that can capture variables from its enclosing scope. Each closure is compiled into a unique struct holding its captures and implementing some of `Fn`, `FnMut`, `FnOnce`. A `fn` item has a name, a fixed type and captures nothing (though a non-capturing closure can be coerced to a function pointer).
</details>

**Q2. Explain `Fn`, `FnMut` and `FnOnce`.**

<details><summary>Answer</summary>

They describe how the closure body uses its captured state: `Fn` only reads (callable through `&self`, many times, even concurrently); `FnMut` mutates (through `&mut self`); `FnOnce` consumes a captured value (through `self`, so only once). `Fn` is a subtrait of `FnMut`, which is a subtrait of `FnOnce`. A function should accept the weakest trait it needs.
</details>

**Q3. What does the `move` keyword do? Does it make a closure `FnOnce`?**

<details><summary>Answer</summary>

It forces the closure to capture by value (taking ownership, or copying `Copy` values) instead of by reference. It does not change which `Fn*` traits the closure implements — that depends on the body. It is needed when the closure must outlive its creator: returned closures and thread bodies.
</details>

**Q4. How do you return a closure from a function?**

<details><summary>Answer</summary>

With `impl Fn(A) -> B` (static dispatch; one concrete closure type; usually with `move`), or `Box<dyn Fn(A) -> B>` when different closures may be returned or stored together (dynamic dispatch, heap allocation).
</details>

**Q5. Why does `thread::spawn(|| println!("{v:?}"))` fail, and how do you fix it?**

<details><summary>Answer</summary>

The closure borrows `v`, but the spawned thread may outlive the function, and `spawn` requires the closure to be `'static`. E0373. Add `move` so the closure owns `v` (clone it first if you still need it in the parent).
</details>

**Q6. How does Python's late-binding closure problem show up in Rust?**

<details><summary>Answer</summary>

It does not, in the same form. Python closures capture the variable (the cell), so all lambdas created in a loop see its final value. A Rust closure captures per variable by borrow or by value; a closure made in a loop that borrowed the loop variable would not compile (the variable dies each iteration), and a `move` closure gets its own copy of the current value.
</details>

**Q7. Are closures slower than function calls? Do they allocate?**

<details><summary>Answer</summary>

No. A closure is a stack-allocated struct of its captures (zero bytes if it captures nothing) with a statically known call target, so generic code taking `F: Fn…` is monomorphised and typically inlined. Allocation happens only if you box it (`Box<dyn Fn>`), and dispatch becomes dynamic only then.
</details>

## Exercises

Open `09-rust/code/exercises/src/closures.rs`, replace each `todo!()`, then run `cargo test -p exercises closures` (from `09-rust/code`) until all five tests pass. In the three functions that *return* a closure, the stub is a closure whose body is `todo!()` (so the code compiles); replace that body with the real one. Each test fails with "not yet implemented" until you write it. Reference solutions are in `09-rust/code/solutions/src/closures.rs`.

### Exercise 1 — apply twice (easy)

`apply_twice<F: Fn(i32) -> i32>(f: F, x: i32) -> i32`: apply `f` to `x`, then to the result. The tests pass closures that capture variables and a plain `fn`.

<details><summary>Solution</summary>

```rust
pub fn apply_twice<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(f(x))
}
```
Because `F: Fn`, we may call `f` repeatedly through a shared reference. Closures, closures with captures and plain functions all satisfy the bound.
</details>

### Exercise 2 — make an adder (easy)

`make_adder(n: i32) -> impl Fn(i32) -> i32`: return a closure that adds `n` to its argument.

<details><summary>Solution</summary>

```rust
pub fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}
```
`move` is essential: `n` is a local that disappears when `make_adder` returns, so the closure must own a copy.
</details>

### Exercise 3 — a counter with private state (medium)

`make_counter() -> impl FnMut() -> u32`: the first call returns 1, the second 2, and so on. Two counters must not share state.

<details><summary>Solution</summary>

```rust
pub fn make_counter() -> impl FnMut() -> u32 {
    let mut count = 0;
    move || {
        count += 1;
        count
    }
}
```
`count` is created per call of `make_counter` and moved into the closure, which mutates its own copy — hence `FnMut`. The test's two counters count independently.
</details>

### Exercise 4 — compose (medium)

`compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C`: a closure that applies `f`, then `g`. It must work across types (`&str` → `usize` → `String` in the test).

<details><summary>Solution</summary>

```rust
pub fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C {
    move |x| g(f(x))
}
```
The returned closure owns `f` and `g` (hence `move`). Generics ([lesson 01](01_generics.md)) let the types flow through: `A → B → C`.
</details>

### Exercise 5 — build a pipeline from names (hard)

`pipeline(ops: &[&str]) -> Box<dyn Fn(i32) -> i32>`: turn a list of names (`"double"`, `"inc"`, `"square"`, `"negate"`; unknown names are skipped) into **one** closure that applies the operations in order. An empty list gives the identity function.

<details><summary>Solution</summary>

```rust
pub fn pipeline(ops: &[&str]) -> Box<dyn Fn(i32) -> i32> {
    let mut steps: Vec<Box<dyn Fn(i32) -> i32>> = Vec::new();
    for &op in ops {
        match op {
            "double" => steps.push(Box::new(|x| x * 2)),
            "inc" => steps.push(Box::new(|x| x + 1)),
            "square" => steps.push(Box::new(|x| x * x)),
            "negate" => steps.push(Box::new(|x| -x)),
            _ => {}
        }
    }
    Box::new(move |x| {
        let mut value = x;
        for step in &steps {
            value = step(value);
        }
        value
    })
}
```
The four closures have different types, so they must be boxed to share one `Vec`. The returned closure `move`s the whole vector in and runs each step in turn. (Clippy flags the `Vec<Box<dyn …>>` type as complex; the solution allows that lint, or you can add a `type` alias as in the lesson.)
</details>

## Recap

- A **closure** `|args| body` is an anonymous function that **captures** variables from where it is written; types are inferred.
- Capture is by shared borrow, mutable borrow or **`move`** (ownership), chosen from what the body does; `move` is required when the closure must outlive its creator.
- **`Fn`** (reads), **`FnMut`** (mutates), **`FnOnce`** (consumes) describe the body; parameters should demand the weakest one needed.
- Return closures as `impl Fn…` (one type, usually with `move`) or `Box<dyn Fn…>` (several types, heap, dynamic dispatch).
- The errors: E0502/E0499 for capturing borrows, E0382 after `move`, E0507 and "moved due to this call" for `FnOnce` misuse, E0373 for threads.
- A closure is a plain struct of its captures: zero-cost and usually inlined, unlike a Python function object.
- Python's closures share variables (late binding); Rust's capture per variable under borrow-checker rules.

## Go deeper

- [The Rust Book — 13.1 Closures: Anonymous Functions that Capture Their Environment](https://doc.rust-lang.org/book/ch13-01-closures.html) — the canonical lesson, with inference, capture modes and the `Fn` traits.
- [Rust by Example — Closures](https://doc.rust-lang.org/rust-by-example/fn/closures.html) — runnable examples of capturing, `move`, closures as input and output parameters.
- [Rust Reference — Closure types](https://doc.rust-lang.org/reference/types/closure.html) — exactly how captures and the three traits are determined.
- [std docs — `std::ops::FnOnce`](https://doc.rust-lang.org/std/ops/trait.FnOnce.html) — the trait family, with advice on which bound to write.
- [Rust error index — E0373](https://doc.rust-lang.org/error_codes/E0373.html) — a closure that may outlive the borrowed value.
- [Rust error index — E0525](https://doc.rust-lang.org/error_codes/E0525.html) — a closure that does not implement the `Fn` trait a caller expects.
- [Python docs — lambda expressions](https://docs.python.org/3/reference/expressions.html#lambda) — the Python side, for the comparison.

**Next:** [lesson 05 — Iterators](05_iterators.md).
