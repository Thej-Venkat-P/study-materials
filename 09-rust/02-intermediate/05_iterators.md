# Iterators — processing sequences lazily, without loops

**09 · Rust › Intermediate · Lesson 05** · ~75 min · Level: Core · Prerequisites: [Lesson 04 — Closures](04_closures.md), [Lesson 02 — Traits](02_traits.md), [Lesson 10 — Collections](../01-basics/10_collections.md) · updated: 2026-11-12

> **Run the example:** `cargo run -p examples --bin i05_iterators` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises iterators` · solutions in `code/solutions/src/iterators.rs` (`cargo test -p solutions`)

## What you'll learn

- Explain the **`Iterator` trait**: a type with a `next()` method that returns `Some(item)` or `None`.
- Tell **`iter()`, `iter_mut()` and `into_iter()`** apart and say what each yields.
- Build pipelines from **adapters** (`map`, `filter`, `enumerate`, `zip`, `take`, `skip`, `chain`, `flat_map`, `rev`, `windows`, `chunks`) and finish them with **consumers** (`collect`, `sum`, `count`, `fold`, `any`, `all`, `find`, `min_by_key`).
- Explain **laziness**: nothing happens until a consumer pulls items.
- **Implement your own iterator** and get all the adapters for free.
- Read the errors **E0382** (from `for`), **E0282/E0277** (from `collect`), **E0594** and the "unused `Map`" warning, and translate Python generators, `itertools` and comprehensions.

## Big picture

You process sequences constantly: sum the prices, keep the even numbers, find the first match, turn text into words. Lesson 05 of the basics showed `for` loops. An **iterator** is the more powerful idea behind them: a **conveyor belt** that hands you one item at a time. You attach stations to the belt (keep only the red ones, paint each one) and, at the end, something takes the finished items off (put them in a box, count them).

The key facts:

| Piece | Meaning | Example |
|---|---|---|
| **Source** | creates an iterator | `v.iter()`, `0..10`, `s.chars()` |
| **Adapter** | turns an iterator into another iterator; **lazy** | `map`, `filter`, `take` |
| **Consumer** | drives the iterator and produces a final value | `collect`, `sum`, `count` |

Two ideas make Rust iterators special. They are **lazy** (adapters do nothing until a consumer asks for items), and they are **zero-cost**: after optimisation, a chain such as `.filter(..).map(..).sum()` compiles to roughly the loop you would have written by hand — no allocation per step, no function-call overhead per item.

## 1. The `Iterator` trait

An iterator is any type that implements this trait from the standard library (the sketch leaves out the many provided methods):

```rust
trait Iterator {
    type Item;                         // the kind of thing it yields
    fn next(&mut self) -> Option<Self::Item>;
}
```

`type Item` is an **associated type**: each implementor names the one item type it yields. `next` returns `Some(item)` until the iterator is exhausted, then `None`. Calling it by hand shows what a `for` loop does behind the scenes:

```rust
let v = [10, 20, 30];
let mut it = v.iter();
println!("{:?} {:?} {:?} {:?}", it.next(), it.next(), it.next(), it.next());
```

```text
== 1. the Iterator trait: a next() that returns Some or None ==
  Some(10) Some(20) Some(30) None
```

**What just happened:** each `next()` moved the iterator forward one step — which is why `it` had to be `mut`. After the third item it reports `None`. A `for x in something` loop calls `IntoIterator::into_iter` on `something`, then calls `next()` until `None`. Every method in the rest of this lesson is a *provided method* of `Iterator`, written in terms of `next`.

## 2. `iter()`, `iter_mut()` and `into_iter()`

A collection can be walked three ways, and the difference is **what the items are** (ownership again, [lesson 06](../01-basics/06_ownership.md)):

| Method | Yields | Collection afterwards | `for` shorthand |
|---|---|---|---|
| `.iter()` | `&T` (shared references) | still usable | `for x in &v` |
| `.iter_mut()` | `&mut T` (mutable references) | usable once the loop ends | `for x in &mut v` |
| `.into_iter()` | `T` (owned values) | **consumed** | `for x in v` |

```rust
let mut nums = vec![1, 2, 3];
for n in nums.iter() { print!("read {n}"); }
for n in nums.iter_mut() { *n *= 10; }          // write through each &mut
let total: i32 = nums.into_iter().sum();        // consumes the vector
```

```text
== 2. iter, iter_mut, into_iter ==
  read 1  read 2  read 3
  after iter_mut: [10, 20, 30]
  into_iter + sum = 60
```

**What just happened:** `iter()` lent each element out for reading; `iter_mut()` lent each out for writing, and `*n *= 10` follows the reference; `into_iter()` took the whole `Vec`, after which `nums` is gone. The two classic mistakes are the matching errors:

```rust
let v = vec![1, 2, 3];
for x in v {            // `for x in v` calls v.into_iter(): v is moved
    println!("{x}");
}
println!("{}", v.len());
```

```text
error[E0382]: borrow of moved value: `v`
   --> i05_moved.rs:6:20
    |
  2 |     let v = vec![1, 2, 3];
    |         - move occurs because `v` has type `Vec<i32>`, which does not implement the `Copy` trait
  3 |     for x in v {
    |              - `v` moved due to this implicit call to `.into_iter()`
...
  6 |     println!("{}", v.len());
    |                    ^ value borrowed here after move
    |
note: the `for` loop is desugared into a call to `std::iter::IntoIterator::into_iter`, which takes ownership of the receiver `self`, which moves `v`
   --> ~/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/iter/traits/collect.rs:312:18
    |
312 |     fn into_iter(self) -> Self::IntoIter;
    |                  ^^^^
help: consider iterating over a slice of the `Vec<i32>`'s content to avoid moving into the `for` loop
    |
  3 |     for x in &v {
    |              +
```

**How to read it:** the compiler tells you exactly why `v` moved (the implicit `.into_iter()`) and the fix: `for x in &v`. The second mistake is writing through `iter()`:

```rust
let mut v = vec![1, 2, 3];
for x in v.iter() {
    *x += 1;
}
```

```text
error[E0594]: cannot assign to `*x`, which is behind a `&` reference
 --> i05_itermut.rs:4:9
  |
3 |     for x in v.iter() {
  |              -------- this iterator yields `&` references
4 |         *x += 1;
  |         ^^^^^^^ `x` is a `&` reference, so it cannot be written to
  |
help: use mutable method
  |
3 |     for x in v.iter_mut() {
  |                    ++++
```

**How to read it:** "this iterator yields `&` references" — the compiler points at `.iter()` as the cause and suggests `iter_mut()`.

## 3. Adapters: building a pipeline

An **adapter** takes an iterator and returns a new iterator. Here are the ones you will use daily, on `data = [1, 2, 3, 4, 5, 6]`:

```rust
let doubled: Vec<i32> = data.iter().map(|x| x * 2).collect();
let evens: Vec<&i32> = data.iter().filter(|x| *x % 2 == 0).collect();
for (i, c) in "abc".chars().enumerate() { print!("{i}:{c} "); }
let pairs: Vec<(&str, i32)> = names.iter().copied().zip(ages.iter().copied()).collect();
data.iter().skip(1).take(3).collect::<Vec<_>>();
(1..3).chain(10..12).collect::<Vec<_>>();
data.iter().rev().take(2).collect::<Vec<_>>();
words.iter().flat_map(|s| s.split(' ')).collect::<Vec<_>>();
data.windows(3).map(|w| w.iter().sum::<i32>()).collect::<Vec<_>>();
data.chunks(4).collect::<Vec<_>>();
```

```text
== 3. adapters ==
  map:    [2, 4, 6, 8, 10, 12]
  filter: [2, 4, 6]
  0:a  1:b  2:c
  zip:    [("Ann", 31), ("Bo", 27)]
  skip/take: [2, 3, 4]
  chain:  [1, 2, 10, 11]
  rev:    [6, 5]
  flat_map: ["hi", "there", "good", "day"]
  windows(3): [6, 9, 12, 15]
  chunks(4):  [[1, 2, 3, 4], [5, 6]]
```

**What just happened:**

| Adapter | What it does |
|---|---|
| `map(f)` | transforms each item |
| `filter(p)` | keeps items for which `p(&item)` is true (the closure sees a *reference* to each item, hence `*x`) |
| `enumerate()` | pairs each item with its index: `(0, 'a')`, `(1, 'b')`, ... |
| `zip(other)` | pairs items from two iterators; stops at the shorter one (`copied()` turns `&i32` into `i32`) |
| `skip(n)` / `take(n)` | drop the first `n` / keep only the first `n` |
| `chain(other)` | all of one, then all of the other |
| `rev()` | walks backwards (needs a double-ended iterator such as slices and ranges) |
| `flat_map(f)` | maps each item to *an iterator* and glues them end to end |
| `windows(n)` | **slice method**: overlapping views of `n` neighbours: `[1,2,3]`, `[2,3,4]`, ... |
| `chunks(n)` | **slice method**: non-overlapping pieces; the last may be shorter |

Notice the repeated `.collect::<Vec<_>>()`: `collect` is a *consumer* that builds a collection, and Rust needs to be told *which* collection. Leave that out and you get one of two errors:

```rust
let doubled = (1..4).map(|x| x * 2).collect();
println!("{}", doubled.len());
```

```text
error[E0282]: type annotations needed
 --> i05_collect.rs:2:9
  |
2 |     let doubled = (1..4).map(|x| x * 2).collect();
  |         ^^^^^^^
3 |     println!("{}", doubled.len());
  |                    ------- type must be known at this point
  |
help: consider giving `doubled` an explicit type
  |
2 |     let doubled: Vec<_> = (1..4).map(|x| x * 2).collect();
  |                ++++++++
```

**How to read it:** `collect` can build a `Vec`, a `String`, a `HashMap`, a `Result<Vec<_>, _>`, ... so you must say which, either with a type annotation (`let doubled: Vec<_>`) or the turbofish (`collect::<Vec<_>>()`). The `_` lets the compiler infer the element type. The second error occurs when the *item type* does not match what the collection stores:

```rust
let v: Vec<i32> = [1, 2, 3].iter().collect();
```

```text
error[E0277]: a value of type `Vec<i32>` cannot be built from an iterator over elements of type `&{integer}`
    --> i05_refs.rs:2:40
     |
   2 |     let v: Vec<i32> = [1, 2, 3].iter().collect();
     |                                        ^^^^^^^ value of type `Vec<i32>` cannot be built from `std::iter::Iterator<Item=&{integer}>`
     |
help: the trait `FromIterator<&{integer}>` is not implemented for `Vec<i32>`
      but trait `FromIterator<i32>` is implemented for it
     = help: for that trait implementation, expected `i32`, found `&{integer}`
note: the method call chain might not have had the expected associated types
    --> i05_refs.rs:2:33
     |
   2 |     let v: Vec<i32> = [1, 2, 3].iter().collect();
     |                       --------- ^^^^^^ `Iterator::Item` is `&{integer}` here
     |                       |
     |                       this expression has type `[{integer}; 3]`
```

(The real message continues with two `note:` lines that point into the standard library source; they are cut here.)

**How to read it:** `.iter()` yields `&i32`, not `i32`. Either collect into `Vec<&i32>`, or turn the references into values first with `.copied()` (for `Copy` types) or `.cloned()` — or use `.into_iter()` on an owned array.

## 4. Consumers: getting a result out

A **consumer** drives the iterator to completion (or until it has an answer) and returns something that is not an iterator:

```rust
data.iter().sum::<i32>();                                        // 21
data.iter().filter(|&&x| x > 2).count();                         // 4
data.iter().fold(String::new(), |acc, x| format!("{acc}{x}"));   // "123456"
data.iter().any(|&x| x > 5);   data.iter().all(|&x| x > 1);      // true / false
data.iter().find(|&&x| x * x > 10);                              // Some(4)
data.iter().position(|&x| x == 4);                               // Some(3)
data.iter().max();   data.iter().min_by_key(|&&x| (x - 4i32).abs());
```

```text
== 4. consumers ==
  sum     = 21
  count   = 4
  fold    = 123456
  any/all = true / false
  find    = Some(4)
  position = Some(3)
  max     = Some(6), min_by_key(|x| (x-4).abs()) = Some(4)
  collect into String: "abc", into HashMap: 2 entries
  collect into Result: Ok([1, 2, 3]) / is_err = true
```

**What just happened:**

- `sum` and `count` add up and count. `sum` needs the result type named (`sum::<i32>()` or `let total: i32 = …`).
- `fold(start, f)` is the general one: it carries an **accumulator** through the items — `f(acc, item)` returns the next accumulator. Here it builds the text `"123456"`. `sum` and `count` are special cases of `fold`.
- `any` and `all` **short-circuit**: `any` stops at the first `true`, `all` at the first `false`.
- `find(pred)` returns the first matching item as `Option`; `position` returns its *index*.
- `max`/`min` return `Option` (empty iterators have none); `min_by_key(f)` picks the item whose key `f(item)` is smallest — here the number closest to 4.
- `collect` is the most flexible consumer. The destination type decides what is built: a `String` from `&str` pieces, a `HashMap` from `(key, value)` pairs, and **a `Result<Vec<_>, _>` from an iterator of `Result`s** — it yields `Ok(vec)` when all succeeded, or the *first* `Err`, which is how you parse a whole list or fail early.

## 5. Laziness

Adapters build a *description* of work; **nothing runs until a consumer asks**. The closure below prints each time it runs, so we can watch:

```rust
let lazy = data.iter().map(|x| {
    println!("(mapping {x})");
    x * 2
});
println!("built the chain; nothing has run yet");
let first_two: Vec<i32> = lazy.take(2).collect();
println!("take(2) ran the closure only twice: {first_two:?}");

let squares_of_odds: Vec<u64> = (1u64..).filter(|n| n % 2 == 1).map(|n| n * n).take(4).collect();
```

```text
== 5. laziness ==
  built the chain; nothing has run yet
    (mapping 1)
    (mapping 2)
  take(2) ran the closure only twice: [2, 4]
  an infinite range is fine: [1, 9, 25, 49]
```

**What just happened:** building `lazy` printed nothing. Only `.collect()` pulled items, and `take(2)` stopped after two — items 3 to 6 were never even mapped. The same pull-based design lets you use an **infinite** range (`1u64..`): `take(4)` ends the pipeline after four odd squares. If you build an adapter and never consume it, the compiler warns you:

```rust
v.iter().map(|x| println!("saw {x}"));   // builds a Map, never runs it
```

```text
warning: unused `Map` that must be used
 --> i05_lazy.rs:3:5
  |
3 |     v.iter().map(|x| println!("saw {x}"));
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: iterators are lazy and do nothing unless consumed
  = note: `#[warn(unused_must_use)]` (part of `#[warn(unused)]`) on by default
help: use `let _ = ...` to ignore the resulting value
```

(A second warning, `map_unit_fn`, suggests `for_each` — right: for side effects only, use a `for` loop or `for_each`, not `map`.) Compare this with Python 2's `map`/`filter`, which built whole lists immediately; Rust iterators behave like Python 3's lazy `map` objects and generators.

```mermaid
sequenceDiagram
    participant C as collect (consumer)
    participant T as take 2
    participant M as map (adapter)
    participant S as data.iter (source)
    C->>T: next
    T->>M: next
    M->>S: next
    S-->>M: Some 1
    M-->>T: Some 2
    T-->>C: Some 2
    C->>T: next
    T->>M: next
    M->>S: next
    S-->>M: Some 2
    M-->>T: Some 4
    T-->>C: Some 4
    C->>T: next
    T-->>C: None, take is done and never asks map
```

**Reading the diagram:** the consumer pulls; each adapter asks the stage before it for one item and passes its own result back. Items travel through the *whole* chain one at a time (no intermediate list between stages), and `take` answers `None` the third time without waking the stages behind it. That one-item-at-a-time flow is why chains need no temporary storage.

## 6. Writing your own iterator

Implement `Iterator` for a struct: give it state, define `Item`, write `next`. Every adapter and consumer then works on it.

```rust
struct Countdown { n: u32 }

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.n == 0 {
            None
        } else {
            self.n -= 1;
            Some(self.n + 1)
        }
    }
}

println!("{:?}", Countdown { n: 3 }.collect::<Vec<_>>());
let s: u32 = Countdown { n: 5 }.zip(Countdown { n: 5 }.skip(1)).map(|(a, b)| a * b).sum();
for n in (Countdown { n: 3 }) { print!("T-{n} "); }
```

```text
== 6. a custom iterator ==
  Countdown(3): [3, 2, 1]
  adapters work on it too: sum of neighbour products = 40
  T-3  T-2  T-1
```

**What just happened:** `Countdown` stores its position in `n`; each `next` call moves it. By implementing one method we got `collect`, `zip`, `skip`, `map`, `sum` and `for` loops. The neighbour-product sum is `5·4 + 4·3 + 3·2 + 2·1 = 40`: the second countdown is skipped by one, so it runs one step ahead. This is the payoff of traits ([lesson 02](02_traits.md)): a small interface, a large toolbox. To make *your collection type* usable in `for x in &mine`, you implement the related trait `IntoIterator` — the "convert to an iterator" door that `for` actually calls.

## 7. Zero-cost: loop versus chain

```rust
let mut looped = 0;
for n in 1..=100 {
    if n % 3 == 0 { looped += n * n; }
}
let chained: i32 = (1..=100).filter(|n| n % 3 == 0).map(|n| n * n).sum();
```

```text
== 7. loop versus chain ==
  same answer: 112761 == 112761: true
```

**What just happened:** both compute the sum of the squares of multiples of 3 up to 100. The chain is not slower: each adapter is a small generic struct, each closure a zero-size type ([lesson 04](04_closures.md)), and the compiler monomorphises and inlines the whole thing into a single loop. The Rust Book's iterator chapter reports the same on its own benchmark. Reach for chains when they read better; fall back on `for` when you need `break`, `continue` or complex mutation. Timings depend on your machine, so measure (the lesson on testing and tooling covers benchmarks) before optimising either form.

## From Python

Python has three tools for this job: **comprehensions** (build a whole list), **generators** (lazy, written with `yield`), and the **`itertools`** module. Rust's iterators are the single answer to all three.

```python
# comprehension: eager, builds the full list
squares = [x * x for x in range(1, 6) if x % 2 == 1]      # [1, 9, 25]

# generator expression: lazy, like a Rust iterator chain
total = sum(x * x for x in range(1, 6) if x % 2 == 1)     # 35

# generator function with yield
def countdown(n):
    while n > 0:
        yield n
        n -= 1
```

```rust
let squares: Vec<i32> = (1..6).filter(|x| x % 2 == 1).map(|x| x * x).collect();   // [1, 9, 25]
let total: i32 = (1..6).filter(|x| x % 2 == 1).map(|x| x * x).sum();                // 35
// the generator becomes a struct with next(), as in section 6 (Countdown)
```

| Python | Rust |
|---|---|
| `[f(x) for x in xs if p(x)]` | `xs.iter().filter(p).map(f).collect::<Vec<_>>()` |
| generator expression `(f(x) for x in xs)` | `xs.iter().map(f)` (lazy until consumed) |
| `def gen(): yield …` | a struct implementing `Iterator` (a `yield`-style generator syntax was not part of stable Rust when this was written, November 2026; check its status before relying on that) |
| `next(it)` / `StopIteration` | `it.next()` returning `Some(x)` / `None` |
| `enumerate`, `zip`, `reversed` | `.enumerate()`, `.zip()`, `.rev()` |
| `itertools.chain` / `islice` | `.chain()` / `.skip(a).take(b)` |
| `itertools.takewhile` / `accumulate` | `.take_while()` / `.scan()` |
| `sum`, `min`, `max`, `any`, `all`, `len(list(...))` | `.sum()`, `.min()`, `.max()`, `.any()`, `.all()`, `.count()` |
| `sorted(xs, key=f)` | collect into a `Vec`, then `.sort_by_key(f)` (sorting is a method of slices, not of iterators) |
| `dict(zip(keys, values))` | `.zip(..).collect::<HashMap<_, _>>()` |
| a list in memory | the iterator is the *recipe*, `collect` builds the list |
| exhausting a generator twice gives nothing | same: an exhausted iterator keeps returning `None` |
| each step is a Python function call | each step is inlined machine code |

The mental-model shift: in Python the lazy pipeline (generator) and the eager one (list comprehension) are different syntaxes, and both pay interpreter overhead per item. In Rust there is one pipeline style, lazy by default, with `collect` as the explicit "now build the list" step, and it compiles to a plain loop. And because items can be `&T`, `&mut T` or `T`, you must always know *which* — `iter`, `iter_mut` or `into_iter` — which is Python's "does this copy the list or share it?" question made visible.

## Visualize it

```mermaid
flowchart LR
    S["Source<br/>v.iter()"] --> F["Adapter<br/>filter even"]
    F --> M["Adapter<br/>map square"]
    M --> T["Adapter<br/>take 3"]
    T --> C["Consumer<br/>collect to Vec"]
    C --> R["Vec: the finished list"]
    style S fill:#e0f0ff,stroke:#3377cc
    style C fill:#ffe9d0,stroke:#cc7700
```

**Reading the diagram:** the blue source and the orange consumer are the only two places where something actually *happens*. Everything in between is a recipe. Data flows left to right, one item at a time, but the *pulling* (the sequence diagram above) flows right to left. If you remove the consumer, nothing runs; if you move `take` earlier, fewer items reach the later stages.

## Common mistakes

- **Forgetting the consumer.** `v.iter().map(...)` alone does nothing (the "unused `Map`" warning). End the chain with `collect`, `sum`, `for_each` or a `for` loop.
- **Using `for x in v` and then using `v` (E0382).** `for x in v` consumes the vector. Write `for x in &v` (or `&mut v`).
- **Writing through `.iter()` (E0594).** It yields `&T`. Use `.iter_mut()` and `*x`.
- **Collecting without naming the type (E0282).** Add `Vec<_>`, or the turbofish `collect::<Vec<_>>()`.
- **Collecting `&T` into a `Vec<T>` (E0277).** Add `.copied()` or `.cloned()`, or collect into `Vec<&T>`.
- **Forgetting that `filter`'s closure receives a reference.** For `iter()` over `i32` the closure gets `&&i32`: write `|&&x| x > 2` or `|x| **x > 2`. `map`'s closure on `iter()` gets `&i32`, which operators like `*` handle for you.
- **Using `map` for side effects.** The closure never runs without a consumer, and `map` is for *values*. Use a `for` loop or `for_each`.
- **Cloning to a `Vec` between every step.** `v.iter().map(..).collect::<Vec<_>>().iter().filter(..)` allocates for nothing. Chain the adapters and collect once at the end.
- **Calling `sum()` without a type.** `let s = v.iter().sum();` cannot infer the type; write `let s: i32 = …` or `sum::<i32>()`.

## Interview corner

**Q1. What is an iterator in Rust, and what does `next` return?**

<details><summary>Answer</summary>

Any type implementing `Iterator`, which has an associated `Item` type and a method `next(&mut self) -> Option<Self::Item>`. It returns `Some(item)` for each element and `None` when exhausted. All adapter and consumer methods are provided on top of `next`.
</details>

**Q2. What is the difference between `iter()`, `iter_mut()` and `into_iter()`?**

<details><summary>Answer</summary>

`iter()` yields shared references `&T`, `iter_mut()` yields `&mut T`, and `into_iter()` on the collection itself yields owned `T` and consumes the collection. `for x in &v`, `&mut v` and `v` call the corresponding form through the `IntoIterator` trait.
</details>

**Q3. What does "iterators are lazy" mean? Give a consequence.**

<details><summary>Answer</summary>

Adapters such as `map` and `filter` only wrap the previous iterator; no item is processed until a consumer calls `next`. Consequences: an unconsumed chain does nothing (hence the `must_use` warning), infinite iterators are usable with `take`, and `take(n)` or `find` avoid processing the rest.
</details>

**Q4. What are the differences between `map`, `filter`, `filter_map` and `flat_map`?**

<details><summary>Answer</summary>

`map` transforms each item one-to-one; `filter` keeps items satisfying a predicate; `filter_map` maps to `Option` and drops the `None`s (map and filter in one step); `flat_map` maps each item to an iterator and flattens the results end to end, so it is one-to-many.
</details>

**Q5. How does `collect` know what to build, and how do you collect a list of `Result`s?**

<details><summary>Answer</summary>

It is generic over any type implementing `FromIterator`, selected by the annotated or turbofished destination type: `Vec<_>`, `String`, `HashMap<_, _>`, and so on. Collecting an iterator of `Result<T, E>` into `Result<Vec<T>, E>` yields `Ok(vec)` if every item is `Ok`, otherwise the first `Err` (and stops there). `Option` works the same way.
</details>

**Q6. Are iterator chains slower than hand-written loops?**

<details><summary>Answer</summary>

No: adapters are generic structs and closures are zero-sized types, so the compiler monomorphises and inlines the whole chain into one loop without intermediate allocations (the Rust Book calls this a zero-cost abstraction). Bounds checks can even be removed because the iterator knows the length. Measure rather than assume for a particular program.
</details>

**Q7. How would you write the Python generator `def countdown(n)` in Rust?**

<details><summary>Answer</summary>

As a struct holding the state (`n`) that implements `Iterator`, with `next` returning `Some` and updating the state, or `None` at the end. As of this writing (November 2026) stable Rust has no `yield` syntax for generators, but closures and adapters (`std::iter::from_fn`, `successors`) can express small cases without a named struct.
</details>

## Exercises

Open `09-rust/code/exercises/src/iterators.rs`, replace each `todo!()`, then run `cargo test -p exercises iterators` (from `09-rust/code`) until all five tests pass. Each fails with "not yet implemented" until you write it. Reference solutions are in `09-rust/code/solutions/src/iterators.rs`.

### Exercise 1 — sum of squares of evens (easy)

`sum_of_squares_of_evens(nums: &[i32]) -> i32`: filter the even numbers, square them, add them up. Use one iterator chain, no `mut` variable.

<details><summary>Solution</summary>

```rust
pub fn sum_of_squares_of_evens(nums: &[i32]) -> i32 {
    nums.iter().filter(|&&n| n % 2 == 0).map(|&n| n * n).sum()
}
```
`iter()` yields `&i32`; `filter` hands its closure a `&&i32`, so the pattern `|&&n|` unpacks both layers. `sum` returns `i32` because that is the function's return type. For `-2` and `2`, `n % 2 == 0` holds for negatives too.
</details>

### Exercise 2 — initials (easy)

`initials(names: &[&str]) -> String`: the upper-case first letter of each name, joined into one `String`. Empty names contribute nothing: `["Alan", "", "turing"]` gives `"AT"`.

<details><summary>Solution</summary>

```rust
pub fn initials(names: &[&str]) -> String {
    names
        .iter()
        .filter_map(|name| name.chars().next())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}
```
`name.chars().next()` is an `Option<char>`: `None` for an empty name. `filter_map` keeps the `Some` values (unwrapped) and drops the rest. `collect` builds a `String` because that is the return type.
</details>

### Exercise 3 — rising pairs (medium)

`increasing_pairs(nums: &[i32]) -> usize`: how many neighbouring pairs satisfy `second > first`? `[1, 1, 2, 1, 5]` has two (`1 → 2` and `1 → 5`). Use `windows`.

<details><summary>Solution</summary>

```rust
pub fn increasing_pairs(nums: &[i32]) -> usize {
    nums.windows(2).filter(|pair| pair[1] > pair[0]).count()
}
```
`windows(2)` yields overlapping slices of length 2 (none at all if the input has fewer than two items, so `[7]` and `[]` give 0 without special cases). The closure receives a `&&[i32]`; indexing auto-dereferences.
</details>

### Exercise 4 — your own iterator: Fibonacci (medium)

Implement `Iterator for Fib` (`Item = u64`) yielding 0, 1, 1, 2, 3, 5, 8, ... forever, and `Fib::new()`. The tests use `take`, `filter`, `sum` and `nth` on your iterator.

<details><summary>Solution</summary>

```rust
impl Fib {
    pub fn new() -> Fib {
        Fib { a: 0, b: 1 }
    }
}

impl Iterator for Fib {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let current = self.a;
        self.a = self.b;
        self.b += current;
        Some(current)
    }
}
```
The state is the pair `(a, b)`; each call returns `a` and shifts the pair to `(b, a + b)`. The iterator never returns `None`, so callers must bound it with `take` (it would overflow `u64` after about 93 terms). The solution file also adds `impl Default for Fib`, which clippy asks for next to a no-argument `new`.
</details>

### Exercise 5 — word frequencies (hard)

`word_frequencies(text: &str) -> Vec<(String, usize)>`: split on whitespace, lower-case each word and trim punctuation from both ends (`str::trim_matches` with `|c: char| !c.is_alphanumeric()`), skip empty results, count with a `HashMap`, then return `(word, count)` pairs sorted by count **descending**, ties by word **ascending**.

<details><summary>Solution</summary>

```rust
pub fn word_frequencies(text: &str) -> Vec<(String, usize)> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
        if !word.is_empty() {
            *counts.entry(word).or_insert(0) += 1;
        }
    }
    let mut pairs: Vec<(String, usize)> = counts.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    pairs
}
```
`entry(...).or_insert(0)` gives a `&mut usize` to bump ([lesson 10](../01-basics/10_collections.md)). `into_iter().collect()` turns the map into a `Vec` of pairs, whose order is arbitrary — so the sort is essential. `b.1.cmp(&a.1)` reverses the comparison for descending counts, and `.then(...)` breaks ties alphabetically. (Add `use std::collections::HashMap;` at the top of your file.)
</details>

## Recap

- An **iterator** has a `next()` returning `Some(item)` or `None`; `for` loops call it for you.
- `iter()` yields `&T`, `iter_mut()` yields `&mut T`, `into_iter()` yields `T` and consumes the collection.
- **Adapters** (`map`, `filter`, `enumerate`, `zip`, `take`, `skip`, `chain`, `flat_map`, `rev`; `windows` and `chunks` on slices) are lazy; **consumers** (`collect`, `sum`, `count`, `fold`, `any`, `all`, `find`, `min_by_key`) run the pipeline.
- Nothing happens without a consumer, and `take`/`find`/`any` stop early, so infinite iterators are fine.
- `collect` needs the destination type (`Vec<_>`, `String`, `HashMap`, `Result<Vec<_>, _>`); mismatches give E0282 or E0277.
- Implement `Iterator` for your own struct and every adapter works on it.
- Chains compile to plain loops: no overhead compared with hand-written code, no intermediate lists.
- Python's comprehensions, generator expressions and `itertools` all map onto this one mechanism.

## Go deeper

- [The Rust Book — 13.2 Processing a Series of Items with Iterators](https://doc.rust-lang.org/book/ch13-02-iterators.html) — the canonical lesson: `next`, adapters, consumers and closures that capture.
- [The Rust Book — 13.4 Comparing Performance: Loops vs. Iterators](https://doc.rust-lang.org/book/ch13-04-performance.html) — the benchmark and the zero-cost argument.
- [Rust by Example — Iterators](https://doc.rust-lang.org/rust-by-example/trait/iter.html) — implementing `Iterator` for your own type, with runnable code.
- [std docs — `std::iter`](https://doc.rust-lang.org/std/iter/index.html) — the module overview: the three iteration forms, laziness, infinite iterators.
- [std docs — the `Iterator` trait](https://doc.rust-lang.org/std/iter/trait.Iterator.html) — every adapter and consumer with examples; the page to keep open.
- [std docs — `slice::windows`](https://doc.rust-lang.org/std/primitive.slice.html#method.windows) — overlapping windows and `chunks`, which the lesson uses.
- [Python docs — itertools](https://docs.python.org/3/library/itertools.html) — the Python counterpart, for the translation table.

**Next:** [lesson 06 — Smart pointers and interior mutability](06_smart_pointers_and_interior_mutability.md).
