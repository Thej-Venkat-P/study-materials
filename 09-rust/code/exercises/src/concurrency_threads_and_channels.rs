//! Advanced lesson 01 — Concurrency: threads and channels (exercises). Replace each
//! `todo!()`, then run `cargo test -p exercises concurrency_threads_and_channels`.
//!
//! Imports you will want (add them when you need them): `std::thread`, `std::sync::mpsc`,
//! `std::sync::{Arc, Mutex}`, `std::sync::atomic::{AtomicUsize, Ordering}`.

use std::collections::BTreeMap;

/// Exercise 1: sum a slice using `parts` scoped threads (one chunk each).
pub fn parallel_sum(data: &[i64], parts: usize) -> i64 {
    todo!(
        "split the slice with chunks, spawn one scoped thread per chunk, join and add the partial sums"
    )
}

/// Exercise 2: spawn one thread per number; each sends `(n, n * n)` over a channel.
/// Return the pairs sorted by `n`.
pub fn squares_via_channel(numbers: Vec<u64>) -> Vec<(u64, u64)> {
    todo!(
        "clone the sender into each thread, drop the original, collect from the receiver and sort"
    )
}

/// Exercise 3: `threads` threads each add 1 to a shared counter `per_thread` times.
pub fn count_with_mutex(threads: usize, per_thread: usize) -> usize {
    todo!("share an Arc of Mutex of usize between the threads and join them all")
}

/// Exercise 4: the same job with an atomic instead of a mutex.
pub fn count_with_atomic(threads: usize, per_thread: usize) -> usize {
    todo!("share an Arc of AtomicUsize and use fetch_add")
}

/// Exercise 5: count words across lines, one thread per line, merging into a shared map.
pub fn parallel_word_count(lines: Vec<String>) -> BTreeMap<String, usize> {
    todo!("one thread per line, all locking a shared map and using the entry API")
}

/// Exercise 6: a two-stage pipeline. Stage 1 doubles each number, stage 2 adds one;
/// the stages are separate threads joined by channels. Order is preserved.
pub fn pipeline(input: Vec<u32>) -> Vec<u32> {
    todo!("two threads joined by two channels; drop the first sender so the stages finish")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parallel_sum_matches_sequential() {
        let data: Vec<i64> = (1..=1000).collect();
        assert_eq!(parallel_sum(&data, 4), 500_500);
        assert_eq!(parallel_sum(&data, 7), 500_500);
        assert_eq!(parallel_sum(&[], 3), 0);
        assert_eq!(parallel_sum(&[5], 8), 5);
    }

    #[test]
    fn squares_arrive_from_every_thread() {
        assert_eq!(
            squares_via_channel(vec![3, 1, 2]),
            vec![(1, 1), (2, 4), (3, 9)]
        );
        assert!(squares_via_channel(vec![]).is_empty());
    }

    #[test]
    fn mutex_counter_loses_no_updates() {
        assert_eq!(count_with_mutex(8, 500), 4000);
        assert_eq!(count_with_mutex(0, 10), 0);
    }

    #[test]
    fn atomic_counter_loses_no_updates() {
        assert_eq!(count_with_atomic(8, 500), 4000);
        assert_eq!(count_with_atomic(1, 0), 0);
    }

    #[test]
    fn word_count_merges_all_lines() {
        let lines = vec![
            "the cat sat".to_string(),
            "The dog sat".to_string(),
            "the end".to_string(),
        ];
        let counts = parallel_word_count(lines);
        assert_eq!(counts["the"], 3);
        assert_eq!(counts["sat"], 2);
        assert_eq!(counts["cat"], 1);
        assert_eq!(counts.len(), 5);
    }

    #[test]
    fn pipeline_keeps_order() {
        assert_eq!(pipeline(vec![1, 2, 3]), vec![3, 5, 7]);
        assert_eq!(pipeline(vec![]), Vec::<u32>::new());
    }
}
