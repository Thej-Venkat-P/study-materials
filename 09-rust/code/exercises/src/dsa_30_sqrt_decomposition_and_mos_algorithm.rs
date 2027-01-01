//! DSA lesson 30 — Square-root decomposition and Mo's algorithm (exercises).
//!
//! The lesson is `08-dsa/30_sqrt_decomposition_and_mos_algorithm.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! Run the tests with `cargo test -p exercises dsa_30` (from `09-rust/code`).

#![allow(clippy::ptr_arg)]
// LeetCode hands us owned `Vec`s; we keep its exact signatures
// `k & k.wrapping_neg()` compiles on every judge's Rust version; Rust 1.97+ also has `isolate_lowest_one()`.
#![allow(clippy::manual_isolate_lowest_one)]

use std::cmp::Reverse;
use std::collections::HashMap;

pub struct Solution;

/// Values that can change, and "how many values in l..=r are at most x?". Each block keeps a sorted copy.
pub struct SortedBlocks {
    nums: Vec<i32>,
    size: usize,
    sorted: Vec<Vec<i32>>,
}

impl SortedBlocks {
    pub fn new(nums: Vec<i32>) -> Self {
        let size = nums.len().isqrt().max(1);
        let mut sorted: Vec<Vec<i32>> = nums.chunks(size).map(|block| block.to_vec()).collect();
        sorted.iter_mut().for_each(|block| block.sort_unstable());
        SortedBlocks { nums, size, sorted }
    }

    pub fn set(&mut self, i: usize, value: i32) {
        todo!(
            "replace the value in nums; remove the old and insert the new value in the sorted copy of its block (partition_point)"
        )
    }

    pub fn count_at_most(&self, l: usize, r: usize, x: i32) -> usize {
        todo!(
            "same block: count one by one; else the two edge blocks one by one, and partition_point in each block between them"
        )
    }
}

/// Mo's order: the queries (l, r) sorted by the block of l, then by r (up and down in turns).
pub fn mo_order(n: usize, queries: &[(usize, usize)]) -> Vec<usize> {
    todo!(
        "sort the query numbers by (l / size, r), where every second block takes r in falling order; size = n / sqrt(q)"
    )
}

/// How many different values does each range hold? Mo's algorithm.
pub fn distinct_by_mo(nums: &[usize], queries: &[(usize, usize)]) -> Vec<usize> {
    todo!(
        "go through mo_order; first grow the window on both sides, then shrink it; `different` changes when a count becomes 1 or 0"
    )
}

/// The same question, with the queries sorted by their right end and a Fenwick tree of "last seen" marks.
pub fn distinct_by_end(nums: &[usize], queries: &[(usize, usize)]) -> Vec<usize> {
    todo!(
        "sort the queries by r; mark only the last place of each value; the answer is the number of marks in l..=r"
    )
}

/// LeetCode 2080 — Range Frequency Queries: the sorted places of every value.
pub struct RangeFreqQuery {
    places: HashMap<i32, Vec<i32>>,
}

impl RangeFreqQuery {
    pub fn new(arr: Vec<i32>) -> Self {
        let mut places: HashMap<i32, Vec<i32>> = HashMap::new();
        for (i, value) in arr.into_iter().enumerate() {
            places.entry(value).or_default().push(i as i32);
        }
        RangeFreqQuery { places }
    }

    pub fn query(&self, left: i32, right: i32, value: i32) -> i32 {
        todo!("two binary searches in the sorted places of the value")
    }
}

impl Solution {
    /// LeetCode 3636 — Threshold Majority Queries: the most frequent value of every block range, prepared.
    pub fn subarray_majority(nums: Vec<i32>, queries: Vec<Vec<i32>>) -> Vec<i32> {
        todo!(
            "table[a][b] = best (count, Reverse(value)) of the blocks a..=b; then test every value at the two edges with its frequency in the whole range"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Small deterministic random numbers (a linear congruential generator).
    struct Random(u64);

    impl Random {
        fn below(&mut self, n: usize) -> usize {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
            (self.0 >> 33) as usize % n
        }

        fn range(&mut self, n: usize) -> (usize, usize) {
            let (a, b) = (self.below(n), self.below(n));
            (a.min(b), a.max(b))
        }
    }

    #[test]
    fn sorted_blocks_match_counting() {
        let mut rng = Random(42);
        for n in [1, 2, 17, 100] {
            let mut nums: Vec<i32> = (0..n).map(|_| rng.below(20) as i32).collect();
            let mut blocks = SortedBlocks::new(nums.clone());
            for _ in 0..500 {
                let (i, value) = (rng.below(n), rng.below(20) as i32);
                nums[i] = value;
                blocks.set(i, value);
                let ((l, r), x) = (rng.range(n), rng.below(22) as i32 - 1);
                let expected = nums[l..=r].iter().filter(|&&v| v <= x).count();
                assert_eq!(blocks.count_at_most(l, r, x), expected);
            }
        }
    }

    #[test]
    fn distinct_matches_sets() {
        let mut rng = Random(7);
        for (n, q) in [(1, 3), (30, 200), (300, 300), (300, 5)] {
            let nums: Vec<usize> = (0..n).map(|_| rng.below(25)).collect();
            let queries: Vec<(usize, usize)> = (0..q).map(|_| rng.range(n)).collect();
            let expected: Vec<usize> = queries
                .iter()
                .map(|&(l, r)| nums[l..=r].iter().collect::<HashSet<_>>().len())
                .collect();
            assert_eq!(distinct_by_mo(&nums, &queries), expected);
            assert_eq!(distinct_by_end(&nums, &queries), expected);
        }
    }

    #[test]
    fn mo_order_moves_little() {
        let mut rng = Random(3);
        let queries: Vec<(usize, usize)> = (0..2000).map(|_| rng.range(2000)).collect();
        let order = mo_order(2000, &queries);
        let moves: usize = order
            .windows(2)
            .map(|w| {
                let ((a, b), (c, d)) = (queries[w[0]], queries[w[1]]);
                a.abs_diff(c) + b.abs_diff(d)
            })
            .sum();
        assert!(moves < 2 * 2000 * 2000usize.isqrt()); // 2 · n · √q
        let mut all = order;
        all.sort_unstable();
        assert!(all.into_iter().eq(0..2000)); // every query exactly once
    }

    #[test]
    fn range_freq_cases() {
        let f = RangeFreqQuery::new(vec![12, 33, 4, 56, 22, 2, 34, 33, 22, 12, 34, 56]);
        assert_eq!(f.query(1, 2, 4), 1);
        assert_eq!(f.query(0, 11, 33), 2);
        assert_eq!(f.query(0, 11, 99), 0);
    }

    #[test]
    fn subarray_majority_cases() {
        let queries = vec![vec![0, 5, 4], vec![0, 3, 3], vec![2, 3, 2]];
        let nums = vec![1, 1, 2, 2, 1, 1];
        assert_eq!(Solution::subarray_majority(nums, queries), [1, -1, 2]);
        let queries = vec![vec![0, 6, 4], vec![1, 5, 2], vec![2, 4, 1], vec![3, 3, 1]];
        let nums = vec![3, 2, 3, 2, 3, 2, 3];
        assert_eq!(Solution::subarray_majority(nums, queries), [3, 2, 3, 2]);
    }

    #[test]
    fn subarray_majority_matches_counting() {
        let mut rng = Random(11);
        for n in [1, 5, 40, 90] {
            let nums: Vec<i32> = (0..n).map(|_| 1 + rng.below(6) as i32).collect();
            let queries: Vec<Vec<i32>> = (0..300)
                .map(|_| (rng.range(n), rng.below(12) as i32))
                .map(|((l, r), t)| vec![l as i32, r as i32, (1 + t).min((r - l) as i32 + 1)])
                .collect();
            let slow = |q: &Vec<i32>| {
                let part = &nums[q[0] as usize..=q[1] as usize];
                let count = |v: i32| part.iter().filter(|&&x| x == v).count() as i32;
                let best = (1..=6).rev().max_by_key(|&v| count(v)).unwrap(); // ties: the last, smallest
                if count(best) >= q[2] { best } else { -1 }
            };
            let expected: Vec<i32> = queries.iter().map(slow).collect();
            assert_eq!(Solution::subarray_majority(nums.clone(), queries), expected);
        }
    }
}
