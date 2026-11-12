//! Advanced lesson 08 — Rust and Python interop (exercises). Replace each `todo!()`, then run
//! `cargo test -p exercises rust_and_python_interop`. These are the pure-Rust *core* of the
//! `pyo3_demo` module: no Python is needed to test them.
//!
//! Imports you will want (add them when you need them): `std::thread`, `std::num::IntErrorKind`.

/// A Rust error type that knows nothing about Python.
#[derive(Debug, PartialEq)]
pub enum ParseError {
    Empty,
    NotANumber(String),
    TooBig,
}

/// Exercise 1: parse a non-negative integer (surrounding whitespace is allowed).
/// Empty (or blank) input is `Empty`, a number above `u64::MAX` is `TooBig`, anything else
/// that is not a non-negative integer is `NotANumber(original text)`.
pub fn parse_number(text: &str) -> Result<u64, ParseError> {
    todo!("trim, parse::<u64>(), then map_err on e.kind() (IntErrorKind::Empty / PosOverflow)")
}

/// Exercise 2: the name of the Python exception that PyO3 would raise for each error:
/// `Empty` is `ValueError`, `NotANumber` is `DemoError`, `TooBig` is `OverflowError`.
pub fn python_exception_name(err: &ParseError) -> &'static str {
    todo!("match on the error")
}

/// Exercise 3: running mean and sample variance (Welford's algorithm), one value at a time.
#[derive(Debug, Default)]
pub struct Stats {
    count: u64,
    mean: f64,
    m2: f64,
}

impl Stats {
    pub fn new() -> Self {
        todo!("all zeros")
    }

    pub fn push(&mut self, x: f64) {
        todo!("count += 1; delta = x - mean; mean += delta / count; m2 += delta * (x - mean)")
    }

    pub fn count(&self) -> u64 {
        todo!("return the count")
    }

    pub fn mean(&self) -> f64 {
        todo!("return the mean")
    }

    /// Sample variance, or `None` with fewer than two values.
    pub fn variance(&self) -> Option<f64> {
        todo!("m2 / (count - 1) when count >= 2")
    }
}

/// Exercise 4: the start in `lo..hi` whose Collatz sequence (steps down to 1) is longest,
/// as `(start, steps)`. Ties go to the smaller start; starts below 1 are skipped; an empty
/// range gives `(0, 0)`. (Collatz rule: even n becomes n / 2, odd n becomes 3n + 1.)
pub fn collatz_longest(lo: u64, hi: u64) -> (u64, u32) {
    todo!("map each start to (n, steps), take the max by steps with ties to the smaller n")
}

/// Exercise 5: the same answer as `collatz_longest`, computed with `parts` scoped threads
/// (the Rust side of "release the GIL and use all cores").
pub fn collatz_longest_parallel(lo: u64, hi: u64, parts: usize) -> (u64, u32) {
    todo!("split lo..hi into chunks, one scoped thread each, then combine the partial answers")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_numbers_and_classifies_errors() {
        assert_eq!(parse_number(" 42 "), Ok(42));
        assert_eq!(parse_number("0"), Ok(0));
        assert_eq!(parse_number(""), Err(ParseError::Empty));
        assert_eq!(parse_number("   "), Err(ParseError::Empty));
        assert_eq!(
            parse_number("abc"),
            Err(ParseError::NotANumber("abc".to_string()))
        );
        assert_eq!(
            parse_number("-5"),
            Err(ParseError::NotANumber("-5".to_string()))
        );
        assert_eq!(
            parse_number("99999999999999999999999"),
            Err(ParseError::TooBig)
        );
    }

    #[test]
    fn maps_errors_to_python_exception_names() {
        assert_eq!(python_exception_name(&ParseError::Empty), "ValueError");
        assert_eq!(
            python_exception_name(&ParseError::NotANumber("x".into())),
            "DemoError"
        );
        assert_eq!(python_exception_name(&ParseError::TooBig), "OverflowError");
    }

    #[test]
    fn stats_tracks_mean_and_variance() {
        let mut s = Stats::new();
        assert_eq!(s.count(), 0);
        assert_eq!(s.variance(), None);
        s.push(4.0);
        assert_eq!(s.variance(), None);
        for x in [2.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0] {
            s.push(x);
        }
        assert_eq!(s.count(), 8);
        assert!((s.mean() - 5.0).abs() < 1e-12);
        assert!((s.variance().unwrap() - 32.0 / 7.0).abs() < 1e-12);
    }

    #[test]
    fn finds_the_longest_collatz_start() {
        assert_eq!(collatz_longest(1, 10), (9, 19));
        assert_eq!(collatz_longest(1, 100_000), (77_031, 350));
        assert_eq!(collatz_longest(0, 2), (1, 0));
        assert_eq!(collatz_longest(5, 5), (0, 0));
    }

    #[test]
    fn parallel_matches_sequential() {
        for parts in [1, 2, 3, 7] {
            assert_eq!(
                collatz_longest_parallel(1, 20_000, parts),
                collatz_longest(1, 20_000)
            );
        }
        assert_eq!(collatz_longest_parallel(5, 5, 4), (0, 0));
        assert_eq!(collatz_longest_parallel(1, 3, 10), collatz_longest(1, 3));
    }
}
