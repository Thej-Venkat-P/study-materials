//! Counts the prime numbers below 10 million.
//!
//!     rustc -C opt-level=3 -o sieve_rs sieve.rs && ./sieve_rs
use std::time::Instant;

fn count_primes(n: usize) -> usize {
    let mut composite = vec![false; n];
    let mut count = 0;
    for i in 2..n {
        if composite[i] {
            continue;
        }
        count += 1;
        let mut j = i * i;
        while j < n {
            composite[j] = true;
            j += i;
        }
    }
    count
}

fn main() {
    let mut count = 0;
    let mut times: Vec<f64> = (0..7)
        .map(|_| {
            let start = Instant::now();
            count = count_primes(10_000_000);
            start.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    times.sort_by(f64::total_cmp);
    println!("Rust: {count} primes, median {:.1} ms", times[3]);
}
