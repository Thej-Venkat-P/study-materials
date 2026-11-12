//! Advanced lesson 07 example — measuring before optimising: debug vs release, the same
//! job as loops and iterators, how a `Vec` grows, and counting heap allocations with a
//! tiny custom global allocator. Timings use `std::time::Instant` on small inputs; the
//! numbers differ on every machine, so the program prints them but draws conclusions
//! (booleans, counts) that hold everywhere.
//!
//! Run it from `09-rust/code` (try it with and without `--release`):
//!     cargo run -p examples --bin a07_performance_and_profiling
//!     cargo run --release -p examples --bin a07_performance_and_profiling

use std::alloc::{GlobalAlloc, Layout, System};
use std::fmt::Write as _;
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// Wraps the system allocator and counts every allocation.
struct Counting;

static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call is forwarded unchanged to `System`, which upholds the contract.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

/// How many heap allocations (including growths) does `f` cause?
fn allocations_in<R>(f: impl FnOnce() -> R) -> (R, usize) {
    let before = ALLOCATIONS.load(Ordering::Relaxed);
    let out = f();
    (out, ALLOCATIONS.load(Ordering::Relaxed) - before)
}

/// Best of `runs` timings: the minimum is the least noisy estimate.
fn best_of(runs: usize, mut f: impl FnMut()) -> Duration {
    (0..runs)
        .map(|_| {
            let t = Instant::now();
            f();
            t.elapsed()
        })
        .min()
        .unwrap()
}

fn for_loop(data: &[u64]) -> u64 {
    let mut total = 0;
    for &x in data {
        if x.is_multiple_of(2) {
            total += x * x;
        }
    }
    total
}

fn iterator(data: &[u64]) -> u64 {
    data.iter()
        .filter(|&&x| x.is_multiple_of(2))
        .map(|&x| x * x)
        .sum()
}

fn main() {
    println!("== 1. which profile am I running? ==");
    println!(
        "  debug assertions on (a debug build): {}",
        cfg!(debug_assertions)
    );

    println!("== 2. the same job, a loop and an iterator chain ==");
    let data: Vec<u64> = (0..1_000_000).collect();
    let a = for_loop(&data);
    let b = iterator(&data);
    println!("  both return {a}: {}", a == b);
    let t_loop = best_of(5, || {
        black_box(for_loop(black_box(&data)));
    });
    let t_iter = best_of(5, || {
        black_box(iterator(black_box(&data)));
    });
    println!("  loop     : {:>8.2?}", t_loop);
    println!("  iterator : {:>8.2?}", t_iter);

    println!("== 3. how a Vec grows ==");
    let mut v: Vec<u32> = Vec::new();
    let mut capacities = vec![v.capacity()];
    for i in 0..100 {
        v.push(i);
        if *capacities.last().unwrap() != v.capacity() {
            capacities.push(v.capacity());
        }
    }
    println!("  capacities seen while pushing 100 items: {capacities:?}");
    let mut w: Vec<u32> = Vec::with_capacity(100);
    w.extend(0..100);
    println!("  with_capacity(100) stays at {}", w.capacity());

    println!("== 4. counting allocations ==");
    let (_, grow) = allocations_in(|| {
        let mut v = Vec::new();
        for i in 0..1000u32 {
            v.push(i);
        }
        v
    });
    let (_, reserved) = allocations_in(|| {
        let mut v = Vec::with_capacity(1000);
        for i in 0..1000u32 {
            v.push(i);
        }
        v
    });
    println!("  push into Vec::new()        : {grow} allocations");
    println!("  push into with_capacity(1000): {reserved} allocation");

    let (_, fresh) = allocations_in(|| {
        let mut total = 0;
        for i in 0..100 {
            let s = format!("item-{i}");
            total += s.len();
        }
        total
    });
    let (_, reused) = allocations_in(|| {
        let mut total = 0;
        let mut s = String::with_capacity(16);
        for i in 0..100 {
            s.clear();
            write!(s, "item-{i}").unwrap();
            total += s.len();
        }
        total
    });
    println!("  100 x format!(...)           : {fresh} allocations");
    println!("  one reused String            : {reused} allocation");

    let words: Vec<String> = (0..50).map(|i| format!("w{i}")).collect();
    let (_, cloned) = allocations_in(|| words.clone());
    let (_, borrowed) = allocations_in(|| words.iter().map(|w| w.len()).sum::<usize>());
    println!("  cloning 50 Strings           : {cloned} allocations");
    println!("  borrowing them instead       : {borrowed} allocations");
}
