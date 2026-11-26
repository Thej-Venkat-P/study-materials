//! DS lesson 06 — BTreeMap and BTreeSet as sorted containers.
//! Run: cargo run -p examples --bin d06_btreemap_and_btreeset_sorted_containers

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ops::Bound::{Excluded, Included, Unbounded};

/// Floor and ceiling of `x` in a sorted set: Python's `SortedList.bisect` pair.
fn floor_ceiling(set: &BTreeSet<i32>, x: i32) -> (Option<i32>, Option<i32>) {
    (
        set.range(..=x).next_back().copied(),
        set.range(x..).next().copied(),
    )
}

fn main() {
    println!("== 1. sorted by construction ==");
    let mut scores: BTreeMap<&str, i32> = BTreeMap::new();
    for (name, s) in [("mia", 71), ("ali", 90), ("zoe", 64), ("bob", 90)] {
        scores.insert(name, s);
    }
    println!("  map in key order: {scores:?}");
    let hash: HashMap<&str, i32> = scores.iter().map(|(&k, &v)| (k, v)).collect();
    let mut hash_keys: Vec<_> = hash.keys().copied().collect();
    hash_keys.sort();
    println!("  HashMap needs a sort first: {hash_keys:?}");
    let set: BTreeSet<i32> = [40, 10, 30, 10, 20].into_iter().collect();
    println!("  set of [40, 10, 30, 10, 20]: {set:?} (duplicates gone)");
    println!(
        "  first = {:?}, last = {:?}, len = {}",
        set.first(),
        set.last(),
        set.len()
    );

    println!("== 2. range queries ==");
    let s: BTreeSet<i32> = (1..=10).map(|x| x * 10).collect(); // 10, 20, ..., 100
    println!("  set = {s:?}");
    println!(
        "  range(25..70)    = {:?}",
        s.range(25..70).collect::<Vec<_>>()
    );
    println!(
        "  range(30..=60)   = {:?}",
        s.range(30..=60).collect::<Vec<_>>()
    );
    println!(
        "  range(..=30)     = {:?}",
        s.range(..=30).collect::<Vec<_>>()
    );
    println!(
        "  range(90..)      = {:?}",
        s.range(90..).collect::<Vec<_>>()
    );
    let after_50: Vec<_> = s.range((Excluded(50), Unbounded)).collect();
    println!("  strictly > 50    = {after_50:?}");
    let mixed: Vec<_> = s.range((Excluded(30), Included(60))).collect();
    println!("  (30, 60]         = {mixed:?}");
    println!(
        "  last 3 items     = {:?}",
        s.iter().rev().take(3).collect::<Vec<_>>()
    );
    println!("  count in [25, 70) = {}", s.range(25..70).count());

    println!("== 3. floor and ceiling ==");
    for x in [5, 25, 50, 100, 101] {
        println!(
            "  x = {x:>3}: (floor, ceiling) = {:?}",
            floor_ceiling(&s, x)
        );
    }
    println!(
        "  predecessor of 50 (strictly smaller): {:?}",
        s.range(..50).next_back()
    );
    println!(
        "  successor of 50 (strictly larger):   {:?}",
        s.range((Excluded(50), Unbounded)).next()
    );

    println!("== 4. the ends and splitting ==");
    let mut m: BTreeMap<i32, &str> = BTreeMap::new();
    for (k, v) in [(5, "e"), (1, "a"), (9, "i"), (3, "c"), (7, "g")] {
        m.insert(k, v);
    }
    println!("  first_key_value = {:?}", m.first_key_value());
    println!("  last_key_value  = {:?}", m.last_key_value());
    println!("  pop_first       = {:?}", m.pop_first());
    println!("  pop_last        = {:?}", m.pop_last());
    println!("  after the pops  = {m:?}");
    let upper = m.split_off(&5); // everything with key >= 5 moves to `upper`
    println!("  split_off(&5): lower = {m:?}, upper = {upper:?}");
    m.extend(upper);
    println!("  extend back    = {m:?}");
    // A priority queue with decrease-key-free "pop the smallest": pop_first in a loop.
    let mut tasks: BTreeSet<(u32, &str)> = [(3, "write"), (1, "plan"), (2, "code")]
        .into_iter()
        .collect();
    while let Some((prio, name)) = tasks.pop_first() {
        println!("  run priority {prio}: {name}");
    }

    println!("== 5. a multiset: BTreeMap<value, count> ==");
    let mut ms: BTreeMap<i32, usize> = BTreeMap::new();
    for x in [5, 1, 5, 9, 1, 5] {
        *ms.entry(x).or_insert(0) += 1;
    }
    println!("  counts = {ms:?}");
    println!(
        "  min = {:?}, max = {:?}",
        ms.first_key_value().map(|(k, _)| k),
        ms.last_key_value().map(|(k, _)| k)
    );
    // remove one copy of 1, then another: the key disappears at zero
    for _ in 0..2 {
        if let Some(c) = ms.get_mut(&1) {
            *c -= 1;
            if *c == 0 {
                ms.remove(&1);
            }
        }
    }
    println!(
        "  after removing two 1s: {ms:?}, min is now {:?}",
        ms.keys().next()
    );
    let total: usize = ms.values().sum();
    println!("  total copies = {total}");

    println!("== 6. mutating through a range, and retain ==");
    let mut stock: BTreeMap<u32, i32> = (1..=6).map(|k| (k * 10, 100)).collect();
    for (_, v) in stock.range_mut(20..=40) {
        *v -= 25;
    }
    println!("  after range_mut(20..=40): {stock:?}");
    stock.retain(|_, v| *v >= 100);
    println!("  after retain(v >= 100):   {stock:?}");

    println!("== 7. order statistics: no rank, no select ==");
    let big: BTreeSet<i32> = (0..1000).map(|x| x * 3).collect();
    println!(
        "  3rd smallest = {:?} (iter().nth(2), walks 3 items)",
        big.iter().nth(2)
    );
    println!(
        "  500th smallest = {:?} (walks 500 items: O(k))",
        big.iter().nth(499)
    );
    println!(
        "  rank of 1500 (items < 1500) = {} (range(..1500).count(): O(k))",
        big.range(..1500).count()
    );

    println!("== 8. an interval map: My Calendar ==");
    let mut booked: BTreeMap<i32, i32> = BTreeMap::new(); // start -> end, disjoint
    for (start, end) in [(10, 20), (15, 25), (20, 30), (5, 11), (0, 10)] {
        let clash = booked
            .range(..end)
            .next_back()
            .is_some_and(|(_, &e)| e > start);
        if !clash {
            booked.insert(start, end);
        }
        println!("  book [{start}, {end}) -> {}", !clash);
    }
    println!("  calendar: {booked:?}");
}
