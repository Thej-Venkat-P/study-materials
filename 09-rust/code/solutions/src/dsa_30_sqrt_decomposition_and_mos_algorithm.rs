//! DSA lesson 30 — Square-root decomposition and Mo's algorithm (reference solutions).
//!
//! The lesson is `08-dsa/30_sqrt_decomposition_and_mos_algorithm.ipynb`; its "In Rust" section explains them.
//! Run the tests with `cargo test -p solutions dsa_30` (from `09-rust/code`).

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
        let old = std::mem::replace(&mut self.nums[i], value);
        let block = &mut self.sorted[i / self.size];
        block.remove(block.partition_point(|&v| v < old));
        block.insert(block.partition_point(|&v| v < value), value);
    }

    pub fn count_at_most(&self, l: usize, r: usize, x: i32) -> usize {
        let single =
            |from: usize, to: usize| self.nums[from..to].iter().filter(|&&v| v <= x).count();
        let (first, last) = (l / self.size, r / self.size);
        if first == last {
            return single(l, r + 1);
        }
        let whole = self.sorted[first + 1..last].iter();
        single(l, (first + 1) * self.size)
            + whole.map(|b| b.partition_point(|&v| v <= x)).sum::<usize>()
            + single(last * self.size, r + 1)
    }
}

/// Mo's order: the queries (l, r) sorted by the block of l, then by r (up and down in turns).
pub fn mo_order(n: usize, queries: &[(usize, usize)]) -> Vec<usize> {
    let size = (n / queries.len().isqrt().max(1)).max(1);
    let mut order: Vec<usize> = (0..queries.len()).collect();
    order.sort_by_key(|&q| {
        let (l, r) = queries[q];
        let block = l / size;
        (block, if block.is_multiple_of(2) { r } else { n - r })
    });
    order
}

/// How many different values does each range hold? Mo's algorithm.
pub fn distinct_by_mo(nums: &[usize], queries: &[(usize, usize)]) -> Vec<usize> {
    let mut count = vec![0; nums.iter().max().map_or(0, |m| m + 1)];
    let (mut left, mut right, mut different) = (0, 0, 0); // the window is left..right (half-open)
    let mut answers = vec![0; queries.len()];
    for q in mo_order(nums.len(), queries) {
        let (l, r) = (queries[q].0, queries[q].1 + 1);
        // first grow, then shrink: the window never becomes negative
        while left > l {
            left -= 1;
            count[nums[left]] += 1;
            different += (count[nums[left]] == 1) as usize;
        }
        while right < r {
            count[nums[right]] += 1;
            different += (count[nums[right]] == 1) as usize;
            right += 1;
        }
        while left < l {
            count[nums[left]] -= 1;
            different -= (count[nums[left]] == 0) as usize;
            left += 1;
        }
        while right > r {
            right -= 1;
            count[nums[right]] -= 1;
            different -= (count[nums[right]] == 0) as usize;
        }
        answers[q] = different;
    }
    answers
}

/// The same question, with the queries sorted by their right end and a Fenwick tree of "last seen" marks.
pub fn distinct_by_end(nums: &[usize], queries: &[(usize, usize)]) -> Vec<usize> {
    let mut by_end: Vec<usize> = (0..queries.len()).collect();
    by_end.sort_by_key(|&q| queries[q].1);
    let mut tree = vec![0i32; nums.len() + 1];
    let add = |tree: &mut Vec<i32>, i: usize, delta: i32| {
        let mut k = i + 1;
        while k < tree.len() {
            tree[k] += delta;
            k += k & k.wrapping_neg();
        }
    };
    let prefix = |tree: &Vec<i32>, mut k: usize| {
        let mut total = 0;
        while k > 0 {
            total += tree[k];
            k &= k - 1;
        }
        total
    };
    let (mut last, mut next) = (HashMap::new(), 0);
    let mut answers = vec![0; queries.len()];
    for q in by_end {
        let (l, r) = queries[q];
        while next <= r {
            if let Some(before) = last.insert(nums[next], next) {
                add(&mut tree, before, -1); // only the last place of each value is marked
            }
            add(&mut tree, next, 1);
            next += 1;
        }
        answers[q] = (prefix(&tree, r + 1) - prefix(&tree, l)) as usize;
    }
    answers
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
        self.places.get(&value).map_or(0, |p| {
            (p.partition_point(|&i| i <= right) - p.partition_point(|&i| i < left)) as i32
        })
    }
}

impl Solution {
    /// LeetCode 3636 — Threshold Majority Queries: the most frequent value of every block range, prepared.
    pub fn subarray_majority(nums: Vec<i32>, queries: Vec<Vec<i32>>) -> Vec<i32> {
        let size = nums.len().isqrt().max(1);
        let blocks = nums.len() / size; // complete blocks only
        let frequency = RangeFreqQuery::new(nums.clone());
        // table[a][b] = (count, smallest value first) for the blocks a..=b
        let mut table = vec![vec![(0, Reverse(0)); blocks]; blocks];
        for (a, row) in table.iter_mut().enumerate() {
            let (mut count, mut best) = (HashMap::new(), (0, Reverse(0)));
            for (i, &x) in nums.iter().enumerate().take(blocks * size).skip(a * size) {
                let c = count.entry(x).or_insert(0);
                *c += 1;
                best = best.max((*c, Reverse(x)));
                if (i + 1) % size == 0 {
                    row[i / size] = best;
                }
            }
        }
        let answer = |q: &Vec<i32>| {
            let (l, r) = (q[0] as usize, q[1] as usize);
            let (first, end) = (l.div_ceil(size), (r + 1) / size); // complete blocks first..end
            let (mut best, mut edges) = ((0, Reverse(0)), (l..r + 1, 0..0));
            if first < end {
                best = table[first][end - 1];
                edges = (l..first * size, end * size..r + 1);
            }
            for i in edges.0.chain(edges.1) {
                best = best.max((frequency.query(q[0], q[1], nums[i]), Reverse(nums[i])));
            }
            if best.0 >= q[2] { best.1.0 } else { -1 }
        };
        queries.iter().map(answer).collect()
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
