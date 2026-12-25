//! DSA lesson 04 — Two pointers (exercises).
//!
//! Lesson: `08-dsa/04_two_pointers.ipynb` ("In Rust" box). Replace each `todo!()` and run
//! `cargo test -p exercises dsa_04` from `09-rust/code`. Solutions: `solutions/src/dsa_04_two_pointers.rs`.

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

#[allow(unused_imports)] // handy for the three-way comparisons
use std::cmp::Ordering;

pub struct Solution;

impl Solution {
    /// LeetCode 167 — Two Sum II: opposite ends on a sorted array, 1-based answer.
    pub fn two_sum(numbers: Vec<i32>, target: i32) -> Vec<i32> {
        todo!(
            "left = 0, right = len - 1; too small → left += 1, too big → right -= 1; answer is 1-based"
        )
    }

    /// LeetCode 15 — 3Sum: sort, fix the first value, opposite ends on the rest; O(n²).
    pub fn three_sum(mut nums: Vec<i32>) -> Vec<Vec<i32>> {
        todo!(
            "sort; for each i (skip repeats) run opposite ends on i+1..n; skip repeated second values"
        )
    }

    /// LeetCode 11 — Container With Most Water: move the shorter line inward; O(n).
    pub fn max_area(height: Vec<i32>) -> i32 {
        todo!("opposite ends; record width × shorter height, then move the shorter line inward")
    }

    /// LeetCode 75 — Sort Colors: Dutch national flag with an EXCLUSIVE `high`.
    pub fn sort_colors(nums: &mut Vec<i32>) {
        todo!(
            "low, mid and an exclusive high = len; 0 → swap(low, mid), 1 → mid += 1, 2 → high -= 1 then swap(mid, high)"
        )
    }

    /// LeetCode 42 — Trapping Rain Water: opposite ends with running maxima; O(n), O(1) space.
    pub fn trap(height: Vec<i32>) -> i32 {
        todo!("opposite ends with left_max/right_max; settle the side whose current bar is lower")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_sum_sorted_cases() {
        assert_eq!(Solution::two_sum(vec![2, 7, 11, 15], 9), vec![1, 2]);
        assert_eq!(Solution::two_sum(vec![2, 3, 4], 6), vec![1, 3]);
        assert_eq!(Solution::two_sum(vec![-1, 0], -1), vec![1, 2]);
        let nums = vec![1, 4, 6, 7, 9, 12, 15, 18, 21, 25];
        assert_eq!(Solution::two_sum(nums, 24), vec![3, 8]);
    }

    #[test]
    fn three_sum_cases() {
        let sorted = |mut v: Vec<Vec<i32>>| {
            v.sort();
            v
        };
        let got = sorted(Solution::three_sum(vec![-1, 0, 1, 2, -1, -4]));
        assert_eq!(got, vec![vec![-1, -1, 2], vec![-1, 0, 1]]);
        assert!(Solution::three_sum(vec![0, 1, 1]).is_empty());
        assert_eq!(Solution::three_sum(vec![0, 0, 0]), vec![vec![0, 0, 0]]);
        assert_eq!(
            Solution::three_sum(vec![-2, 0, 0, 2, 2]),
            vec![vec![-2, 0, 2]]
        );
        assert!(Solution::three_sum(vec![]).is_empty());
    }

    #[test]
    fn max_area_cases() {
        assert_eq!(Solution::max_area(vec![1, 8, 6, 2, 5, 4, 8, 3, 7]), 49);
        assert_eq!(Solution::max_area(vec![1, 1]), 1);
        assert_eq!(Solution::max_area(vec![4, 3, 2, 1, 4]), 16);
        assert_eq!(Solution::max_area(vec![1, 2, 1]), 2);
    }

    #[test]
    fn sort_colors_cases() {
        let cases = [
            (vec![2, 0, 2, 1, 1, 0], vec![0, 0, 1, 1, 2, 2]),
            (vec![2, 0, 1], vec![0, 1, 2]),
            (vec![], vec![]),
            (vec![1], vec![1]),
            (vec![2, 2, 0, 0], vec![0, 0, 2, 2]),
        ];
        for (mut nums, want) in cases {
            Solution::sort_colors(&mut nums);
            assert_eq!(nums, want);
        }
    }

    #[test]
    fn trap_cases() {
        assert_eq!(Solution::trap(vec![0, 1, 0, 2, 1, 0, 1, 3, 2, 1, 2, 1]), 6);
        assert_eq!(Solution::trap(vec![4, 2, 0, 3, 2, 5]), 9);
        assert_eq!(Solution::trap(vec![]), 0);
        assert_eq!(Solution::trap(vec![3]), 0);
        assert_eq!(Solution::trap(vec![1, 2, 3]), 0);
    }
}
