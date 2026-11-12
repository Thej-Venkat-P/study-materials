//! Lesson 11 — Error handling (reference solutions).

use std::fmt;
use std::num::ParseIntError;

pub fn parse_number(s: &str) -> Result<i32, ParseIntError> {
    s.trim().parse()
}

pub fn sum_strs(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.trim().parse()?;
    let y: i32 = b.trim().parse()?;
    Ok(x + y)
}

pub fn safe_sqrt(x: f64) -> Result<f64, String> {
    if x < 0.0 {
        Err(String::from("negative input"))
    } else {
        Ok(x.sqrt())
    }
}

#[derive(Debug, PartialEq)]
pub enum AgeError {
    NotANumber,
    TooOld(u32),
}

impl From<ParseIntError> for AgeError {
    fn from(_e: ParseIntError) -> Self {
        AgeError::NotANumber
    }
}

pub fn parse_age(s: &str) -> Result<u32, AgeError> {
    let age: u32 = s.trim().parse()?;
    if age > 150 {
        return Err(AgeError::TooOld(age));
    }
    Ok(age)
}

impl fmt::Display for AgeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AgeError::NotANumber => write!(f, "not a number"),
            AgeError::TooOld(n) => write!(f, "age {n} is too old (max 150)"),
        }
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
