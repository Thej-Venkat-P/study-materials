//! DSA lesson 05 — Sliding window (reference solutions).
//!
//! Lesson: `08-dsa/05_sliding_window.ipynb` ("In Rust" box). Run: `cargo test -p solutions dsa_05`.

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    /// LeetCode 643 — Maximum Average Subarray I: fixed window, one item in and one out.
    pub fn find_max_average(nums: Vec<i32>, k: i32) -> f64 {
        let k = k as usize;
        let mut window: i64 = nums[..k].iter().map(|&x| x as i64).sum();
        let mut best = window;
        // pair each incoming item nums[right] with the outgoing nums[right - k]
        for (&x_in, &x_out) in nums[k..].iter().zip(&nums) {
            window += (x_in - x_out) as i64;
            best = best.max(window);
        }
        best as f64 / k as f64
    }

    /// LeetCode 3 — Longest Substring Without Repeating Characters: the longest valid window.
    pub fn length_of_longest_substring(s: String) -> i32 {
        let bytes = s.as_bytes();
        let mut in_window = [false; 256]; // one flag per byte value: no hashing needed
        let (mut left, mut best) = (0, 0);
        for (right, &b) in bytes.iter().enumerate() {
            while in_window[b as usize] {
                in_window[bytes[left] as usize] = false; // shrink until b is gone
                left += 1;
            }
            in_window[b as usize] = true;
            best = best.max(right - left + 1);
        }
        best as i32
    }

    /// LeetCode 209 — Minimum Size Subarray Sum: the shortest valid window (positive numbers).
    pub fn min_sub_array_len(target: i32, nums: Vec<i32>) -> i32 {
        let (mut left, mut total, mut best) = (0, 0i64, usize::MAX);
        for (right, &x) in nums.iter().enumerate() {
            total += x as i64;
            while total >= target as i64 {
                best = best.min(right - left + 1); // record before shrinking
                total -= nums[left] as i64;
                left += 1;
            }
        }
        if best == usize::MAX { 0 } else { best as i32 }
    }

    /// LeetCode 438 — Find All Anagrams in a String: fixed window of letter counts.
    pub fn find_anagrams(s: String, p: String) -> Vec<i32> {
        let (s, p) = (s.as_bytes(), p.as_bytes());
        let k = p.len();
        if k > s.len() {
            return vec![];
        }
        let (mut need, mut window) = ([0u32; 26], [0u32; 26]);
        for &b in p {
            need[(b - b'a') as usize] += 1;
        }
        for &b in &s[..k] {
            window[(b - b'a') as usize] += 1;
        }
        let mut starts = if window == need { vec![0] } else { vec![] };
        for (i, (&b_in, &b_out)) in s[k..].iter().zip(s).enumerate() {
            window[(b_in - b'a') as usize] += 1; // one in
            window[(b_out - b'a') as usize] -= 1; // one out
            if window == need {
                starts.push(i as i32 + 1); // the window now starts at i + 1
            }
        }
        starts
    }

    /// LeetCode 239 — Sliding Window Maximum: a monotonic deque of indexes, O(n).
    pub fn max_sliding_window(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let k = k as usize;
        let mut dq: VecDeque<usize> = VecDeque::new(); // values decrease from front to back
        let mut out = Vec::with_capacity(nums.len().saturating_sub(k) + 1);
        for (i, &x) in nums.iter().enumerate() {
            while dq.back().is_some_and(|&j| nums[j] <= x) {
                dq.pop_back(); // smaller values behind x can never be a maximum again
            }
            dq.push_back(i);
            if dq.front().is_some_and(|&j| j + k <= i) {
                dq.pop_front(); // `j <= i - k` would underflow while i < k
            }
            if i + 1 >= k {
                out.push(nums[dq[0]]);
            }
        }
        out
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
