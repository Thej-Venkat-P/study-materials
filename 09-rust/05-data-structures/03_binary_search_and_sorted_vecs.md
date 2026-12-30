# Binary search and sorted vecs — `bisect` in Rust, and the half-open habit that prevents underflow

**09 · Rust › Data structures · Lesson 03** · ~75 min · Level: Core · Prerequisites: [Lesson 02 — Vec and slices internals](02_vec_and_slices_internals.md), [Lesson 01 — Complexity and DSA in Rust](01_complexity_and_dsa_in_rust.md), [Lesson 09 — Enums and pattern matching](../01-basics/09_enums_and_pattern_matching.md), [Python `bisect` and sorted lists](../../01-python/04-data-structures/06_bisect_and_sorted_lists.ipynb) · updated: 2026-11-22

> **Run the example:** `cargo run -p examples --bin d03_binary_search_and_sorted_vecs` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises ds_binary_search` · solutions in `code/solutions/src/ds_binary_search.rs` (`cargo test -p solutions`)
> **Toolchain used for the outputs and errors below:** `rustc 1.99.1 (2026-10-13)`, as of November 2026.

## What you'll learn

- Use `binary_search` and read its `Result<usize, usize>` (found here / would go here).
- Express Python's `bisect_left` and `bisect_right` with `partition_point`, and count items in a range with two of them.
- Keep a `Vec` sorted by inserting at the found index, and know what that costs.
- Binary-search records with `binary_search_by_key`, and floats with `binary_search_by` and `total_cmp`.
- Write a binary search by hand on a **half-open range** `[lo, hi)` so that `usize` never underflows.
- Recognise **binary search on the answer** and solve problems like Koko Eating Bananas and integer square root.

## Big picture

Binary search finds a value in a **sorted** sequence by looking at the middle and discarding the half that cannot contain it. Each step halves the range, so a million items take about 20 comparisons and a hundred million about 27 (measured below). It is the simplest example of an O(log n) algorithm, and it is the building block behind sorted containers, "find the first index where a condition holds", and a whole family of "find the smallest value that works" problems.

An everyday picture: guessing a number between 1 and 100 when a friend only answers "higher" or "lower". Always guess the middle and you need at most 7 guesses. The skill in DSA is *noticing* that a problem has this "higher or lower" shape even when no array is in sight.

| Python | Rust | Returns |
|---|---|---|
| `bisect.bisect_left(a, x)` | `a.partition_point(\|&y\| y < x)` | first index with `a[i] >= x` |
| `bisect.bisect_right(a, x)` | `a.partition_point(\|&y\| y <= x)` | first index with `a[i] > x` |
| `x in a` (sorted `a`, fast) | `a.binary_search(&x).is_ok()` | found or not |
| `bisect.insort(a, x)` | `a.insert(pos, x)` with `pos` from the above | O(n) |
| `sortedcontainers` | `BTreeSet` / `BTreeMap` ([lesson 06](06_btreemap_and_btreeset_sorted_containers.md)) | O(log n) insert |

## 1. `binary_search`: found, or where it belongs

`slice::binary_search(&x)` requires `T: Ord` and a slice sorted in ascending order (the docs: results on an unsorted slice are unspecified, no memory unsafety). It returns a `Result<usize, usize>`:

- `Ok(i)`: the value is at index `i`.
- `Err(i)`: the value is absent, and `i` is the index where it **would be inserted** to keep the order.

```rust
let a = [1, 2, 4, 4, 4, 7, 9];
for t in [7, 3, 0, 10] {
    println!("binary_search({t:>2}) = {:?}", a.binary_search(&t));
}
println!("{:?}", a.binary_search(&4));
```

```text
== 1. binary_search returns Result<usize, usize> ==
  a = [1, 2, 4, 4, 4, 7, 9]
  binary_search( 7) = Ok(5)
  binary_search( 3) = Err(2)
  binary_search( 0) = Err(0)
  binary_search(10) = Err(7)
  binary_search(4) with duplicates: Ok(4) (any of indices 2..=4)
```

**What just happened:** 7 sits at index 5, so `Ok(5)`. 3 is missing; it belongs between `2` (index 1) and `4` (index 2), so `Err(2)`. `Err(0)` means "before everything" and `Err(7)` (the length) means "after everything". The last line is the catch: with three equal `4`s, the std docs say **any** matching index may be returned (the choice is deterministic but may change between Rust versions), here index 4. If you need the *first* or *last* one, do not use `binary_search`; use the bounds of the next section.

Because `binary_search` returns a `Result` and not an index, forgetting to unpack it is a compile error, not a runtime surprise:

```rust
let a = [1, 2, 4, 7];
let i: usize = a.binary_search(&4);
```

```text
error[E0308]: mismatched types
 --> b2.rs:3:20
  |
3 |     let i: usize = a.binary_search(&4);
  |            -----   ^^^^^^^^^^^^^^^^^^^ expected `usize`, found `Result<usize, usize>`
  |            |
  |            expected due to this
  |
  = note: expected type `usize`
             found enum `Result<usize, usize>`
```

**How to read it:** the compiler shows the *expected* type (from your annotation) and the *found* one. To get "the index where it is or would be" in one number, use `a.binary_search(&x).unwrap_or_else(|p| p)` (both arms hold an index).

Floats are not `Ord` (NaN), so `binary_search` refuses them:

```text
error[E0277]: the trait bound `{float}: Ord` is not satisfied
    --> b1.rs:3:24
     |
   3 |     println!("{:?}", a.binary_search(&2.5));
     |                        ^^^^^^^^^^^^^ the trait `Ord` is not implemented for `{float}`
     |
     = help: the following other types implement trait `Ord`:
               i128
               i16
               i32
               i64
               i8
               isize
               u128
               u16
             and 4 others
```

(A `note:` pointing into the standard library's source is cut.) **How to read it:** the `help:` lists the types that are `Ord`; `f64` is not among them. The fix is `a.binary_search_by(|x| x.total_cmp(&2.5))` (section 4).

## 2. `partition_point`: `bisect_left` and `bisect_right`

`partition_point(pred)` assumes the slice is **partitioned** by `pred`: every item for which `pred` is true comes before every item for which it is false. It returns the index of the first item where `pred` is false (the length, if there is none). If the slice is not partitioned the answer is "unspecified and meaningless" (the docs' words), so the predicate must be monotone.

Choose the predicate and you choose the bisect:

- `|&y| y < x`: true for everything strictly below `x`, so the result is the first index with `a[i] >= x`: **`bisect_left`**, also called the *lower bound*.
- `|&y| y <= x`: true up to and including `x`, so the result is the first index with `a[i] > x`: **`bisect_right`**, the *upper bound*.

```rust
fn lower_bound(a: &[i32], target: i32) -> usize { a.partition_point(|&x| x < target) }
fn upper_bound(a: &[i32], target: i32) -> usize { a.partition_point(|&x| x <= target) }
```

```text
== 2. partition_point is bisect_left / bisect_right ==
  target  lower_bound  upper_bound   (Python: bisect_left, bisect_right)
       0            0            0
       1            0            1
       3            2            2
       4            2            5
       8            6            6
       9            6            7
      10            7            7
  count of 4 = upper - lower = 3
  count in 2..=7 = 5
  by hand agrees: true
```

**What just happened:** the table is the same one Python's `bisect_left(a, t)` and `bisect_right(a, t)` print for `a = [1, 2, 4, 4, 4, 7, 9]` (checked against CPython while writing this lesson). Read row `t = 4`: the three 4s occupy indices 2, 3, 4, so the lower bound is 2 and the upper bound is 5. Row `t = 3`: both bounds are 2 (an absent value has equal bounds: that is the test for "not present"). Two bounds give you counting: `upper - lower` is how many 4s there are (3), and `upper_bound(7) - lower_bound(2)` is how many items lie in the closed range 2..=7 (5: the `2`, three `4`s and the `7`). The last line checks the hand-written version of section 5 against `partition_point` on twelve targets.

The mapping to the other `bisect` features:

| Python | Rust |
|---|---|
| `bisect_left(a, x, lo, hi)` | `lo + a[lo..hi].partition_point(\|&y\| y < x)` |
| `bisect_left(a, x, key=f)` | `a.partition_point(\|r\| f(r) < x)` |
| `insort_left(a, x)` | `a.insert(a.partition_point(\|&y\| y < x), x)` |
| `insort_right(a, x)` | `a.insert(a.partition_point(\|&y\| y <= x), x)` |

## 3. Keeping a `Vec` sorted

Find the position with `partition_point`, then `insert` there:

```rust
let mut sorted = vec![10, 20, 30, 40];
for x in [25, 5, 50, 20] {
    let pos = sorted.partition_point(|&y| y < x);   // insert before equal items
    sorted.insert(pos, x);
}
```

```text
== 4. keeping a Vec sorted ==
  insert 25 at 2 -> [10, 20, 25, 30, 40]
  insert  5 at 0 -> [5, 10, 20, 25, 30, 40]
  insert 50 at 6 -> [5, 10, 20, 25, 30, 40, 50]
  insert 20 at 2 -> [5, 10, 20, 20, 25, 30, 40, 50]
  binary_search(&99).unwrap_or_else(|p| p) = 8 (the insertion point)
```

**What just happened:** each new value found its slot in O(log n), and `insert` then shifted the tail one place right, which is O(n) ([lesson 02](02_vec_and_slices_internals.md)). The new `20` went to index 2, in front of the existing `20`, because the predicate was `y < x`; with `y <= x` it would have gone behind it. The last line shows `unwrap_or_else(|p| p)` collapsing `Ok`/`Err` into one index (the `Err` for 99 is 8, the length).

So a sorted `Vec` has **O(log n) search and O(n) insert**. That is excellent for data that is built once and queried many times, and fine up to a few tens of thousands of items with mixed inserts. When you need many inserts *and* order queries, move to `BTreeSet`/`BTreeMap` ([lesson 06](06_btreemap_and_btreeset_sorted_containers.md)), the Rust answer to Python's `sortedcontainers`.

## 4. Records and floats: `_by_key` and `_by`

Real data is rarely bare numbers. `binary_search_by_key(&key, |item| key_of(item))` searches a slice of structs that is sorted by that key; `binary_search_by(|item| ordering)` takes any comparison closure that returns how the *item* compares to what you look for.

```rust
let events = [Event { time: 5, name: "boot" }, Event { time: 9, name: "login" },
              Event { time: 12, name: "click" }, Event { time: 20, name: "logout" }];
events.binary_search_by_key(&12, |e| e.time)          // Ok(2)
events.partition_point(|e| e.time <= 12)              // first event after time 12
temps.binary_search_by(|x| x.total_cmp(&1.25))        // floats
```

```text
== 5. records: binary_search_by_key and _by ==
  by_key(12): Ok("click")
  by_key(13): Err(3)
  first event after time 12: Some(Event { time: 20, name: "logout" })
  f64 via binary_search_by + total_cmp: Ok(2)
```

**What just happened:** the first call found time 12 at index 2 (and `.map(|i| events[i].name)` turned that index into the name). Time 13 is absent and would sit at index 3. `partition_point` with `<=` answered "what is the first event strictly after 12?" without any equality test, which is the usual shape of range queries over timestamps. For `f64`, `total_cmp` supplies the missing total order, so the search works as long as the slice was sorted with the same comparison.

## 5. Writing it by hand: the half-open range

Sometimes the standard methods do not fit (the search is over a *condition*, not a slice). The version below is the one to memorize because it never underflows:

```rust
fn lower_bound_by_hand(a: &[i32], target: i32) -> usize {
    let (mut lo, mut hi) = (0, a.len());      // search the half-open range [lo, hi)
    while lo < hi {
        let mid = lo + (hi - lo) / 2;          // no overflow, see lesson 01
        if a[mid] < target { lo = mid + 1; }   // the answer is to the right of mid
        else               { hi = mid; }       // mid could be the answer: keep it
    }
    lo
}
```

**Invariant** (the sentence that keeps you out of off-by-one trouble): *every index below `lo` holds an item `< target`, every index at or above `hi` holds an item `>= target`; the answer lies in `[lo, hi]`.* Each iteration shrinks `hi - lo`, and when `lo == hi` the range is empty and `lo` is the answer.

```mermaid
flowchart TD
    A["lo = 0, hi = len"] --> B{"lo < hi ?"}
    B -->|"no"| R["answer is lo"]
    B -->|"yes"| C["mid = lo + (hi - lo) / 2"]
    C --> D{"a[mid] < target ?"}
    D -->|"yes"| E["lo = mid + 1"]
    D -->|"no"| F["hi = mid"]
    E --> B
    F --> B
```

The popular alternative, a **closed** range `lo <= hi` with `hi = mid - 1`, is a trap in Rust because the indices are `usize`:

```rust
let (mut lo, mut hi) = (0usize, a.len() - 1);
while lo <= hi {
    ...
    hi = mid - 1;   // underflows when mid == 0
}
```

```text
thread 'main' (61012) panicked at b3.rs:10:18:
attempt to subtract with overflow
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

(Searching for `1` in `[5, 6, 7]`: `mid` reaches 0, the item is too big, and `hi = mid - 1` is `0 - 1`. The thread id in the parentheses changes on every run. Searching for `5`, which is found at index 0, does not crash, which is how such bugs survive until a hidden test.) The same code also breaks on an empty slice, because `a.len() - 1` underflows. The half-open form has no `- 1` anywhere, so none of this can happen. **Use `[lo, hi)` for every binary search in Rust.**

How many steps does it take? The example counts the comparisons `binary_search_by` makes to find the **last** item:

```text
== 3. how many comparisons does it take? ==
  n =        1000: 11 comparisons to find the last item (log2 n = 10.0)
  n =     1000000: 21 comparisons to find the last item (log2 n = 19.9)
  n =   100000000: 28 comparisons to find the last item (log2 n = 26.6)
```

**What just happened:** multiplying the input by 1000 added only about 10 comparisons: that is what O(log n) means in practice. The counts sit slightly above `log₂ n` (the exact number depends on the implementation); the point is the growth, not the figure.

## 6. Binary search on the answer

Many problems have no sorted array, but the answer lives in a numeric range and a yes/no test **flips exactly once** along it. Example: Koko eats bananas ([LeetCode 875](https://leetcode.com/problems/koko-eating-bananas/), Medium). There are piles of bananas, `h` hours to finish, and Koko eats `speed` bananas per hour from one pile at a time (a pile of 7 at speed 4 takes 2 hours). What is the **smallest** speed that finishes in time?

- A speed that is *fast enough* stays fast enough when increased: the test `hours(speed) <= h` is false for small speeds and true from some point on.
- That is a partitioned range, so we binary-search the speed itself, between 1 and the largest pile.

```rust
let hours = |speed: i64| -> i64 { piles.iter().map(|&p| (p as i64 + speed - 1) / speed).sum() };
let (mut lo, mut hi) = (1i64, *piles.iter().max().unwrap() as i64);
while lo < hi {
    let mid = lo + (hi - lo) / 2;
    if hours(mid) <= h { hi = mid; }       // fast enough: the answer is mid or smaller
    else               { lo = mid + 1; }   // too slow
}
```

```text
== 6. binary search on the answer (Koko eats bananas) ==
  piles [3, 6, 7, 11], h = 8: minimum speed 4
  piles [3, 6, 7, 11], h = 5: minimum speed 7
  piles [3, 6, 7, 11], h = 4: minimum speed 11
  (piles = [30, 11, 23, 4, 20], h = 6 -> 23)
```

**What just happened:** with 8 hours, speed 4 takes `1 + 2 + 2 + 3 = 8` hours, exactly enough, while speed 3 takes `1 + 2 + 3 + 4 = 10`. With 4 hours (one per pile) Koko must finish the biggest pile in one hour, so the speed is 11. `(p + speed - 1) / speed` is integer **ceiling division**. We use `i64` for the hour counts so a pile of 10⁹ bananas at speed 1 cannot overflow an `i32`. The search takes about `log₂(max pile)` rounds and each costs O(n), so O(n log m) in total.

The recipe for every "minimise the largest, maximise the smallest, smallest value such that …" problem:

1. Define `ok(x)`: *is x enough?* It must be monotone.
2. Bound the answer: `lo` is a value that may be the answer, `hi` one that surely works (or `hi` one past the range).
3. Loop `while lo < hi`, compute `mid`, set `hi = mid` if `ok(mid)` else `lo = mid + 1`.

Integer square root ([LeetCode 69](https://leetcode.com/problems/sqrtx/), Easy) is the same idea with `ok(m) = m * m <= x`, looking for the **largest** `m` (exercise 4).

## From Python

```python
import bisect

a = [1, 2, 4, 4, 4, 7, 9]
bisect.bisect_left(a, 4)      # 2
bisect.bisect_right(a, 4)     # 5
bisect.insort(a, 5)           # a stays sorted; O(n)
i = bisect.bisect_left(a, x)
found = i < len(a) and a[i] == x
```

```rust
let mut a = vec![1, 2, 4, 4, 4, 7, 9];
a.partition_point(|&y| y < 4);        // 2
a.partition_point(|&y| y <= 4);       // 5
let p = a.partition_point(|&y| y < 5);
a.insert(p, 5);                       // stays sorted; O(n)
let found = a.binary_search(&x).is_ok();
```

| Python | Rust | The shift |
|---|---|---|
| `bisect` module, functions on lists | methods on every slice | no import; works on arrays, `Vec`, sub-slices |
| `bisect_left` and `bisect_right` are two functions | one `partition_point` with a predicate | you choose `<` or `<=` yourself |
| `found = i < len(a) and a[i] == x` | `binary_search(&x)` returns `Ok`/`Err` | the "found?" test is in the type |
| `key=` argument (3.10+) | closures: `_by_key`, `_by`, or the predicate | any key is a closure |
| works for any comparable | needs `Ord` (floats: use `total_cmp`) | NaN has no order, so floats are explicit |
| `mid = (lo + hi) // 2` is safe | `(lo + hi) / 2` can overflow; and `hi - 1` can underflow | half-open range and `lo + (hi - lo) / 2` |

## Visualize it

A trace of the hand-written search for `target = 4` in `[1, 2, 4, 4, 4, 7, 9]` (lower bound), over the half-open range `[lo, hi)`:

| Step | `lo` | `hi` | `mid` | `a[mid]` | Test `a[mid] < 4` | Next range |
|---|---|---|---|---|---|---|
| 1 | 0 | 7 | 3 | 4 | no | `hi = 3`: `[0, 3)` |
| 2 | 0 | 3 | 1 | 2 | yes | `lo = 2`: `[2, 3)` |
| 3 | 2 | 3 | 2 | 4 | no | `hi = 2`: `[2, 2)` |
| end | 2 | 2 | | | `lo == hi` | **answer 2** |

```text
index:  0  1  2  3  4  5  6
value:  1  2  4  4  4  7  9
        <  <  >= >= >= >= >=        (a[i] < 4 ?)
              ^ the partition point = 2
```

**Reading the plot:** the predicate `a[i] < 4` is true on a prefix and false on the rest; binary search is nothing more than finding the boundary between them. Every step moves one end of `[lo, hi)` to `mid` or `mid + 1` and the range shrinks to empty in three steps here. Any "find the first index where something becomes true" problem, on an array or on an abstract range of answers, has this picture.

## Common mistakes

- **Using `binary_search` to find the first or last duplicate.** It returns *any* match. Use `partition_point` bounds.
- **Searching an unsorted slice.** No error, just wrong answers. Sort first, or check `a.is_sorted()` while debugging.
- **Mixing the comparison used to sort with the one used to search.** A slice sorted descending needs a reversed comparison in `binary_search_by` (`|x| y.cmp(x)`); sorted by `total_cmp` needs `total_cmp`.
- **Closed ranges with `hi = mid - 1` on `usize`.** Underflow at 0. Use `[lo, hi)` with `hi = mid`.
- **`(lo + hi) / 2`.** Can overflow for huge ranges; write `lo + (hi - lo) / 2`.
- **Infinite loops from `lo = mid`.** With `mid` rounded down, `lo = mid` never advances when `hi = lo + 1`. Use `lo = mid + 1` and `hi = mid`, or compute `mid` rounded up for the "largest ok" variant.
- **A non-monotone test in "binary search on the answer".** If `ok(x)` flips more than once, the loop returns nonsense. State the monotonicity explicitly.
- **Forgetting that `insert` is O(n).** A sorted `Vec` built by many inserts is O(n²) overall; sort once at the end, or use a `BTreeSet`.
- **Overflow in `mid * mid`.** Squaring an `i32` near the limit overflows; compute in `i64` (exercise 4).
- **Unwrapping a `binary_search` that may be `Err`.** Use `unwrap_or_else(|p| p)` when you want the insertion point, and `is_ok()` for membership.

## Interview corner

**Q1. What does `binary_search` return when the item is missing, and how do you use it?**

<details><summary>Answer</summary>

`Err(i)` where `i` is the index at which the item could be inserted while keeping the slice sorted. So `v.binary_search(&x).unwrap_or_else(|p| p)` is "the index of `x` or where it belongs", and `v.insert(i, x)` after an `Err(i)` keeps the vector sorted.
</details>

**Q2. How do you get `bisect_left` and `bisect_right` in Rust?**

<details><summary>Answer</summary>

`partition_point` with a predicate that is true for the items that must stay on the left: `|&y| y < x` gives `bisect_left` (first index with an item `>= x`), `|&y| y <= x` gives `bisect_right` (first index with an item `> x`). The number of copies of `x` is the difference of the two.
</details>

**Q3. Why prefer a half-open range `[lo, hi)` in Rust?**

<details><summary>Answer</summary>

Indices are `usize`. The closed form needs `hi = mid - 1`, which underflows when `mid` is 0, and `len - 1` on an empty slice also underflows. The half-open form uses `hi = mid` and `lo = mid + 1`, never subtracts one, and handles an empty slice (`lo == hi == 0`) without a special case.
</details>

**Q4. What is binary search on the answer, and when does it apply?**

<details><summary>Answer</summary>

Instead of searching an array you search a numeric range of candidate answers using a monotone yes/no test: `ok(x)` is false up to some threshold and true afterwards (or the reverse). Typical statements: "minimum speed/capacity/days such that it can be done in time", "largest value such that …". Cost is `log(range)` rounds times the cost of `ok`. Examples: Koko Eating Bananas, Capacity to Ship Packages, integer square root.
</details>

**Q5. The array is rotated sorted, say `[4, 5, 6, 7, 0, 1, 2]`. How do you search it in O(log n)?**

<details><summary>Answer</summary>

At each step one of the two halves around `mid` is sorted: compare `nums[lo]` with `nums[mid]` to tell which. Then check whether the target lies inside the sorted half's bounds; if yes search that half, otherwise the other. Each step still halves the range, so O(log n). Use a half-open range to avoid `mid - 1` underflow.
</details>

**Q6. A sorted `Vec` with binary search versus `HashSet` versus `BTreeSet` for lookups?**

<details><summary>Answer</summary>

Sorted `Vec`: O(log n) lookup, contiguous memory (cache-friendly, often the fastest in practice for static data), O(n) insert, supports bounds and ranges. `HashSet`: O(1) average lookup, no order. `BTreeSet`: O(log n) for everything including insert and range queries. Build once and query often: sorted `Vec`. Frequent inserts plus order queries: `BTreeSet`. Only membership: `HashSet`.
</details>

## Exercises

Open `09-rust/code/exercises/src/ds_binary_search.rs`, replace each `todo!()`, then run `cargo test -p exercises ds_binary_search` (from `09-rust/code`) until all six tests pass. Reference solutions: `09-rust/code/solutions/src/ds_binary_search.rs`.

### Exercise 1 — The two bounds (easy)

`lower_bound(a: &[i32], target: i32) -> usize` and `upper_bound(a: &[i32], target: i32) -> usize` for a sorted slice: Python's `bisect_left` and `bisect_right`. Use `partition_point`; both return `a.len()` when there is no such index.

<details><summary>Solution</summary>

```rust
pub fn lower_bound(a: &[i32], target: i32) -> usize {
    a.partition_point(|&x| x < target)
}

pub fn upper_bound(a: &[i32], target: i32) -> usize {
    a.partition_point(|&x| x <= target)
}
```
Only the predicate differs: strictly smaller (`<`) for the first position of `target`, smaller-or-equal (`<=`) for the position after its last copy.
</details>

### Exercise 2 — Search Insert Position (easy)

`Solution::search_insert(nums: Vec<i32>, target: i32) -> i32` ([LeetCode 35](https://leetcode.com/problems/search-insert-position/), Easy): the index of `target` in a sorted vector of distinct values, or the index where it would be inserted.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn search_insert(nums: Vec<i32>, target: i32) -> i32 {
        lower_bound(&nums, target) as i32
    }
}
```
That is exactly the lower bound: it is the index of `target` if present, otherwise the insertion point. The `as i32` is the boundary cast from [lesson 01](01_complexity_and_dsa_in_rust.md).
</details>

### Exercise 3 — First and Last Position (medium)

`Solution::search_range(nums: Vec<i32>, target: i32) -> Vec<i32>` ([LeetCode 34](https://leetcode.com/problems/find-first-and-last-position-of-element-in-sorted-array/), Medium): the first and last index of `target` in a sorted vector, or `[-1, -1]`.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn search_range(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let lo = lower_bound(&nums, target);
        let hi = upper_bound(&nums, target);
        if lo == hi {
            vec![-1, -1]
        } else {
            vec![lo as i32, hi as i32 - 1]
        }
    }
}
```
Equal bounds mean the value is absent (no index lies in `[lo, hi)`). Otherwise the last index is `upper_bound - 1`, which cannot underflow because `lo < hi` guarantees `hi >= 1`.
</details>

### Exercise 4 — Integer square root (medium)

`Solution::my_sqrt(x: i32) -> i32` ([LeetCode 69](https://leetcode.com/problems/sqrtx/), Easy): the largest `m` with `m * m <= x`, by binary search on the answer, without floating point. Watch for overflow: `my_sqrt(i32::MAX)` is `46340`.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn my_sqrt(x: i32) -> i32 {
        let x = x as i64;
        // Invariant: lo * lo <= x, and hi * hi > x (half-open search on [0, x + 1)).
        let (mut lo, mut hi) = (0i64, x + 1);
        while hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            if mid * mid <= x {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo as i32
    }
}
```
The invariant is `lo * lo <= x < hi * hi`; the loop ends when `hi - lo == 1`, so `lo` is the answer. Working in `i64` keeps `mid * mid` from overflowing (`46341² > i32::MAX`). Starting `hi` at `x + 1` makes `hi` a value that is surely too big.
</details>

### Exercise 5 — Koko Eating Bananas (medium)

`Solution::min_eating_speed(piles: Vec<i32>, h: i32) -> i32` ([LeetCode 875](https://leetcode.com/problems/koko-eating-bananas/), Medium): the smallest speed that eats all piles within `h` hours.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn min_eating_speed(piles: Vec<i32>, h: i32) -> i32 {
        let hours =
            |speed: i64| -> i64 { piles.iter().map(|&p| (p as i64 + speed - 1) / speed).sum() };
        let (mut lo, mut hi) = (1i64, piles.iter().copied().max().unwrap_or(1) as i64);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if hours(mid) <= h as i64 {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        lo as i32
    }
}
```
The closure `hours` is the monotone test. Ceiling division is `(p + speed - 1) / speed`; doing it in `i64` removes any overflow worry for large piles.
</details>

### Exercise 6 — Search in Rotated Sorted Array (hard)

`Solution::search(nums: Vec<i32>, target: i32) -> i32` ([LeetCode 33](https://leetcode.com/problems/search-in-rotated-sorted-array/), Medium): the vector was sorted ascending (distinct values) and then rotated at an unknown pivot, e.g. `[4, 5, 6, 7, 0, 1, 2]`. Return the index of `target` or `-1`, in O(log n). Use a half-open range.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn search(nums: Vec<i32>, target: i32) -> i32 {
        let (mut lo, mut hi) = (0usize, nums.len()); // half-open [lo, hi): hi - 1 never underflows
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if nums[mid] == target {
                return mid as i32;
            }
            if nums[lo] <= nums[mid] {
                // the left part [lo, mid] is sorted
                if nums[lo] <= target && target < nums[mid] {
                    hi = mid;
                } else {
                    lo = mid + 1;
                }
            } else if nums[mid] < target && target <= nums[hi - 1] {
                // the right part [mid, hi) is sorted
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        -1
    }
}
```
At every step one side of `mid` is sorted. `nums[lo] <= nums[mid]` says the left part `[lo, mid]` is sorted; then the target is there iff it lies between `nums[lo]` and `nums[mid]`. Otherwise the right part is sorted and we test it against `nums[hi - 1]` (the last item of the half-open range). The range always shrinks, an empty vector returns `-1` immediately, and nothing subtracts from an index that could be 0.
</details>

## Recap

- `binary_search(&x)` returns `Ok(index)` or `Err(insertion_point)`; with duplicates it may return any match.
- `partition_point(|&y| y < x)` is `bisect_left`; with `<=` it is `bisect_right`. Their difference counts copies, and equal bounds mean "absent".
- A sorted `Vec` has O(log n) search and O(n) insert; use `BTreeSet`/`BTreeMap` when inserts dominate.
- Records: `binary_search_by_key`, `binary_search_by`, and for floats `total_cmp`. The comparison must match the one used to sort.
- Write hand-made searches on `[lo, hi)` with `mid = lo + (hi - lo) / 2`, `lo = mid + 1`, `hi = mid`: no underflow, no overflow, empty input handled.
- Binary search on the answer needs a monotone yes/no test; compute in `i64` when squares or sums could overflow.

## Go deeper

- [std docs — slice::binary_search](https://doc.rust-lang.org/std/primitive.slice.html#method.binary_search) — the exact contract, including what happens with duplicates.
- [std docs — slice::partition_point](https://doc.rust-lang.org/std/primitive.slice.html#method.partition_point) — the requirement that the slice is partitioned by the predicate.
- [Python docs — bisect](https://docs.python.org/3/library/bisect.html) — the module this lesson mirrors, with the searching and sorted-insert recipes.
- [Rust by Example — Casting](https://doc.rust-lang.org/rust-by-example/types/cast.html) — the `as` rules that matter at the `i32`/`usize` boundary of every search.
- [Wikipedia — Binary search algorithm](https://en.wikipedia.org/wiki/Binary_search_algorithm) — the algorithm, its variants (leftmost and rightmost) and its history, including the long-lived midpoint overflow bug.
- LeetCode, practise in this order: [Binary Search](https://leetcode.com/problems/binary-search/) (Easy) · [Search Insert Position](https://leetcode.com/problems/search-insert-position/) (Easy) · [Sqrt(x)](https://leetcode.com/problems/sqrtx/) (Easy) · [Find First and Last Position of Element in Sorted Array](https://leetcode.com/problems/find-first-and-last-position-of-element-in-sorted-array/) (Medium) · [Koko Eating Bananas](https://leetcode.com/problems/koko-eating-bananas/) (Medium) · [Search in Rotated Sorted Array](https://leetcode.com/problems/search-in-rotated-sorted-array/) (Medium).

**Next:** [lesson 04 — Strings and bytes for DSA](04_strings_and_bytes_for_dsa.md).
