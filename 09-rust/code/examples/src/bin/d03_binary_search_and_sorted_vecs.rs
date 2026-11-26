//! DS lesson 03 — Binary search and sorted vecs.
//! Run: cargo run -p examples --bin d03_binary_search_and_sorted_vecs

/// First index whose item is >= `target` (Python's `bisect_left`).
fn lower_bound(a: &[i32], target: i32) -> usize {
    a.partition_point(|&x| x < target)
}

/// First index whose item is > `target` (Python's `bisect_right`).
fn upper_bound(a: &[i32], target: i32) -> usize {
    a.partition_point(|&x| x <= target)
}

/// Binary search written by hand on the half-open range [lo, hi): no `mid - 1`, no underflow.
fn lower_bound_by_hand(a: &[i32], target: i32) -> usize {
    let (mut lo, mut hi) = (0, a.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if a[mid] < target {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

/// Binary search on the answer: smallest eating speed that finishes all piles in `h` hours.
fn min_eating_speed(piles: &[i32], h: i64) -> i32 {
    let hours = |speed: i64| -> i64 { piles.iter().map(|&p| (p as i64 + speed - 1) / speed).sum() };
    let (mut lo, mut hi) = (1i64, *piles.iter().max().unwrap() as i64);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if hours(mid) <= h {
            hi = mid; // mid is fast enough: the answer is mid or smaller
        } else {
            lo = mid + 1; // too slow
        }
    }
    lo as i32
}

#[derive(Debug)]
struct Event {
    time: u32,
    name: &'static str,
}

fn main() {
    let a = [1, 2, 4, 4, 4, 7, 9];

    println!("== 1. binary_search returns Result<usize, usize> ==");
    println!("  a = {a:?}");
    for t in [7, 3, 0, 10] {
        println!("  binary_search({t:>2}) = {:?}", a.binary_search(&t));
    }
    println!(
        "  binary_search(4) with duplicates: {:?} (any of indices 2..=4)",
        a.binary_search(&4)
    );

    println!("\n== 2. partition_point is bisect_left / bisect_right ==");
    println!("  target  lower_bound  upper_bound   (Python: bisect_left, bisect_right)");
    for t in [0, 1, 3, 4, 8, 9, 10] {
        println!(
            "  {t:>6}  {:>11}  {:>11}",
            lower_bound(&a, t),
            upper_bound(&a, t)
        );
    }
    println!(
        "  count of 4 = upper - lower = {}",
        upper_bound(&a, 4) - lower_bound(&a, 4)
    );
    println!(
        "  count in 2..=7 = {}",
        upper_bound(&a, 7) - lower_bound(&a, 2)
    );
    println!(
        "  by hand agrees: {}",
        (0..12).all(|t| lower_bound_by_hand(&a, t) == lower_bound(&a, t))
    );

    println!("\n== 3. how many comparisons does it take? ==");
    for n in [1_000usize, 1_000_000, 100_000_000] {
        let big: Vec<u32> = (0..n as u32).collect();
        let mut steps = 0;
        let _ = big.binary_search_by(|x| {
            steps += 1;
            x.cmp(&(n as u32 - 1))
        });
        println!(
            "  n = {n:>11}: {steps:>2} comparisons to find the last item (log2 n = {:.1})",
            (n as f64).log2()
        );
    }

    println!("\n== 4. keeping a Vec sorted ==");
    let mut sorted = vec![10, 20, 30, 40];
    for x in [25, 5, 50, 20] {
        let pos = sorted.partition_point(|&y| y < x); // insert before equal items
        sorted.insert(pos, x);
        println!("  insert {x:>2} at {pos} -> {sorted:?}");
    }
    let pos = sorted.binary_search(&99).unwrap_or_else(|p| p);
    println!("  binary_search(&99).unwrap_or_else(|p| p) = {pos} (the insertion point)");

    println!("\n== 5. records: binary_search_by_key and _by ==");
    let events = [
        Event {
            time: 5,
            name: "boot",
        },
        Event {
            time: 9,
            name: "login",
        },
        Event {
            time: 12,
            name: "click",
        },
        Event {
            time: 20,
            name: "logout",
        },
    ];
    println!(
        "  by_key(12): {:?}",
        events
            .binary_search_by_key(&12, |e| e.time)
            .map(|i| events[i].name)
    );
    println!(
        "  by_key(13): {:?}",
        events.binary_search_by_key(&13, |e| e.time)
    );
    let first_after = events.partition_point(|e| e.time <= 12);
    println!("  first event after time 12: {:?}", events.get(first_after));
    let temps = [-3.5_f64, 0.0, 1.25, 8.0];
    println!(
        "  f64 via binary_search_by + total_cmp: {:?}",
        temps.binary_search_by(|x| x.total_cmp(&1.25))
    );

    println!("\n== 6. binary search on the answer (Koko eats bananas) ==");
    let piles = [3, 6, 7, 11];
    for h in [8, 5, 4] {
        println!(
            "  piles {piles:?}, h = {h}: minimum speed {}",
            min_eating_speed(&piles, h)
        );
    }
    println!(
        "  (piles = [30, 11, 23, 4, 20], h = 6 -> {})",
        min_eating_speed(&[30, 11, 23, 4, 20], 6)
    );
}
