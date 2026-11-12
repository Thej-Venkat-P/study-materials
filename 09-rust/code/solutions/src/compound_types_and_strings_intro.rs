//! Lesson 03 — Compound types and strings (solutions).

/// Exercise 1: a tuple expression `(a, b)` is a value like any other.
pub fn sum_and_product(a: i32, b: i32) -> (i32, i32) {
    (a + b, a * b)
}

/// Exercise 2: indexing a slice; the last index is `len() - 1`.
pub fn first_and_last(items: &[i32]) -> (i32, i32) {
    (items[0], items[items.len() - 1])
}

/// Exercise 3: `len()` counts bytes, `chars().count()` counts characters.
pub fn chars_and_bytes(text: &str) -> (usize, usize) {
    (text.chars().count(), text.len())
}

/// Exercise 4: each method returns a new value, so the calls chain.
pub fn clean_username(raw: &str) -> String {
    raw.trim().to_lowercase().replace(' ', "_")
}

/// Exercise 5: push, read the length, then move the vector into the result tuple.
pub fn append_and_count(mut items: Vec<i32>, extra: i32) -> (Vec<i32>, usize) {
    items.push(extra);
    let count = items.len();
    (items, count)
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
