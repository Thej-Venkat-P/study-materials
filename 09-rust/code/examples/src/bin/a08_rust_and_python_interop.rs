//! Advanced lesson 08 example — the pure-Rust *core* of the `pyo3_demo` Python module:
//! error classification and its mapping to Python exception names, a running-statistics
//! struct, and a CPU-bound search split over threads (what `py.detach` lets Python use).
//! The Python glue itself lives in `09-rust/code/pyo3_demo`; this program needs no Python.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin a08_rust_and_python_interop

use std::num::IntErrorKind;
use std::thread;

#[derive(Debug)]
enum ParseError {
    Empty,
    NotANumber(String),
    TooBig,
}

fn parse_number(text: &str) -> Result<u64, ParseError> {
    text.trim().parse::<u64>().map_err(|e| match e.kind() {
        IntErrorKind::Empty => ParseError::Empty,
        IntErrorKind::PosOverflow => ParseError::TooBig,
        _ => ParseError::NotANumber(text.to_string()),
    })
}

/// What the `From<ParseError> for PyErr` impl in `pyo3_demo` produces: (exception, message).
fn as_python_exception(err: &ParseError) -> (&'static str, String) {
    match err {
        ParseError::Empty => ("ValueError", "empty input".to_string()),
        ParseError::NotANumber(s) => ("DemoError", format!("not a number: {s:?}")),
        ParseError::TooBig => (
            "OverflowError",
            "number does not fit in 64 bits".to_string(),
        ),
    }
}

#[derive(Default)]
struct Stats {
    count: u64,
    mean: f64,
    m2: f64,
}

impl Stats {
    fn push(&mut self, x: f64) {
        self.count += 1;
        let delta = x - self.mean;
        self.mean += delta / self.count as f64;
        self.m2 += delta * (x - self.mean);
    }

    fn variance(&self) -> Option<f64> {
        (self.count >= 2).then(|| self.m2 / (self.count - 1) as f64)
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

fn collatz_longest(lo: u64, hi: u64) -> (u64, u32) {
    (lo.max(1)..hi)
        .map(|n| (n, collatz_steps(n)))
        .max_by_key(|&(n, steps)| (steps, std::cmp::Reverse(n)))
        .unwrap_or((0, 0))
}

fn main() {
    println!("== 1. a Rust error and the Python exception it becomes ==");
    for text in ["42", "", "abc", "-5", "99999999999999999999999"] {
        match parse_number(text) {
            Ok(n) => println!("  {text:?} -> Ok({n})"),
            Err(e) => {
                let (name, msg) = as_python_exception(&e);
                println!("  {text:?} -> {name}: {msg}");
            }
        }
    }

    println!("== 2. the struct that becomes a Python class ==");
    let mut stats = Stats::default();
    println!("  variance after 0 values: {:?}", stats.variance());
    for x in [2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0] {
        stats.push(x);
    }
    println!(
        "  count={} mean={} variance={:.4}",
        stats.count,
        stats.mean,
        stats.variance().unwrap()
    );

    println!("== 3. the CPU-bound function ==");
    let (start, steps) = collatz_longest(1, 100_000);
    println!("  longest Collatz sequence below 100000: start {start}, {steps} steps");

    println!("== 4. the same job over 4 threads (what releasing the GIL enables) ==");
    let hi = 100_000;
    let best = thread::scope(|s| {
        let handles: Vec<_> = (0..4u64)
            .map(|i| s.spawn(move || collatz_longest(1 + i * hi / 4, 1 + (i + 1) * hi / 4)))
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap())
            .max_by_key(|&(n, steps)| (steps, std::cmp::Reverse(n)))
            .unwrap()
    });
    println!(
        "  combined answer: {best:?}, same as sequential: {}",
        best == (start, steps)
    );
}
