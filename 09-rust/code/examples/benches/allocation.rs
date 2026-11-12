//! Advanced lesson 07 — criterion benchmark: growing a `Vec` with and without reserving.
//! Run it with `cargo bench -p examples --bench allocation` (from `09-rust/code`).

use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use std::time::Duration;

fn bench(c: &mut Criterion) {
    let mut group = c.benchmark_group("build_vec_10000");
    group
        .warm_up_time(Duration::from_millis(300))
        .measurement_time(Duration::from_secs(1));
    group.bench_function("push_grow", |b| {
        b.iter(|| {
            let mut v = Vec::new();
            for i in 0..10_000u32 {
                v.push(black_box(i));
            }
            v
        })
    });
    group.bench_function("with_capacity", |b| {
        b.iter(|| {
            let mut v = Vec::with_capacity(10_000);
            for i in 0..10_000u32 {
                v.push(black_box(i));
            }
            v
        })
    });
    group.bench_function("collect_range", |b| {
        b.iter(|| (0..black_box(10_000u32)).collect::<Vec<_>>())
    });
    group.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
