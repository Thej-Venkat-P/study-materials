//! Advanced lesson 09 example — data-parallel numeric work with `rayon` (and std only
//! otherwise): mean, variance, a histogram, a dot product and a Monte Carlo estimate of pi,
//! each written sequentially and with parallel iterators. Printed results are deterministic
//! (the "random" numbers come from a hash of the index); timings are not printed.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin a09_rust_for_data_and_ml

use rayon::prelude::*;

/// A deterministic pseudo-random number in [0, 1) from an index (splitmix64 hash).
fn unit(i: u64) -> f64 {
    let mut z = i.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
}

fn main() {
    let n = 200_000u64;
    let data: Vec<f64> = (0..n).map(unit).collect();

    println!("== 1. a parallel iterator is a one-word change ==");
    let seq: f64 = data.iter().map(|x| x * x).sum();
    let par: f64 = data.par_iter().map(|x| x * x).sum();
    println!(
        "  sum of squares equal within 1e-6: {}",
        (seq - par).abs() < 1e-6
    );
    println!(
        "  rayon worker threads available: {}",
        rayon::current_num_threads() >= 1
    );

    println!("== 2. mean and variance with map and reduce ==");
    let mean = data.par_iter().sum::<f64>() / n as f64;
    let var = data.par_iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1) as f64;
    println!("  mean     = {mean:.4} (a uniform [0,1) sample has mean 0.5)");
    println!(
        "  variance = {var:.4} (it has variance 1/12 = {:.4})",
        1.0 / 12.0
    );

    println!("== 3. a histogram with fold and reduce ==");
    let bins = 5;
    let hist = data
        .par_iter()
        .fold(
            || vec![0usize; bins],
            |mut h, &x| {
                h[((x * bins as f64) as usize).min(bins - 1)] += 1;
                h
            },
        )
        .reduce(
            || vec![0usize; bins],
            |mut a, b| {
                a.iter_mut().zip(b).for_each(|(x, y)| *x += y);
                a
            },
        );
    println!(
        "  counts per bin: {hist:?}, total = {}",
        hist.iter().sum::<usize>()
    );

    println!("== 4. dot product of two vectors ==");
    let a: Vec<f64> = (0..1000).map(|i| i as f64).collect();
    let b: Vec<f64> = (0..1000).map(|i| (i % 7) as f64).collect();
    let dot: f64 = a.par_iter().zip(&b).map(|(x, y)| x * y).sum();
    println!("  dot = {dot}");

    println!("== 5. Monte Carlo estimate of pi ==");
    let samples = 400_000u64;
    let inside = (0..samples)
        .into_par_iter()
        .filter(|&i| {
            let (x, y) = (unit(2 * i), unit(2 * i + 1));
            x * x + y * y < 1.0
        })
        .count();
    let pi = 4.0 * inside as f64 / samples as f64;
    println!("  pi is about {pi:.3} from {samples} samples");

    println!("== 6. sorting in parallel ==");
    let mut v: Vec<u64> = (0..100_000).map(|i| (unit(i) * 1e6) as u64).collect();
    v.par_sort_unstable();
    println!("  sorted: {}, first three: {:?}", v.is_sorted(), &v[..3]);
}
