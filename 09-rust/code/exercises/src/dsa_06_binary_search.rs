//! DSA lesson 06 — Binary search (exercises).
//!
//! The lesson is `08-dsa/06_binary_search.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! Run the tests with `cargo test -p exercises dsa_06` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /// LeetCode 278 — First Bad Version: the first `v` in `1..=n` for which `is_bad_version(v)`.
    ///
    /// LeetCode's Rust template calls `self.isBadVersion(v)`; here the API is passed in as a closure.
    pub fn first_bad_version(n: i32, is_bad_version: impl Fn(i32) -> bool) -> i32 {
        todo!(
            "first_true over versions 1..=n: hi = mid when bad, lo = mid + 1 when good; mid = lo + (hi - lo) / 2"
        )
    }

    /// LeetCode 153 — Find Minimum in Rotated Sorted Array (distinct values).
    pub fn find_min(nums: Vec<i32>) -> i32 {
        todo!(
            "x <= last is false...false true...true; partition_point(|&x| x > last) finds the first item of the right run"
        )
    }

    /// LeetCode 33 — Search in Rotated Sorted Array (distinct values): index of `target`, or -1.
    pub fn search(nums: Vec<i32>, target: i32) -> i32 {
        todo!(
            "half-open [lo, hi); if nums[lo] <= nums[mid] the left part is sorted: is target inside it?"
        )
    }

    /// LeetCode 875 — Koko Eating Bananas: the smallest speed that finishes within `h` hours.
    pub fn min_eating_speed(piles: Vec<i32>, h: i32) -> i32 {
        todo!(
            "binary search the speed in [1, max(piles)]; hours(speed) = sum of ceil(p / speed), in i64"
        )
    }
}

/// LeetCode 981 — Time Based Key-Value Store.
#[derive(Default)]
pub struct TimeMap {
    /// key → (timestamp, value) pairs; LeetCode's timestamps arrive in increasing order.
    entries: HashMap<String, Vec<(i32, String)>>,
}

impl TimeMap {
    pub fn new() -> Self {
        todo!("Self::default()")
    }

    /// Stores `value` for `key` at `timestamp` (O(1): timestamps arrive in order).
    pub fn set(&mut self, key: String, value: String, timestamp: i32) {
        todo!("entries.entry(key).or_default().push((timestamp, value))")
    }

    /// The value with the largest timestamp `<= timestamp`, or `""` (O(log m)).
    pub fn get(&self, key: String, timestamp: i32) -> String {
        todo!("partition_point(|(t, _)| *t <= timestamp) is one past the answer; 0 means \"\"")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_bad_version_cases() {
        assert_eq!(Solution::first_bad_version(5, |v| v >= 4), 4);
        assert_eq!(Solution::first_bad_version(1, |v| v >= 1), 1);
        assert_eq!(Solution::first_bad_version(10, |v| v >= 1), 1);
        assert_eq!(Solution::first_bad_version(10, |v| v >= 10), 10);
        // near i32::MAX: (lo + hi) / 2 would overflow here
        assert_eq!(
            Solution::first_bad_version(2_126_753_390, |v| v >= 1_702_766_719),
            1_702_766_719
        );
    }

    #[test]
    fn find_min_cases() {
        assert_eq!(Solution::find_min(vec![12, 15, 19, 23, 2, 6, 9]), 2);
        assert_eq!(Solution::find_min(vec![3, 4, 5, 1, 2]), 1);
        assert_eq!(Solution::find_min(vec![4, 5, 6, 7, 0, 1, 2]), 0);
        assert_eq!(Solution::find_min(vec![11, 13, 15, 17]), 11);
        assert_eq!(Solution::find_min(vec![2, 1]), 1);
        assert_eq!(Solution::find_min(vec![7]), 7);
    }

    #[test]
    fn search_rotated_cases() {
        assert_eq!(Solution::search(vec![4, 5, 6, 7, 0, 1, 2], 0), 4);
        assert_eq!(Solution::search(vec![4, 5, 6, 7, 0, 1, 2], 3), -1);
        assert_eq!(Solution::search(vec![1], 0), -1);
        assert_eq!(Solution::search(vec![1], 1), 0);
        assert_eq!(Solution::search(vec![3, 1], 1), 1);
        assert_eq!(Solution::search(vec![5, 1, 3], 5), 0);
        assert_eq!(Solution::search(vec![], 5), -1);
    }

    #[test]
    fn min_eating_speed_cases() {
        assert_eq!(Solution::min_eating_speed(vec![3, 6, 7, 11], 8), 4);
        assert_eq!(Solution::min_eating_speed(vec![30, 11, 23, 4, 20], 5), 30);
        assert_eq!(Solution::min_eating_speed(vec![30, 11, 23, 4, 20], 6), 23);
        assert_eq!(Solution::min_eating_speed(vec![1], 1), 1);
        assert_eq!(
            Solution::min_eating_speed(vec![1_000_000_000], 2),
            500_000_000
        );
    }

    #[test]
    fn time_map_cases() {
        let mut tm = TimeMap::new();
        tm.set("foo".to_string(), "bar".to_string(), 1);
        assert_eq!(tm.get("foo".to_string(), 1), "bar");
        assert_eq!(tm.get("foo".to_string(), 3), "bar");
        tm.set("foo".to_string(), "bar2".to_string(), 4);
        assert_eq!(tm.get("foo".to_string(), 4), "bar2");
        assert_eq!(tm.get("foo".to_string(), 5), "bar2");
        assert_eq!(tm.get("foo".to_string(), 0), "");
        assert_eq!(tm.get("baz".to_string(), 1), "");
    }
}
