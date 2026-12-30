# Advanced structures for DSA — bits, prefix sums, Fenwick and segment trees, DP tables

**09 · Rust › Data structures · Lesson 12** · ~75 min · Level: Stretch · Prerequisites: [Lesson 11 — Graphs, union-find and arenas](11_graphs_union_find_and_arenas.md), [Lesson 05 — HashMap and HashSet internals](05_hashmap_and_hashset_internals.md), [Lesson 02 — Vec and slices internals](02_vec_and_slices_internals.md), [Lesson 01 — Complexity and DSA in Rust](01_complexity_and_dsa_in_rust.md) · updated: 2026-11-26

> **Run the example:** `cargo run -p examples --bin d12_advanced_structures_for_dsa` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises ds_advanced` · solutions in `code/solutions/src/ds_advanced.rs` (`cargo test -p solutions`)
> **Toolchain used for the outputs and errors below:** `rustc 1.99.1 (2026-10-13)`, as of November 2026.

## What you'll learn

- Use Rust's integer bit methods (`count_ones`, `trailing_zeros`, `leading_zeros`, `is_power_of_two`) and the mask idioms for set, clear, toggle and test.
- Enumerate all subsets and all submasks of a mask, and store a set of small integers in a `Vec<u64>` bitset.
- Answer range-sum questions with 1-D and 2-D prefix sums, and apply many range additions with a difference array.
- Implement a Fenwick tree and a segment tree (point update, range query) and say when each is the right tool; describe lazy propagation.
- Choose between a `Vec` table and a `HashMap` memo for dynamic programming.

## Big picture

The earlier lessons covered the structures LeetCode asks for by name. This lesson collects the **techniques that turn an O(n) query into O(1) or O(log n)**: precomputed prefix sums answer "sum of a range" instantly if the data never changes; a Fenwick or segment tree keeps that promise while the data **does** change; bit tricks make small sets and flags free; DP tables remember answers so a recursion does not repeat work. They are the second half of most "hard" interview solutions, and the reason this lesson is labelled Stretch: you can solve many problems without it, but it separates a slow solution from a fast one.

| Technique | Build | Query | Update | Use when |
|---|---|---|---|---|
| prefix sums (1-D, 2-D) | O(n) | O(1) | rebuild, O(n) | many range-sum queries, data fixed |
| difference array | O(n) | one pass at the end | O(1) per range add | many range additions, read once |
| Fenwick tree (BIT) | O(n log n) (or O(n)) | O(log n) prefix sum | O(log n) point add | sums (or any invertible op) with updates |
| segment tree | O(n) | O(log n) range | O(log n) point set | any associative op (sum, min, max, gcd) with updates |
| sparse table (described) | O(n log n) | O(1) for min/max | none | static data, idempotent ops |
| bitset in `Vec<u64>` | O(n / 64) | O(1) | O(1) | sets of small integers; set operations 64 elements at a time |
| DP table (`Vec`) | O(states) | O(1) | n/a | states are small dense integers |
| memo (`HashMap`) | on demand | O(1) | n/a | sparse or awkward states |

## From Python

```python
x = 0b10110100
x.bit_count()              # 4 (Python 3.10+); older: bin(x).count("1")
x & -x                     # lowest set bit: works because Python ints are infinite two's complement
from itertools import accumulate
prefix = [0, *accumulate(a)]
total = prefix[j] - prefix[i]
from functools import lru_cache
@lru_cache(None)
def fib(n): return n if n < 2 else fib(n - 1) + fib(n - 2)
```

| Python | Rust |
|---|---|
| `x.bit_count()` | `x.count_ones()` |
| `x.bit_length()` | `32 - x.leading_zeros()` (for `u32`) |
| `x & -x` | `x & x.wrapping_neg()` (**`-x` does not compile on unsigned types**) |
| `1 << 100` (an int of any size) | `1u128 << 100` at most; `1u32 << 32` is a compile error or a panic |
| `itertools.accumulate(a)` | a `for` loop into a `Vec`, or `iter().scan(...)` |
| `@lru_cache` | an explicit `HashMap` memo, or better a `Vec` table |
| `numpy.cumsum` | a loop; there is no built-in prefix-sum method |
| a set of ints | `HashSet<u32>`, or a bitset when the range is small |

The mental-model shifts:

1. **Integers have a width.** Python's `int` never overflows or loses bits; Rust's `u32`, `u64`, `i64` have fixed sizes. Pick the width on purpose: a prefix sum of `i32` values needs `i64`, a mask of 40 items needs `u64`.
2. **Overflow is loud in debug.** Shifting by the width or more, or `-x` on a `usize`, is a compile error or a panic; the methods `checked_*`, `wrapping_*` and `overflowing_*` say exactly what you mean.
3. **Tables are `Vec`s.** `lru_cache` is convenient, but the fastest DP in Rust is a plain `Vec` filled in a loop; recursion with a `HashMap` is the fallback for sparse states.

## 1. Bit tricks

An unsigned integer is a row of bits. The standard library gives the common operations as methods, and a handful of mask idioms cover the rest:

| Task | Code (for an unsigned `x`, bit index `i`) |
|---|---|
| number of set bits | `x.count_ones()` |
| position of the lowest / highest set bit | `x.trailing_zeros()` / `BITS - 1 - x.leading_zeros()` |
| is bit `i` set? | `x >> i & 1 == 1` |
| set / clear / toggle bit `i` | `x \| 1 << i` / `x & !(1 << i)` / `x ^ 1 << i` |
| clear the lowest set bit | `x & (x - 1)` (check `x != 0` first on unsigned) |
| keep only the lowest set bit | `x & x.wrapping_neg()` |
| power of two? | `x.is_power_of_two()` |
| XOR of a list (pairs cancel) | `fold(0, \|a, b\| a ^ b)` |

```rust
let x: u32 = 0b1011_0100;
println!("count_ones {}, leading_zeros {}, trailing_zeros {}", x.count_ones(), x.leading_zeros(), x.trailing_zeros());
println!("x & (x - 1) clears the lowest set bit:  {:#010b}", x & (x - 1));
println!("x & x.wrapping_neg() keeps only it:     {:#010b}", x & x.wrapping_neg());
let (set, clear, toggle) = (x | 1 << 1, x & !(1 << 2), x ^ 1 << 7);
println!("checked_shl(32) on u32 = {:?}", 1u32.checked_shl(32));
println!("-8i32 >> 1 = {}, (-8i32 as u32) >> 1 = {}", -8i32 >> 1, (-8i32 as u32) >> 1);
```

```text
== 1. bit tricks ==
  x = 0b10110100 = 180
  count_ones 4, leading_zeros 24, trailing_zeros 2
  x & (x - 1) clears the lowest set bit:  0b10110000
  x & x.wrapping_neg() keeps only it:     0b00000100
  is_power_of_two: 64 -> true, 96 -> false, 0 -> false
  set bit 1: 0b10110110   clear bit 2: 0b10110000   toggle bit 7: 0b00110100
  test bit 4: 1, test bit 3: 0
  checked_shl(32) on u32 = None, checked_shl(31) = Some(2147483648)
  -8i32 >> 1 = -4, (-8i32 as u32) >> 1 = 2147483644
  XOR of [4, 1, 2, 1, 2] = 4 (pairs cancel: Single Number)
```

**What just happened:** 180 is `10110100`: four set bits, 24 leading zeros in a 32-bit word (the number is 8 bits wide) and 2 trailing zeros (the lowest set bit is bit 2). `x & (x - 1)` erased that lowest bit (`…0100` became `…0000`); `x & -x`, written `x.wrapping_neg()` for an unsigned type, isolated it. Setting, clearing and toggling use `|`, `& !` and `^` with a one-bit mask `1 << i`. `is_power_of_two` is `true` only for exactly one set bit (so `false` for 0). Shifting a `u32` left by 32 gives `None` with `checked_shl` (a plain `<<` would panic). The last two lines show the difference between **arithmetic** and **logical** right shift: on a signed type `>>` copies the sign bit (`-8 >> 1` is `-4`), on an unsigned type it inserts zeros. The XOR line is LeetCode 136: equal numbers cancel, so the one that appears once remains.

Three errors you will meet. Negating an unsigned number does not compile:

```rust
let k: usize = 12;
let lowbit = k & -k;
```

```text
error[E0600]: cannot apply unary operator `-` to type `usize`
 --> src/main.rs:3:22
  |
3 |     let lowbit = k & -k;
  |                      ^^ cannot apply unary operator `-`
  |
  = note: unsigned values cannot be negated
```

Use `k & k.wrapping_neg()`: the two's-complement negation, which is what Python's infinite integers do for free. (Rust 1.99 also has `isolate_lowest_one()`, and clippy suggests it; the `wrapping_neg` form works on every Rust version a judge might run.) A shift by the type's width is caught at compile time when the amount is a constant:

```rust
let all = 1u32 << 32;
```

```text
error: this arithmetic operation will overflow
 --> src/main.rs:2:15
  |
2 |     let all = 1u32 << 32;
  |               ^^^^^^^^^^ attempt to shift left by `32_i32`, which would overflow
  |
  = note: `#[deny(arithmetic_overflow)]` on by default
```

When the amount is only known at run time, the same shift **panics** in a debug build: `attempt to shift left with overflow`. In a release build the shift amount is masked (`1u32 << 32` would yield `1`), a silent wrong answer: use `checked_shl`, or `1u64 << n` with the right width. Third, operator precedence: in Rust, as in Python and unlike C, `&`, `|` and `^` bind **tighter** than `==`, so `x >> i & 1 == 1` means `((x >> i) & 1) == 1`. It is still worth parenthesising when the line is not obvious.

## 2. Subsets and submasks

A set of `n` items (n up to about 20 to 25) can be stored as an `n`-bit integer: bit `i` set means "item `i` is in". Counting from `0` to `2^n - 1` then visits every subset exactly once, which is the shortest possible subset enumeration (LeetCode 78, exercise 1).

```rust
let items = ['a', 'b', 'c'];
for mask in 0..1u32 << items.len() {
    let subset: String = (0..items.len()).filter(|&i| mask >> i & 1 == 1).map(|i| items[i]).collect();
    println!("mask {mask:03b} -> {{{subset}}}");
}
// all submasks of `full`, from `full` down to 0
let full = 0b1011u32;
let mut sub = full;
loop {
    println!("{sub:04b}");
    if sub == 0 { break; }
    sub = (sub - 1) & full;        // the next smaller submask: subtract one, then drop bits outside `full`
}
```

```text
== 2. subsets with masks ==
  mask 000 -> {}
  mask 001 -> {a}
  mask 010 -> {b}
  mask 011 -> {ab}
  mask 100 -> {c}
  mask 101 -> {ac}
  mask 110 -> {bc}
  mask 111 -> {abc}
  submasks of 1011: ["1011", "1010", "1001", "1000", "0011", "0010", "0001", "0000"]
```

**What just happened:** the eight masks `000` to `111` are the eight subsets of `{a, b, c}`, where the lowest bit is `a`. The submask loop visited the 8 submasks of `1011` (three set bits give 2³): `sub - 1` flips the lowest set bit and everything below it, `& full` throws away the bits that are not in `full`, and the sequence ends at 0. Enumerating all submasks of all masks costs 3ⁿ in total, the basis of subset-DP problems. The range `0..1u32 << n` is `u32` because `n` is at most about 25; for 40 items use `u64`.

## 3. Bitsets in `Vec<u64>`

When the universe is `0..N` and `N` is large, `Vec<bool>` spends a **byte** per element and a `HashSet<usize>` far more. A **bitset** spends one bit: element `i` is bit `i % 64` of word `i / 64`. As a bonus, a union or intersection of two sets processes 64 elements per CPU instruction.

```rust
struct Bitset { words: Vec<u64>, bits: usize }

impl Bitset {
    fn new(bits: usize) -> Self { Bitset { words: vec![0; bits.div_ceil(64)], bits } }
    fn set(&mut self, i: usize)   { self.words[i / 64] |= 1 << (i % 64); }
    fn clear(&mut self, i: usize) { self.words[i / 64] &= !(1 << (i % 64)); }
    fn get(&self, i: usize) -> bool { self.words[i / 64] >> (i % 64) & 1 == 1 }
    fn count(&self) -> u32 { self.words.iter().map(|w| w.count_ones()).sum() }
    fn union_with(&mut self, other: &Bitset) {
        for (a, b) in self.words.iter_mut().zip(&other.words) { *a |= b; }
    }
}
```

The example uses it as the "composite" marks of a **sieve of Eratosthenes** (cross out multiples of every prime up to the square root of the limit):

```text
== 3. a bitset: sieve of Eratosthenes ==
  25 primes up to 100: [2, 3, 5, 7, 11, 13, 17, 19, 23, 29]...
  101 bits stored in 2 words (16 bytes); composites counted by popcount: 74
  multiples of 2 or 3 below 64 (without 0): 42
```

**What just happened:** 101 flags (0 to 100) fit in two `u64` words, 16 bytes in all, where `Vec<bool>` would take 101 bytes. `count` adds the popcounts of the words: 74 composites (101 numbers, minus 0 and 1, minus the 25 primes; 0 and 1 are never crossed out). The union of "multiples of 2" and "multiples of 3" below 64 took one pass over a single word: 32 evens plus 22 multiples of 3 minus 11 multiples of 6, minus the 0 we cleared, is 42. `usize::div_ceil` rounds up so that 101 bits need 2 words. In real code the `bitvec` or `fixedbitset` crates do this with more features; they are not on LeetCode.

## 4. Prefix sums

A **prefix sum** array stores `prefix[i] = a[0] + … + a[i-1]` (so `prefix[0] = 0` and the array has one extra slot). Then **any range sum** is a subtraction: `sum(a[l..r]) = prefix[r] - prefix[l]`, in O(1) after an O(n) build. Using a leading `0` removes the special case for ranges that start at index 0.

```rust
let a = [3, -1, 4, 1, -5, 9, 2, -6];
let mut prefix = vec![0i32; a.len() + 1];
for (i, v) in a.iter().enumerate() { prefix[i + 1] = prefix[i] + v; }
println!("sum of a[2..6] = {}", prefix[6] - prefix[2]);
```

The same idea counts subarrays with a target sum (LeetCode 560): a subarray `(i, j]` sums to `k` exactly when `prefix[j] - prefix[i] = k`, so for each running sum look up how many earlier prefixes equal `running - k` in a `HashMap` ([lesson 05](05_hashmap_and_hashset_internals.md)).

In **two dimensions** the table holds the sum of the rectangle from the corner: `p[r+1][c+1] = m[r][c] + p[r][c+1] + p[r+1][c] - p[r][c]` (add the cell and the two neighbours' rectangles, subtract the doubly counted corner). A rectangle query uses **inclusion-exclusion**: `p[r2+1][c2+1] - p[r1][c2+1] - p[r2+1][c1] + p[r1][c1]` (exercise 2).

```text
== 4. prefix sums ==
  a      = [3, -1, 4, 1, -5, 9, 2, -6]
  prefix = [0, 3, 2, 6, 7, 2, 11, 13, 7]
  sum of a[2..6] = prefix[6] - prefix[2] = 9
  subarrays of a with sum 5 (prefix + HashMap): 4
  2-D prefix table: [[0, 0, 0, 0], [0, 1, 3, 6], [0, 5, 12, 21], [0, 12, 27, 45]]
  sum of the bottom-right 2x2 block = 28
```

**What just happened:** `a[2..6]` is `4 + 1 − 5 + 9 = 9`, and `prefix[6] − prefix[2] = 11 − 2 = 9`. Four subarrays of `a` sum to 5 (for example `[4, 1]`, and `[9, 2, -6]`); the `HashMap` starts with `{0: 1}` so that subarrays starting at index 0 count. The 2-D table of `[[1,2,3],[4,5,6],[7,8,9]]` ends in 45, the sum of all nine cells; the bottom-right 2×2 block (5, 6, 8, 9) is `45 − 6 − 12 + 1 = 28`. Use `i64` for prefix sums when the values are `i32`: a sum of many values overflows `i32` (the example uses `i32` only because its numbers are tiny).

## 5. Difference arrays

The mirror image: when you must **add a value to a whole range many times** and read the array once at the end, record the *changes* instead. Add `v` at the start of the range and subtract it just after the end; then one running sum (a prefix sum of the differences) rebuilds the final array.

```rust
let n = 8;
let mut diff = vec![0i32; n + 1];                 // one spare slot for the "after the end" subtraction
for (l, r, v) in [(1, 4, 5), (3, 6, 2), (0, 7, 1)] {
    diff[l] += v;
    diff[r + 1] -= v;
}
let mut run = 0;
let result: Vec<i32> = diff[..n].iter().map(|d| { run += d; run }).collect();
```

```text
== 5. difference arrays ==
  3 range additions on 8 zeros: [1, 6, 6, 8, 8, 3, 3, 1]
```

**What just happened:** each range addition cost two array writes, however long the range. The final pass rebuilt the array: index 0 got only the `+1` of the third range; indices 1 and 2 got `+5` and `+1`; index 3 and 4 also got the `+2` of the second range (`5 + 2 + 1 = 8`); index 5 and 6 lost the first range and kept `2 + 1 = 3`; the last index kept only `+1`. Doing the same with a loop per range would be O(n) each (LeetCode 1109, exercise 3).

## 6. Fenwick tree (binary indexed tree)

Prefix sums are perfect until the data changes: one update forces an O(n) rebuild. A **Fenwick tree** supports both **point update** and **prefix sum** in O(log n) with a single `Vec`, no pointers. Its trick: element `k` (1-based) stores the sum of the **last `k & -k` elements** ending at `k` (the lowest set bit of `k` is the block length). To get a prefix sum, add `tree[k]`, drop the lowest bit of `k`, and repeat; to update, add to `tree[k]` and jump up with `k += k & -k`.

```rust
struct Fenwick { tree: Vec<i64> }      // 1-based: tree[0] is unused

impl Fenwick {
    fn new(n: usize) -> Self { Fenwick { tree: vec![0; n + 1] } }

    fn add(&mut self, i: usize, delta: i64) {              // element i (0-based) += delta
        let mut k = i + 1;
        while k < self.tree.len() {
            self.tree[k] += delta;
            k += k & k.wrapping_neg();                     // the next block that contains k
        }
    }

    fn prefix_sum(&self, end: usize) -> i64 {              // sum of elements 0..end
        let (mut k, mut sum) = (end, 0);
        while k > 0 {
            sum += self.tree[k];
            k &= k - 1;                                    // drop the lowest set bit
        }
        sum
    }
}
```

```text
== 6. Fenwick tree ==
  tree array (1-based): [5, 8, 7, 24, 6, 10, 1, 37]
  prefix_sum(5) = 30 (naive 30)
  after add(2, +10): prefix_sum(5) = 40, sum of [3, 8) = 22
```

**What just happened:** for the data `[5, 3, 7, 9, 6, 4, 1, 2]` the tree array is `[5, 8, 7, 24, 6, 10, 1, 37]`: slot 1 covers 1 element (5), slot 2 covers 2 (`5 + 3`), slot 4 covers 4 (`5 + 3 + 7 + 9 = 24`), slot 8 covers all 8 (37), and the odd slots cover one element each. `prefix_sum(5)` read slot 5 (6) and slot 4 (24): 30, matching the naive sum. After `add(2, +10)` the update touched slots 3, 4 and 8 (three steps, `k = 3, 4, 8`) and the prefix sum became 40. A range sum is two prefix sums: `prefix_sum(r) - prefix_sum(l)`. The Fenwick tree needs an **invertible** operation (subtraction undoes addition), so it handles sums and XOR but not min or max.

```text
Which slots does each index belong to?          index (1-based):   1  2  3  4  5  6  7  8
                                                                   .  .  .  .  .  .  .  .
slot 8 covers 1..8                                                 [--------------------]
slot 4 covers 1..4                                                 [---------]
slot 6 covers 5..6                                                             [-----]
slot 2 covers 1..2                                                 [-----]
slots 1, 3, 5, 7 cover one element                                 [ ]   [ ]   [ ]   [ ]
prefix_sum(7): slot 7 (7..7) + slot 6 (5..6) + slot 4 (1..4)   -> the three blocks tile 1..7
```

## 7. Segment tree

A **segment tree** stores, for every node, the answer for a whole segment of the array: the root holds the answer for everything, its two children for the two halves, and so on down to the single elements at the leaves. It supports any **associative** operation with an identity (sum with 0, min with `i64::MAX`, max, gcd), and so goes beyond the Fenwick tree, at the price of a larger structure (2n slots). The compact bottom-up layout stores the leaves at `n..2n` and node `i` has children `2i` and `2i + 1`:

```rust
struct SegTree { n: usize, tree: Vec<i64>, op: fn(i64, i64) -> i64, identity: i64 }

impl SegTree {
    fn new(values: &[i64], op: fn(i64, i64) -> i64, identity: i64) -> Self {
        let n = values.len();
        let mut tree = vec![identity; 2 * n];
        tree[n..].copy_from_slice(values);                 // leaves
        for i in (1..n).rev() { tree[i] = op(tree[2 * i], tree[2 * i + 1]); }   // parents, bottom up
        SegTree { n, tree, op, identity }
    }

    fn update(&mut self, i: usize, value: i64) {           // set element i
        let mut p = i + self.n;
        self.tree[p] = value;
        while p > 1 {
            p /= 2;
            self.tree[p] = (self.op)(self.tree[2 * p], self.tree[2 * p + 1]);
        }
    }

    fn query(&self, l: usize, r: usize) -> i64 {           // op over elements l..r (half-open)
        let (mut l, mut r) = (l + self.n, r + self.n);
        let (mut left, mut right) = (self.identity, self.identity);
        while l < r {
            if l & 1 == 1 { left = (self.op)(left, self.tree[l]); l += 1; }   // l is a right child: take it
            if r & 1 == 1 { r -= 1; right = (self.op)(self.tree[r], right); } // r - 1 is a left child: take it
            l /= 2;
            r /= 2;
        }
        (self.op)(left, right)                             // left and right pieces keep their order
    }
}
```

```text
== 7. segment tree ==
  sum[2..6] = 26, min[2..6] = 4
  after setting a[3] = 0: sum[2..6] = 17, min[2..6] = 0, min[0..3] = 3
  tree array for sums over 8 elements has 16 slots
```

**What just happened:** one structure, written once with a function pointer, answered a sum (`7 + 9 + 6 + 4 = 26`) and a minimum (4) on the same range. `update(3, 0)` rewrote one leaf and its ancestors (4 slots: the leaf and 3 parents), after which the sum dropped by 9 to 17 and the minimum became 0. The query loop climbs from both ends at once, taking a node whenever the boundary is the "wrong" child of its parent, so it touches O(log n) nodes. Keeping `left` and `right` pieces separate matters for operations that are associative but **not commutative** (the example's sum and min do not care).

**Lazy propagation** (described, not coded). To add a value to a whole **range** (not one element) and still query ranges in O(log n), each node also carries a pending "tag": when an update covers a node completely, it stores the tag there and stops; when a later query or update must go **below** that node, it first pushes the tag down to the two children. The tree is then usually written recursively over node, left and right boundaries. A **sparse table** (also described) answers range min/max in O(1) on static data by storing the answer for every segment of length 2ᵏ: O(n log n) memory, no updates; it works because min and max are idempotent (overlapping two segments does no harm).

## 8. Memo and DP tables

**Dynamic programming** answers a big problem from answers to smaller ones, each computed once. Two ways to store them:

- **A `Vec` table**, filled in an order where dependencies come first. Fast, cache friendly, no hashing. Use it when states are small dense integers: amounts `0..=amount`, indices `0..n`, grid cells `(r, c)`.
- **A `HashMap` memo** with recursion (the top-down style), filled on demand. Use it when the states are sparse or awkward (strings, tuples of large numbers) and most states are never visited.

```rust
fn fib_memo(n: u64, memo: &mut HashMap<u64, u64>, calls: &mut u32) -> u64 {
    *calls += 1;
    if n < 2 { return n; }
    if let Some(&v) = memo.get(&n) { return v; }
    let v = fib_memo(n - 1, memo, calls) + fib_memo(n - 2, memo, calls);
    memo.insert(n, v);
    v
}
let mut fib = vec![0u64; 51];                   // the table version
fib[1] = 1;
for i in 2..=50 { fib[i] = fib[i - 1] + fib[i - 2]; }
let mut flat = vec![1u64; rows * cols];         // a 2-D table in one Vec: index r * cols + c
```

```text
== 8. memo and DP tables ==
  fib(50) with a HashMap memo = 12586269025
  ... 99 calls, 49 memo entries
  fib(50) with a Vec table   = 12586269025
  grid paths 4x5 (right/down moves): 35
  the same in one flat Vec:          35
```

**What just happened:** both versions computed `fib(50) = 12 586 269 025` (this does not fit in 32 bits: the `u64` matters). The memo version made 99 calls, not the ~2·10¹⁰ of the naive recursion, and stored 49 results; the table version did 49 additions in a loop, with no recursion and no hashing. The grid-path table `paths[r][c] = paths[r-1][c] + paths[r][c-1]` counts the right/down routes across a 4 × 5 grid: 35. The flat `Vec` (`r * cols + c`) gives the same answer with one allocation instead of one per row; the cost is that you do the index arithmetic yourself. Exercise 6 (coin change) fills a 1-D table: `dp[a]` is the fewest coins for amount `a`, built from `dp[a - coin] + 1`. Rust has no `@lru_cache`; a recursive memo needs the map passed explicitly (or held in a struct), which is one more reason to prefer the table.

## Visualize it

```mermaid
flowchart TD
    A["Many queries on a range of an array"] --> B{"Does the data change?"}
    B -- "no" --> C{"What do you ask?"}
    C -- "sum, 1-D or 2-D" --> P["Prefix sums: O(1) per query"]
    C -- "min or max" --> S["Sparse table: O(1) per query"]
    B -- "yes, point updates" --> D{"Which operation?"}
    D -- "sum or XOR (invertible)" --> F["Fenwick tree"]
    D -- "min, max, gcd, anything associative" --> T["Segment tree"]
    B -- "yes, range additions, read once" --> G["Difference array"]
    B -- "yes, range updates and range queries" --> L["Segment tree with lazy propagation"]
```

```text
Segment tree over [5, 3, 7, 9, 6, 4, 1, 2] (sums), the query sum[2..6) = 7 + 9 + 6 + 4

                              37
                    24                 13
               8         16        10         3
            5    3     7    9     6    4     1    2
index:      0    1     2    3     4    5     6    7

the query takes 16 (indices 2-3) and 10 (indices 4-5): two nodes, not four leaves.  16 + 10 = 26
```

**Reading the plot:** the decision tree is the lesson in one picture: whether the data changes decides between precomputing (prefix sums, sparse table) and a tree structure, and the operation decides between Fenwick and segment tree. In the segment tree drawing, each parent is the sum of its two children, and the query for indices 2 to 5 is answered by combining two **whole subtrees** (16 and 10) rather than four leaves: with n elements any range needs at most about 2·log₂(n) nodes.

## Common mistakes

- **Prefix sums without the leading zero.** Then `l = 0` needs a special case. Use `n + 1` slots with `prefix[0] = 0`.
- **`i32` prefix sums over many `i32` values.** Overflow (a panic in debug, a wrong answer in release). Accumulate in `i64`.
- **`-x` on an unsigned integer.** E0600. Use `x.wrapping_neg()`.
- **Shifting by the bit width or more.** A compile error for a constant, a panic in debug and a silently wrong value in release otherwise. Choose a wider type or `checked_shl`.
- **Off-by-one in a Fenwick tree.** The tree is 1-based; a 0-based `i` becomes `k = i + 1`. Keep the public API 0-based and half-open and convert in one place.
- **Using a Fenwick tree for min or max.** Min has no inverse, so `prefix(r) - prefix(l)` does not exist. Use a segment tree.
- **A segment tree on a non-commutative operation with the wrong merge order.** Keep separate left and right accumulators, as in the code above.
- **Forgetting the spare slot of a difference array.** A range ending at the last index writes to `diff[n]`; allocate `n + 1`.
- **A recursive memo with a `HashMap` when a `Vec` fits.** Hashing and recursion cost more, and deep recursion can overflow the stack. Fill a table in dependency order.
- **Two layers of `Vec<Vec<…>>` for a hot 2-D table.** A flat `Vec` indexed by `r * cols + c` is one allocation and friendlier to the cache.

## Interview corner

**Q1. What does `x & (x - 1)` do, and where is it used?**

<details><summary>Answer</summary>

It clears the lowest set bit of `x` (for `x != 0`). Applied in a loop until zero, the number of iterations is the popcount (Brian Kernighan's algorithm; in Rust you would call `count_ones`). It also tests for a power of two (`x != 0 && x & (x - 1) == 0`), and `x & x.wrapping_neg()` isolates the lowest set bit, which a Fenwick tree uses to jump between blocks.
</details>

**Q2. How do you enumerate all subsets of a set of n items, and what is the limit?**

<details><summary>Answer</summary>

Loop `mask` from 0 to `2^n - 1` and read bit `i` to decide whether item `i` is included: 2ⁿ subsets, O(n · 2ⁿ) with the inner loop. Practical for n up to about 20 to 25. Use `u32` or `u64` for the mask, so that `1 << n` does not overflow. To enumerate the submasks of a given mask, loop `sub = (sub - 1) & mask` until it reaches 0.
</details>

**Q3. Explain prefix sums, and when you would not use them.**

<details><summary>Answer</summary>

`prefix[i]` is the sum of the first `i` elements, so the sum of `a[l..r]` is `prefix[r] - prefix[l]`: O(n) to build, O(1) per query. In 2-D, query a rectangle by inclusion-exclusion over four table cells. Do not use them when the data changes between queries, because each update forces an O(n) rebuild: use a Fenwick or segment tree. Use a wide type (`i64`) because sums overflow `i32`.
</details>

**Q4. How does a Fenwick tree work, and when do you prefer it to a segment tree?**

<details><summary>Answer</summary>

A single `Vec` where element `k` (1-based) stores the sum of the last `k & -k` elements ending at `k`. Prefix sum: add `tree[k]`, drop the lowest set bit, repeat. Update: add to `tree[k]` and move to `k + (k & -k)`. Both are O(log n). Prefer it for sums (or XOR) with point updates: it is shorter, uses n slots instead of 2n and is faster in practice. It needs an invertible operation, so use a segment tree for min, max or gcd, or for range-update problems.
</details>

**Q5. Describe a segment tree, and what lazy propagation adds.**

<details><summary>Answer</summary>

A binary tree whose leaves are the array elements and whose every node stores the combined value (sum, min, …) of its segment; point update rewrites a leaf and its O(log n) ancestors; a range query combines O(log n) nodes. With lazy propagation, a range update stores a pending tag on the nodes it fully covers instead of descending to every leaf, and the tag is pushed to the children only when a later operation needs to go below that node; this keeps range update and range query both O(log n).
</details>

**Q6. Top-down memoisation or a bottom-up table: how do you choose in Rust?**

<details><summary>Answer</summary>

Prefer a bottom-up `Vec` table when the states are small dense integers and the dependency order is clear: no recursion (so no stack overflow), no hashing, cache friendly. Use recursion with a `HashMap` memo when the state space is large and sparse, so that only a fraction of the states is ever visited, or when the order of evaluation is hard to write by hand. Rust has no decorator like `@lru_cache`; pass the memo explicitly or keep it in a struct.
</details>

## Exercises

Open `09-rust/code/exercises/src/ds_advanced.rs`, replace each `todo!()`, then run `cargo test -p exercises ds_advanced` (from `09-rust/code`) until all six tests pass. Reference solutions: `09-rust/code/solutions/src/ds_advanced.rs`.

### Exercise 1 — Subsets (medium)

`Solution::subsets(nums: Vec<i32>) -> Vec<Vec<i32>>` ([LeetCode 78](https://leetcode.com/problems/subsets/), Medium): all subsets of distinct integers, in any order. Use one bitmask per subset.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn subsets(nums: Vec<i32>) -> Vec<Vec<i32>> {
        let n = nums.len();
        (0..1u32 << n)
            .map(|mask| {
                (0..n)
                    .filter(|&i| mask >> i & 1 == 1) // is bit i of the mask set?
                    .map(|i| nums[i])
                    .collect()
            })
            .collect()
    }
}
```
`0..1u32 << n` counts through all `2ⁿ` masks; for each, `mask >> i & 1 == 1` picks the items whose bit is set. The tests sort the result, because any order is valid.
</details>

### Exercise 2 — Range Sum Query 2D, immutable (medium)

`NumMatrix` ([LeetCode 304](https://leetcode.com/problems/range-sum-query-2d-immutable/), Medium): `new(matrix)` and `sum_region(row1, col1, row2, col2)` (inclusive corners), O(1) per query after an O(rows × cols) build.

<details><summary>Solution</summary>

```rust
/// LeetCode 304 — Range Sum Query 2D (immutable): a 2-D prefix-sum table.
pub struct NumMatrix {
    // prefix[r][c] = sum of matrix[0..r][0..c] (one extra row and column of zeros: no edge cases)
    prefix: Vec<Vec<i32>>,
}

impl NumMatrix {
    pub fn new(matrix: Vec<Vec<i32>>) -> Self {
        let rows = matrix.len();
        let cols = matrix.first().map_or(0, |row| row.len());
        let mut prefix = vec![vec![0; cols + 1]; rows + 1];
        for r in 0..rows {
            for c in 0..cols {
                prefix[r + 1][c + 1] =
                    matrix[r][c] + prefix[r][c + 1] + prefix[r + 1][c] - prefix[r][c];
            }
        }
        NumMatrix { prefix }
    }

    pub fn sum_region(&self, row1: i32, col1: i32, row2: i32, col2: i32) -> i32 {
        let (r1, c1, r2, c2) = (row1 as usize, col1 as usize, row2 as usize, col2 as usize);
        let p = &self.prefix;
        p[r2 + 1][c2 + 1] - p[r1][c2 + 1] - p[r2 + 1][c1] + p[r1][c1] // inclusion-exclusion
    }
}
```
The table has one extra row and column of zeros, so the corner formulas never need an `if`. `new` adds the cell and the two neighbouring rectangles and subtracts the doubly counted corner; `sum_region` subtracts the two outside rectangles and adds back their overlap.
</details>

### Exercise 3 — Corporate Flight Bookings (medium)

`Solution::corp_flight_bookings(bookings: Vec<Vec<i32>>, n: i32) -> Vec<i32>` ([LeetCode 1109](https://leetcode.com/problems/corporate-flight-bookings/), Medium): each booking `[first, last, seats]` (1-indexed, inclusive) reserves seats on every flight in the range; return the seats per flight.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn corp_flight_bookings(bookings: Vec<Vec<i32>>, n: i32) -> Vec<i32> {
        let n = n as usize;
        let mut diff = vec![0i32; n + 1];
        for b in &bookings {
            let (first, last, seats) = (b[0] as usize, b[1] as usize, b[2]);
            diff[first - 1] += seats; // +seats starts at flight `first` ...
            diff[last] -= seats; // ... and is cancelled after flight `last`
        }
        let mut running = 0;
        diff[..n]
            .iter()
            .map(|d| {
                running += d;
                running
            })
            .collect()
    }
}
```
A difference array: `+seats` at `first - 1`, `-seats` just after `last`, then one running sum. O(bookings + n) instead of O(bookings × n).
</details>

### Exercise 4 — Fenwick tree (medium)

`Fenwick` (section 6): `new(n)`, `add(i, delta)`, `prefix_sum(end)` (elements `0..end`) and `range_sum(l, r)` (half-open). `range_sum` is a two-liner; the loops are the exercise.

<details><summary>Solution</summary>

```rust
/// A Fenwick tree (binary indexed tree): point update and prefix sum, both O(log n).
pub struct Fenwick {
    tree: Vec<i64>, // 1-based; tree[k] covers the last `lowbit(k)` elements ending at k
}

impl Fenwick {
    pub fn new(n: usize) -> Self {
        Fenwick {
            tree: vec![0; n + 1],
        }
    }

    /// Add `delta` to element `i` (0-based).
    pub fn add(&mut self, i: usize, delta: i64) {
        let mut k = i + 1;
        while k < self.tree.len() {
            self.tree[k] += delta;
            k += k & k.wrapping_neg(); // jump to the next node that covers k
        }
    }

    /// Sum of the first `end` elements, i.e. elements `0..end`.
    pub fn prefix_sum(&self, end: usize) -> i64 {
        let (mut k, mut sum) = (end, 0);
        while k > 0 {
            sum += self.tree[k];
            k &= k - 1; // clear the lowest set bit: jump to the node just before this block
        }
        sum
    }

    /// Sum of elements `l..r` (half-open).
    pub fn range_sum(&self, l: usize, r: usize) -> i64 {
        self.prefix_sum(r) - self.prefix_sum(l)
    }
}
```
`add` climbs with `k += k & k.wrapping_neg()`, `prefix_sum` descends with `k &= k - 1`. The test cross-checks every prefix against a brute-force sum.
</details>

### Exercise 5 — Segment tree (hard)

`SegmentTree` (section 7, sums only): `new(&[i64])`, `update(i, value)` (assignment) and `query(l, r)` (half-open). The test uses a length that is not a power of two (6), a single element and an empty slice.

<details><summary>Solution</summary>

```rust
/// A bottom-up segment tree for range sums: point assignment and range query, both O(log n).
pub struct SegmentTree {
    n: usize,
    tree: Vec<i64>, // leaves at n..2n, node i has children 2i and 2i + 1
}

impl SegmentTree {
    pub fn new(values: &[i64]) -> Self {
        let n = values.len();
        let mut tree = vec![0; 2 * n];
        tree[n..].copy_from_slice(values);
        for i in (1..n).rev() {
            tree[i] = tree[2 * i] + tree[2 * i + 1];
        }
        SegmentTree { n, tree }
    }

    /// Set element `i` to `value`.
    pub fn update(&mut self, i: usize, value: i64) {
        let mut p = i + self.n;
        self.tree[p] = value;
        while p > 1 {
            p /= 2;
            self.tree[p] = self.tree[2 * p] + self.tree[2 * p + 1];
        }
    }

    /// Sum of elements `l..r` (half-open).
    pub fn query(&self, l: usize, r: usize) -> i64 {
        let (mut l, mut r) = (l + self.n, r + self.n);
        let mut sum = 0;
        while l < r {
            if l & 1 == 1 {
                sum += self.tree[l]; // l is a right child: take it and step right
                l += 1;
            }
            if r & 1 == 1 {
                r -= 1;
                sum += self.tree[r]; // r - 1 is a left child: take it
            }
            l /= 2;
            r /= 2;
        }
        sum
    }
}
```
Leaves live at `n..2n`; `update` rewrites the leaf and recomputes each parent on the way up; `query` climbs from both boundaries, taking a node whenever `l` is a right child or `r - 1` is a left child. The bottom-up layout works for any `n`, because the answer only needs the nodes the loop touches.
</details>

### Exercise 6 — Coin Change (medium)

`Solution::coin_change(coins: Vec<i32>, amount: i32) -> i32` ([LeetCode 322](https://leetcode.com/problems/coin-change/), Medium): the fewest coins that make `amount` (unlimited coins of each kind), or `-1`.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn coin_change(coins: Vec<i32>, amount: i32) -> i32 {
        let amount = amount as usize;
        let unreachable = amount + 1; // more coins than any real answer can use
        let mut dp = vec![unreachable; amount + 1];
        dp[0] = 0;
        for a in 1..=amount {
            for &coin in &coins {
                let coin = coin as usize;
                if coin <= a {
                    dp[a] = dp[a].min(dp[a - coin] + 1);
                }
            }
        }
        if dp[amount] == unreachable {
            -1
        } else {
            dp[amount] as i32
        }
    }
}
```
`dp[a]` is the fewest coins for `a`; `dp[0] = 0` and each coin gives `dp[a - coin] + 1`. `amount + 1` plays the role of infinity (more coins than any real answer, and it cannot overflow when `1` is added). O(amount × coins), a plain `Vec`, no recursion.
</details>

## Recap

- Integers have a width: choose `u64`/`i64` on purpose, use `wrapping_neg` instead of `-x` on unsigned types, and `checked_shl` when the shift amount is not a constant.
- `count_ones`, `trailing_zeros`, `x & (x - 1)` and masks give subsets, submasks, flags and a bitset in `Vec<u64>` that handles 64 elements per operation.
- Prefix sums (with a leading 0) answer range sums in O(1) when data is fixed; in 2-D use inclusion-exclusion. A difference array does the opposite: O(1) range additions, one pass to read.
- A Fenwick tree gives O(log n) point update and prefix sum for invertible operations; a segment tree handles any associative operation and, with lazy tags, range updates.
- A sparse table answers static range min/max in O(1); lazy propagation and sparse tables are described here, not coded.
- DP: fill a `Vec` table in dependency order when states are dense; use a `HashMap` memo for sparse states; flatten 2-D tables when speed matters.

## Go deeper

- [CP-Algorithms — Fenwick Tree](https://cp-algorithms.com/data_structures/fenwick.html) — the derivation of the `k & -k` blocks, range updates and the 2-D version.
- [CP-Algorithms — Segment Tree](https://cp-algorithms.com/data_structures/segment_tree.html) — recursive and iterative forms, lazy propagation and many variants.
- [CP-Algorithms — Sparse Table](https://cp-algorithms.com/data_structures/sparse-table.html) — the O(1) range-minimum structure described above.
- [std docs — `u32` integer methods](https://doc.rust-lang.org/std/primitive.u32.html) — `count_ones`, `leading_zeros`, `trailing_zeros`, `checked_shl`, `wrapping_neg`, `is_power_of_two` and the rest.
- [The Rust Reference — Operator expressions](https://doc.rust-lang.org/reference/expressions/operator-expr.html) — the precedence table, where `&`, `^` and `|` rank above `==`.
- [Algorithms (Jeff Erickson, free book)](https://jeffe.cs.illinois.edu/teaching/algorithms/) — the dynamic programming chapter: memoisation versus tables, and how to find the order of evaluation.
- LeetCode, practise in this order: [Number of 1 Bits](https://leetcode.com/problems/number-of-1-bits/) (Easy) · [Counting Bits](https://leetcode.com/problems/counting-bits/) (Easy) · [Single Number](https://leetcode.com/problems/single-number/) (Easy) · [Subsets](https://leetcode.com/problems/subsets/) (Medium) · [Subarray Sum Equals K](https://leetcode.com/problems/subarray-sum-equals-k/) (Medium) · [Range Sum Query - Mutable](https://leetcode.com/problems/range-sum-query-mutable/) (Medium) · [Coin Change](https://leetcode.com/problems/coin-change/) (Medium)

**Next:** [lesson 13 — Choosing the right structure](13_choosing_the_right_structure.md).
