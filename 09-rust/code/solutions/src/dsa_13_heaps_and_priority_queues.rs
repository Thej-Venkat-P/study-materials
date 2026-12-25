//! DSA lesson 13 — Heaps and priority queues (reference solutions).
//!
//! The lesson is `08-dsa/13_heaps_and_priority_queues.ipynb`; its "In Rust" section shows these functions.
//! Run the tests with `cargo test -p solutions dsa_13` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, VecDeque};

pub struct Solution;

/// The next unread element of one sorted row. Ordered so that the SMALLEST `val` is the "greatest"
/// `Head`: `BinaryHeap` pops the greatest item, so this turns it into a min-heap.
#[derive(Debug, PartialEq, Eq)]
pub struct Head {
    pub val: i32,
    pub row: usize,
    pub col: usize,
}

impl Ord for Head {
    fn cmp(&self, other: &Self) -> Ordering {
        // `other` first = reversed; row and col break ties so that Ord agrees with Eq
        (other.val, other.row, other.col).cmp(&(self.val, self.row, self.col))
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
        let k = k as usize;
        let mut heap = BinaryHeap::with_capacity(k + 1);
        for x in nums {
            heap.push(Reverse(x)); // Reverse flips the order: the smallest kept value is on top
            if heap.len() > k {
                heap.pop(); // the smallest of k + 1 values can't be among the k largest
            }
        }
        heap.peek().expect("1 <= k <= nums.len()").0
    }

    /// LeetCode 973 — K Closest Points to Origin: a max-heap (by distance) of the k closest so far.
    pub fn k_closest(points: Vec<Vec<i32>>, k: i32) -> Vec<Vec<i32>> {
        let k = k as usize;
        let mut heap = BinaryHeap::with_capacity(k + 1); // max-heap: the farthest kept point on top
        for (i, p) in points.iter().enumerate() {
            let (x, y) = (p[0] as i64, p[1] as i64); // squares can overflow i32
            heap.push((x * x + y * y, i));
            if heap.len() > k {
                heap.pop();
            }
        }
        heap.into_iter().map(|(_, i)| points[i].clone()).collect()
    }

    /// LeetCode 378 — Kth Smallest Element in a Sorted Matrix: a k-way merge of the sorted rows.
    pub fn kth_smallest(matrix: Vec<Vec<i32>>, k: i32) -> i32 {
        let first = |(row, r): (usize, &Vec<i32>)| Head {
            val: r[0],
            row,
            col: 0,
        };
        let mut heap: BinaryHeap<Head> = matrix.iter().enumerate().map(first).collect();
        for _ in 1..k {
            let Head { row, col, .. } = heap.pop().expect("k <= number of elements");
            if let Some(&val) = matrix[row].get(col + 1) {
                heap.push(Head {
                    val,
                    row,
                    col: col + 1,
                }); // the same row's next element
            }
        }
        heap.peek().expect("k <= number of elements").val
    }

    /// LeetCode 621 — Task Scheduler: run the most frequent ready task; the others cool in a queue.
    pub fn least_interval(tasks: Vec<char>, n: i32) -> i32 {
        let mut counts = [0; 26];
        for t in tasks {
            counts[(t as u8 - b'A') as usize] += 1;
        }
        let mut ready: BinaryHeap<i32> = counts.into_iter().filter(|&c| c > 0).collect();
        let mut cooling: VecDeque<(i32, i32)> = VecDeque::new(); // (runs left, time it is ready)
        let mut time = 0;
        while !ready.is_empty() || !cooling.is_empty() {
            while let Some(&(left, at)) = cooling.front()
                && at <= time
            {
                cooling.pop_front();
                ready.push(left); // its cooldown is over
            }
            if let Some(left) = ready.pop()
                && left > 1
            {
                cooling.push_back((left - 1, time + n + 1));
            }
            time += 1; // one slot passes, idle or not
        }
        time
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
        self.low.push(num);
        if let Some(top) = self.low.pop() {
            self.high.push(Reverse(top)); // the largest small value moves up
        }
        if self.high.len() > self.low.len()
            && let Some(Reverse(x)) = self.high.pop()
        {
            self.low.push(x); // keep low the same size as high, or one larger
        }
    }

    pub fn find_median(&self) -> f64 {
        let low = *self.low.peek().expect("add_num is called first") as f64;
        match self.high.peek() {
            Some(&Reverse(high)) if self.low.len() == self.high.len() => (low + high as f64) / 2.0,
            _ => low, // odd count: the extra value is on top of low
        }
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
