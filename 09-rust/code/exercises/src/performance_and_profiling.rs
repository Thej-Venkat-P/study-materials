//! Advanced lesson 07 — Performance and profiling (exercises). Replace each `todo!()`, then
//! run `cargo test -p exercises performance_and_profiling`. Tests check results and
//! machine-independent facts only.
//!
//! Imports you will want (add them when you need them): `std::collections::HashMap`,
//! `std::time::{Duration, Instant}`.

use std::time::Duration;

/// Exercise 1: sum of the squares of the even numbers, as one iterator chain.
pub fn sum_even_squares(data: &[u64]) -> u64 {
    todo!("filter the even numbers, map to squares, sum")
}

/// Exercise 2: the squares of `0..n`, built with a single up-front allocation.
pub fn squares(n: usize) -> Vec<u64> {
    todo!("Vec::with_capacity(n), then push or extend")
}

/// Exercise 3: push `n` numbers into a `Vec<u32>` and count how many times its capacity
/// changed. With `reserve` the vector is created with room for all `n` items first.
pub fn growth_count(n: usize, reserve: bool) -> usize {
    todo!("remember the last capacity, push, and count every time capacity() differs")
}

/// Exercise 4: count words without allocating a `String` per word. Words are the pieces
/// of `split_whitespace`; sort by count (high first), then alphabetically.
pub fn word_counts(text: &str) -> Vec<(&str, usize)> {
    todo!("a HashMap<&str, usize> with the entry API, then collect and sort_by")
}

/// Exercise 5: moving average with window `k` in O(n): keep a running sum instead of
/// re-adding `k` numbers for every position. Returns `data.len() - k + 1` values, or an
/// empty vector when `k` is 0 or larger than the data.
pub fn moving_average(data: &[f64], k: usize) -> Vec<f64> {
    todo!("add the entering value and subtract the leaving one as the window slides")
}

/// Exercise 6: run `f` `runs` times and return the fastest run (at least one run is made).
pub fn best_of(runs: usize, f: impl FnMut()) -> Duration {
    todo!("Instant::now() before, elapsed() after, keep the minimum")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn even_squares() {
        assert_eq!(sum_even_squares(&[1, 2, 3, 4]), 4 + 16);
        assert_eq!(sum_even_squares(&[]), 0);
        assert_eq!(sum_even_squares(&[1, 3, 5]), 0);
    }

    #[test]
    fn squares_has_the_right_items_and_no_big_overallocation() {
        let v = squares(10);
        assert_eq!(v, vec![0, 1, 4, 9, 16, 25, 36, 49, 64, 81]);
        assert!(v.capacity() < 20);
        assert!(squares(0).is_empty());
    }

    #[test]
    fn growth_is_logarithmic_unless_reserved() {
        assert_eq!(growth_count(0, false), 0);
        assert_eq!(growth_count(1, false), 1);
        let grown = growth_count(1000, false);
        assert!((5..=12).contains(&grown), "grown = {grown}");
        assert_eq!(growth_count(1000, true), 0);
    }

    #[test]
    fn counts_words_by_frequency() {
        let text = "the cat and the dog and the bird";
        assert_eq!(
            word_counts(text),
            vec![("the", 3), ("and", 2), ("bird", 1), ("cat", 1), ("dog", 1)]
        );
        assert!(word_counts("   ").is_empty());
    }

    #[test]
    fn moving_average_matches_the_definition() {
        let out = moving_average(&[1.0, 2.0, 3.0, 4.0, 5.0], 3);
        assert_eq!(out.len(), 3);
        for (got, want) in out.iter().zip([2.0, 3.0, 4.0]) {
            assert!((got - want).abs() < 1e-9);
        }
        assert!(moving_average(&[1.0, 2.0], 3).is_empty());
        assert!(moving_average(&[1.0, 2.0], 0).is_empty());
        assert_eq!(moving_average(&[4.0], 1), vec![4.0]);
    }

    #[test]
    fn best_of_runs_the_closure_and_returns_the_minimum() {
        let mut calls = 0;
        let d = best_of(3, || {
            calls += 1;
            std::thread::sleep(Duration::from_millis(2));
        });
        assert_eq!(calls, 3);
        assert!(d >= Duration::from_millis(2));
        let mut once = 0;
        best_of(0, || once += 1);
        assert_eq!(once, 1);
    }
}
