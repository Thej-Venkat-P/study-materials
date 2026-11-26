//! DS lesson 04 — Strings and bytes for DSA (exercises).

#![allow(clippy::needless_range_loop)] // index loops are the point in DSA code

pub struct Solution;

impl Solution {
    /// LeetCode 242 — Valid Anagram (lowercase English letters).
    pub fn is_anagram(s: String, t: String) -> bool {
        todo!("a [i32; 26] counter: add for s, subtract for t, all zero at the end")
    }

    /// LeetCode 125 — Valid Palindrome: ignore case and everything that is not a letter or digit.
    pub fn is_palindrome(s: String) -> bool {
        todo!("two indices on as_bytes(); skip non-alphanumeric; compare ignoring ASCII case")
    }

    /// LeetCode 387 — First Unique Character in a String: its index, or -1.
    pub fn first_uniq_char(s: String) -> i32 {
        todo!("count every letter first, then scan for the first count of 1")
    }

    /// LeetCode 14 — Longest Common Prefix (lowercase English letters).
    pub fn longest_common_prefix(strs: Vec<String>) -> String {
        todo!("compare bytes of the first string with each other string; keep the minimum")
    }

    /// LeetCode 3 — Longest Substring Without Repeating Characters (ASCII input).
    pub fn length_of_longest_substring(s: String) -> i32 {
        todo!("[usize; 128] of last positions; move the window start past a repeat")
    }

    /// LeetCode 49 — Group Anagrams (lowercase letters). Group order is unspecified.
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        todo!("HashMap with a [u8; 26] letter-count array as the key")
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
