//! DSA lesson 17 — Tries (exercises).
//!
//! The lesson is `08-dsa/17_tries.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! Run the tests with `cargo test -p exercises dsa_17` (from `09-rust/code`).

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
        todo!("Self::default()")
    }

    /// Adds `word`, creating the missing nodes on its path: O(length).
    pub fn insert(&mut self, word: String) {
        todo!(
            "let mut node = &mut self.root; per byte: node.children[slot(b)].get_or_insert_with(Box::default); then set is_word"
        )
    }

    /// The node at the end of `prefix`, or `None` if the path breaks off.
    fn walk(&self, prefix: &str) -> Option<&Node> {
        todo!("per byte: node = node.children[slot(b)].as_deref()?; return Some(node) at the end")
    }

    /// True if exactly this word was inserted.
    pub fn search(&self, word: String) -> bool {
        todo!("walk, then the node must be a word")
    }

    /// True if some inserted word starts with `prefix`.
    pub fn starts_with(&self, prefix: String) -> bool {
        todo!("walk succeeds")
    }
}

/// LeetCode 211 — Design Add and Search Words Data Structure: `.` matches any letter.
#[derive(Default)]
pub struct WordDictionary {
    trie: Trie,
}

/// Does some word below `node` match `pattern`?
fn matches(node: &Node, pattern: &[u8]) -> bool {
    todo!(
        "pattern.split_first(): None → is_word; b'.' → any existing child; a letter → only that child"
    )
}

impl WordDictionary {
    pub fn new() -> Self {
        todo!("Self::default()")
    }

    pub fn add_word(&mut self, word: String) {
        todo!("the trie already knows how to insert")
    }

    /// O(length) without dots; every `.` branches into up to 26 children.
    pub fn search(&self, word: String) -> bool {
        todo!("matches(&self.trie.root, word.as_bytes())")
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
    todo!(
        "no child for this letter → return; word.take() → found; mark the cell with '#', visit 4 neighbours, restore it"
    )
}

impl Solution {
    /// LeetCode 648 — Replace Words: replace every word by its shortest root in the dictionary.
    pub fn replace_words(dictionary: Vec<String>, sentence: String) -> String {
        todo!("insert the roots; per word walk the trie and cut the word at the first is_word node")
    }

    /// LeetCode 212 — Word Search II: one DFS over the board, guided by a trie of all words.
    pub fn find_words(board: Vec<Vec<char>>, words: Vec<String>) -> Vec<String> {
        todo!(
            "build the arena (index 0 = root, word = Some(index)); explore from every cell; map indexes back to words"
        )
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
