# Choosing the right structure — a decision guide, the Python → Rust cheat sheet and borrow-checker fixes

**09 · Rust › Data structures · Lesson 13** · ~90 min · Level: Core · Prerequisites: [Lesson 12 — Advanced structures for DSA](12_advanced_structures_for_dsa.md), [Lesson 11 — Graphs, union-find and arenas](11_graphs_union_find_and_arenas.md), [Lesson 06 — BTreeMap and BTreeSet](06_btreemap_and_btreeset_sorted_containers.md), [Lesson 05 — HashMap and HashSet internals](05_hashmap_and_hashset_internals.md), [Lesson 01 — Complexity and DSA in Rust](01_complexity_and_dsa_in_rust.md), [Python: choosing the right structure](../../01-python/04-data-structures/10_choosing_the_right_structure.ipynb) · updated: 2026-11-26

> **Run the example:** `cargo run -p examples --bin d13_choosing_the_right_structure` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises ds_choosing` · solutions in `code/solutions/src/ds_choosing.rs` (`cargo test -p solutions`)
> **Toolchain used for the outputs and errors below:** `rustc 1.99.1 (2026-10-13)`, as of November 2026.

## What you'll learn

- Pick the structure from the **operations** a problem needs, using a decision flowchart and the signals hidden in a problem statement.
- Translate any Python data-structure idiom (lists, dicts, `bisect`, `heapq`, `deque`, `SortedList`, node classes) into its Rust equivalent, with cost and the lesson that teaches it.
- Recognise and fix the borrow-checker errors that DSA code produces: mutating while iterating, reading a map and then inserting, moving out of a `Vec`, two `&mut` into one `Vec`, a memo inside `&mut self`.
- Combine structures (a `HashMap` plus a `BTreeSet`, a heap plus a table of live entries) when no single one fits.
- Solve problems where choosing the structure **is** the solution.

## Big picture

The previous twelve lessons each taught one family of structures. Real problems do not say "use a heap". They say "the k most frequent", "the next warmer day", "the booking that overlaps", "the value at or before time t". An experienced programmer reads such a sentence and **names the operations** (count, take the smallest k, find the nearest at-or-before, insert while keeping order) and each operation has a best structure. The skill is the translation from words to operations to structure, and in Rust a second step: knowing which form of that structure the borrow checker lets you write comfortably.

| Question you ask | Why it decides the structure |
|---|---|
| Is access by **position**, by **key**, by **order** or by **priority**? | position → `Vec`; key → `HashMap`; order → `BTreeMap` or a sorted `Vec`; priority → `BinaryHeap` |
| Which end do I add to and remove from? | one end → `Vec` (stack); both ends → `VecDeque` |
| Does the data change after I start querying? | no → sort once, prefix sums; yes → a tree or heap |
| How many items? | tiny → anything; 10⁵ and up → the O() column matters |
| Do I need sorted **iteration** or only lookup? | sorted → `BTree*`; lookup only → `Hash*` |

## From Python

The Python version of this lesson ([choosing the right structure](../../01-python/04-data-structures/10_choosing_the_right_structure.ipynb)) ends with "combine a `dict` with a sorted list". The decisions are the same in Rust; three things change.

| Python habit | Rust reality |
|---|---|
| any hashable thing is a key; lists are not | a key needs `Hash + Eq`: tuples, arrays like `[u8; 26]`, `String`, integers all work; `f64` does not |
| a `dict` iterates in insertion order | a `HashMap` iterates in an unspecified order that **changes between runs**; sort the keys or use `BTreeMap` / `IndexMap` |
| the data structures hold references to shared objects | collections **own** their elements; handing out a `&T` borrows the whole collection (the cause of most errors in section 4) |
| `sortedcontainers` for an ordered map | `BTreeMap` is in `std`, with `range` for floor/ceiling; there is no rank/select |
| `heapq` is a min-heap | `BinaryHeap` is a **max**-heap: wrap in `Reverse` |
| recursion depth is limited to about 1000 | recursion is not counted, but deep recursion overflows the stack |

The mental-model shifts:

1. **Choose the owner first.** Ask "who owns this data, and who only reads it?" The answer decides between a value, an index or a reference.
2. **Indices beat references inside structures.** A `Vec<usize>` of positions is `Copy`, never dangles and never conflicts with the borrow checker; a `Vec<&T>` locks the original collection.
3. **Costs are explicit.** `.clone()`, `collect()` and `to_vec()` allocate. A solution that clones inside a loop quietly changes its complexity.

## 1. Start from the operations

Write the operations as a list before choosing anything. Example: "Time Based Key-Value Store" says `set(key, value, timestamp)` and `get(key, timestamp)` returns the value with the **largest timestamp not after** the one asked for. The operations are: look up by key; then, inside that key, find the last entry at or before a time. "By key" is a `HashMap`. "Last at or before, in time order" is a floor query: a sorted `Vec` with `partition_point`, or a `BTreeMap`. Timestamps only increase, so a `Vec` that is already sorted is enough (exercise 5). One sentence, two structures: `HashMap<String, Vec<(i32, String)>>`.

Signals in problem statements:

| If the statement says… | think… | Structure |
|---|---|---|
| "have I seen this?", "duplicates", "contains" | membership | `HashSet` |
| "count", "frequency", "how many times" | counting | `HashMap<K, usize>` or `[usize; 26]` |
| "group by", "anagrams", "same key" | grouping | `HashMap<K, Vec<V>>` with the entry API |
| "k largest", "k smallest", "k most frequent", "next to process" | priority | `BinaryHeap` (with `Reverse` for min) |
| "next greater", "previous smaller", "span" | monotonic | `Vec` stack of indices |
| "window of size k", "max in each window" | monotonic window | `VecDeque` of indices |
| "nearest at or before", "overlap", "closest", "range query", sorted insertions | order | `BTreeMap` / `BTreeSet`, or a sorted `Vec` + `partition_point` |
| "sorted array", "monotone predicate", "minimise the maximum" | binary search | `binary_search`, `partition_point` |
| "shortest path", "fewest steps" | graph | BFS (`VecDeque`); weighted: Dijkstra (`BinaryHeap`) |
| "connected", "groups", "merge sets" | disjoint sets | union-find |
| "prefix", "words starting with" | prefix tree | trie |
| "range sum, with updates" | tree | Fenwick or segment tree |
| "most recently used", "evict the oldest" | recency order | `HashMap` + arena list |

## 2. The Python → Rust DSA cheat sheet

Every structure of lessons 01 to 12, with its Python equivalent, the cost of its main operations and where it is taught. "avg" means average; "am." means amortised. Costs assume the standard library.

**Sequences, slices and searching**

| Python | Rust | Main costs | Lesson |
|---|---|---|---|
| `list` as array: `a[i]`, `a.append(x)`, `a.pop()` | `Vec<T>`: `v[i]`, `push`, `pop` | O(1), O(1) am., O(1) | [02](02_vec_and_slices_internals.md) |
| `a.insert(i, x)`, `a.pop(i)`, `del a[i]` | `insert`, `remove`; `swap_remove` if order does not matter | O(n); `swap_remove` O(1) | [02](02_vec_and_slices_internals.md) |
| `a[l:r]` (copies) | `&v[l..r]` (a borrowed slice, no copy); `.to_vec()` to copy | O(1) / O(k) | [02](02_vec_and_slices_internals.md) |
| `a.sort()`, `sorted(a, key=…)` | `sort` (stable), `sort_unstable`, `sort_by_key`, `sort_by(\|a, b\| …)` | O(n log n) | [02](02_vec_and_slices_internals.md) |
| `a[-1]`, `max(a)`, `sum(a)` | `v.last()` (an `Option`), `iter().max()` (an `Option`), `iter().sum::<i64>()` | O(1), O(n), O(n) | [01](01_complexity_and_dsa_in_rust.md), [02](02_vec_and_slices_internals.md) |
| 2-D list `[[0] * m for _ in range(n)]` | `vec![vec![0; m]; n]`, or one flat `Vec` indexed `r * m + c` | O(1) index | [02](02_vec_and_slices_internals.md) |
| `bisect_left(a, x)` / `bisect_right(a, x)` | `partition_point(\|&y\| y < x)` / `partition_point(\|&y\| y <= x)` | O(log n) | [03](03_binary_search_and_sorted_vecs.md) |
| `x in sorted_list` via bisect | `binary_search(&x)` (a `Result<usize, usize>`) | O(log n) | [03](03_binary_search_and_sorted_vecs.md) |
| `bisect.insort(a, x)` | `binary_search` then `insert` at the index | O(n) (the shift) | [03](03_binary_search_and_sorted_vecs.md) |
| `s[i]`, `ord`, `chr`, `bytes` | `s.as_bytes()[i]`, `b'a'`, `(b'a' + n) as char`, `Vec<u8>` | O(1) | [04](04_strings_and_bytes_for_dsa.md) |
| two pointers, sliding window on a list | indices into a slice; `windows(k)`, `chunks(k)` | O(n) | [02](02_vec_and_slices_internals.md) |

**Maps, sets and sorted containers**

| Python | Rust | Main costs | Lesson |
|---|---|---|---|
| `dict` | `HashMap<K, V>` (random order) | O(1) avg | [05](05_hashmap_and_hashset_internals.md) |
| `set` | `HashSet<T>` | O(1) avg | [05](05_hashmap_and_hashset_internals.md) |
| `collections.Counter` | `HashMap<K, usize>` with `*m.entry(k).or_insert(0) += 1` | O(1) avg | [05](05_hashmap_and_hashset_internals.md) |
| `defaultdict(list)` | `m.entry(k).or_default().push(x)` | O(1) avg | [05](05_hashmap_and_hashset_internals.md) |
| insertion-ordered `dict` | `IndexMap` (a crate, not on LeetCode), or a `Vec` + `HashMap` of positions | O(1) avg | [05](05_hashmap_and_hashset_internals.md) |
| `SortedDict` / `SortedList` | `BTreeMap<K, V>` / `BTreeSet<T>` (a multiset: `BTreeMap<K, usize>`) | O(log n) | [06](06_btreemap_and_btreeset_sorted_containers.md) |
| floor / ceiling (`bisect` on a sorted list) | `range(..=x).next_back()` / `range(x..).next()` | O(log n) | [06](06_btreemap_and_btreeset_sorted_containers.md) |
| `SortedList.irange`, `SortedDict.peekitem(0)` | `range(a..b)`, `first_key_value()`, `pop_first()`, `last_key_value()` | O(log n + k) | [06](06_btreemap_and_btreeset_sorted_containers.md) |
| `SortedList[k]` / `.bisect` (rank, select) | **not in `std`**: keep a Fenwick tree over compressed values | O(log n) | [06](06_btreemap_and_btreeset_sorted_containers.md), [12](12_advanced_structures_for_dsa.md) |

**Stacks, queues and heaps**

| Python | Rust | Main costs | Lesson |
|---|---|---|---|
| list as a stack | `Vec`: `push`, `pop`, `last()` | O(1) | [07](07_stacks_queues_and_deques.md) |
| `collections.deque` | `VecDeque`: `push_back`, `pop_front`, `push_front`, `pop_back` | O(1) | [07](07_stacks_queues_and_deques.md) |
| monotonic stack / deque | `Vec` / `VecDeque` of indices | O(n) total | [07](07_stacks_queues_and_deques.md) |
| `queue.Queue` across threads | `mpsc::channel`, or `Mutex<VecDeque>` | O(1) + locking | [07](07_stacks_queues_and_deques.md) |
| `heapq.heappush` / `heappop` (min-heap) | `BinaryHeap<Reverse<T>>` (`push`, `pop`, `peek`) | O(log n), O(1) peek | [08](08_heaps_and_priority_queues.md) |
| `heapq.nlargest(k, a)` | a min-heap of size k | O(n log k) | [08](08_heaps_and_priority_queues.md) |
| `heapq.merge`, `PriorityQueue` | k-way merge with a heap of `(value, list, index)` | O(n log k) | [08](08_heaps_and_priority_queues.md) |
| heap of `(priority, item)` tuples | the same, or a struct with a custom `Ord`; floats need `total_cmp` | | [08](08_heaps_and_priority_queues.md) |

**Linked structures**

| Python | Rust | Main costs | Lesson |
|---|---|---|---|
| `class ListNode: next` | `Option<Box<ListNode>>`; `take()`, `as_ref()`, `as_mut()` | O(1) per link | [09](09_linked_lists_in_rust.md) |
| doubly linked list, `OrderedDict` for an LRU cache | `HashMap` + index arena with sentinels | O(1) | [09](09_linked_lists_in_rust.md) |
| `class TreeNode: left, right` | `Option<Rc<RefCell<TreeNode>>>` (LeetCode), `Option<Box<Node>>` or an arena (yours) | O(h) | [10](10_trees_in_rust.md) |
| trie as nested dicts | `[Option<Box<Node>>; 26]` or `HashMap<char, Node>` children | O(L) per word | [10](10_trees_in_rust.md) |
| `defaultdict(list)` graph | `Vec<Vec<usize>>` (weighted: `Vec<Vec<(usize, i64)>>`) | O(V + E) | [11](11_graphs_union_find_and_arenas.md) |
| grid neighbours with `dr, dc` | direction array + `checked_add_signed` | O(1) | [11](11_graphs_union_find_and_arenas.md) |
| BFS `deque`, DFS recursion | `VecDeque` queue, `Vec` stack (no recursion) | O(V + E) | [11](11_graphs_union_find_and_arenas.md) |
| Dijkstra with `heapq` | `BinaryHeap<Reverse<(i64, usize)>>` | O((V + E) log V) | [11](11_graphs_union_find_and_arenas.md) |
| union-find class | `UnionFind { parent, size }`, path compression | ≈ O(1) | [11](11_graphs_union_find_and_arenas.md) |
| `networkx` | `petgraph` (a crate, not on LeetCode) | | [11](11_graphs_union_find_and_arenas.md) |

**Numbers, bits and tables**

| Python | Rust | Main costs | Lesson |
|---|---|---|---|
| `bit_count()`, `x & -x`, `1 << i` | `count_ones()`, `x & x.wrapping_neg()`, `1u64 << i` | O(1) | [12](12_advanced_structures_for_dsa.md) |
| a set of small ints | bitset in `Vec<u64>` | O(1) per bit | [12](12_advanced_structures_for_dsa.md) |
| `itertools.accumulate`, prefix sums | a `Vec` with a leading 0 (1-D and 2-D) | O(1) per query | [12](12_advanced_structures_for_dsa.md) |
| difference array, Fenwick, segment tree | the same, hand-written | O(1), O(log n), O(log n) | [12](12_advanced_structures_for_dsa.md) |
| `@lru_cache` memo, DP list | `HashMap` memo, or a `Vec` table | O(states) | [12](12_advanced_structures_for_dsa.md) |
| `float("inf")`, unbounded ints | `Option<i64>`, `i64::MAX / 2`, explicit widths and `checked_*` | | [01](01_complexity_and_dsa_in_rust.md) |

## 3. Combining structures

When one structure answers some operations and another answers the rest, **keep both and keep them in step**. The cost is that every update must touch both, so wrap them in one struct with methods that do so; the rest of the code never touches the pieces directly.

| Need | Combination | Where |
|---|---|---|
| lookup by key **and** ranking by score | `HashMap<K, score>` + `BTreeSet<(Reverse<score>, K)>` | this lesson, section 3 below |
| lookup by key **and** recency order | `HashMap` + arena-based list | [lesson 09](09_linked_lists_in_rust.md) |
| priority queue whose priorities change | `BinaryHeap` + a table of live entries (lazy deletion) | [lesson 11](11_graphs_union_find_and_arenas.md) |
| insertion order **and** O(1) lookup | `Vec` of keys + `HashMap` key → position, or `IndexMap` | [lesson 05](05_hashmap_and_hashset_internals.md) |
| latest value at or before a time, per key | `HashMap<K, Vec<(time, V)>>` + `partition_point` | exercise 5 |
| count **and** the k most frequent | `HashMap` for counts, then a size-k heap | exercise 2 |

```rust
#[derive(Default)]
struct Leaderboard {
    score: HashMap<String, i64>,
    ranking: BTreeSet<(Reverse<i64>, String)>,      // best score first, then name
}

impl Leaderboard {
    fn add(&mut self, player: &str, points: i64) {
        let old = self.score.get(player).copied();    // copy the number out: the borrow of `score` ends here
        if let Some(old) = old {
            self.ranking.remove(&(Reverse(old), player.to_string()));   // remove the stale entry
        }
        let new = old.unwrap_or(0) + points;
        self.score.insert(player.to_string(), new);
        self.ranking.insert((Reverse(new), player.to_string()));
    }
}
```

```text
== 3. combining structures ==
  leaderboard top 3: [("ana", 80), ("cy", 60), ("ben", 50)]
  priority queue with lazy deletion: [("build", 9), ("test", 3), ("lint", 1)]
  Iterator::partition split: [0, 2, 4] / [1, 3, 5]
```

**What just happened:** after the five updates ana has `50 + 30 = 80`, ben `70 − 20 = 50` and cy 60, and the `BTreeSet` of `(Reverse(score), name)` iterates best first, so "top 3" is `take(3)`. Each `add` removes the **old** `(score, name)` entry before inserting the new one: forgetting that leaves a ghost entry. The second line is the lazy-deletion pattern: changing a task's priority pushes a **new** heap entry, and when an old entry pops it is ignored unless it still matches the live table (`build` was pushed with 5 and then 9; only 9 is accepted). The last line shows `Iterator::partition`, which splits one pass into two collections.

## 4. Borrow-checker pitfalls in DSA code, and their fixes

Almost all borrow errors in algorithm code are one of five shapes. For each: the error, why it happens, and the fix that keeps the algorithm unchanged. The rule behind all of them: **while a shared borrow (`&`) is alive nobody may mutate; while a mutable borrow (`&mut`) is alive nobody else may touch the value.** A `for x in &v` loop holds a shared borrow of `v` for the whole loop.

**(a) Mutating a collection while iterating over it.**

```rust
let mut v = vec![1, 2, 3];
for x in &v {
    if x % 2 == 1 {
        v.push(x * 10);
    }
}
```

```text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
 --> src/main.rs:5:13
  |
3 |       for x in &v {
  |       -        --
  |       |        |
  |       |        immutable borrow occurs here
  |       |        immutable borrow later used here
4 |           if x % 2 == 1 {
5 |               v.push(x * 10);
  |               ^^^^^^^^^^^^^^ mutable borrow occurs here
  |
  = help: consider using an index-based loop instead, or collecting modifications into a separate collection
```

(The compiler's drawing is trimmed a little.) Why it is an error, not a convenience: `push` may reallocate the buffer, which would leave the loop's iterator pointing at freed memory. Python lets you do it and gives surprising results; Rust refuses. Fixes: **collect the changes first** and apply them after the loop (`let extra: Vec<_> = v.iter().filter(…).map(…).collect(); v.extend(extra);`), or **loop over indices** (`for i in 0..v.len() { … v.push(v[i] * 10) … }`; `v.len()` is read once, so only the original items are visited). Both gave `[1, 2, 3, 10, 30]` in the example. For removal while iterating use `retain` ([lesson 02](02_vec_and_slices_internals.md)).

**(b) Reading from a map, then inserting into the same map.**

```rust
if let Some(list) = seen.get("a") {
    seen.insert("b".to_string(), list.clone());
    println!("{}", list.len());
}
```

```text
error[E0502]: cannot borrow `seen` as mutable because it is also borrowed as immutable
 --> src/main.rs:7:9
  |
6 |     if let Some(list) = seen.get("a") {
  |                         ---- immutable borrow occurs here
7 |         seen.insert("b".to_string(), list.clone());
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
8 |         println!("{}", list.len());
  |                        ---- immutable borrow later used here
```

`list` is a reference **into** the map, and `insert` may rehash and move every entry. Fix: **copy or clone what you need out of the map before mutating** (`let copy = seen.get("a").cloned();`, then `if let Some(list) = copy { seen.insert(…) }`), or use the **entry API** (`seen.entry(k).or_default().push(x)`) when the update depends only on the same key. For `Copy` values `.copied()` is free.

**(c) Moving a value out of a `Vec` by index.**

```rust
let words = vec!["tea".to_string(), "eat".to_string()];
let first = words[0];
```

```text
error[E0507]: cannot move out of index of `Vec<String>`
 --> src/main.rs:3:17
  |
3 |     let first = words[0];
  |                 ^^^^^^^^ move occurs because value has type `String`, which does not implement the `Copy` trait
  |
help: consider borrowing here
  |
3 |     let first = &words[0];
  |                 +
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let first = words[0].clone();
  |                         ++++++++
```

Indexing gives a **place**, and a `Vec` may not have a hole in the middle. Pick by intent: **borrow** (`&words[0]`) if you only read; **`.clone()`** if you need an independent copy and the cost is acceptable; **`std::mem::take(&mut words[1])`** to move the value out and leave `Default` (an empty string) behind; **`swap_remove(i)`** to remove and return it in O(1) when order is irrelevant; **`into_iter()`** when you are done with the whole `Vec`. The example prints `clone: "tea", mem::take: "eat", swap_remove: "ate", left: ["tea", ""]`.

**(d) Two mutable elements of one `Vec`.** [Lesson 10](10_trees_in_rust.md) showed E0499 for `let a = &mut v[0]; let b = &mut v[1];`. The fixes, from the simplest:

```rust
v.swap(i, j);                                   // exchange two elements
let (left, right) = v.split_at_mut(2);          // two non-overlapping &mut slices
left[0] += right[0];
if let Ok([a, b]) = v.get_disjoint_mut([1, 2]) {   // N distinct indices at once (stable since Rust 1.86)
    std::mem::swap(a, b);
}
```

`get_disjoint_mut` returns `Err` if two indices are equal or out of range, so the check the compiler cannot do is done at run time (the example prints `true` for `[1, 1]`). Often the best fix is to **copy the `Copy` value out first** (`let add = v[1]; v[0] += add;`).

**(e) A memo inside `&mut self`.**

```rust
fn fib(&mut self, n: u64) -> u64 {
    if n < 2 { return n; }
    let cached = self.memo.get(&n);                  // a shared borrow of self.memo ...
    let value = self.fib(n - 1) + self.fib(n - 2);   // ... still alive here
    if let Some(c) = cached { return *c; }
    self.memo.insert(n, value);
    value
}
```

```text
error[E0502]: cannot borrow `*self` as mutable because it is also borrowed as immutable
  --> src/main.rs:13:21
   |
12 |         let cached = self.memo.get(&n);
   |                      --------- immutable borrow occurs here
13 |         let value = self.fib(n - 1) + self.fib(n - 2);
   |                     ^^^^^^^^^^^^^^^ mutable borrow occurs here
14 |         if let Some(c) = cached {
   |                          ------ immutable borrow later used here
```

(A second, identical error is reported for the second recursive call.) The recursive call needs all of `*self` mutably while `cached` still borrows a field. Fix by **ending the borrow before recursing**: look up, copy the number out and return early (`if let Some(&c) = self.memo.get(&n) { return c; }`), then recurse, then insert. The example's `Solver::fib(60)` computes `1548008755920` this way. The same shape appears whenever you call `&mut self` methods while holding a `&self.field`.

**(f) References inside structures: store indices.** A `Vec<&String>` borrows the `Vec<String>` it came from for as long as it lives, which blocks pushing to the original, and a struct holding such references needs lifetime parameters. Store **positions** instead (`Vec<usize>`), or clone small keys. The example builds `picked: Vec<&String>` only at the moment of use, from `order: Vec<usize>`, and prints `["z", "x", "y"]`.

```text
== 2. borrow-checker fixes ==
  (a) collect then extend: [1, 2, 3, 10, 30]
      index loop:          [1, 2, 3, 10, 30]
  (b) clone out, then insert; or use entry(): keys ["a", "b", "c"]
  (c) clone: "tea", mem::take: "eat", swap_remove: "ate", left: ["tea", ""]
  (d) swap, split_at_mut, get_disjoint_mut: [7, 3, 2, 1]; same index twice is an error: true
  (e) fib(60) with the memo in self: 1548008755920
  (f) a Vec<usize> of indices into `names`: ["z", "x", "y"]
```

**What just happened:** each fix keeps the algorithm and changes only **when the borrow ends** or **who owns the data**. In (d), the starting `[1, 2, 3, 4]` became `[4, 2, 3, 1]` after `swap(0, 3)`, `[7, 2, 3, 1]` after the `split_at_mut` addition (`4 + 3`) and `[7, 3, 2, 1]` after swapping elements 1 and 2.

## 5. A tour of the structures in one place

The example's first section runs one line per structure, as a memory aid:

```text
== 1. a tour: one line per structure ==
  Vec + partition_point: first >= 4 is at index 3
  BTreeMap floor(25) = Some((20, "twenty")), ceiling(25) = Some((30, "thirty"))
  BTreeMap range 15..=30: [20, 25, 30]
  BinaryHeap<Reverse>: pops Some(1) first
  VecDeque after push_front(0), pop_back(): [0, 1, 2, 3]
  IndexMap counts, first-seen order: {"pear": 3, "apple": 2, "fig": 1}
  HashSet de-duplicates (sorted for printing): [1, 2, 3]
```

**What just happened:** in the sorted array `[1, 3, 3, 5, 8, 13]` the first element not less than 4 is at index 3 (the 5). The `BTreeMap` answered "nearest at or below 25" (`20`) and "nearest at or above 25" (`30`) with `range`, and after inserting 25 the range `15..=30` held three keys. The min-heap (a `BinaryHeap<Reverse<i32>>`) popped 1 first. The deque lost its back and gained a front. `IndexMap` counted words and kept the **first-seen order**, which a `HashMap` would not (and the crate is not available on LeetCode). `HashSet` removed the duplicate 3.

**Performance notes** (no figures: they depend on your machine, and [lesson 01](01_complexity_and_dsa_in_rust.md) shows how to measure):

- Compile with `--release` before judging speed; debug builds are many times slower and add overflow checks.
- Prefer contiguous structures: a `Vec` or `VecDeque` usually beats a linked list or a tree of boxes at the same O() because of cache locality and fewer allocations.
- `Vec::with_capacity(n)` and reusing a buffer with `clear()` avoid repeated allocation in a hot loop.
- The default `HashMap` hasher is deliberately slow-but-safe ([lesson 05](05_hashmap_and_hashset_internals.md)); a faster hasher is an option in your own programs, but LeetCode has only `std`.
- `sort_unstable` is faster than `sort` when equal elements need not keep their order.
- Clone in a loop only on purpose: `.clone()` of a `String`, `Vec` or `HashMap` is O(size).
- A flat `Vec` for a 2-D table is one allocation; `Vec<Vec<T>>` is one per row.

## Visualize it

```mermaid
flowchart TD
    S["Read the problem and list the operations"] --> A{"Access by position?"}
    A -- "yes" --> V["Vec or slice<br/>sort first if you need searching"]
    A -- "no" --> B{"Look up by key?"}
    B -- "yes, order not needed" --> H["HashMap or HashSet"]
    B -- "yes, and sorted order or nearest key" --> T["BTreeMap or BTreeSet"]
    B -- "no" --> C{"Take the smallest or largest next?"}
    C -- "yes" --> P["BinaryHeap<br/>Reverse for a min-heap"]
    C -- "no" --> D{"Add and remove at which end?"}
    D -- "one end" --> ST["Vec as a stack"]
    D -- "both ends or first in first out" --> Q["VecDeque"]
    D -- "relations between items" --> G{"Edges and paths?"}
    G -- "yes" --> GR["Adjacency lists:<br/>BFS, Dijkstra, union-find"]
    G -- "tree shaped" --> TR["Box tree, arena or Rc RefCell<br/>trie for prefixes"]
```

```text
problem sentence                                         operations                         structure
"the k most frequent elements"                           count, keep best k                 HashMap + BinaryHeap (size k)
"for each day, days until a warmer one"                  next greater element               Vec stack of indices
"does this booking overlap another?"                     nearest start before / after       BTreeMap (floor + ceiling)
"the value at or before time t, per key"                 by key, then floor in time         HashMap<K, Vec<(t, V)>> + partition_point
"longest run of consecutive numbers"                     membership, from run starts only   HashSet
"group words that are anagrams"                          key = letter counts                HashMap<[u8; 26], Vec<String>>
```

**Reading the plot:** the flowchart asks its questions in the order of cost: positions first because a `Vec` is the cheapest structure, then keys, then priorities, then ends, then relations. The table maps six real sentences to their operations and their structure, which is the skill the exercises practise. Notice that two of the six use **two** structures: one answers "who", the other "which one is best".

## Common mistakes

- **Choosing by name, not by operations.** "Sounds like a graph" is not a plan; list the operations and their frequency, then choose.
- **A `HashMap` where order matters.** Its iteration order is random and changes between runs. Sort the keys, use `BTreeMap`, or keep an insertion index.
- **A sorted `Vec` with many inserts in the middle.** Each `insert` is O(n). Switch to `BTreeMap`/`BTreeSet`, or batch the inserts and sort once.
- **A `Vec` used as a queue with `remove(0)`.** O(n) per pop. Use `VecDeque`.
- **A max-heap where a min-heap is needed.** Forgetting `Reverse` gives the largest first. Put the priority first in the tuple.
- **Holding a reference into a collection and then mutating it.** E0502. Copy the value out, use the entry API, or store an index.
- **Moving out of a `Vec` by index.** E0507. Borrow, clone, `mem::take`, or `swap_remove`.
- **Fixing every borrow error with `.clone()`.** It compiles but adds O(size) work per call; first try ending the borrow earlier or switching to indices.
- **Keeping two structures in step by hand.** Forgetting one update leaves ghost entries. Hide both inside one struct and expose only methods.
- **Reaching for `Rc<RefCell<…>>` because it is the judge's type.** In your own code use `Box`, an arena or indices.
- **Using a crate on the judge.** LeetCode offers `std` only (as of November 2026): `IndexMap`, `petgraph` and `OrderedFloat` are for your own programs.

## Interview corner

**Q1. A problem asks for "the k most frequent elements". Which structures, and what is the complexity?**

<details><summary>Answer</summary>

Count with a `HashMap<T, usize>` in O(n); then keep the k best in a `BinaryHeap<Reverse<(count, value)>>`, pushing each entry and popping when the heap exceeds k: O(n log k). Alternatives: sort the counts, O(n log n), or bucket the values by count (an array of lists indexed by frequency), O(n). The heap wins when k is much smaller than the number of distinct values.
</details>

**Q2. You need the nearest booking before and after a time, with inserts. What do you use?**

<details><summary>Answer</summary>

A `BTreeMap<start, end>`: `range(..=t).next_back()` is the floor (the booking starting at or before `t`) and `range((Excluded(t), Unbounded)).next()` the next one after. Both O(log n), as is the insert. A sorted `Vec` with `partition_point` answers the same queries but each insert costs O(n); use it when inserts are rare. A `HashMap` cannot answer neighbour queries.
</details>

**Q3. Why does `for x in &v { v.push(*x) }` not compile, and what do you do?**

<details><summary>Answer</summary>

The loop holds a shared borrow of `v` for its whole length, and `push` needs a mutable borrow (E0502). It is also genuinely unsafe: `push` can reallocate, leaving the iterator dangling. Collect the new items into a separate `Vec` and `extend` afterwards, or loop over indices with the length read once, or use `retain`/`drain` for removals.
</details>

**Q4. When would you combine two data structures, and how do you keep them consistent?**

<details><summary>Answer</summary>

When no single structure supports all the operations at the needed cost: a `HashMap` for lookup by key plus a `BTreeSet` (or heap) for ranking; a `HashMap` plus a linked list for an LRU cache; a heap plus a table of live entries for priorities that change. Wrap both in one struct whose methods update both, so no caller can update only one. Remove the stale entry from the ordered structure before inserting the new one, or lazily skip stale heap entries when they pop.
</details>

**Q5. `HashMap` or `BTreeMap`?**

<details><summary>Answer</summary>

`HashMap` for plain lookup, insert and delete: O(1) average, random order. `BTreeMap` when you need sorted iteration, range queries, floor/ceiling or `first`/`last`: O(log n) per operation but ordered and with no hashing requirement (only `Ord`). If you need insertion order, neither: use `IndexMap` or a `Vec` plus index map. Floats cannot be keys in either without a wrapper.
</details>

**Q6. Where does your Python habit of "just keep a reference" break in Rust DSA code?**

<details><summary>Answer</summary>

Collections own their elements, so a reference into a collection locks it: you cannot mutate the collection while the reference lives. Storing `&T` in other structures forces lifetime parameters and blocks growth of the original. Idiomatic Rust stores **indices** (`usize`, Copy, no lifetimes) or clones cheap keys, uses arenas for linked structures, and copies small values out before mutating. When shared ownership is truly needed, `Rc` (and `RefCell` for mutation) is the explicit, counted way.
</details>

## Exercises

Open `09-rust/code/exercises/src/ds_choosing.rs`, replace each `todo!()`, then run `cargo test -p exercises ds_choosing` (from `09-rust/code`) until all six tests pass. Reference solutions: `09-rust/code/solutions/src/ds_choosing.rs`. In this set the point is the **choice**: before you code, write down the operations and name the structure; each solution says what the right choice was and what the tempting wrong one costs.

### Exercise 1 — Longest Consecutive Sequence (medium)

`Solution::longest_consecutive(nums: Vec<i32>) -> i32` ([LeetCode 128](https://leetcode.com/problems/longest-consecutive-sequence/), Medium): the length of the longest run of consecutive integers in an unsorted list, in O(n).

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        let set: HashSet<i32> = nums.into_iter().collect();
        let mut best = 0;
        for &x in &set {
            if set.contains(&(x - 1)) {
                continue; // not the start of a run
            }
            let mut len = 1;
            while set.contains(&(x + len)) {
                len += 1;
            }
            best = best.max(len);
        }
        best
    }
}
```
Sorting would be O(n log n). A `HashSet` answers "is x − 1 present?" in O(1): only a number **without** a predecessor starts a run, and each run is walked once, so the total is O(n).
</details>

### Exercise 2 — Top K Frequent Elements (medium)

`Solution::top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32>` ([LeetCode 347](https://leetcode.com/problems/top-k-frequent-elements/), Medium): the k most frequent values, in any order.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let mut counts: HashMap<i32, usize> = HashMap::new();
        for x in nums {
            *counts.entry(x).or_insert(0) += 1;
        }
        let mut heap = BinaryHeap::new(); // holds at most k (count, value) pairs, the smallest on top
        for (value, count) in counts {
            heap.push(Reverse((count, value)));
            if heap.len() > k as usize {
                heap.pop();
            }
        }
        heap.into_iter().map(|Reverse((_, value))| value).collect()
    }
}
```
Two structures: a `HashMap` to count, then a min-heap (`Reverse`) capped at k entries, so the least frequent of the best k is always on top and is evicted first. O(n log k). Sorting all the counts also works, at O(n log n).
</details>

### Exercise 3 — Daily Temperatures (medium)

`Solution::daily_temperatures(temperatures: Vec<i32>) -> Vec<i32>` ([LeetCode 739](https://leetcode.com/problems/daily-temperatures/), Medium): for each day, how many days until a warmer one (0 if never).

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn daily_temperatures(temperatures: Vec<i32>) -> Vec<i32> {
        let mut answer = vec![0; temperatures.len()];
        let mut waiting: Vec<usize> = Vec::new(); // indices, temperatures decreasing from bottom to top
        for (day, &temp) in temperatures.iter().enumerate() {
            while let Some(&top) = waiting.last() {
                if temperatures[top] >= temp {
                    break;
                }
                waiting.pop();
                answer[top] = (day - top) as i32;
            }
            waiting.push(day);
        }
        answer
    }
}
```
A monotonic stack of day indices whose temperatures are non-increasing: a warmer day pops every colder day and answers them. Each index is pushed and popped once: O(n). A nested loop would be O(n²).
</details>

### Exercise 4 — My Calendar I (medium)

`MyCalendar` ([LeetCode 729](https://leetcode.com/problems/my-calendar-i/), Medium): `new()` and `book(start, end) -> bool`, which accepts a half-open interval `[start, end)` only if it overlaps no earlier accepted one. The stub keeps `new`.

<details><summary>Solution</summary>

```rust
/// LeetCode 729 — My Calendar I: reject a booking that overlaps an existing one.
/// The judge's Rust template spells `book(&self, ..)`; `&mut self` is accepted there too.
#[derive(Default)]
pub struct MyCalendar {
    booked: BTreeMap<i32, i32>, // start -> end, half-open [start, end)
}

impl MyCalendar {
    pub fn new() -> Self {
        MyCalendar::default()
    }

    pub fn book(&mut self, start_time: i32, end_time: i32) -> bool {
        // the booking that starts last at or before `start_time` must end by then ...
        let before = self.booked.range(..=start_time).next_back();
        if before.is_some_and(|(_, &end)| end > start_time) {
            return false;
        }
        // ... and the next booking after `start_time` must start no earlier than `end_time`
        let after = self.booked.range((Excluded(start_time), Unbounded)).next();
        if after.is_some_and(|(&next_start, _)| next_start < end_time) {
            return false;
        }
        self.booked.insert(start_time, end_time);
        true
    }
}
```
Only two neighbours can collide with a new interval: the booking that starts last at or before `start` (it must end by `start`) and the first one that starts after `start` (it must start no earlier than `end`). A `BTreeMap<start, end>` finds both in O(log n) with `range`. The judge's Rust template declares `book(&self, …)`; with interior mutability that would need a `RefCell`, but it also accepts `&mut self`.
</details>

### Exercise 5 — Time Based Key-Value Store (medium)

`TimeMap` ([LeetCode 981](https://leetcode.com/problems/time-based-key-value-store/), Medium): `set(key, value, timestamp)` (timestamps for one key only increase) and `get(key, timestamp)`, which returns the value set at the largest timestamp not after the one given, or `""`. The stub keeps `new`.

<details><summary>Solution</summary>

```rust
/// LeetCode 981 — Time Based Key-Value Store: per key, a list of (timestamp, value) in increasing time.
#[derive(Default)]
pub struct TimeMap {
    data: HashMap<String, Vec<(i32, String)>>,
}

impl TimeMap {
    pub fn new() -> Self {
        TimeMap::default()
    }

    pub fn set(&mut self, key: String, value: String, timestamp: i32) {
        self.data.entry(key).or_default().push((timestamp, value)); // timestamps only increase
    }

    pub fn get(&self, key: String, timestamp: i32) -> String {
        let Some(history) = self.data.get(&key) else {
            return String::new();
        };
        // the first entry with a LATER timestamp; the one before it is the latest at or before `timestamp`
        let idx = history.partition_point(|(t, _)| *t <= timestamp);
        if idx == 0 {
            String::new()
        } else {
            history[idx - 1].1.clone()
        }
    }
}
```
By key: a `HashMap`. Within a key: a `Vec` that is sorted by construction (timestamps only grow), searched with `partition_point(|(t, _)| *t <= timestamp)`, which returns the index of the first **later** entry; the answer is the one before it. A `BTreeMap` per key would also work but costs more for no gain.
</details>

### Exercise 6 — Group Anagrams (medium)

`Solution::group_anagrams(strs: Vec<String>) -> Vec<Vec<String>>` ([LeetCode 49](https://leetcode.com/problems/group-anagrams/), Medium): group the words that are anagrams of each other (lowercase letters only), in any order.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut groups: HashMap<[u8; 26], Vec<String>> = HashMap::new();
        for s in strs {
            let mut key = [0u8; 26];
            for b in s.bytes() {
                key[(b - b'a') as usize] += 1;
            }
            groups.entry(key).or_default().push(s);
        }
        groups.into_values().collect()
    }
}
```
The key must be identical for anagrams: sorting each word works (O(L log L)); counting letters into a `[u8; 26]` is O(L), and an array of `Hash + Eq` elements is itself a valid `HashMap` key. `entry(key).or_default().push(s)` groups in one pass.
</details>

## Recap

- Choose from the **operations**, not the story: list what you must do (lookup by key, take the smallest, nearest at or before, push and pop at an end) and match each to a structure.
- `Vec` for position, `HashMap`/`HashSet` for keys, `BTreeMap`/`BTreeSet` for order and neighbours, `BinaryHeap` (+ `Reverse`) for priority, `VecDeque` for queues, indices and arenas for linked structures and graphs.
- The cheat sheet maps every Python idiom of the first twelve lessons to its Rust form with cost; the lesson links say where to relearn it.
- When one structure is not enough, wrap two in one struct and update both together; use lazy deletion for heaps whose priorities change.
- Borrow errors in DSA code come in five shapes: mutating while iterating, reading a map then mutating it, moving out of a `Vec`, two `&mut` into one `Vec`, a borrowed field across a recursive `&mut self` call. The fixes: collect first, copy out, entry API, `mem::take`/`swap_remove`, `split_at_mut`/`get_disjoint_mut`, end the borrow earlier.
- Store indices rather than references inside structures; clone only on purpose.
- The judge has `std` only: crates such as `IndexMap` and `petgraph` are for your own programs.

## Go deeper

- [std docs — Module `std::collections`](https://doc.rust-lang.org/std/collections/index.html) — the official "when should you use which collection" guide, with a cost table for every operation.
- [The Rust Performance Book](https://nnethercote.github.io/perf-book/) — profiling, allocation, hashing and data-layout advice for the performance notes above.
- [std docs — `slice::get_disjoint_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.get_disjoint_mut) — several `&mut` into one slice, with the run-time checks.
- [The Rust Programming Language — Common Collections](https://doc.rust-lang.org/book/ch08-00-common-collections.html) — the introduction to `Vec`, `String` and `HashMap` ownership behaviour.
- [Python: choosing the right structure](../../01-python/04-data-structures/10_choosing_the_right_structure.ipynb) — the same decisions in Python, for comparison with the cheat sheet.
- [Rust compiler error index — E0502](https://doc.rust-lang.org/error_codes/E0502.html) — mutable and shared borrow together, the error behind most of section 4.
- LeetCode, practise in this order: [Longest Consecutive Sequence](https://leetcode.com/problems/longest-consecutive-sequence/) (Medium) · [Top K Frequent Elements](https://leetcode.com/problems/top-k-frequent-elements/) (Medium) · [Daily Temperatures](https://leetcode.com/problems/daily-temperatures/) (Medium) · [My Calendar I](https://leetcode.com/problems/my-calendar-i/) (Medium) · [Time Based Key-Value Store](https://leetcode.com/problems/time-based-key-value-store/) (Medium) · [Group Anagrams](https://leetcode.com/problems/group-anagrams/) (Medium) · [LRU Cache](https://leetcode.com/problems/lru-cache/) (Medium)

**Next:** the Rust track ends here; continue with the [Rust interview questions](../interview.md).
