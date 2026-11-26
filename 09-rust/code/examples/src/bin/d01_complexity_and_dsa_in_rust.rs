//! DS lesson 01 — Complexity and DSA in Rust.
//! Run (release shows the honest numbers): cargo run --release -p examples --bin d01_complexity_and_dsa_in_rust

use std::collections::{BTreeSet, HashSet, VecDeque};
use std::time::Instant;

/// LeetCode wraps every solution in `impl Solution` on an empty struct.
struct Solution;

impl Solution {
    /// LeetCode 1 — Two Sum, with LeetCode's exact Rust signature.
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

fn millis<F: FnOnce()>(f: F) -> f64 {
    let t = Instant::now();
    f();
    t.elapsed().as_secs_f64() * 1000.0
}

fn main() {
    println!("== 1. the same task, three data structures (machine-dependent) ==");
    for &n in &[20_000usize, 40_000] {
        // Fill a "front-insert" collection: Vec::insert(0, _) is O(n) each, so O(n^2) overall.
        let t_vec = millis(|| {
            let mut v = Vec::new();
            for i in 0..n {
                v.insert(0, i);
            }
            std::hint::black_box(&v);
        });
        let t_deque = millis(|| {
            let mut d = VecDeque::new();
            for i in 0..n {
                d.push_front(i);
            }
            std::hint::black_box(&d);
        });
        println!(
            "  n = {n:>6}: Vec::insert(0) {t_vec:>8.2} ms   VecDeque::push_front {t_deque:>6.2} ms"
        );
    }

    println!("\n== 2. membership: scan vs hash vs tree vs binary search ==");
    let n = 20_000usize;
    let data: Vec<usize> = (0..n).map(|i| i * 2).collect(); // sorted evens
    let hash: HashSet<usize> = data.iter().copied().collect();
    let tree: BTreeSet<usize> = data.iter().copied().collect();
    let queries: Vec<usize> = (0..2_000).map(|i| i * 19 + 1).collect(); // mostly odd: misses
    let mut hits = [0usize; 4];
    let t_scan = millis(|| hits[0] = queries.iter().filter(|q| data.contains(q)).count());
    let t_hash = millis(|| hits[1] = queries.iter().filter(|q| hash.contains(q)).count());
    let t_tree = millis(|| hits[2] = queries.iter().filter(|q| tree.contains(q)).count());
    let t_bin = millis(|| {
        hits[3] = queries
            .iter()
            .filter(|q| data.binary_search(q).is_ok())
            .count()
    });
    println!("  hits (must all agree): {hits:?}");
    println!("  Vec::contains   O(n)      {t_scan:>8.3} ms");
    println!("  HashSet         O(1) avg  {t_hash:>8.3} ms");
    println!("  BTreeSet        O(log n)  {t_tree:>8.3} ms");
    println!("  binary_search   O(log n)  {t_bin:>8.3} ms");

    println!("\n== 3. a LeetCode-shaped solution, tested locally ==");
    let out = Solution::two_sum(vec![2, 7, 11, 15], 9);
    println!("  two_sum([2, 7, 11, 15], 9) = {out:?}");
    println!(
        "  two_sum([3, 3], 6)         = {:?}",
        Solution::two_sum(vec![3, 3], 6)
    );

    println!("\n== 4. i32 <-> usize: casts that bite ==");
    let neg: i32 = -1;
    println!("  -1i32 as usize          = {}", neg as usize);
    println!(
        "  usize::try_from(-1i32).is_err() = {:?}",
        usize::try_from(neg).is_err()
    );
    println!("  3_000_000_000u32 as i32 = {}", 3_000_000_000u32 as i32);
    println!("  300i32 as u8            = {}", 300i32 as u8);
    let idx: usize = 2;
    let nums = [10, 20, 30];
    println!(
        "  nums[idx] = {} (idx is already usize: no cast needed)",
        nums[idx]
    );

    println!("\n== 5. overflow: checked, wrapping, saturating, overflowing ==");
    let a = i32::MAX;
    println!("  checked_add     = {:?}", a.checked_add(1));
    println!("  wrapping_add    = {}", a.wrapping_add(1));
    println!("  saturating_add  = {}", a.saturating_add(1));
    println!("  overflowing_add = {:?}", a.overflowing_add(1));
    let big: i64 = a as i64 + 1;
    println!("  widen to i64    = {big}");
    let mut hash_val: u32 = 17;
    for b in b"hello" {
        hash_val = hash_val.wrapping_mul(31).wrapping_add(*b as u32); // rolling hash: wrap on purpose
    }
    println!("  rolling hash of \"hello\" (wrapping on purpose) = {hash_val}");

    println!("\n== 6. usize underflow and grid neighbours ==");
    let i: usize = 0;
    println!("  0usize.checked_sub(1)    = {:?}", i.checked_sub(1));
    println!("  0usize.saturating_sub(1) = {}", i.saturating_sub(1));
    println!("  3usize.abs_diff(7)       = {}", 3usize.abs_diff(7));
    let (rows, cols) = (3usize, 4usize);
    let (r, c) = (0usize, 3usize);
    let mut around = Vec::new();
    for (dr, dc) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
        let nr = r as i32 + dr;
        let nc = c as i32 + dc;
        if nr >= 0 && nr < rows as i32 && nc >= 0 && nc < cols as i32 {
            around.push((nr as usize, nc as usize));
        }
    }
    println!("  neighbours of ({r}, {c}) in a {rows}x{cols} grid: {around:?}");
}
