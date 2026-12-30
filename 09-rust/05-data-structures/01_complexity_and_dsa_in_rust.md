# Complexity and DSA in Rust — what every operation costs, and how LeetCode's Rust works

**09 · Rust › Data structures · Lesson 01** · ~75 min · Level: Core · Prerequisites: [Lesson 10 — Collections](../01-basics/10_collections.md), [Lesson 02 — Variables, types and mutability](../01-basics/02_variables_types_and_mutability.md), [Python data structures: Big-O of builtins](../../01-python/04-data-structures/01_big_o_for_python_builtins.ipynb) · updated: 2026-11-22

> **Run the example:** `cargo run --release -p examples --bin d01_complexity_and_dsa_in_rust` (from `09-rust/code`; `--release` gives honest timings)
> **Check your exercises:** `cargo test -p exercises ds_complexity` · solutions in `code/solutions/src/ds_complexity.rs` (`cargo test -p solutions`)
> **Toolchain used for the numbers and errors below:** `rustc 1.99.1 (2026-10-13)`, as of November 2026.

## What you'll learn

- Read Big-O for every standard-library collection and compare it with the Python container you would have used.
- Predict, before running, which of two data structures will be faster for a given job, and check it with a stopwatch.
- Write a solution in LeetCode's Rust shape (`impl Solution`, `Vec<i32>` in and out) and test it on your own machine.
- Convert safely between `i32`, `i64` and `usize`, and explain why `-1i32 as usize` is a huge number.
- Choose between `checked_*`, `wrapping_*`, `saturating_*` and a wider type when arithmetic can overflow.
- Avoid the `usize` underflow that crashes `i - 1` at index 0, in loops and in grid neighbour code.

## Big picture

**Complexity** (Big-O) answers one question: *when the input gets ten times bigger, how much slower does this get?* It ignores constant factors on purpose. `O(1)` means "about the same", `O(n)` means "ten times slower", `O(n²)` means "a hundred times slower". Every DSA (data structures and algorithms) problem is, at heart, a choice of data structure that makes the right operations cheap.

An everyday picture: finding a name in a phone book. Reading every page is `O(n)`. Opening in the middle and halving is `O(log n)`. Having the person's number written on your hand is `O(1)`. The cost you pay for "on your hand" is the effort of writing it there first, which is the same trade a `HashMap` makes.

Rust adds two things Python does not have. First, **the cost of an operation is part of the library contract**: the docs of `std::collections` publish a table, and the types make hidden costs visible (`insert(0, x)` is on a `Vec`, not hidden behind a friendly `append`). Second, **numbers have exact sizes**: `i32` overflows at 2 147 483 647, and indexes are `usize`. Python's integers never overflow and indexing takes any int, so these two details cause most "it compiled but the judge said Wrong Answer or Runtime Error" moments for Pythonistas.

| Rust | Python | What the container is |
|---|---|---|
| `Vec<T>` | `list` | growable array |
| `VecDeque<T>` | `collections.deque` | ring buffer |
| `HashMap<K, V>`, `HashSet<T>` | `dict`, `set` | hash table |
| `BTreeMap<K, V>`, `BTreeSet<T>` | `sortedcontainers.SortedDict` / `SortedSet` (a third-party package) | B-tree, sorted |
| `BinaryHeap<T>` | `heapq` | binary max-heap (Python's is a min-heap) |
| `String`, `&str` | `str` | UTF-8 bytes |

## 1. The cost table

The numbers below are the standard library's own documentation ([`std::collections`](https://doc.rust-lang.org/std/collections/index.html)), with the Python cost next to them. `n` is the number of items, `i` an index. A `*` marks **amortized** cost: occasionally one call is expensive (a resize), but averaged over many calls it is constant.

| Operation | `Vec` | `VecDeque` | `HashMap` / `HashSet` | `BTreeMap` / `BTreeSet` | `BinaryHeap` |
|---|---|---|---|---|---|
| index `v[i]` | O(1) | O(1) | n/a | n/a | n/a |
| search by value / key | O(n) (`contains`), O(log n) if sorted (`binary_search`) | O(n) | O(1)~ | O(log n) | O(n) |
| push at the end | O(1)* | O(1)* | n/a | n/a | O(log n) (O(1) on average) |
| push at the front | O(n) (`insert(0, _)`) | O(1)* | n/a | n/a | n/a |
| insert / remove at `i` | O(n) | O(min(i, n−i)) | n/a | n/a | n/a |
| insert / remove by key | n/a | n/a | O(1)~ | O(log n) | n/a |
| pop (largest / last) | O(1) (last) | O(1) both ends | n/a | O(log n) (`pop_first`, `pop_last`) | O(log n) |
| peek (largest) | O(1) (last) | O(1) | n/a | O(log n) | O(1) |
| iterate in order | O(n) | O(n) | O(capacity), arbitrary order | O(n), sorted | arbitrary order |

The `~` means **expected**: a hash table is O(1) on average, but a bad hash function or a malicious input can degrade it ([lesson 05](05_hashmap_and_hashset_internals.md)). Python's costs match for the structures that exist in both: `list.append` amortized O(1), `list.insert(0, x)` O(n), `x in list` O(n), `dict` and `set` O(1) on average, `deque` O(1) at both ends.

Two differences worth remembering now:

- A Rust `HashMap` **iteration** visits empty slots too, so it costs O(capacity), not O(len) (documented in the std docs). If you fill a map with a million items, remove nearly all of them and then loop, the loop is still slow until you call `shrink_to_fit`.
- `BTreeMap` has no direct Python standard-library counterpart. Python's closest tool is a sorted list plus `bisect` ([lesson 03](03_binary_search_and_sorted_vecs.md)), or the third-party `sortedcontainers` (see [the Python lesson](../../01-python/04-data-structures/07_sortedcontainers.ipynb)).

## 2. Seeing the table with a stopwatch

Let us check two rows of the table by measuring. The example program fills a collection by always inserting at the **front**: a `Vec` shifts every existing item each time (O(n) per insert, so O(n²) overall), a `VecDeque` does not.

```rust
let t_vec = millis(|| {
    let mut v = Vec::new();
    for i in 0..n { v.insert(0, i); }
    std::hint::black_box(&v);          // stop the optimizer from deleting the loop
});
let t_deque = millis(|| {
    let mut d = VecDeque::new();
    for i in 0..n { d.push_front(i); }
    std::hint::black_box(&d);
});
```

```text
== 1. the same task, three data structures (machine-dependent) ==
  n =  20000: Vec::insert(0)    24.75 ms   VecDeque::push_front   0.03 ms
  n =  40000: Vec::insert(0)    90.54 ms   VecDeque::push_front   0.07 ms
```

**What just happened:** doubling `n` made the `Vec` version about **four times** slower (24.75 → 90.54 ms), which is the signature of O(n²). The `VecDeque` version roughly doubled (0.03 → 0.07 ms): O(n) in total, O(1) per push. Your absolute numbers will differ with your CPU and load; the *ratios* will not. (`millis` is a six-line helper around `Instant::now()` in the example; lesson [07 of the advanced section](../03-advanced/07_performance_and_profiling.md) explains why you measure in `--release` and what `black_box` does.)

A second measurement: is `x` in a collection of 20 000 sorted even numbers? 2 000 queries, mostly misses.

```text
== 2. membership: scan vs hash vs tree vs binary search ==
  hits (must all agree): [1000, 1000, 1000, 1000]
  Vec::contains   O(n)         3.813 ms
  HashSet         O(1) avg     0.036 ms
  BTreeSet        O(log n)     0.104 ms
  binary_search   O(log n)     0.015 ms
```

**What just happened:** first the line of `hits` proves all four methods give the same answer, which is the first thing to check in any benchmark. Then the spread: the linear scan is about 100× slower than the hash set and about 250× slower than binary search. The surprise for newcomers is that **binary search on a plain sorted `Vec` beat both the hash set and the B-tree here**. Why: a sorted `Vec` is one contiguous block that the CPU cache loves, while a hash set computes a hash and a tree follows pointers. Big-O ignores constants, and constants sometimes win for small `n`. Choose by Big-O first, then measure when it matters.

## 3. LeetCode's Rust shape

When you open a problem on LeetCode and choose **Rust**, the editor gives you a starter like this (this is Two Sum, [LeetCode 1](https://leetcode.com/problems/two-sum/), Easy):

```rust
impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        
    }
}
```

The judge defines `struct Solution;` itself and calls your function. Rules of the shape:

- Arguments arrive **by value**: `Vec<i32>`, `String`, `i32`. You own them and may mutate or consume them (`nums.sort()` needs `mut nums: Vec<i32>` in the parameter list: write `pub fn f(mut nums: Vec<i32>)`).
- Return types are exact: a `Vec<i32>` of indices is `Vec<i32>`, **not** `Vec<usize>`, even though indices are `usize` inside Rust. You cast at the end: `vec![j as i32, i as i32]`.
- Imports are yours: put `use std::collections::HashMap;` above the `impl` block.
- Linked lists and trees arrive as `Option<Box<ListNode>>` and `Option<Rc<RefCell<TreeNode>>>` (lessons 09 and 10 of this section).
- The judge's Rust version can lag behind the newest stable release (as of November 2026 check the version shown in the language dropdown). If a recent standard-library method does not compile there, that is why.

To test locally, copy the same shape into your own crate (the example does exactly this):

```rust
struct Solution;                       // the judge provides this line

impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut seen = std::collections::HashMap::new();
        for (i, &n) in nums.iter().enumerate() {
            if let Some(&j) = seen.get(&(target - n)) {
                return vec![j as i32, i as i32];
            }
            seen.insert(n, i);
        }
        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples_from_the_statement() {
        assert_eq!(Solution::two_sum(vec![2, 7, 11, 15], 9), vec![0, 1]);
        assert_eq!(Solution::two_sum(vec![3, 3], 6), vec![0, 1]);
    }
}
```

Run `cargo test`; paste only the `impl` block (and your `use` lines) into the judge. That is the whole workflow: **statement examples become `assert_eq!` tests first**, then you add your own edge cases (empty input, one element, duplicates, extreme values), then you submit.

```text
== 3. a LeetCode-shaped solution, tested locally ==
  two_sum([2, 7, 11, 15], 9) = [0, 1]
  two_sum([3, 3], 6)         = [0, 1]
```

**What just happened:** `seen` maps *a value we have passed* to *its index*. For each `n` we ask "have we already seen `target - n`?"; if so we return both indices, otherwise we remember `n`. One pass, one hash lookup per element: O(n) time and O(n) space, instead of the O(n²) pair-by-pair scan. Note the order: look up **before** inserting, otherwise `[3]` with target 6 would pair 3 with itself.

## 4. `i32`, `i64` and `usize`: casts that bite

Rust has no implicit number conversions. Indexes are `usize` (the size of a pointer: 64 bits on a modern PC), LeetCode's integers are mostly `i32`. Mixing them is a compile error, and real compiler messages say so clearly:

```rust
let nums = vec![10, 20, 30];
let i: i32 = 1;
println!("{}", nums[i]);
```

```text
error[E0277]: the type `[{integer}]` cannot be indexed by `i32`
   --> c1.rs:4:25
    |
  4 |     println!("{}", nums[i]);
    |                         ^ slice indices are of type `usize` or ranges of `usize`
    |
    = help: the trait `SliceIndex<[{integer}]>` is not implemented for `i32`
    = note: required for `Vec<{integer}>` to implement `Index<i32>`
```

(Two `help:` lines that point into the standard library's source are cut.) **How to read it:** the line with `^` and the sentence next to it carry the message: *indices are `usize`*. The fix is a cast (`nums[i as usize]`) or, better, to keep indices as `usize` from the start. The same goes for arithmetic:

```rust
let mut best: i32 = 0;
best += nums.len();      // len() is usize
```

```text
error[E0308]: mismatched types
 --> c2.rs:5:13
  |
5 |     best += nums.len();
  |             ^^^^^^^^^^ expected `i32`, found `usize`

error[E0277]: cannot add-assign `usize` to `i32`
   --> c2.rs:5:10
    |
  5 |     best += nums.len();
    |          ^^ no implementation for `i32 += usize`
```

And the return type of a function that must give an `i32` count:

```text
error[E0308]: mismatched types
 --> c5.rs:5:9
  |
3 |     pub fn first(nums: Vec<i32>) -> i32 {
  |                                     --- expected `i32` because of return type
4 |         let n = nums.len();
5 |         n
  |         ^ expected `i32`, found `usize`
  |
help: you can convert a `usize` to an `i32` and panic if the converted value doesn't fit
  |
5 |         n.try_into().unwrap()
  |          ++++++++++++++++++++
```

**How to read these:** each error points at the exact expression and says what type it expected versus found. In DSA code the usual cure is `as`: `n as i32`, `i as usize`. But `as` **never fails, it silently truncates or wraps**, which is a trap:

```text
== 4. i32 <-> usize: casts that bite ==
  -1i32 as usize          = 18446744073709551615
  usize::try_from(-1i32).is_err() = true
  3_000_000_000u32 as i32 = -1294967296
  300i32 as u8            = 44
  nums[idx] = 30 (idx is already usize: no cast needed)
```

**What just happened:** `-1i32 as usize` reinterprets the bits of −1 as a 64-bit unsigned number, 2⁶⁴ − 1; using it as an index would panic with "index out of bounds". `3_000_000_000u32 as i32` and `300i32 as u8` keep only the low bits, so the value changes. `usize::try_from(x)` (or `x.try_into()`) returns a `Result` and refuses instead. Rule of thumb: **`as` is fine when you know the value fits** (a length converted to `i32` for a LeetCode answer); use `try_from` when you do not.

| Conversion | Write it as | Safe when |
|---|---|---|
| `usize` → `i32` (a length or index in the answer) | `n as i32` | the value is below 2³¹ (LeetCode limits are) |
| `i32` → `usize` (an index) | `i as usize` | `i >= 0` is known; otherwise `usize::try_from(i)` |
| `i32` → `i64` (widening) | `i64::from(x)` or `x as i64` | always |
| `u8` → `i32` (a character code) | `i32::from(b)` | always |
| `i64` → `i32` (narrowing) | `i32::try_from(x)` | you check the `Result` |

## 5. Overflow: decide what should happen

In Python `2**31 + 1` is just a number. In Rust an `i32` has a fixed range, and **what happens beyond it depends on the build**:

- A **debug** build (`cargo run`, `cargo test`) *panics*: "attempt to add with overflow".
- A **release** build (`--release`) **wraps around silently** by default (a project can switch checks on). LeetCode's judge is a build you do not control, so never rely on either behaviour.
- If the compiler can see the overflow at compile time, it refuses:

```rust
let x: i32 = i32::MAX;
let y = x + 1;
```

```text
error: this arithmetic operation will overflow
 --> c3.rs:3:13
  |
3 |     let y = x + 1;
  |             ^^^^^ attempt to compute `i32::MAX + 1_i32`, which would overflow
  |
  = note: `#[deny(arithmetic_overflow)]` on by default
```

So write down which behaviour you **mean**. Rust gives you one method family per meaning:

```text
== 5. overflow: checked, wrapping, saturating, overflowing ==
  checked_add     = None
  wrapping_add    = -2147483648
  saturating_add  = 2147483647
  overflowing_add = (-2147483648, true)
  widen to i64    = 2147483648
  rolling hash of "hello" (wrapping on purpose) = 585857889
```

| You want | Method | Result for `i32::MAX + 1` |
|---|---|---|
| "tell me if it overflowed" | `checked_add` → `Option` | `None` |
| modular arithmetic (hashes, wrap-around counters) | `wrapping_add` | `-2147483648` |
| "stop at the limit" (clamping) | `saturating_add` | `2147483647` |
| the wrapped value **and** a flag | `overflowing_add` → `(value, bool)` | `(-2147483648, true)` |
| "it never overflows, I need room" | widen: `a as i64 + 1` | `2147483648` |

**What just happened:** the same sum, five different meanings. The last line is a **rolling hash**: multiplying by 31 and adding the next byte overflows quickly, and that is intended, so we say `wrapping_mul` and `wrapping_add`. Python code that does `h = (h * 31 + b) % 2**32` maps to exactly this. For problems whose statement says "return 0 if it overflows" (Reverse Integer, [LeetCode 7](https://leetcode.com/problems/reverse-integer/), Medium) use `checked_mul`/`checked_add`; for "answer modulo 10⁹ + 7" use `i64` or `u64` and `%` after each multiplication, because `(10⁹ + 6)²` does not fit in an `i32`.

## 6. `usize` underflow and grid neighbours

`usize` cannot be negative, so `i - 1` at `i == 0` is an overflow too, and it is the most common crash in Rust DSA code:

```rust
let nums: Vec<i32> = std::env::args().map(|_| 5).collect();
let mut i: usize = nums.len() - nums.len();   // 0, but the compiler cannot tell
i -= 1;
```

```text
thread 'main' (54019) panicked at c4.rs:4:5:
attempt to subtract with overflow
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

(The number in parentheses is the thread id and changes on every run.) Built with `-O` the same program prints `18446744073709551615` and carries on with a nonsense index. Three habits remove the problem:

```text
== 6. usize underflow and grid neighbours ==
  0usize.checked_sub(1)    = None
  0usize.saturating_sub(1) = 0
  3usize.abs_diff(7)       = 4
  neighbours of (0, 3) in a 3x4 grid: [(1, 3), (0, 2)]
```

1. **Test before subtracting:** `if i > 0 { … i - 1 … }`.
2. **Use `checked_sub`, `saturating_sub` or `abs_diff`:** `a.abs_diff(b)` is the distance between two `usize`s without ever going negative.
3. **Go signed for direction arithmetic:** convert to `i32`, add the offset, bounds-check, convert back. The example does that for the four neighbours of a grid cell:

```rust
for (dr, dc) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
    let nr = r as i32 + dr;
    let nc = c as i32 + dc;
    if nr >= 0 && nr < rows as i32 && nc >= 0 && nc < cols as i32 {
        around.push((nr as usize, nc as usize));
    }
}
```

**What just happened:** the cell `(0, 3)` sits in the top-right corner of a 3×4 grid, so "up" (row −1) and "right" (column 4) are rejected and only `(1, 3)` and `(0, 2)` remain. The cast to `i32` happens *before* the add, so −1 is representable; the cast back happens *after* the check, so it is safe. Grid problems appear in [lesson 02](02_vec_and_slices_internals.md) and again in the graphs lesson of this section.

## From Python

| Python | Rust | Mental-model shift |
|---|---|---|
| `a[i - 1]` with `i = 0` quietly reads the **last** item | `a[i - 1]` panics in debug (underflow) and reads garbage-index in release | Negative indices do not exist; test first |
| `x in my_list` | `my_list.contains(&x)` | pass a **reference**; same O(n) |
| `x in my_set` | `my_set.contains(&x)` | same O(1) on average |
| `len(a) // 2` | `a.len() / 2` | integer `/` on integers already truncates |
| `2**31 + 1` is fine | `i32` wraps or panics | choose `i64`, `checked_*` or `wrapping_*` on purpose |
| `return [i, j]` | `vec![i as i32, j as i32]` | cast at the boundary |
| `import timeit` | `Instant::now()` / `elapsed()` | measure in `--release` |

```python
def two_sum(nums, target):
    seen = {}
    for i, n in enumerate(nums):
        if target - n in seen:
            return [seen[target - n], i]
        seen[n] = i
```

The Rust version in section 3 has the same shape, line for line. What changed is not the algorithm but the **contract**: types for numbers, and costs that the standard library documents.

## Visualize it

How the time grows as `n` grows, for the shapes you will meet most:

```mermaid
flowchart LR
    A["O(1)<br/>index, push, hash lookup"] --> B["O(log n)<br/>binary search, BTreeMap, heap push"]
    B --> C["O(n)<br/>scan, contains, one pass"]
    C --> D["O(n log n)<br/>sort"]
    D --> E["O(n squared)<br/>nested loops, insert at front n times"]
    E --> F["O(2 to the n)<br/>all subsets"]
```

A rough budget helps when reading a problem's limits. A judge allows about 10⁸ simple operations per second, so:

| Input size `n` | Largest affordable complexity |
|---|---|
| up to about 10 | O(n!) (permutations) |
| up to about 20 | O(2ⁿ) (subsets, bitmask) |
| up to about 500 | O(n³) |
| up to about 5 000 | O(n²) |
| up to about 10⁵ to 10⁶ | O(n log n) |
| up to about 10⁷ and beyond | O(n) or O(log n) |

**Reading the picture:** each box is a different league. Moving one box to the right does not cost "a bit more", it changes what inputs are feasible. The second table is how you use it: read the constraint (`n ≤ 10⁵`), and you know an O(n²) idea is too slow *before* you write any code. These figures are a rule of thumb, not a guarantee.

## Common mistakes

- **Indexing with an `i32`.** Rust indexes with `usize` only (E0277). Keep loop variables `usize`; cast once at the edges.
- **`as` on a value that may not fit.** It never fails, it truncates: `-1i32 as usize` is 18446744073709551615. Use `try_from` or check the range first.
- **`i - 1` on a `usize` that may be 0.** Panics in debug, wraps in release. Test `i > 0`, or use `checked_sub`, `saturating_sub` or signed offsets.
- **Summing into an `i32`.** Sums of up to 10⁵ numbers of size 10⁴ overflow it. Accumulate in `i64` and cast at the end.
- **Relying on overflow behaviour.** Debug panics, release wraps. Say what you mean with `checked_*` / `wrapping_*` / `saturating_*`.
- **Returning `Vec<usize>` for a LeetCode answer.** The judge's signature says `Vec<i32>`; the compiler will refuse. Cast with `as i32`.
- **Benchmarking a debug build.** It can be 10–100× slower and shifts the conclusion. Use `--release` and `std::hint::black_box`.
- **Choosing by Big-O alone for small `n`.** A sorted `Vec` with `binary_search` beat `HashSet` in section 2. Measure when `n` is small and speed matters.
- **Forgetting `HashMap` iteration costs O(capacity).** Shrink or rebuild a map that has been emptied.

## Interview corner

**Q1. What is the amortized cost of `Vec::push`, and why is it not just O(1)?**

<details><summary>Answer</summary>

Amortized O(1). Most pushes write into spare capacity. When `len == capacity` the vector allocates a larger buffer and copies every element, which is O(n) for that one call. Because the capacity grows by a constant factor (the std docs do not promise a specific factor, only O(1) amortized), the copies are rare enough that the total for `n` pushes is O(n). `Vec::with_capacity(n)` avoids the copies when you know the size.
</details>

**Q2. Why can `contains` on a sorted `Vec` be replaced by `binary_search`, and when is a `HashSet` better?**

<details><summary>Answer</summary>

Sortedness lets you halve the search range each step: O(log n) instead of O(n), with no extra memory. A `HashSet` gives O(1) on average but costs memory, hashing time and needs `Hash + Eq`; it also loses order. For repeated lookups on static data a sorted `Vec` is often the fastest option in practice because it is contiguous in memory; for data that changes often, the set avoids O(n) inserts into the middle of the `Vec`.
</details>

**Q3. What happens when an `i32` overflows in Rust?**

<details><summary>Answer</summary>

In a debug build the program panics ("attempt to add with overflow"). In a release build the value wraps around (two's complement) by default unless overflow checks are enabled for the profile. If the compiler can prove the overflow at compile time, the `arithmetic_overflow` lint makes it a compile error. To be explicit, use `checked_*` (returns `Option`), `wrapping_*`, `saturating_*` or `overflowing_*`, or a wider type.
</details>

**Q4. Why does `0usize - 1` crash, and how do you write a loop over neighbours safely?**

<details><summary>Answer</summary>

`usize` is unsigned, so 0 − 1 is outside its range: panic in debug, wrap to `usize::MAX` in release. Safe options: check `i > 0` first; use `checked_sub`; use `abs_diff` for distances; or convert to signed (`i32`), add the offset, bounds-check against the dimensions, then convert back.
</details>

**Q5. Why does LeetCode's Rust signature take `Vec<i32>` by value, and what does that mean for your solution?**

<details><summary>Answer</summary>

The judge hands ownership of the input to your function. You may mutate it (declare the parameter `mut nums`), sort it in place, or consume it with `into_iter()` without cloning. You cannot return a reference into it. If you only need to read, borrow it inside the function (`&nums`).
</details>

**Q6. `HashMap` is O(1), `BTreeMap` is O(log n): why would you ever choose the B-tree?**

<details><summary>Answer</summary>

When you need **order**: sorted iteration, range queries (`range(a..b)`), nearest key, first/last key. A `HashMap` iterates in arbitrary order and cannot answer "the smallest key above x" without scanning everything. The B-tree also has no worst-case hash collisions and keeps good cache behaviour because each node holds several keys.
</details>

**Q7. Two ways to solve a problem: O(n²) with n up to 10⁵, or O(n log n). Which do you write?**

<details><summary>Answer</summary>

The O(n log n) one. 10⁵ squared is 10¹⁰ operations, far beyond the roughly 10⁸ simple operations per second a judge gives you; n log n is about 1.7 × 10⁶. Reading the constraints first and mapping them to a complexity budget is the standard first step.
</details>

## Exercises

Open `09-rust/code/exercises/src/ds_complexity.rs`, replace each `todo!()`, then run `cargo test -p exercises ds_complexity` (from `09-rust/code`) until all six tests pass. Reference solutions: `09-rust/code/solutions/src/ds_complexity.rs`.

### Exercise 1 — Two Sum in the judge's shape (easy)

`Solution::two_sum(nums: Vec<i32>, target: i32) -> Vec<i32>`: return the indices of the two numbers that add up to `target`, or an empty vector if there is none. Use one pass and a `HashMap`.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut seen: HashMap<i32, usize> = HashMap::new();
        for (i, &n) in nums.iter().enumerate() {
            if let Some(&j) = seen.get(&(target - n)) {
                return vec![j as i32, i as i32];
            }
            seen.insert(n, i);
        }
        vec![]
    }
}
```
Look up `target - n` before you insert `n`, so an element is never paired with itself. One pass, O(n) time.
</details>

### Exercise 2 — Contains Duplicate (easy)

`contains_duplicate(nums: Vec<i32>) -> bool`: is any value present twice? ([LeetCode 217](https://leetcode.com/problems/contains-duplicate/), Easy.) Hint: `HashSet::insert` returns `false` when the value was already in the set.

<details><summary>Solution</summary>

```rust
pub fn contains_duplicate(nums: Vec<i32>) -> bool {
    let mut seen = HashSet::new();
    nums.into_iter().any(|n| !seen.insert(n))
}
```
`any` stops at the first duplicate. The `!` turns "insert returned false (already there)" into "found a duplicate".
</details>

### Exercise 3 — A midpoint that cannot overflow (easy)

`safe_mid(lo: usize, hi: usize) -> usize` with `lo <= hi`: the midpoint, rounded down. `(lo + hi) / 2` overflows for huge values; write the version that never does.

<details><summary>Solution</summary>

```rust
pub fn safe_mid(lo: usize, hi: usize) -> usize {
    lo + (hi - lo) / 2
}
```
`hi - lo` is always valid because `lo <= hi`, and `lo + (hi - lo) / 2` never exceeds `hi`. This is the midpoint line you will use in every binary search ([lesson 03](03_binary_search_and_sorted_vecs.md)).
</details>

### Exercise 4 — Grid neighbours without underflow (medium)

`grid_neighbours(r, c, rows, cols) -> Vec<(usize, usize)>`: the in-bounds up, down, left, right neighbours **in that order**. No signed arithmetic and no wrap-around.

<details><summary>Solution</summary>

```rust
pub fn grid_neighbours(r: usize, c: usize, rows: usize, cols: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    if r > 0 {
        out.push((r - 1, c));
    }
    if r + 1 < rows {
        out.push((r + 1, c));
    }
    if c > 0 {
        out.push((r, c - 1));
    }
    if c + 1 < cols {
        out.push((r, c + 1));
    }
    out
}
```
`r > 0` guards `r - 1`; `r + 1 < rows` guards the other side, and it cannot overflow for real grid sizes. The signed-offset version in the example is the other standard way.
</details>

### Exercise 5 — Checked sum (medium)

`checked_sum(nums: &[i32]) -> Option<i32>`: the sum, or `None` if **any partial sum** overflows an `i32`. (Notice the test `[i32::MAX, 1, -5]`: it overflows midway even though the true total fits in 32 bits.)

<details><summary>Solution</summary>

```rust
pub fn checked_sum(nums: &[i32]) -> Option<i32> {
    nums.iter().try_fold(0i32, |acc, &n| acc.checked_add(n))
}
```
`try_fold` stops at the first `None`. Using `checked_add` at each step is the only way to notice a mid-way overflow.
</details>

### Exercise 6 — Reverse Integer (hard)

`Solution::reverse(x: i32) -> i32`: reverse the decimal digits (`-123` → `-321`, `120` → `21`); return `0` if the result does not fit in an `i32`. ([LeetCode 7](https://leetcode.com/problems/reverse-integer/), Medium.) Do not use `i64`: use `checked_mul` and `checked_add`.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn reverse(x: i32) -> i32 {
        let mut x = x;
        let mut out: i32 = 0;
        while x != 0 {
            let digit = x % 10;
            x /= 10;
            out = match out.checked_mul(10).and_then(|v| v.checked_add(digit)) {
                Some(v) => v,
                None => return 0,
            };
        }
        out
    }
}
```
`%` and `/` keep the sign in Rust, so negative inputs work without special cases (`-123 % 10 == -3`). `checked_mul(10)` and `checked_add(digit)` return `None` the moment the value leaves the `i32` range, and we return 0 as the statement asks. `i32::MIN` reversed is `-8463847412`, which overflows, so it also gives 0.
</details>

## Recap

- Big-O says how cost grows with `n`; read the constraint of a problem first and map it to a budget.
- `Vec`: O(1) index and push, O(n) insert or remove in the middle. `VecDeque`: O(1) at both ends. `HashMap`/`HashSet`: O(1) on average, arbitrary order. `BTreeMap`/`BTreeSet`: O(log n), sorted. `BinaryHeap`: O(log n) push and pop, O(1) peek.
- Constants matter at small `n`: measure with `--release` before believing a Big-O ranking.
- LeetCode's Rust shape is `impl Solution` with owned arguments and `i32` results; test it locally with `assert_eq!`.
- Indexes are `usize`, LeetCode numbers are `i32`: cast deliberately; `as` truncates silently, `try_from` does not.
- Say what overflow should do: `checked_*`, `wrapping_*`, `saturating_*`, or a wider type. Debug panics and release wraps by default.
- Guard `usize` subtraction: test first, `checked_sub`, `abs_diff`, or signed offsets.

## Go deeper

- [std::collections — "Which collection should I use?"](https://doc.rust-lang.org/std/collections/index.html) — the official performance tables this lesson's table is based on.
- [The Rust Book — Data Types (integer overflow)](https://doc.rust-lang.org/book/ch03-02-data-types.html) — integer overflow behaviour and the `wrapping_`, `checked_`, `overflowing_` and `saturating_` families.
- [Rust by Example — Casting](https://doc.rust-lang.org/rust-by-example/types/cast.html) — what `as` does for every pair of numeric types.
- [Rust Reference — Numeric cast semantics](https://doc.rust-lang.org/reference/expressions/operator-expr.html#numeric-cast) — the precise rules for truncation and saturation.
- [Rust std — `i32` methods](https://doc.rust-lang.org/std/primitive.i32.html) — `checked_add`, `abs_diff`, `rem_euclid` and the rest.
- [Big-O Cheat Sheet](https://www.bigocheatsheet.com/) — complexity of common algorithms and structures, language-neutral.
- [LeetCode — Two Sum](https://leetcode.com/problems/two-sum/) (Easy) · [Contains Duplicate](https://leetcode.com/problems/contains-duplicate/) (Easy) · [Reverse Integer](https://leetcode.com/problems/reverse-integer/) (Medium) · [Palindrome Number](https://leetcode.com/problems/palindrome-number/) (Easy) · [String to Integer (atoi)](https://leetcode.com/problems/string-to-integer-atoi/) (Medium) — practice, in this order. Palindrome Number rewards a digit loop with no string; atoi is an overflow-clamping exercise (`saturating_*`).

**Next:** [lesson 02 — Vec and slices internals](02_vec_and_slices_internals.md).
