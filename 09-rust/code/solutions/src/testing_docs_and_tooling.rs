//! Lesson i07 — Testing, docs and tooling (solutions). Reference solutions; run `cargo test -p solutions`.
//!
//! This module is a small playground for the lesson's ideas: unit tests, `#[should_panic]`,
//! `Result`-returning tests and doc tests. The doc comments below contain runnable examples.

/// Formats a number with its English ordinal suffix. (Provided: already finished.)
///
/// # Examples
///
/// ```
/// use solutions::testing_docs_and_tooling::ordinal;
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
/// use solutions::testing_docs_and_tooling::parse_percent;
///
/// assert_eq!(parse_percent("42%"), Ok(42));
/// assert!(parse_percent("101").is_err());
/// ```
pub fn parse_percent(text: &str) -> Result<u8, String> {
    let digits = text.trim().trim_end_matches('%');
    let value: u8 = digits
        .parse()
        .map_err(|_| format!("not a whole number: {text:?}"))?;
    if value > 100 {
        return Err(format!("{value} is above 100"));
    }
    Ok(value)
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
/// use solutions::testing_docs_and_tooling::average;
///
/// assert_eq!(average(&[1.0, 2.0, 6.0]), 3.0);
/// ```
pub fn average(values: &[f64]) -> f64 {
    assert!(!values.is_empty(), "cannot average an empty slice");
    values.iter().sum::<f64>() / values.len() as f64
}

/// Exercise 3: turn a title into a URL slug: lowercase, letters and digits kept, every run
/// of other characters becomes a single `-`, no `-` at the start or end.
///
/// # Examples
///
/// ```
/// use solutions::testing_docs_and_tooling::slugify;
///
/// assert_eq!(slugify("Hello, World!"), "hello-world");
/// ```
pub fn slugify(title: &str) -> String {
    let mut slug = String::new();
    for ch in title.chars() {
        if ch.is_alphanumeric() {
            slug.extend(ch.to_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    if slug.ends_with('-') {
        slug.pop();
    }
    slug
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
        self.items.push(value);
    }

    /// Removes and returns the top value, or `None` if the stack is empty.
    pub fn pop(&mut self) -> Option<i32> {
        self.items.pop()
    }

    /// The top value without removing it.
    pub fn peek(&self) -> Option<&i32> {
        self.items.last()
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
    if text.is_empty() {
        return Err("empty numeral".to_string());
    }
    let mut digits = Vec::new();
    for ch in text.chars() {
        let value = match ch {
            'I' => 1,
            'V' => 5,
            'X' => 10,
            'L' => 50,
            'C' => 100,
            'D' => 500,
            'M' => 1000,
            other => return Err(format!("not a Roman digit: {other:?}")),
        };
        digits.push(value);
    }
    let mut total = 0;
    for (i, &value) in digits.iter().enumerate() {
        if digits.get(i + 1).is_some_and(|&next| next > value) {
            total -= value;
        } else {
            total += value;
        }
    }
    Ok(total as u32)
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
