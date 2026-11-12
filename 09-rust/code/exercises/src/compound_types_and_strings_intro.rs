//! Lesson 03 — Compound types and strings. Replace each `todo!()`, then run:
//!     cargo test -p exercises compound_types_and_strings_intro

/// Exercise 1: return both the sum and the product of `a` and `b`, as a tuple `(sum, product)`.
pub fn sum_and_product(a: i32, b: i32) -> (i32, i32) {
    todo!("build the tuple (a + b, a * b)")
}

/// Exercise 2: return the first and the last item of a slice as `(first, last)`.
/// The slice is never empty. Hint: `items[0]` and `items[items.len() - 1]`.
pub fn first_and_last(items: &[i32]) -> (i32, i32) {
    todo!("index the first and the last item")
}

/// Exercise 3: return `(number of chars, number of bytes)` of `text`.
/// Hint: `text.chars().count()` counts characters, `text.len()` counts bytes.
pub fn chars_and_bytes(text: &str) -> (usize, usize) {
    todo!("count characters and bytes")
}

/// Exercise 4: turn user input into a username: remove spaces at both ends, make it lowercase,
/// and replace each inner space with an underscore. `"  Ada Lovelace "` -> `"ada_lovelace"`.
/// Hint: chain `trim()`, `to_lowercase()` and `replace(' ', "_")`.
pub fn clean_username(raw: &str) -> String {
    todo!("trim, lowercase, replace spaces")
}

/// Exercise 5: add `extra` to the end of the vector and return the vector together with its
/// new length. Hint: the parameter is declared `mut` so you may push to it; take the length
/// *before* you move the vector into the tuple.
#[allow(unused_mut)] // the solution mutates `items`; the stub does not yet
pub fn append_and_count(mut items: Vec<i32>, extra: i32) -> (Vec<i32>, usize) {
    todo!("push, take len, return (items, len)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1_sum_and_product() {
        assert_eq!(sum_and_product(3, 4), (7, 12));
        assert_eq!(sum_and_product(-2, 5), (3, -10));
        assert_eq!(sum_and_product(0, 9), (9, 0));
    }

    #[test]
    fn ex2_first_and_last() {
        assert_eq!(first_and_last(&[1, 2, 3, 4]), (1, 4));
        assert_eq!(first_and_last(&[7]), (7, 7));
        let days = [31, 28, 31, 30, 31];
        assert_eq!(first_and_last(&days[1..4]), (28, 30));
    }

    #[test]
    fn ex3_chars_and_bytes() {
        assert_eq!(chars_and_bytes("hello"), (5, 5));
        assert_eq!(chars_and_bytes("héllo"), (5, 6));
        assert_eq!(chars_and_bytes(""), (0, 0));
        assert_eq!(chars_and_bytes("🦀"), (1, 4));
    }

    #[test]
    fn ex4_clean_username() {
        assert_eq!(clean_username("  Ada Lovelace "), "ada_lovelace");
        assert_eq!(clean_username("RUST"), "rust");
        assert_eq!(clean_username("  a b c  "), "a_b_c");
    }

    #[test]
    fn ex5_append_and_count() {
        assert_eq!(append_and_count(vec![1, 2], 3), (vec![1, 2, 3], 3));
        assert_eq!(append_and_count(Vec::new(), 9), (vec![9], 1));
    }
}
