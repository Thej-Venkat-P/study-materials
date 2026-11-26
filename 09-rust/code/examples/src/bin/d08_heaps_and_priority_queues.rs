//! DS lesson 08 — Heaps and priority queues.
//! Run: cargo run -p examples --bin d08_heaps_and_priority_queues

use ordered_float::OrderedFloat;
use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;
use std::collections::binary_heap::PeekMut;

/// A task whose *cheapest* instance should come out first, so `cmp` is reversed.
#[derive(Debug, PartialEq, Eq)]
struct Task {
    cost: u32,
    name: &'static str,
}

impl Ord for Task {
    fn cmp(&self, other: &Self) -> Ordering {
        // BinaryHeap is a max-heap: comparing `other` to `self` makes the smallest cost the "largest".
        other
            .cost
            .cmp(&self.cost)
            .then_with(|| self.name.cmp(other.name)) // ties broken by name, so Ord agrees with Eq
    }
}

impl PartialOrd for Task {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// An `f64` with a total order, made with std only (`f64::total_cmp`).
#[derive(Debug, Clone, Copy)]
struct Dist(f64);

// Not derived: IEEE `==` says 0.0 == -0.0, but `total_cmp` orders them. Eq must agree with Ord.
impl PartialEq for Dist {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Dist {}

impl Ord for Dist {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}

impl PartialOrd for Dist {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn main() {
    println!("== 1. BinaryHeap is a max-heap ==");
    let mut heap = BinaryHeap::new();
    for x in [5, 1, 8, 3, 9, 2] {
        heap.push(x);
    }
    println!("  peek = {:?}, len = {}", heap.peek(), heap.len());
    let mut popped = Vec::new();
    while let Some(x) = heap.pop() {
        popped.push(x);
    }
    println!("  popping everything: {popped:?}");
    let from_vec = BinaryHeap::from(vec![5, 1, 8, 3, 9, 2]); // heapify: O(n)
    println!(
        "  from a Vec, internal array = {:?}",
        from_vec.clone().into_vec()
    );
    println!(
        "  into_sorted_vec (ascending) = {:?}",
        from_vec.into_sorted_vec()
    );

    println!("== 2. min-heap with Reverse, tuples as priorities ==");
    let mut mins = BinaryHeap::new();
    for x in [5, 1, 8, 3] {
        mins.push(Reverse(x));
    }
    println!(
        "  smallest first: {:?}",
        std::iter::from_fn(|| mins.pop().map(|Reverse(x)| x)).collect::<Vec<_>>()
    );
    let mut jobs = BinaryHeap::new();
    for (prio, name) in [(2, "email"), (5, "deploy"), (2, "backup"), (5, "alert")] {
        jobs.push((prio, name));
    }
    print!("  (priority, name) max first:");
    while let Some((p, n)) = jobs.pop() {
        print!(" ({p}, {n})");
    }
    println!();
    let mut dj = BinaryHeap::new();
    for (d, node) in [(7u32, 'c'), (2, 'a'), (2, 'b'), (9, 'd')] {
        dj.push(Reverse((d, node)));
    }
    print!("  Reverse((dist, node)) smallest first:");
    while let Some(Reverse((d, n))) = dj.pop() {
        print!(" ({d}, {n})");
    }
    println!();

    println!("== 3. a struct with a custom Ord ==");
    let mut tasks = BinaryHeap::new();
    for (cost, name) in [(30, "render"), (10, "parse"), (20, "lint"), (10, "fetch")] {
        tasks.push(Task { cost, name });
    }
    while let Some(t) = tasks.pop() {
        println!("  run {:<6} (cost {})", t.name, t.cost);
    }

    println!("== 4. peek_mut: change the top in place ==");
    let mut h = BinaryHeap::from(vec![9, 7, 5, 3]);
    if let Some(mut top) = h.peek_mut() {
        *top = 4; // sifts down when `top` is dropped
    }
    println!(
        "  replaced 9 by 4; into_sorted_vec = {:?}",
        h.clone().into_sorted_vec()
    );
    let gone = h.peek_mut().map(PeekMut::pop);
    println!("  PeekMut::pop removed {gone:?}; len now {}", h.len());

    println!("== 5. floats: total_cmp wrapper and ordered_float ==");
    let xs = [2.5, -1.0, 7.25, 0.0, 3.5];
    let mut std_heap: BinaryHeap<Dist> = xs.iter().map(|&x| Dist(x)).collect();
    print!("  Dist (f64::total_cmp), largest first:");
    while let Some(Dist(x)) = std_heap.pop() {
        print!(" {x}");
    }
    println!();
    let mut of_heap: BinaryHeap<Reverse<OrderedFloat<f64>>> =
        xs.iter().map(|&x| Reverse(OrderedFloat(x))).collect();
    print!("  Reverse<OrderedFloat>, smallest first:");
    while let Some(Reverse(OrderedFloat(x))) = of_heap.pop() {
        print!(" {x}");
    }
    println!();
    let mut mixed = [f64::NAN, 1.0, f64::INFINITY, -f64::NAN, -2.0];
    mixed.sort_by(|a, b| a.total_cmp(b));
    println!("  total_cmp order with NaN: {mixed:?}");
    let mut of_mixed = [
        OrderedFloat(f64::NAN),
        OrderedFloat(1.0),
        OrderedFloat(f64::INFINITY),
        OrderedFloat(-2.0),
    ];
    of_mixed.sort();
    println!("  OrderedFloat order with NaN: {of_mixed:?}");
    println!(
        "  OrderedFloat(0.0) == OrderedFloat(-0.0): {}",
        OrderedFloat(0.0) == OrderedFloat(-0.0)
    );
    println!(
        "  Dist(0.0) == Dist(-0.0) (through cmp): {}, cmp = {:?}",
        Dist(0.0) == Dist(-0.0),
        Dist(0.0).cmp(&Dist(-0.0))
    );

    println!("== 6. top-k with a min-heap of size k ==");
    let stream = [5, 12, 3, 99, 41, 7, 64, 8, 23];
    let k = 3;
    let mut top: BinaryHeap<Reverse<i32>> = BinaryHeap::new();
    for &x in &stream {
        top.push(Reverse(x));
        if top.len() > k {
            top.pop(); // forget the smallest of the k + 1
        }
    }
    let mut largest: Vec<i32> = top.into_iter().map(|Reverse(x)| x).collect();
    largest.sort_unstable_by(|a, b| b.cmp(a));
    println!("  {k} largest of {stream:?} = {largest:?}");
    let mut sorted = stream.to_vec();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    println!("  same by sorting everything:  {:?}", &sorted[..k]);

    println!("== 7. k-way merge ==");
    let lists = [vec![1, 4, 7], vec![2, 5], vec![0, 3, 6, 9]];
    let mut heap = BinaryHeap::new();
    for (i, l) in lists.iter().enumerate() {
        heap.push(Reverse((l[0], i, 0usize)));
    }
    let mut merged = Vec::new();
    while let Some(Reverse((v, i, pos))) = heap.pop() {
        merged.push(v);
        if let Some(&next) = lists[i].get(pos + 1) {
            heap.push(Reverse((next, i, pos + 1)));
        }
    }
    println!("  merged = {merged:?}");

    println!("== 8. two heaps: the running median ==");
    let mut low: BinaryHeap<i32> = BinaryHeap::new(); // smaller half
    let mut high: BinaryHeap<Reverse<i32>> = BinaryHeap::new(); // larger half
    for x in [5, 15, 1, 3, 8, 7] {
        low.push(x);
        let m = low.pop().unwrap();
        high.push(Reverse(m));
        if high.len() > low.len() {
            low.push(high.pop().unwrap().0);
        }
        let median = if low.len() > high.len() {
            *low.peek().unwrap() as f64
        } else {
            (*low.peek().unwrap() as f64 + high.peek().unwrap().0 as f64) / 2.0
        };
        println!("  after {x:>2}: median = {median}");
    }

    println!("== 9. Dijkstra preview ==");
    // edges: (from, to, weight); nodes 0..5
    let edges = [
        (0, 1, 4),
        (0, 2, 1),
        (2, 1, 2),
        (1, 3, 1),
        (2, 3, 5),
        (3, 4, 3),
    ];
    let mut adj: Vec<Vec<(usize, u32)>> = vec![Vec::new(); 5];
    for &(u, v, w) in &edges {
        adj[u].push((v, w));
    }
    let mut dist = vec![u32::MAX; 5];
    let mut pq = BinaryHeap::new();
    dist[0] = 0;
    pq.push(Reverse((0u32, 0usize)));
    let mut pops = 0;
    while let Some(Reverse((d, u))) = pq.pop() {
        pops += 1;
        if d > dist[u] {
            continue; // stale entry
        }
        for &(v, w) in &adj[u] {
            if d + w < dist[v] {
                dist[v] = d + w;
                pq.push(Reverse((dist[v], v)));
            }
        }
    }
    println!(
        "  shortest distances from 0 = {dist:?} ({pops} heap pops for {} edges)",
        edges.len()
    );
}
