//! Lesson 02 — Variables, types and mutability. Replace each `todo!()`, then run:
//!     cargo test -p exercises variables_types_and_mutability

/// Exercise 1: convert degrees Celsius to Fahrenheit: `c * 9 / 5 + 32`.
/// Hint: `f64` literals need a decimal point (`9.0`, not `9`) — Rust never mixes integer and float.
pub fn celsius_to_fahrenheit(c: f64) -> f64 {
    todo!("c * 9.0 / 5.0 + 32.0")
}

/// Exercise 2: return the length of `input` after removing spaces at both ends.
/// Hint: use *shadowing* — `let text = input.trim();` then `let text = text.len();`
/// (the second `text` is a number, the first was a string).
pub fn trimmed_length(input: &str) -> usize {
    todo!("trim, then take the length")
}

/// Exercise 3: add two `u8` values, but stop at 255 instead of overflowing.
/// Hint: integers have a method `saturating_add`.
pub fn saturating_add_u8(a: u8, b: u8) -> u8 {
    todo!("a.saturating_add(b)")
}

/// Exercise 4: what percentage of `whole` is `part`? `percent_of(1, 4)` is `25.0`.
/// Hint: cast both numbers to `f64` with `as` before dividing; an `u32` division would round down.
pub fn percent_of(part: u32, whole: u32) -> f64 {
    todo!("part as f64 / whole as f64 * 100.0")
}

/// Exercise 5: return the next letter of the alphabet. The input is always a lowercase
/// ASCII letter from `'a'` to `'y'`.
/// Hint: `char` -> `u8` with `as`, add 1, and `u8` -> `char` with `as` again.
pub fn next_letter(c: char) -> char {
    todo!("(c as u8 + 1) as char")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1_celsius_to_fahrenheit() {
        assert_eq!(celsius_to_fahrenheit(100.0), 212.0);
        assert_eq!(celsius_to_fahrenheit(-40.0), -40.0);
        assert!((celsius_to_fahrenheit(37.0) - 98.6).abs() < 1e-9);
    }

    #[test]
    fn ex2_trimmed_length() {
        assert_eq!(trimmed_length("  hello  "), 5);
        assert_eq!(trimmed_length("no-spaces"), 9);
        assert_eq!(trimmed_length("   "), 0);
    }

    #[test]
    fn ex3_saturating_add_u8() {
        assert_eq!(saturating_add_u8(1, 2), 3);
        assert_eq!(saturating_add_u8(250, 10), 255);
        assert_eq!(saturating_add_u8(255, 255), 255);
    }

    #[test]
    fn ex4_percent_of() {
        assert_eq!(percent_of(1, 4), 25.0);
        assert_eq!(percent_of(0, 10), 0.0);
        assert!((percent_of(1, 3) - 33.333_333_333_333_336).abs() < 1e-9);
    }

    #[test]
    fn ex5_next_letter() {
        assert_eq!(next_letter('a'), 'b');
        assert_eq!(next_letter('m'), 'n');
        assert_eq!(next_letter('y'), 'z');
    }
}
