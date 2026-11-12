//! Advanced lesson 07 — Performance and profiling (solutions). Tests check results and
//! machine-independent facts only: never "faster than X milliseconds".

use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Exercise 1: sum of the squares of the even numbers, as one iterator chain.
pub fn sum_even_squares(data: &[u64]) -> u64 {
    data.iter().filter(|&&x| x % 2 == 0).map(|&x| x * x).sum()
}

/// Exercise 2: the squares of `0..n`, built with a single up-front allocation.
pub fn squares(n: usize) -> Vec<u64> {
    let mut out = Vec::with_capacity(n);
    out.extend((0..n as u64).map(|i| i * i));
    out
}

/// Exercise 3: push `n` numbers into a `Vec<u32>` and count how many times its capacity
/// changed. With `reserve` the vector is created with room for all `n` items first.
pub fn growth_count(n: usize, reserve: bool) -> usize {
    let mut v: Vec<u32> = if reserve {
        Vec::with_capacity(n)
    } else {
        Vec::new()
    };
    let mut last = v.capacity();
    let mut changes = 0;
    for i in 0..n as u32 {
        v.push(i);
        if v.capacity() != last {
            changes += 1;
            last = v.capacity();
        }
    }
    changes
}

/// Exercise 4: count words without allocating a `String` per word. Words are the pieces
/// of `split_whitespace`; sort by count (high first), then alphabetically.
pub fn word_counts(text: &str) -> Vec<(&str, usize)> {
    let mut map: HashMap<&str, usize> = HashMap::new();
    for w in text.split_whitespace() {
        *map.entry(w).or_insert(0) += 1;
    }
    let mut out: Vec<(&str, usize)> = map.into_iter().collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    out
}

/// Exercise 5: moving average with window `k` in O(n): keep a running sum instead of
/// re-adding `k` numbers for every position. Returns `data.len() - k + 1` values, or an
/// empty vector when `k` is 0 or larger than the data.
pub fn moving_average(data: &[f64], k: usize) -> Vec<f64> {
    if k == 0 || k > data.len() {
        return Vec::new();
    }
    let mut sum: f64 = data[..k].iter().sum();
    let mut out = Vec::with_capacity(data.len() - k + 1);
    out.push(sum / k as f64);
    for i in k..data.len() {
        sum += data[i] - data[i - k];
        out.push(sum / k as f64);
    }
    out
}

/// Exercise 6: run `f` `runs` times and return the fastest run (at least one run is made).
pub fn best_of(runs: usize, mut f: impl FnMut()) -> Duration {
    (0..runs.max(1))
        .map(|_| {
            let start = Instant::now();
            f();
            start.elapsed()
        })
        .min()
        .unwrap()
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
