# Vec and slices internals — one contiguous block, three words, and a lot of free speed

**09 · Rust › Data structures · Lesson 02** · ~75 min · Level: Core · Prerequisites: [Lesson 01 — Complexity and DSA in Rust](01_complexity_and_dsa_in_rust.md), [Lesson 10 — Collections](../01-basics/10_collections.md), [Lesson 07 — References and borrowing](../01-basics/07_references_and_borrowing.md), [Python list internals](../../01-python/04-data-structures/02_list_internals.ipynb) · updated: 2026-11-22

> **Run the example:** `cargo run --release -p examples --bin d02_vec_and_slices_internals` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises ds_vec_and_slices` · solutions in `code/solutions/src/ds_vec_and_slices.rs` (`cargo test -p solutions`)
> **Toolchain used for the numbers and errors below:** `rustc 1.99.1 (2026-10-13)`, as of November 2026.

## What you'll learn

- Draw how a `Vec<T>` is laid out (pointer, length, capacity) and explain what a slice `&[T]` really is.
- Predict when `push` reallocates, and use `with_capacity` when you know the size.
- State the cost of `push`, `pop`, `insert`, `remove` and `swap_remove`, and choose between them.
- Read the borrow-checker errors that appear when you hold a slice while changing the `Vec`, or need two `&mut` into one `Vec`, and fix them with `split_at_mut` or a temporary.
- Sort with the right method (`sort`, `sort_unstable`, `sort_by_key`, `sort_by_cached_key`) and clean up with `dedup`, `retain`, `drain` and `rotate_*`.
- Solve array problems with **two pointers** and a **sliding window**, and store a grid either as `Vec<Vec<T>>` or as one flat `Vec`.

## Big picture

A `Vec<T>` is the workhorse of Rust DSA: nearly every LeetCode input is a `Vec<i32>` and a large share of the answers are one too. It is a **growable array**: all items sit next to each other in one block of heap memory, so reading item `i` is one address calculation (`start + i × size`), and walking the items in order is the fastest thing a CPU can do.

An everyday picture: a row of numbered lockers in a corridor. Opening locker 7 is instant; putting a new locker in the middle means moving every locker after it one place along; and when the corridor is full you move the whole row into a longer corridor (that is the occasional reallocation).

| | Python `list` | Rust `Vec<T>` |
|---|---|---|
| What the block holds | **pointers** to separate objects | the **values themselves**, inline |
| One `int` costs | 8 bytes of pointer + about 28 bytes for the int object (CPython) | 4 bytes for an `i32`, 8 for an `i64` |
| Items of mixed types | yes | no: one `T` per vector |
| Negative index `a[-1]` | last item | not allowed (`usize`); use `a.last()` |
| Slicing `a[1:4]` | **copies** into a new list | `&a[1..4]` is a **view**, no copy |

The last two rows are the mental-model shifts of this lesson: a slice is a *window*, not a copy, and the contiguous inline layout is why Rust loops over `Vec<i32>` run so quickly.

## 1. Layout: three words and a buffer

A `Vec<T>` value is small and lives on the stack: a **pointer** to the heap buffer, the **length** (items in use) and the **capacity** (items the buffer can hold). A slice `&[T]` is even smaller: a pointer and a length (a "fat pointer"), pointing into someone else's buffer.

```mermaid
flowchart LR
    subgraph STACK["stack: let v: Vec of i32"]
        P["ptr"]
        L["len = 3"]
        C["cap = 4"]
    end
    subgraph HEAP["heap buffer, 4 slots of 4 bytes"]
        S0["10"]
        S1["20"]
        S2["30"]
        S3["unused"]
    end
    P --> S0
    SL["slice &v[1..3]<br/>ptr + len = 2"] --> S1
```

```text
== 1. layout: three words on the stack ==
  size_of::<Vec<i32>>()  = 24 bytes (pointer + len + capacity)
  size_of::<&[i32]>()    = 16 bytes (pointer + len)
  size_of::<[i32; 4]>()  = 16 bytes (just the items)
  vec![10, 20, 30]: len = 3, capacity = 3
```

**What just happened:** on a 64-bit machine each word is 8 bytes, so a `Vec` is 24 bytes however many items it holds and a slice reference is 16. The array `[i32; 4]` is just its four items, 16 bytes, with no pointer at all: its length is part of the type. `vec![10, 20, 30]` asks the allocator for room for exactly three items, so capacity equals length. The std docs promise that `vec![…]`, `vec![x; n]` and `Vec::with_capacity(n)` request exactly that much, and say the layout itself (the order of the three fields) is not guaranteed.

## 2. Growth and `with_capacity`

When you `push` into a full vector (`len == capacity`) Rust allocates a bigger buffer, **copies** every item over and frees the old one. The std docs promise only that `push` is **amortized O(1)**; they deliberately do not promise a growth factor. In the current release the capacity doubles, which the example shows by watching `capacity()` while pushing:

```rust
let mut v: Vec<i32> = Vec::new();
let mut caps = vec![v.capacity()];
for i in 0..1000 {
    v.push(i);
    if v.capacity() != *caps.last().unwrap() {
        caps.push(v.capacity());
    }
}
```

```text
== 2. growth: capacity at each reallocation (std keeps this unspecified) ==
  Vec<i32>, pushing 0..1000: [0, 4, 8, 16, 32, 64, 128, 256, 512, 1024]
  Vec<u8> after one push: capacity 8
  with_capacity(10): len 0, capacity 10
  after 3 pushes + shrink_to_fit: capacity 3
```

**What just happened:** a new `Vec` has capacity 0 and no heap block at all. The first push allocates 4 slots (8 for one-byte items such as `u8`), then each reallocation doubles: 4, 8, 16 … 1024. Ten reallocations were enough for 1000 pushes. Doubling is why the total copying work is bounded: copies of 4 + 8 + … + 512 items add up to less than 1024, so about one extra copy per item. `with_capacity(10)` allocates once and never reallocates until the eleventh item; `shrink_to_fit` gives unused room back. Treat the numbers 4 and the doubling as *implementation details of this compiler release* (as of November 2026), never as something to code against.

Does pre-allocating matter? Measure with a million pushes:

```text
== 3. reallocations: pushing 1_000_000 items (machine-dependent time) ==
  with_capacity = false: 19 reallocations,   2.33 ms, final len 1000000
  with_capacity = true :  0 reallocations,   1.97 ms, final len 1000000
```

**What just happened:** 19 reallocations instead of none, and about a fifth faster. Amortization works: even without a hint, growing is cheap. So `with_capacity` is a **small, free win when you know the size** (a `Vec` you fill in a loop of known length), not a rescue. Compare Python, where `list.append` over-allocates by only about 12.5 % each time, so it reallocates more often; you cannot even ask for capacity.

## 3. The cost of the ends and the middle

```rust
let mut v = vec![1, 2, 3, 4, 5];
v.insert(1, 99);          // shifts the 4 items after index 1 to the right
let r = v.remove(1);      // shifts them back
let s = v.swap_remove(0); // O(1): the LAST item fills the hole
```

```text
== 4. the cost of the ends and the middle ==
  insert(1, 99)    -> [1, 99, 2, 3, 4, 5]
  remove(1) = 99   -> [1, 2, 3, 4, 5]
  swap_remove(0) = 1 -> [5, 2, 3, 4] (order changed, O(1))
```

| Method | Cost | Order of the rest | Use when |
|---|---|---|---|
| `push(x)` / `pop()` | O(1)* | kept | stack behaviour at the end |
| `insert(i, x)` | O(n − i) | kept | rare, small vectors |
| `remove(i)` | O(n − i) | kept | rare, or when order matters |
| `swap_remove(i)` | **O(1)** | **last item moves into `i`** | order does not matter |
| `truncate(n)`, `clear()` | O(1) for plain items (O(len) if items need dropping) | kept | cut the end |
| `extend`, `append` | O(added) | kept | add many items |

**What just happened:** `insert` and `remove` move every item after the position, the O(n) of the table in [lesson 01](01_complexity_and_dsa_in_rust.md). `swap_remove` avoids the shift by moving the last item into the hole: from `[1, 2, 3, 4, 5]` removing index 0 gave `[5, 2, 3, 4]`. It is the right call for "remove this element from an unordered bag" and a classic trick in DSA (for example, a randomized set that needs O(1) removal). If you need to add or remove at the *front* often, use a `VecDeque` ([lesson 07](07_stacks_queues_and_deques.md)), as the measurement in lesson 01 showed.

## 4. Slices: windows, not copies

`&v[a..b]` is a slice reference: pointer plus length into `v`'s buffer. Nothing is copied. Most functions that only read a sequence should take `&[T]`, so they accept a `Vec`, an array, or part of one:

```rust
let data = vec![1, 2, 3, 4, 5, 6];
let mid = &data[1..4];                       // [2, 3, 4]
data.windows(3)                              // every run of 3 consecutive items
data.chunks(4)                               // pieces of 4; the last may be shorter
let (left, right) = data.split_at(2);        // two slices: [1, 2] and [3, 4, 5, 6]
```

```text
== 5. slices: windows into a Vec ==
  &data[1..4]      = [2, 3, 4]
  windows(3)       = [[1, 2, 3], [2, 3, 4], [3, 4, 5], [4, 5, 6]]
  chunks(4)        = [[1, 2, 3, 4], [5, 6]]
  split_at(2)      = [1, 2] | [3, 4, 5, 6]
  split_at_mut: a[0] += b[1] -> [5, 2, 3, 4]
```

**What just happened:** a 6-item vector gives 4 overlapping windows of 3 (`len − k + 1`) but only 2 chunks of 4, the second one short. `split_at_mut(2)` produced **two mutable slices at once** (`a` over the first half, `b` over the second); `a[0] += b[1]` changed `1` to `1 + 4 = 5`. That is only possible through `split_at_mut`, and the next two errors show why.

An out-of-range slice **panics** (it does not clip like Python):

```text
thread 'main' panicked at v4.rs:4:24:
range end index 10 out of range for slice of length 3
```

(Real run of `&v[2..n]` with a vector of length 3 and `n == 10`; the thread id Rust prints after `'main'` is omitted.) Python's `a[2:10]` silently returns what exists. In Rust use `.get(2..10)` to get an `Option<&[T]>` when the range may be wrong.

### Two borrow-checker errors every DSA programmer meets

**1. Holding a slice (or element reference) while pushing.** A `push` may reallocate the buffer and leave the reference dangling, so the compiler refuses:

```rust
let mut v = vec![1, 2, 3];
let first = &v[0];
v.push(4);
println!("{first}");
```

```text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
 --> v2.rs:4:5
  |
3 |     let first = &v[0];
  |                  - immutable borrow occurs here
4 |     v.push(4);
  |     ^^^^^^^^^ mutable borrow occurs here
5 |     println!("{first}");
  |                ----- immutable borrow later used here
```

**How to read it:** three labels tell the story in order: a shared borrow starts at line 3, a mutable use (`push`) happens at line 4, and the shared borrow is still needed at line 5. Fix: copy the value (`let first = v[0];` for `i32`) or finish using `first` before pushing.

**2. Two `&mut` into the same `Vec`.** Swapping two cells of a nested grid looks harmless:

```rust
std::mem::swap(&mut m[0][1], &mut m[1][0]);
```

```text
error[E0499]: cannot borrow `m` as mutable more than once at a time
 --> v1.rs:3:39
  |
3 |     std::mem::swap(&mut m[0][1], &mut m[1][0]);
  |     --------------      -             ^ second mutable borrow occurs here
  |     |                   |
  |     |                   first mutable borrow occurs here
  |     first borrow later used by call
  |
  = help: use `.split_at_mut(position)` to obtain two mutable non-overlapping sub-slices
```

**How to read it:** indexing `m[0]` borrows the **whole** `m` mutably; the compiler does not know that `m[0]` and `m[1]` are different rows. Three fixes, in order of how often you will use them: (1) for items of one `Vec`, `v.swap(i, j)` (a method that borrows once); (2) copy through a temporary for `Copy` types: `let t = m[0][1]; m[0][1] = m[1][0]; m[1][0] = t;`; (3) `split_at_mut` when you really need two live `&mut`.

## 5. Sorting

| Python | Rust | Notes |
|---|---|---|
| `a.sort()` | `a.sort()` | **stable**, O(n log n), needs `Ord` |
| `a.sort(key=f)` | `a.sort_by_key(f)` | stable; `f` is called O(n log n) times |
| `a.sort(key=f)` (expensive `f`) | `a.sort_by_cached_key(f)` | `f` called once per item |
| `a.sort(reverse=True)` | `a.sort_by(|x, y| y.cmp(x))` or `sort_by_key(|x| Reverse(*x))` | |
| floats: just works | `a.sort_by(|x, y| x.total_cmp(y))` | `f64` is not `Ord` (NaN), so plain `sort()` does not compile |
| (no equivalent) | `a.sort_unstable()` | may reorder equal items; often faster, no extra memory |

```text
== 6. sorting variants ==
  sort()                 ["apple", "date", "fig", "kiwi", "pear"]
  sort_by_key(len)       ["fig", "date", "kiwi", "pear", "apple"]  (stable: ties keep order)
  sort_by_key(Reverse)   ["apple", "date", "kiwi", "pear", "fig"]
  sort_unstable()        [-3, -3, 0, 2, 5, 9]
  descending via sort_by [9, 5, 2, 0, -3, -3]
  f64 via total_cmp      [-1.0, 0.0, 2.5, 9.75]
  sort_by_cached_key     ["a", "bb", "ccc"]
```

**What just happened:** after `sort()` the words were alphabetical. `sort_by_key(len)` then ordered them by length, and the three 4-letter words (`date`, `kiwi`, `pear`) kept their **alphabetical order from before**, because the sort is stable. Sorting by `Reverse(len)` put the longest first and again left the ties alone. For plain integers stability cannot be seen, which is why `sort_unstable` is the right default there. `f64` has no total order (NaN is not equal to itself), so you hand `sort_by` a comparison: `total_cmp` orders every float, with NaN last. Prefer `sort_unstable*` when equal items are indistinguishable; use `sort*` when you sort records by one field and need ties in their original order.

## 6. Cleaning and reshaping in place

```text
== 7. dedup, retain, drain, rotate ==
  dedup (adjacent only)  [1, 2, 3, 1]
  retain(even)           [2, 4, 6, 8]
  drain(1..3) -> [2, 3], left [1, 4, 5, 6]
  rotate_left(1)         [4, 5, 6, 1]
  reverse()              [1, 6, 5, 4]
  split_off(2)           [1, 6] + [5, 4]
```

| Method | What it does | Python habit it replaces |
|---|---|---|
| `dedup()` | removes **adjacent** equal items (sort first to remove all duplicates) | `list(dict.fromkeys(a))` or `sorted(set(a))` |
| `retain(f)` | keeps items for which `f` is true, one pass, in place | `a[:] = [x for x in a if f(x)]` |
| `drain(a..b)` | removes a range and yields its items | `del a[1:3]` (plus keeping them) |
| `rotate_left(k)` / `rotate_right(k)` | cyclic shift in place | `a[k:] + a[:k]` (makes a copy) |
| `reverse()` | in place | `a.reverse()` |
| `split_off(i)` | cuts the vector at `i`, returns the tail | `tail = a[i:]; del a[i:]` |

**What just happened:** `dedup` turned `[1, 1, 2, 2, 2, 3, 1, 1]` into `[1, 2, 3, 1]`: runs collapse, but the final `1` survives because it is not next to the earlier one. `drain(1..3)` took `[2, 3]` out of the middle and closed the gap. All of these are in place and avoid building a new list.

## 7. Grids: `Vec<Vec<T>>` or one flat `Vec`

A grid problem (islands, paths, matrices) gives you `Vec<Vec<i32>>`: a vector of row vectors, each its own heap block. The alternative is **one** `Vec` of `rows × cols` items, with cell `(r, c)` at index `r * cols + c` (row-major order).

```text
== 8. a 2-D grid: Vec<Vec<T>> versus one flat Vec ==
  nested[2][1] = 21, flat[2 * 4 + 1] = 21
  row 1 of flat as a slice: [10, 11, 12, 13]
  3000x3000 sums agree: true
  nested row-by-row    2.4 ms | nested column-by-column   22.1 ms | flat iter    1.9 ms
```

| | `Vec<Vec<T>>` | flat `Vec<T>` |
|---|---|---|
| Indexing | `g[r][c]` | `g[r * cols + c]` |
| Rows are slices | `&g[r]` | `&g[r * cols..(r + 1) * cols]` |
| Memory | `rows + 1` separate blocks | one block |
| Ragged rows | possible | not possible |
| LeetCode input | **what you receive** | you build it yourself |

**What just happened:** the three sums agree (always check that first). Walking the nested grid **row by row** took 2.4 ms and **column by column** took 22.1 ms: about ten times slower for the same number of additions. Each row is contiguous, so going along a row reads memory in order and the cache serves it; going down a column jumps to a different heap block on every step. The flat iterator is the fastest and simplest. Your numbers will differ; the "inner loop should move along a row" rule will not. For LeetCode, keep the nested type the judge gives you and put the column index in the inner loop.

## 8. Two pointers and a sliding window

Many array problems need no extra memory, only **two indices**. Because slices are indexable, these patterns translate from Python almost unchanged:

```rust
let sorted = [1, 3, 4, 6, 8, 11];
let (mut i, mut j) = (0usize, sorted.len() - 1);
while i < j {
    let s = sorted[i] + sorted[j];
    if s == 10 { break; }
    else if s < 10 { i += 1; }   // the sum is too small: move the left end up
    else { j -= 1; }             // too big: move the right end down
}
```

```text
== 9. two pointers and a sliding window ==
  two pointers on [1, 3, 4, 6, 8, 11] for sum 10: indices (2, 3)
  best sum of 3 consecutive in [3, 1, 4, 1, 5, 9, 2, 6] = 17
  same with an O(1) slide update    = 17
```

**What just happened:** in a sorted array, if `sorted[i] + sorted[j]` is too small only moving `i` right can help (the smaller end is as large as it can be with this `j`), and if too large only moving `j` left can. So each step discards one candidate and the loop is O(n) instead of the O(n²) of trying every pair. It stops at `(2, 3)`: `4 + 6 = 10`. The `j -= 1` cannot underflow here because the loop condition `i < j` keeps `j ≥ 1` ([lesson 01](01_complexity_and_dsa_in_rust.md), section 6).

The **sliding window** keeps a running value for a fixed-size window: add the item that enters (`temps[i]`), subtract the item that leaves (`temps[i - k]`). The windows of three sum to 8, 6, 10, 15, 16 and 17, so the best is 17 (`9 + 2 + 6`), the same answer as the slower version that sums every `windows(k)` slice from scratch (O(n·k)); the slide is O(n).

## From Python

```python
a = [5, 3, 8, 1]
a.append(2)             # amortized O(1)
a.insert(0, 9)          # O(n)
b = a[1:3]              # a NEW list: [3, 8]
a.sort(key=lambda x: -x)
a = [x for x in a if x % 2]   # a rebuilt list
last = a[-1]
```

```rust
let mut a = vec![5, 3, 8, 1];
a.push(2);                          // amortized O(1)
a.insert(0, 9);                     // O(n)
let b = &a[1..3];                   // a VIEW: [3, 8], no copy (to own it: .to_vec())
a.sort_by_key(|&x| std::cmp::Reverse(x));
a.retain(|x| x % 2 == 1);           // in place, no new list
let last = a.last();                // Option<&i32>, no negative indices
```

| Python habit | Rust version | Why it differs |
|---|---|---|
| `a[-1]`, `a[-2]` | `a.last()`, `a[a.len() - 2]` | `usize` has no negatives; guard empty vectors |
| `a[i:j]` copies | `&a[i..j]` borrows (`.to_vec()` copies) | a slice borrows `a`, so `a` is locked while it lives |
| `a[i:j]` never fails | `&a[i..j]` panics out of range; `a.get(i..j)` is an `Option` | explicit failure instead of silent clipping |
| `a.sort()` on mixed types fails at run time | `Vec<T>` holds one `T`; `sort` needs `Ord` | the type system decides |
| `sorted(a)` returns a copy | `let mut b = a.clone(); b.sort();` | sorting is in place; copy explicitly |
| `a + b` concatenates | `a.extend_from_slice(&b)` or `[a, b].concat()` | no operator overloading on `Vec` |
| `a[:] = ...` slice assign | `a.splice(range, items)` | |
| `[0] * n`, `[[0]*m for _ in range(n)]` | `vec![0; n]`, `vec![vec![0; m]; n]` | `vec![x; n]` clones `x`; no shared-row bug like `[[0]*m]*n` |

The mental-model shift: in Python a list is an array of **references**, so slices and copies are about reference counting and aliasing; in Rust a `Vec` **owns** its items and slices are **borrows**. The compiler therefore tracks what may change while a slice is alive, which is the cause of both errors in section 4.

## Visualize it

The first reallocations of a growing `Vec<i32>` (items copied equal the previous capacity):

```mermaid
flowchart LR
    A["cap 0<br/>no block"] --> B["cap 4<br/>push 1"]
    B -->|"full: copy 4"| C["cap 8"]
    C -->|"full: copy 8"| D["cap 16"]
    D -->|"full: copy 16"| E["cap 32"]
    E -->|"full: copy 32"| F["... cap 1024"]
```

**Reading the picture:** each arrow is a reallocation. The copy sizes double, so the copies before reaching capacity `C` add up to less than `C`: that sum is the "amortized O(1)" of `push`. The cheap pushes between arrows are the reason the average stays small.

## Common mistakes

- **Treating `&v[a..b]` as a copy.** It is a borrow; `v` cannot change while the slice lives (E0502). Use `.to_vec()` when you need an owned copy.
- **Pushing while holding `&v[i]`.** A reallocation would invalidate the reference. Copy the value out, or finish with the reference first.
- **Two `&mut v[i]` at once.** E0499: use `v.swap(i, j)`, a temporary, or `split_at_mut`.
- **`insert(0, x)` or `remove(0)` in a loop.** Each is O(n); the loop is O(n²). Use `VecDeque`, or reverse the loop and `push`.
- **`dedup()` on an unsorted vector.** It removes only *adjacent* duplicates. Sort first, or use a `HashSet`.
- **`sort()` on `Vec<f64>`.** It does not compile (no `Ord`). Use `sort_by(|a, b| a.total_cmp(b))` and decide what NaN should do.
- **Sorting by an expensive key with `sort_by_key`.** The key runs O(n log n) times; `sort_by_cached_key` runs it once per item.
- **Walking a nested grid down the columns.** Section 7 measured it about ten times slower; put the column index in the inner loop.
- **`windows(0)` or `chunks(0)`.** Both panic; guard `k == 0`. Also `k > len` gives zero windows, which is fine.
- **Indexing past the end after `remove`.** Lengths change as you mutate; recompute, or iterate backwards when removing.

## Interview corner

**Q1. Why is `Vec::push` O(1) amortized, and what is the worst case?**

<details><summary>Answer</summary>

Most pushes write into spare capacity at the end: O(1). When `len == capacity` the vector allocates a larger buffer and copies all items: O(n) for that call. Because the capacity grows by a constant factor, the number of such expensive calls is logarithmic and their total copying is O(n) over n pushes, so the average cost per push is constant. The worst single push is O(n). The standard library only promises the amortized bound, not the factor.
</details>

**Q2. What is a slice, and why can't you push while a slice of the vector is alive?**

<details><summary>Answer</summary>

A slice `&[T]` is a pointer plus a length that borrows part of a buffer owned by someone else. `push` can reallocate and move the buffer, which would leave the slice pointing at freed memory. The borrow checker therefore forbids a mutable use of the `Vec` while any shared borrow of it is still in use (E0502).
</details>

**Q3. `remove(i)` versus `swap_remove(i)`?**

<details><summary>Answer</summary>

`remove` shifts all following items left to keep the order: O(n − i). `swap_remove` replaces the removed item with the last one and shrinks the length: O(1), but the order changes. Use `swap_remove` when order does not matter.
</details>

**Q4. How do you swap two elements of a `Vec` and why does `mem::swap(&mut v[i], &mut v[j])` not compile?**

<details><summary>Answer</summary>

`v.swap(i, j)` does it. Each `&mut v[k]` borrows the entire vector mutably, and two such borrows alive at the same time are rejected (E0499) because the compiler cannot prove `i != j`. `split_at_mut` hands out two non-overlapping mutable slices, which is the safe way to hold two `&mut`.
</details>

**Q5. Stable versus unstable sort: when does it matter, and which is faster?**

<details><summary>Answer</summary>

A stable sort keeps equal items in their original relative order, which matters when you sort records by one key after another (sort by name, then stably by age). An unstable sort may reorder equals; it is usually somewhat faster and needs no extra memory. For primitives where equal items are indistinguishable, `sort_unstable` is the better default.
</details>

**Q6. Two sum on a sorted array in O(n) time and O(1) space?**

<details><summary>Answer</summary>

Two pointers, one at each end. If the sum is too small move the left pointer right; if too large move the right pointer left; stop when the sum matches or the pointers meet. Each step eliminates one element from consideration, so there are at most n steps.
</details>

**Q7. Why might a flat `Vec` beat `Vec<Vec<T>>` for a grid?**

<details><summary>Answer</summary>

One allocation instead of `rows + 1`, and all cells are contiguous, so scans and neighbour lookups are cache-friendly. The cost is manual index arithmetic (`r * cols + c`). The nested form is more convenient and is what LeetCode gives you, so the difference only matters for performance-sensitive code.
</details>

## Exercises

Open `09-rust/code/exercises/src/ds_vec_and_slices.rs`, replace each `todo!()`, then run `cargo test -p exercises ds_vec_and_slices` (from `09-rust/code`) until all six tests pass. Reference solutions: `09-rust/code/solutions/src/ds_vec_and_slices.rs`. The signatures follow LeetCode's, including `&mut Vec<i32>`.

### Exercise 1 — Rotate Array (easy)

`Solution::rotate(nums: &mut Vec<i32>, k: i32)`: rotate right by `k` steps in place ([LeetCode 189](https://leetcode.com/problems/rotate-array/), Medium). `k` may exceed the length, and the vector may be empty.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn rotate(nums: &mut Vec<i32>, k: i32) {
        if nums.is_empty() {
            return;
        }
        let k = k as usize % nums.len();
        nums.rotate_right(k);
    }
}
```
`k % len` removes full turns (and `[1, 2]` rotated by 5 is `[1, 2]` rotated by 1); the empty check avoids `% 0`, which would panic. `rotate_right` does the movement in place.
</details>

### Exercise 2 — Move Zeroes (easy)

`Solution::move_zeroes(nums: &mut Vec<i32>)`: move every `0` to the end, keep the relative order of the other items, no second vector ([LeetCode 283](https://leetcode.com/problems/move-zeroes/), Easy). Two indices: `read` scans, `write` marks where the next non-zero belongs.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn move_zeroes(nums: &mut Vec<i32>) {
        let mut write = 0;
        for read in 0..nums.len() {
            if nums[read] != 0 {
                nums.swap(write, read);
                write += 1;
            }
        }
    }
}
```
Invariant: everything before `write` is a non-zero, in the original order. `swap` is used rather than assignment so the zeros end up behind `write` without a second pass. When `read == write` the swap is a no-op.
</details>

### Exercise 3 — Remove Duplicates from a Sorted Array (easy)

`Solution::remove_duplicates(nums: &mut Vec<i32>) -> i32`: for a sorted vector, put each distinct value once at the front (in order) and return how many there are ([LeetCode 26](https://leetcode.com/problems/remove-duplicates-from-sorted-array/), Easy). Do not call `dedup`: this is the write-pointer pattern.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn remove_duplicates(nums: &mut Vec<i32>) -> i32 {
        if nums.is_empty() {
            return 0;
        }
        let mut write = 1;
        for read in 1..nums.len() {
            if nums[read] != nums[write - 1] {
                nums[write] = nums[read];
                write += 1;
            }
        }
        write as i32
    }
}
```
`write` is the next free slot and `nums[write - 1]` is the last value kept; a new value is copied there only when it differs. The cast `write as i32` happens at the boundary, as in [lesson 01](01_complexity_and_dsa_in_rust.md).
</details>

### Exercise 4 — Two Sum II, sorted input (medium)

`Solution::two_sum(numbers: Vec<i32>, target: i32) -> Vec<i32>`: the **1-based** indices of the pair that sums to `target` in a sorted vector, or an empty vector ([LeetCode 167](https://leetcode.com/problems/two-sum-ii-input-array-is-sorted/), Medium). Use two pointers.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn two_sum(numbers: Vec<i32>, target: i32) -> Vec<i32> {
        if numbers.is_empty() {
            return vec![];
        }
        let (mut i, mut j) = (0, numbers.len() - 1);
        while i < j {
            let s = numbers[i] + numbers[j];
            if s == target {
                return vec![i as i32 + 1, j as i32 + 1];
            } else if s < target {
                i += 1;
            } else {
                j -= 1;
            }
        }
        vec![]
    }
}
```
The empty check stops `numbers.len() - 1` from underflowing. Each iteration moves one pointer inward, so the loop is O(n) with O(1) extra space.
</details>

### Exercise 5 — Largest window sum (medium)

`max_window_sum(nums: &[i32], k: usize) -> Option<i64>`: the largest sum of `k` consecutive items, or `None` if `k` is 0 or longer than the slice. Slide a window with O(1) work per step and use `i64` sums, so `[i32::MAX, i32::MAX]` does not overflow. Related: [Maximum Average Subarray I](https://leetcode.com/problems/maximum-average-subarray-i/) (Easy).

<details><summary>Solution</summary>

```rust
pub fn max_window_sum(nums: &[i32], k: usize) -> Option<i64> {
    if k == 0 || k > nums.len() {
        return None;
    }
    let mut sum: i64 = nums[..k].iter().map(|&x| x as i64).sum();
    let mut best = sum;
    for i in k..nums.len() {
        sum += nums[i] as i64 - nums[i - k] as i64;
        best = best.max(sum);
    }
    Some(best)
}
```
The first window is summed once; each later step adds the entering item and subtracts the leaving one. Casting each term to `i64` before the arithmetic is what prevents overflow.
</details>

### Exercise 6 — Rotate Image (hard)

`Solution::rotate_image(matrix: &mut Vec<Vec<i32>>)`: rotate an `n × n` matrix 90 degrees clockwise in place ([LeetCode 48](https://leetcode.com/problems/rotate-image/), Medium). Idea: transpose (swap `m[i][j]` with `m[j][i]`), then reverse each row. Remember E0499: use a temporary variable. (On LeetCode the method is called `rotate`; it is renamed `rotate_image` here only because problem 189's `rotate` lives in the same `impl Solution`. Rename it back when you submit.)

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn rotate_image(matrix: &mut Vec<Vec<i32>>) {
        let n = matrix.len();
        for i in 0..n {
            for j in (i + 1)..n {
                // `swap(&mut m[i][j], &mut m[j][i])` would borrow `matrix` twice: use a temporary.
                let tmp = matrix[i][j];
                matrix[i][j] = matrix[j][i];
                matrix[j][i] = tmp;
            }
        }
        for row in matrix.iter_mut() {
            row.reverse();
        }
    }
}
```
The transpose only touches the upper triangle (`j > i`), so every pair is swapped once. Reversing each row turns the transpose into a clockwise rotation. The temporary avoids two `&mut` into `matrix` at the same time.
</details>

## Recap

- A `Vec<T>` is pointer + length + capacity over one contiguous heap block; a slice is pointer + length borrowing part of it.
- `push` is amortized O(1) and reallocates at capacity (doubling in the current release, unspecified by the docs); `with_capacity` saves the copies when you know the size.
- `insert`/`remove` are O(n); `swap_remove` is O(1) but reorders; use `VecDeque` for the front.
- Slices are views: `&v[a..b]` does not copy, panics when out of range (`get(a..b)` for an `Option`), and locks the vector while alive.
- Two `&mut` into one `Vec` need `swap`, a temporary or `split_at_mut`.
- Sort stably with `sort*`, fast with `sort_unstable*`; floats need `total_cmp`; `sort_by_cached_key` for expensive keys.
- `dedup` (adjacent only), `retain`, `drain`, `rotate_*`, `split_off` change a `Vec` in place.
- Two pointers and sliding windows give O(n); keep grids nested for LeetCode and walk along rows.

## Go deeper

- [std docs — Vec: capacity and reallocation, guarantees](https://doc.rust-lang.org/std/vec/struct.Vec.html) — the exact promises about growth and `with_capacity` quoted in this lesson.
- [std docs — slice primitive](https://doc.rust-lang.org/std/primitive.slice.html) — `windows`, `chunks`, `split_at_mut`, `rotate_left`, `sort_by_cached_key` and every other slice method.
- [The Rustonomicon — Implementing Vec](https://doc.rust-lang.org/nomicon/vec/vec.html) — builds a `Vec` from raw pointers: layout, growth and drop.
- [The Rust Book — Storing Lists of Values with Vectors](https://doc.rust-lang.org/book/ch08-01-vectors.html) — the beginner's view, including the reference-then-push error.
- [Rust by Example — Slices](https://doc.rust-lang.org/rust-by-example/primitives/array.html) — arrays and slices side by side.
- [std docs — sort_unstable](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_unstable) — the guarantees of the unstable sort and when to prefer it.
- LeetCode, practise in this order: [Move Zeroes](https://leetcode.com/problems/move-zeroes/) (Easy) · [Remove Duplicates from Sorted Array](https://leetcode.com/problems/remove-duplicates-from-sorted-array/) (Easy) · [Two Sum II](https://leetcode.com/problems/two-sum-ii-input-array-is-sorted/) (Medium) · [Rotate Array](https://leetcode.com/problems/rotate-array/) (Medium) · [Rotate Image](https://leetcode.com/problems/rotate-image/) (Medium).

**Next:** [lesson 03 — Binary search and sorted vecs](03_binary_search_and_sorted_vecs.md).
