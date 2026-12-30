# References and borrowing — using a value without owning it

**09 · Rust › Basics · Lesson 07** · ~75 min · Level: Core · Prerequisites: [Lesson 06 — Ownership](06_ownership.md), [Lesson 03 — Compound types and strings](03_compound_types_and_strings_intro.md) · updated: 2026-11-12

> **Run the example:** `cargo run -p examples --bin 07_references_and_borrowing` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises references_and_borrowing` · solutions in `code/solutions/src/references_and_borrowing.rs` (`cargo test -p solutions`)

## What you'll learn

- Create **shared references** (`&T`) and **mutable references** (`&mut T`), and explain what *borrowing* means.
- State the **borrowing rules**: any number of readers *or* exactly one writer, never both at once.
- Explain why those rules rule out data races and dangling references.
- Read the errors **E0499**, **E0502**, **E0596**, **E0106** and **E0515** and fix them.
- Explain in plain words how the borrow checker decides when a borrow ends (non-lexical lifetimes).
- Use **slices** (`&str`, `&[T]`, `&mut [T]`) as borrowed windows into data you do not own.

## Big picture

[Lesson 06](06_ownership.md) ended with a problem: passing a `String` to a function *moves* it, so the caller loses it. Handing ownership back and forth for every call is tedious. The fix is **borrowing**: a function receives a *reference* to the value, uses it, and gives it back automatically when the reference stops being used.

An analogy: a **library book**. The library (the owner) can lend the book to many readers who only look at it — as long as nobody is writing in it. Or it can lend the book to *one* editor who is allowed to scribble in it — but then nobody else may read it until the editor is done, because they would see half-finished edits. Rust turns that common-sense library policy into compile-time rules.

| | Owner | Shared reference `&T` | Mutable reference `&mut T` |
|---|---|---|---|
| Can read | yes | yes | yes |
| Can change | yes (if `mut`) | no | yes |
| How many at once | one | many | exactly one |
| Frees the value | yes | never | never |

References show up in almost every function signature you will ever read in Rust, and they are the foundation for lifetimes (an intermediate lesson) and for safe concurrency (an advanced one).

## 1. Shared references: `&T`

Writing `&value` creates a **reference** to it — a pointer that is *guaranteed valid* and that does **not** own what it points at. Creating one is called **borrowing**.

```rust
fn length_of(s: &str) -> usize {
    s.len()
}

let text = String::from("hello");
let n = length_of(&text);   // lend `text`; we still own it
println!("{n}, {text}");    // text is still usable
let r1 = &text;
let r2 = &text;             // any number of shared references is fine
```

The example program (`cargo run -p examples --bin 07_references_and_borrowing`) prints:

```text
== 1. shared references: borrow without taking ownership ==
  length_of(&text) = 5, text is still usable: hello
  two readers at once: hello and hello
  both point at the same String: true
```

**What just happened:** `&text` has type `&String`, and Rust automatically turns it into `&str` where a `&str` is expected (a *deref coercion*). The function only reads, so `text` is untouched and still owned by `main`. `r1` and `r2` are two readers of one value; `std::ptr::eq` confirms they point at the very same `String`, so nothing was copied. A shared reference is `Copy` ([lesson 06](06_ownership.md)) — copying a pointer is cheap and harmless.

Through a `&T` you can **read** but not **change**:

```rust
fn add_bang(s: &String) {
    s.push('!');
}
```

```text
error[E0596]: cannot borrow `*s` as mutable, as it is behind a `&` reference
 --> l07_notmut.rs:2:5
  |
2 |     s.push('!');
  |     ^ `s` is a `&` reference, so it cannot be borrowed as mutable
  |
help: consider changing this to be a mutable reference
  |
1 | fn add_bang(s: &mut String) {
  |                 +++
```

**How to read it:** `*s` is "the thing `s` points at". The compiler tells you it is behind a `&`, which is read-only, and the `help:` shows the exact edit: take `&mut String`.

## 2. Mutable references: `&mut T`

A **mutable reference** lets the borrower change the value. Both the variable and the borrow must say `mut`:

```rust
fn add_exclaim(s: &mut String) {
    s.push('!');
}

let mut greeting = String::from("hello");   // the owner is `mut`
add_exclaim(&mut greeting);                 // lend it out for writing
add_exclaim(&mut greeting);
let w = &mut greeting;
w.push('?');
println!("{} (len {})", *w, w.len());       // `*w` follows the reference
```

```text
== 2. mutable references: one writer ==
  after two calls: hello!!
  through the reference: hello!!? (len 8)
  the owner is usable again once the last use of `w` is over: hello!!?
```

**What just happened:** each `&mut greeting` lent the string out for the duration of one call; afterwards the owner could use it again. `*w` is the **dereference** operator — "the value behind the reference". Method calls like `w.len()` and `w.push('?')` dereference automatically, so you rarely write `*` for them. You do write `*` to assign through a reference: `*rx += 10`.

## 3. The borrowing rules

At any moment, for any value, you may have **either**:

1. any number of shared references (`&T`), **or**
2. exactly one mutable reference (`&mut T`)

— and **all references must always point at a live value**. That is the entire rule set. The first line is sometimes shortened to "aliasing XOR mutation": a value may be *shared* or *changed*, never both.

```mermaid
flowchart TD
    V["value: String"]
    R1["&T reader 1"]
    R2["&T reader 2"]
    R3["&T reader 3"]
    W["&mut T writer"]
    V --> R1
    V --> R2
    V --> R3
    V -. "not allowed together with readers" .-> W
    style W fill:#ffe0e0,stroke:#cc0000
```

Why this exact rule? A **data race** happens when two parts of a program access the same memory at the same time, at least one is writing, and nothing coordinates them. "Many readers or one writer" makes that situation *impossible to write down*: if there is a writer, there are no other accessors. The same rule also prevents a quieter bug you know from Python — **mutating a list while iterating over it**. Let's see the compiler enforce it.

### Error E0499 — two mutable borrows

```rust
let mut s = String::from("hello");
let a = &mut s;
let b = &mut s;
a.push('!');
b.push('?');
```

```text
error[E0499]: cannot borrow `s` as mutable more than once at a time
 --> l07_two_mut.rs:4:13
  |
3 |     let a = &mut s;
  |             ------ first mutable borrow occurs here
4 |     let b = &mut s;
  |             ^^^^^^ second mutable borrow occurs here
5 |     a.push('!');
  |     - first borrow later used here
```

**How to read it:** the compiler marks three places: where the first borrow started, where the clashing second one started (`^^^^`), and where the *first* one is still needed afterwards. The error exists only because of that third mark — see section 4.

### Error E0502 — reading while someone may write

```rust
let mut scores = vec![10, 20, 30];
let first = &scores[0];      // shared borrow of `scores`
scores.push(40);             // needs &mut scores
println!("first = {first}"); // the shared borrow is still alive here
```

```text
error[E0502]: cannot borrow `scores` as mutable because it is also borrowed as immutable
 --> l07_shared_mut.rs:4:5
  |
3 |     let first = &scores[0];
  |                  ------ immutable borrow occurs here
4 |     scores.push(40);
  |     ^^^^^^^^^^^^^^^ mutable borrow occurs here
5 |     println!("first = {first}");
  |                        ----- immutable borrow later used here
```

**How to read it:** "immutable" in the message means *shared*. This is a real bug the rules caught: `push` may need more room, so it may allocate a bigger buffer and move all items — and `first` would then point at freed memory. In C++ that is undefined behaviour; in Rust it does not compile.

```mermaid
sequenceDiagram
    participant o as scores (owner)
    participant f as first (&scores[0])
    o->>f: lend a shared reference
    o->>o: push(40) needs a mutable borrow
    Note over o,f: clash: first is still used on the next line
    f-->>f: println uses first
```

## 4. When does a borrow end? (non-lexical lifetimes)

A borrow does **not** last until the closing brace of its scope. It lasts until its **last use**. The compiler works this out by following the program's control flow — this is called **non-lexical lifetimes (NLL)**. Reorder the example so the last use of `first` comes *before* the push:

```rust
let mut scores = vec![10, 20, 30];
let first = &scores[0];
println!("first = {first}");   // last use of `first`: the borrow ends here
scores.push(40);               // fine
println!("scores = {scores:?}");
```

```text
== 3. non-lexical lifetimes: a borrow lasts until its LAST use ==
  first = 10
  scores = [10, 20, 30, 40]
```

**What just happened:** `first` is still *in scope* at the `push`, but it is never *used* again, so the compiler considers the borrow finished. That is exactly why the errors in section 3 each point at a "later used here" line: *that* line is what keeps the borrow alive. When you hit E0499 or E0502, find that line and either move it earlier, or finish with the first borrow before starting the second.

## 5. Dangling references: E0106 and E0515

A **dangling reference** points at memory that has been freed. Rust makes them impossible. Try returning a reference to a local variable:

```rust
fn dangle() -> &String {
    let s = String::from("temporary");
    &s
}   // `s` is dropped here — the reference would point at freed memory
```

```text
error[E0106]: missing lifetime specifier
 --> l07_dangling.rs:1:16
  |
1 | fn dangle() -> &String {
  |                ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but there is no value for it to be borrowed from
help: consider using the `'static` lifetime, but this is uncommon unless you're returning a borrowed value from a `const` or a `static`
  |
1 | fn dangle() -> &'static String {
  |                 +++++++
help: instead, you are more likely to want to return an owned value
  |
1 - fn dangle() -> &String {
1 + fn dangle() -> String {
  |
```

**How to read it:** a returned reference must borrow *from something the caller passed in*, and `dangle` takes no arguments — "there is no value for it to be borrowed from". The compiler wants a *lifetime* (a name for how long a reference is valid; lesson on lifetimes, intermediate section), and the second `help:` gives the real fix: return the owned `String`. If you add a lifetime name to silence E0106, you meet the next error:

```text
error[E0515]: cannot return reference to local variable `s`
 --> l07_ret_local.rs:3:5
  |
3 |     &s
  |     ^^ returns a reference to data owned by the current function
```

**How to read it:** the reference's data is owned by the function itself and is dropped when it returns. The rule of thumb: **return owned values, or references to data that outlives the function** (usually one of the parameters).

## 6. Slices: borrowed windows

A **slice** is a reference to a *contiguous part* of a sequence: `&str` for text, `&[T]` for arrays and vectors, `&mut [T]` when you may change the items. A slice stores a pointer and a length — it owns nothing.

```rust
fn first_word(s: &str) -> &str {
    s.split(' ').next().unwrap_or("")
}

fn sum(values: &[i32]) -> i32 {
    let mut total = 0;
    for v in values {
        total += v;
    }
    total
}

let sentence = String::from("borrow checker rocks");
let word = first_word(&sentence);
let tail = &sentence[7..];
let numbers = [1, 2, 3, 4, 5, 6];
let (left, right) = numbers.split_at(2);
```

```text
== 5. slices are borrowed windows ==
  first_word = "borrow", tail = "checker rocks"
  sum of all   = 21
  sum of [1..4] = 9
  split_at(2)  -> [1, 2] | [3, 4, 5, 6]
```

```mermaid
flowchart LR
    subgraph owner["numbers: [i32; 6]"]
        a["1"] --- b["2"] --- c["3"] --- d["4"] --- e["5"] --- f["6"]
    end
    s["&numbers[1..4]<br/>ptr + len 3"] --> b
    style s fill:#e0f0ff,stroke:#3377cc
```

**What just happened:** `first_word` returns a piece of its input without copying a single byte, and `&numbers[1..4]` is the three items `2, 3, 4`. Because `first_word` has exactly one input reference, the compiler knows the output borrows from it (the *elision* rules, taught in the lifetimes lesson). While `word` is alive, `sentence` cannot be changed — the same rules apply to slices, which is what stops the classic bug of keeping an index into a string that has since been cleared.

**Prefer `&str` and `&[T]` in parameters.** A function taking `&str` accepts `&String`, a string literal and any sub-slice; one taking `&String` accepts only a `String`. Clippy even has a lint (`ptr_arg`) for this.

Mutable slices let you edit a *part* of a vector, and `split_at_mut` hands out two **non-overlapping** mutable windows at once:

```rust
let mut data = vec![1, 2, 3, 4, 5];
for item in &mut data[2..] {
    *item *= 10;
}
let (a, b) = data.split_at_mut(2);
a[0] = b[0];
```

```text
== 6. mutable slices: edit part of a vector in place ==
  data = [1, 2, 30, 40, 50]
  data = [30, 2, 30, 40, 50]
```

## From Python

In Python *every* variable is already a reference to a shared object. Rust makes the reference visible in the type, and restricts it.

```python
def add_bang(items):
    items.append("!")      # mutates the caller's list — nothing in the signature warns you

words = ["hi"]
add_bang(words)
print(words)               # ['hi', '!']

for w in words:
    if w == "hi":
        words.append("again")   # allowed, but it changes the list while looping:
                                # Python may loop longer than you planned
```

```rust
fn add_bang(items: &mut Vec<String>) {   // the signature says: "I will modify this"
    items.push(String::from("!"));
}

let mut words = vec![String::from("hi")];
add_bang(&mut words);                    // the call site says it too
// for w in &words { words.push(...) }   // error[E0502]: refused at compile time
```

| Idea | Python | Rust |
|---|---|---|
| Passing to a function | passes a reference to a shared object, always | moves, or lends with `&` / `&mut`: your choice, visible in the code |
| Can the callee change my data? | yes, if the object is mutable | only through `&mut`, which you must write at the call site |
| Read-only view | convention (tuples, `frozenset`) | `&T` — enforced by the compiler |
| Part of a list or string | `lst[1:4]` makes a **copy** | `&v[1..4]` is a **view**, no copy |
| Changing a list while iterating | allowed, surprising results | compile error E0502 |
| Dangling reference | impossible (the GC keeps objects alive) | impossible (the borrow checker rejects it) |

The mental-model shift: Python makes *aliasing* free and pays with a garbage collector and surprises. Rust makes aliasing *explicit and rationed* — and gets safety, with no runtime cost, in return. The rule of thumb for signatures: **take `&T` to read, `&mut T` to modify, `T` to consume**.

## Visualize it

Two pictures to carry in your head:

```mermaid
stateDiagram-v2
    [*] --> Owned
    Owned --> SharedBorrowed: "&x"
    SharedBorrowed --> SharedBorrowed: "more &x"
    SharedBorrowed --> Owned: "last use ends"
    Owned --> MutBorrowed: "&mut x"
    MutBorrowed --> Owned: "last use ends"
```

**Reading the diagram:** a value is in one state at a time. From `Owned` it may enter the shared state (many readers, all read-only) or the mutable state (one writer), and returns to `Owned` after the *last use* of the borrow, not at the end of the block. There is no arrow between the two borrowed states: that missing arrow *is* the rule, and every E0499/E0502 is an attempt to draw it.

The example program's section 3 is the same picture in code: the shared borrow `first` ends at its last `println!`, so the `push` after it is legal, while in the failing version the `println!` comes *after* the push and the arrow `SharedBorrowed → MutBorrowed` would be needed.

## Common mistakes

- **Starting a second `&mut` while the first is still used (E0499).** It happens when you hold a reference in a variable "for later". Finish with the first borrow before starting the next, or restructure so each borrow is short.
- **Pushing to a vector while holding a reference into it (E0502).** `push` may reallocate and invalidate the reference. Copy the value out (`let first = scores[0];` works for `Copy` types), or finish using the reference first.
- **Modifying through a `&` parameter (E0596).** The default reference is read-only. Change the signature to `&mut T` — and the caller to `&mut x`.
- **Returning a reference to a local variable (E0106 / E0515).** The local is dropped on return. Return the owned value, or borrow from a parameter.
- **Writing `&String` or `&Vec<T>` in signatures.** It works but is needlessly restrictive. Use `&str` and `&[T]`.
- **Forgetting `mut` on the variable when taking `&mut`.** `&mut x` needs `let mut x`. The compiler suggests it.
- **Thinking a borrow lasts to the end of the block.** It lasts to the last use; moving that last use earlier often fixes the error.
- **Cloning to escape a borrow error.** It compiles but hides the design question. Ask first whether the borrows can simply be shorter.

## Interview corner

**Q1. What are Rust's borrowing rules?**

<details><summary>Answer</summary>

At any time you may have either any number of shared references (`&T`) or exactly one mutable reference (`&mut T`) to a value, and every reference must be valid for as long as it is used. The compiler checks this statically.
</details>

**Q2. How do the rules prevent data races?**

<details><summary>Answer</summary>

A data race needs two accesses to the same memory with at least one write and no synchronisation. If a writer exists, the rules guarantee it is the *only* accessor, so the situation cannot occur in safe code. (Across threads, `Send`/`Sync` and locks extend this in a later lesson.)
</details>

**Q3. What is a dangling reference and how does Rust avoid it?**

<details><summary>Answer</summary>

A reference to memory that has already been freed. Rust's borrow checker verifies that a reference never outlives the value it borrows from, so returning `&local` (E0515/E0106) or keeping a reference after its owner is dropped or moved is rejected at compile time.
</details>

**Q4. What are non-lexical lifetimes?**

<details><summary>Answer</summary>

A borrow's extent is the set of program points from its creation to its *last use*, computed from the control-flow graph, rather than the whole enclosing block. It makes the checker accept programs such as "read through a reference, then mutate the owner" that older versions of Rust rejected.
</details>

**Q5. `&String` vs `&str` as a parameter type — which and why?**

<details><summary>Answer</summary>

`&str`. A `&String` coerces to `&str`, and string literals and sub-slices are `&str` already, so the function accepts more callers and exposes less. The same holds for `&[T]` instead of `&Vec<T>`.
</details>

**Q6. Why can't you push to a `Vec` while holding a reference to one of its elements?**

<details><summary>Answer</summary>

`push` needs `&mut Vec`, which conflicts with the outstanding shared reference (E0502). It is a genuine hazard: growing may reallocate the buffer, leaving the reference pointing at freed memory.
</details>

**Q7. What does a slice contain in memory?**

<details><summary>Answer</summary>

A pointer to the first element and a length (a "fat pointer"), and no ownership. `&str` is the same for UTF-8 bytes. Creating a slice copies no data.
</details>

## Exercises

Open `09-rust/code/exercises/src/references_and_borrowing.rs`, replace each `todo!()`, then run `cargo test -p exercises references_and_borrowing` (from `09-rust/code`) until all five tests pass. Each fails with "not yet implemented" until you write it. Reference solutions are in `09-rust/code/solutions/src/references_and_borrowing.rs`.

### Exercise 1 — total length (easy)

`total_len(words: &[String]) -> usize`: add up the lengths of all words. The caller keeps ownership of the words.

<details><summary>Solution</summary>

```rust
pub fn total_len(words: &[String]) -> usize {
    let mut total = 0;
    for w in words {
        total += w.len();
    }
    total
}
```
Looping over a `&[String]` yields `&String` items, so nothing is moved out. Idiomatically: `words.iter().map(String::len).sum()` (iterators come in the intermediate section).
</details>

### Exercise 2 — shout (easy)

`shout(s: &mut String)`: make the caller's text upper case and append `!`, in place.

<details><summary>Solution</summary>

```rust
pub fn shout(s: &mut String) {
    *s = s.to_uppercase();
    s.push('!');
}
```
`*s = …` replaces the String the reference points at; `s.push` auto-dereferences.
</details>

### Exercise 3 — first word (medium)

`first_word(s: &str) -> &str`: everything before the first space (the whole input when there is no space). Return a slice, not a new `String`.

<details><summary>Solution</summary>

```rust
pub fn first_word(s: &str) -> &str {
    s.split(' ').next().unwrap_or("")
}
```
`split` always yields at least one piece, so `unwrap_or("")` is only a formality. The result borrows from `s`.
</details>

### Exercise 4 — double in place (medium)

`double_all(values: &mut [i32])`: multiply every element by two. The tests also pass a sub-slice `&mut w[1..3]`.

<details><summary>Solution</summary>

```rust
pub fn double_all(values: &mut [i32]) {
    for v in values {
        *v *= 2;
    }
}
```
Iterating a `&mut [i32]` yields `&mut i32`, so `*v` is needed to write through each item.
</details>

### Exercise 5 — move the maximum to the front (hard)

`move_max_to_front(values: &mut [i32])`: swap the largest element into position 0; do nothing for an empty slice.

<details><summary>Solution</summary>

```rust
pub fn move_max_to_front(values: &mut [i32]) {
    let mut best = 0;
    for i in 1..values.len() {
        if values[i] > values[best] {
            best = i;
        }
    }
    if !values.is_empty() {
        values.swap(0, best);
    }
}
```
Read first (finding the index), write after (the swap): the two phases never overlap, so the borrow checker is happy.
</details>

## Recap

- `&T` borrows for reading, `&mut T` borrows for writing; neither owns, neither frees.
- Rule: many readers **or** one writer, never both; references must never outlive their value.
- A borrow lasts until its **last use** (non-lexical lifetimes), not the end of the block.
- E0499 (two writers), E0502 (reader plus writer), E0596 (writing through `&`), E0106/E0515 (dangling) are all this one rule.
- Slices (`&str`, `&[T]`, `&mut [T]`) are pointer-plus-length views; prefer them in parameters.
- Signature rule of thumb: `&T` to read, `&mut T` to modify, `T` to consume.

## Go deeper

- [The Rust Book — 4.2 References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html) — the canonical walkthrough, with the same rules and diagrams.
- [The Rust Book — 4.3 The Slice Type](https://doc.rust-lang.org/book/ch04-03-slices.html) — string and array slices.
- [Rust by Example — Borrowing](https://doc.rust-lang.org/rust-by-example/scope/borrow.html) — short runnable examples of `&` and `&mut`.
- [Rust error index — E0499](https://doc.rust-lang.org/error_codes/E0499.html) — the two-mutable-borrows error.
- [Rust error index — E0502](https://doc.rust-lang.org/error_codes/E0502.html) — shared and mutable borrows overlapping.
- [Rust error index — E0106](https://doc.rust-lang.org/error_codes/E0106.html) — the missing-lifetime error from section 5.
- [std docs — primitive type reference](https://doc.rust-lang.org/std/primitive.reference.html) — what references are and how they convert.

**Next:** [lesson 08 — Structs and methods](08_structs_and_methods.md).
