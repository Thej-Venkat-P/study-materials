//! DSA lesson 32 — Suffix arrays and palindromes (reference solutions).
//!
//! The lesson is `08-dsa/32_suffix_arrays_and_palindromes.ipynb`; its "In Rust" section explains them.
//! Run the tests with `cargo test -p solutions dsa_32` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

use std::collections::HashMap;

pub struct Solution;

/// The start positions of all suffixes of `s`, sorted. Works for bytes, numbers, any `Ord` type.
/// Doubling: O(n log² n).
pub fn suffix_array<T: Ord + Copy>(s: &[T]) -> Vec<usize> {
    let n = s.len();
    let mut letters = s.to_vec();
    letters.sort_unstable();
    letters.dedup();
    // Ranks start at 1, so that 0 can mean "the suffix is already at its end".
    let mut rank: Vec<usize> = s
        .iter()
        .map(|c| letters.partition_point(|x| x < c) + 1)
        .collect();
    let mut sa: Vec<usize> = (0..n).collect();
    let mut known = 0; // `rank` is right for the first `known` letters after this round
    loop {
        let key = |i: usize| {
            let second = if known == 0 {
                0
            } else {
                rank.get(i + known).copied().unwrap_or(0)
            };
            (rank[i], second)
        };
        sa.sort_unstable_by_key(|&i| key(i));
        let mut next = vec![1; n];
        for pair in sa.windows(2) {
            next[pair[1]] = next[pair[0]] + usize::from(key(pair[0]) != key(pair[1]));
        }
        let all_different = sa.last().is_none_or(|&i| next[i] == n);
        rank = next;
        known = (2 * known).max(1);
        if all_different {
            return sa;
        }
    }
}

/// Kasai: `lcp[r]` = number of equal letters at the start of the suffixes `sa[r - 1]` and `sa[r]`. O(n).
pub fn lcp_array<T: PartialEq>(s: &[T], sa: &[usize]) -> Vec<usize> {
    let mut place = vec![0; s.len()];
    for (r, &i) in sa.iter().enumerate() {
        place[i] = r;
    }
    let mut lcp = vec![0; s.len()];
    let mut h = 0;
    for i in 0..s.len() {
        if place[i] == 0 {
            h = 0; // the first suffix in sorted order has no neighbour above it
            continue;
        }
        let j = sa[place[i] - 1];
        while i.max(j) + h < s.len() && s[i + h] == s[j + h] {
            h += 1;
        }
        lcp[place[i]] = h;
        h = h.saturating_sub(1); // the next suffix shares at least h - 1 letters with its neighbour
    }
    lcp
}

/// All start positions of `pattern`, by two binary searches in the suffix array.
pub fn find_all(text: &[u8], sa: &[usize], pattern: &[u8]) -> Vec<usize> {
    let start_of = |i: usize| &text[i..text.len().min(i + pattern.len())];
    let lo = sa.partition_point(|&i| start_of(i) < pattern);
    let hi = sa.partition_point(|&i| start_of(i) <= pattern);
    let mut found = sa[lo..hi].to_vec();
    found.sort_unstable();
    found
}

/// Manacher on `#a#b#a#`: entry i is the length of the longest palindrome around position i. O(n).
pub fn manacher(s: &[u8]) -> Vec<usize> {
    let t: Vec<Option<u8>> = s
        .iter()
        .flat_map(|&b| [None, Some(b)])
        .chain([None])
        .collect();
    let mut radius = vec![0; t.len()];
    let (mut centre, mut right) = (0, 0); // the known palindrome that reaches furthest to the right
    for i in 0..t.len() {
        let mut r = if i < right {
            (right - i).min(radius[2 * centre - i]) // copy from the mirror position
        } else {
            0
        };
        while r < i && i + r + 1 < t.len() && t[i - r - 1] == t[i + r + 1] {
            r += 1;
        }
        radius[i] = r;
        if i + r > right {
            (centre, right) = (i, i + r);
        }
    }
    radius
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
        let new = self.push(State {
            next: HashMap::new(),
            link: Some(0),
            length: self.states[self.last].length + 1,
        });
        let mut at = Some(self.last);
        self.last = new;
        // Case 1: states without an edge for this letter get one to the new state.
        while let Some(p) = at {
            if self.states[p].next.contains_key(&b) {
                break;
            }
            self.states[p].next.insert(b, new);
            at = self.states[p].link;
        }
        let Some(p) = at else {
            return; // the letter is new in the text: the link stays at the start
        };
        let q = self.states[p].next[&b];
        if self.states[q].length == self.states[p].length + 1 {
            self.states[new].link = Some(q); // case 2
            return;
        }
        // Case 3: q holds longer strings too; split off the shorter ones as a copy.
        let length = self.states[p].length + 1;
        let copy = self.push(State {
            length,
            ..self.states[q].clone()
        });
        while let Some(p) = at {
            if self.states[p].next.get(&b) != Some(&q) {
                break;
            }
            self.states[p].next.insert(b, copy);
            at = self.states[p].link;
        }
        self.states[q].link = Some(copy);
        self.states[new].link = Some(copy);
    }

    /// Is `pattern` a substring of the text? One step per letter.
    pub fn contains(&self, pattern: &[u8]) -> bool {
        pattern
            .iter()
            .try_fold(0, |state, b| self.states[state].next.get(b).copied())
            .is_some()
    }

    /// The number of different non-empty substrings.
    pub fn count_distinct(&self) -> usize {
        let shorter = |s: &State| s.link.map_or(s.length, |l| self.states[l].length);
        self.states.iter().map(|s| s.length - shorter(s)).sum()
    }
}

impl Solution {
    /// LeetCode 1044 — Longest Duplicate Substring: the largest entry of the LCP array.
    pub fn longest_dup_substring(s: String) -> String {
        let sa = suffix_array(s.as_bytes());
        let lcp = lcp_array(s.as_bytes(), &sa);
        let best = (0..lcp.len()).max_by_key(|&r| lcp[r]);
        best.map_or(String::new(), |r| s[sa[r]..sa[r] + lcp[r]].to_string())
    }

    /// LeetCode 718 — Maximum Length of Repeated Subarray: neighbours from different arrays.
    pub fn find_length(nums1: Vec<i32>, nums2: Vec<i32>) -> i32 {
        let border = nums1.len();
        let mut both = nums1;
        both.push(-1); // the numbers are >= 0, so nothing matches across the border
        both.extend(nums2);
        let sa = suffix_array(&both);
        let lcp = lcp_array(&both, &sa);
        (1..sa.len())
            .filter(|&r| (sa[r - 1] < border) != (sa[r] < border))
            .map(|r| lcp[r] as i32)
            .max()
            .unwrap_or(0)
    }

    /// LeetCode 5 — Longest Palindromic Substring, in O(n) with Manacher.
    pub fn longest_palindrome(s: String) -> String {
        let radius = manacher(s.as_bytes());
        let mut best = (0, 0); // (length, position); strict comparison keeps the first one
        for (i, &r) in radius.iter().enumerate() {
            if r > best.0 {
                best = (r, i);
            }
        }
        let start = (best.1 - best.0) / 2;
        s[start..start + best.0].to_string()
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
