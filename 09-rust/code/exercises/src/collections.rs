//! Lesson 10 — Collections (exercises). Replace each `todo!()`, then run
//! `cargo test -p exercises collections`.

use std::collections::{BTreeMap, HashMap};

/// Exercise 1: build a new Vec by looping; the input slice is only borrowed.
pub fn evens_squared(values: &[i32]) -> Vec<i32> {
    todo!("push the square of every even number into a new Vec")
}

/// Exercise 2: String length is in bytes; count both. Returns (bytes, chars).
pub fn byte_and_char_len(s: &str) -> (usize, usize) {
    todo!("len() and chars().count()")
}

/// Exercise 3: upper-case the first CHARACTER (not byte); "élan" -> "Élan"; "" -> "".
pub fn capitalize(s: &str) -> String {
    todo!("take chars(), upper-case the first, then append the rest")
}

/// Exercise 4: count words (split on whitespace, lower-cased) with the entry API.
pub fn word_count(text: &str) -> HashMap<String, usize> {
    todo!("for each word: *map.entry(word).or_insert(0) += 1")
}

/// Exercise 5: group words by their length in CHARACTERS; keys come out sorted (BTreeMap).
pub fn group_by_len(words: &[&str]) -> BTreeMap<usize, Vec<String>> {
    todo!("entry(len).or_default().push(...)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1_evens_squared() {
        assert_eq!(evens_squared(&[1, 2, 3, 4, -6]), vec![4, 16, 36]);
        assert!(evens_squared(&[]).is_empty());
        assert!(evens_squared(&[1, 3]).is_empty());
    }

    #[test]
    fn ex2_byte_and_char_len() {
        assert_eq!(byte_and_char_len("hello"), (5, 5));
        assert_eq!(byte_and_char_len("héllo"), (6, 5));
        assert_eq!(byte_and_char_len(""), (0, 0));
    }

    #[test]
    fn ex3_capitalize() {
        assert_eq!(capitalize("rust"), "Rust");
        assert_eq!(capitalize("élan"), "Élan");
        assert_eq!(capitalize(""), "");
        assert_eq!(capitalize("a"), "A");
    }

    #[test]
    fn ex4_word_count() {
        let counts = word_count("the cat and The hat");
        assert_eq!(counts.len(), 4);
        assert_eq!(counts["the"], 2);
        assert_eq!(counts["cat"], 1);
        assert!(word_count("  ").is_empty());
    }

    #[test]
    fn ex5_group_by_len() {
        let groups = group_by_len(&["fig", "apple", "kiwi", "pear", "été"]);
        let keys: Vec<usize> = groups.keys().copied().collect();
        assert_eq!(keys, vec![3, 4, 5]);
        assert_eq!(groups[&3], vec!["fig", "été"]);
        assert_eq!(groups[&4], vec!["kiwi", "pear"]);
        assert_eq!(groups[&5], vec!["apple"]);
    }
}
