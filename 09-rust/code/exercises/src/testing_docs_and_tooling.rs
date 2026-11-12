//! Lesson i07 — Testing, docs and tooling (exercises). Replace each `todo!()`, then run
//! `cargo test -p exercises testing_docs_and_tooling` (unit tests and doc tests).
//!
//! This module is a small playground for the lesson's ideas: unit tests, `#[should_panic]`,
//! `Result`-returning tests and doc tests. The doc comments below contain runnable examples.

/// Formats a number with its English ordinal suffix. (Provided: already finished.)
///
/// # Examples
///
/// ```
/// use exercises::testing_docs_and_tooling::ordinal;
///
/// assert_eq!(ordinal(1), "1st");
/// assert_eq!(ordinal(12), "12th");
/// assert_eq!(ordinal(23), "23rd");
/// ```
pub fn ordinal(n: u32) -> String {
    let suffix = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

/// Exercise 1: parse a percentage written as `"42"` or `"42%"` (surrounding spaces allowed).
///
/// # Errors
///
/// Returns `Err` with a message if the text is not a whole number or is above 100.
///
/// # Examples
///
/// ```
/// use exercises::testing_docs_and_tooling::parse_percent;
///
/// assert_eq!(parse_percent("42%"), Ok(42));
/// assert!(parse_percent("101").is_err());
/// ```
pub fn parse_percent(text: &str) -> Result<u8, String> {
    todo!("trim, strip an optional trailing %, parse as u8, reject values above 100")
}

/// Exercise 2: the arithmetic mean of `values`.
///
/// # Panics
///
/// Panics with a message containing `"empty"` if `values` is empty.
///
/// # Examples
///
/// ```
/// use exercises::testing_docs_and_tooling::average;
///
/// assert_eq!(average(&[1.0, 2.0, 6.0]), 3.0);
/// ```
pub fn average(values: &[f64]) -> f64 {
    todo!(
        "panic (with the required word in the message) when there are no values; otherwise sum / count"
    )
}

/// Exercise 3: turn a title into a URL slug: lowercase, letters and digits kept, every run
/// of other characters becomes a single `-`, no `-` at the start or end.
///
/// # Examples
///
/// ```
/// use exercises::testing_docs_and_tooling::slugify;
///
/// assert_eq!(slugify("Hello, World!"), "hello-world");
/// ```
pub fn slugify(title: &str) -> String {
    todo!("walk the characters; keep alphanumerics lowercased; collapse other runs into one dash")
}

/// Exercise 4: a stack of `i32` values (last in, first out).
#[derive(Debug, Default)]
pub struct Stack {
    items: Vec<i32>,
}

impl Stack {
    /// An empty stack.
    pub fn new() -> Self {
        Stack { items: Vec::new() }
    }

    /// Puts `value` on top.
    pub fn push(&mut self, value: i32) {
        todo!("push onto self.items")
    }

    /// Removes and returns the top value, or `None` if the stack is empty.
    pub fn pop(&mut self) -> Option<i32> {
        todo!("pop from self.items")
    }

    /// The top value without removing it.
    pub fn peek(&self) -> Option<&i32> {
        todo!("last element of self.items")
    }

    /// How many values are stored.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// True if nothing is stored.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

/// Exercise 5: convert a Roman numeral (`I V X L C D M`, subtractive pairs such as `IV`) to a
/// number.
///
/// # Errors
///
/// Returns `Err` for an empty string or a character that is not a Roman digit.
pub fn roman_to_int(text: &str) -> Result<u32, String> {
    todo!("map each letter to a value; subtract it if a bigger one follows, otherwise add it")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinal_suffixes() {
        assert_eq!(ordinal(2), "2nd");
        assert_eq!(ordinal(11), "11th");
        assert_eq!(ordinal(101), "101st");
    }

    #[test]
    fn ex1_parse_percent_ok() {
        assert_eq!(parse_percent("42%"), Ok(42));
        assert_eq!(parse_percent(" 7 "), Ok(7));
        assert_eq!(parse_percent("0"), Ok(0));
        assert_eq!(parse_percent("100%"), Ok(100));
    }

    #[test]
    fn ex1_parse_percent_errors() {
        assert!(parse_percent("101").is_err());
        assert!(parse_percent("abc").is_err());
        assert!(parse_percent("").is_err());
        assert!(parse_percent("-5%").is_err());
    }

    #[test]
    fn ex2_average() {
        assert_eq!(average(&[2.0, 4.0]), 3.0);
        assert_eq!(average(&[5.0]), 5.0);
    }

    #[test]
    #[should_panic(expected = "empty")]
    fn ex2_average_of_nothing_panics() {
        average(&[]);
    }

    #[test]
    fn ex3_slugify() {
        assert_eq!(slugify("Hello, World!"), "hello-world");
        assert_eq!(slugify("  Rust   2024 edition  "), "rust-2024-edition");
        assert_eq!(slugify("---"), "");
        assert_eq!(slugify("Already-a-slug"), "already-a-slug");
    }

    #[test]
    fn ex4_stack() {
        let mut s = Stack::new();
        assert!(s.is_empty());
        s.push(1);
        s.push(2);
        s.push(3);
        assert_eq!(s.len(), 3);
        assert_eq!(s.peek(), Some(&3));
        assert_eq!(s.pop(), Some(3));
        assert_eq!(s.pop(), Some(2));
        assert_eq!(s.len(), 1);
        assert_eq!(s.pop(), Some(1));
        assert_eq!(s.pop(), None);
        assert_eq!(s.peek(), None);
    }

    #[test]
    fn ex5_roman_numerals() -> Result<(), String> {
        assert_eq!(roman_to_int("III")?, 3);
        assert_eq!(roman_to_int("IV")?, 4);
        assert_eq!(roman_to_int("IX")?, 9);
        assert_eq!(roman_to_int("LVIII")?, 58);
        assert_eq!(roman_to_int("MCMXCIV")?, 1994);
        Ok(())
    }

    #[test]
    fn ex5_roman_errors() {
        assert!(roman_to_int("").is_err());
        assert!(roman_to_int("ABC").is_err());
    }
}
