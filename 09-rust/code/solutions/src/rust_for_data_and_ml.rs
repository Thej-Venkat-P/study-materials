//! Advanced lesson 09 — Rust for data and ML (solutions): data-parallel numeric helpers
//! with `rayon`. Tests compare with sequential versions, so they do not depend on timing.

use rayon::prelude::*;

/// A deterministic pseudo-random number in [0, 1) from an index (splitmix64 hash).
pub fn unit(i: u64) -> f64 {
    let mut z = i.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
}

/// Exercise 1: the mean of a slice using a parallel iterator; `None` for an empty slice.
pub fn parallel_mean(data: &[f64]) -> Option<f64> {
    if data.is_empty() {
        None
    } else {
        Some(data.par_iter().sum::<f64>() / data.len() as f64)
    }
}

/// Exercise 2: the dot product of two equal-length slices (extra items of the longer one
/// are ignored), computed in parallel.
pub fn parallel_dot(a: &[f64], b: &[f64]) -> f64 {
    a.par_iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Exercise 3: count how many values fall into each of `bins` equal-width bins over
/// `[min, max)`. Values outside the range are ignored; `max` itself is ignored too.
pub fn parallel_histogram(data: &[f64], bins: usize, min: f64, max: f64) -> Vec<usize> {
    let width = (max - min) / bins as f64;
    data.par_iter()
        .fold(
            || vec![0usize; bins],
            |mut h, &x| {
                if x >= min && x < max {
                    let i = (((x - min) / width) as usize).min(bins - 1);
                    h[i] += 1;
                }
                h
            },
        )
        .reduce(
            || vec![0usize; bins],
            |mut a, b| {
                a.iter_mut().zip(b).for_each(|(x, y)| *x += y);
                a
            },
        )
}

/// Exercise 4: estimate pi from `samples` points `(unit(2i), unit(2i + 1))`: four times the
/// fraction that lands inside the unit circle (`x*x + y*y < 1`). Use a parallel range.
pub fn monte_carlo_pi(samples: u64) -> f64 {
    let inside = (0..samples)
        .into_par_iter()
        .filter(|&i| {
            let (x, y) = (unit(2 * i), unit(2 * i + 1));
            x * x + y * y < 1.0
        })
        .count();
    4.0 * inside as f64 / samples as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mean_matches_sequential() {
        assert_eq!(parallel_mean(&[]), None);
        assert_eq!(parallel_mean(&[4.0]), Some(4.0));
        let data: Vec<f64> = (0..10_000).map(unit).collect();
        let seq = data.iter().sum::<f64>() / data.len() as f64;
        assert!((parallel_mean(&data).unwrap() - seq).abs() < 1e-9);
    }

    #[test]
    fn dot_product() {
        assert_eq!(parallel_dot(&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0]), 32.0);
        assert_eq!(parallel_dot(&[], &[]), 0.0);
        assert_eq!(parallel_dot(&[1.0, 2.0, 3.0], &[1.0, 1.0]), 3.0);
    }

    #[test]
    fn histogram_counts() {
        let data = [0.0, 0.1, 0.5, 0.99, 1.0, -1.0, 2.0];
        assert_eq!(parallel_histogram(&data, 2, 0.0, 1.0), vec![2, 2]);
        let big: Vec<f64> = (0..50_000).map(unit).collect();
        let h = parallel_histogram(&big, 4, 0.0, 1.0);
        assert_eq!(h.iter().sum::<usize>(), 50_000);
        assert!(h.iter().all(|&c| c > 11_000 && c < 14_000));
    }

    #[test]
    fn pi_estimate() {
        let est = monte_carlo_pi(200_000);
        assert!((est - std::f64::consts::PI).abs() < 0.05, "est = {est}");
        let seq = (0..200_000u64)
            .filter(|&i| unit(2 * i).powi(2) + unit(2 * i + 1).powi(2) < 1.0)
            .count();
        assert_eq!(est, 4.0 * seq as f64 / 200_000.0);
    }
}
