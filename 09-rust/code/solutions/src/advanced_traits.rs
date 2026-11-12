//! Advanced lesson 03 — Advanced traits (solutions): associated types, operator
//! overloading, supertraits, blanket implementations, fully qualified syntax, newtypes.

use std::fmt;
use std::ops::{Add, Mul, Neg};

/// Exercise 1: an iterator that counts down from `start` to 1, then stops.
/// (The associated type `Item` is already filled in.)
pub struct Countdown(pub u32);

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 {
            None
        } else {
            let current = self.0;
            self.0 -= 1;
            Some(current)
        }
    }
}

/// Exercise 2a: lengths in millimetres and metres, added together.
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Millimeters(pub u32);
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Meters(pub u32);

/// `Millimeters + Meters` gives `Millimeters` (1 m = 1000 mm). The right-hand side is a
/// *different type*: that is what the type parameter of `Add<Rhs>` is for.
impl Add<Meters> for Millimeters {
    type Output = Millimeters;

    fn add(self, rhs: Meters) -> Millimeters {
        Millimeters(self.0 + rhs.0 * 1000)
    }
}

/// Exercise 2b: a 2-D vector with `+`, `*` by a scalar, and unary `-`.
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Add for Vec2 {
    type Output = Vec2;

    fn add(self, rhs: Vec2) -> Vec2 {
        Vec2 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Mul<f64> for Vec2 {
    type Output = Vec2;

    fn mul(self, k: f64) -> Vec2 {
        Vec2 {
            x: self.x * k,
            y: self.y * k,
        }
    }
}

impl Neg for Vec2 {
    type Output = Vec2;

    fn neg(self) -> Vec2 {
        Vec2 {
            x: -self.x,
            y: -self.y,
        }
    }
}

/// Exercise 3: supertraits. `Report` needs both `Shape` and `Named`.
pub trait Shape {
    fn area(&self) -> f64;
}

pub trait Named {
    fn name(&self) -> String;
}

pub trait Report: Shape + Named {
    /// "square: 9.0" — the name, a colon and space, then the area with one decimal.
    fn report(&self) -> String {
        format!("{}: {:.1}", self.name(), self.area())
    }
}

pub struct Square(pub f64);
pub struct Circle(pub f64);

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}
impl Named for Square {
    fn name(&self) -> String {
        "square".to_string()
    }
}
impl Report for Square {}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.0 * self.0
    }
}
impl Named for Circle {
    fn name(&self) -> String {
        "circle".to_string()
    }
}
impl Report for Circle {}

/// Exercise 4: a blanket implementation: every `Display` type gets `shout`.
pub trait Shout {
    fn shout(&self) -> String;
}

impl<T: fmt::Display> Shout for T {
    fn shout(&self) -> String {
        format!("{}!", self.to_string().to_uppercase())
    }
}

/// Exercise 5: fully qualified syntax. Three methods called `fly` on one type.
pub trait Pilot {
    fn fly(&self) -> String;
}

pub trait Wizard {
    fn fly(&self) -> String;
}

pub struct Human;

impl Pilot for Human {
    fn fly(&self) -> String {
        "This is your captain speaking.".to_string()
    }
}

impl Wizard for Human {
    fn fly(&self) -> String {
        "Up!".to_string()
    }
}

impl Human {
    pub fn fly(&self) -> String {
        "*waving arms furiously*".to_string()
    }
}

/// Return the three `fly` results in the order (Pilot, Wizard, inherent).
pub fn all_flies(h: &Human) -> [String; 3] {
    [Pilot::fly(h), Wizard::fly(h), h.fly()]
}

/// Exercise 6: the newtype pattern. We may not implement `Display` for `Vec<String>`
/// (orphan rule), but we may for our own wrapper.
pub struct Csv(pub Vec<String>);

impl fmt::Display for Csv {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0.join(","))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn countdown_counts_down() {
        assert_eq!(Countdown(3).collect::<Vec<_>>(), vec![3, 2, 1]);
        assert_eq!(Countdown(0).count(), 0);
        assert_eq!(Countdown(4).map(|n| n * n).sum::<u32>(), 30);
    }

    #[test]
    fn millimeters_plus_meters() {
        assert_eq!(Millimeters(500) + Meters(2), Millimeters(2500));
        assert_eq!(Millimeters(0) + Meters(0), Millimeters(0));
    }

    #[test]
    fn vec2_operators() {
        let a = Vec2 { x: 1.0, y: 2.0 };
        let b = Vec2 { x: 3.0, y: -1.0 };
        assert_eq!(a + b, Vec2 { x: 4.0, y: 1.0 });
        assert_eq!(a * 2.0, Vec2 { x: 2.0, y: 4.0 });
        assert_eq!(-a, Vec2 { x: -1.0, y: -2.0 });
        assert_eq!(-(a + b) * 0.5, Vec2 { x: -2.0, y: -0.5 });
    }

    #[test]
    fn report_uses_both_supertraits() {
        assert_eq!(Square(3.0).report(), "square: 9.0");
        assert_eq!(Circle(1.0).report(), "circle: 3.1");
    }

    #[test]
    fn blanket_shout_works_for_any_display_type() {
        assert_eq!("hello".shout(), "HELLO!");
        assert_eq!(42.shout(), "42!");
        assert_eq!(String::from("rust").shout(), "RUST!");
        assert_eq!(1.5.shout(), "1.5!");
    }

    #[test]
    fn three_flies() {
        let flies = all_flies(&Human);
        assert_eq!(flies[0], "This is your captain speaking.");
        assert_eq!(flies[1], "Up!");
        assert_eq!(flies[2], "*waving arms furiously*");
    }

    #[test]
    fn csv_displays_without_spaces() {
        let c = Csv(vec!["a".to_string(), "b".to_string(), "c".to_string()]);
        assert_eq!(c.to_string(), "a,b,c");
        assert_eq!(Csv(vec![]).to_string(), "");
        assert_eq!(format!("[{}]", Csv(vec!["x".to_string()])), "[x]");
    }
}
