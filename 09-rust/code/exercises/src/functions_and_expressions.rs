//! Lesson 04 — Functions and expressions. Replace each `todo!()`, then run:
//!     cargo test -p exercises functions_and_expressions

/// Exercise 1: return `x + 1`.
/// Watch the semicolon: `x + 1;` would make the body return `()` and the build fails (E0308).
pub fn plus_one(x: i32) -> i32 {
    todo!("x + 1, without a semicolon")
}

/// Exercise 2: return `value`, limited to the range `low..=high`: below `low` give `low`,
/// above `high` give `high`. Practise `return` for the early cases and an expression for the rest.
pub fn clamp_to_range(value: i32, low: i32, high: i32) -> i32 {
    todo!("early returns, then the plain value")
}

/// Exercise 3: the classic FizzBuzz word for `n`: `"FizzBuzz"` if `n` is divisible by 15,
/// `"Fizz"` if by 3, `"Buzz"` if by 5, otherwise the number as text (`"14"`).
/// Hint: `if … else if … else` is an expression (lesson 05 covers it); `n.to_string()` makes text;
/// `n.is_multiple_of(3)` (or `n % 3 == 0`) tests divisibility.
pub fn fizzbuzz_word(n: u32) -> String {
    todo!("an if / else if / else chain that evaluates to a String")
}

/// Exercise 4: price of `quantity` items at `price` each after a discount of
/// `discount_percent` percent: `discounted_total(10.0, 3, 10.0)` is `27.0`.
/// Hint: write a small private helper function of your own below and call it.
pub fn discounted_total(price: f64, quantity: u32, discount_percent: f64) -> f64 {
    todo!("subtotal * (1 - discount / 100)")
}

/// Exercise 5: greatest common divisor with Euclid's algorithm, written as a recursive function:
/// `gcd(a, 0) = a`, otherwise `gcd(b, a % b)`. Example: `gcd(12, 18)` is `6`.
pub fn gcd(a: u64, b: u64) -> u64 {
    todo!("return a when b is 0, otherwise call gcd(b, a % b)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1_plus_one() {
        assert_eq!(plus_one(5), 6);
        assert_eq!(plus_one(-1), 0);
    }

    #[test]
    fn ex2_clamp_to_range() {
        assert_eq!(clamp_to_range(5, 0, 10), 5);
        assert_eq!(clamp_to_range(-3, 0, 10), 0);
        assert_eq!(clamp_to_range(42, 0, 10), 10);
        assert_eq!(clamp_to_range(10, 0, 10), 10);
    }

    #[test]
    fn ex3_fizzbuzz_word() {
        assert_eq!(fizzbuzz_word(1), "1");
        assert_eq!(fizzbuzz_word(3), "Fizz");
        assert_eq!(fizzbuzz_word(5), "Buzz");
        assert_eq!(fizzbuzz_word(15), "FizzBuzz");
        assert_eq!(fizzbuzz_word(14), "14");
        assert_eq!(fizzbuzz_word(30), "FizzBuzz");
    }

    #[test]
    fn ex4_discounted_total() {
        assert!((discounted_total(10.0, 3, 10.0) - 27.0).abs() < 1e-9);
        assert!((discounted_total(2.5, 4, 0.0) - 10.0).abs() < 1e-9);
        assert!((discounted_total(100.0, 1, 50.0) - 50.0).abs() < 1e-9);
        assert!(discounted_total(5.0, 0, 20.0).abs() < 1e-9);
    }

    #[test]
    fn ex5_gcd() {
        assert_eq!(gcd(12, 18), 6);
        assert_eq!(gcd(17, 5), 1);
        assert_eq!(gcd(0, 9), 9);
        assert_eq!(gcd(48, 36), 12);
    }
}
