//! Lesson 08 — Structs and methods (reference solutions).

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
    pub fn new(width: u32, height: u32) -> Rectangle {
        Rectangle { width, height }
    }

    pub fn area(&self) -> u32 {
        self.width * self.height
    }

    pub fn can_hold(&self, other: &Rectangle) -> bool {
        self.width >= other.width && self.height >= other.height
    }

    pub fn scale(&mut self, factor: u32) {
        self.width *= factor;
        self.height *= factor;
    }

    pub fn into_square(self) -> Rectangle {
        let side = self.width.max(self.height);
        Rectangle::new(side, side)
    }
}

pub fn with_port(base: &Config, port: u16) -> Config {
    Config {
        port,
        ..base.clone()
    }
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
