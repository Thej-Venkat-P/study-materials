//! Lesson 04 — Functions and expressions (solutions).

/// Exercise 1: the last expression, with no semicolon, is the return value.
pub fn plus_one(x: i32) -> i32 {
    x + 1
}

/// Exercise 2: `return` for the two special cases, a plain expression for the normal one.
pub fn clamp_to_range(value: i32, low: i32, high: i32) -> i32 {
    if value < low {
        return low;
    }
    if value > high {
        return high;
    }
    value
}

/// Exercise 3: the whole `if` chain is one expression, so it is the function's value.
pub fn fizzbuzz_word(n: u32) -> String {
    if n.is_multiple_of(15) {
        "FizzBuzz".to_string()
    } else if n.is_multiple_of(3) {
        "Fizz".to_string()
    } else if n.is_multiple_of(5) {
        "Buzz".to_string()
    } else {
        n.to_string()
    }
}

/// A small private helper: the price before any discount.
fn subtotal(price: f64, quantity: u32) -> f64 {
    price * quantity as f64
}

/// Exercise 4: build the answer from small functions.
pub fn discounted_total(price: f64, quantity: u32, discount_percent: f64) -> f64 {
    subtotal(price, quantity) * (1.0 - discount_percent / 100.0)
}

/// Exercise 5: Euclid's algorithm — a function may call itself.
pub fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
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
