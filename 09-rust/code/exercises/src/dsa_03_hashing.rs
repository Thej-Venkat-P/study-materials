//! DSA lesson 03 — Hashing (exercises).
//!
//! Lesson: `08-dsa/03_hashing.ipynb` ("In Rust" box). Replace each `todo!()` and run
//! `cargo test -p exercises dsa_03` from `09-rust/code`. Solutions: `solutions/src/dsa_03_hashing.rs`.

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

#[allow(unused_imports)] // you will need both
use std::collections::{HashMap, HashSet};

pub struct Solution;

impl Solution {
    /// LeetCode 1 — Two Sum: a map from value to index, one pass.
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        todo!("HashMap<i32, usize> from value to index; look up target - x before inserting x")
    }

    /// LeetCode 242 — Valid Anagram: 26 letter counts, O(n).
    pub fn is_anagram(s: String, t: String) -> bool {
        todo!(
            "a [i32; 26] of counts: +1 for each byte of s, -1 for each byte of t; all zero at the end"
        )
    }

    /// LeetCode 49 — Group Anagrams: a 26-count array is a hashable key.
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        todo!("key = [u8; 26] letter counts; groups.entry(key).or_default().push(s)")
    }

    /// LeetCode 347 — Top K Frequent Elements: count, then bucket sort by count, O(n).
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        todo!("count with entry().or_insert(0); buckets[count] = values; read buckets from the top")
    }

    /// LeetCode 128 — Longest Consecutive Sequence: walk only from run starts, O(n).
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        todo!("HashSet of values; only start walking at x when x - 1 is absent")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    #[test]
    fn two_sum_cases() {
        assert_eq!(Solution::two_sum(vec![2, 7, 11, 15], 9), vec![0, 1]);
        assert_eq!(Solution::two_sum(vec![3, 2, 4], 6), vec![1, 2]);
        assert_eq!(Solution::two_sum(vec![3, 3], 6), vec![0, 1]);
        assert_eq!(Solution::two_sum(vec![-3, 4, 3, 90], 0), vec![0, 2]);
    }

    #[test]
    fn is_anagram_cases() {
        assert!(Solution::is_anagram("anagram".into(), "nagaram".into()));
        assert!(!Solution::is_anagram("rat".into(), "car".into()));
        assert!(!Solution::is_anagram("a".into(), "ab".into()));
        assert!(Solution::is_anagram(String::new(), String::new()));
    }

    #[test]
    fn group_anagrams_cases() {
        // groups and their members may come in any order: sort both before comparing
        let normalise = |mut groups: Vec<Vec<String>>| {
            for g in groups.iter_mut() {
                g.sort();
            }
            groups.sort();
            groups
        };
        let got = Solution::group_anagrams(strings(&["eat", "tea", "tan", "ate", "nat", "bat"]));
        let want = vec![
            strings(&["ate", "eat", "tea"]),
            strings(&["bat"]),
            strings(&["nat", "tan"]),
        ];
        assert_eq!(normalise(got), want);
        assert_eq!(
            normalise(Solution::group_anagrams(strings(&[""]))),
            vec![strings(&[""])]
        );
        assert_eq!(
            normalise(Solution::group_anagrams(strings(&["a"]))),
            vec![strings(&["a"])]
        );
    }

    #[test]
    fn top_k_frequent_cases() {
        let sorted = |mut v: Vec<i32>| {
            v.sort();
            v
        };
        assert_eq!(
            sorted(Solution::top_k_frequent(vec![1, 1, 1, 2, 2, 3], 2)),
            vec![1, 2]
        );
        assert_eq!(sorted(Solution::top_k_frequent(vec![1], 1)), vec![1]);
        assert_eq!(
            sorted(Solution::top_k_frequent(vec![4, 4, -1, -1, -1, 7], 2)),
            vec![-1, 4]
        );
        assert_eq!(
            sorted(Solution::top_k_frequent(vec![5, 6, 5, 6, 7], 2)),
            vec![5, 6]
        );
    }

    #[test]
    fn longest_consecutive_cases() {
        assert_eq!(Solution::longest_consecutive(vec![100, 4, 200, 1, 3, 2]), 4);
        assert_eq!(
            Solution::longest_consecutive(vec![0, 3, 7, 2, 5, 8, 4, 6, 0, 1]),
            9
        );
        assert_eq!(Solution::longest_consecutive(vec![]), 0);
        assert_eq!(Solution::longest_consecutive(vec![1, 0, 1, 2]), 3);
        assert_eq!(
            Solution::longest_consecutive(vec![9, 1, 4, 7, 3, -1, 0, 5, 8, -1, 6]),
            7
        );
    }
}
