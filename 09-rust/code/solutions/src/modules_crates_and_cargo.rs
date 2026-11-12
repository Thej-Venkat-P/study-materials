//! Lesson 12 — Modules, crates and Cargo (reference solutions).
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
        round1(celsius * 9.0 / 5.0 + 32.0)
    }

    /// Exercise 2: Fahrenheit to Celsius, rounded to one decimal place with `round1`.
    pub fn f_to_c(fahrenheit: f64) -> f64 {
        round1((fahrenheit - 32.0) * 5.0 / 9.0)
    }
}

pub mod stats {
    /// Exercise 3: the average, or `None` for an empty slice.
    pub fn mean(values: &[f64]) -> Option<f64> {
        if values.is_empty() {
            return None;
        }
        Some(values.iter().sum::<f64>() / values.len() as f64)
    }

    /// Exercise 3b: largest minus smallest, or `None` for an empty slice.
    pub fn range(values: &[f64]) -> Option<f64> {
        let first = *values.first()?;
        let mut min = first;
        let mut max = first;
        for &v in values {
            if v < min {
                min = v;
            }
            if v > max {
                max = v;
            }
        }
        Some(max - min)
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
            Counter { count: start }
        }

        /// Exercise 4b: add one and return the NEW value.
        pub fn increment(&mut self) -> u32 {
            self.count += 1;
            self.count
        }

        /// Exercise 4c: read the current value.
        pub fn value(&self) -> u32 {
            self.count
        }
    }
}

pub mod report {
    // `super::` reaches the parent module, where `stats` lives.
    use super::stats;

    /// Exercise 5: "mean=<m> range=<r>" with plain `{}` formatting, or "no data" for empty input.
    /// summary(&[1.0, 2.0, 3.0, 6.0]) == "mean=3 range=5"
    pub fn summary(values: &[f64]) -> String {
        let (Some(mean), Some(range)) = (stats::mean(values), stats::range(values)) else {
            return String::from("no data");
        };
        format!("mean={mean} range={range}")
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
