//! DSA lesson 17 — Tries (reference solutions).
//!
//! The lesson is `08-dsa/17_tries.ipynb`; its "In Rust" section explains them.
//! Run the tests with `cargo test -p solutions dsa_17` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

pub struct Solution;

/// A trie node for lowercase words: one slot per letter, `None` where no word continues.
#[derive(Default)]
struct Node {
    children: [Option<Box<Node>>; 26],
    is_word: bool,
}

/// The child slot of an ASCII lowercase letter.
fn slot(b: u8) -> usize {
    (b - b'a') as usize
}

/// LeetCode 208 — Implement Trie (Prefix Tree).
#[derive(Default)]
pub struct Trie {
    root: Node,
}

impl Trie {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `word`, creating the missing nodes on its path: O(length).
    pub fn insert(&mut self, word: String) {
        let mut node = &mut self.root;
        for b in word.bytes() {
            node = node.children[slot(b)].get_or_insert_with(Box::default);
        }
        node.is_word = true;
    }

    /// The node at the end of `prefix`, or `None` if the path breaks off.
    fn walk(&self, prefix: &str) -> Option<&Node> {
        let mut node = &self.root;
        for b in prefix.bytes() {
            node = node.children[slot(b)].as_deref()?; // Option<Box<Node>> → Option<&Node>
        }
        Some(node)
    }

    /// True if exactly this word was inserted.
    pub fn search(&self, word: String) -> bool {
        self.walk(&word).is_some_and(|node| node.is_word)
    }

    /// True if some inserted word starts with `prefix`.
    pub fn starts_with(&self, prefix: String) -> bool {
        self.walk(&prefix).is_some()
    }
}

/// LeetCode 211 — Design Add and Search Words Data Structure: `.` matches any letter.
#[derive(Default)]
pub struct WordDictionary {
    trie: Trie,
}

/// Does some word below `node` match `pattern`?
fn matches(node: &Node, pattern: &[u8]) -> bool {
    match pattern.split_first() {
        None => node.is_word,
        Some((b'.', rest)) => node.children.iter().flatten().any(|c| matches(c, rest)),
        Some((&b, rest)) => node.children[slot(b)]
            .as_deref()
            .is_some_and(|c| matches(c, rest)),
    }
}

impl WordDictionary {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_word(&mut self, word: String) {
        self.trie.insert(word);
    }

    /// O(length) without dots; every `.` branches into up to 26 children.
    pub fn search(&self, word: String) -> bool {
        matches(&self.trie.root, word.as_bytes())
    }
}

/// A trie node in an arena: children are indexes into a `Vec`, 0 (the root) means "none".
#[derive(Default)]
struct ArenaNode {
    children: [usize; 26],
    word: Option<usize>, // index into `words` if a word ends here
}

/// Depth-first search of the board and the trie together (for `find_words`).
fn explore(
    board: &mut [Vec<char>],
    (r, c): (usize, usize),
    trie: &mut [ArenaNode],
    node: usize,
    found: &mut Vec<usize>,
) {
    let ch = board[r][c];
    if !ch.is_ascii_lowercase() {
        return; // '#': already on the current path
    }
    let next = trie[node].children[slot(ch as u8)];
    if next == 0 {
        return; // no word continues with this letter
    }
    if let Some(w) = trie[next].word.take() {
        found.push(w); // take() leaves None behind, so each word is reported once
    }
    board[r][c] = '#';
    if r > 0 {
        explore(board, (r - 1, c), trie, next, found);
    }
    if r + 1 < board.len() {
        explore(board, (r + 1, c), trie, next, found);
    }
    if c > 0 {
        explore(board, (r, c - 1), trie, next, found);
    }
    if c + 1 < board[r].len() {
        explore(board, (r, c + 1), trie, next, found);
    }
    board[r][c] = ch;
}

impl Solution {
    /// LeetCode 648 — Replace Words: replace every word by its shortest root in the dictionary.
    pub fn replace_words(dictionary: Vec<String>, sentence: String) -> String {
        let mut trie = Trie::new();
        for root in dictionary {
            trie.insert(root);
        }
        let shortest_root = |word: &str| -> usize {
            let mut node = &trie.root;
            for (i, b) in word.bytes().enumerate() {
                match node.children[slot(b)].as_deref() {
                    None => return word.len(), // no root on this path: keep the word
                    Some(child) if child.is_word => return i + 1,
                    Some(child) => node = child,
                }
            }
            word.len()
        };
        let words: Vec<&str> = sentence
            .split(' ')
            .map(|w| &w[..shortest_root(w)])
            .collect();
        words.join(" ")
    }

    /// LeetCode 212 — Word Search II: one DFS over the board, guided by a trie of all words.
    pub fn find_words(board: Vec<Vec<char>>, words: Vec<String>) -> Vec<String> {
        let mut trie = vec![ArenaNode::default()]; // index 0 is the root
        for (w, word) in words.iter().enumerate() {
            let mut node = 0;
            for b in word.bytes() {
                if trie[node].children[slot(b)] == 0 {
                    trie[node].children[slot(b)] = trie.len();
                    trie.push(ArenaNode::default());
                }
                node = trie[node].children[slot(b)];
            }
            trie[node].word = Some(w);
        }
        let mut board = board;
        let mut found = Vec::new();
        for r in 0..board.len() {
            for c in 0..board[r].len() {
                explore(&mut board, (r, c), &mut trie, 0, &mut found);
            }
        }
        found.into_iter().map(|w| words[w].clone()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    #[test]
    fn trie_cases() {
        let mut t = Trie::new();
        assert!(!t.search("a".into()));
        t.insert("apple".into());
        assert!(t.search("apple".into()));
        assert!(!t.search("app".into())); // a prefix, not a word
        assert!(t.starts_with("app".into()));
        assert!(!t.starts_with("apx".into()));
        t.insert("app".into());
        assert!(t.search("app".into()));
        assert!(!t.search("apples".into()));
    }

    #[test]
    fn word_dictionary_cases() {
        let mut d = WordDictionary::new();
        for w in ["bad", "dad", "mad"] {
            d.add_word(w.into());
        }
        assert!(!d.search("pad".into()));
        assert!(d.search("bad".into()));
        assert!(d.search(".ad".into()));
        assert!(d.search("b..".into()));
        assert!(!d.search("b.".into())); // right letters, wrong length
        assert!(!d.search("....".into()));
    }

    #[test]
    fn replace_words_cases() {
        let got = Solution::replace_words(
            strings(&["cat", "bat", "rat"]),
            "the cattle was rattled by the battery".into(),
        );
        assert_eq!(got, "the cat was rat by the bat");
        let got = Solution::replace_words(strings(&["a", "aa", "ab"]), "aadsf bb abc".into());
        assert_eq!(got, "a bb a"); // the shortest root wins
    }

    #[test]
    fn find_words_cases() {
        let board = |rows: &[&str]| -> Vec<Vec<char>> {
            rows.iter().map(|r| r.chars().collect()).collect()
        };
        let mut got = Solution::find_words(
            board(&["oaan", "etae", "ihkr", "iflv"]),
            strings(&["oath", "pea", "eat", "rain"]),
        );
        got.sort();
        assert_eq!(got, strings(&["eat", "oath"]));
        // "abcb" would need the same b twice
        assert!(Solution::find_words(board(&["ab", "cd"]), strings(&["abcb"])).is_empty());
        // a word on many paths is reported once; one word may be a prefix of another
        let mut got = Solution::find_words(board(&["aa", "aa"]), strings(&["aa", "aaa"]));
        got.sort();
        assert_eq!(got, strings(&["aa", "aaa"]));
    }
}
