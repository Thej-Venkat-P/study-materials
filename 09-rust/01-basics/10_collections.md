# Collections — Vec, String, HashMap and friends

**09 · Rust › Basics · Lesson 10** · ~75 min · Level: Core · Prerequisites: [Lesson 06 — Ownership](06_ownership.md), [Lesson 07 — References and borrowing](07_references_and_borrowing.md), [Lesson 09 — Enums and pattern matching](09_enums_and_pattern_matching.md) · updated: 2026-11-12

> **Run the example:** `cargo run -p examples --bin 10_collections` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises collections` · solutions in `code/solutions/src/collections.rs` (`cargo test -p solutions`)

## What you'll learn

- Create, grow, index and loop over a `Vec<T>`, and pick between borrowing, mutating and consuming loops.
- Explain why a `String` is UTF-8 **bytes**, why `s[0]` doesn't compile, and how to work with characters instead.
- Use `HashMap<K, V>`: insert, look up, and update with the **entry API**.
- Recognise `HashSet`, `BTreeMap`, `VecDeque` and `BinaryHeap` and choose between them.
- Read the errors for string indexing (**E0277**), mutation while iterating (**E0502**) and use after a consuming loop (**E0382**).
- Map Python's `list`, `str`, `dict`, `set`, `deque` and `heapq` onto their Rust equivalents.

## Big picture

Arrays ([lesson 03](03_compound_types_and_strings_intro.md)) have a fixed length known at compile time. Most programs need containers that **grow**, and Rust's standard library provides them. Their contents live on the **heap** ([lesson 06](06_ownership.md)), and each collection **owns** its items: dropping the collection drops every item.

An analogy: arrays are an **egg carton** (fixed slots). A `Vec` is a **bookshelf you can extend**; a `String` is a **bookshelf of letters**, with a twist about what "a letter" is; a `HashMap` is a **filing cabinet with labelled folders**.

| Rust | Python | Order | Lookup |
|---|---|---|---|
| `Vec<T>` | `list` | insertion | by position, O(1) |
| `String` / `&str` | `str` | insertion (UTF-8 bytes) | by byte range |
| `HashMap<K, V>` | `dict` | **unspecified** | by key, O(1) on average |
| `HashSet<T>` | `set` | unspecified | membership, O(1) on average |
| `BTreeMap<K, V>`, `BTreeSet<T>` | `sortedcontainers.SortedDict` / `SortedSet` (not in the standard library) | **sorted by key** | O(log n) |
| `VecDeque<T>` | `collections.deque` | insertion | both ends O(1) |
| `BinaryHeap<T>` | `heapq` (a *min*-heap on a list) | heap order | peek O(1), push/pop O(log n) |

## 1. `Vec<T>`: the growable list

`Vec<T>` stores items of **one type `T`** next to each other on the heap, like an array that can grow. It is the collection you reach for first.

```rust
let mut v: Vec<i32> = Vec::new();
v.push(10);
v.push(20);
v.push(30);
let mut w = vec![1, 2, 3];   // the vec! macro builds one from literals
w.extend([4, 5]);
println!("{}", v[1]);        // index: panics if out of range
println!("{:?}", v.get(7));  // get: returns an Option instead
println!("{:?}", v.pop());   // removes and returns the last item
v.insert(0, 5);
v.remove(1);
println!("{:?}", &w[1..3]);  // a slice (lesson 07)
```

```text
== 1. Vec<T>: a growable list ==
  v = [10, 20, 30], w = [1, 2, 3, 4, 5], len = 5
  v[1] = 20
  v.get(7) = None (get returns an Option)
  pop = Some(30), now [10, 20]
  after insert(0, 5) and remove(1): [5, 20]
  slice w[1..3] = [2, 3]
```

**What just happened:** `Vec::new()` creates an empty vector; the element type is inferred from the first `push` (here also written out). `v[i]` is the quick way to read and **panics** if `i` is out of range; `v.get(i)` returns `Option<&T>` ([lesson 09](09_enums_and_pattern_matching.md)), which is what you want for untrusted indices. `insert(0, 5)` puts 5 at the front and shifts everything right (O(n)); `remove(1)` then removed the 10, so the result is `[5, 20]`. A `Vec` is three words on the stack — pointer, length, capacity — just like `String` in [lesson 06](06_ownership.md); when the capacity is used up, `push` allocates a bigger buffer and moves the items over.

The panic for a bad index looks like this (a real run):

```text
thread 'main' panicked at l10_oob.rs:4:21:
index out of bounds: the len is 3 but the index is 5
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

(The thread id Rust prints after `'main'` is omitted.) **How to read it:** a *panic* stops the program ([lesson 11](11_error_handling.md)) and says where and why. It is not an exception you can quietly ignore; prefer `.get()` when the index may be wrong.

## 2. Looping: borrow, mutate or consume

Because the vector owns its items, a loop must decide what it does with them. This is lessons 06 and 07 again:

| Loop | Each item is | The vector afterwards |
|---|---|---|
| `for n in &v` | `&T`: read only | still yours |
| `for n in &mut v` | `&mut T`: may change | still yours, changed |
| `for n in v` | `T`: moved out | **consumed**, gone |

```rust
let mut nums = vec![1, 2, 3];
for n in &nums { print!("read {n} "); }
for n in &mut nums { *n *= 10; }
let mut total = 0;
for n in nums { total += n; }   // nums moved into the loop
```

```text
== 2. three ways to loop over a Vec ==
  read 1  read 2  read 3
  after &mut loop: [10, 20, 30]
  total = 60 (nums is gone)
```

If you use a vector after the consuming form with a non-`Copy` item type, you get the move error from [lesson 06](06_ownership.md):

```text
error[E0382]: borrow of moved value: `names`
   --> l10_consumed.rs:6:20
    |
  2 |     let names = vec![String::from("a"), String::from("b")];
    |         ----- move occurs because `names` has type `Vec<String>`, which does not implement the `Copy` trait
  3 |     for n in names {
    |              ----- `names` moved due to this implicit call to `.into_iter()`
...
  6 |     println!("{}", names.len());
    |                    ^^^^^ value borrowed here after move
    |
...
help: consider iterating over a slice of the `Vec<String>`'s content to avoid moving into the `for` loop
    |
  3 |     for n in &names {
    |              +
```

**How to read it:** the `for` loop quietly calls `.into_iter()`, which takes ownership; the `help:` says to loop over `&names` instead. (A `note:` into the standard library's source is cut at the `...`.) And mutating the vector while borrowing it for a loop is the rule from [lesson 07](07_references_and_borrowing.md):

```text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
 --> l10_iter_push.rs:5:13
  |
3 |       for x in &v {
  |       -        --
  |       |        |
  |       |        immutable borrow occurs here
  |  _____|        immutable borrow later used here
  | |
4 | |         if *x == 2 {
5 | |             v.push(99);
  | |             ^^^^^^^^^^ mutable borrow occurs here
6 | |         }
7 | |     }
  | |_____- this for loop borrows `v` immutably, preventing mutation within its body
  |
  = help: consider using an index-based loop instead, or collecting modifications into a separate collection
```

**How to read it:** the loop holds a shared borrow for its whole body, so `push` clashes with it. This is the compiler stopping the "change the list while looping over it" bug. Collect changes in a second vector and apply them afterwards.

## 3. `String` is UTF-8 bytes

A `String` is a `Vec<u8>` that is guaranteed to hold valid **UTF-8**: each character takes between 1 and 4 bytes (ASCII letters take 1; `é` takes 2; many Asian characters 3; emoji 4). So "the length" and "the 2nd character" are not the same as in Python, where a `str` is a sequence of Unicode code points.

```rust
let s = String::from("héllo");
println!("{} bytes, {} chars", s.len(), s.chars().count());
println!("{:?}", s.bytes().collect::<Vec<u8>>());
for (i, c) in s.char_indices() { print!("[{i}]={c} "); }
println!("{:?} {:?}", &s[0..1], &s[1..3]);
println!("{:?}", s.chars().nth(1));
```

```text
== 3. String is UTF-8 bytes: len() counts bytes ==
  s = héllo, len() = 6 bytes, chars = 5
  bytes: [104, 195, 169, 108, 108, 111]
  [0]=h  [1]=é  [3]=l  [4]=l  [5]=o
  &s[0..1] = "h", &s[1..3] = "é"
  nth char: Some('é')
  rust! and héllo
  upper = HÉLLO, contains("ll") = true
  split: ["a", "b", "", "c"]
```

```mermaid
flowchart LR
    subgraph bytes["bytes of the string héllo"]
        b0["0: 104 = h"]
        b1["1: 195"]
        b2["2: 169"]
        b3["3: 108 = l"]
        b4["4: 108 = l"]
        b5["5: 111 = o"]
    end
    c1["char é"]
    b1 --- c1
    b2 --- c1
```

**What just happened:** `é` is stored as the two bytes `195, 169`, so `len()` is 6 while there are 5 characters, and the next `l` starts at byte **3**, not 2 (see `char_indices`). Slicing takes **byte** ranges: `&s[0..1]` is `"h"` and `&s[1..3]` is exactly the two bytes of `é`. `chars()` walks characters, `.nth(1)` is the second one; it costs O(n) because Rust must decode from the start. (A "character" here is a Unicode scalar value; some things humans see as one letter, like a flag emoji or `e` plus a combining accent, are several of them — the text-deep-dive lesson of the intermediate section.)

Rust therefore **refuses to index a string by position**, since `s[0]` could mean "byte 0" or "char 0" and would hide a cost:

```rust
let s = String::from("hello");
let c = s[0];
```

```text
error[E0277]: the type `str` cannot be indexed by `{integer}`
   --> l10_str_index.rs:3:15
    |
  3 |     let c = s[0];
    |               ^ string indices are ranges of `usize`
    |
    = help: the trait `SliceIndex<str>` is not implemented for `{integer}`
    = note: you can use `.chars().nth()` or `.bytes().nth()`
            for more information, see chapter 8 in The Book: <https://doc.rust-lang.org/book/ch08-02-strings.html#indexing-into-strings>
```

(More `help:` lines that point into the standard library are cut.) **How to read it:** "string indices are ranges" — you may write `&s[0..1]` but not `s[0]`. The `note:` offers the real choices: `.chars().nth(i)` for characters, `.bytes().nth(i)` for bytes. And a byte range that cuts a character in half **panics** at run time (real output):

```text
thread 'main' panicked at l10_boundary.rs:3:18:
end byte index 2 is not a char boundary; it is inside 'é' (bytes 1..3 of string)
```

Useful `String` / `&str` methods used above: `push` (one `char`), `push_str` (a `&str`), `format!` (build a new `String`), `to_uppercase`, `contains`, `split`, `trim`. Plain `&str` is a borrowed slice of a `String` or of a literal baked into the program ([lesson 03](03_compound_types_and_strings_intro.md)).

## 4. `HashMap<K, V>`

A **hash map** stores key → value pairs and finds a value by its key in O(1) on average. Keys must be hashable and comparable (`Hash + Eq`): integers, `String`s, `char`, tuples of those, and so on — but not `f64`.

```rust
use std::collections::HashMap;

let mut ages: HashMap<String, u32> = HashMap::new();
ages.insert(String::from("asha"), 30);
ages.insert(String::from("ben"), 25);
let old = ages.insert(String::from("asha"), 31);   // replaces, returns the old value
println!("{old:?} {:?} {:?}", ages.get("asha"), ages.get("zed"));
```

```text
== 4. HashMap<K, V> ==
  insert returned Some(30); asha = Some(31), zed = None
  contains_key(ben) = true, len = 2
  keys (sorted) = ["asha", "ben"]
```

**What just happened:** `insert` returns the old value as an `Option` (`Some(30)` because `asha` already existed). `get` returns `Option<&V>`: `None` instead of Python's `KeyError`. `ages.get("asha")` takes a `&str` although the keys are `String`s, thanks to borrowing conversions. The map **owns** its keys and values: inserting a `String` moves it in ([lesson 06](06_ownership.md)). Iteration order is **unspecified** — it changes between runs on purpose, to resist hash-flooding attacks — so the example collects and `sort`s the keys before printing. Never depend on `HashMap` order; use `BTreeMap` for sorted output.

Indexing with `map["key"]` also exists but panics when the key is absent; use `get`.

## 5. The entry API: update-or-insert in one step

The most common map operation is "if the key is absent, insert a default; then change the value". `entry` does it with a single lookup:

```rust
let text = "the cat and the hat and the bat";
let mut counts: HashMap<&str, i32> = HashMap::new();
for word in text.split_whitespace() {
    *counts.entry(word).or_insert(0) += 1;
}
```

`entry(word)` returns an `Entry` — "the slot for this key, occupied or vacant". `.or_insert(0)` fills a vacant slot with 0 and returns `&mut i32` pointing at the value either way, and `*… += 1` increments through the reference ([lesson 07](07_references_and_borrowing.md)). The example then turns the map into a sorted vector:

```text
== 5. the entry API: count words ==
  [("the", 3), ("and", 2), ("bat", 1), ("cat", 1), ("hat", 1)]
  grouped by length: {3: ["fig"], 4: ["kiwi", "pear", "plum", "date"], 5: ["apple"]}
```

**What just happened:** `sort_by` ordered by count descending, then by word, so the output is deterministic. The second line used the same idea for a `BTreeMap<usize, Vec<&str>>`: `entry(len).or_default().push(word)` creates an empty `Vec` for a new length, then appends. A `BTreeMap` prints its keys in sorted order.

## 6. Other collections

```rust
let unique: HashSet<i32> = [3, 1, 3, 2, 1].into_iter().collect();   // a set drops duplicates
let mut queue: VecDeque<&str> = VecDeque::new();
queue.push_back("first");
queue.push_back("second");
queue.push_front("zeroth");
let mut heap = BinaryHeap::from([5, 1, 8, 3]);
let mut min_heap = BinaryHeap::new();
for x in [5, 1, 8, 3] { min_heap.push(Reverse(x)); }
```

```text
== 6. other collections ==
  HashSet of [3,1,3,2,1] -> [1, 2, 3] (3 items)
  VecDeque pop_front = Some("zeroth"), then ["first", "second"]
  BinaryHeap (max-heap) pops Some(8), then Some(5)
  min-heap via Reverse pops Some(1)
```

**What just happened:** a `HashSet` keeps one copy of each value. A `VecDeque` is a **double-ended queue**: both `push_front` and `pop_front` are O(1), unlike `Vec::remove(0)` which is O(n). A `BinaryHeap` is a **max-heap**: `pop` returns the *largest*. Python's `heapq` is the opposite, a min-heap. To get min-heap behaviour wrap items in `std::cmp::Reverse`, which flips the comparison.

```mermaid
flowchart TD
    Q{"What do you need?"}
    Q -->|"an ordered list"| A["Vec"]
    Q -->|"key to value"| B{"sorted keys?"}
    B -->|"no"| H["HashMap"]
    B -->|"yes"| T["BTreeMap"]
    Q -->|"unique items"| S["HashSet or BTreeSet"]
    Q -->|"queue at both ends"| D["VecDeque"]
    Q -->|"always the largest next"| P["BinaryHeap"]
```

## From Python

```python
nums = [10, 20, 30]
nums.append(40)
print(nums[1], nums[-1])        # negative indices work
s = "héllo"
print(len(s), s[1], s[1:3])     # 5 é él: indexed by characters
ages = {"asha": 30}
ages["ben"] = 25
print(ages.get("zed"))          # None
counts = {}
for w in "a b a".split():
    counts[w] = counts.get(w, 0) + 1     # or defaultdict / Counter
```

```rust
let mut nums = vec![10, 20, 30];
nums.push(40);
println!("{} {}", nums[1], nums[nums.len() - 1]);   // no negative indices; or nums.last()
let s = "héllo";
println!("{} {:?} {}", s.chars().count(), s.chars().nth(1), &s[0..3]);   // chars vs bytes
let mut ages = HashMap::new();
ages.insert("asha", 30);
ages.insert("ben", 25);
println!("{:?}", ages.get("zed"));                  // None
let mut counts = HashMap::new();
for w in "a b a".split_whitespace() {
    *counts.entry(w).or_insert(0) += 1;             // Counter / defaultdict
}
```

| Python | Rust |
|---|---|
| `lst.append(x)`, `lst.pop()` | `v.push(x)`, `v.pop()` (returns `Option`) |
| `lst[-1]` | `v.last()` (an `Option`) — there are no negative indices |
| `lst[1:3]` (copies) | `&v[1..3]` (a borrowed view) |
| `lst` holds mixed types | one type `T` per `Vec<T>` (use an enum to mix) |
| `len(s)` counts code points | `s.chars().count()`; `s.len()` counts **bytes** |
| `s[i]` | not allowed; `s.chars().nth(i)` or a byte range |
| `d[k]` raises `KeyError`; `d.get(k)` gives `None` | `m[&k]` panics; `m.get(&k)` gives `Option<&V>` |
| `defaultdict(int)`, `Counter` | `*m.entry(k).or_insert(0) += 1` |
| `dict` keeps insertion order (3.7+) | `HashMap` order is unspecified; `BTreeMap` is sorted |
| `deque` | `VecDeque` |
| `heapq` (min-heap) | `BinaryHeap` (**max**-heap; `Reverse` for min) |
| `SortedDict` (a third-party package) | `BTreeMap` (standard library) |
| iteration yields references to shared objects | `&v` / `&mut v` / `v`: borrow, mutate or consume |

The mental-model shift: Python collections hold *references* to objects, so they share freely and iteration is always "safe" until it surprises you. Rust collections **own** their items, so every loop states whether it borrows, mutates or consumes, and strings admit that "a character" is a variable number of bytes.

## Visualize it

```mermaid
flowchart LR
    subgraph stack["Stack: v (Vec)"]
        p["ptr"]
        l["len = 3"]
        c["cap = 4"]
    end
    subgraph heap["Heap buffer (capacity 4)"]
        i0["10"]
        i1["20"]
        i2["30"]
        i3["unused"]
    end
    p --> i0
```

**Reading the diagram:** a `Vec` is a small header on the stack and one buffer on the heap, with spare room (`cap` > `len`). `push` writes into the spare room and bumps `len`; when `len == cap` the vector allocates a larger buffer (typically double), copies the items, and frees the old one — which is exactly why E0502 refuses to let you hold `&v[0]` across a `push`: the reference would then point into the freed buffer. `Vec::with_capacity(n)` reserves space up front to avoid repeated reallocation. `String` is the same picture with bytes in the buffer.

Complexity in one table:

| Operation | `Vec` | `VecDeque` | `HashMap` | `BTreeMap` | `BinaryHeap` |
|---|---|---|---|---|---|
| push / insert at the end | O(1) amortised | O(1) amortised | O(1) average | O(log n) | O(log n) |
| index / lookup | O(1) | O(1) | O(1) average | O(log n) | peek largest O(1) |
| remove from the front | O(n) | O(1) | n/a | n/a | pop largest O(log n) |
| iterate in order | insertion | insertion | unspecified | sorted | not sorted |

## Common mistakes

- **Indexing a string with `s[i]` (E0277).** Strings are bytes, not characters. Use `.chars().nth(i)`, a byte range `&s[a..b]` on boundaries you know, or iterate with `.chars()`.
- **Slicing a string in the middle of a character.** It panics. Use `char_indices()` to find valid boundaries.
- **Using `s.len()` as a character count.** It is the byte count. Use `.chars().count()`.
- **Pushing to a vector while looping over it (E0502).** Collect the changes in another vector and apply them after the loop.
- **Using a vector after `for x in v` (E0382).** The loop consumed it. Loop over `&v`.
- **Trusting `v[i]` or `map[&k]` with untrusted input.** They panic. Use `.get()` and handle the `None`.
- **Printing a `HashMap` and expecting a stable order.** It is unspecified and varies per run. Sort the keys or use `BTreeMap`.
- **`pop()` on a `BinaryHeap` expecting the smallest.** It's a max-heap; wrap items in `Reverse`.
- **Calling `remove(0)` in a loop.** It is O(n) per call; use a `VecDeque`, or `drain`/`retain` on the `Vec`.

## Interview corner

**Q1. Why can't you index a Rust `String` with an integer?**

<details><summary>Answer</summary>

A `String` is UTF-8: characters occupy 1 to 4 bytes, so byte `i` is not necessarily the `i`-th character, and finding the `i`-th character is O(n). Rust refuses the ambiguous, misleading `s[i]` (E0277) and makes you choose: byte ranges (`&s[a..b]`, which panic if they cut a character) or `chars()` / `char_indices()` for characters.
</details>

**Q2. What is the difference between `len()` and `chars().count()` on a string?**

<details><summary>Answer</summary>

`len()` is the number of bytes and is O(1); `chars().count()` is the number of Unicode scalar values and is O(n). For `"héllo"` they are 6 and 5.
</details>

**Q3. `v[i]` vs `v.get(i)`?**

<details><summary>Answer</summary>

`v[i]` returns the element (really a reference to it) and panics if out of range; `v.get(i)` returns `Option<&T>` and lets the caller handle `None`. Use indexing when an out-of-range value would be a bug, `get` when it's possible input.
</details>

**Q4. What is the entry API and why does it exist?**

<details><summary>Answer</summary>

`map.entry(key)` gives a handle to the key's slot, occupied or vacant, so you can insert a default or modify the existing value with one hash lookup: `*map.entry(k).or_insert(0) += 1`. It avoids the "check `contains_key`, then `insert` or `get_mut`" double lookup and the borrow-checker problems that come with it.
</details>

**Q5. Why is `HashMap` iteration order unspecified?**

<details><summary>Answer</summary>

Items are placed by the hash of their key, and the standard `HashMap` seeds its hasher randomly (SipHash with random keys) to resist denial-of-service via crafted collisions. Order can therefore differ between runs. Use `BTreeMap` for sorted keys, or sort before printing.
</details>

**Q6. When would you choose a `VecDeque`, a `BTreeMap` or a `BinaryHeap`?**

<details><summary>Answer</summary>

`VecDeque` for queues and sliding windows (O(1) at both ends); `BTreeMap` when you need keys in sorted order or range queries (O(log n)); `BinaryHeap` when you always need the largest item next — priority queues, top-k, Dijkstra (with `Reverse` for a min-heap).
</details>

**Q7. What happens to the items when a `Vec` is dropped?**

<details><summary>Answer</summary>

Each element is dropped in order, then the buffer is freed. Because the vector owns its items, there is nothing else to clean up and no garbage collector involved.
</details>

## Exercises

Open `09-rust/code/exercises/src/collections.rs`, replace each `todo!()`, then run `cargo test -p exercises collections` (from `09-rust/code`) until all five tests pass. Reference solutions: `09-rust/code/solutions/src/collections.rs`.

### Exercise 1 — squares of the evens (easy)

`evens_squared(values: &[i32]) -> Vec<i32>`: return a new vector with the square of every even number, in order.

<details><summary>Solution</summary>

```rust
pub fn evens_squared(values: &[i32]) -> Vec<i32> {
    let mut out = Vec::new();
    for &v in values {
        if v % 2 == 0 {
            out.push(v * v);
        }
    }
    out
}
```
`for &v in values` destructures each `&i32` into a copied `i32`. Negative evens work because `-6 % 2 == 0`.
</details>

### Exercise 2 — bytes vs characters (easy)

`byte_and_char_len(s: &str) -> (usize, usize)`: return the number of bytes and the number of characters.

<details><summary>Solution</summary>

```rust
pub fn byte_and_char_len(s: &str) -> (usize, usize) {
    (s.len(), s.chars().count())
}
```
`"héllo"` gives `(6, 5)`.
</details>

### Exercise 3 — capitalize (medium)

`capitalize(s: &str) -> String`: upper-case the first **character** (`"élan"` becomes `"Élan"`); the empty string stays empty.

<details><summary>Solution</summary>

```rust
pub fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}
```
`chars.next()` takes the first character and leaves the iterator at the rest, which `as_str()` turns back into a `&str`. `to_uppercase()` returns an iterator because one character can upper-case to several (`ß` becomes `SS`).
</details>

### Exercise 4 — word count (medium)

`word_count(text: &str) -> HashMap<String, usize>`: split on whitespace, lower-case each word, count occurrences.

<details><summary>Solution</summary>

```rust
pub fn word_count(text: &str) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        *map.entry(word.to_lowercase()).or_insert(0) += 1;
    }
    map
}
```
`split_whitespace` ignores runs of spaces, so `"  "` produces no words. The map owns the lower-cased `String` keys.
</details>

### Exercise 5 — group by length (hard)

`group_by_len(words: &[&str]) -> BTreeMap<usize, Vec<String>>`: group words by their length **in characters**; keys come out in ascending order and words keep their input order.

<details><summary>Solution</summary>

```rust
pub fn group_by_len(words: &[&str]) -> BTreeMap<usize, Vec<String>> {
    let mut groups: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for word in words {
        groups
            .entry(word.chars().count())
            .or_default()
            .push(word.to_string());
    }
    groups
}
```
`"été"` has 5 bytes but 3 characters, so it lands in group 3 next to `"fig"`. `or_default()` creates the empty `Vec` for a new key.
</details>

## Recap

- `Vec<T>` is the growable list: `push`, `pop`, `get`, slices; `v[i]` panics, `get` returns an `Option`.
- A loop over a collection borrows (`&v`), mutates (`&mut v`) or consumes (`v`); changing the vector while a loop borrows it is E0502.
- `String` is UTF-8 bytes: `len()` counts bytes, `chars()` walks characters, slicing uses byte ranges and can panic off a boundary, and `s[i]` is refused.
- `HashMap<K, V>` finds values by key; its order is unspecified; `get` returns an `Option`.
- The entry API (`*map.entry(k).or_insert(0) += 1`) updates or inserts in one lookup.
- `HashSet`, `BTreeMap`, `VecDeque` and `BinaryHeap` cover sets, sorted maps, queues and max-priority queues (`Reverse` for a min-heap).

## Go deeper

- [The Rust Book — 8. Common Collections](https://doc.rust-lang.org/book/ch08-00-common-collections.html) — vectors, strings and hash maps in depth.
- [The Rust Book — 8.2 Storing UTF-8 Encoded Text with Strings](https://doc.rust-lang.org/book/ch08-02-strings.html) — the bytes, scalar values and grapheme clusters story.
- [Rust by Example — Std library types](https://doc.rust-lang.org/rust-by-example/std.html) — short runnable examples for `Vec`, `String`, `HashMap`.
- [std docs — std::collections](https://doc.rust-lang.org/std/collections/index.html) — when to use which collection, with a performance table.
- [std docs — HashMap Entry](https://doc.rust-lang.org/std/collections/hash_map/enum.Entry.html) — the entry API methods.
- [std docs — Vec](https://doc.rust-lang.org/std/vec/struct.Vec.html) — every method, plus a note on capacity and reallocation.
- [Rust error index — E0277](https://doc.rust-lang.org/error_codes/E0277.html) — a missing trait implementation (here: `str` indexed by an integer).
- [Data structures for DSA, lesson 01 — Complexity and DSA in Rust](../05-data-structures/01_complexity_and_dsa_in_rust.md) — go deeper: the cost of every std collection, LeetCode's Rust conventions, and the 13-lesson section that follows.

**Next:** [lesson 11 — Error handling](11_error_handling.md).
