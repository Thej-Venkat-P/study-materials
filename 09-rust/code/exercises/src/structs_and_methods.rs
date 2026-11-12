//! Lesson 08 — Structs and methods (exercises). Replace each `todo!()`, then run
//! `cargo test -p exercises structs_and_methods`.

#[derive(Debug, Clone, PartialEq)]
pub struct Rectangle {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub verbose: bool,
}

impl Rectangle {
    /// Exercise 1: an associated function (no `self`) that builds a value.
    pub fn new(width: u32, height: u32) -> Rectangle {
        todo!("construct a Rectangle with field init shorthand")
    }

    /// Exercise 1: a `&self` method — read the fields, change nothing.
    pub fn area(&self) -> u32 {
        todo!("width times height")
    }

    /// Exercise 2: take another rectangle by reference.
    pub fn can_hold(&self, other: &Rectangle) -> bool {
        todo!("true when both of self's sides are at least as large as other's")
    }

    /// Exercise 3: a `&mut self` method changes the value in place.
    pub fn scale(&mut self, factor: u32) {
        todo!("multiply both sides by factor")
    }

    /// Exercise 4: a `self` method consumes the value and returns a new one.
    pub fn into_square(self) -> Rectangle {
        todo!("a square whose side is the larger of the two sides")
    }
}

/// Exercise 5: struct update syntax — copy the base, override one field.
pub fn with_port(base: &Config, port: u16) -> Config {
    todo!("build a Config with the new port and the other fields from base")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1_new_and_area() {
        let r = Rectangle::new(3, 4);
        assert_eq!(r.width, 3);
        assert_eq!(r.height, 4);
        assert_eq!(r.area(), 12);
        assert_eq!(Rectangle::new(0, 9).area(), 0);
    }

    #[test]
    fn ex2_can_hold() {
        let big = Rectangle::new(10, 8);
        let small = Rectangle::new(4, 8);
        assert!(big.can_hold(&small));
        assert!(!small.can_hold(&big));
        assert!(big.can_hold(&big));
    }

    #[test]
    fn ex3_scale() {
        let mut r = Rectangle::new(2, 5);
        r.scale(3);
        assert_eq!(r, Rectangle::new(6, 15));
    }

    #[test]
    fn ex4_into_square() {
        assert_eq!(Rectangle::new(3, 7).into_square(), Rectangle::new(7, 7));
        assert_eq!(Rectangle::new(9, 2).into_square(), Rectangle::new(9, 9));
    }

    #[test]
    fn ex5_with_port() {
        let base = Config {
            host: String::from("localhost"),
            port: 80,
            verbose: true,
        };
        let moved = with_port(&base, 8080);
        assert_eq!(moved.port, 8080);
        assert_eq!(moved.host, "localhost");
        assert!(moved.verbose);
        assert_eq!(base.port, 80); // the base is untouched
    }
}
