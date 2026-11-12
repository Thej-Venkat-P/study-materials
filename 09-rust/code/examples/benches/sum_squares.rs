//! Advanced lesson 07 — criterion benchmark: the same job written three ways.
//! Run it with `cargo bench -p examples --bench sum_squares` (from `09-rust/code`).

use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use std::time::Duration;

/// Sum of the squares of the even numbers, written as a `for` loop over indexes.
#[allow(clippy::needless_range_loop)] // the index loop is the point of this benchmark
fn indexed(data: &[u64]) -> u64 {
    let mut total = 0;
    for i in 0..data.len() {
        if data[i].is_multiple_of(2) {
            total += data[i] * data[i];
        }
    }
    total
}

/// The same job as a `for` loop over the items.
fn for_loop(data: &[u64]) -> u64 {
    let mut total = 0;
    for &x in data {
        if x.is_multiple_of(2) {
            total += x * x;
        }
    }
    total
}

/// The same job as an iterator chain.
fn iterator(data: &[u64]) -> u64 {
    data.iter()
        .filter(|&&x| x.is_multiple_of(2))
        .map(|&x| x * x)
        .sum()
}

fn bench(c: &mut Criterion) {
    let mut group = c.benchmark_group("sum_squares");
    group
        .warm_up_time(Duration::from_millis(300))
        .measurement_time(Duration::from_secs(1));
    for n in [1_000u64, 100_000] {
        let data: Vec<u64> = (0..n).collect();
        group.bench_with_input(BenchmarkId::new("indexed", n), &data, |b, d| {
            b.iter(|| indexed(black_box(d)))
        });
        group.bench_with_input(BenchmarkId::new("for_loop", n), &data, |b, d| {
            b.iter(|| for_loop(black_box(d)))
        });
        group.bench_with_input(BenchmarkId::new("iterator", n), &data, |b, d| {
            b.iter(|| iterator(black_box(d)))
        });
    }
    group.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
