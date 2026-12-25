//! DSA lesson 02 — Arrays and prefix sums (exercises).
//!
//! Lesson: `08-dsa/02_arrays_and_prefix_sums.ipynb` ("In Rust" box). Replace each `todo!()` and run
//! `cargo test -p exercises dsa_02` from `09-rust/code`. Solutions: `solutions/src/dsa_02_arrays_and_prefix_sums.rs`.

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

#[allow(unused_imports)] // you will need it for `subarray_sum`
use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /// LeetCode 238 — Product of Array Except Self: prefix × suffix products, O(n), no division.
    pub fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
        todo!(
            "first pass: out[i] = product of everything left of i; second pass (reversed): multiply by a running right product"
        )
    }

    /// LeetCode 560 — Subarray Sum Equals K: prefix sums + a map of counts, O(n).
    pub fn subarray_sum(nums: Vec<i32>, k: i32) -> i32 {
        todo!(
            "HashMap<i64, i32> of prefix-sum counts, starting with the empty prefix (0 → 1); look up prefix - k before inserting prefix"
        )
    }

    /// LeetCode 1109 — Corporate Flight Bookings: difference array, O(n + bookings).
    pub fn corp_flight_bookings(bookings: Vec<Vec<i32>>, n: i32) -> Vec<i32> {
        todo!(
            "diff of length n + 1: diff[first - 1] += seats, diff[last] -= seats; then running totals"
        )
    }

    /// LeetCode 53 — Maximum Subarray (Kadane): O(n) time, O(1) space.
    pub fn max_sub_array(nums: Vec<i32>) -> i32 {
        todo!("Kadane: cur = max(x, cur + x), best = max(best, cur); start both at nums[0]")
    }

    /// LeetCode 8 — String to Integer (atoi): scan with an index, clamp to the i32 range.
    pub fn my_atoi(s: String) -> i32 {
        todo!(
            "skip spaces, optional sign, digits accumulated in i64; stop once past i32::MAX + 1; clamp"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_except_self_cases() {
        assert_eq!(
            Solution::product_except_self(vec![1, 2, 3, 4]),
            vec![24, 12, 8, 6]
        );
        assert_eq!(
            Solution::product_except_self(vec![-1, 1, 0, -3, 3]),
            vec![0, 0, 9, 0, 0]
        );
        assert_eq!(Solution::product_except_self(vec![2, 3]), vec![3, 2]);
    }

    #[test]
    fn subarray_sum_cases() {
        assert_eq!(Solution::subarray_sum(vec![1, 1, 1], 2), 2);
        assert_eq!(Solution::subarray_sum(vec![1, 2, 3], 3), 2);
        assert_eq!(Solution::subarray_sum(vec![1, -1, 1], 1), 3);
        assert_eq!(Solution::subarray_sum(vec![3, 4, 7, 2, -3, 1, 4, 2], 7), 4);
        assert_eq!(Solution::subarray_sum(vec![0, 0], 0), 3);
    }

    #[test]
    fn corp_flight_bookings_cases() {
        let b = vec![vec![1, 2, 10], vec![2, 3, 20], vec![2, 5, 25]];
        assert_eq!(
            Solution::corp_flight_bookings(b, 5),
            vec![10, 55, 45, 25, 25]
        );
        let b = vec![vec![1, 2, 10], vec![2, 2, 15]];
        assert_eq!(Solution::corp_flight_bookings(b, 2), vec![10, 25]);
    }

    #[test]
    fn max_sub_array_cases() {
        assert_eq!(
            Solution::max_sub_array(vec![-2, 1, -3, 4, -1, 2, 1, -5, 4]),
            6
        );
        assert_eq!(Solution::max_sub_array(vec![1]), 1);
        assert_eq!(Solution::max_sub_array(vec![5, 4, -1, 7, 8]), 23);
        assert_eq!(Solution::max_sub_array(vec![-3, -1, -2]), -1);
    }

    #[test]
    fn my_atoi_cases() {
        let cases = [
            ("42", 42),
            ("   -042", -42),
            ("1337c0d3", 1337),
            ("0-1", 0),
            ("words and 987", 0),
            ("-91283472332", i32::MIN),
            ("2147483648", i32::MAX),
            ("+", 0),
            ("", 0),
            ("  +7 8", 7),
            ("99999999999999999999999", i32::MAX),
        ];
        for (s, expected) in cases {
            assert_eq!(Solution::my_atoi(s.to_string()), expected, "input {s:?}");
        }
    }
}
