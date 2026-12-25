//! DSA lesson 03 — Hashing (reference solutions).
//!
//! Lesson: `08-dsa/03_hashing.ipynb` ("In Rust" box). Run: `cargo test -p solutions dsa_03`.

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

use std::collections::{HashMap, HashSet};

pub struct Solution;

impl Solution {
    /// LeetCode 1 — Two Sum: a map from value to index, one pass.
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut index_of: HashMap<i32, usize> = HashMap::new();
        for (i, &x) in nums.iter().enumerate() {
            if let Some(&j) = index_of.get(&(target - x)) {
                return vec![j as i32, i as i32];
            }
            index_of.insert(x, i); // after the lookup: x must not pair with itself
        }
        vec![]
    }

    /// LeetCode 242 — Valid Anagram: 26 letter counts, O(n).
    pub fn is_anagram(s: String, t: String) -> bool {
        if s.len() != t.len() {
            return false;
        }
        let mut counts = [0i32; 26];
        for (a, b) in s.bytes().zip(t.bytes()) {
            counts[(a - b'a') as usize] += 1;
            counts[(b - b'a') as usize] -= 1;
        }
        counts.iter().all(|&c| c == 0)
    }

    /// LeetCode 49 — Group Anagrams: a 26-count array is a hashable key.
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut groups: HashMap<[u8; 26], Vec<String>> = HashMap::new();
        for s in strs {
            let mut key = [0u8; 26]; // u8 is enough: words have at most 100 letters
            for b in s.bytes() {
                key[(b - b'a') as usize] += 1;
            }
            groups.entry(key).or_default().push(s);
        }
        groups.into_values().collect()
    }

    /// LeetCode 347 — Top K Frequent Elements: count, then bucket sort by count, O(n).
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let mut counts: HashMap<i32, usize> = HashMap::new();
        for &x in &nums {
            *counts.entry(x).or_insert(0) += 1;
        }
        let mut buckets: Vec<Vec<i32>> = vec![Vec::new(); nums.len() + 1];
        for (value, f) in counts {
            buckets[f].push(value);
        }
        buckets
            .into_iter()
            .rev()
            .flatten()
            .take(k as usize)
            .collect()
    }

    /// LeetCode 128 — Longest Consecutive Sequence: walk only from run starts, O(n).
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        let present: HashSet<i32> = nums.into_iter().collect();
        let mut best = 0;
        for &x in &present {
            if !present.contains(&(x - 1)) {
                let mut len = 1;
                while present.contains(&(x + len)) {
                    len += 1;
                }
                best = best.max(len);
            }
        }
        best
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
