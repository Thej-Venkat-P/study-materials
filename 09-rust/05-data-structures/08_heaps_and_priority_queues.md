# Heaps and priority queues — `BinaryHeap`, `Reverse`, custom order and the top-k patterns

**09 · Rust › Data structures · Lesson 08** · ~75 min · Level: Core · Prerequisites: [Lesson 07 — Stacks, queues and deques](07_stacks_queues_and_deques.md), [Lesson 06 — BTreeMap and BTreeSet](06_btreemap_and_btreeset_sorted_containers.md), [Lesson 02 — Traits](../02-intermediate/02_traits.md), [Lesson 10 — Collections](../01-basics/10_collections.md), [Python heapq and priority queues](../../01-python/04-data-structures/05_heapq_and_priority_queues.ipynb) · updated: 2026-11-22

> **Run the example:** `cargo run -p examples --bin d08_heaps_and_priority_queues` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises ds_heaps` · solutions in `code/solutions/src/ds_heaps.rs` (`cargo test -p solutions`)
> **Toolchain used for the outputs and errors below:** `rustc 1.99.1 (2026-10-13)`, as of November 2026. The example also uses the `ordered-float` crate (version 5.5.1, installed in the `examples` crate only); exercises and solutions use only `std`, like LeetCode's judge.

## What you'll learn

- Explain what a binary heap is (a tree stored in a `Vec`) and what `push`, `pop`, `peek` and heapify cost.
- Turn Rust's max-heap `BinaryHeap` into a min-heap with `Reverse`, and use tuples as priorities.
- Give your own struct a heap order by implementing `Ord` and `PartialOrd`, and know why `f64` needs a wrapper (`f64::total_cmp`, or `ordered_float::OrderedFloat`).
- Use `peek_mut`, `into_sorted_vec`, and the `BinaryHeap::from(vec)` heapify.
- Solve top-k, k-way merge and running-median problems with heaps.
- Write Dijkstra's shortest paths with `BinaryHeap<Reverse<(dist, node)>>` and skip stale entries (there is no decrease-key).

## Big picture

A **priority queue** hands you the most important item next, whatever order the items arrived in. A hospital emergency room works that way: patients are not served first-come first-served but by urgency. The standard implementation is a **binary heap**: a structure where finding the best item is instant and inserting or removing costs O(log n), far cheaper than keeping everything sorted.

| You need… | sorted `Vec` | `BTreeSet` | `BinaryHeap` |
|---|---|---|---|
| best item (peek) | O(1) | O(log n) | **O(1)** |
| insert | O(n) | O(log n) | **O(1) average, O(log n) worst** |
| remove the best | O(1) at the right end | O(log n) | O(log n) |
| remove an arbitrary item | O(n) | O(log n) | not supported |
| build from n items | O(n log n) | O(n log n) | **O(n)** |
| all items in order | already sorted | iterate | `into_sorted_vec`, O(n log n) |

If you only ever need "the best item next", the heap is the cheapest tool. If you also need the *second* best without removing the best, ranges, or removal of arbitrary items, use a `BTreeSet` ([lesson 06](06_btreemap_and_btreeset_sorted_containers.md)). Heaps power top-k queries, merging sorted streams, schedulers, Dijkstra's algorithm and the running median.

## From Python

| Python (`heapq`) | Rust (`BinaryHeap`) |
|---|---|
| `h = []`, `heapq.heappush(h, x)` | `let mut h = BinaryHeap::new();` `h.push(x)` |
| `heapq.heappop(h)` | `h.pop()` (returns `Option<T>`) |
| `h[0]` (the smallest) | `h.peek()` (the **largest**, `Option<&T>`) |
| `heapq.heapify(xs)` | `BinaryHeap::from(xs)` |
| min-heap by default | **max-heap** by default; min-heap with `Reverse(x)` |
| max-heap by pushing `-x` | the default; no negation trick needed |
| `heapq.heappush(h, (prio, item))` | `h.push((prio, item))` (a max-heap on the tuple) |
| `heapq.nlargest(k, xs)` / `nsmallest` | a heap capped at `k` items (section 6), or sort and slice |
| `heapq.heapreplace(h, x)` | `*h.peek_mut().unwrap() = x` |
| `heapq.merge(*lists)` | a heap of the list heads (section 7) |
| `queue.PriorityQueue` | `BinaryHeap` (not thread-safe: wrap it in a `Mutex`) |
| `sorted(h)` | `h.into_sorted_vec()` (ascending) |

The mental-model shifts:

1. **Rust's heap is a max-heap.** The opposite default from Python. Use `Reverse(x)` for "smallest first".
2. **Items must be `Ord`.** Python compares anything comparable at run time; Rust requires the `Ord` trait up front. Your own structs need an `Ord` impl (section 3) and floats need a wrapper (section 5).
3. **`pop` returns `Option`.** An empty heap gives `None`, not `IndexError`.
4. **No decrease-key and no arbitrary removal.** Dijkstra's algorithm adapts by pushing duplicates and skipping stale ones (section 9), exactly as in Python.

## 1. A max-heap in a `Vec`

A **binary heap** is a complete binary tree stored in an array, with one rule: **every parent is at least as large as its children** (for a max-heap). The array layout needs no pointers: the children of index `i` are at `2i + 1` and `2i + 2`, and the parent of `i` is at `(i - 1) / 2`. The largest item is always at index 0, so `peek` is O(1).

- **push:** append at the end, then **sift up**: swap with the parent while the new item is bigger. At most `log n` swaps.
- **pop:** take index 0, move the last item to the root, then **sift down**: swap with the larger child while that child is bigger. At most `log n` swaps.

```rust
let mut heap = BinaryHeap::new();
for x in [5, 1, 8, 3, 9, 2] { heap.push(x); }
println!("{:?} {}", heap.peek(), heap.len());
while let Some(x) = heap.pop() { /* 9, 8, 5, 3, 2, 1 */ }
let from_vec = BinaryHeap::from(vec![5, 1, 8, 3, 9, 2]);   // heapify in O(n)
println!("{:?}", from_vec.clone().into_vec());              // the underlying array
println!("{:?}", from_vec.into_sorted_vec());               // ascending
```

```text
== 1. BinaryHeap is a max-heap ==
  peek = Some(9), len = 6
  popping everything: [9, 8, 5, 3, 2, 1]
  from a Vec, internal array = [9, 5, 8, 3, 1, 2]
  into_sorted_vec (ascending) = [1, 2, 3, 5, 8, 9]
```

**What just happened:** `peek` showed the largest item, 9, without removing it. Popping until empty returned the items from largest to smallest: that is **heap sort** (O(n log n) for n pops). `BinaryHeap::from(vec)` rearranged the same six numbers in place into the array `[9, 5, 8, 3, 1, 2]`: read it as a tree and every parent beats its children (9 over 5 and 8; 5 over 3 and 1; 8 over 2). The array is **not** sorted, only heap-ordered. `into_sorted_vec()` returns the ascending order (note: *ascending*, even though the heap pops the largest first). Building the heap from a `Vec` is O(n), faster than n pushes at O(n log n) in the worst case.

```mermaid
flowchart TD
    n0["9 (index 0)"] --> n1["5 (1)"]
    n0 --> n2["8 (2)"]
    n1 --> n3["3 (3)"]
    n1 --> n4["1 (4)"]
    n2 --> n5["2 (5)"]
```

(The tree view of the array `[9, 5, 8, 3, 1, 2]` above. The exact array a given Rust version produces is an implementation detail; the heap rule is the contract.)

| Method | Cost | Note |
|---|---|---|
| `push(x)` | O(1) average, O(log n) worst | amortised, like `Vec::push` |
| `pop()` | O(log n) | the largest, as `Option` |
| `peek()` | O(1) | `Option<&T>` |
| `BinaryHeap::from(vec)`, `collect()` | O(n) | heapify |
| `into_sorted_vec()` | O(n log n) | ascending |
| `into_vec()` / `iter()` | O(1) / O(n) | **arbitrary** (internal) order, not sorted |
| `peek_mut()` | O(1), or O(log n) if you changed the top | section 4 |
| `append(&mut other)`, `extend` | about O(n + m) | rebuild or sift per item |
| `retain(f)` | O(n) | keeps items where `f` is true (stable since Rust 1.70) |

## 2. Min-heaps with `Reverse`, and tuples as priorities

`std::cmp::Reverse<T>` is a one-field wrapper that flips the order of `T`. A max-heap of `Reverse` items is a min-heap:

```rust
let mut mins = BinaryHeap::new();
for x in [5, 1, 8, 3] { mins.push(Reverse(x)); }
while let Some(Reverse(x)) = mins.pop() { /* 1, 3, 5, 8 */ }
```

**Tuples** compare field by field, left to right, so `(priority, payload)` makes the first field the priority and breaks ties with the second. This is the Rust spelling of Python's `heappush(h, (prio, item))`, with one difference: the heap is a max-heap, so a *bigger* number comes out first.

```rust
for (prio, name) in [(2, "email"), (5, "deploy"), (2, "backup"), (5, "alert")] { jobs.push((prio, name)); }
// pops: (5, deploy) (5, alert) (2, email) (2, backup)
dj.push(Reverse((d, node)));                // smallest distance first, ties by node
```

```text
== 2. min-heap with Reverse, tuples as priorities ==
  smallest first: [1, 3, 5, 8]
  (priority, name) max first: (5, deploy) (5, alert) (2, email) (2, backup)
  Reverse((dist, node)) smallest first: (2, a) (2, b) (7, c) (9, d)
```

**What just happened:** the `Reverse` heap popped 1, 3, 5, 8. The max-heap of tuples popped both priority-5 jobs before the priority-2 jobs, and within a priority it popped the larger name first (`"deploy"` is greater than `"alert"`), because ties fall through to the second field. The last heap wraps a whole tuple in `Reverse`, so *both* fields order ascending: distance 2 before 7, and among the two 2s, `'a'` before `'b'`. This `Reverse((dist, node))` shape is the one you will write in Dijkstra's algorithm (section 9). `Reverse` costs nothing at run time: it only changes what `cmp` returns.

## 3. A struct with a custom order

A heap needs `Ord`. Without it the compiler says so:

```rust
struct Task { cost: u32 }
let mut h = BinaryHeap::new();
h.push(Task { cost: 3 });
```

```text
error[E0277]: the trait bound `Task: Ord` is not satisfied
   --> src/main.rs:9:7
    |
  9 |     h.push(Task { cost: 3 });
    |       ^^^^ ---------------- `Task` doesn't satisfy the trait bound
    |       |
    |       the trait `Ord` is not implemented for `Task`
    |
note: required by a bound in `BinaryHeap::<T, A>::push`
...
help: consider annotating `Task` with `#[derive(Ord)]`
    |
  3 + #[derive(Ord)]
  4 | struct Task {
    |
```

(The `note:` points into the standard library's source; trimmed.) **How to read it:** `push` is defined only for `T: Ord`. Deriving `Ord` (together with `PartialOrd`, `Eq`, `PartialEq`) compares the fields **in declaration order**, which is often exactly what you want: put the priority field first. When you need a different order, for example "cheapest first" on a max-heap, implement the traits by hand:

```rust
#[derive(Debug, PartialEq, Eq)]
struct Task { cost: u32, name: &'static str }

impl Ord for Task {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.cmp(&self.cost)                       // reversed: smaller cost = "greater"
            .then_with(|| self.name.cmp(other.name))     // tie-break so Ord agrees with Eq
    }
}
impl PartialOrd for Task {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) }
}
```

```text
== 3. a struct with a custom Ord ==
  run parse  (cost 10)
  run fetch  (cost 10)
  run lint   (cost 20)
  run render (cost 30)
```

**What just happened:** `cmp` compares `other.cost` to `self.cost` (the arguments swapped), so a *smaller* cost counts as *greater* and the max-heap pops it first: parse and fetch (cost 10), then lint (20), then render (30). Between the two cost-10 tasks `then_with` compares names, and since `"parse"` is greater than `"fetch"`, parse comes out first. The rules to remember: `PartialOrd` simply delegates to `Ord` (`Some(self.cmp(other))`) so the two can never disagree, and `Ord` must be consistent with `Eq` (items that compare `Equal` must be `==`), which is why the name is part of the order here. Prefer `Reverse` or a tuple when they are enough; hand-written `Ord` is for structs that carry data besides the key.

## 4. `peek_mut`: change the top in place

`peek_mut()` gives a smart pointer (`PeekMut`) to the top item. You can modify the item through it; when the pointer is dropped the heap sifts the item down to its right place. This is Python's `heapreplace`: replace the top with a new value in one O(log n) step instead of `pop` followed by `push`.

```rust
let mut h = BinaryHeap::from(vec![9, 7, 5, 3]);
if let Some(mut top) = h.peek_mut() {
    *top = 4;                                  // sifts down when `top` is dropped
}
let gone = h.peek_mut().map(PeekMut::pop);     // remove the top through the guard
```

```text
== 4. peek_mut: change the top in place ==
  replaced 9 by 4; into_sorted_vec = [3, 4, 5, 7]
  PeekMut::pop removed Some(7); len now 3
```

**What just happened:** replacing 9 by 4 left the heap `{7, 5, 4, 3}`, so the sorted view is `[3, 4, 5, 7]` and the new top is 7, which `PeekMut::pop` then removed (it returns the value; the heap keeps 3 items). The guard borrows the heap mutably for as long as it lives, so you cannot look at the heap meanwhile:

```rust
if let Some(top) = h.peek_mut() {
    println!("top is {}, heap has {} items", *top, h.len());
}
```

```text
error[E0502]: cannot borrow `h` as immutable because it is also borrowed as mutable
 --> src/main.rs:6:56
  |
5 |     if let Some(top) = h.peek_mut() {
  |                        ------------
  |                        |
  |                        mutable borrow occurs here
  |                        a temporary with access to the mutable borrow is created here ...
6 |         println!("top is {}, heap has {} items", *top, h.len());
  |                                                        ^ immutable borrow occurs here
7 |     }
  |     - ... and the mutable borrow might be used here, when that temporary is dropped and runs the destructor for type `Option<std::collections::binary_heap::PeekMut<'_, i32>>`
```

**How to read it:** the guard `top` (inside the `Option`) is alive until the end of the `if let` block, and its destructor needs the heap, so `h.len()` inside the block is a second, conflicting borrow. Read what you need into a local first, or end the guard's scope before touching the heap again.

## 5. Floats: `total_cmp` or `OrderedFloat`

Priorities are often distances or probabilities: `f64`. But `f64` is not `Ord` because of NaN (not-a-number never compares equal to anything, itself included), so a `BinaryHeap<f64>` does not compile:

```rust
let mut h = BinaryHeap::new();
h.push(2.5);
```

```text
error[E0277]: the trait bound `{float}: Ord` is not satisfied
   --> src/main.rs:5:7
  5 |     h.push(2.5);
    |       ^^^^ --- `{float}` doesn't satisfy the trait bound
    |       |
    |       the trait `Ord` is not implemented for `{float}`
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

(Two more errors about `push` and `pop` being unavailable follow; the `note:` into the standard library is trimmed.) You have two options.

**Option 1: std only.** `f64::total_cmp` is a total order (the IEEE 754 `totalOrder` predicate): all numbers in their usual order, `-0.0` before `+0.0`, positive NaNs after everything, negative NaNs before everything. Wrap the float in a newtype and implement `Ord` with it. This is the version to use on LeetCode, whose judge has no extra crates:

```rust
#[derive(Debug, Clone, Copy)]
struct Dist(f64);

impl PartialEq for Dist { fn eq(&self, o: &Self) -> bool { self.cmp(o) == Ordering::Equal } }
impl Eq for Dist {}
impl Ord for Dist { fn cmp(&self, o: &Self) -> Ordering { self.0.total_cmp(&o.0) } }
impl PartialOrd for Dist { fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) } }
```

**Option 2: the `ordered-float` crate** (outside LeetCode; compiled in this lesson's example): `OrderedFloat<f64>` is the same idea, ready-made, and it derefs to the float. Its NaN rule differs from `total_cmp`: NaN is greater than every other value and equal to itself (see the docs for the details).

```text
== 5. floats: total_cmp wrapper and ordered_float ==
  Dist (f64::total_cmp), largest first: 7.25 3.5 2.5 0 -1
  Reverse<OrderedFloat>, smallest first: -1 0 2.5 3.5 7.25
  total_cmp order with NaN: [NaN, -2.0, 1.0, inf, NaN]
  OrderedFloat order with NaN: [-2.0, 1.0, inf, NaN]
  OrderedFloat(0.0) == OrderedFloat(-0.0): true
  Dist(0.0) == Dist(-0.0) (through cmp): false, cmp = Greater
```

**What just happened:** both wrappers sorted the five numbers correctly (Rust prints `0.0` as `0` with `{}`). The two NaN lines show the difference. With `total_cmp` the array `[NaN, 1.0, inf, -NaN, -2.0]` sorted to `[NaN, -2.0, 1.0, inf, NaN]`: the first `NaN` is the **negative** NaN (Rust prints both without a sign) and sorts before everything, the last is the positive NaN, after infinity. `OrderedFloat` has a single NaN that sorts last (and that example array held only one NaN). The final two lines show a trap: `OrderedFloat` treats `0.0` and `-0.0` as equal, while `total_cmp` puts `-0.0` before `0.0`. That is why the `Dist` wrapper implements `PartialEq` through `cmp` instead of deriving it: derived equality would say `0.0 == -0.0` while `cmp` says `Greater`, and `Ord` must agree with `Eq`. If your data can never contain NaN, `a.partial_cmp(b).unwrap()` is a common shortcut but it panics on a NaN: prefer `total_cmp`.

## 6. Top-k with a heap of size k

"The k largest of n items" does not need a full sort. Keep a **min-heap of at most k items**: it holds the k largest seen so far, and its top is the smallest of them, the one to evict when a bigger item arrives.

```rust
let mut top: BinaryHeap<Reverse<i32>> = BinaryHeap::new();
for &x in &stream {
    top.push(Reverse(x));
    if top.len() > k { top.pop(); }        // forget the smallest of the k + 1
}
```

```text
== 6. top-k with a min-heap of size k ==
  3 largest of [5, 12, 3, 99, 41, 7, 64, 8, 23] = [99, 64, 41]
  same by sorting everything:  [99, 64, 41]
```

**What just happened:** after each push the heap held up to four items and the pop dropped the smallest, so at the end only the three largest remained: 99, 64, 41. Sorting everything gives the same answer. The cost is O(n log k) time and O(k) space, against O(n log n) and O(n) for sorting: a big win for `k` much smaller than `n`, and the only option for a stream you cannot hold in memory. For the **k-th largest** alone, the top of that heap is the answer (exercise 2). For the k *smallest*, flip it: a max-heap of size k (plain `BinaryHeap`) whose top is the largest of the k smallest, evicted when a smaller item arrives. When all the data is in a `Vec`, the slice method `select_nth_unstable` finds the k-th item in O(n) on average, but a heap is the answer interviewers expect.

## 7. K-way merge

To merge `k` sorted lists, keep a min-heap of the **current head of each list**. Pop the smallest, output it, and push the next item of the same list. The heap never holds more than `k` items, so merging `n` items in total costs O(n log k).

```rust
let mut heap = BinaryHeap::new();
for (i, l) in lists.iter().enumerate() { heap.push(Reverse((l[0], i, 0usize))); }   // (value, list, position)
while let Some(Reverse((v, i, pos))) = heap.pop() {
    merged.push(v);
    if let Some(&next) = lists[i].get(pos + 1) { heap.push(Reverse((next, i, pos + 1))); }
}
```

```text
== 7. k-way merge ==
  merged = [0, 1, 2, 3, 4, 5, 6, 7, 9]
```

**What just happened:** the three heads 1, 2 and 0 started in the heap; 0 came out first and was replaced by its list's next item (3), and so on until every list was drained. The tuple `(value, list, position)` orders by value first; the other two fields ride along so you know where to continue, and they break ties (any consistent order is fine). This is Python's `heapq.merge`, and the same shape merges `k` sorted linked lists ([lesson 09](09_linked_lists_in_rust.md)) and `k` sorted files.

## 8. Two heaps: the running median

A stream of numbers arrives and after each one you must report the median. Keep the **smaller half** in a max-heap `low` and the **larger half** in a min-heap `high`, with `low` equal in size to `high` or one bigger. Then the median is `low`'s top (odd count) or the mean of both tops (even count): O(1) to read, O(log n) to update.

```rust
low.push(x);                                   // 1. into the lower half ...
let m = low.pop().unwrap();                    // 2. ... take its largest ...
high.push(Reverse(m));                         // 3. ... and give it to the upper half
if high.len() > low.len() { low.push(high.pop().unwrap().0); }   // 4. rebalance
```

```text
== 8. two heaps: the running median ==
  after  5: median = 5
  after 15: median = 10
  after  1: median = 5
  after  3: median = 4
  after  8: median = 5
  after  7: median = 6
```

**What just happened:** after 5 and 15 the halves are `{5}` and `{15}`, median `(5 + 15) / 2 = 10`. Adding 1 gives `{1, 5}` and `{15}`: odd count, so the median is `low`'s top, 5. After 3: `{1, 3}` and `{5, 15}`, median `(3 + 5) / 2 = 4`. After 8: `{1, 3, 5}` and `{8, 15}`, median 5. After 7: `{1, 3, 5}` and `{7, 8, 15}`, median `(5 + 7) / 2 = 6`. Routing every number through `low` and then `high` (steps 1 to 3) guarantees that everything in `low` stays at most everything in `high`, whichever half the new number belongs to; step 4 restores the size rule. This is Find Median from Data Stream ([LeetCode 295](https://leetcode.com/problems/find-median-from-data-stream/), Hard).

## 9. Dijkstra preview

**Dijkstra's algorithm** finds the shortest distance from one node to all others in a graph whose edges have non-negative weights. It repeatedly takes the unvisited node with the smallest known distance (a priority queue!) and relaxes its outgoing edges. [Lesson 11](11_graphs_union_find_and_arenas.md) develops graphs fully; here is the heap part.

There is no `decrease_key` in `BinaryHeap`. When a shorter path to a node is found, you **push a new entry** and leave the old, longer one inside. When an old entry is popped later, `d > dist[u]` reveals that it is **stale** and you skip it.

```rust
let mut dist = vec![u32::MAX; 5];
let mut pq = BinaryHeap::new();
dist[0] = 0;
pq.push(Reverse((0u32, 0usize)));
while let Some(Reverse((d, u))) = pq.pop() {
    if d > dist[u] { continue; }                       // stale entry
    for &(v, w) in &adj[u] {
        if d + w < dist[v] { dist[v] = d + w; pq.push(Reverse((dist[v], v))); }
    }
}
```

```text
== 9. Dijkstra preview ==
  shortest distances from 0 = [0, 3, 1, 4, 7] (7 heap pops for 6 edges)
```

**What just happened:** the graph has edges 0→1 (4), 0→2 (1), 2→1 (2), 1→3 (1), 2→3 (5), 3→4 (3). Node 1 first got distance 4 (direct), then 3 via node 2 (1 + 2), so the entry `(4, 1)` became stale and was skipped when popped; node 3 first got 6 (via 2), then 4 (via 1), so `(6, 3)` was skipped too. Seven pops happened for six edges, two of them stale. The result `[0, 3, 1, 4, 7]` is the distance to every node. With `u32::MAX` as "unreached", `d + w` cannot overflow here because `d` is always a real distance, but in LeetCode code prefer `i64` or `u64` distances with a large sentinel such as `i64::MAX / 2`.

## Visualize it

```text
two heaps while the stream 5, 15, 1, 3, 8, 7 arrives

 after  5:   low = {5}            | high = {}              median 5
 after 15:   low = {5}            | high = {15}            median (5 + 15) / 2 = 10
 after  1:   low = {1, 5}         | high = {15}            median 5          (low is one bigger)
 after  3:   low = {1, 3}         | high = {5, 15}         median (3 + 5) / 2 = 4
 after  8:   low = {1, 3, 5}      | high = {8, 15}         median 5
 after  7:   low = {1, 3, 5}      | high = {7, 8, 15}      median (5 + 7) / 2 = 6

 low: max-heap, its top (the largest of the small numbers) sits next to the divider
 high: min-heap, its top (the smallest of the big numbers) sits just on the other side
```

**Reading the plot:** the `|` is the middle of the sorted data. Each half is a heap whose *top faces the bar*, so the two numbers needed for the median are always the two tops: no sorting, no searching. Each new number moves at most two items across the bar (steps 2 and 4 above), each move O(log n), which is why this beats re-sorting after every number (O(n log n) per update) or inserting into a sorted `Vec` (O(n)).

## Common mistakes

- **Expecting a min-heap.** `BinaryHeap` pops the **largest**. Wrap items in `Reverse` for smallest-first, or flip the comparison in your `Ord`.
- **Printing or iterating a heap and expecting order.** `iter()`, `into_vec()` and `{:?}` show the internal array. Use `into_sorted_vec()` or pop in a loop.
- **`BinaryHeap<f64>`.** E0277: floats are not `Ord`. Use a `total_cmp` wrapper (std) or `OrderedFloat` (crate); `partial_cmp(..).unwrap()` panics on NaN.
- **An `Ord` that disagrees with `Eq`.** If `a.cmp(b) == Equal` but `a != b` (or the reverse), heap and set behaviour is confusing. Derive both, or implement `PartialEq` through `cmp`.
- **A `partial_cmp` that does not delegate to `cmp`.** The two orders can drift apart. Implement `cmp`, then `Some(self.cmp(other))`.
- **Wrapping only part of a tuple in `Reverse`.** `(Reverse(dist), node)` reverses the distance but orders nodes descending among ties. Usually you want `Reverse((dist, node))`.
- **Looking at the heap while holding `peek_mut`.** E0502: the guard borrows the heap mutably until it is dropped. Copy what you need first.
- **Forgetting stale entries in Dijkstra.** Without the `d > dist[u]` check the algorithm still returns correct distances but re-expands nodes: it can blow up from O(E log V) to far worse on dense graphs.
- **Mutating a key inside an item.** If an item's priority changes through interior mutability (`Cell`, `RefCell`), the heap invariant silently breaks. Push a fresh entry instead.
- **Sorting when a heap suffices.** For "the best k of n", `O(n log k)` with a capped heap beats `O(n log n)`, and works on streams.

## Interview corner

**Q1. How does a binary heap work, and what do its operations cost?**

<details><summary>Answer</summary>

A complete binary tree stored in an array where each parent is at least as large as its children (max-heap); the children of `i` are `2i + 1` and `2i + 2`. `push` appends and sifts up, `pop` swaps the last item into the root and sifts down: both O(log n). `peek` is O(1). Building a heap from `n` items by heapify is O(n). Items are not fully sorted, only parent-vs-child ordered.
</details>

**Q2. Rust's `BinaryHeap` is a max-heap. How do you get a min-heap?**

<details><summary>Answer</summary>

Wrap the items in `std::cmp::Reverse`: `heap.push(Reverse(x))`, `while let Some(Reverse(x)) = heap.pop()`. For tuples, wrap the whole tuple, `Reverse((dist, node))`, so every field orders ascending. Alternatively implement `Ord` on your own type with the arguments of `cmp` swapped.
</details>

**Q3. How do you put floats in a heap?**

<details><summary>Answer</summary>

`f64` is not `Ord` because NaN is unordered, so wrap it: a newtype implementing `Ord` with `f64::total_cmp` (std only, usable on LeetCode), or `ordered_float::OrderedFloat` from the crate. Keep `PartialEq` consistent with `cmp` (note `-0.0` versus `0.0`). Alternatively scale to integers if the precision allows.
</details>

**Q4. Find the k largest elements (or the k-th largest) of a large array or stream.**

<details><summary>Answer</summary>

Keep a min-heap of size k: push each item, pop when the size exceeds k. At the end the heap holds the k largest and its top is the k-th largest. O(n log k) time, O(k) space, works on streams. Alternatives: sort (O(n log n)), or quickselect (`select_nth_unstable`, O(n) average, needs all data in memory).
</details>

**Q5. How do you maintain the median of a data stream?**

<details><summary>Answer</summary>

Two heaps: a max-heap `low` with the smaller half and a min-heap `high` with the larger half, `low` the same size or one larger. On insert, push into `low`, move its top to `high`, then move `high`'s top back if `high` became larger. The median is `low`'s top or the mean of both tops. O(log n) per insert, O(1) per query.
</details>

**Q6. Dijkstra's algorithm needs decrease-key. How do you do it with `BinaryHeap`?**

<details><summary>Answer</summary>

You don't: push a new `(distance, node)` entry whenever a shorter path is found, and when popping, skip any entry whose distance is larger than the best known (`if d > dist[u] { continue; }`). The heap can hold up to E entries, so the total cost is O(E log E) = O(E log V), the same as with a true decrease-key heap in practice.
</details>

**Q7. When would you use a `BTreeSet` instead of a `BinaryHeap` as a priority queue?**

<details><summary>Answer</summary>

When you also need to remove an arbitrary item, peek at both the minimum and the maximum, or query by range, because the sorted set supports all of these in O(log n) and a heap supports only "the best". The price is the higher constant and the need for unique keys (tie-break with an id, e.g. `(priority, id)`). For plain "push and pop the best", `BinaryHeap` is simpler and faster.
</details>

## Exercises

Open `09-rust/code/exercises/src/ds_heaps.rs`, replace each `todo!()`, then run `cargo test -p exercises ds_heaps` (from `09-rust/code`) until all six tests pass. Reference solutions: `09-rust/code/solutions/src/ds_heaps.rs`. They use only `std`, like LeetCode.

### Exercise 1 — Last Stone Weight (easy)

`Solution::last_stone_weight(stones: Vec<i32>) -> i32` ([LeetCode 1046](https://leetcode.com/problems/last-stone-weight/), Easy): repeatedly smash the two heaviest stones (equal stones vanish, otherwise the heavier loses the lighter's weight); return the weight of the last stone, or 0.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn last_stone_weight(stones: Vec<i32>) -> i32 {
        let mut heap = BinaryHeap::from(stones); // heapify in O(n)
        while heap.len() > 1 {
            let (a, b) = (heap.pop().unwrap(), heap.pop().unwrap());
            if a != b {
                heap.push(a - b); // a >= b, so the difference is positive
            }
        }
        heap.pop().unwrap_or(0)
    }
}
```
`BinaryHeap::from(stones)` heapifies in O(n); each round pops the two largest and pushes back the difference if it is not zero. `pop().unwrap_or(0)` handles the empty heap at the end.
</details>

### Exercise 2 — Kth Largest Element in a Stream (easy)

`KthLargest` ([LeetCode 703](https://leetcode.com/problems/kth-largest-element-in-a-stream/), Easy): `new(k, nums)` and `add(val) -> i32` returning the current k-th largest value.

<details><summary>Solution</summary>

```rust
/// LeetCode 703 — Kth Largest Element in a Stream: a min-heap that never holds more than `k` items.
pub struct KthLargest {
    k: usize,
    heap: BinaryHeap<Reverse<i32>>, // the k largest values seen; the smallest of them is on top
}

impl KthLargest {
    pub fn new(k: i32, nums: Vec<i32>) -> Self {
        let mut me = KthLargest {
            k: k as usize,
            heap: BinaryHeap::new(),
        };
        for x in nums {
            me.add(x);
        }
        me
    }

    pub fn add(&mut self, val: i32) -> i32 {
        self.heap.push(Reverse(val));
        if self.heap.len() > self.k {
            self.heap.pop(); // drop the smallest: it cannot be the k-th largest any more
        }
        self.heap.peek().unwrap().0
    }
}
```
A min-heap (`Reverse`) capped at `k` items holds the `k` largest seen; its top is the k-th largest. `new` just feeds the initial numbers through `add`.
</details>

### Exercise 3 — Top K Frequent Elements (medium)

`Solution::top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32>` ([LeetCode 347](https://leetcode.com/problems/top-k-frequent-elements/), Medium): the `k` most frequent values, in any order.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let mut counts: HashMap<i32, usize> = HashMap::new();
        for x in nums {
            *counts.entry(x).or_insert(0) += 1;
        }
        let k = k as usize;
        let mut heap: BinaryHeap<Reverse<(usize, i32)>> = BinaryHeap::new(); // min-heap of (count, value)
        for (&value, &count) in &counts {
            heap.push(Reverse((count, value)));
            if heap.len() > k {
                heap.pop(); // evict the least frequent
            }
        }
        heap.into_iter().map(|Reverse((_, value))| value).collect()
    }
}
```
Count with a `HashMap` ([lesson 05](05_hashmap_and_hashset_internals.md)), then keep a capped min-heap of `(count, value)`: whenever it grows past `k` the least frequent entry leaves. O(n log k).
</details>

### Exercise 4 — Merge k sorted vectors (medium)

`merge_k_sorted(lists: Vec<Vec<i32>>) -> Vec<i32>`: merge `k` sorted vectors (some may be empty) into one sorted vector in O(n log k). This is the vector version of [LeetCode 23](https://leetcode.com/problems/merge-k-sorted-lists/) (Hard), which does the same with linked lists ([lesson 09](09_linked_lists_in_rust.md)).

<details><summary>Solution</summary>

```rust
pub fn merge_k_sorted(lists: Vec<Vec<i32>>) -> Vec<i32> {
    let mut heap = BinaryHeap::new();
    for (i, list) in lists.iter().enumerate() {
        if let Some(&first) = list.first() {
            heap.push(Reverse((first, i, 0usize))); // (value, which list, position in it)
        }
    }
    let mut out = Vec::with_capacity(lists.iter().map(Vec::len).sum());
    while let Some(Reverse((value, i, pos))) = heap.pop() {
        out.push(value);
        if let Some(&next) = lists[i].get(pos + 1) {
            heap.push(Reverse((next, i, pos + 1)));
        }
    }
    out
}
```
The heap holds `(value, list index, position)` for the current head of each non-empty list. Pop the smallest, then push the next item of the same list if there is one. `Vec::with_capacity` avoids regrowth of the output.
</details>

### Exercise 5 — Find Median from Data Stream (hard)

`MedianFinder` ([LeetCode 295](https://leetcode.com/problems/find-median-from-data-stream/), Hard): `new()`, `add_num(num)`, `find_median() -> f64`.

<details><summary>Solution</summary>

```rust
/// LeetCode 295 — Find Median from Data Stream: two heaps around the middle.
pub struct MedianFinder {
    low: BinaryHeap<i32>,           // the smaller half, largest on top
    high: BinaryHeap<Reverse<i32>>, // the larger half, smallest on top
}

impl MedianFinder {
    pub fn new() -> Self {
        MedianFinder {
            low: BinaryHeap::new(),
            high: BinaryHeap::new(),
        }
    }

    pub fn add_num(&mut self, num: i32) {
        // Route through `low` then `high` so every item of `low` stays <= every item of `high`.
        self.low.push(num);
        let moved = self.low.pop().unwrap();
        self.high.push(Reverse(moved));
        if self.high.len() > self.low.len() {
            let back = self.high.pop().unwrap().0;
            self.low.push(back);
        }
    }

    pub fn find_median(&self) -> f64 {
        if self.low.len() > self.high.len() {
            *self.low.peek().unwrap() as f64
        } else {
            (*self.low.peek().unwrap() as f64 + self.high.peek().unwrap().0 as f64) / 2.0
        }
    }
}
```
The invariant: `low.len() == high.len()` or `low.len() == high.len() + 1`, and every item of `low` is at most every item of `high`. Sending each new number through `low` and then `high` keeps the second part true; the size check repairs the first.
</details>

### Exercise 6 — Network Delay Time (medium)

`Solution::network_delay_time(times: Vec<Vec<i32>>, n: i32, k: i32) -> i32` ([LeetCode 743](https://leetcode.com/problems/network-delay-time/), Medium): `times[i] = [u, v, w]` is a directed edge from `u` to `v` taking `w` time; nodes are numbered `1..=n`. How long until every node has the signal sent from `k`, or `-1` if some node is unreachable?

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn network_delay_time(times: Vec<Vec<i32>>, n: i32, k: i32) -> i32 {
        let n = n as usize;
        let mut graph: Vec<Vec<(usize, i32)>> = vec![Vec::new(); n];
        for t in &times {
            graph[t[0] as usize - 1].push((t[1] as usize - 1, t[2]));
        }
        let mut dist = vec![i32::MAX; n];
        let mut heap = BinaryHeap::new();
        dist[k as usize - 1] = 0;
        heap.push(Reverse((0, k as usize - 1))); // (distance, node): the tuple orders by distance first
        while let Some(Reverse((d, u))) = heap.pop() {
            if d > dist[u] {
                continue; // a stale entry: a shorter path to `u` was already processed
            }
            for &(v, w) in &graph[u] {
                if d + w < dist[v] {
                    dist[v] = d + w;
                    heap.push(Reverse((dist[v], v)));
                }
            }
        }
        match dist.iter().max() {
            Some(&m) if m != i32::MAX => m,
            _ => -1,
        }
    }
}
```
Dijkstra: build adjacency lists with 0-based indices, keep `dist` with `i32::MAX` for "unreached", and push `Reverse((distance, node))`. A popped entry with `d > dist[u]` is stale and skipped. The answer is the largest distance, or `-1` if any distance is still `i32::MAX`. The weights are at most 100 and there are at most 100 nodes, so `d + w` cannot overflow `i32`.
</details>

## Recap

- `BinaryHeap<T>` is a max-heap in a `Vec`: `push` O(log n) worst, `pop` O(log n), `peek` O(1), `BinaryHeap::from(vec)` O(n). Iteration order is arbitrary; `into_sorted_vec` is ascending.
- Smallest-first needs `Reverse(x)`; tuples order field by field, so `Reverse((dist, node))` is the standard Dijkstra entry.
- Heap items must be `Ord`: derive it (field order matters) or implement `cmp` by hand with `PartialOrd` delegating to it; keep `Ord` consistent with `Eq`.
- Floats need a total order: wrap with `f64::total_cmp` (std) or use `OrderedFloat` (crate).
- `peek_mut` replaces the top in O(log n); the guard borrows the heap until dropped.
- Top-k: a capped min-heap, O(n log k). K-way merge: a heap of list heads. Running median: two heaps facing each other.
- No decrease-key: push duplicates and skip stale entries.

## Go deeper

- [std docs — BinaryHeap](https://doc.rust-lang.org/std/collections/struct.BinaryHeap.html) — the API, the time-complexity table, and the note about modifying items through interior mutability.
- [std docs — cmp::Reverse](https://doc.rust-lang.org/std/cmp/struct.Reverse.html) — the wrapper behind every min-heap.
- [std docs — f64::total_cmp](https://doc.rust-lang.org/std/primitive.f64.html#method.total_cmp) — exactly how NaN and signed zeros are ordered.
- [ordered-float on docs.rs](https://docs.rs/ordered-float/latest/ordered_float/) — `OrderedFloat` and `NotNan`, and their NaN rules.
- [Python docs — heapq](https://docs.python.org/3/library/heapq.html) — the Python module this lesson mirrors, with its priority-queue recipes.
- [Wikipedia — Binary heap](https://en.wikipedia.org/wiki/Binary_heap) — the array layout, sift-up and sift-down, and the O(n) heapify argument.
- LeetCode, practise in this order: [Last Stone Weight](https://leetcode.com/problems/last-stone-weight/) (Easy) · [Kth Largest Element in a Stream](https://leetcode.com/problems/kth-largest-element-in-a-stream/) (Easy) · [Kth Largest Element in an Array](https://leetcode.com/problems/kth-largest-element-in-an-array/) (Medium) · [Top K Frequent Elements](https://leetcode.com/problems/top-k-frequent-elements/) (Medium) · [Network Delay Time](https://leetcode.com/problems/network-delay-time/) (Medium) · [Find Median from Data Stream](https://leetcode.com/problems/find-median-from-data-stream/) (Hard).

**Next:** [lesson 09 — Linked lists in Rust](09_linked_lists_in_rust.md).
