//! Lesson 11 — Error handling (exercises). Replace each `todo!()`, then run
//! `cargo test -p exercises error_handling`.

use std::fmt;
use std::num::ParseIntError;

/// Exercise 1: return the parse error to the caller instead of panicking.
/// Whitespace around the number is allowed.
pub fn parse_number(s: &str) -> Result<i32, ParseIntError> {
    todo!("trim, then parse; the Result is the return value")
}

/// Exercise 2: the `?` operator — add two numbers given as text.
pub fn sum_strs(a: &str, b: &str) -> Result<i32, ParseIntError> {
    todo!("use ? on each parse, then Ok(sum)")
}

/// Exercise 3: a plain String as the error type.
/// Negative input is `Err("negative input")`; otherwise the square root.
pub fn safe_sqrt(x: f64) -> Result<f64, String> {
    todo!("if x < 0.0 return Err(String::from(...)), else Ok(x.sqrt())")
}

#[derive(Debug, PartialEq)]
pub enum AgeError {
    NotANumber,
    TooOld(u32),
}

/// Exercise 4a: the conversion that `?` will use.
impl From<ParseIntError> for AgeError {
    fn from(e: ParseIntError) -> Self {
        todo!("every parse failure becomes AgeError::NotANumber")
    }
}

/// Exercise 4b: parse an age with `?`; more than 150 is `TooOld(age)`.
pub fn parse_age(s: &str) -> Result<u32, AgeError> {
    todo!("let age: u32 = s.trim().parse()?; then check the range")
}

/// Exercise 5: make the error printable for humans.
/// NotANumber -> "not a number"; TooOld(n) -> "age 200 is too old (max 150)" (use n).
impl fmt::Display for AgeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        todo!("match self and write! the message")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1_parse_number() {
        assert_eq!(parse_number(" 42 "), Ok(42));
        assert_eq!(parse_number("-7"), Ok(-7));
        assert!(parse_number("4x").is_err());
        assert!(parse_number("").is_err());
    }

    #[test]
    fn ex2_sum_strs() {
        assert_eq!(sum_strs("20", "22"), Ok(42));
        assert!(sum_strs("20", "oops").is_err());
        assert!(sum_strs("oops", "20").is_err());
    }

    #[test]
    fn ex3_safe_sqrt() {
        assert_eq!(safe_sqrt(9.0), Ok(3.0));
        assert_eq!(safe_sqrt(0.0), Ok(0.0));
        assert_eq!(safe_sqrt(-1.0), Err(String::from("negative input")));
    }

    #[test]
    fn ex4_parse_age() {
        assert_eq!(parse_age("30"), Ok(30));
        assert_eq!(parse_age(" 150 "), Ok(150));
        assert_eq!(parse_age("151"), Err(AgeError::TooOld(151)));
        assert_eq!(parse_age("abc"), Err(AgeError::NotANumber));
        assert_eq!(parse_age("-3"), Err(AgeError::NotANumber));
    }

    #[test]
    fn ex5_display() {
        assert_eq!(AgeError::NotANumber.to_string(), "not a number");
        assert_eq!(
            AgeError::TooOld(200).to_string(),
            "age 200 is too old (max 150)"
        );
    }
}
