//! DSA lesson 05 — Sliding window (exercises).
//!
//! Lesson: `08-dsa/05_sliding_window.ipynb` ("In Rust" box). Replace each `todo!()` and run
//! `cargo test -p exercises dsa_05` from `09-rust/code`. Solutions: `solutions/src/dsa_05_sliding_window.rs`.

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

#[allow(unused_imports)] // you will need it for `max_sliding_window`
use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    /// LeetCode 643 — Maximum Average Subarray I: fixed window, one item in and one out.
    pub fn find_max_average(nums: Vec<i32>, k: i32) -> f64 {
        todo!(
            "sum the first k (as i64), then add nums[right] and subtract nums[right - k]; divide at the end"
        )
    }

    /// LeetCode 3 — Longest Substring Without Repeating Characters: the longest valid window.
    pub fn length_of_longest_substring(s: String) -> i32 {
        todo!(
            "a [bool; 256] of bytes in the window; shrink from the left while the new byte is present"
        )
    }

    /// LeetCode 209 — Minimum Size Subarray Sum: the shortest valid window (positive numbers).
    pub fn min_sub_array_len(target: i32, nums: Vec<i32>) -> i32 {
        todo!("grow right; while the sum >= target, record the length, then drop nums[left]")
    }

    /// LeetCode 438 — Find All Anagrams in a String: fixed window of letter counts.
    pub fn find_anagrams(s: String, p: String) -> Vec<i32> {
        todo!(
            "two [u32; 26] count arrays; slide a window of len(p), compare the arrays after each step"
        )
    }

    /// LeetCode 239 — Sliding Window Maximum: a monotonic deque of indexes, O(n).
    pub fn max_sliding_window(nums: Vec<i32>, k: i32) -> Vec<i32> {
        todo!(
            "VecDeque of indexes with decreasing values; pop smaller from the back, expired from the front"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_max_average_cases() {
        let close = |a: f64, b: f64| (a - b).abs() < 1e-9;
        assert!(close(
            Solution::find_max_average(vec![1, 12, -5, -6, 50, 3], 4),
            12.75
        ));
        assert!(close(Solution::find_max_average(vec![5], 1), 5.0));
        assert!(close(Solution::find_max_average(vec![-1, -2, -3], 2), -1.5));
    }

    #[test]
    fn length_of_longest_substring_cases() {
        let cases = [
            ("abcabcbb", 3),
            ("bbbbb", 1),
            ("pwwkew", 3),
            ("", 0),
            (" ", 1),
            ("dvdf", 3),
        ];
        for (s, want) in cases {
            assert_eq!(
                Solution::length_of_longest_substring(s.to_string()),
                want,
                "input {s:?}"
            );
        }
    }

    #[test]
    fn min_sub_array_len_cases() {
        assert_eq!(Solution::min_sub_array_len(7, vec![2, 3, 1, 2, 4, 3]), 2);
        assert_eq!(Solution::min_sub_array_len(4, vec![1, 4, 4]), 1);
        assert_eq!(Solution::min_sub_array_len(11, vec![1; 8]), 0);
    }

    #[test]
    fn find_anagrams_cases() {
        let run = |s: &str, p: &str| Solution::find_anagrams(s.to_string(), p.to_string());
        assert_eq!(run("cbaebabacd", "abc"), vec![0, 6]);
        assert_eq!(run("abab", "ab"), vec![0, 1, 2]);
        assert!(run("a", "ab").is_empty());
    }

    #[test]
    fn max_sliding_window_cases() {
        assert_eq!(
            Solution::max_sliding_window(vec![1, 3, -1, -3, 5, 3, 6, 7], 3),
            vec![3, 3, 5, 5, 6, 7]
        );
        assert_eq!(Solution::max_sliding_window(vec![1], 1), vec![1]);
        assert_eq!(
            Solution::max_sliding_window(vec![9, 8, 7, 6], 2),
            vec![9, 8, 7]
        );
    }
}
