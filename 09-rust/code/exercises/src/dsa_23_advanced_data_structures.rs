//! DSA lesson 23 — Advanced data structures (exercises).
//!
//! The lesson is `08-dsa/23_advanced_data_structures.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! Run the tests with `cargo test -p exercises dsa_23` (from `09-rust/code`).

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
        todo!(
            "n slots for the inner nodes, then the leaves; fill i = n-1 down to 1 from 2i and 2i + 1"
        )
    }

    /// Sets element `index` to `val`: rewrites the leaf and its ancestors.
    pub fn update(&mut self, index: i32, val: i32) {
        todo!("write the leaf at index + n, then recompute every ancestor p /= 2")
    }

    /// Sum of the elements `left..=right`.
    pub fn sum_range(&self, left: i32, right: i32) -> i32 {
        todo!("climb from both ends; take tree[l] if l is odd, tree[r - 1] if r is odd")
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
        todo!("bookings.range(..end).next_back() is the only possible conflict")
    }
}

/// Range minimum on data that never changes: O(n log n) to build, O(1) per query.
pub struct SparseTable {
    rows: Vec<Vec<i32>>, // rows[j][i] = minimum of the 2^j elements starting at i
}

impl SparseTable {
    pub fn new(nums: Vec<i32>) -> Self {
        todo!("row j from row j - 1: the minimum of two blocks that are 2^(j-1) apart")
    }

    /// Minimum of the elements `left..=right` (needs `left <= right`).
    pub fn range_min(&self, left: usize, right: usize) -> i32 {
        todo!("the largest power of two that fits, one block from each end")
    }
}

impl Solution {
    /// LeetCode 1649 — Create Sorted Array through Instructions: a Fenwick tree of counts.
    pub fn create_sorted_array(instructions: Vec<i32>) -> i32 {
        todo!(
            "Fenwick tree over the values: count the smaller and the larger ones before inserting"
        )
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
