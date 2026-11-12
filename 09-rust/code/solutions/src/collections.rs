//! Lesson 10 — Collections (reference solutions).

use std::collections::{BTreeMap, HashMap};

pub fn evens_squared(values: &[i32]) -> Vec<i32> {
    let mut out = Vec::new();
    for &v in values {
        if v % 2 == 0 {
            out.push(v * v);
        }
    }
    out
}

pub fn byte_and_char_len(s: &str) -> (usize, usize) {
    (s.len(), s.chars().count())
}

pub fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

pub fn word_count(text: &str) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        *map.entry(word.to_lowercase()).or_insert(0) += 1;
    }
    map
}

pub fn group_by_len(words: &[&str]) -> BTreeMap<usize, Vec<String>> {
    let mut groups: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for word in words {
        groups
            .entry(word.chars().count())
            .or_default()
            .push(word.to_string());
    }
    groups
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
