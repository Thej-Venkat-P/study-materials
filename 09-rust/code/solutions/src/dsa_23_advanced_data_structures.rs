//! DSA lesson 23 — Advanced data structures (reference solutions).
//!
//! The lesson is `08-dsa/23_advanced_data_structures.ipynb`; its "In Rust" section explains them.
//! Run the tests with `cargo test -p solutions dsa_23` (from `09-rust/code`).

#![allow(clippy::ptr_arg)]
// LeetCode hands us owned `Vec`s; we keep its exact signatures
// `k & k.wrapping_neg()` compiles on every judge's Rust version; Rust 1.97+ also has `isolate_lowest_one()`.
#![allow(clippy::manual_isolate_lowest_one)]

use std::collections::BTreeMap;

pub struct Solution;

/// LeetCode 307 — Range Sum Query - Mutable, with a bottom-up segment tree.
pub struct NumArray {
    n: usize,
    tree: Vec<i32>, // leaves in n..2n; node i has the children 2i and 2i + 1
}

impl NumArray {
    pub fn new(nums: Vec<i32>) -> Self {
        let n = nums.len();
        let mut tree = vec![0; n];
        tree.extend(nums);
        for i in (1..n).rev() {
            tree[i] = tree[2 * i] + tree[2 * i + 1];
        }
        NumArray { n, tree }
    }

    /// Sets element `index` to `val`: rewrites the leaf and its ancestors.
    pub fn update(&mut self, index: i32, val: i32) {
        let mut p = index as usize + self.n;
        self.tree[p] = val;
        while p > 1 {
            p /= 2;
            self.tree[p] = self.tree[2 * p] + self.tree[2 * p + 1];
        }
    }

    /// Sum of the elements `left..=right`.
    pub fn sum_range(&self, left: i32, right: i32) -> i32 {
        let (mut l, mut r) = (left as usize + self.n, right as usize + self.n + 1); // half-open
        let mut sum = 0;
        while l < r {
            if l & 1 == 1 {
                sum += self.tree[l]; // l is a right child: its parent would cover too much
                l += 1;
            }
            if r & 1 == 1 {
                r -= 1;
                sum += self.tree[r];
            }
            l /= 2;
            r /= 2;
        }
        sum
    }
}

/// LeetCode 729 — My Calendar I: a sorted map from start to end.
#[derive(Default)]
pub struct MyCalendar {
    bookings: BTreeMap<i32, i32>,
}

impl MyCalendar {
    pub fn new() -> Self {
        Self::default()
    }

    /// Books the half-open interval `start..end` unless it overlaps an earlier booking.
    pub fn book(&mut self, start: i32, end: i32) -> bool {
        // Only the last booking that starts before `end` can overlap.
        if let Some((_, &last_end)) = self.bookings.range(..end).next_back()
            && last_end > start
        {
            return false;
        }
        self.bookings.insert(start, end);
        true
    }
}

/// Range minimum on data that never changes: O(n log n) to build, O(1) per query.
pub struct SparseTable {
    rows: Vec<Vec<i32>>, // rows[j][i] = minimum of the 2^j elements starting at i
}

impl SparseTable {
    pub fn new(nums: Vec<i32>) -> Self {
        let mut rows = vec![nums];
        let mut half = 1;
        while 2 * half <= rows[0].len() {
            let prev = &rows[rows.len() - 1];
            // zip stops at the shorter side: exactly the starts where 2 * half elements fit
            let next = prev
                .iter()
                .zip(&prev[half..])
                .map(|(&a, &b)| a.min(b))
                .collect();
            rows.push(next);
            half *= 2;
        }
        SparseTable { rows }
    }

    /// Minimum of the elements `left..=right` (needs `left <= right`).
    pub fn range_min(&self, left: usize, right: usize) -> i32 {
        let j = (right - left + 1).ilog2() as usize; // largest power of two that fits
        let row = &self.rows[j];
        row[left].min(row[right + 1 - (1 << j)]) // two blocks that may overlap
    }
}

impl Solution {
    /// LeetCode 1649 — Create Sorted Array through Instructions: a Fenwick tree of counts.
    pub fn create_sorted_array(instructions: Vec<i32>) -> i32 {
        let top = instructions.iter().copied().max().unwrap_or(0) as usize;
        let mut tree = vec![0i64; top + 1]; // tree[k] counts the values in one block ending at k
        let mut cost = 0i64;
        for (inserted, &x) in instructions.iter().enumerate() {
            let count_up_to = |mut k: usize| {
                let mut sum = 0;
                while k > 0 {
                    sum += tree[k];
                    k &= k - 1; // drop the lowest set bit
                }
                sum
            };
            let smaller = count_up_to(x as usize - 1);
            let larger = inserted as i64 - count_up_to(x as usize);
            cost += smaller.min(larger);
            let mut k = x as usize;
            while k <= top {
                tree[k] += 1;
                k += k & k.wrapping_neg(); // the next block that contains k
            }
        }
        (cost % 1_000_000_007) as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn num_array_cases() {
        let mut a = NumArray::new(vec![1, 3, 5]);
        assert_eq!(a.sum_range(0, 2), 9);
        a.update(1, 2);
        assert_eq!(a.sum_range(0, 2), 8);
        assert_eq!(a.sum_range(1, 1), 2);
        let b = NumArray::new(vec![5, 3, 7, 9, 6, 4, 1, 2]);
        assert_eq!(b.sum_range(2, 6), 27);
        assert_eq!(NumArray::new(vec![-4]).sum_range(0, 0), -4);
    }

    #[test]
    fn my_calendar_cases() {
        let mut c = MyCalendar::new();
        assert!(c.book(10, 20));
        assert!(!c.book(15, 25));
        assert!(c.book(20, 30)); // touching is allowed: the intervals are half-open
        assert!(!c.book(5, 40));
        assert!(c.book(5, 10));
    }

    #[test]
    fn sparse_table_cases() {
        let nums = vec![5, 3, 7, 9, 6, 4, 1, 2];
        let table = SparseTable::new(nums.clone());
        for left in 0..nums.len() {
            for right in left..nums.len() {
                let expected = *nums[left..=right].iter().min().unwrap();
                assert_eq!(table.range_min(left, right), expected);
            }
        }
        assert_eq!(SparseTable::new(vec![8]).range_min(0, 0), 8);
    }

    #[test]
    fn create_sorted_array_cases() {
        assert_eq!(Solution::create_sorted_array(vec![1, 5, 6, 2]), 1);
        assert_eq!(Solution::create_sorted_array(vec![1, 2, 3, 6, 5, 4]), 3);
        assert_eq!(
            Solution::create_sorted_array(vec![1, 3, 3, 3, 2, 4, 2, 1, 2]),
            4
        );
        assert_eq!(Solution::create_sorted_array(vec![7]), 0);
    }
}
