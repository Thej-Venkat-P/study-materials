//! Lesson 09 — Enums and pattern matching (reference solutions).

#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Circle(f64),
    Rect { width: f64, height: f64 },
    Triangle(f64, f64),
}

pub fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(radius) => std::f64::consts::PI * radius * radius,
        Shape::Rect { width, height } => width * height,
        Shape::Triangle(base, height) => 0.5 * base * height,
    }
}

pub fn classify(n: i32) -> &'static str {
    match n {
        i32::MIN..=-1 => "negative",
        0 => "zero",
        x if x % 2 == 0 => "even",
        _ => "odd",
    }
}

pub fn safe_divide(a: i32, b: i32) -> Option<i32> {
    if b == 0 { None } else { Some(a / b) }
}

pub fn parse_pair(s: &str) -> Option<(i32, i32)> {
    let (left, right) = s.split_once(',')?;
    let (Ok(a), Ok(b)) = (left.trim().parse(), right.trim().parse()) else {
        return None;
    };
    Some((a, b))
}

pub fn sum_until_zero(mut stack: Vec<i32>) -> i32 {
    let mut total = 0;
    while let Some(top) = stack.pop() {
        if top == 0 {
            break;
        }
        total += top;
    }
    total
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
