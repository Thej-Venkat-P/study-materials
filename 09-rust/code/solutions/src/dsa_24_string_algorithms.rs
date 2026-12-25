//! DSA lesson 24 — String algorithms (reference solutions).
//!
//! The lesson is `08-dsa/24_string_algorithms.ipynb`; its "In Rust" section explains them.
//! Run the tests with `cargo test -p solutions dsa_24` (from `09-rust/code`).

use std::collections::HashMap;

pub struct Solution;

/// KMP's prefix function: `pi[i]` is the length of the longest border of `s[..=i]`.
pub fn prefix_function(s: &[u8]) -> Vec<usize> {
    let mut pi = vec![0; s.len()];
    let mut j = 0; // length of the border we are trying to extend
    for i in 1..s.len() {
        while j > 0 && s[i] != s[j] {
            j = pi[j - 1]; // fall back to the next shorter border
        }
        if s[i] == s[j] {
            j += 1;
        }
        pi[i] = j;
    }
    pi
}

impl Solution {
    /// LeetCode 28 — Find the Index of the First Occurrence in a String, with KMP.
    pub fn str_str(haystack: String, needle: String) -> i32 {
        let (text, pattern) = (haystack.as_bytes(), needle.as_bytes());
        if pattern.is_empty() {
            return 0;
        }
        let pi = prefix_function(pattern);
        let mut j = 0; // how many pattern bytes match right now
        for (i, &b) in text.iter().enumerate() {
            while j > 0 && b != pattern[j] {
                j = pi[j - 1];
            }
            if b == pattern[j] {
                j += 1;
            }
            if j == pattern.len() {
                return (i + 1 - j) as i32; // add before subtracting: no underflow
            }
        }
        -1
    }

    /// LeetCode 459 — Repeated Substring Pattern: the smallest period divides the length.
    pub fn repeated_substring_pattern(s: String) -> bool {
        let n = s.len();
        let border = prefix_function(s.as_bytes()).last().copied().unwrap_or(0);
        border > 0 && n.is_multiple_of(n - border)
    }

    /// LeetCode 187 — Repeated DNA Sequences: ten letters as a rolling 20-bit number.
    pub fn find_repeated_dna_sequences(s: String) -> Vec<String> {
        const MASK: u32 = (1 << 20) - 1;
        let mut seen: HashMap<u32, u32> = HashMap::new();
        let (mut window, mut out) = (0u32, Vec::new());
        for (i, b) in s.bytes().enumerate() {
            let code = match b {
                b'A' => 0,
                b'C' => 1,
                b'G' => 2,
                _ => 3,
            };
            window = (window << 2 | code) & MASK; // the oldest letter falls off the top
            if i >= 9 {
                let count = seen.entry(window).or_insert(0);
                *count += 1;
                if *count == 2 {
                    out.push(s[i - 9..=i].to_string()); // report it once
                }
            }
        }
        out
    }
}

/// Rabin–Karp: the first occurrence of `pattern` in `text`, comparing rolling hashes first.
/// `base` should be random and below the modulus.
pub fn rabin_karp(text: &[u8], pattern: &[u8], base: u64) -> Option<usize> {
    const M: u64 = 1_000_000_007; // products stay below 2^64
    let k = pattern.len();
    if k > text.len() {
        return None;
    }
    let hash = |s: &[u8]| s.iter().fold(0, |h, &b| (h * base + b as u64) % M);
    let top = (1..k).fold(1, |p, _| p * base % M); // base^(k-1), the weight of the oldest byte
    let (target, mut h) = (hash(pattern), hash(&text[..k]));
    for start in 0..=text.len() - k {
        if h == target && &text[start..start + k] == pattern {
            return Some(start); // equal hashes are only a hint: compare the bytes as well
        }
        if start + k < text.len() {
            let oldest = text[start] as u64 * top % M;
            h = ((h + M - oldest) * base + text[start + k] as u64) % M; // + M: never below zero
        }
    }
    None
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
