//! DS lesson 04 — Strings and bytes for DSA (reference solutions).

#![allow(clippy::needless_range_loop)] // index loops are the point in DSA code

use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /// LeetCode 242 — Valid Anagram (lowercase English letters).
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

    /// LeetCode 125 — Valid Palindrome: ignore case and everything that is not a letter or digit.
    pub fn is_palindrome(s: String) -> bool {
        let b = s.as_bytes();
        let (mut i, mut j) = (0, b.len());
        while i + 1 < j {
            if !b[i].is_ascii_alphanumeric() {
                i += 1;
            } else if !b[j - 1].is_ascii_alphanumeric() {
                j -= 1;
            } else if !b[i].eq_ignore_ascii_case(&b[j - 1]) {
                return false;
            } else {
                i += 1;
                j -= 1;
            }
        }
        true
    }

    /// LeetCode 387 — First Unique Character in a String: its index, or -1.
    pub fn first_uniq_char(s: String) -> i32 {
        let mut counts = [0u32; 26];
        for b in s.bytes() {
            counts[(b - b'a') as usize] += 1;
        }
        for (i, b) in s.bytes().enumerate() {
            if counts[(b - b'a') as usize] == 1 {
                return i as i32;
            }
        }
        -1
    }

    /// LeetCode 14 — Longest Common Prefix (lowercase English letters).
    pub fn longest_common_prefix(strs: Vec<String>) -> String {
        let Some(first) = strs.first() else {
            return String::new();
        };
        let mut len = first.len();
        for s in &strs[1..] {
            len = len.min(
                first
                    .bytes()
                    .zip(s.bytes())
                    .take_while(|(a, b)| a == b)
                    .count(),
            );
        }
        first[..len].to_string()
    }

    /// LeetCode 3 — Longest Substring Without Repeating Characters (ASCII input).
    pub fn length_of_longest_substring(s: String) -> i32 {
        let mut last_seen = [usize::MAX; 128];
        let (mut start, mut best) = (0usize, 0usize);
        for (i, b) in s.bytes().enumerate() {
            let prev = last_seen[b as usize];
            if prev != usize::MAX && prev >= start {
                start = prev + 1;
            }
            last_seen[b as usize] = i;
            best = best.max(i + 1 - start);
        }
        best as i32
    }

    /// LeetCode 49 — Group Anagrams (lowercase letters). Group order is unspecified.
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut groups: HashMap<[u8; 26], Vec<String>> = HashMap::new();
        for s in strs {
            let mut key = [0u8; 26];
            for b in s.bytes() {
                key[(b - b'a') as usize] += 1;
            }
            groups.entry(key).or_default().push(s);
        }
        groups.into_values().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(x: &str) -> String {
        x.to_string()
    }

    #[test]
    fn anagram_cases() {
        assert!(Solution::is_anagram(s("anagram"), s("nagaram")));
        assert!(!Solution::is_anagram(s("rat"), s("car")));
        assert!(!Solution::is_anagram(s("a"), s("ab")));
        assert!(Solution::is_anagram(s(""), s("")));
    }

    #[test]
    fn palindrome_cases() {
        assert!(Solution::is_palindrome(s("A man, a plan, a canal: Panama")));
        assert!(!Solution::is_palindrome(s("race a car")));
        assert!(Solution::is_palindrome(s(" ")));
        assert!(Solution::is_palindrome(s("")));
        assert!(!Solution::is_palindrome(s("0P")));
    }

    #[test]
    fn first_unique_cases() {
        assert_eq!(Solution::first_uniq_char(s("leetcode")), 0);
        assert_eq!(Solution::first_uniq_char(s("loveleetcode")), 2);
        assert_eq!(Solution::first_uniq_char(s("aabb")), -1);
        assert_eq!(Solution::first_uniq_char(s("")), -1);
    }

    #[test]
    fn prefix_cases() {
        assert_eq!(
            Solution::longest_common_prefix(vec![s("flower"), s("flow"), s("flight")]),
            "fl"
        );
        assert_eq!(
            Solution::longest_common_prefix(vec![s("dog"), s("racecar"), s("car")]),
            ""
        );
        assert_eq!(Solution::longest_common_prefix(vec![s("alone")]), "alone");
        assert_eq!(Solution::longest_common_prefix(vec![]), "");
        assert_eq!(Solution::longest_common_prefix(vec![s("ab"), s("")]), "");
    }

    #[test]
    fn longest_substring_cases() {
        assert_eq!(Solution::length_of_longest_substring(s("abcabcbb")), 3);
        assert_eq!(Solution::length_of_longest_substring(s("bbbbb")), 1);
        assert_eq!(Solution::length_of_longest_substring(s("pwwkew")), 3);
        assert_eq!(Solution::length_of_longest_substring(s("")), 0);
        assert_eq!(Solution::length_of_longest_substring(s("abba")), 2);
        assert_eq!(Solution::length_of_longest_substring(s("dvdf")), 3);
    }

    #[test]
    fn group_anagram_cases() {
        let mut got = Solution::group_anagrams(vec![
            s("eat"),
            s("tea"),
            s("tan"),
            s("ate"),
            s("nat"),
            s("bat"),
        ]);
        for g in got.iter_mut() {
            g.sort();
        }
        got.sort();
        assert_eq!(
            got,
            vec![
                vec![s("ate"), s("eat"), s("tea")],
                vec![s("bat")],
                vec![s("nat"), s("tan")],
            ]
        );
        assert_eq!(Solution::group_anagrams(vec![s("")]), vec![vec![s("")]]);
        assert!(Solution::group_anagrams(vec![]).is_empty());
    }
}
