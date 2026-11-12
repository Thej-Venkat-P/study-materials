//! Lesson i08 — Strings, text and formatting (exercises). Replace each `todo!()`, then run
//! `cargo test -p exercises strings_text_and_formatting`.

use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;

/// Exercise 1: the longest prefix of `text` that has at most `n` characters (not bytes).
/// It must never panic, even for multi-byte characters.
pub fn take_chars(text: &str, n: usize) -> &str {
    todo!("find the byte offset of the n-th char with char_indices, then slice up to it")
}

/// Exercise 2: capitalise the first letter of every whitespace-separated word and lowercase
/// the rest; words are joined by single spaces. `"hELLO   wORLD"` becomes `"Hello World"`.
pub fn title_case(text: &str) -> String {
    todo!("split_whitespace, uppercase the first char and lowercase the rest, join with spaces")
}

/// Exercise 3: one table row: name left-aligned in 10 columns, quantity right-aligned in 5,
/// price right-aligned in 8 with two decimals, separated by `|`.
/// `table_row("apple", 3, 1.5)` is `"apple     |    3|    1.50"`.
pub fn table_row(name: &str, qty: u32, price: f64) -> String {
    todo!(
        "use format! with width, alignment and precision specifiers: left 10, right 5, right 8 with 2 decimals"
    )
}

/// A 2-D point written as `(x, y)`.
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

/// Exercise 4a: print the point as `(3, -4)`.
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        todo!("write!(f, ...) the point as (x, y)")
    }
}

/// Exercise 4b: parse `"(3, -4)"` (spaces around the numbers allowed) into a `Point`.
/// Anything else is an `Err` with a message.
impl FromStr for Point {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        todo!("strip the parentheses, split_once(','), parse both halves after trimming")
    }
}

/// Exercise 5: replace every run of whitespace with one space and trim the ends.
/// Return `Cow::Borrowed` (no allocation) when the text is already in that form.
pub fn normalize_spaces(text: &str) -> Cow<'_, str> {
    todo!("build the normalised string; compare it with the input to choose Borrowed or Owned")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1_take_chars() {
        assert_eq!(take_chars("hello", 3), "hel");
        assert_eq!(take_chars("héllo", 2), "hé");
        assert_eq!(take_chars("😀😀😀", 2), "😀😀");
        assert_eq!(take_chars("ab", 10), "ab");
        assert_eq!(take_chars("abc", 0), "");
    }

    #[test]
    fn ex2_title_case() {
        assert_eq!(title_case("hELLO   wORLD"), "Hello World");
        assert_eq!(title_case("ada"), "Ada");
        assert_eq!(title_case(""), "");
        assert_eq!(title_case("élan vital"), "Élan Vital");
    }

    #[test]
    fn ex3_table_row() {
        assert_eq!(table_row("apple", 3, 1.5), "apple     |    3|    1.50");
        assert_eq!(
            table_row("watermelon", 12, 10.256),
            "watermelon|   12|   10.26"
        );
    }

    #[test]
    fn ex4_display() {
        assert_eq!(Point { x: 3, y: -4 }.to_string(), "(3, -4)");
        assert_eq!(format!("{}", Point { x: 0, y: 0 }), "(0, 0)");
    }

    #[test]
    fn ex4_from_str() {
        assert_eq!("(3, -4)".parse::<Point>(), Ok(Point { x: 3, y: -4 }));
        assert_eq!("( 10,20 )".parse::<Point>(), Ok(Point { x: 10, y: 20 }));
        assert!("3, 4".parse::<Point>().is_err());
        assert!("(3;4)".parse::<Point>().is_err());
        assert!("(a, 4)".parse::<Point>().is_err());
        assert!("(1, 2, 3)".parse::<Point>().is_err());
    }

    #[test]
    fn ex4_round_trip() {
        let p = Point { x: -7, y: 42 };
        assert_eq!(p.to_string().parse::<Point>(), Ok(p));
    }

    #[test]
    fn ex5_normalize_spaces() {
        assert_eq!(normalize_spaces("a  b \t c"), "a b c");
        assert_eq!(normalize_spaces("  padded  "), "padded");
        assert_eq!(normalize_spaces(""), "");
    }

    #[test]
    fn ex5_borrows_when_unchanged() {
        assert!(matches!(normalize_spaces("already fine"), Cow::Borrowed(_)));
        assert!(matches!(normalize_spaces("not  fine"), Cow::Owned(_)));
    }
}
