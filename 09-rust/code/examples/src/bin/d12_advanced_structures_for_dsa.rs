//! DS lesson 12 — Advanced structures for DSA.
//! Run: cargo run -p examples --bin d12_advanced_structures_for_dsa

// `x & x.wrapping_neg()` is the classic idiom taught here (it works on every judge's Rust version);
// clippy would prefer the newer `isolate_lowest_one()`.
#![allow(clippy::manual_isolate_lowest_one)]

use std::collections::HashMap;

/// A fixed-size bitset: bit `i` lives in word `i / 64`, position `i % 64`.
struct Bitset {
    words: Vec<u64>,
    bits: usize,
}

impl Bitset {
    fn new(bits: usize) -> Self {
        Bitset {
            words: vec![0; bits.div_ceil(64)],
            bits,
        }
    }
    fn set(&mut self, i: usize) {
        self.words[i / 64] |= 1 << (i % 64);
    }
    fn clear(&mut self, i: usize) {
        self.words[i / 64] &= !(1 << (i % 64));
    }
    fn get(&self, i: usize) -> bool {
        self.words[i / 64] >> (i % 64) & 1 == 1
    }
    fn count(&self) -> u32 {
        self.words.iter().map(|w| w.count_ones()).sum()
    }
    fn union_with(&mut self, other: &Bitset) {
        for (a, b) in self.words.iter_mut().zip(&other.words) {
            *a |= b; // 64 elements per operation
        }
    }
}

/// A generic bottom-up segment tree: any associative operation with an identity.
struct SegTree {
    n: usize,
    tree: Vec<i64>,
    op: fn(i64, i64) -> i64,
    identity: i64,
}

impl SegTree {
    fn new(values: &[i64], op: fn(i64, i64) -> i64, identity: i64) -> Self {
        let n = values.len();
        let mut tree = vec![identity; 2 * n];
        tree[n..].copy_from_slice(values);
        for i in (1..n).rev() {
            tree[i] = op(tree[2 * i], tree[2 * i + 1]);
        }
        SegTree {
            n,
            tree,
            op,
            identity,
        }
    }
    fn update(&mut self, i: usize, value: i64) {
        let mut p = i + self.n;
        self.tree[p] = value;
        while p > 1 {
            p /= 2;
            self.tree[p] = (self.op)(self.tree[2 * p], self.tree[2 * p + 1]);
        }
    }
    fn query(&self, l: usize, r: usize) -> i64 {
        let (mut l, mut r) = (l + self.n, r + self.n);
        let mut left = self.identity;
        let mut right = self.identity;
        while l < r {
            if l & 1 == 1 {
                left = (self.op)(left, self.tree[l]);
                l += 1;
            }
            if r & 1 == 1 {
                r -= 1;
                right = (self.op)(self.tree[r], right);
            }
            l /= 2;
            r /= 2;
        }
        (self.op)(left, right)
    }
}

struct Fenwick {
    tree: Vec<i64>,
}

impl Fenwick {
    fn new(n: usize) -> Self {
        Fenwick {
            tree: vec![0; n + 1],
        }
    }
    fn add(&mut self, i: usize, delta: i64) {
        let mut k = i + 1;
        while k < self.tree.len() {
            self.tree[k] += delta;
            k += k & k.wrapping_neg();
        }
    }
    fn prefix_sum(&self, end: usize) -> i64 {
        let (mut k, mut sum) = (end, 0);
        while k > 0 {
            sum += self.tree[k];
            k &= k - 1;
        }
        sum
    }
}

fn fib_memo(n: u64, memo: &mut HashMap<u64, u64>, calls: &mut u32) -> u64 {
    *calls += 1;
    if n < 2 {
        return n;
    }
    if let Some(&v) = memo.get(&n) {
        return v;
    }
    let v = fib_memo(n - 1, memo, calls) + fib_memo(n - 2, memo, calls);
    memo.insert(n, v);
    v
}

fn main() {
    println!("== 1. bit tricks ==");
    let x: u32 = 0b1011_0100;
    println!("  x = {x:#010b} = {x}");
    println!(
        "  count_ones {}, leading_zeros {}, trailing_zeros {}",
        x.count_ones(),
        x.leading_zeros(),
        x.trailing_zeros()
    );
    println!(
        "  x & (x - 1) clears the lowest set bit:  {:#010b}",
        x & (x - 1)
    );
    println!(
        "  x & x.wrapping_neg() keeps only it:     {:#010b}",
        x & x.wrapping_neg()
    );
    println!(
        "  is_power_of_two: 64 -> {}, 96 -> {}, 0 -> {}",
        64u32.is_power_of_two(),
        96u32.is_power_of_two(),
        0u32.is_power_of_two()
    );
    let (set, clear, toggle) = (x | 1 << 1, x & !(1 << 2), x ^ 1 << 7);
    println!(
        "  set bit 1: {set:#010b}   clear bit 2: {clear:#010b}   toggle bit 7: {toggle:#010b}"
    );
    println!("  test bit 4: {}, test bit 3: {}", x >> 4 & 1, x >> 3 & 1);
    println!(
        "  checked_shl(32) on u32 = {:?}, checked_shl(31) = {:?}",
        1u32.checked_shl(32),
        1u32.checked_shl(31)
    );
    println!(
        "  -8i32 >> 1 = {}, (-8i32 as u32) >> 1 = {}",
        -8i32 >> 1,
        (-8i32 as u32) >> 1
    );
    let singles = [4, 1, 2, 1, 2];
    println!(
        "  XOR of {singles:?} = {} (pairs cancel: Single Number)",
        singles.iter().fold(0, |a, b| a ^ b)
    );

    println!("\n== 2. subsets with masks ==");
    let items = ['a', 'b', 'c'];
    for mask in 0..1u32 << items.len() {
        let subset: String = (0..items.len())
            .filter(|&i| mask >> i & 1 == 1)
            .map(|i| items[i])
            .collect();
        println!("  mask {mask:03b} -> {{{subset}}}");
    }
    let full = 0b1011u32;
    let mut sub = full;
    let mut subs = Vec::new();
    loop {
        subs.push(format!("{sub:04b}"));
        if sub == 0 {
            break;
        }
        sub = (sub - 1) & full; // the next smaller submask of `full`
    }
    println!("  submasks of 1011: {subs:?}");

    println!("\n== 3. a bitset: sieve of Eratosthenes ==");
    let limit = 100;
    let mut composite = Bitset::new(limit + 1);
    let mut i = 2;
    while i * i <= limit {
        if !composite.get(i) {
            let mut j = i * i;
            while j <= limit {
                composite.set(j);
                j += i;
            }
        }
        i += 1;
    }
    let primes: Vec<usize> = (2..=limit).filter(|&n| !composite.get(n)).collect();
    println!(
        "  {} primes up to {limit}: {:?}...",
        primes.len(),
        &primes[..10]
    );
    println!(
        "  {} bits stored in {} words ({} bytes); composites counted by popcount: {}",
        composite.bits,
        composite.words.len(),
        composite.words.len() * 8,
        composite.count()
    );
    let mut evens = Bitset::new(64);
    let mut threes = Bitset::new(64);
    for n in 0..64 {
        if n % 2 == 0 {
            evens.set(n);
        }
        if n % 3 == 0 {
            threes.set(n);
        }
    }
    evens.union_with(&threes);
    evens.clear(0);
    println!(
        "  multiples of 2 or 3 below 64 (without 0): {}",
        evens.count()
    );

    println!("\n== 4. prefix sums ==");
    let a = [3, -1, 4, 1, -5, 9, 2, -6];
    let mut prefix = vec![0i32; a.len() + 1];
    for (i, v) in a.iter().enumerate() {
        prefix[i + 1] = prefix[i] + v;
    }
    println!("  a      = {a:?}\n  prefix = {prefix:?}");
    println!(
        "  sum of a[2..6] = prefix[6] - prefix[2] = {}",
        prefix[6] - prefix[2]
    );
    let mut seen: HashMap<i32, usize> = HashMap::from([(0, 1)]);
    let (mut running, mut count) = (0, 0);
    for v in a {
        running += v;
        count += seen.get(&(running - 5)).copied().unwrap_or(0);
        *seen.entry(running).or_default() += 1;
    }
    println!("  subarrays of a with sum 5 (prefix + HashMap): {count}");
    let grid = [[1, 2, 3], [4, 5, 6], [7, 8, 9]];
    let mut p2 = [[0i32; 4]; 4];
    for r in 0..3 {
        for c in 0..3 {
            p2[r + 1][c + 1] = grid[r][c] + p2[r][c + 1] + p2[r + 1][c] - p2[r][c];
        }
    }
    println!("  2-D prefix table: {p2:?}");
    println!(
        "  sum of the bottom-right 2x2 block = {}",
        p2[3][3] - p2[1][3] - p2[3][1] + p2[1][1]
    );

    println!("\n== 5. difference arrays ==");
    let n = 8;
    let mut diff = vec![0i32; n + 1];
    for (l, r, v) in [(1, 4, 5), (3, 6, 2), (0, 7, 1)] {
        diff[l] += v;
        diff[r + 1] -= v;
    }
    let mut run = 0;
    let result: Vec<i32> = diff[..n]
        .iter()
        .map(|d| {
            run += d;
            run
        })
        .collect();
    println!("  3 range additions on 8 zeros: {result:?}");

    println!("\n== 6. Fenwick tree ==");
    let data = [5i64, 3, 7, 9, 6, 4, 1, 2];
    let mut fw = Fenwick::new(data.len());
    for (i, &v) in data.iter().enumerate() {
        fw.add(i, v);
    }
    println!("  tree array (1-based): {:?}", &fw.tree[1..]);
    println!(
        "  prefix_sum(5) = {} (naive {})",
        fw.prefix_sum(5),
        data[..5].iter().sum::<i64>()
    );
    fw.add(2, 10);
    println!(
        "  after add(2, +10): prefix_sum(5) = {}, sum of [3, 8) = {}",
        fw.prefix_sum(5),
        fw.prefix_sum(8) - fw.prefix_sum(3)
    );

    println!("\n== 7. segment tree ==");
    let mut sum_tree = SegTree::new(&data, |a, b| a + b, 0);
    let mut min_tree = SegTree::new(&data, i64::min, i64::MAX);
    println!(
        "  sum[2..6] = {}, min[2..6] = {}",
        sum_tree.query(2, 6),
        min_tree.query(2, 6)
    );
    sum_tree.update(3, 0);
    min_tree.update(3, 0);
    println!(
        "  after setting a[3] = 0: sum[2..6] = {}, min[2..6] = {}, min[0..3] = {}",
        sum_tree.query(2, 6),
        min_tree.query(2, 6),
        min_tree.query(0, 3)
    );
    println!(
        "  tree array for sums over {} elements has {} slots",
        data.len(),
        sum_tree.tree.len()
    );

    println!("\n== 8. memo and DP tables ==");
    let (mut memo, mut calls) = (HashMap::new(), 0);
    println!(
        "  fib(50) with a HashMap memo = {}",
        fib_memo(50, &mut memo, &mut calls)
    );
    println!("  ... {} calls, {} memo entries", calls, memo.len());
    let mut fib = vec![0u64; 51];
    fib[1] = 1;
    for i in 2..=50 {
        fib[i] = fib[i - 1] + fib[i - 2];
    }
    println!("  fib(50) with a Vec table   = {}", fib[50]);
    let (rows, cols) = (4, 5);
    let mut paths = vec![vec![1u64; cols]; rows];
    for r in 1..rows {
        for c in 1..cols {
            paths[r][c] = paths[r - 1][c] + paths[r][c - 1];
        }
    }
    println!(
        "  grid paths 4x5 (right/down moves): {}",
        paths[rows - 1][cols - 1]
    );
    let mut flat = vec![1u64; rows * cols];
    for r in 1..rows {
        for c in 1..cols {
            flat[r * cols + c] = flat[(r - 1) * cols + c] + flat[r * cols + c - 1];
        }
    }
    println!(
        "  the same in one flat Vec:          {}",
        flat[rows * cols - 1]
    );
}
