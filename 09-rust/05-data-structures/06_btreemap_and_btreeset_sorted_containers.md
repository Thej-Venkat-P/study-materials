# BTreeMap and BTreeSet — sorted containers, range queries, floor and ceiling

**09 · Rust › Data structures · Lesson 06** · ~75 min · Level: Core · Prerequisites: [Lesson 05 — HashMap and HashSet internals](05_hashmap_and_hashset_internals.md), [Lesson 03 — Binary search and sorted vecs](03_binary_search_and_sorted_vecs.md), [Lesson 10 — Collections](../01-basics/10_collections.md), [Python sortedcontainers](../../01-python/04-data-structures/07_sortedcontainers.ipynb) · updated: 2026-11-22

> **Run the example:** `cargo run -p examples --bin d06_btreemap_and_btreeset_sorted_containers` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises ds_btree` · solutions in `code/solutions/src/ds_btree.rs` (`cargo test -p solutions`)
> **Toolchain used for the outputs and errors below:** `rustc 1.99.1 (2026-10-13)`, as of November 2026.

## What you'll learn

- Explain how a `BTreeMap` stores its keys (a B-tree) and what each operation costs.
- Query a range of keys with `range`, including open ends and excluded bounds, in O(log n + k).
- Find the floor and ceiling of a value (largest item at most `x`, smallest item at least `x`) with `range(..=x).next_back()` and `range(x..).next()`.
- Use `first_key_value`, `last_key_value`, `pop_first`, `pop_last` and `split_off` to work at the ends and cut a map in two.
- Build a multiset with `BTreeMap<K, usize>`, and an interval map for calendar-style problems.
- Know what `std` cannot do (rank and select by position in O(log n)) and what to do instead.

## Big picture

A `HashMap` ([lesson 05](05_hashmap_and_hashset_internals.md)) answers "is this key here?" very fast but forgets order. A **sorted container** keeps its keys in order all the time, so it can also answer "what is the next key after 50?", "which keys lie between 20 and 70?" and "what is the smallest key?". Python's standard library has no such structure; people install `sortedcontainers` (`SortedList`, `SortedDict`, `SortedSet`) or maintain a list with `bisect`. Rust ships one in `std`: **`BTreeMap`** and **`BTreeSet`**.

An everyday picture: a dictionary on a shelf. Because the words are in alphabetical order you can open it near the right spot, and the neighbours of any word are one step away. A hash table is more like a pile of index cards sorted by a hash code: lookups are quick but there is no "next word".

| You need… | sorted `Vec` + `partition_point` | `HashMap` / `HashSet` | `BTreeMap` / `BTreeSet` |
|---|---|---|---|
| look up a key | O(log n) | O(1) average | O(log n) |
| insert / remove a key | O(n) | O(1) average | O(log n) |
| smallest / largest key | O(1) | O(n) | O(log n) (about O(1) in practice) |
| next / previous key (floor, ceiling) | O(log n) | O(n) | O(log n) |
| all keys in a range | O(log n + k) | O(n) | O(log n + k) |
| k-th smallest (select), rank of a key | O(1), O(log n) | O(n log n) | O(k) walk, **no** O(log n) in `std` |
| iterate in order | O(n) | needs a sort | O(n), already sorted |

(`k` is how many items the query returns.) The B-tree wins when you need **inserts and order queries together**. It is the structure behind "keep a window of recent values and find the closest one", calendars, interval sets and timelines.

## From Python

| Python (`sortedcontainers` unless noted) | Rust |
|---|---|
| `SortedSet(xs)` | `xs.into_iter().collect::<BTreeSet<_>>()` |
| `SortedDict` | `BTreeMap<K, V>` |
| `sl.add(x)` / `ss.add(x)` | `set.insert(x)` (returns `bool`: was it new?) |
| `ss.discard(x)` / `ss.remove(x)` | `set.remove(&x)` (returns `bool`; never raises) |
| `sl[0]`, `sl[-1]` | `set.first()`, `set.last()` (`Option<&T>`) |
| `sd.peekitem(0)` / `sd.peekitem(-1)` | `map.first_key_value()` / `map.last_key_value()` |
| `sl.pop(0)` / `sl.pop()` / `sd.popitem()` | `set.pop_first()` / `set.pop_last()` / `map.pop_last()` |
| `sl.irange(lo, hi)` | `set.range(lo..=hi)` (any range syntax) |
| `sl.bisect_left(x)` | `set.range(..x).count()` (O(k): see section 6) |
| `sl[k]` | `set.iter().nth(k)` (O(k), not O(log n)) |
| `bisect_left(a, x)` on a list | `a.partition_point(\|&y\| y < x)` ([lesson 03](03_binary_search_and_sorted_vecs.md)) |
| `Counter` kept sorted | `BTreeMap<K, usize>` with `entry` |

The mental-model shifts:

1. **There is no index.** A `SortedList` behaves like a list, so `sl[3]` works. A `BTreeSet` is a tree: you ask for neighbours and ranges, not for "the item at position 3".
2. **Keys must be `Ord`.** `f64` is not `Ord` (because of NaN), so `BTreeSet<f64>` does not compile (section 1). Python happily sorts floats.
3. **Queries return `Option`.** "The largest item at most `x`" may not exist; Rust makes you handle `None`. Python raises `IndexError` or returns an index you must check.
4. **You cannot change the map while iterating it.** The borrow checker rejects it at compile time (section 2); Python raises `RuntimeError: dictionary changed size during iteration` at run time.

## 1. A tree that is always sorted

A `BTreeMap<K, V>` stores its entries in a **B-tree**: a balanced search tree whose nodes are small arrays. Each node holds several sorted keys (up to 11 in the current implementation; an implementation detail that may change) and, for an inner node, one more child pointer than keys. A search starts at the root, scans the few keys in a node, and steps into the child whose key range contains the target. The tree stays balanced, so its height is about `log n`, and because the keys sit in small contiguous arrays it is much kinder to the CPU cache than a binary tree with one key per node.

```mermaid
flowchart TD
    R["root: 30 | 60"] --> A["10 | 20"]
    R --> B["40 | 50"]
    R --> C["70 | 80 | 90"]
```

Searching for 50 reads the root (50 is between 30 and 60), goes to the middle child, and finds it: two nodes, a handful of comparisons. Inserting and removing keep the tree balanced by splitting full nodes and merging empty ones. A `BTreeSet<T>` is the same tree with no values.

```rust
let mut scores: BTreeMap<&str, i32> = BTreeMap::new();
for (name, s) in [("mia", 71), ("ali", 90), ("zoe", 64), ("bob", 90)] {
    scores.insert(name, s);
}
println!("{scores:?}");                        // always in key order
let set: BTreeSet<i32> = [40, 10, 30, 10, 20].into_iter().collect();
println!("{:?} {:?} {}", set.first(), set.last(), set.len());
```

```text
== 1. sorted by construction ==
  map in key order: {"ali": 90, "bob": 90, "mia": 71, "zoe": 64}
  HashMap needs a sort first: ["ali", "bob", "mia", "zoe"]
  set of [40, 10, 30, 10, 20]: {10, 20, 30, 40} (duplicates gone)
  first = Some(10), last = Some(40), len = 4
```

**What just happened:** the entries went in as mia, ali, zoe, bob and came out as ali, bob, mia, zoe: the tree sorts on insert, so printing and iterating are already ordered (a `HashMap` printed in arbitrary order, which is why the example sorts its keys). The set dropped the duplicate `10`. `first()` and `last()` return `Option<&T>`, `None` for an empty set.

Keys need `Ord`, so floats are refused:

```rust
let mut s = BTreeSet::new();
s.insert(2.5);
```

```text
error[E0277]: the trait bound `{float}: Ord` is not satisfied
   --> src/main.rs:5:7
    |
  5 |     s.insert(2.5);
    |       ^^^^^^ --- `{float}` doesn't satisfy the trait bound
    |       |
    |       the trait `Ord` is not implemented for `{float}`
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

(A `note:` pointing into the standard library's source is cut.) **How to read it:** `insert` requires `T: Ord`, and the `help:` list of types that have it contains the integers, not `f64`. The fixes are the same as for sorting floats: key on integers (scaled values, or `to_bits` for non-negative floats), or wrap the float in a type with a total order (`f64::total_cmp`; [lesson 08](08_heaps_and_priority_queues.md) builds that wrapper and shows `ordered-float`).

## 2. Range queries

`range` is the method that justifies the tree. It takes any range syntax (`a..b`, `a..=b`, `..b`, `a..`, `..`) and returns an iterator over exactly the keys in it, in order, **starting from the right place** without scanning what precedes it: O(log n) to find the start and O(1) for each item after.

```rust
let s: BTreeSet<i32> = (1..=10).map(|x| x * 10).collect();   // 10, 20, ..., 100
s.range(25..70)                              // [30, 40, 50, 60]
s.range(30..=60)                             // [30, 40, 50, 60]
s.range((Excluded(50), Unbounded))           // strictly greater than 50
s.range((Excluded(30), Included(60)))        // (30, 60]
s.range(25..70).count()                      // how many items in [25, 70)
```

```text
== 2. range queries ==
  set = {10, 20, 30, 40, 50, 60, 70, 80, 90, 100}
  range(25..70)    = [30, 40, 50, 60]
  range(30..=60)   = [30, 40, 50, 60]
  range(..=30)     = [10, 20, 30]
  range(90..)      = [90, 100]
  strictly > 50    = [60, 70, 80, 90, 100]
  (30, 60]         = [40, 50, 60]
  last 3 items     = [100, 90, 80]
  count in [25, 70) = 4
```

**What just happened:** `25..70` is half-open (25 included, 70 excluded), and since 25 is not in the set the first hit is 30. `30..=60` includes both ends, so the output equals the previous line by coincidence of the data. Rust's range syntax cannot express an **excluded start**, so for "strictly greater" you pass a pair of `Bound`s: `(Excluded(50), Unbounded)`. The iterator is double-ended, so `.rev()` and `.next_back()` work, which gives the "last 3 items" line without walking the whole set (that line uses `iter().rev()`, which starts from the largest item). `count()` consumes the range and costs O(k).

Two traps. First, a reversed range panics at run time instead of returning nothing:

```rust
let (lo, hi) = (4, 2);
s.range(lo..hi)
```

```text
thread 'main' (81295) panicked at ...:
range start is greater than range end in BTreeSet
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

(The thread id changes on every run; the path into the standard library is cut.) Per the std docs it also panics when the start equals the end and both bounds are `Excluded`. When the bounds come from input, check `lo <= hi` first. Second, you cannot change the container inside a loop over it:

```rust
for (k, _) in &m {
    if k % 2 == 0 {
        m.remove(k);
    }
}
```

```text
error[E0502]: cannot borrow `m` as mutable because it is also borrowed as immutable
  --> src/main.rs:9:13
   |
 7 |       for (k, _) in &m {
   |       -             --
   |       |             |
   |       |             immutable borrow occurs here
   |  _____|             immutable borrow later used here
   | |
 8 | |         if k % 2 == 0 {
 9 | |             m.remove(k);
   | |             ^^^^^^^^^^^ mutable borrow occurs here
10 | |         }
11 | |     }
   | |_____- this for loop borrows `m` immutably, preventing mutation within its body
   |
   = help: consider using an index-based loop instead, or collecting modifications into a separate collection
```

**How to read it:** the loop holds an immutable borrow of `m` for its whole body, and `remove` needs a mutable one. Use `m.retain(|k, _| k % 2 != 0)` to delete by a predicate, or collect the keys first (`let dead: Vec<_> = ...`) and remove them after the loop.

## 3. Floor and ceiling

Two questions come up constantly:

- **floor(x):** the largest item `<= x`.
- **ceiling(x):** the smallest item `>= x`.

A range query that reaches `x` from one side answers both. `range(..=x)` holds everything up to `x`; its *last* item (`next_back`) is the floor. `range(x..)` holds everything from `x` up; its *first* item is the ceiling.

```rust
fn floor_ceiling(set: &BTreeSet<i32>, x: i32) -> (Option<i32>, Option<i32>) {
    (set.range(..=x).next_back().copied(), set.range(x..).next().copied())
}
```

```text
== 3. floor and ceiling ==
  x =   5: (floor, ceiling) = (None, Some(10))
  x =  25: (floor, ceiling) = (Some(20), Some(30))
  x =  50: (floor, ceiling) = (Some(50), Some(50))
  x = 100: (floor, ceiling) = (Some(100), Some(100))
  x = 101: (floor, ceiling) = (Some(100), None)
  predecessor of 50 (strictly smaller): Some(40)
  successor of 50 (strictly larger):   Some(60)
```

**What just happened:** for `x = 25`, which is not stored, the floor is 20 and the ceiling 30: its two neighbours. For `x = 50`, which is stored, both are 50 itself. Below the smallest item there is no floor (`None`); above the largest there is no ceiling. For the **strict** neighbours use `range(..x).next_back()` (predecessor) and `range((Excluded(x), Unbounded)).next()` (successor). Each call is O(log n), and **neither builds a collection**: `range` is a lazy iterator, so taking one item from its end costs no more than finding it.

| Python `bisect` on a sorted list | `BTreeSet` |
|---|---|
| `a[bisect_right(a, x) - 1]` (floor, if the index is ≥ 0) | `set.range(..=x).next_back()` |
| `a[bisect_left(a, x)]` (ceiling, if the index is in range) | `set.range(x..).next()` |

## 4. The ends, and cutting a map in two

Because the tree is sorted, its two ends are cheap to reach and remove:

| Method | Returns | Python (`sortedcontainers`) |
|---|---|---|
| `first_key_value()` / `last_key_value()` | `Option<(&K, &V)>` | `peekitem(0)` / `peekitem(-1)` |
| `first()` / `last()` (sets) | `Option<&T>` | `sl[0]` / `sl[-1]` |
| `pop_first()` / `pop_last()` | `Option<(K, V)>` (set: `Option<T>`), removes it | `popitem(0)` / `popitem()` |
| `split_off(&k)` | a new map with every key `>= k` | slice + rebuild |
| `append(&mut other)` | moves all of `other` in | `update` |

```rust
let mut m: BTreeMap<i32, &str> = [(5, "e"), (1, "a"), (9, "i"), (3, "c"), (7, "g")].into_iter().collect();
m.pop_first();                      // Some((1, "a"))
m.pop_last();                       // Some((9, "i"))
let upper = m.split_off(&5);        // keys >= 5 move to `upper`
```

```text
== 4. the ends and splitting ==
  first_key_value = Some((1, "a"))
  last_key_value  = Some((9, "i"))
  pop_first       = Some((1, "a"))
  pop_last        = Some((9, "i"))
  after the pops  = {3: "c", 5: "e", 7: "g"}
  split_off(&5): lower = {3: "c"}, upper = {5: "e", 7: "g"}
  extend back    = {3: "c", 5: "e", 7: "g"}
  run priority 1: plan
  run priority 2: code
  run priority 3: write
```

**What just happened:** the two "peek" methods looked at the ends without removing; the two "pop" methods removed them and handed back the pair. `split_off(&5)` left keys below 5 in `m` and moved 5 and 7 into `upper` (it re-links tree nodes rather than inserting item by item), and `extend` merged them back. The last three lines show a tiny **priority queue** made from a `BTreeSet<(priority, name)>`: `pop_first` always yields the smallest tuple. This is not the best tool for a plain priority queue (`BinaryHeap`, [lesson 08](08_heaps_and_priority_queues.md), is faster) but it supports what a heap cannot: removing an arbitrary item, and peeking at both ends.

`pop_first`, `pop_last`, `first_key_value` and `last_key_value` are stable in current Rust (they were added in 1.66; an old tutorial may tell you to use `iter().next()` or `into_iter().next_back()`).

## 5. A multiset, and editing through a range

The std library has no multiset (a set that allows repeats). The standard trick is a map from value to **how many copies** there are:

```rust
let mut ms: BTreeMap<i32, usize> = BTreeMap::new();
for x in [5, 1, 5, 9, 1, 5] {
    *ms.entry(x).or_insert(0) += 1;          // add one copy
}
if let Some(c) = ms.get_mut(&1) {            // remove one copy
    *c -= 1;
    if *c == 0 { ms.remove(&1); }            // a zero count must not stay as a key
}
```

```text
== 5. a multiset: BTreeMap<value, count> ==
  counts = {1: 2, 5: 3, 9: 1}
  min = Some(1), max = Some(9)
  after removing two 1s: {5: 3, 9: 1}, min is now Some(5)
  total copies = 4
```

**What just happened:** `entry(x).or_insert(0)` gave a mutable reference to the count ([lesson 05](05_hashmap_and_hashset_internals.md)), and `+= 1` bumped it. After two removals of `1` its count hit 0 and the key was deleted, which is why the minimum moved to 5. Deleting the key at zero is the rule that keeps `first_key_value` honest: a lingering `1: 0` would still be reported as the smallest. Exercise 2 wraps this in a `MultiSet` type.

Two more tools for in-place work: `range_mut(a..=b)` yields `(&K, &mut V)` for the keys in a range, and `retain(|k, v| …)` keeps only the entries that satisfy a predicate.

```rust
let mut stock: BTreeMap<u32, i32> = (1..=6).map(|k| (k * 10, 100)).collect();
for (_, v) in stock.range_mut(20..=40) { *v -= 25; }
stock.retain(|_, v| *v >= 100);
```

```text
== 6. mutating through a range, and retain ==
  after range_mut(20..=40): {10: 100, 20: 75, 30: 75, 40: 75, 50: 100, 60: 100}
  after retain(v >= 100):   {10: 100, 50: 100, 60: 100}
```

**What just happened:** only keys 20, 30 and 40 were touched by `range_mut`; `retain` then dropped the three entries whose value fell below 100. Keys are never mutable (changing one could break the order), only values.

## 6. What `std` cannot do: rank and select

`SortedList` supports `sl[k]` (the k-th smallest, **select**) and `bisect_left(x)` (how many items are smaller than `x`, **rank**) in O(log n). A `BTreeSet` does not: its nodes do not store subtree sizes.

```rust
let big: BTreeSet<i32> = (0..1000).map(|x| x * 3).collect();
big.iter().nth(499)               // select: walks 500 items
big.range(..1500).count()         // rank: walks every item below 1500
```

```text
== 7. order statistics: no rank, no select ==
  3rd smallest = Some(6) (iter().nth(2), walks 3 items)
  500th smallest = Some(1497) (walks 500 items: O(k))
  rank of 1500 (items < 1500) = 500 (range(..1500).count(): O(k))
```

**What just happened:** both answers are correct, but the cost grows with the answer's position: O(k), not O(log n). For the 3rd smallest that is nothing; for the middle of a million items it is half a million steps per query. If a problem needs rank/select on a changing set, pick one of these:

- **Values from a small known range** (say `0..=10^5`): a **Fenwick tree** (binary indexed tree) over counts gives rank in O(log n) and select by descending the tree; [lesson 12](12_advanced_structures_for_dsa.md) builds one.
- **Offline** (you know every value in advance): sort and **compress** the values to `0..m`, then use the Fenwick tree.
- **Only the median or k-th of a stream**: two heaps ([lesson 08](08_heaps_and_priority_queues.md)) do it in O(log n) per insert.
- **Few queries, small n**: `iter().nth(k)` is fine and simplest.
- A crate such as an order-statistic tree exists outside `std`, but LeetCode's judge does not provide it.

## 7. An interval map: calendars and timelines

Because the keys are ordered, a `BTreeMap<start, end>` stores **disjoint intervals** and can answer "does anything overlap `[s, e)`?" by looking at *one* neighbour. This is My Calendar I ([LeetCode 729](https://leetcode.com/problems/my-calendar-i/), Medium): book half-open intervals that never overlap.

```rust
let mut booked: BTreeMap<i32, i32> = BTreeMap::new();         // start -> end, disjoint
let clash = booked.range(..end).next_back().is_some_and(|(_, &e)| e > start);
if !clash { booked.insert(start, end); }
```

```text
== 8. an interval map: My Calendar ==
  book [10, 20) -> true
  book [15, 25) -> false
  book [20, 30) -> true
  book [5, 11) -> false
  book [0, 10) -> true
  calendar: {0: 10, 10: 20, 20: 30}
```

**What just happened:** the new interval `[start, end)` can only collide with a booking that starts **before `end`** and finishes **after `start`**. Among bookings starting before `end`, the one with the largest start is `range(..end).next_back()`. All bookings are disjoint, so if that one ends at or before `start`, every earlier booking does too. One O(log n) lookup replaces a scan of the whole calendar. `[15, 25)` clashed with `[10, 20)`; `[20, 30)` was fine because intervals are half-open (touching is not overlapping); `[5, 11)` overlapped `[10, 20)` by one unit; `[0, 10)` ended exactly where `[10, 20)` began. The same "look at the neighbour on the left, then on the right" idea merges intervals in Data Stream as Disjoint Intervals (exercise 6).

## Visualize it

The picture below shows one `range(25..70)` query on the tree of section 1. The search descends from the root to the first key `>= 25`, then walks through the keys in order until it reaches 70.

```text
                       [ 30 | 60 ]
                      /     |     \
          [10 | 20]    [40 | 50]    [70 | 80 | 90]

 1. 25 is below 30 -> the first key >= 25 is 30, found in the root
 2. walk in key order: 30 -> 40 (middle child) -> 50 -> 60 (root again)
 3. next key is 70, which is not < 70 -> stop
 result: 30, 40, 50, 60   (10 and 20, and everything from 70 up, are never visited)
```

**Reading the plot:** the search does not look at 10, 20 or anything above 70: it jumps to where `25` would sit (O(log n) node visits), then moves from key to key in order (O(1) each) until the upper bound. That is why the cost is **O(log n + k)** for `k` results. A `HashSet` would have to test every item; a sorted `Vec` would binary-search the start and then walk, but its inserts cost O(n). The B-tree is the structure that makes both the walk and the inserts cheap.

## Common mistakes

- **Using `BTreeMap` when you never need order.** Lookups are O(log n) against a hash map's O(1) and the constants are larger. Use `HashMap` unless you need ordered iteration, ranges, or neighbours.
- **`BTreeSet<f64>`.** E0277: `f64` is not `Ord`. Use integers, or a wrapper with `total_cmp` ([lesson 08](08_heaps_and_priority_queues.md)).
- **A reversed or empty-excluded range.** `range(4..2)` panics at run time. Validate `lo <= hi` when the bounds come from data.
- **Expecting an excluded start from `a..b` syntax.** Range syntax has only an excluded end. Use `(Excluded(a), Included(b))` from `std::ops::Bound`.
- **Mutating the map while iterating it.** E0502. Use `retain`, collect the keys to delete first and remove them after the loop, or `pop_first` in a `while let` loop.
- **Leaving zero counts in a multiset.** `{1: 0}` makes `first_key_value` report 1 as the minimum. Remove the key when the count reaches zero.
- **Using `iter().nth(k)` or `range(..x).count()` in a hot loop.** They are O(k). Use a Fenwick tree or two heaps for rank and select.
- **Range bounds of the wrong type.** `range` takes bounds of the key type (or a borrowed form of it), so a `BTreeMap<i64, _>` needs `i64` bounds: cast `usize` indices explicitly, as in [lesson 01](01_complexity_and_dsa_in_rust.md).
- **Adding to a `BTreeSet` of tuples and expecting insertion order.** Tuples compare field by field, so `(prio, name)` sorts by priority and then by name. Equal tuples are duplicates and disappear.
- **Overflow in the bounds.** `x + 1` or `x - t` for an `i32` near the limits overflows; compute window bounds in `i64`, as in exercise 5.

## Interview corner

**Q1. How is `BTreeMap` implemented, and what do its operations cost?**

<details><summary>Answer</summary>

A B-tree: a balanced tree whose nodes are small sorted arrays of keys (up to 11 in the current implementation). Search, insert and remove are O(log n); the smallest and largest keys are reached by walking down one edge of the tree; `range` costs O(log n + k) for k results; iteration in order is O(n). Compared with a binary search tree it has far fewer pointers and much better cache behaviour, which is why `std` uses it instead of a red-black tree.
</details>

**Q2. When would you choose `BTreeMap` over `HashMap`, and when not?**

<details><summary>Answer</summary>

Choose it when you need keys in order, ranges, the smallest/largest key, or the neighbours of a key (floor and ceiling), or when you want deterministic iteration order. Choose `HashMap` when you only need insert, lookup and remove, because its O(1) average beats O(log n). A third option is a sorted `Vec` with `partition_point` when the data is built once and queried many times.
</details>

**Q3. How do you find the floor and ceiling of `x` in a `BTreeSet`?**

<details><summary>Answer</summary>

Floor (largest item `<= x`): `set.range(..=x).next_back()`. Ceiling (smallest item `>= x`): `set.range(x..).next()`. Both return an `Option` and cost O(log n). For strictly smaller or larger use `range(..x).next_back()` and `range((Excluded(x), Unbounded)).next()`.
</details>

**Q4. Rust has no multiset. How do you build one, and what is the pitfall?**

<details><summary>Answer</summary>

Use `BTreeMap<T, usize>` mapping each value to its count: `*m.entry(x).or_insert(0) += 1` to insert, decrement and remove the key at zero to delete one copy. The pitfall is leaving a zero count behind, which makes `first_key_value` and `last_key_value` report values that are no longer present. Minimum and maximum are `first_key_value` and `last_key_value` in O(log n).
</details>

**Q5. Can you get the k-th smallest element of a `BTreeSet` in O(log n)?**

<details><summary>Answer</summary>

Not with `std`: the nodes store no subtree sizes, so `iter().nth(k)` walks k items, O(k), and rank (`range(..x).count()`) is O(k) as well. For repeated order-statistic queries use a Fenwick tree over compressed values, a segment tree, or two heaps when you only need the median.
</details>

**Q6. Given a stream of `[start, end)` bookings, how do you reject overlapping ones in O(log n) each?**

<details><summary>Answer</summary>

Keep the accepted intervals in a `BTreeMap<start, end>`. For a new interval, take the booking with the largest start that is `< end` (`range(..end).next_back()`); the new interval overlaps something if and only if that booking ends after the new start, because all stored intervals are disjoint. If it is free, insert it.
</details>

**Q7. A `HashMap` or a `BTreeMap` for 10^6 string keys read in a loop, no ordering needed?**

<details><summary>Answer</summary>

`HashMap`: about one hash of the string plus a probe, against roughly twenty string comparisons down the tree. The `BTreeMap` only pays off if you need its order queries. Measure with real data if it matters, and remember that default hashing is the slower, DoS-resistant SipHash ([lesson 05](05_hashmap_and_hashset_internals.md)).
</details>

## Exercises

Open `09-rust/code/exercises/src/ds_btree.rs`, replace each `todo!()`, then run `cargo test -p exercises ds_btree` (from `09-rust/code`) until all seven tests pass. Reference solutions: `09-rust/code/solutions/src/ds_btree.rs`. The LeetCode classes keep LeetCode's exact `new` and method signatures.

### Exercise 1 — Floor and ceiling (easy)

`floor_ceiling(set: &BTreeSet<i32>, x: i32) -> (Option<i32>, Option<i32>)`: the largest item at most `x` and the smallest item at least `x`.

<details><summary>Solution</summary>

```rust
pub fn floor_ceiling(set: &BTreeSet<i32>, x: i32) -> (Option<i32>, Option<i32>) {
    let floor = set.range(..=x).next_back().copied();
    let ceiling = set.range(x..).next().copied();
    (floor, ceiling)
}
```
Both halves are lazy range queries; `next_back` on `..=x` is the floor, `next` on `x..` the ceiling, and `copied()` turns `Option<&i32>` into `Option<i32>`.
</details>

### Exercise 2 — A sorted multiset (medium)

`MultiSet` with `new`, `insert(x)`, `remove(x) -> bool` (one copy; `false` if absent), `count(x)`, `len`, `is_empty`, `min` and `max` (both `Option<i32>`). All operations O(log n) except `len`/`is_empty` (O(1)).

<details><summary>Solution</summary>

```rust
/// A sorted multiset of `i32`: a `BTreeMap` from value to how many copies there are.
pub struct MultiSet {
    counts: BTreeMap<i32, usize>,
    len: usize,
}

impl MultiSet {
    pub fn new() -> Self {
        MultiSet {
            counts: BTreeMap::new(),
            len: 0,
        }
    }

    /// Add one copy of `x`.
    pub fn insert(&mut self, x: i32) {
        *self.counts.entry(x).or_insert(0) += 1;
        self.len += 1;
    }

    /// Remove one copy of `x`; `false` if there was none. A count that reaches 0 removes the key.
    pub fn remove(&mut self, x: i32) -> bool {
        match self.counts.get_mut(&x) {
            None => false,
            Some(c) => {
                *c -= 1;
                if *c == 0 {
                    self.counts.remove(&x);
                }
                self.len -= 1;
                true
            }
        }
    }

    /// How many copies of `x` are stored.
    pub fn count(&self, x: i32) -> usize {
        self.counts.get(&x).copied().unwrap_or(0)
    }

    /// Total number of copies.
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The smallest value, if any.
    pub fn min(&self) -> Option<i32> {
        self.counts.first_key_value().map(|(&k, _)| k)
    }

    /// The largest value, if any.
    pub fn max(&self) -> Option<i32> {
        self.counts.last_key_value().map(|(&k, _)| k)
    }
}
```
The map holds value → count and a separate `len` tracks the total. `remove` deletes the key when its count reaches 0, so `min` and `max` (the ends of the map) are never stale.
</details>

### Exercise 3 — Time Based Key-Value Store (medium)

`TimeMap` ([LeetCode 981](https://leetcode.com/problems/time-based-key-value-store/), Medium): `set(key, value, timestamp)` stores a value at a time; `get(key, timestamp)` returns the value stored at the **largest timestamp at most** `timestamp`, or `""` if there is none.

<details><summary>Solution</summary>

```rust
/// LeetCode 981 — Time Based Key-Value Store.
pub struct TimeMap {
    data: HashMap<String, BTreeMap<i32, String>>,
}

impl TimeMap {
    pub fn new() -> Self {
        TimeMap {
            data: HashMap::new(),
        }
    }

    pub fn set(&mut self, key: String, value: String, timestamp: i32) {
        self.data.entry(key).or_default().insert(timestamp, value);
    }

    /// The value stored at the largest timestamp `<= timestamp`, or `""`.
    pub fn get(&self, key: String, timestamp: i32) -> String {
        self.data
            .get(&key)
            .and_then(|m| m.range(..=timestamp).next_back())
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    }
}
```
Each key owns a `BTreeMap<timestamp, value>`, and `get` is a floor query on it (`range(..=timestamp).next_back()`). `or_default()` creates the inner map on first use; `unwrap_or_default()` yields the empty string for both a missing key and a timestamp before the first write. (LeetCode's timestamps are strictly increasing per key, which would also allow a plain `Vec` plus binary search; the `BTreeMap` also works when they are not.)
</details>

### Exercise 4 — My Calendar I (medium)

`MyCalendar` ([LeetCode 729](https://leetcode.com/problems/my-calendar-i/), Medium): `book(start, end) -> bool` accepts a half-open interval `[start, end)` only if it overlaps no earlier accepted interval.

<details><summary>Solution</summary>

```rust
/// LeetCode 729 — My Calendar I: book half-open intervals `[start, end)` that never overlap.
pub struct MyCalendar {
    booked: BTreeMap<i32, i32>, // start -> end, all disjoint
}

impl MyCalendar {
    pub fn new() -> Self {
        MyCalendar {
            booked: BTreeMap::new(),
        }
    }

    pub fn book(&mut self, start: i32, end: i32) -> bool {
        // The only booking that can collide on the left is the one with the largest start < end;
        // later starts are >= end. The intervals are disjoint, so checking its end is enough.
        if let Some((_, &prev_end)) = self.booked.range(..end).next_back()
            && prev_end > start
        {
            return false;
        }
        self.booked.insert(start, end);
        true
    }
}
```
Only the accepted interval with the largest start below `end` can overlap on the left; every later one starts at or after `end`. The `if let … && …` is a let chain (edition 2024).
</details>

### Exercise 5 — Contains Duplicate III (hard)

`Solution::contains_nearby_almost_duplicate(nums: Vec<i32>, index_diff: i32, value_diff: i32) -> bool` ([LeetCode 220](https://leetcode.com/problems/contains-duplicate-iii/), Hard): are there two different indices at most `index_diff` apart whose values differ by at most `value_diff`? Careful with overflow: `nums` can contain `i32::MIN` and `i32::MAX`.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn contains_nearby_almost_duplicate(
        nums: Vec<i32>,
        index_diff: i32,
        value_diff: i32,
    ) -> bool {
        let (k, t) = (index_diff as usize, value_diff as i64);
        let mut window: BTreeSet<i64> = BTreeSet::new();
        for (i, &x) in nums.iter().enumerate() {
            let x = x as i64;
            // Any window value in [x - t, x + t] is a hit; the smallest one >= x - t is enough to test.
            if let Some(&near) = window.range(x - t..).next()
                && near <= x + t
            {
                return true;
            }
            window.insert(x);
            if i >= k {
                window.remove(&(nums[i - k] as i64));
            }
        }
        false
    }
}
```
The set holds the last `index_diff` values. A hit exists iff the smallest window value `>= x - t` is also `<= x + t`, which is one ceiling query. Working in `i64` makes `x - t` and `x + t` safe, and the oldest value leaves the window as soon as the index moves past `k`. An equal value inside the window is caught by the query before the insert, so the set never needs to hold duplicates.
</details>

### Exercise 6 — Data Stream as Disjoint Intervals (hard)

`SummaryRanges` ([LeetCode 352](https://leetcode.com/problems/data-stream-as-disjoint-intervals/), Hard): `add_num(value)` adds a number to a stream (values `0..=10_000`); `get_intervals()` returns the numbers seen as sorted, merged `[start, end]` pairs. Adding 1, 3, 7, 2, 6 yields `[[1,1],[3,3],[7,7]]`, then `[[1,3],[7,7]]`, then `[[1,3],[6,7]]`. The helper `interval_count()` (not part of LeetCode) is used by the test.

<details><summary>Solution</summary>

```rust
/// LeetCode 352 — Data Stream as Disjoint Intervals.
pub struct SummaryRanges {
    intervals: BTreeMap<i32, i32>, // start -> end (inclusive), disjoint and not touching
}

impl SummaryRanges {
    pub fn new() -> Self {
        SummaryRanges {
            intervals: BTreeMap::new(),
        }
    }

    pub fn add_num(&mut self, value: i32) {
        let (mut start, mut end) = (value, value);
        if let Some((&s, &e)) = self.intervals.range(..=value).next_back() {
            if e >= value {
                return; // already covered
            }
            if e + 1 == value {
                start = s; // extend the interval on the left
            }
        }
        // (LeetCode keeps values in 0..=10_000, so `value + 1` cannot overflow.)
        if let Some((&s, &e)) = self.intervals.range((Excluded(value), Unbounded)).next()
            && s == value + 1
        {
            end = e; // swallow the interval on the right
            self.intervals.remove(&s);
        }
        self.intervals.insert(start, end);
    }

    pub fn get_intervals(&self) -> Vec<Vec<i32>> {
        self.intervals.iter().map(|(&s, &e)| vec![s, e]).collect()
    }
}

impl SummaryRanges {
    /// Not part of LeetCode: how many separate intervals there are.
    pub fn interval_count(&self) -> usize {
        self.intervals.len()
    }
}
```
Each interval is stored by its start. For a new value look left (`range(..=value).next_back()`): if that interval already covers the value, stop; if it ends at `value - 1`, extend it. Then look right (`range((Excluded(value), Unbounded)).next()`): if the next interval starts at `value + 1`, swallow it. The final `insert(start, end)` overwrites the left interval's entry when it was extended. At most two neighbours are touched, so each `add_num` is O(log n).
</details>

## Recap

- `BTreeMap` and `BTreeSet` keep keys sorted in a B-tree: O(log n) insert, remove and lookup, ordered iteration, keys must be `Ord`.
- `range` returns exactly the keys in an interval in O(log n + k); `(Excluded(a), Unbounded)` expresses "strictly greater". A reversed range panics.
- Floor is `range(..=x).next_back()`, ceiling is `range(x..).next()`; both are O(log n) and return `Option`.
- `first_key_value`, `last_key_value`, `pop_first`, `pop_last` and `split_off` work on the ends; `retain` and `range_mut` edit in place; you cannot change the map inside a loop over it.
- A multiset is `BTreeMap<T, usize>`; remove the key when the count reaches 0.
- `std` has no O(log n) rank or select (`iter().nth(k)` is O(k)): use a Fenwick tree, two heaps, or coordinate compression.
- Use `HashMap` when order does not matter, a sorted `Vec` for build-once data, and a B-tree for interleaved inserts and order queries.

## Go deeper

- [std docs — BTreeMap](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html) — every method with its panics, including `range`, `split_off` and `pop_first`.
- [std docs — BTreeSet](https://doc.rust-lang.org/std/collections/struct.BTreeSet.html) — the set-side API (`first`, `last`, `range`, set operations).
- [std docs — Choosing a collection](https://doc.rust-lang.org/std/collections/index.html#when-should-you-use-which-collection) — the official guide to picking `Vec`, `HashMap`, `BTreeMap` or `BinaryHeap`.
- [Wikipedia — B-tree](https://en.wikipedia.org/wiki/B-tree) — the data structure, its node invariants, and why disks and caches like it.
- [Python `sortedcontainers` documentation](https://grantjenks.com/docs/sortedcontainers/) — the library this lesson mirrors, with its own cost table and design notes.
- LeetCode, practise in this order: [My Calendar I](https://leetcode.com/problems/my-calendar-i/) (Medium) · [Time Based Key-Value Store](https://leetcode.com/problems/time-based-key-value-store/) (Medium) · [Longest Continuous Subarray With Absolute Diff Less Than or Equal to Limit](https://leetcode.com/problems/longest-continuous-subarray-with-absolute-diff-less-than-or-equal-to-limit/) (Medium) · [Stock Price Fluctuation](https://leetcode.com/problems/stock-price-fluctuation/) (Medium) · [Contains Duplicate III](https://leetcode.com/problems/contains-duplicate-iii/) (Hard) · [Data Stream as Disjoint Intervals](https://leetcode.com/problems/data-stream-as-disjoint-intervals/) (Hard).

**Next:** [lesson 07 — Stacks, queues and deques](07_stacks_queues_and_deques.md).
