# Lifetimes — telling the compiler how long a borrow is valid

**09 · Rust › Intermediate · Lesson 03** · ~75 min · Level: Core · Prerequisites: [Lesson 07 — References and borrowing](../01-basics/07_references_and_borrowing.md), [Lesson 08 — Structs and methods](../01-basics/08_structs_and_methods.md), [Lesson 01 — Generics](01_generics.md) · updated: 2026-11-12

> **Run the example:** `cargo run -p examples --bin i03_lifetimes` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises lifetimes` · solutions in `code/solutions/src/lifetimes.rs` (`cargo test -p solutions`)

## What you'll learn

- Explain what a **lifetime** is and why every reference has one.
- Read and write **lifetime annotations** (`'a`) on functions, structs and `impl` blocks.
- Apply the three **elision rules** to predict when annotations are not needed.
- Fix **E0106**, **E0597**, **E0515** and the E0499 that appears when a method borrows `&mut self` too long.
- Explain what `'static` means, and why it is rarely the right fix.
- Choose between returning a borrow and returning an owned value.

## Big picture

In [lesson 07](../01-basics/07_references_and_borrowing.md) you learned that a reference must never outlive the value it points at. The compiler checks this with **lifetimes**: a lifetime is simply *the stretch of the program during which a reference is valid*. Every reference has one. Most of the time the compiler works it out silently (lesson 07's "last use" rule). Only when a function or struct *relates* several references to each other does it need your help — in the form of a **lifetime annotation** such as `'a`.

An analogy: a **library loan slip**. Every borrowed book carries a due date. If a function hands you back "one of the two books I was given", the slip it returns must be due *no later than the earliest due date of either* — otherwise you could still hold a book the library has already taken back. A lifetime annotation says "this output's due date is tied to that input's".

Important: lifetime annotations **do not change how long anything lives**. They only *describe* relationships so the compiler can check them. Think of them as documentation that is verified.

| | |
|---|---|
| Exists only at | compile time; nothing is stored or checked at run time |
| Syntax | `'a` (an apostrophe plus a short lowercase name), written inside `<>` like generic parameters |
| Needed when | a signature returns a reference, or a struct holds one |
| Not needed when | the elision rules (section 4) can fill them in |

## 1. The problem: a function that returns a reference

Here is a function that returns the longer of two strings:

```rust
fn longest(x: &str, y: &str) -> &str {
    if x.len() >= y.len() { x } else { y }
}
```

```text
error[E0106]: missing lifetime specifier
 --> i03_missing.rs:1:33
  |
1 | fn longest(x: &str, y: &str) -> &str {
  |               ----     ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `x` or `y`
help: consider introducing a named lifetime parameter
  |
1 | fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
  |           ++++     ++          ++          ++
```

**How to read it:** the compiler must check every *caller*, and it only sees the signature. Does the result borrow from `x`, from `y`, or from both? The body happens to pick either at run time, so the signature has to say. The `help:` line shows the fix. (This is the same E0106 as in [lesson 07](../01-basics/07_references_and_borrowing.md), where the cause was "no value to borrow from"; here it is "ambiguous which one".)

## 2. Lifetime annotations on a function

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}
```

Read it aloud: "for some lifetime `'a`, `x` is a reference valid for `'a`, `y` is a reference valid for `'a`, and the result is valid for `'a`." The compiler picks `'a` at each call as **the overlap of the inputs' lifetimes** — the shorter of the two. The result can therefore be used only while *both* inputs are still alive.

```rust
let a = String::from("a long string");
let result;
{
    let b = String::from("short");
    result = longest(a.as_str(), b.as_str()).to_string(); // copy out while b is alive
}
println!("{result}");
```

```text
== 1. one lifetime shared by inputs and output ==
  longest = a long string
```

**What just happened:** we used the result inside `b`'s block by turning it into an owned `String` with `.to_string()`, so there is nothing left to dangle. Now let the borrowed result escape the block, which the signature forbids:

```rust
let a = String::from("a long string");
let result;
{
    let b = String::from("short");
    result = longest(a.as_str(), b.as_str());
}                                   // b is dropped here
println!("longest = {result}");     // ...but result might point at b
```

```text
error[E0597]: `b` does not live long enough
  --> i03_longest_scope.rs:10:38
   |
 9 |         let b = String::from("short");
   |             - binding `b` declared here
10 |         result = longest(a.as_str(), b.as_str());
   |                                      ^ borrowed value does not live long enough
11 |     }
   |     - `b` dropped here while still borrowed
12 |     println!("longest = {result}");
   |                          ------ borrow later used here
```

**How to read it:** E0597 means "the borrowed value is dropped while a reference to it is still going to be used". Three marks tell the story: where `b` is **declared**, where it is **dropped**, and the **later use** that needs it. Here the *actual* answer would have been `a` (the longer one), but the compiler checks signatures, not run-time values, so it must assume it could be `b`. Fix: use `result` inside the block, copy it out (`.to_string()`), or declare `b` in the outer scope.

The simplest dangling case needs no function at all:

```rust
let r;
{
    let x = 5;
    r = &x;
}
println!("r = {r}");
```

```text
error[E0597]: `x` does not live long enough
 --> i03_scope.rs:5:13
  |
4 |         let x = 5;
  |             - binding `x` declared here
5 |         r = &x;
  |             ^^ borrowed value does not live long enough
6 |     }
  |     - `x` dropped here while still borrowed
7 |     println!("r = {r}");
  |                    - borrow later used here
```

```text
time ->    1        2          3        4
  x:       [born ......... dropped]
  r:                 [points at x ........ used]  <- extends past x's death: rejected
```

**How to read it:** draw each borrow as a bar on a timeline. A reference's bar must lie *inside* the bar of the value it points at. Every lifetime error in this lesson is a bar that sticks out on the right.

## 3. Lifetime relationships: not everything shares one `'a`

An annotation says *which inputs the output depends on*. If the result only ever comes from `x`, say so, and `y` is free to die earlier:

```rust
fn first_of<'a>(x: &'a str, _y: &str) -> &'a str {
    x
}
```

```text
== 2. two lifetimes ==
  picked = keeper
```

**What just happened:** `_y` has no annotation, so elision rule 1 (section 4) gives it its own, separate lifetime — you could also write it out as `<'a, 'b>` and `&'b str`, but clippy rightly calls that needless. The result is tied to `'a` only, so in `main` the temporary string `temp` (passed as `_y`) could be dropped before `picked` is used — and the compiler accepted that. Using one shared `'a` for both would have been needlessly strict.

The same rule explains the error you meet when returning a reference to a local:

```rust
fn make<'a>() -> &'a String {
    let s = String::from("temporary");
    &s
}
```

```text
error[E0515]: cannot return reference to local variable `s`
 --> i03_local.rs:3:5
  |
3 |     &s
  |     ^^ returns a reference to data owned by the current function
```

**How to read it:** no annotation can help. A returned reference must borrow from something that **outlives the call** — typically an argument. `s` dies when `make` returns. Return the owned `String` instead.

```mermaid
flowchart LR
    subgraph caller["Caller: owns the data"]
        A["a: String"]
        B["b: String"]
    end
    subgraph fn["longest of a: x and y to result"]
        X["x: &a str"]
        Y["y: &a str"]
        R["result: &a str"]
    end
    A --> X
    B --> Y
    X --> R
    Y --> R
    R -->|"valid only while BOTH a and b live"| U["use of result"]
```

## 4. Elision: why you rarely write lifetimes

You wrote `fn first_word(s: &str) -> &str` in [lesson 07](../01-basics/07_references_and_borrowing.md) with no annotations. That works because the compiler applies three **lifetime elision rules** to fill the blanks:

| # | Rule | Applies to |
|---|---|---|
| 1 | Every elided lifetime in the **inputs** becomes its own separate lifetime parameter | inputs |
| 2 | If there is **exactly one** input lifetime, it is given to every elided **output** lifetime | outputs |
| 3 | If one input is `&self` or `&mut self`, **its** lifetime is given to every elided output lifetime | methods |

If after these rules an output reference still has no lifetime, you get E0106 — exactly what happened to `longest` (two inputs, no `self`, so rules 2 and 3 don't apply).

```rust
fn first_word(s: &str) -> &str { /* ... */ }
// rule 1: fn first_word<'a>(s: &'a str) -> &str
// rule 2: fn first_word<'a>(s: &'a str) -> &'a str      <- done
```

```text
== 3. elision ==
  first_word = lifetimes
```

**What just happened:** the compiler rewrote the signature in two steps (shown in the comments) and the result matches what you would have written by hand. Elision is **not** inference of your intentions: it is a fixed text-rewriting convenience. When the rewritten signature is wrong for what you mean — say the result should be tied to a different argument — write the annotations yourself.

The placeholder `'_` means "an elided lifetime", handy in `impl` headers: `impl Excerpt<'_>` instead of `impl<'a> Excerpt<'a>` when you never need to name it.

## 5. Structs that hold references

A struct that stores a reference must declare the lifetime, because the struct **cannot outlive the data it points to**:

```rust
struct Excerpt {
    part: &str,
}
```

```text
error[E0106]: missing lifetime specifier
 --> i03_structmiss.rs:2:11
  |
2 |     part: &str,
  |           ^ expected named lifetime parameter
  |
help: consider introducing a named lifetime parameter
  |
1 ~ struct Excerpt<'a> {
2 ~     part: &'a str,
  |
```

Declare the parameter on the struct, and repeat it on the `impl` (the first `<'a>` declares, the rest use it, exactly like generics in [lesson 01](01_generics.md)):

```rust
struct Excerpt<'a> {
    part: &'a str,
}

impl<'a> Excerpt<'a> {
    // Elision rule 3: with &self the output is tied to self.
    fn announce(&self, note: &str) -> &str {
        println!("  note: {note}");
        self.part
    }

    // Explicit: tied to the TEXT ('a), so it may outlive the Excerpt itself.
    fn part(&self) -> &'a str {
        self.part
    }
}

let novel = String::from("Call me Ishmael. Some years ago...");
let first_sentence = novel.split('.').next().unwrap_or("");
let kept: &str;
{
    let ex = Excerpt { part: first_sentence };
    println!("announce -> {}", ex.announce("reading"));
    kept = ex.part();
}                                          // the Excerpt is gone...
println!("{kept}");                        // ...the text is not
```

```text
== 4. a struct that borrows ==
  note: reading
  announce -> Call me Ishmael
  ...but the text it pointed at is still usable: Call me Ishmael
```

**What just happened:** `Excerpt<'a>` is a different type for every `'a`; it cannot live longer than the `novel` it borrows from. `announce` gets the default (tied to `&self`), which is *safe but short*: the result cannot be used after `ex` is gone. `part` promises more — the result lives as long as the **text** — and that is what lets `kept` survive the end of `ex`'s block. When a method returns data that really comes from the field's borrow, write `&'a` and give callers the longer lifetime.

### The E0499 interplay: `&mut self` borrowed too long

A tokenizer that hands out several words is a good test. If its method has the elided signature `fn next_word(&mut self) -> Option<&str>`, rule 3 ties each word to the `&mut self` borrow, so you can't hold a word and call the method again:

```rust
let mut words = Words { rest: "one two three" };
let w1 = words.next_word();
let w2 = words.next_word();
println!("{w1:?} {w2:?}");
```

```text
error[E0499]: cannot borrow `words` as mutable more than once at a time
  --> i03_twomut.rs:21:14
   |
20 |     let w1 = words.next_word();
   |              ----- first mutable borrow occurs here
21 |     let w2 = words.next_word();
   |              ^^^^^ second mutable borrow occurs here
22 |     println!("{w1:?} {w2:?}");
   |                -- first borrow later used here
```

**How to read it:** the words don't really borrow from the `Words` struct — they borrow from the *text* — but the signature says otherwise, so `w1` keeps `words` mutably borrowed. The fix is the explicit `-> Option<&'a str>`, naming the struct's lifetime instead of the borrow of `self`:

```rust
impl<'a> Words<'a> {
    fn next_word(&mut self) -> Option<&'a str> { /* ... */ }
}
```

```text
== 5. handing out several borrows from one parser ==
  Some("one") and Some("two"), next: Some("three")
```

**What just happened:** with `&'a str` in the return type, `w1` and `w2` are tied to the text `"one two three"`, not to `words`, so calling `next_word` again is allowed. This pattern — tie output to the struct's `'a`, not to `&self` — is the one you will use most often in real code (iterators, parsers, views).

## 6. `'static`

`'static` is the longest lifetime: valid for the entire run of the program. String literals have it, because their text is baked into the executable:

```rust
fn greeting() -> &'static str {
    "hello"
}
```

```text
== 6. 'static ==
  hello (a literal is baked into the program, it never dangles)
  a borrow of a local String is NOT 'static: owned
```

**What just happened:** `greeting` can return a reference with no input, because its target never goes away. A borrow of a local `String` (`&owned`) is *not* `'static`: it lasts only until `owned` is dropped.

Two warnings. First, the compiler sometimes *suggests* `'static` (you saw it in [lesson 07](../01-basics/07_references_and_borrowing.md)'s E0106). Accepting that suggestion is almost always wrong: it makes the signature claim something the data cannot back. Return an owned value instead. Second, `'static` appears as a **bound** too: `T: 'static` means "`T` contains no borrows shorter than the whole program". Owned types such as `String`, `i32` and `Vec<u8>` satisfy it. You will meet it in `thread::spawn`, which needs it because the new thread may outlive the caller's stack.

## From Python

Python has no concept of lifetimes, because it makes the problem impossible differently: **everything is garbage collected and reference counted**. As long as any name still refers to an object, it stays alive.

```python
def longest(a, b):
    return a if len(a) >= len(b) else b

def make():
    s = "temporary"
    return s              # fine: the returned reference KEEPS the object alive

result = None
if True:
    b = "short"           # no inner scope for names: b lives until the function ends
    result = longest("a long string", b)
print(result)
```

The Rust equivalent needs a lifetime annotation, and the version that returns a local is rejected. Python pays for its safety with a run-time system (a garbage collector or reference counts) and by keeping objects alive longer than needed; Rust pays with annotations at compile time and keeps no extra bookkeeping.

| Idea | Python | Rust |
|---|---|---|
| What keeps an object alive | any reference to it (reference counting + cyclic GC) | its single owner; references **cannot** extend life |
| Returning a reference to a local | fine (the object survives) | compile error E0515 |
| Slicing | `s[1:4]` copies | `&s[1..4]` borrows; the slice's lifetime is tied to `s` |
| Struct holding another object | just stores a reference | stores `&'a T` and the struct is tied to `'a` — or **owns** the value (`String`) |
| Risk of dangling | none | none (checked at compile time) |
| Memory/time overhead | refcount updates, GC pauses | zero; lifetimes vanish after compile |

The mental-model shift: in Python you never ask "how long does this live?". In Rust a reference is a **loan with a due date**, and the signature states the due date's relation to the inputs. Also remember that **ownership is the escape hatch**: when lifetimes get complicated, store a `String` instead of a `&str`, or return an owned value. It costs an allocation and removes the entire problem — a perfectly good trade in application code.

## Visualize it

Lifetimes as nested scopes. The borrow must fit inside the owner's scope:

```mermaid
sequenceDiagram
    participant A as a String
    participant B as b String in inner block
    participant R as result borrow
    A->>A: created
    B->>B: created
    A->>R: longest borrows a
    B->>R: longest borrows b
    Note over B: inner block ends, b dropped
    Note over R: result still used on next line
    R-->>B: points at freed data, E0597
```

**Reading the diagram:** `result` depends on both `a` and `b` (two arrows in). When `b`'s scope ends, `result` is still needed afterwards, and the dependency on `b` is broken — that final arrow is the error. Moving `b` outward, or finishing with `result` earlier, fixes it. Whenever you hit E0597, find the three events: **declaration**, **drop**, **later use**.

A second view, as a decision procedure for writing a signature that returns a reference:

```mermaid
flowchart TD
    Q1["Function returns a reference?"]
    Q2["Exactly one input reference,<br/>or a &self method?"]
    Q3["Result comes from a specific input?"]
    E["Write nothing: elision works"]
    N["Name it: 'a on that input and the output"]
    O["Return an owned value instead"]
    Q1 -->|"yes"| Q2
    Q1 -->|"no"| E
    Q2 -->|"yes and the result is tied to it"| E
    Q2 -->|"no"| Q3
    Q3 -->|"yes"| N
    Q3 -->|"no: it is a local"| O
```

## Common mistakes

- **Thinking annotations change lifetimes.** `'a` only describes a relationship; the data lives exactly as long as its owner decides. If the description is false, the compiler rejects the *body*.
- **Annotating everything "just in case".** Elision handles `fn f(s: &str) -> &str` and most methods. Extra `'a`s add noise and sometimes make the signature stricter than needed.
- **Using one `'a` for every parameter.** `fn f<'a>(x: &'a str, y: &'a str) -> &'a str` forces the result to be valid only while *both* inputs live. If the output comes from `x` alone, give `y` its own lifetime or none.
- **Returning a reference to a local (E0515).** No annotation fixes it. Return the owned value (`String`, `Vec`), or borrow from an argument.
- **Fixing an error by writing `'static`.** It usually *moves* the error to the caller or lies about the data. Prefer returning an owned type, or restructure.
- **Tying a method's output to `&mut self` by accident (E0499).** If the output borrows from the struct's data rather than from the struct, return `&'a T`, naming the struct's lifetime.
- **Storing `&str` in a struct when it would live in a long-lived collection.** The struct now cannot outlive its source text. For long-lived or deeply shared data, use `String`.
- **Forgetting the lifetime on the `impl`.** `impl Excerpt<'a>` (without the `<'a>` after `impl`) fails; write `impl<'a> Excerpt<'a>` or `impl Excerpt<'_>`.
- **Expecting the compiler to look at the body.** The body is checked against the signature, and callers are checked against the signature alone. That is why `longest` fails for `b` even when `a` would be returned.

## Interview corner

**Q1. What is a lifetime in Rust?**

<details><summary>Answer</summary>

The region of the program during which a reference is valid. The borrow checker verifies that every reference's lifetime is contained in the lifetime of the data it points at. Lifetimes are a compile-time concept: they leave no trace in the compiled program.
</details>

**Q2. Why does `fn longest(x: &str, y: &str) -> &str` not compile?**

<details><summary>Answer</summary>

The output could borrow from either input and elision cannot choose: rule 2 needs exactly one input lifetime and rule 3 needs `&self`. The fix is `fn longest<'a>(x: &'a str, y: &'a str) -> &'a str`, which makes the result valid only while both inputs are.
</details>

**Q3. State the three lifetime elision rules.**

<details><summary>Answer</summary>

(1) Each elided input lifetime becomes a distinct lifetime parameter. (2) If there is exactly one input lifetime, it is assigned to all elided output lifetimes. (3) If there is a `&self` or `&mut self` parameter, its lifetime is assigned to all elided output lifetimes. If an output lifetime is still unknown after that, it is an error.
</details>

**Q4. What does `'static` mean? Is `T: 'static` the same as `&'static T`?**

<details><summary>Answer</summary>

`&'static T` is a reference valid for the whole program (string literals, leaked data). `T: 'static` is a *bound* meaning the type holds no references shorter than `'static` — an owned `String` satisfies it. They are different things; the bound is what `thread::spawn` requires.
</details>

**Q5. Why does a struct holding a reference need a lifetime parameter?**

<details><summary>Answer</summary>

The struct must not outlive the data it borrows. The parameter (`Excerpt<'a>`) makes that dependency part of the type, so the compiler can reject any use of an `Excerpt` after its source has been dropped.
</details>

**Q6. When should you store a `String` instead of a `&str` in a struct?**

<details><summary>Answer</summary>

When the struct must outlive its source, be sent to another thread, be stored in a long-lived collection or returned from the function that created it. Owning costs an allocation but removes the lifetime parameter from the type and from everything that uses it. Borrow for short-lived views (parsers, iterators); own for long-lived data.
</details>

**Q7. A method has signature `fn next(&mut self) -> Option<&str>` and callers get E0499 when holding two results. What is wrong?**

<details><summary>Answer</summary>

Elision rule 3 ties the returned reference to the `&mut self` borrow, so each result keeps `self` mutably borrowed. If the data really comes from a reference stored in the struct (`&'a str`), declare the return type as `Option<&'a str>` so the result is tied to the source data and not to the borrow of `self`.
</details>

## Exercises

Open `09-rust/code/exercises/src/lifetimes.rs`, replace each `todo!()`, then run `cargo test -p exercises lifetimes` (from `09-rust/code`) until all five tests pass. The signatures (with their lifetimes) are given; your job is the bodies. Each test fails with "not yet implemented" until you write it. Reference solutions are in `09-rust/code/solutions/src/lifetimes.rs`.

### Exercise 1 — longer (easy)

`longer<'a>(a: &'a str, b: &'a str) -> &'a str`: return the longer string; the first one on a tie.

<details><summary>Solution</summary>

```rust
pub fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.len() > a.len() { b } else { a }
}
```
The annotation is already in the signature; the body simply returns one of the references. The test also checks that using the result inside a block where one input dies is fine when you copy the length out.
</details>

### Exercise 2 — longest word (easy)

`longest_word(text: &str) -> &str`: the longest whitespace-separated word, first on a tie, `""` for no words. The signature needs *no* lifetimes — which rule applies?

<details><summary>Solution</summary>

```rust
pub fn longest_word(text: &str) -> &str {
    let mut best = "";
    for word in text.split_whitespace() {
        if word.len() > best.len() {
            best = word;
        }
    }
    best
}
```
Elision rule 2: one input reference, so the output is tied to it. `best` starts as a `&'static str` (`""`), which coerces to any shorter lifetime.
</details>

### Exercise 3 — a struct that borrows (medium)

Implement `Quote::new(text: &'a str)` and `first_sentence(&self) -> &'a str`: the text before the first `.`, or all of it. The test keeps the returned slice *after* the `Quote` has gone out of scope, so the return type must be tied to `'a`, not to `&self`.

<details><summary>Solution</summary>

```rust
impl<'a> Quote<'a> {
    pub fn new(text: &'a str) -> Quote<'a> {
        Quote { text }
    }

    pub fn first_sentence(&self) -> &'a str {
        match self.text.find('.') {
            Some(i) => &self.text[..i],
            None => self.text,
        }
    }
}
```
`self.text` is itself a `&'a str`, and shared references are `Copy`, so slicing it yields a `&'a str` that does not depend on the borrow of `self`. With the elided signature the test would fail to compile (E0597).
</details>

### Exercise 4 — a word iterator by hand (medium)

`Words::new(text)` and `next_word(&mut self) -> Option<&'a str>`: skip leading whitespace, return the next word, remember the rest, `None` when finished. The test holds two words at once, which is only legal with the right lifetime in the return type.

<details><summary>Solution</summary>

```rust
impl<'a> Words<'a> {
    pub fn new(text: &'a str) -> Words<'a> {
        Words { rest: text }
    }

    pub fn next_word(&mut self) -> Option<&'a str> {
        let trimmed = self.rest.trim_start();
        if trimmed.is_empty() {
            self.rest = trimmed;
            return None;
        }
        let end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
        let (word, rest) = trimmed.split_at(end);
        self.rest = rest;
        Some(word)
    }
}
```
`split_at` cuts the borrowed text into two borrowed pieces, both still tied to `'a`. Nothing is copied. This is exactly how `str::split_whitespace` works under the hood ([lesson 05](05_iterators.md) covers iterators).
</details>

### Exercise 5 — a slice of references (hard)

`longest_of<'a>(items: &[&'a str]) -> Option<&'a str>`: the longest string of a list (first on a tie), `None` for an empty list. Notice the two different borrows in the argument: the slice itself (elided) and the strings inside it (`'a`). The test drops the list before using the answer.

<details><summary>Solution</summary>

```rust
pub fn longest_of<'a>(items: &[&'a str]) -> Option<&'a str> {
    let mut best = *items.first()?;
    for &item in items {
        if item.len() > best.len() {
            best = item;
        }
    }
    Some(best)
}
```
The result borrows from the *strings*, not from the slice that lists them, so it stays valid after the slice (a `Vec` in the test) is gone. Had we written `items: &'a [&'a str]`, the test would not compile.
</details>

## Recap

- A **lifetime** is the span during which a reference is valid; every reference has one, and the compiler checks that it fits inside its owner's.
- Annotations (`'a`) **describe** relationships between inputs and outputs; they never extend how long data lives.
- Three **elision rules** fill in most signatures; E0106 appears when they cannot.
- A struct holding a reference declares `<'a>`, and the `impl` repeats it: `impl<'a> S<'a>`.
- Tie a result to the *data's* lifetime (`&'a T`) rather than to `&self` when it should outlive the struct or when you need several results at once (E0499).
- E0597 and E0515 mean a reference outlives its owner: copy out, restructure, or return an owned value.
- `'static` means "for the whole program"; reach for owned data, not `'static`, to silence an error.

## Go deeper

- [The Rust Book — 10.3 Validating References with Lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html) — the canonical lesson, with the same `longest` example and the elision rules.
- [Rust by Example — Lifetimes](https://doc.rust-lang.org/rust-by-example/scope/lifetime.html) — short runnable examples of explicit lifetimes, functions, structs and bounds.
- [Rust Reference — Lifetime elision](https://doc.rust-lang.org/reference/lifetime-elision.html) — the precise rules, including `'_` and trait objects.
- [Rust error index — E0597](https://doc.rust-lang.org/error_codes/E0597.html) — "value does not live long enough".
- [Rust error index — E0515](https://doc.rust-lang.org/error_codes/E0515.html) — returning a reference to a local variable.
- [Rust error index — E0106](https://doc.rust-lang.org/error_codes/E0106.html) — missing lifetime specifier.
- [Rust Nomicon — Lifetimes](https://doc.rust-lang.org/nomicon/lifetimes.html) — a deeper look at how the compiler reasons about lifetimes, for when you want the full model.

**Next:** [lesson 04 — Closures](04_closures.md).
