//! Lesson 09 — Enums and pattern matching (exercises). Replace each `todo!()`, then run
//! `cargo test -p exercises enums_and_pattern_matching`.

#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Circle(f64),
    Rect { width: f64, height: f64 },
    Triangle(f64, f64),
}

/// Exercise 1: `match` on an enum with data; every variant needs an arm.
/// Circle(radius) uses std::f64::consts::PI; Triangle(base, height) is half of base * height.
pub fn area(shape: &Shape) -> f64 {
    todo!("one match arm per variant")
}

/// Exercise 2: ranges and a guard. "negative", "zero", "even" (positive even), "odd" (positive odd).
pub fn classify(n: i32) -> &'static str {
    todo!("match with a range for negatives, 0, and a guard for even numbers")
}

/// Exercise 3: return `None` instead of dividing by zero.
pub fn safe_divide(a: i32, b: i32) -> Option<i32> {
    todo!("Some(a / b), or None when b is 0")
}

/// Exercise 4: let-else. "3,4" -> Some((3, 4)); spaces around numbers are allowed;
/// no comma or a non-number gives None.
pub fn parse_pair(s: &str) -> Option<(i32, i32)> {
    todo!("split_once, parse both sides, and use let ... else (or ?) for the failure paths")
}

/// Exercise 5: while let. Pop numbers off the END of the vector and add them up, stopping at
/// the first 0 popped, or when the vector is empty.
#[allow(unused_mut)] // the real solution needs `mut` (pop changes the vector)
pub fn sum_until_zero(mut stack: Vec<i32>) -> i32 {
    todo!("while let Some(top) = stack.pop() ...")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1_area() {
        let eps = 1e-9;
        assert!((area(&Shape::Circle(1.0)) - std::f64::consts::PI).abs() < eps);
        assert!(
            (area(&Shape::Rect {
                width: 2.0,
                height: 3.5
            }) - 7.0)
                .abs()
                < eps
        );
        assert!((area(&Shape::Triangle(3.0, 4.0)) - 6.0).abs() < eps);
    }

    #[test]
    fn ex2_classify() {
        assert_eq!(classify(-3), "negative");
        assert_eq!(classify(0), "zero");
        assert_eq!(classify(10), "even");
        assert_eq!(classify(7), "odd");
    }

    #[test]
    fn ex3_safe_divide() {
        assert_eq!(safe_divide(7, 2), Some(3));
        assert_eq!(safe_divide(-8, 2), Some(-4));
        assert_eq!(safe_divide(1, 0), None);
    }

    #[test]
    fn ex4_parse_pair() {
        assert_eq!(parse_pair("3,4"), Some((3, 4)));
        assert_eq!(parse_pair(" -1 , 20 "), Some((-1, 20)));
        assert_eq!(parse_pair("3;4"), None);
        assert_eq!(parse_pair("3,x"), None);
        assert_eq!(parse_pair(""), None);
    }

    #[test]
    fn ex5_sum_until_zero() {
        assert_eq!(sum_until_zero(vec![1, 2, 3]), 6);
        assert_eq!(sum_until_zero(vec![5, 0, 100, 200]), 300);
        assert_eq!(sum_until_zero(vec![0, 4, 5]), 9);
        assert_eq!(sum_until_zero(vec![]), 0);
    }
}
