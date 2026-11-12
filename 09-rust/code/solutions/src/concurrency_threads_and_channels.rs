//! Advanced lesson 01 — Concurrency: threads and channels (solutions). All results are
//! deterministic: they never depend on which thread finishes first.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;

/// Exercise 1: sum a slice using `parts` scoped threads (one chunk each).
pub fn parallel_sum(data: &[i64], parts: usize) -> i64 {
    let chunk = data.len().div_ceil(parts.max(1)).max(1);
    thread::scope(|s| {
        let handles: Vec<_> = data
            .chunks(chunk)
            .map(|piece| s.spawn(move || piece.iter().sum::<i64>()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

/// Exercise 2: spawn one thread per number; each sends `(n, n * n)` over a channel.
/// Return the pairs sorted by `n`.
pub fn squares_via_channel(numbers: Vec<u64>) -> Vec<(u64, u64)> {
    let (tx, rx) = mpsc::channel();
    for n in numbers {
        let tx = tx.clone();
        thread::spawn(move || {
            tx.send((n, n * n)).unwrap();
        });
    }
    drop(tx);
    let mut out: Vec<(u64, u64)> = rx.iter().collect();
    out.sort();
    out
}

/// Exercise 3: `threads` threads each add 1 to a shared counter `per_thread` times.
pub fn count_with_mutex(threads: usize, per_thread: usize) -> usize {
    let counter = Arc::new(Mutex::new(0usize));
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                for _ in 0..per_thread {
                    *counter.lock().unwrap() += 1;
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    *counter.lock().unwrap()
}

/// Exercise 4: the same job with an atomic instead of a mutex.
pub fn count_with_atomic(threads: usize, per_thread: usize) -> usize {
    let counter = Arc::new(AtomicUsize::new(0));
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                for _ in 0..per_thread {
                    counter.fetch_add(1, Ordering::Relaxed);
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    counter.load(Ordering::SeqCst)
}

/// Exercise 5: count words across lines, one thread per line, merging into a shared map.
pub fn parallel_word_count(lines: Vec<String>) -> BTreeMap<String, usize> {
    let totals = Arc::new(Mutex::new(BTreeMap::new()));
    let handles: Vec<_> = lines
        .into_iter()
        .map(|line| {
            let totals = Arc::clone(&totals);
            thread::spawn(move || {
                for word in line.split_whitespace() {
                    *totals
                        .lock()
                        .unwrap()
                        .entry(word.to_lowercase())
                        .or_insert(0) += 1;
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    totals.lock().unwrap().clone()
}

/// Exercise 6: a two-stage pipeline. Stage 1 doubles each number, stage 2 adds one;
/// the stages are separate threads joined by channels. Order is preserved.
pub fn pipeline(input: Vec<u32>) -> Vec<u32> {
    let (tx1, rx1) = mpsc::channel();
    let (tx2, rx2) = mpsc::channel();
    let stage1 = thread::spawn(move || {
        for n in rx1 {
            tx2.send(n * 2).unwrap();
        }
    });
    let stage2 = thread::spawn(move || rx2.iter().map(|n| n + 1).collect::<Vec<u32>>());
    for n in input {
        tx1.send(n).unwrap();
    }
    drop(tx1);
    stage1.join().unwrap();
    stage2.join().unwrap()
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
