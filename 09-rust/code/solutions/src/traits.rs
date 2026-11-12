//! Lesson i02 — Traits (solutions).

use std::fmt;
use std::ops::Add;

/// Exercise 1: a trait with a required method set and a default method.
pub trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;

    /// Default method: "<name> with area <area to 2 decimals>", e.g. "square with area 4.00".
    fn describe(&self) -> String {
        format!("{} with area {:.2}", self.name(), self.area())
    }
}

pub struct Square {
    pub side: f64,
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }

    fn name(&self) -> String {
        String::from("square")
    }
}

pub struct Circle {
    pub radius: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }

    fn name(&self) -> String {
        String::from("circle")
    }

    // Overrides the default method.
    fn describe(&self) -> String {
        format!("round {:.1}", self.radius)
    }
}

/// Exercise 2: a generic function with a trait bound (static dispatch).
pub fn total_area<T: Shape>(items: &[T]) -> f64 {
    let mut total = 0.0;
    for item in items {
        total += item.area();
    }
    total
}

/// Exercise 3: trait objects hold different types behind one interface (dynamic dispatch).
pub fn describe_all(shapes: &[Box<dyn Shape>]) -> Vec<String> {
    let mut out = Vec::new();
    for s in shapes {
        out.push(s.describe());
    }
    out
}

/// Exercise 4: `Display` and `From`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Celsius(pub f64);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fahrenheit(pub f64);

impl From<Fahrenheit> for Celsius {
    fn from(f: Fahrenheit) -> Celsius {
        Celsius((f.0 - 32.0) * 5.0 / 9.0)
    }
}

impl fmt::Display for Celsius {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:.1}°C", self.0)
    }
}

/// Exercise 5: operator overloading through `Add`, plus a multi-bound generic function.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Add for Vec2 {
    type Output = Vec2;

    fn add(self, other: Vec2) -> Vec2 {
        Vec2 {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

pub fn sum_all<T: Default + Copy + Add<Output = T>>(items: &[T]) -> T {
    let mut total = T::default();
    for &item in items {
        total = total + item;
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1_shape_default_method() {
        let sq = Square { side: 2.0 };
        assert_eq!(sq.area(), 4.0);
        assert_eq!(sq.name(), "square");
        assert_eq!(sq.describe(), "square with area 4.00");
        let c = Circle { radius: 1.0 };
        assert_eq!(c.describe(), "round 1.0"); // overridden
    }

    #[test]
    fn ex2_total_area() {
        let squares = [Square { side: 1.0 }, Square { side: 3.0 }];
        assert_eq!(total_area(&squares), 10.0);
        let none: [Square; 0] = [];
        assert_eq!(total_area(&none), 0.0);
        assert!((total_area(&[Circle { radius: 1.0 }]) - std::f64::consts::PI).abs() < 1e-9);
    }

    #[test]
    fn ex3_describe_all() {
        let shapes: Vec<Box<dyn Shape>> = vec![
            Box::new(Square { side: 1.5 }),
            Box::new(Circle { radius: 2.0 }),
        ];
        assert_eq!(
            describe_all(&shapes),
            vec!["square with area 2.25", "round 2.0"]
        );
        assert!(describe_all(&[]).is_empty());
    }

    #[test]
    fn ex4_from_and_display() {
        let c: Celsius = Fahrenheit(212.0).into();
        assert_eq!(c, Celsius(100.0));
        assert_eq!(format!("{c}"), "100.0°C");
        assert_eq!(Celsius::from(Fahrenheit(32.0)).to_string(), "0.0°C");
        assert_eq!(Celsius(21.55).to_string(), "21.6°C");
    }

    #[test]
    fn ex5_add_and_sum_all() {
        let a = Vec2 { x: 1.0, y: 2.0 };
        let b = Vec2 { x: 0.5, y: -2.0 };
        assert_eq!(a + b, Vec2 { x: 1.5, y: 0.0 });
        assert_eq!(sum_all(&[a, b, a]), Vec2 { x: 2.5, y: 2.0 });
        assert_eq!(sum_all(&[1, 2, 3]), 6);
        assert_eq!(sum_all::<f64>(&[]), 0.0);
        assert_eq!(sum_all::<Vec2>(&[]), Vec2::default());
    }
}
