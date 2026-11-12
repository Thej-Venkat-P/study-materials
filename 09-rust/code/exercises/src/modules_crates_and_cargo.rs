//! Lesson 12 — Modules, crates and Cargo (exercises). Replace each `todo!()`, then run
//! `cargo test -p exercises modules_crates_and_cargo`.
//!
//! This file defines several modules inline. In a real crate each would live in its own file.

pub use counter::Counter; // re-export: `Counter` is available as `modules_crates_and_cargo::Counter`

pub mod temperature {
    // Private helper: only this module can call it.
    fn round1(x: f64) -> f64 {
        (x * 10.0).round() / 10.0
    }

    /// Exercise 1: Celsius to Fahrenheit, rounded to one decimal place with `round1`.
    pub fn c_to_f(celsius: f64) -> f64 {
        todo!("celsius * 9 / 5 + 32, passed through round1")
    }

    /// Exercise 2: Fahrenheit to Celsius, rounded to one decimal place with `round1`.
    pub fn f_to_c(fahrenheit: f64) -> f64 {
        todo!("(fahrenheit - 32) * 5 / 9, passed through round1")
    }
}

pub mod stats {
    /// Exercise 3: the average, or `None` for an empty slice.
    pub fn mean(values: &[f64]) -> Option<f64> {
        todo!("None when empty; otherwise sum / count")
    }

    /// Exercise 3b: largest minus smallest, or `None` for an empty slice.
    pub fn range(values: &[f64]) -> Option<f64> {
        todo!("find the min and max with a loop; None when empty")
    }
}

pub mod counter {
    /// The field is private: code outside this module can only use the methods.
    pub struct Counter {
        count: u32,
    }

    impl Counter {
        /// Exercise 4a: start at the given value.
        pub fn new(start: u32) -> Counter {
            todo!("construct a Counter")
        }

        /// Exercise 4b: add one and return the NEW value.
        pub fn increment(&mut self) -> u32 {
            todo!("add one, return the count")
        }

        /// Exercise 4c: read the current value.
        pub fn value(&self) -> u32 {
            todo!("return the count")
        }
    }
}

pub mod report {
    // `super::` reaches the parent module, where `stats` lives.
    #[allow(unused_imports)] // used once you write the body
    use super::stats;

    /// Exercise 5: "mean=<m> range=<r>" with plain `{}` formatting, or "no data" for empty input.
    /// summary(&[1.0, 2.0, 3.0, 6.0]) == "mean=3 range=5"
    pub fn summary(values: &[f64]) -> String {
        todo!("call stats::mean and stats::range; use let-else or match on the Options")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1_c_to_f() {
        assert_eq!(temperature::c_to_f(100.0), 212.0);
        assert_eq!(temperature::c_to_f(-40.0), -40.0);
        assert_eq!(temperature::c_to_f(36.6), 97.9);
    }

    #[test]
    fn ex2_f_to_c() {
        assert_eq!(temperature::f_to_c(32.0), 0.0);
        assert_eq!(temperature::f_to_c(98.6), 37.0);
    }

    #[test]
    fn ex3_stats() {
        assert_eq!(stats::mean(&[]), None);
        assert_eq!(stats::mean(&[1.0, 2.0, 3.0, 4.0]), Some(2.5));
        assert_eq!(stats::range(&[3.0, -1.0, 7.0]), Some(8.0));
        assert_eq!(stats::range(&[]), None);
    }

    #[test]
    fn ex4_counter() {
        let mut c = Counter::new(5);
        assert_eq!(c.value(), 5);
        assert_eq!(c.increment(), 6);
        assert_eq!(c.increment(), 7);
        assert_eq!(c.value(), 7);
        // the re-export and the full path name the same type
        let _same: counter::Counter = Counter::new(0);
    }

    #[test]
    fn ex5_summary() {
        assert_eq!(report::summary(&[1.0, 2.0, 3.0, 6.0]), "mean=3 range=5");
        assert_eq!(report::summary(&[2.0, 3.0]), "mean=2.5 range=1");
        assert_eq!(report::summary(&[]), "no data");
    }
}
