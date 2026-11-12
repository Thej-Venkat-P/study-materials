//! Lesson 02 — Variables, types and mutability (solutions).

/// Exercise 1: every operand is an `f64`, so the whole expression is an `f64`.
pub fn celsius_to_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

/// Exercise 2: shadowing lets the name `text` change type from `&str` to `usize`.
#[allow(clippy::let_and_return)] // kept on purpose: it demonstrates shadowing
pub fn trimmed_length(input: &str) -> usize {
    let text = input.trim();
    let text = text.len();
    text
}

/// Exercise 3: `saturating_add` clamps at `u8::MAX` instead of panicking or wrapping.
pub fn saturating_add_u8(a: u8, b: u8) -> u8 {
    a.saturating_add(b)
}

/// Exercise 4: cast first, then divide — dividing two `u32`s would throw the fraction away.
pub fn percent_of(part: u32, whole: u32) -> f64 {
    part as f64 / whole as f64 * 100.0
}

/// Exercise 5: a `char` can be cast to `u8` (ASCII letters fit), incremented, and cast back.
pub fn next_letter(c: char) -> char {
    (c as u8 + 1) as char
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
