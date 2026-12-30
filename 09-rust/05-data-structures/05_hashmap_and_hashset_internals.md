# HashMap and HashSet internals — SwissTable, SipHash, and how to build a faster hasher with std only

**09 · Rust › Data structures · Lesson 05** · ~75 min · Level: Core · Prerequisites: [Lesson 04 — Strings and bytes for DSA](04_strings_and_bytes_for_dsa.md), [Lesson 01 — Complexity and DSA in Rust](01_complexity_and_dsa_in_rust.md), [Lesson 10 — Collections](../01-basics/10_collections.md), [Lesson 02 — Traits](../02-intermediate/02_traits.md), [Python dict and set internals](../../01-python/04-data-structures/03_dict_and_set_internals.ipynb) · updated: 2026-11-22

> **Run the example:** `cargo run --release -p examples --bin d05_hashmap_and_hashset_internals` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises ds_hashmap_and_hashset` · solutions in `code/solutions/src/ds_hashmap_and_hashset.rs` (`cargo test -p solutions`)
> **Toolchain used for the outputs, timings and errors below:** `rustc 1.99.1 (2026-10-13)`, as of November 2026. Timings are machine-dependent.

## What you'll learn

- Describe how `HashMap` stores items (SwissTable: control bytes plus buckets), why it resizes, and what its load factor looks like in practice.
- Say what makes a type usable as a key (`Hash + Eq`, and the rule that equal keys hash equally) and use tuples, arrays and structs as keys.
- Explain why the default hasher is SipHash 1-3 with a random seed, and what that costs and buys.
- Write a small `Hasher` and plug it in with `BuildHasherDefault`, measure it against the default, and recognise when a fast hash is a bad hash.
- Use the **entry API** (`or_insert`, `or_insert_with`, `or_default`, `and_modify`) for counting, grouping and caching.
- Handle ordering: why iteration order is random, how to sort keys, and how to keep insertion order with a `Vec` plus a `HashMap`.

## Big picture

A hash table answers "have I seen this key, and what goes with it?" in O(1) on average. Instead of comparing the key against everything, it **computes a number from the key** (the hash), uses the number to jump to a slot, and compares only against the few keys that landed nearby. Almost every LeetCode "count", "group", "have we seen" or "two sum" problem is a hash table.

An everyday picture: a coat check. You hand over a coat and get a numbered ticket (the hash); to retrieve it, the attendant goes straight to the numbered hook instead of searching the room. Two coats may get tickets that point to the same hook region (a collision), so the attendant checks the label on the coat (the `Eq` check).

| | Python `dict` / `set` | Rust `HashMap` / `HashSet` |
|---|---|---|
| Lookup, insert, remove | O(1) average | O(1) average |
| Iteration order | **insertion order** (guaranteed since Python 3.7) | **arbitrary**, and may differ between runs |
| Hash of a key | `hash(obj)` (strings are randomized per process) | `Hash` trait fed to a `Hasher`; default SipHash 1-3, random seed |
| Equal keys | `__eq__` and `__hash__` must agree | `Eq` and `Hash` must agree (`k1 == k2` implies equal hashes) |
| Key must be | hashable (immutable in practice) | `Hash + Eq` (a compile-time check) |
| Missing key | `KeyError` / `.get()` returns `None` | `m[&k]` panics, `m.get(&k)` returns `Option` |

## 1. How the table is laid out

Since Rust 1.36 the standard library's `HashMap` has been built on the `hashbrown` crate, a port of Google's **SwissTable** design. The std docs describe it as "a hash map implemented with quadratic probing and SIMD lookup" and say the implementation "is a Rust port of Google's SwissTable". The relevant details for a DSA programmer, as of November 2026 (they are the design of the implementation, not promises of the API):

```text
one heap allocation, split into two parts

control bytes: one byte per bucket          buckets: the (key, value) slots
+----+----+----+----+----+----+----+----+   +-------+-------+-------+-------+
|0x4A|EMPT|0x13|0x4A|EMPT|DEL |0x7F|EMPT|   | (k,v) |       | (k,v) | (k,v) |
+----+----+----+----+----+----+----+----+   +-------+-------+-------+-------+
 slot 0  1    2    3    4    5    6    7     slot 0   1       2       3 ...

full slot:   high bit 0, low 7 bits = a "tag" taken from the key's hash
EMPTY / DELETED: special values with the high bit set
```

- The **bucket count is a power of two**, so "which slot?" is the hash masked to the low bits.
- A **lookup** hashes the key, picks a starting group of control bytes, and compares the key's 7-bit tag against a whole **group of control bytes at once** with SIMD instructions (as the docs say, "SIMD lookup"). Only slots whose tag matches are compared with the real key (`==`). A miss in the group means probing the next group (quadratic probing).
- A **removal** marks a slot empty or "deleted" (a tombstone), so probing sequences stay valid.
- The table keeps itself at most about **7/8 full**. When an insert would exceed that, it allocates a table with **twice the buckets** and moves every item (rehashing each key): O(n) for that insert, amortized O(1), just as with `Vec` growth.

The std docs do not state the load factor or growth policy, so we **measure** it. The example inserts 500 items and prints the capacity each time it changes:

```rust
let mut m: HashMap<u32, u32> = HashMap::new();
let mut caps = vec![(0usize, m.capacity())];
for i in 0..500u32 {
    m.insert(i, i);
    if m.capacity() != caps.last().unwrap().1 { caps.push((m.len(), m.capacity())); }
}
```

```text
== 1. capacity as the table grows ==
  (len when it grew, new capacity): [(0, 0), (1, 3), (4, 7), (8, 14), (15, 28), (29, 56), (57, 112), (113, 224), (225, 448), (449, 896)]
  after removing 490 items: len = 10, capacity = 896
  after shrink_to_fit:      len = 10, capacity = 14
```

**What just happened:** a new map has capacity 0 and no allocation (as documented). The first insert creates a table with room for **3** items (4 buckets: one is always kept free), then **7** (8 buckets), **14** (16 buckets), **28**, **56**, ... Each capacity is 7/8 of a power of two (`8 × 7/8 = 7`, `16 × 7/8 = 14`, `32 × 7/8 = 28`), and each growth doubles it. The line `(449, 896)` means the 449th insert triggered the last resize (to 1024 buckets). Removing 490 items did **not** shrink the table: capacity stayed 896. That matters because the docs say iterating a `HashMap` costs O(capacity), not O(len), "because it internally visits empty buckets too": a nearly empty but once-huge map is slow to loop over until you call `shrink_to_fit` (here back to 14).

## 2. What can be a key

A key type needs `Hash + Eq`. The std docs state the contract in one line: **`k1 == k2` implies `hash(k1) == hash(k2)`**, and violating it is a logic error (wrong results, never memory unsafety). Mutating a key so that its hash changes while it is in the map is also a logic error; the type system mostly prevents it because keys are not handed out mutably.

```rust
let mut visited: HashSet<(i32, i32)> = HashSet::new();       // tuple key
let mut by_point: HashMap<Point, &str> = HashMap::new();     // #[derive(PartialEq, Eq, Hash)] struct
let mut by_counts: HashMap<[u8; 3], &str> = HashMap::new();  // array key
let mut names: HashMap<String, i32> = HashMap::new();
names.get("ada");                                            // a String key, looked up with a &str
let mut by_vec: HashMap<Vec<i32>, i32> = HashMap::new();     // Vec key
```

```text
== 2. what can be a key ==
  tuple key (0, 0) present: true, (0, 1): false
  derive(Hash, Eq) struct key: Some("home")
  array key: Some("array key")
  String key looked up with a &str: Some(36)
  Vec<i32> key: Some(3)
```

**What just happened:** tuples, arrays, `Vec`s, `String`s and `#[derive(Hash, Eq)]` structs all work, as long as every part of the key is itself `Hash + Eq`. This is a big practical difference from Python, where lists are unhashable and you must convert to a tuple: a `Vec<i32>` is a perfectly good key here (hashing walks all its elements). Tuples `(row, col)` are the standard key for grids. `names.get("ada")` works because `String` can be *borrowed as* `str` and both hash the same way (the docs require `Hash` and `Eq` on the borrowed form to match), so you do not need to allocate a `String` just to look something up.

Two errors you will meet. Floats are not `Eq` (NaN is not equal to itself) and not `Hash`:

```rust
let mut m: HashMap<f64, &str> = HashMap::new();
m.insert(1.5, "x");
```

```text
error[E0599]: the method `insert` exists for struct `HashMap<f64, &str>`, but its trait bounds were not satisfied
 --> h1.rs:4:7
  |
4 |     m.insert(1.5, "x");
  |       ^^^^^^
  |
  = note: the following trait bounds were not satisfied:
          `f64: Eq`
          `f64: Hash`
```

**How to read it:** the `note:` names the missing traits. Fixes: key on `f64::to_bits(x)` (a `u64`) if bit-identical equality is what you mean, on an integer (scale and round), or on a wrapper type. A struct without the derives:

```rust
#[derive(Debug, PartialEq)]
struct Point { x: i32, y: i32 }
let mut s = HashSet::new();
s.insert(Point { x: 1, y: 2 });
```

```text
error[E0277]: the trait bound `Point: Eq` is not satisfied
    --> h2.rs:6:7
     |
   6 |     s.insert(Point { x: 1, y: 2 });
     |       ^^^^^^ -------------------- `Point` doesn't satisfy the trait bound
     |       |
     |       the trait `Eq` is not implemented for `Point`
     |
help: consider annotating `Point` with `#[derive(Eq)]`
     |
   3 + #[derive(Eq)]
   4 | struct Point { x: i32, y: i32 }
     |
```

(The compiler then repeats the error for `Hash`, with the same fix; a `note:` pointing into the standard library is cut.) **How to read it:** `insert` requires `T: Eq + Hash`; add `#[derive(PartialEq, Eq, Hash)]`. And the same borrow rule as for `Vec` ([lesson 02](02_vec_and_slices_internals.md)) applies to references into the table:

```rust
let first = m.get("a").unwrap();
m.insert("b", 2);          // may resize and move every item
println!("{first}");
```

```text
error[E0502]: cannot borrow `m` as mutable because it is also borrowed as immutable
 --> h3.rs:6:5
  |
5 |     let first = m.get("a").unwrap();
  |                 - immutable borrow occurs here
6 |     m.insert("b", 2);
  |     ^^^^^^^^^^^^^^^^ mutable borrow occurs here
7 |     println!("{first}");
  |                ----- immutable borrow later used here
```

**How to read it:** `insert` can trigger the resize of section 1, which moves all items to a new allocation; a reference into the old one would dangle. Copy the value out first.

## 3. The default hasher: SipHash 1-3 with a random seed

How does a key become a number? The `Hash` trait feeds the key's data into a `Hasher`, and a `BuildHasher` creates a fresh hasher for each operation. A `HashMap<K, V, S>` has a third type parameter `S` for the `BuildHasher`; the default is `RandomState`.

The std docs say: "The default hashing algorithm is currently SipHash 1-3, though this is subject to change at any point in the future", chosen to provide **resistance against HashDoS attacks**: if an attacker can pick your keys and your hash function is predictable, they can make every key collide and turn O(1) lookups into O(n). SipHash with a secret, randomly generated seed per map (`RandomState`) makes collisions unpredictable. The docs also say it is "very competitive for medium sized keys" but that "other hashing algorithms will outperform it for small keys such as integers as well as large keys such as long strings".

```text
== 3. hashing: random seeds, deterministic per hasher ==
  same key, two RandomStates give the same hash? false
  same key, same RandomState gives the same hash? true
  two DefaultHasher::new() agree (fixed keys)? true
```

**What just happened:** two `RandomState`s (two maps) hash the same key to different numbers because each has its own random seed; the same `RandomState` is consistent with itself, which is what a table needs. `DefaultHasher::new()` uses fixed keys, so it is repeatable, but a `HashMap` never uses it directly. The seed is also why **iteration order differs between runs**. A real demonstration: this five-key map, printed by three separate runs of the same program:

```text
["a", "d", "c", "e", "b"]
["e", "c", "b", "a", "d"]
["a", "b", "d", "c", "e"]
```

Python 3.7+ guarantees insertion order; Rust guarantees nothing. **Never print or compare a `HashMap`'s iteration order**: sort the keys, or use a `BTreeMap` ([lesson 06](06_btreemap_and_btreeset_sorted_containers.md)), or keep your own order (section 8).

## 4. A fast hasher with std only

Because the hasher is a type parameter, you can replace it. You need a type that implements `Hasher` and `Default`, and `BuildHasherDefault<H>` turns it into a `BuildHasher`. The docs describe `BuildHasherDefault` as creating a `BuildHasher` for any type that implements `Hasher` and `Default`. Below is a small multiply-and-rotate hasher in the style of the "Fx" hashes used inside compilers (written here for teaching; there is no crate involved):

```rust
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

#[derive(Default)]
struct FastHasher { hash: u64 }

const SEED: u64 = 0x517c_c1b7_2722_0a95;

impl FastHasher {
    fn add(&mut self, word: u64) {
        self.hash = (self.hash.rotate_left(5) ^ word).wrapping_mul(SEED);
    }
}

impl Hasher for FastHasher {
    fn write(&mut self, bytes: &[u8]) {                     // arbitrary data: 8 bytes at a time
        for chunk in bytes.chunks(8) {
            let mut buf = [0u8; 8];
            buf[..chunk.len()].copy_from_slice(chunk);
            self.add(u64::from_le_bytes(buf));
        }
    }
    fn write_u32(&mut self, n: u32)     { self.add(n as u64); }   // fast paths for integers
    fn write_u64(&mut self, n: u64)     { self.add(n); }
    fn write_usize(&mut self, n: usize) { self.add(n as u64); }
    fn finish(&self) -> u64 { self.hash }
}

type FastMap<K, V> = HashMap<K, V, BuildHasherDefault<FastHasher>>;
let mut m: FastMap<u64, u64> = FastMap::default();   // `new()` exists only for the default hasher
```

Only `write` and `finish` are required; the integer methods have default implementations that call `write` with the value's bytes, so overriding them is purely a speed-up. Now measure: a million inserts followed by a million lookups, release build.

```text
== 4. default SipHash vs a custom fast hasher (machine-dependent) ==
  1000000 inserts + lookups, sums agree: true
  std default (SipHash 1-3)   106.6 ms
  std + our FastHasher         40.8 ms
  rustc_hash::FxHashMap        38.0 ms
  indexmap::IndexMap          121.5 ms (SipHash, keeps insertion order)
```

**What just happened:** the first line checks that all four maps produced the same sum (the benchmark compared like with like). On this machine our hasher ran about 2.6 times faster than the default for `u64` keys, and the community `rustc_hash::FxHashMap` (section 4b) was about as fast; `IndexMap` keeps SipHash by default and pays a little extra for keeping insertion order. Hashing is a large part of the cost of a hash map when keys are small. Your numbers will differ; the conclusion that holds on any machine is that **for small integer keys a simple hasher beats SipHash**, and that is why competitive-programming Rust often swaps the hasher. Two warnings come with it.

**Warning 1: a bad spread ruins everything.** The hash table is only O(1) if hashes are spread out. A hasher that returns the same number for every key makes every lookup walk through all earlier keys:

```text
== 5. a hasher is only as good as its spread ==
  constant hash, 1000 keys:    0.49 ms  (doubling the keys ~ quadruples the time)
  constant hash, 2000 keys:    2.11 ms  (doubling the keys ~ quadruples the time)
  constant hash, 4000 keys:    9.31 ms  (doubling the keys ~ quadruples the time)
  keys spaced 4096 apart (200000): SipHash 5.2 ms | FastHasher 68.6 ms | FxHashMap 1.9 ms
```

**What just happened:** with a constant hash, doubling the number of keys made the inserts about four times slower: the O(n²) behaviour of "everything collides". The last line is subtler and more instructive: our multiply hasher is *fast on average* but its low bits depend only on the low bits of the key, and the table picks the slot from the low bits. Keys that are multiples of 4096 therefore pile up in a few slots, and the "fast" hasher became about **thirteen times slower** than SipHash on this input, while `rustc_hash::FxHashMap` (a real, tested hasher) stayed fast. Real fast-hash crates have mixing steps that avoid exactly this; that is why you should treat a home-made hasher as an optimisation to **measure on your own data**, never a free win.

**Warning 2: no HashDoS protection.** A predictable hasher means an adversary who controls the keys can force the worst case. The std docs say of `HashMap::with_hasher` that a manually set hasher "can expose a DoS attack vector". On LeetCode the inputs are fixed and nobody attacks you, so a fast hasher is fine there; in a service that hashes user-supplied keys, keep the default.

**4b. The crate version (compiled and run in the example).** The course workspace includes `rustc-hash` 2.1.3 (the hasher used inside the Rust compiler) in the `examples` crate only; the exercises stay std-only, like LeetCode's judge. Usage is the same as our own hasher, with ready-made aliases:

```rust
use rustc_hash::FxHashMap;
let mut m: FxHashMap<u64, u64> = FxHashMap::default();   // `new()` exists only for the default hasher
```

It is the "FxHashMap" line in the timings above. As with our hasher it gives up HashDoS resistance. As of November 2026 check the crate docs for the current type names and algorithm.

## 5. The entry API

`m.entry(key)` looks the key up **once** and returns an `Entry`, an `Occupied` or `Vacant` slot you can fill or modify. It replaces Python's `d.get(k, 0) + 1`, `defaultdict(list)` and `if k not in d: d[k] = ...` patterns with a single hash lookup.

```rust
*counts.entry(w).or_insert(0) += 1;                       // Counter
groups.entry(first_letter).or_default().push(w);          // defaultdict(list)
stock.entry("apple").and_modify(|n| *n += 5).or_insert(10);
let v = *cache.entry(7).or_insert_with(|| (1..=7u64).product());   // lazy computation
```

```text
== 6. the entry API ==
  word counts (sorted by count, then word): [("the", 3), ("and", 2), ("bat", 1), ("cat", 1), ("hat", 1)]
  grouped by first letter, 'a': ["apple", "ant", "avocado"], 'b': ["bee", "bat"]
  and_modify(+5).or_insert(10) twice: 15
  or_insert_with computes lazily: 7! = 5040
  Entry::Occupied holds 5040
  insert returns the old value: None then Some(1)
```

| Method | If the key is missing | If present | Python analogue |
|---|---|---|---|
| `or_insert(v)` | inserts `v` | keeps the old value | `d.setdefault(k, v)` |
| `or_insert_with(f)` | inserts `f()` (computed only now) | `f` is not called | `setdefault` with a lazy default |
| `or_default()` | inserts `Default::default()` (`0`, `""`, empty `Vec`) | keeps | `defaultdict(int / list)` |
| `and_modify(f).or_insert(v)` | inserts `v` | applies `f` to the value | `d[k] = d[k] + 1 if k in d else v` |
| `match entry { Occupied(e) .. Vacant(e) .. }` | `Vacant` | `Occupied` | explicit `if k in d` |

**What just happened:** `or_insert(0)` returns `&mut V`, so `*… += 1` increments in place: that single line is a word counter. The `pairs` line shows the pattern for output: the map's own order is arbitrary, so we sorted by count descending and then by word. `and_modify(+5).or_insert(10)` ran twice: the first call inserted 10, the second found it and added 5, giving 15. `or_insert_with` only runs its closure when the key is missing, which matters when the default is expensive. `insert` returns `Option<V>`: `None` the first time for `"pear"`, `Some(1)` when the second insert replaced it.

## 6. Sets

A `HashSet<T>` is a `HashMap<T, ()>`: same table, same costs, no values. `insert` returns a `bool` (`true` if the value was new), which makes "seen before?" a one-liner.

```text
== 7. sets ==
  union        [1, 2, 3, 4, 5]
  intersection [3, 4]
  difference   [1, 2]
  symmetric    [1, 2, 5]
  insert returns bool: true false
```

**What just happened:** with `a = {1, 2, 3, 4}` and `b = {3, 4, 5}`, `a.union(&b)`, `intersection`, `difference` and `symmetric_difference` produce lazy iterators, not new sets; we collected them into sorted vectors to print them in a fixed order. `seen.insert(9)` was `true` the first time and `false` the second: the building block of duplicate detection ([lesson 01](01_complexity_and_dsa_in_rust.md), `contains_duplicate`).

## 7. Counting, grouping, memoizing: the three patterns

Nearly every hash-table problem is one of three shapes. **Count** (`entry(k).or_insert(0) += 1`): top-k frequent, anagram check, majority element. **Group** (`entry(signature).or_default().push(x)`): group anagrams ([lesson 04](04_strings_and_bytes_for_dsa.md)), group by length. **Remember** (`HashSet` or `HashMap<state, result>`): has-seen, two sum, prefix sums (`HashMap<i64, count>` in exercise 3), memoization of a recursive function. A fourth shape you meet later is *index of last occurrence*, as in the sliding window of lesson 04.

## 8. Order: sort the keys or keep an insertion index

Because iteration order is arbitrary, you have three honest options:

1. **Sort for output**: `let mut keys: Vec<_> = m.keys().collect(); keys.sort();` (what the example does).
2. **Use a sorted map**: `BTreeMap` ([lesson 06](06_btreemap_and_btreeset_sorted_containers.md)) iterates in key order and supports range queries, at O(log n) per operation.
3. **Keep insertion order** like a Python `dict`: store the entries in a `Vec` and keep a `HashMap` from key to position in that `Vec`. Updating a key replaces its value in place, so the position never moves. This is the idea behind the `indexmap` crate (shown after the code), and the example builds the minimal version:

```rust
struct InsertionMap<K, V> { index: HashMap<K, usize>, entries: Vec<(K, V)> }

fn insert(&mut self, key: K, value: V) -> Option<V> {
    match self.index.get(&key) {
        Some(&i) => Some(std::mem::replace(&mut self.entries[i].1, value)),  // keep position
        None => {
            self.index.insert(key.clone(), self.entries.len());
            self.entries.push((key, value));
            None
        }
    }
}
```

```text
== 8. order: sort keys, or keep an insertion index ==
  InsertionMap iter: [("zebra", 1), ("apple", 4), ("mango", 3)]
  InsertionMap get(apple) = Some(4)
  HashMap keys, sorted: ["and", "bat", "cat", "hat", "the"]
```

**What just happened:** the keys were inserted as zebra, apple, mango, apple, and the iteration shows that order with the updated `apple` value 4 still in the second position. This simple version has no `remove`; deleting from the middle of the `Vec` would shift positions, which is why real implementations either use `swap_remove` (changing the order) or mark tombstones.

The `indexmap` crate (version 2.14.2 in the course's `examples` crate) does this properly and stores the entries only once. This is real compiled output from the example:

```rust
use indexmap::IndexMap;
let mut ix: IndexMap<&str, i32> = IndexMap::new();
for (k, v) in [("zebra", 1), ("apple", 2), ("mango", 3), ("apple", 4)] { ix.insert(k, v); }
ix.get_index(1);            // by position: Some(("apple", 4))
ix.shift_remove("zebra");   // removes and keeps the order of the rest (O(n))
```

```text
  indexmap::IndexMap iter: [("zebra", 1), ("apple", 4), ("mango", 3)]
  IndexMap get_index(1) = Some(("apple", 4))
  shift_remove("zebra") = Some(1), keys now ["apple", "mango"]
```

**What just happened:** `IndexMap` behaves like Python's `dict`: insertion order, updates keep position, and it adds position-based access (`get_index`). `shift_remove` keeps the order but is O(n); `swap_remove` is O(1) but moves the last entry into the hole. On LeetCode you cannot use the crate, so the `Vec` plus `HashMap` version (exercise 6) is what you write there.

## From Python

```python
from collections import Counter, defaultdict

counts = Counter("mississippi")
counts.most_common(2)                    # [('i', 4), ('s', 4)]

groups = defaultdict(list)
for w in words:
    groups[len(w)].append(w)

seen = set()
for x in xs:
    if x in seen:
        break
    seen.add(x)

d = {"zebra": 1, "apple": 2}             # iterates zebra, apple
```

```rust
let mut counts: HashMap<char, usize> = HashMap::new();
for c in "mississippi".chars() { *counts.entry(c).or_insert(0) += 1; }
let mut top: Vec<_> = counts.into_iter().collect();
top.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));      // most_common
top.truncate(2);

let mut groups: HashMap<usize, Vec<&str>> = HashMap::new();
for w in &words { groups.entry(w.len()).or_default().push(w); }

let mut seen = HashSet::new();
for x in xs { if !seen.insert(x) { break; } }

// insertion order needs a Vec + HashMap (or the indexmap crate)
```

| Python | Rust | The shift |
|---|---|---|
| `Counter(s)` | `HashMap<char, usize>` + `entry` (or `[usize; 26]`) | no built-in counter type; `most_common` is a sort |
| `defaultdict(list)` | `entry(k).or_default()` | the default is requested at each use, not stored in the map |
| `d[k]` raises `KeyError` | `m[&k]` panics, `m.get(&k)` is an `Option` | missing keys are visible in the type |
| `k in d` | `m.contains_key(&k)` / `s.contains(&k)` | pass a reference |
| `for k in d:` in insertion order | arbitrary order | sort keys, or keep your own order |
| lists cannot be keys | `Vec<T>`, tuples and arrays can | `Hash` is derived structurally |
| `hash()` is built in, randomized for `str` | `Hash` + `Hasher` + `BuildHasher` are separate, swappable parts | you can replace the hasher (carefully) |
| load factor about 2/3, compact dict + index | SwissTable, at most about 7/8, SIMD probe | different design, same average O(1) |

The mental-model shift: in Python the dict is one fixed machine with insertion order as a feature; in Rust the *hash function* is a replaceable part, the *order* is deliberately unspecified, and the key requirements are checked by the compiler.

## Visualize it

One lookup, step by step (the map from section 1, looking up key `k`):

```mermaid
flowchart TD
    A["hash(k) with SipHash and the map's random seed"] --> B["h1: low bits choose the starting group"]
    A --> C["h2: top 7 bits become the tag"]
    B --> D["compare tag with a whole group of control bytes (SIMD)"]
    C --> D
    D --> E{"any tag matches?"}
    E -->|"yes"| F["compare keys with =="]
    F -->|"equal"| G["found: return the value"]
    F -->|"not equal"| H["try the next matching tag"]
    E -->|"no, and the group has an EMPTY slot"| I["key is absent"]
    E -->|"no, group full"| J["probe the next group"]
    H --> E
    J --> D
```

**Reading the diagram:** the expensive operations are the hash and the final key comparison, and the tag lets the table skip almost all key comparisons (a wrong slot passes the 7-bit tag test about 1 time in 128). The probing loop is short as long as the hash is well spread; a constant hash turns the "probe the next group" loop into a scan of the whole table, which is the quadratic slowdown measured in section 4.

## Common mistakes

- **Relying on iteration order.** It is arbitrary and changes between runs. Sort the keys, or use a `BTreeMap` or an insertion index.
- **Float keys.** `f64` is not `Eq` or `Hash` (E0599). Key on `to_bits()`, an integer, or a wrapper.
- **Forgetting the derives on a struct key.** E0277 `Point: Eq`/`Hash`. Add `#[derive(PartialEq, Eq, Hash)]`.
- **Indexing with `m[&k]` for a key that may be missing.** It panics. Use `get`, `entry`, or `contains_key`.
- **Holding a reference into the map across an `insert`.** E0502: the insert can resize and move everything. Clone or copy the value first.
- **Doing `if !m.contains_key(&k) { m.insert(k, v) }` or `get` then `insert`.** Two or three lookups, plus clone noise. Use `entry`.
- **Iterating a once-large, now small map.** Iteration is O(capacity). Call `shrink_to_fit` or rebuild the map.
- **Swapping in a custom hasher without measuring.** A home-made hasher can be many times slower on structured keys (section 4), and it removes HashDoS protection. Measure on your data.
- **`HashMap::new()` with a custom hasher.** `new()` exists only for the default hasher; use `HashMap::default()` or `with_hasher`.
- **Assuming equal values hash equally across different maps.** Each default map has its own random seed. Never store or compare raw hashes between maps or runs.
- **A manual `Hash` that disagrees with `Eq`.** Equal keys must hash equally, otherwise lookups fail randomly. Derive both together.

## Interview corner

**Q1. How does Rust's `HashMap` work internally, and what is its time complexity?**

<details><summary>Answer</summary>

It is an open-addressing hash table (the standard library's implementation is the `hashbrown` crate, a port of Google's SwissTable). Items live in a flat array of buckets next to an array of one-byte control tags. A lookup hashes the key, scans a group of tags in parallel with SIMD, compares the real key only on a tag match, and probes onward on a miss. Lookup, insert and remove are O(1) on average. The table resizes (doubling, rehashing everything) when it passes its maximum load, so a single insert can cost O(n) but the amortized cost is O(1). Worst case with adversarial or constant hashes is O(n).
</details>

**Q2. Why is the default hasher SipHash and not something faster?**

<details><summary>Answer</summary>

To resist HashDoS: with a keyed, randomly seeded hash an attacker cannot predict which keys collide, so they cannot force the quadratic worst case by choosing keys. The cost is speed on small keys such as integers. You can swap the hasher through the map's `BuildHasher` type parameter (for trusted data only), for example with `BuildHasherDefault<MyHasher>`.
</details>

**Q3. What traits must a key implement, and what is the contract between them?**

<details><summary>Answer</summary>

`Hash` and `Eq`. If `k1 == k2` then `hash(k1) == hash(k2)`. Violating it is a logic error: lookups can miss, but memory safety is unaffected. A key must also not change in a way that alters its hash or equality while it is in the map (possible only through interior mutability or unsafe code). `f64` fails both traits because NaN is not equal to itself.
</details>

**Q4. Why can a `Vec<i32>` be a `HashMap` key in Rust but a Python `list` cannot?**

<details><summary>Answer</summary>

Python forbids mutable containers as keys because mutation would change the hash while the key sits in the table. In Rust the map **owns** its keys and never hands out a `&mut` to them, so the hash cannot change under it; `Vec<T>` implements `Hash` structurally (all elements) when `T: Hash`. Looking up still works with a borrowed form (`&[i32]` for a `Vec<i32>` key).
</details>

**Q5. What is the entry API for?**

<details><summary>Answer</summary>

To do "look up, then insert or modify" with one hash computation and one probe. `entry(k)` returns an `Occupied` or `Vacant` handle. `or_insert`, `or_insert_with`, `or_default` and `and_modify` cover counting (`*m.entry(k).or_insert(0) += 1`), grouping (`entry(k).or_default().push(x)`), and lazy caching. It also satisfies the borrow checker where a `get` followed by an `insert` would not.
</details>

**Q6. Rust's `HashMap` iterates in random order. How do you get an ordered result?**

<details><summary>Answer</summary>

Sort the keys (or the collected pairs) before using them; or use a `BTreeMap`/`BTreeSet`, which iterate in key order at O(log n) per operation; or keep insertion order yourself with a `Vec` of entries plus a `HashMap` from key to index (what the `indexmap` crate provides). Tests that compare map output must sort first.
</details>

**Q7. A hash map with a million entries is emptied except for ten items. What is slow afterwards?**

<details><summary>Answer</summary>

Iteration. The std docs note that iterating costs O(capacity), because empty buckets are visited too, and removal does not shrink the table. Lookups stay fast. Call `shrink_to_fit()` or build a new map from the survivors.
</details>

## Exercises

Open `09-rust/code/exercises/src/ds_hashmap_and_hashset.rs`, replace each `todo!()`, then run `cargo test -p exercises ds_hashmap_and_hashset` (from `09-rust/code`) until all six tests pass. Reference solutions: `09-rust/code/solutions/src/ds_hashmap_and_hashset.rs`. Tests sort results where order is unspecified.

### Exercise 1 — Intersection of Two Arrays II (easy)

`Solution::intersect(nums1: Vec<i32>, nums2: Vec<i32>) -> Vec<i32>` ([LeetCode 350](https://leetcode.com/problems/intersection-of-two-arrays-ii/), Easy): every value as many times as it appears in **both** vectors, in any order. Count `nums1` with the entry API, then spend one count per match while walking `nums2`.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn intersect(nums1: Vec<i32>, nums2: Vec<i32>) -> Vec<i32> {
        let mut counts: HashMap<i32, usize> = HashMap::new();
        for n in nums1 {
            *counts.entry(n).or_insert(0) += 1;
        }
        let mut out = Vec::new();
        for n in nums2 {
            if let Some(c) = counts.get_mut(&n).filter(|c| **c > 0) {
                *c -= 1;
                out.push(n);
            }
        }
        out
    }
}
```
`get_mut(..).filter(..)` returns the counter only while it is positive, so each occurrence in `nums1` can be matched at most once. O(n + m) time, O(n) space.
</details>

### Exercise 2 — Longest Consecutive Sequence (medium)

`Solution::longest_consecutive(nums: Vec<i32>) -> i32` ([LeetCode 128](https://leetcode.com/problems/longest-consecutive-sequence/), Medium): the length of the longest run of consecutive integers (`[100, 4, 200, 1, 3, 2]` has `1, 2, 3, 4`). O(n) required: no sorting. Put everything in a `HashSet`; only start counting at a number whose predecessor is absent.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        let set: HashSet<i32> = nums.into_iter().collect();
        let mut best = 0;
        for &n in &set {
            // Only start counting at the beginning of a run.
            if n.checked_sub(1).is_none_or(|p| !set.contains(&p)) {
                let mut len = 1;
                let mut cur = n;
                while let Some(next) = cur.checked_add(1) {
                    if set.contains(&next) {
                        cur = next;
                        len += 1;
                    } else {
                        break;
                    }
                }
                best = best.max(len);
            }
        }
        best
    }
}
```
Each run is walked once, from its first element, so the inner loop does O(n) work in total. `checked_sub` and `checked_add` guard `i32::MIN` and `i32::MAX` (the tests use both edges). `Option::is_none_or` is stable since Rust 1.82; if the judge's compiler is older, write `match` instead.
</details>

### Exercise 3 — Subarray Sum Equals K (medium)

`Solution::subarray_sum(nums: Vec<i32>, k: i32) -> i32` ([LeetCode 560](https://leetcode.com/problems/subarray-sum-equals-k/), Medium): the number of contiguous subarrays whose sum is `k` (values may be negative, so a sliding window does not work). Idea: if the prefix sum now is `p` and an earlier prefix was `p - k`, the stretch between them sums to `k`. Count prefixes in a `HashMap`, and use `i64` for the sums.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn subarray_sum(nums: Vec<i32>, k: i32) -> i32 {
        let mut seen: HashMap<i64, i32> = HashMap::new();
        seen.insert(0, 1); // the empty prefix
        let (mut prefix, mut count) = (0i64, 0);
        for n in nums {
            prefix += n as i64;
            if let Some(&c) = seen.get(&(prefix - k as i64)) {
                count += c;
            }
            *seen.entry(prefix).or_insert(0) += 1;
        }
        count
    }
}
```
Seed the map with `0 -> 1` (the empty prefix) so subarrays starting at index 0 are counted. Look up `prefix - k` **before** inserting the current prefix, or a `k` of 0 would count the empty subarray. The wider `i64` prefix means `[i32::MAX, 1, -1]` does not overflow.
</details>

### Exercise 4 — Top K Frequent Elements (medium)

`Solution::top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32>` ([LeetCode 347](https://leetcode.com/problems/top-k-frequent-elements/), Medium): the `k` most frequent values, in any order. Count with a `HashMap`, then sort the `(value, count)` pairs by count (a `BinaryHeap` version comes in the heaps lesson).

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let mut counts: HashMap<i32, usize> = HashMap::new();
        for n in nums {
            *counts.entry(n).or_insert(0) += 1;
        }
        let mut pairs: Vec<(i32, usize)> = counts.into_iter().collect();
        pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        pairs.into_iter().take(k as usize).map(|(n, _)| n).collect()
    }
}
```
`into_iter()` consumes the map into pairs, which a `Vec` can sort. Ties are broken by value only to make the result deterministic. O(n log n) time; the heap version is O(n log k).
</details>

### Exercise 5 — Write a `Hasher` (medium)

Implement FNV-1a, a classic 64-bit hash, as a `Hasher`: `struct Fnv1a(u64)` already starts at the offset basis `0xcbf29ce484222325` (its `Default` is given). In `write`, for each byte: xor it into the state, then multiply (wrapping) by the prime `0x100000001b3`. `finish` returns the state. The tests check published test vectors and then use `FnvMap`, a `HashMap` built with `BuildHasherDefault<Fnv1a>`.

<details><summary>Solution</summary>

```rust
impl Solution {
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 ^= b as u64;
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    fn finish(&self) -> u64 {
        self.0
    }
}
```
Written as methods of `impl Hasher for Fnv1a`; `wrapping_mul` is essential, because the multiplication is meant to overflow. Because `write` mixes in each byte in order, writing `"foo"` and then `"bar"` equals writing `"foobar"` at once, which the test checks (the `Hash` implementations of strings and integers call `write` in pieces, so a hasher must be consistent about that).
</details>

### Exercise 6 — An insertion-ordered map (hard)

Complete `InsertionOrderMap<K, V>`: `new`, `insert` (returns the old value; an update keeps the key's original position), `get`, `len`, `is_empty` and `keys` (in insertion order). Use the `Vec` of entries plus a `HashMap<K, usize>` index from section 8. Removal is out of scope.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        match self.index.get(&key) {
            Some(&i) => Some(std::mem::replace(&mut self.entries[i].1, value)),
            None => {
                self.index.insert(key.clone(), self.entries.len());
                self.entries.push((key, value));
                None
            }
        }
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        self.index.get(key).map(|&i| &self.entries[i].1)
    }

    pub fn keys(&self) -> Vec<&K> {
        self.entries.iter().map(|(k, _)| k).collect()
    }
}
```
(`new`, `len` and `is_empty` are one-liners: an empty index and `Vec`, and `entries.len()` / `entries.is_empty()`.) `std::mem::replace` swaps the new value in and returns the old one without cloning. `key.clone()` is needed because the key is stored twice (in the index and in the entries); that is the price of this design, and the `indexmap` crate avoids it by storing the entries once.
</details>

## Recap

- `HashMap`/`HashSet` are O(1) on average: a SwissTable of control bytes and buckets, probed with SIMD, kept at most about 7/8 full and doubled (with a rehash) when full; iteration is O(capacity).
- Keys need `Hash + Eq` with `k1 == k2` implying equal hashes; tuples, arrays, `Vec`s, `String`s and derived structs work, `f64` does not.
- The default hasher is SipHash 1-3 with a random seed: HashDoS-resistant, slower on small keys, and the reason iteration order varies per run.
- A custom `Hasher` plus `BuildHasherDefault` is easy with std alone and can be 2x or more faster for integer keys, but a poorly mixed hash can be far slower; measure, and keep SipHash for untrusted keys.
- The entry API does the lookup once: `or_insert`, `or_insert_with`, `or_default`, `and_modify`; `HashSet::insert` returns whether the value was new.
- Never depend on iteration order: sort, use a `BTreeMap`, or keep an insertion index (`indexmap` is the crate version).
- Do not hold references into a map across an insert (E0502): the table may resize and move.

## Go deeper

- [std docs — HashMap](https://doc.rust-lang.org/std/collections/struct.HashMap.html) — the implementation notes (SwissTable, SipHash 1-3), the `Hash`/`Eq` contract, capacity and the O(capacity) iteration note quoted in this lesson.
- [std docs — BuildHasherDefault](https://doc.rust-lang.org/std/hash/struct.BuildHasherDefault.html) — how to plug a custom `Hasher` into a `HashMap`.
- [std docs — std::hash (Hasher)](https://doc.rust-lang.org/std/hash/trait.Hasher.html) — `write`, `finish` and the provided integer methods.
- [indexmap on docs.rs](https://docs.rs/indexmap/) — the insertion-ordered map used above, with its full API.
- [rustc-hash on docs.rs](https://docs.rs/rustc-hash/) — the `FxHashMap` and `FxHashSet` aliases and their caveats.
- [hashbrown on GitHub](https://github.com/rust-lang/hashbrown) — the crate behind std's `HashMap`: SwissTable port, SIMD, and its own default hasher notes.
- [Abseil — Swiss Tables design notes](https://abseil.io/about/design/swisstables) — the original design (control bytes, groups, probing) the Rust version is ported from.
- [Wikipedia — SipHash](https://en.wikipedia.org/wiki/SipHash) — what SipHash is and why keyed hashing defends against hash-flooding attacks.
- LeetCode, practise in this order: [Intersection of Two Arrays II](https://leetcode.com/problems/intersection-of-two-arrays-ii/) (Easy) · [Isomorphic Strings](https://leetcode.com/problems/isomorphic-strings/) (Easy) · [Top K Frequent Elements](https://leetcode.com/problems/top-k-frequent-elements/) (Medium) · [Longest Consecutive Sequence](https://leetcode.com/problems/longest-consecutive-sequence/) (Medium) · [Subarray Sum Equals K](https://leetcode.com/problems/subarray-sum-equals-k/) (Medium).

**Next:** [lesson 06 — BTreeMap and BTreeSet](06_btreemap_and_btreeset_sorted_containers.md).
