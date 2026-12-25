//! DSA lesson 13 — Heaps and priority queues (exercises).
//!
//! The lesson is `08-dsa/13_heaps_and_priority_queues.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! Run the tests with `cargo test -p exercises dsa_13` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures
#![allow(unused_imports)] // `VecDeque` is for `least_interval`

use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, VecDeque};

pub struct Solution;

/// The next unread element of one sorted row. Order it so that the SMALLEST `val` is the "greatest"
/// `Head`: `BinaryHeap` pops the greatest item, so this turns it into a min-heap.
#[derive(Debug, PartialEq, Eq)]
pub struct Head {
    pub val: i32,
    pub row: usize,
    pub col: usize,
}

impl Ord for Head {
    fn cmp(&self, other: &Self) -> Ordering {
        todo!("compare the tuples (val, row, col), with `other` on the left to reverse the order")
    }
}

impl PartialOrd for Head {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Solution {
    /// LeetCode 215 — Kth Largest Element in an Array: a min-heap of the k largest so far.
    pub fn find_kth_largest(nums: Vec<i32>, k: i32) -> i32 {
        todo!(
            "push Reverse(x); when len > k, pop the smallest; the answer is on top (peek, then .0)"
        )
    }

    /// LeetCode 973 — K Closest Points to Origin: a max-heap (by distance) of the k closest so far.
    pub fn k_closest(points: Vec<Vec<i32>>, k: i32) -> Vec<Vec<i32>> {
        todo!(
            "heap of (squared distance as i64, index); pop the farthest when len > k; map indexes back to points"
        )
    }

    /// LeetCode 378 — Kth Smallest Element in a Sorted Matrix: a k-way merge of the sorted rows.
    pub fn kth_smallest(matrix: Vec<Vec<i32>>, k: i32) -> i32 {
        todo!(
            "start with every row's first element as a Head; k - 1 times: pop one, push the next element of its row"
        )
    }

    /// LeetCode 621 — Task Scheduler: run the most frequent ready task; the others cool in a queue.
    pub fn least_interval(tasks: Vec<char>, n: i32) -> i32 {
        todo!(
            "BinaryHeap of remaining counts + VecDeque of (runs left, time it is ready); one loop round = one time slot"
        )
    }
}

/// LeetCode 295 — Find Median from Data Stream: two heaps that meet in the middle.
#[derive(Default)]
pub struct MedianFinder {
    low: BinaryHeap<i32>, // max-heap: the smaller half, its largest value on top
    high: BinaryHeap<Reverse<i32>>, // min-heap: the larger half, its smallest value on top
}

impl MedianFinder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_num(&mut self, num: i32) {
        todo!("push to low, move low's top to high, and move one back if high became larger")
    }

    pub fn find_median(&self) -> f64 {
        todo!("equal sizes: the mean of both tops; otherwise low's top")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_kth_largest_cases() {
        assert_eq!(Solution::find_kth_largest(vec![3, 2, 1, 5, 6, 4], 2), 5);
        assert_eq!(
            Solution::find_kth_largest(vec![3, 2, 3, 1, 2, 4, 5, 5, 6], 4),
            4
        );
        assert_eq!(Solution::find_kth_largest(vec![7], 1), 7);
        assert_eq!(Solution::find_kth_largest(vec![-1, -5, -3], 3), -5);
    }

    #[test]
    fn k_closest_cases() {
        let sorted = |mut v: Vec<Vec<i32>>| {
            v.sort(); // any order is accepted
            v
        };
        let got = Solution::k_closest(vec![vec![1, 3], vec![-2, 2]], 1);
        assert_eq!(got, vec![vec![-2, 2]]);
        let got = Solution::k_closest(vec![vec![3, 3], vec![5, -1], vec![-2, 4]], 2);
        assert_eq!(sorted(got), vec![vec![-2, 4], vec![3, 3]]);
        // 50 000² + 50 000² overflows i32
        let got = Solution::k_closest(vec![vec![50_000, 50_000], vec![0, 1]], 1);
        assert_eq!(got, vec![vec![0, 1]]);
    }

    #[test]
    fn kth_smallest_cases() {
        let matrix = vec![vec![1, 5, 9], vec![10, 11, 13], vec![12, 13, 15]];
        assert_eq!(Solution::kth_smallest(matrix.clone(), 1), 1);
        assert_eq!(Solution::kth_smallest(matrix.clone(), 8), 13);
        assert_eq!(Solution::kth_smallest(matrix, 9), 15);
        assert_eq!(Solution::kth_smallest(vec![vec![-5]], 1), -5);
    }

    #[test]
    fn least_interval_cases() {
        let tasks = |s: &str| s.chars().collect::<Vec<char>>();
        assert_eq!(Solution::least_interval(tasks("AAABBB"), 2), 8);
        assert_eq!(Solution::least_interval(tasks("AAABBB"), 0), 6);
        assert_eq!(Solution::least_interval(tasks("ACABDB"), 1), 6);
        assert_eq!(Solution::least_interval(tasks("AAAAAABCDEFG"), 2), 16);
        assert_eq!(Solution::least_interval(tasks("A"), 50), 1);
    }

    #[test]
    fn median_finder_cases() {
        let mut finder = MedianFinder::new();
        let mut medians = Vec::new();
        for x in [5, 15, 1, 3, 8] {
            finder.add_num(x);
            medians.push(finder.find_median());
        }
        assert_eq!(medians, vec![5.0, 10.0, 5.0, 4.0, 5.0]);
        let mut finder = MedianFinder::new();
        finder.add_num(-1);
        finder.add_num(-2);
        assert_eq!(finder.find_median(), -1.5);
    }
}
