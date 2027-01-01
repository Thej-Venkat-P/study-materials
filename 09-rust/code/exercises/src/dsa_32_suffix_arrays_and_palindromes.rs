//! DSA lesson 32 — Suffix arrays and palindromes (exercises).
//!
//! The lesson is `08-dsa/32_suffix_arrays_and_palindromes.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! Run the tests with `cargo test -p exercises dsa_32` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

use std::collections::HashMap;

pub struct Solution;

/// The start positions of all suffixes of `s`, sorted. Works for bytes, numbers, any `Ord` type.
/// Doubling: O(n log² n).
pub fn suffix_array<T: Ord + Copy>(s: &[T]) -> Vec<usize> {
    todo!(
        "ranks from the first letter, then sort by the pair (rank[i], rank[i + known]) with known = 1, 2, 4, …; give new ranks after each round; stop when all ranks are different"
    )
}

/// Kasai: `lcp[r]` = number of equal letters at the start of the suffixes `sa[r - 1]` and `sa[r]`. O(n).
pub fn lcp_array<T: PartialEq>(s: &[T], sa: &[usize]) -> Vec<usize> {
    todo!(
        "place[sa[r]] = r; go through the suffixes in text order, compare suffix i with its neighbour above, and keep h - 1 letters for i + 1"
    )
}

/// All start positions of `pattern`, by two binary searches in the suffix array.
pub fn find_all(text: &[u8], sa: &[usize], pattern: &[u8]) -> Vec<usize> {
    todo!(
        "two partition_point calls on the first pattern.len() letters of each suffix: `<` for the lower end, `<=` for the upper end"
    )
}

/// Manacher on `#a#b#a#`: entry i is the length of the longest palindrome around position i. O(n).
pub fn manacher(s: &[u8]) -> Vec<usize> {
    todo!(
        "start with min(right - i, radius[2 * centre - i]) if i < right, then grow; update (centre, right)"
    )
}

/// One state per group of substrings that end at the same positions.
#[derive(Clone, Default)]
struct State {
    next: HashMap<u8, usize>,
    link: Option<usize>,
    length: usize, // of the longest substring in the group
}

/// The smallest automaton that accepts every substring of a text; built letter by letter.
pub struct SuffixAutomaton {
    states: Vec<State>,
    last: usize,
}

impl SuffixAutomaton {
    pub fn new(text: &[u8]) -> Self {
        let mut automaton = SuffixAutomaton {
            states: vec![State::default()],
            last: 0,
        };
        for &b in text {
            automaton.add(b);
        }
        automaton
    }

    fn push(&mut self, state: State) -> usize {
        self.states.push(state);
        self.states.len() - 1
    }

    /// Appends one letter to the text.
    fn add(&mut self, b: u8) {
        todo!(
            "three cases: no edge anywhere on the link path; a target with length p + 1; otherwise split off a copy"
        )
    }

    /// Is `pattern` a substring of the text? One step per letter.
    pub fn contains(&self, pattern: &[u8]) -> bool {
        todo!("follow one edge per letter from state 0")
    }

    /// The number of different non-empty substrings.
    pub fn count_distinct(&self) -> usize {
        todo!("each state holds length - length(link) different substrings")
    }
}

impl Solution {
    /// LeetCode 1044 — Longest Duplicate Substring: the largest entry of the LCP array.
    pub fn longest_dup_substring(s: String) -> String {
        todo!("the position of the largest LCP value")
    }

    /// LeetCode 718 — Maximum Length of Repeated Subarray: neighbours from different arrays.
    pub fn find_length(nums1: Vec<i32>, nums2: Vec<i32>) -> i32 {
        todo!(
            "join the arrays with -1 in between; neighbours in the suffix array that come from different arrays"
        )
    }

    /// LeetCode 5 — Longest Palindromic Substring, in O(n) with Manacher.
    pub fn longest_palindrome(s: String) -> String {
        todo!(
            "the largest entry r of manacher at position i is the substring from (i - r) / 2 with length r"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// A tiny random number generator, so that the tests need no crate.
    fn random_text(seed: &mut u64, letters: u64, longest: u64) -> Vec<u8> {
        let mut next = || {
            *seed ^= *seed << 13;
            *seed ^= *seed >> 7;
            *seed ^= *seed << 17;
            *seed
        };
        let length = next() % (longest + 1);
        (0..length)
            .map(|_| b'a' + (next() % letters) as u8)
            .collect()
    }

    #[test]
    fn suffix_array_small() {
        let sa = suffix_array(b"banana");
        assert_eq!(sa, [5, 3, 1, 0, 4, 2]);
        assert_eq!(lcp_array(b"banana", &sa), [0, 1, 3, 0, 0, 2]);
        assert_eq!(find_all(b"banana", &sa, b"ana"), [1, 3]);
        assert_eq!(find_all(b"banana", &sa, b"nab"), []);
        assert_eq!(suffix_array::<u8>(&[]), []);
        assert_eq!(suffix_array(&[7]), [0]);
    }

    #[test]
    fn suffix_array_against_plain_sorting() {
        let mut seed = 42;
        for _ in 0..400 {
            let text = random_text(&mut seed, 2, 30);
            let mut slow: Vec<usize> = (0..text.len()).collect();
            slow.sort_by_key(|&i| &text[i..]);
            let sa = suffix_array(&text);
            assert_eq!(sa, slow);
            let lcp = lcp_array(&text, &sa);
            for r in 1..sa.len() {
                let (a, b) = (&text[sa[r - 1]..], &text[sa[r]..]);
                assert_eq!(lcp[r], a.iter().zip(b).take_while(|(x, y)| x == y).count());
            }
        }
    }

    #[test]
    fn automaton_against_a_set() {
        let mut seed = 7;
        for _ in 0..200 {
            let text = random_text(&mut seed, 3, 20);
            let mut all = HashSet::new();
            for i in 0..text.len() {
                for j in i + 1..=text.len() {
                    all.insert(text[i..j].to_vec());
                }
            }
            let automaton = SuffixAutomaton::new(&text);
            assert_eq!(automaton.count_distinct(), all.len());
            for _ in 0..20 {
                let probe = random_text(&mut seed, 3, 5);
                assert_eq!(
                    automaton.contains(&probe),
                    probe.is_empty() || all.contains(&probe)
                );
            }
        }
    }

    #[test]
    fn manacher_against_trying_everything() {
        let mut seed = 99;
        for _ in 0..300 {
            let text = random_text(&mut seed, 2, 25);
            let radius = manacher(&text);
            for from in 0..text.len() {
                for to in from + 1..=text.len() {
                    let part = &text[from..to];
                    let is_palindrome = part.iter().eq(part.iter().rev());
                    assert_eq!(radius[from + to] >= to - from, is_palindrome);
                }
            }
        }
    }

    #[test]
    fn longest_dup_substring_cases() {
        let solve = |s: &str| Solution::longest_dup_substring(s.to_string());
        assert_eq!(solve("banana"), "ana");
        assert_eq!(solve("abcd"), "");
    }

    #[test]
    fn find_length_cases() {
        let solve = |a: &[i32], b: &[i32]| Solution::find_length(a.to_vec(), b.to_vec());
        assert_eq!(solve(&[1, 2, 3, 2, 1], &[3, 2, 1, 4, 7]), 3);
        assert_eq!(solve(&[0, 0, 0, 0, 0], &[0, 0, 0, 0, 0]), 5);
        assert_eq!(solve(&[1], &[2]), 0);
    }

    #[test]
    fn longest_palindrome_cases() {
        let solve = |s: &str| Solution::longest_palindrome(s.to_string());
        assert_eq!(solve("babad"), "bab");
        assert_eq!(solve("cbbd"), "bb");
        assert_eq!(solve("a"), "a");
        assert_eq!(solve("forgeeksskeegfor"), "geeksskeeg");
    }
}
