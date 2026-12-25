//! DSA lesson 06 — Binary search (reference solutions).
//!
//! The lesson is `08-dsa/06_binary_search.ipynb`; its "In Rust" section shows these functions.
//! Run the tests with `cargo test -p solutions dsa_06` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /// LeetCode 278 — First Bad Version: the first `v` in `1..=n` for which `is_bad_version(v)`.
    ///
    /// LeetCode's Rust template calls `self.isBadVersion(v)`; here the API is passed in as a closure.
    pub fn first_bad_version(n: i32, is_bad_version: impl Fn(i32) -> bool) -> i32 {
        let (mut lo, mut hi) = (1, n); // version n is known to be bad
        while lo < hi {
            let mid = lo + (hi - lo) / 2; // (lo + hi) / 2 overflows i32 when n is near 2^31
            if is_bad_version(mid) {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        lo
    }

    /// LeetCode 153 — Find Minimum in Rotated Sorted Array (distinct values).
    pub fn find_min(nums: Vec<i32>) -> i32 {
        let last = nums[nums.len() - 1];
        // Left run: x > last (true); right run: x <= last (false). The first false is the minimum.
        nums[nums.partition_point(|&x| x > last)]
    }

    /// LeetCode 33 — Search in Rotated Sorted Array (distinct values): index of `target`, or -1.
    pub fn search(nums: Vec<i32>, target: i32) -> i32 {
        let (mut lo, mut hi) = (0usize, nums.len()); // half-open [lo, hi): hi - 1 never underflows
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if nums[mid] == target {
                return mid as i32;
            }
            if nums[lo] <= nums[mid] {
                // the left part nums[lo..=mid] is sorted
                if nums[lo] <= target && target < nums[mid] {
                    hi = mid;
                } else {
                    lo = mid + 1;
                }
            } else if nums[mid] < target && target <= nums[hi - 1] {
                // the right part nums[mid..hi] is sorted and holds the target
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        -1
    }

    /// LeetCode 875 — Koko Eating Bananas: the smallest speed that finishes within `h` hours.
    pub fn min_eating_speed(piles: Vec<i32>, h: i32) -> i32 {
        let hours =
            |speed: i64| -> i64 { piles.iter().map(|&p| (p as i64 + speed - 1) / speed).sum() };
        let (mut lo, mut hi) = (1i64, piles.iter().copied().max().unwrap_or(1) as i64);
        while lo < hi {
            let mid = lo + (hi - lo) / 2; // never (lo + hi) / 2 with fixed-width integers
            if hours(mid) <= h as i64 {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        lo as i32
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
        Self::default()
    }

    /// Stores `value` for `key` at `timestamp` (O(1): timestamps arrive in order).
    pub fn set(&mut self, key: String, value: String, timestamp: i32) {
        self.entries
            .entry(key)
            .or_default()
            .push((timestamp, value));
    }

    /// The value with the largest timestamp `<= timestamp`, or `""` (O(log m)).
    pub fn get(&self, key: String, timestamp: i32) -> String {
        let Some(list) = self.entries.get(&key) else {
            return String::new();
        };
        let i = list.partition_point(|(t, _)| *t <= timestamp); // first entry later than the query
        if i == 0 {
            String::new()
        } else {
            list[i - 1].1.clone()
        }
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
