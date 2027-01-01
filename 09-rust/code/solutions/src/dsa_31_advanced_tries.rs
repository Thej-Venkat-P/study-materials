//! DSA lesson 31 — Advanced tries (reference solutions).
//!
//! The lesson is `08-dsa/31_advanced_tries.ipynb`; its "In Rust" section explains them.
//! Run the tests with `cargo test -p solutions dsa_31` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

use std::collections::VecDeque;

pub struct Solution;

/// A node of the radix trie: the edges to its children carry whole byte strings.
#[derive(Default)]
struct RadixNode {
    is_word: bool,
    children: Vec<(Vec<u8>, RadixNode)>, // no two labels start with the same byte
}

/// A set of words in which every chain of single children is one edge.
#[derive(Default)]
pub struct RadixTrie {
    root: RadixNode,
}

/// How many bytes at the beginning are equal?
fn common_prefix(a: &[u8], b: &[u8]) -> usize {
    a.iter().zip(b).take_while(|(x, y)| x == y).count()
}

impl RadixTrie {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a word; returns false if it was there already.
    pub fn insert(&mut self, word: &str) -> bool {
        let mut node = &mut self.root;
        let mut rest = word.as_bytes();
        while let Some(&first) = rest.first() {
            let Some(i) = node.children.iter().position(|(l, _)| l[0] == first) else {
                let leaf = RadixNode {
                    is_word: true,
                    children: Vec::new(),
                };
                node.children.push((rest.to_vec(), leaf)); // case 1: no edge starts like this
                return true;
            };
            let same = common_prefix(&node.children[i].0, rest);
            if same < node.children[i].0.len() {
                // case 3: only a part of the label fits, so split the edge there
                let (label, lower) = std::mem::take(&mut node.children[i]);
                let middle = RadixNode {
                    is_word: false,
                    children: vec![(label[same..].to_vec(), lower)],
                };
                node.children[i] = (label[..same].to_vec(), middle);
            }
            node = &mut node.children[i].1; // case 2: the whole label fits, go down
            rest = &rest[same..];
        }
        !std::mem::replace(&mut node.is_word, true)
    }

    /// True if exactly this word was inserted.
    pub fn contains(&self, word: &str) -> bool {
        let mut node = &self.root;
        let mut rest = word.as_bytes();
        while !rest.is_empty() {
            let Some((label, child)) = node.children.iter().find(|(l, _)| rest.starts_with(l))
            else {
                return false;
            };
            node = child;
            rest = &rest[label.len()..];
        }
        node.is_word
    }

    /// The longest stored word that is a prefix of `text`, as a router does it with addresses.
    pub fn longest_prefix<'t>(&self, text: &'t str) -> Option<&'t str> {
        let mut node = &self.root;
        let mut used = 0;
        let mut best = node.is_word.then_some(0);
        while let Some((label, child)) = node
            .children
            .iter()
            .find(|(l, _)| text.as_bytes()[used..].starts_with(l))
        {
            node = child;
            used += label.len();
            if node.is_word {
                best = Some(used); // a longer match than before
            }
        }
        best.map(|end| &text[..end])
    }

    /// Nodes including the root; never more than two per word, plus the root.
    pub fn node_count(&self) -> usize {
        let mut stack = vec![&self.root];
        let mut count = 0;
        while let Some(node) = stack.pop() {
            count += 1;
            stack.extend(node.children.iter().map(|(_, child)| child));
        }
        count
    }
}

/// Aho–Corasick for lowercase words: every state knows its next state for every letter.
pub struct AhoCorasick {
    next: Vec<[usize; 26]>,
    word: Vec<Option<usize>>, // the word that ends exactly in this state
    shorter: Vec<usize>,      // the next state on the failure path in which a word ends; 0 = none
    lengths: Vec<usize>,
}

impl AhoCorasick {
    pub fn new(words: &[&str]) -> Self {
        let mut ac = AhoCorasick {
            next: vec![[0; 26]],
            word: vec![None],
            shorter: vec![0],
            lengths: words.iter().map(|w| w.len()).collect(),
        };
        for (i, word) in words.iter().enumerate() {
            let mut state = 0;
            for b in word.bytes() {
                let c = (b - b'a') as usize;
                if ac.next[state][c] == 0 {
                    ac.next[state][c] = ac.next.len();
                    ac.next.push([0; 26]);
                    ac.word.push(None);
                    ac.shorter.push(0);
                }
                state = ac.next[state][c];
            }
            ac.word[state] = Some(i);
        }
        ac.link();
        ac
    }

    /// Breadth-first: sets the failure links and fills the missing transitions.
    fn link(&mut self) {
        let mut fail = vec![0; self.next.len()];
        let mut queue: VecDeque<usize> = self.next[0].iter().copied().filter(|&s| s != 0).collect();
        while let Some(state) = queue.pop_front() {
            let back = fail[state]; // shorter than `state`, so it is finished already
            self.shorter[state] = if self.word[back].is_some() {
                back
            } else {
                self.shorter[back]
            };
            for c in 0..26 {
                let child = self.next[state][c];
                if child == 0 {
                    self.next[state][c] = self.next[back][c]; // no child: continue as the shorter state would
                } else {
                    fail[child] = self.next[back][c];
                    queue.push_back(child);
                }
            }
        }
    }

    /// All occurrences as (start, word number), in the order in which they end.
    pub fn find_all(&self, text: &str) -> Vec<(usize, usize)> {
        let mut found = Vec::new();
        let mut state = 0;
        for (i, b) in text.bytes().enumerate() {
            state = self.next[state][(b - b'a') as usize];
            let mut s = if self.word[state].is_some() {
                state
            } else {
                self.shorter[state]
            };
            while s != 0 {
                if let Some(w) = self.word[s] {
                    found.push((i + 1 - self.lengths[w], w));
                }
                s = self.shorter[s];
            }
        }
        found
    }
}

/// LeetCode 1032 — Stream of Characters.
pub struct StreamChecker {
    automaton: AhoCorasick,
    state: usize,
}

impl StreamChecker {
    pub fn new(words: Vec<String>) -> Self {
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        StreamChecker {
            automaton: AhoCorasick::new(&words),
            state: 0,
        }
    }

    /// Does one of the words end with this letter of the stream?
    pub fn query(&mut self, letter: char) -> bool {
        self.state = self.automaton.next[self.state][(letter as u8 - b'a') as usize];
        self.automaton.word[self.state].is_some() || self.automaton.shorter[self.state] != 0
    }
}

impl Solution {
    /// LeetCode 1707 — Maximum XOR With an Element From Array: sort the queries by their limit.
    pub fn maximize_xor(nums: Vec<i32>, queries: Vec<Vec<i32>>) -> Vec<i32> {
        let mut nums = nums;
        nums.sort_unstable();
        let mut order: Vec<usize> = (0..queries.len()).collect();
        order.sort_unstable_by_key(|&q| queries[q][1]);
        let mut trie: Vec<[usize; 2]> = vec![[0, 0]]; // 0 = no child, because nothing leads to the root
        let mut answer = vec![-1; queries.len()];
        let mut waiting = nums.iter().copied().peekable();
        for q in order {
            let (x, limit) = (queries[q][0], queries[q][1]);
            while let Some(num) = waiting.next_if(|&num| num <= limit) {
                let mut node = 0;
                for shift in (0..30).rev() {
                    let bit = (num >> shift & 1) as usize;
                    if trie[node][bit] == 0 {
                        trie[node][bit] = trie.len();
                        trie.push([0, 0]);
                    }
                    node = trie[node][bit];
                }
            }
            if trie.len() == 1 {
                continue; // no number is small enough
            }
            let (mut node, mut best) = (0, 0);
            for shift in (0..30).rev() {
                let bit = (x >> shift & 1) as usize;
                if trie[node][1 - bit] != 0 {
                    best |= 1 << shift; // the opposite bit exists: this position becomes 1
                    node = trie[node][1 - bit];
                } else {
                    node = trie[node][bit];
                }
            }
            answer[q] = best;
        }
        answer
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// A tiny random number generator, so that the tests need no crate.
    fn next(seed: &mut u64) -> u64 {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        *seed
    }

    fn random_word(seed: &mut u64, letters: u64, longest: u64) -> String {
        let length = 1 + next(seed) % longest;
        (0..length)
            .map(|_| (b'a' + (next(seed) % letters) as u8) as char)
            .collect()
    }

    #[test]
    fn radix_trie_small() {
        let mut trie = RadixTrie::new();
        assert!(trie.insert("romane"));
        assert_eq!(trie.node_count(), 2); // the root and one leaf
        assert!(trie.insert("romanus"));
        assert_eq!(trie.node_count(), 4); // roman + e, us
        assert!(trie.insert("rom"));
        assert!(!trie.insert("rom"));
        assert!(trie.contains("rom") && trie.contains("romanus"));
        assert!(!trie.contains("roman") && !trie.contains("romanu") && !trie.contains(""));
        assert_eq!(trie.longest_prefix("romantic"), Some("rom"));
        assert_eq!(trie.longest_prefix("romanesque"), Some("romane"));
        assert_eq!(trie.longest_prefix("paris"), None);
    }

    #[test]
    fn radix_trie_against_a_set() {
        let mut seed = 7;
        let mut trie = RadixTrie::new();
        let mut slow = BTreeSet::new();
        for _ in 0..800 {
            let word = random_word(&mut seed, 3, 7);
            assert_eq!(trie.insert(&word), slow.insert(word));
            let probe = random_word(&mut seed, 3, 7);
            assert_eq!(trie.contains(&probe), slow.contains(&probe));
            let longest = (0..=probe.len()).rev().map(|end| &probe[..end]);
            assert_eq!(
                trie.longest_prefix(&probe),
                longest.into_iter().find(|p| slow.contains(*p))
            );
            assert!(trie.node_count() <= 2 * slow.len() + 1);
        }
    }

    #[test]
    fn aho_corasick_small() {
        let ac = AhoCorasick::new(&["he", "she", "his", "hers"]);
        assert_eq!(ac.find_all("ushers"), [(1, 1), (2, 0), (2, 3)]);
        assert_eq!(ac.find_all("xyz"), []);
    }

    #[test]
    fn aho_corasick_against_simple_search() {
        let mut seed = 99;
        for _ in 0..200 {
            let words: BTreeSet<String> = (0..6).map(|_| random_word(&mut seed, 2, 5)).collect();
            let words: Vec<&str> = words.iter().map(String::as_str).collect();
            let text = random_word(&mut seed, 2, 40);
            let mut expected = Vec::new();
            for (w, word) in words.iter().enumerate() {
                for start in 0..text.len() {
                    if text[start..].starts_with(word) {
                        expected.push((start, w));
                    }
                }
            }
            let mut found = AhoCorasick::new(&words).find_all(&text);
            found.sort_unstable();
            expected.sort_unstable();
            assert_eq!(found, expected, "{words:?} in {text}");
        }
    }

    #[test]
    fn stream_checker_cases() {
        let words = ["cd", "f", "kl"].map(String::from).to_vec();
        let mut checker = StreamChecker::new(words);
        let hits: String = "abcdefghijkl"
            .chars()
            .filter(|&c| checker.query(c))
            .collect();
        assert_eq!(hits, "dfl");
    }

    #[test]
    fn maximize_xor_cases() {
        let ask = |nums: &[i32], queries: &[[i32; 2]]| {
            Solution::maximize_xor(nums.to_vec(), queries.iter().map(|q| q.to_vec()).collect())
        };
        assert_eq!(ask(&[0, 1, 2, 3, 4], &[[3, 1], [1, 3], [5, 6]]), [3, 3, 7]);
        assert_eq!(
            ask(&[5, 2, 4, 6, 6, 3], &[[12, 4], [8, 1], [6, 3]]),
            [15, -1, 5]
        );
        assert_eq!(
            ask(&[1_000_000_000], &[[0, 1_000_000_000]]),
            [1_000_000_000]
        );
    }
}
