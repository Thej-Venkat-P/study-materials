//! Advanced lesson 08 — a small Python extension module written with PyO3.
//!
//! Build and install it into the course virtual environment from the repository root:
//!     .venv/bin/python -m maturin develop --release -m 09-rust/code/pyo3_demo/Cargo.toml
//! Then, in Python:  `import pyo3_demo`.

use pyo3::exceptions::{PyOverflowError, PyValueError};
use pyo3::prelude::*;

pyo3::create_exception!(
    pyo3_demo,
    DemoError,
    PyValueError,
    "Raised when a string is not a valid number."
);

/// Our own Rust error type. It knows nothing about Python.
#[derive(Debug)]
enum ParseError {
    Empty,
    NotANumber(String),
    TooBig,
}

/// This `From` impl is the bridge: `?` in a `#[pyfunction]` converts our error into a
/// Python exception automatically.
impl From<ParseError> for PyErr {
    fn from(err: ParseError) -> PyErr {
        match err {
            ParseError::Empty => PyValueError::new_err("empty input"),
            ParseError::NotANumber(s) => DemoError::new_err(format!("not a number: {s:?}")),
            ParseError::TooBig => PyOverflowError::new_err("number does not fit in 64 bits"),
        }
    }
}

fn parse_u64(text: &str) -> Result<u64, ParseError> {
    use std::num::IntErrorKind;
    text.trim().parse::<u64>().map_err(|e| match e.kind() {
        IntErrorKind::Empty => ParseError::Empty,
        IntErrorKind::PosOverflow => ParseError::TooBig,
        _ => ParseError::NotANumber(text.to_string()),
    })
}

/// Sum of the squares of the numbers in a list (Python list of ints in, int out).
#[pyfunction]
fn sum_of_squares(values: Vec<i64>) -> i64 {
    values.iter().map(|v| v * v).sum()
}

/// Parse a non-negative integer, raising a Python exception on bad input.
#[pyfunction]
fn parse_number(text: &str) -> PyResult<u64> {
    Ok(parse_u64(text)?)
}

/// Number of steps of the Collatz sequence from `n` down to 1.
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

/// The start in `lo..hi` with the longest Collatz sequence, as `(start, steps)`.
fn collatz_longest_in(lo: u64, hi: u64) -> (u64, u32) {
    (lo.max(1)..hi)
        .map(|n| (n, collatz_steps(n)))
        .max_by_key(|&(n, steps)| (steps, std::cmp::Reverse(n)))
        .unwrap_or((0, 0))
}

/// The same job, but it keeps the GIL while it runs (other Python threads wait).
#[pyfunction]
fn collatz_longest(lo: u64, hi: u64) -> (u64, u32) {
    collatz_longest_in(lo, hi)
}

/// The same job, but it releases the GIL (`Python::detach`) while the Rust code runs, so
/// other Python threads can run at the same time.
#[pyfunction]
fn collatz_longest_nogil(py: Python<'_>, lo: u64, hi: u64) -> (u64, u32) {
    py.detach(|| collatz_longest_in(lo, hi))
}

/// A running mean and variance (Welford's algorithm), exposed to Python as a class.
#[pyclass]
struct Stats {
    count: u64,
    mean: f64,
    m2: f64,
}

#[pymethods]
impl Stats {
    #[new]
    fn new() -> Self {
        Stats {
            count: 0,
            mean: 0.0,
            m2: 0.0,
        }
    }

    /// Add one observation.
    fn push(&mut self, x: f64) {
        self.count += 1;
        let delta = x - self.mean;
        self.mean += delta / self.count as f64;
        self.m2 += delta * (x - self.mean);
    }

    /// Number of observations so far (read-only attribute).
    #[getter]
    fn count(&self) -> u64 {
        self.count
    }

    /// Mean of the observations (read-only attribute).
    #[getter]
    fn mean(&self) -> f64 {
        self.mean
    }

    /// Sample variance; raises `ValueError` with fewer than two observations.
    fn variance(&self) -> PyResult<f64> {
        if self.count < 2 {
            return Err(PyValueError::new_err("variance needs at least two values"));
        }
        Ok(self.m2 / (self.count - 1) as f64)
    }

    fn __repr__(&self) -> String {
        format!("Stats(count={}, mean={:.3})", self.count, self.mean)
    }
}

#[pymodule]
mod pyo3_demo {
    #[pymodule_export]
    use super::{Stats, collatz_longest, collatz_longest_nogil, parse_number, sum_of_squares};

    #[pymodule_export]
    use super::DemoError;
}
