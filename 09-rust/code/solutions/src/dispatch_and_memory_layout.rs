//! Advanced lesson 04 — Dispatch and memory layout (solutions): static versus dynamic
//! dispatch, fat pointers, niche optimisation and `#[repr(C)]` offsets.
//!
//! Layout numbers assume a 64-bit target; tests compare with `size_of::<usize>()` so they
//! hold on 32-bit too. The layout of `repr(Rust)` types is NOT guaranteed by the language.

use std::fmt::Debug;
use std::mem::{align_of, offset_of, size_of};

pub trait Shape {
    fn area(&self) -> f64;
}

pub struct Circle(pub f64);
pub struct Square(pub f64);

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.0 * self.0
    }
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

/// Exercise 1: static dispatch. A slice of ONE concrete type; the compiler generates a
/// specialised copy of this function for every `T` it is called with.
pub fn total_area_static<T: Shape>(items: &[T]) -> f64 {
    items.iter().map(|item| item.area()).sum()
}

/// Exercise 2: dynamic dispatch. A slice of boxed trait objects: each call goes through
/// the vtable, so circles and squares can be mixed.
pub fn total_area_dyn(items: &[Box<dyn Shape>]) -> f64 {
    items.iter().map(|item| item.area()).sum()
}

/// Exercise 3: a factory returning a trait object: "circle" gives a `Circle` with that
/// radius, "square" a `Square` with that side, anything else `None`.
pub fn make_shape(kind: &str, size: f64) -> Option<Box<dyn Shape>> {
    match kind {
        "circle" => Some(Box::new(Circle(size))),
        "square" => Some(Box::new(Square(size))),
        _ => None,
    }
}

/// Exercise 4: the sizes in bytes of `&u8`, `&[u8]` and `&dyn Debug`, in that order.
pub fn pointer_sizes() -> (usize, usize, usize) {
    (
        size_of::<&u8>(),
        size_of::<&[u8]>(),
        size_of::<&dyn Debug>(),
    )
}

/// Exercise 5: the sizes of `Option<Box<i32>>` and of `Option<u32>`, in that order.
pub fn niche_sizes() -> (usize, usize) {
    (size_of::<Option<Box<i32>>>(), size_of::<Option<u32>>())
}

/// A C-compatible header: with `repr(C)` the fields are laid out in declaration order.
#[repr(C)]
pub struct Header {
    pub a: u8,
    pub b: u32,
    pub c: u16,
}

/// Exercise 6: return `(offset of b, offset of c, size, alignment)` of `Header`.
pub fn header_layout() -> (usize, usize, usize, usize) {
    (
        offset_of!(Header, b),
        offset_of!(Header, c),
        size_of::<Header>(),
        align_of::<Header>(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_total() {
        let squares = [Square(2.0), Square(3.0)];
        assert_eq!(total_area_static(&squares), 13.0);
        assert_eq!(total_area_static::<Circle>(&[]), 0.0);
    }

    #[test]
    fn dynamic_total_mixes_types() {
        let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square(2.0)), Box::new(Circle(1.0))];
        let total = total_area_dyn(&shapes);
        assert!((total - (4.0 + std::f64::consts::PI)).abs() < 1e-9);
    }

    #[test]
    fn factory_builds_the_right_shape() {
        assert_eq!(make_shape("square", 3.0).unwrap().area(), 9.0);
        let circle = make_shape("circle", 1.0).unwrap().area();
        assert!((circle - std::f64::consts::PI).abs() < 1e-9);
        assert!(make_shape("triangle", 1.0).is_none());
    }

    #[test]
    fn fat_pointers_are_two_words() {
        let word = size_of::<usize>();
        assert_eq!(pointer_sizes(), (word, 2 * word, 2 * word));
    }

    #[test]
    fn niche_makes_option_box_free() {
        let word = size_of::<usize>();
        assert_eq!(niche_sizes(), (word, 8));
    }

    #[test]
    fn repr_c_header_layout() {
        assert_eq!(header_layout(), (4, 8, 12, 4));
    }
}
