//! DSA lesson 02 — Arrays and prefix sums (reference solutions).
//!
//! Lesson: `08-dsa/02_arrays_and_prefix_sums.ipynb` ("In Rust" box). Run: `cargo test -p solutions dsa_02`.

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /// LeetCode 238 — Product of Array Except Self: prefix × suffix products, O(n), no division.
    pub fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
        let mut out = vec![1; nums.len()];
        let mut left = 1;
        for (o, &x) in out.iter_mut().zip(&nums) {
            *o = left; // product of everything before this index
            left *= x;
        }
        let mut right = 1;
        for (o, &x) in out.iter_mut().zip(&nums).rev() {
            *o *= right; // times the product of everything after it
            right *= x;
        }
        out
    }

    /// LeetCode 560 — Subarray Sum Equals K: prefix sums + a map of counts, O(n).
    pub fn subarray_sum(nums: Vec<i32>, k: i32) -> i32 {
        let mut seen: HashMap<i64, i32> = HashMap::from([(0, 1)]); // the empty prefix
        let (mut prefix, mut count) = (0i64, 0);
        for x in nums {
            prefix += x as i64; // i64: a running sum can leave the i32 range
            count += seen.get(&(prefix - k as i64)).copied().unwrap_or(0);
            *seen.entry(prefix).or_insert(0) += 1;
        }
        count
    }

    /// LeetCode 1109 — Corporate Flight Bookings: difference array, O(n + bookings).
    pub fn corp_flight_bookings(bookings: Vec<Vec<i32>>, n: i32) -> Vec<i32> {
        let mut diff = vec![0; n as usize + 1]; // + 1: `last` may equal n
        for b in &bookings {
            diff[b[0] as usize - 1] += b[2];
            diff[b[1] as usize] -= b[2];
        }
        diff.pop(); // drop the extra slot, then turn differences into running totals
        let mut running = 0;
        diff.iter()
            .map(|d| {
                running += d;
                running
            })
            .collect()
    }

    /// LeetCode 53 — Maximum Subarray (Kadane): O(n) time, O(1) space.
    pub fn max_sub_array(nums: Vec<i32>) -> i32 {
        let (mut best, mut cur) = (nums[0], nums[0]);
        for &x in &nums[1..] {
            cur = x.max(cur + x);
            best = best.max(cur);
        }
        best
    }

    /// LeetCode 8 — String to Integer (atoi): scan with an index, clamp to the i32 range.
    pub fn my_atoi(s: String) -> i32 {
        let b = s.as_bytes();
        let mut i = 0;
        while i < b.len() && b[i] == b' ' {
            i += 1;
        }
        let mut sign = 1i64;
        if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
            if b[i] == b'-' {
                sign = -1;
            }
            i += 1;
        }
        let mut value = 0i64;
        while i < b.len() && b[i].is_ascii_digit() {
            value = value * 10 + (b[i] - b'0') as i64;
            if value > i32::MAX as i64 + 1 {
                break; // already out of range: stop before even i64 overflows
            }
            i += 1;
        }
        (sign * value).clamp(i32::MIN as i64, i32::MAX as i64) as i32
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
