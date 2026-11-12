//! Lesson i02 — Traits (exercises). Replace each `todo!()`, then run
//! `cargo test -p exercises traits`.

use std::fmt;
use std::ops::Add;

/// Exercise 1: a trait with a required method set and a default method.
pub trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;

    /// Default method: "<name> with area <area to 2 decimals>", e.g. "square with area 4.00".
    fn describe(&self) -> String {
        todo!("combine name() and area(), area formatted with two decimals")
    }
}

pub struct Square {
    pub side: f64,
}

impl Shape for Square {
    fn area(&self) -> f64 {
        todo!("side times side")
    }

    fn name(&self) -> String {
        todo!("the text square")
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
    todo!("add up item.area() for every item")
}

/// Exercise 3: trait objects hold different types behind one interface (dynamic dispatch).
pub fn describe_all(shapes: &[Box<dyn Shape>]) -> Vec<String> {
    todo!("collect describe() of every shape; the Box derefs to the trait object")
}

/// Exercise 4: `Display` and `From`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Celsius(pub f64);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fahrenheit(pub f64);

impl From<Fahrenheit> for Celsius {
    fn from(f: Fahrenheit) -> Celsius {
        todo!("celsius = (fahrenheit - 32) * 5 / 9")
    }
}

impl fmt::Display for Celsius {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        todo!("write the value with one decimal followed by °C")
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
        todo!("add the x parts and the y parts")
    }
}

pub fn sum_all<T: Default + Copy + Add<Output = T>>(items: &[T]) -> T {
    todo!("start from T::default() and add every item")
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
