//! Advanced lesson 08 — Rust and Python interop (solutions). The functions here are the
//! pure-Rust *core* of the `pyo3_demo` module: no Python needed, so they are easy to test.

use std::thread;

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
    use std::num::IntErrorKind;
    text.trim().parse::<u64>().map_err(|e| match e.kind() {
        IntErrorKind::Empty => ParseError::Empty,
        IntErrorKind::PosOverflow => ParseError::TooBig,
        _ => ParseError::NotANumber(text.to_string()),
    })
}

/// Exercise 2: the name of the Python exception that PyO3 would raise for each error:
/// `Empty` is `ValueError`, `NotANumber` is `DemoError`, `TooBig` is `OverflowError`.
pub fn python_exception_name(err: &ParseError) -> &'static str {
    match err {
        ParseError::Empty => "ValueError",
        ParseError::NotANumber(_) => "DemoError",
        ParseError::TooBig => "OverflowError",
    }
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
        Stats::default()
    }

    pub fn push(&mut self, x: f64) {
        self.count += 1;
        let delta = x - self.mean;
        self.mean += delta / self.count as f64;
        self.m2 += delta * (x - self.mean);
    }

    pub fn count(&self) -> u64 {
        self.count
    }

    pub fn mean(&self) -> f64 {
        self.mean
    }

    /// Sample variance, or `None` with fewer than two values.
    pub fn variance(&self) -> Option<f64> {
        if self.count < 2 {
            None
        } else {
            Some(self.m2 / (self.count - 1) as f64)
        }
    }
}

fn collatz_steps(mut n: u64) -> u32 {
    let mut steps = 0;
    while n != 1 {
        n = if n.is_multiple_of(2) {
            n / 2
        } else {
            3 * n + 1
        };
        steps += 1;
    }
    steps
}

/// Exercise 4: the start in `lo..hi` whose Collatz sequence (steps down to 1) is longest,
/// as `(start, steps)`. Ties go to the smaller start; starts below 1 are skipped; an empty
/// range gives `(0, 0)`.
pub fn collatz_longest(lo: u64, hi: u64) -> (u64, u32) {
    (lo.max(1)..hi)
        .map(|n| (n, collatz_steps(n)))
        .max_by_key(|&(n, steps)| (steps, std::cmp::Reverse(n)))
        .unwrap_or((0, 0))
}

/// Exercise 5: the same answer as `collatz_longest`, computed with `parts` scoped threads
/// (the Rust side of "release the GIL and use all cores").
pub fn collatz_longest_parallel(lo: u64, hi: u64, parts: usize) -> (u64, u32) {
    let parts = parts.max(1) as u64;
    let total = hi.saturating_sub(lo);
    let chunk = total.div_ceil(parts).max(1);
    thread::scope(|s| {
        let handles: Vec<_> = (0..parts)
            .map(|i| {
                let start = lo + i * chunk;
                let end = (start + chunk).min(hi);
                s.spawn(move || collatz_longest(start, end))
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap())
            .max_by_key(|&(n, steps)| (steps, std::cmp::Reverse(n)))
            .unwrap_or((0, 0))
    })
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
