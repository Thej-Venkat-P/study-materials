//! DSA lesson 24 — String algorithms (exercises).
//!
//! The lesson is `08-dsa/24_string_algorithms.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! Run the tests with `cargo test -p exercises dsa_24` (from `09-rust/code`).

#[allow(unused_imports)] // needed once you solve `find_repeated_dna_sequences`
use std::collections::HashMap;

pub struct Solution;

/// KMP's prefix function: `pi[i]` is the length of the longest border of `s[..=i]`.
pub fn prefix_function(s: &[u8]) -> Vec<usize> {
    todo!("extend the border j; on a mismatch fall back with j = pi[j - 1]")
}

impl Solution {
    /// LeetCode 28 — Find the Index of the First Occurrence in a String, with KMP.
    pub fn str_str(haystack: String, needle: String) -> i32 {
        todo!("run the same fallback loop over the text; a match ends when j == pattern.len()")
    }

    /// LeetCode 459 — Repeated Substring Pattern: the smallest period divides the length.
    pub fn repeated_substring_pattern(s: String) -> bool {
        todo!("border = last value of pi; the period n - border must divide n")
    }

    /// LeetCode 187 — Repeated DNA Sequences: ten letters as a rolling 20-bit number.
    pub fn find_repeated_dna_sequences(s: String) -> Vec<String> {
        todo!("two bits per letter, keep 20 bits, count the windows in a HashMap")
    }
}

/// Rabin–Karp: the first occurrence of `pattern` in `text`, comparing rolling hashes first.
/// `base` should be random and below the modulus.
pub fn rabin_karp(text: &[u8], pattern: &[u8], base: u64) -> Option<usize> {
    todo!("hash the pattern and the first window, then roll: remove the oldest byte, add the next")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefix_function_cases() {
        assert_eq!(prefix_function(b"ababaca"), vec![0, 0, 1, 2, 3, 0, 1]);
        assert_eq!(prefix_function(b"aaaa"), vec![0, 1, 2, 3]);
        assert_eq!(prefix_function(b"abcd"), vec![0, 0, 0, 0]);
        assert_eq!(prefix_function(b""), Vec::<usize>::new());
    }

    #[test]
    fn str_str_cases() {
        let find = |h: &str, n: &str| Solution::str_str(h.to_string(), n.to_string());
        assert_eq!(find("sadbutsad", "sad"), 0);
        assert_eq!(find("leetcode", "leeto"), -1);
        assert_eq!(find("ababcabababaca", "ababaca"), 7);
        assert_eq!(find("a", "aa"), -1);
    }

    #[test]
    fn repeated_substring_pattern_cases() {
        let repeats = |s: &str| Solution::repeated_substring_pattern(s.to_string());
        assert!(repeats("abab"));
        assert!(!repeats("aba"));
        assert!(repeats("abcabcabcabc"));
        assert!(!repeats("a"));
    }

    #[test]
    fn find_repeated_dna_sequences_cases() {
        let dna = |s: &str| Solution::find_repeated_dna_sequences(s.to_string());
        let mut found = dna("AAAAACCCCCAAAAACCCCCCAAAAAGGGTTT");
        found.sort();
        assert_eq!(found, vec!["AAAAACCCCC", "CCCCCAAAAA"]);
        assert_eq!(dna("AAAAAAAAAAAAA"), vec!["AAAAAAAAAA"]);
        assert!(dna("ACGT").is_empty());
    }

    #[test]
    fn rabin_karp_cases() {
        let base = 911_382_323;
        assert_eq!(rabin_karp(b"ababcabababaca", b"ababaca", base), Some(7));
        assert_eq!(rabin_karp(b"hello", b"ll", base), Some(2));
        assert_eq!(rabin_karp(b"hello", b"lo!", base), None);
        assert_eq!(rabin_karp(b"ab", b"abc", base), None);
        assert_eq!(rabin_karp(b"zzz", b"z", 1), Some(0));
        // base 1 makes every anagram collide: the byte comparison has to save us
        assert_eq!(rabin_karp(b"cbaabc", b"abc", 1), Some(3));
    }
}
