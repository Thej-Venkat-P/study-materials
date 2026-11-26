//! DS lesson 13 — Choosing the right structure.
//! Run: cargo run -p examples --bin d13_choosing_the_right_structure

// The lesson is about `Vec`s: small demo vectors stay `vec!` even where an array would do.
#![allow(clippy::useless_vec)]

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

use indexmap::IndexMap;

/// Memoised Fibonacci that borrows the memo correctly: look up, then recurse, then insert.
struct Solver {
    memo: HashMap<u64, u64>,
}

impl Solver {
    fn fib(&mut self, n: u64) -> u64 {
        if n < 2 {
            return n;
        }
        if let Some(&cached) = self.memo.get(&n) {
            return cached; // the shared borrow ends here: `cached` is a copy
        }
        let value = self.fib(n - 1) + self.fib(n - 2);
        self.memo.insert(n, value);
        value
    }
}

/// A leaderboard: `HashMap` for "score of player", `BTreeSet` for "who is ranked where".
#[derive(Default)]
struct Leaderboard {
    score: HashMap<String, i64>,
    ranking: BTreeSet<(Reverse<i64>, String)>, // best score first, then name
}

impl Leaderboard {
    fn add(&mut self, player: &str, points: i64) {
        let old = self.score.get(player).copied();
        if let Some(old) = old {
            self.ranking.remove(&(Reverse(old), player.to_string()));
        }
        let new = old.unwrap_or(0) + points;
        self.score.insert(player.to_string(), new);
        self.ranking.insert((Reverse(new), player.to_string()));
    }
    fn top(&self, k: usize) -> Vec<(&str, i64)> {
        self.ranking
            .iter()
            .take(k)
            .map(|(Reverse(s), p)| (p.as_str(), *s))
            .collect()
    }
}

fn main() {
    println!("== 1. a tour: one line per structure ==");
    let sorted = [1, 3, 3, 5, 8, 13];
    println!(
        "  Vec + partition_point: first >= 4 is at index {}",
        sorted.partition_point(|&x| x < 4)
    );
    let mut bt: BTreeMap<i32, &str> = BTreeMap::from([(10, "ten"), (20, "twenty"), (30, "thirty")]);
    println!(
        "  BTreeMap floor(25) = {:?}, ceiling(25) = {:?}",
        bt.range(..=25).next_back(),
        bt.range(25..).next()
    );
    bt.insert(25, "twenty-five");
    println!(
        "  BTreeMap range 15..=30: {:?}",
        bt.range(15..=30).map(|(k, _)| *k).collect::<Vec<_>>()
    );
    let mut heap = BinaryHeap::new();
    for x in [5, 1, 8, 3] {
        heap.push(Reverse(x));
    }
    println!(
        "  BinaryHeap<Reverse>: pops {:?} first",
        heap.pop().map(|Reverse(x)| x)
    );
    let mut dq: VecDeque<i32> = (1..=4).collect();
    dq.push_front(0);
    dq.pop_back();
    println!("  VecDeque after push_front(0), pop_back(): {dq:?}");
    let mut im: IndexMap<&str, i32> = IndexMap::new();
    for w in ["pear", "apple", "pear", "fig", "apple", "pear"] {
        *im.entry(w).or_insert(0) += 1;
    }
    println!("  IndexMap counts, first-seen order: {im:?}");
    let hs: HashSet<i32> = [3, 1, 3, 2].into_iter().collect();
    let mut hv: Vec<_> = hs.into_iter().collect();
    hv.sort();
    println!("  HashSet de-duplicates (sorted for printing): {hv:?}");

    println!("\n== 2. borrow-checker fixes ==");
    // (a) mutate while iterating: collect first, or loop by index
    let mut v = vec![1, 2, 3];
    let extra: Vec<i32> = v.iter().filter(|&&x| x % 2 == 1).map(|x| x * 10).collect();
    v.extend(extra);
    println!("  (a) collect then extend: {v:?}");
    let mut w = vec![1, 2, 3];
    for i in 0..w.len() {
        if w[i] % 2 == 1 {
            w.push(w[i] * 10); // `w.len()` was read once, so only the original items are visited
        }
    }
    println!("      index loop:          {w:?}");
    // (b) read a map entry, then insert into the same map
    let mut seen: HashMap<String, Vec<usize>> = HashMap::from([("a".to_string(), vec![0])]);
    let copy = seen.get("a").cloned();
    if let Some(list) = copy {
        seen.insert("b".to_string(), list);
    }
    seen.entry("c".to_string()).or_default().push(7);
    let mut keys: Vec<_> = seen.keys().cloned().collect();
    keys.sort();
    println!("  (b) clone out, then insert; or use entry(): keys {keys:?}");
    // (c) moving a String out of a Vec by index
    let mut words = vec!["tea".to_string(), "eat".to_string(), "ate".to_string()];
    let a = words[0].clone();
    let b = std::mem::take(&mut words[1]);
    let c = words.swap_remove(2);
    println!("  (c) clone: {a:?}, mem::take: {b:?}, swap_remove: {c:?}, left: {words:?}");
    // (d) two elements of one Vec
    let mut nodes = vec![1, 2, 3, 4];
    nodes.swap(0, 3);
    let (left, right) = nodes.split_at_mut(2);
    left[0] += right[0];
    if let Ok([x, y]) = nodes.get_disjoint_mut([1, 2]) {
        std::mem::swap(x, y);
    }
    println!(
        "  (d) swap, split_at_mut, get_disjoint_mut: {nodes:?}; same index twice is an error: {}",
        nodes.get_disjoint_mut([1, 1]).is_err()
    );
    // (e) a memo inside `&mut self`
    let mut solver = Solver {
        memo: HashMap::new(),
    };
    println!("  (e) fib(60) with the memo in self: {}", solver.fib(60));
    // (f) indices, not references
    let names = vec!["x".to_string(), "y".to_string(), "z".to_string()];
    let order: Vec<usize> = vec![2, 0, 1];
    let picked: Vec<&String> = order.iter().map(|&i| &names[i]).collect();
    println!("  (f) a Vec<usize> of indices into `names`: {picked:?}");

    println!("\n== 3. combining structures ==");
    let mut board = Leaderboard::default();
    for (p, pts) in [
        ("ana", 50),
        ("ben", 70),
        ("cy", 60),
        ("ana", 30),
        ("ben", -20),
    ] {
        board.add(p, pts);
    }
    println!("  leaderboard top 3: {:?}", board.top(3));
    let mut heap = BinaryHeap::new();
    let mut live: HashMap<&str, i32> = HashMap::new();
    for (task, prio) in [("build", 5), ("test", 3), ("build", 9), ("lint", 1)] {
        live.insert(task, prio);
        heap.push((prio, task)); // a changed priority becomes a NEW entry: the old one is now stale
    }
    let mut order = Vec::new();
    while let Some((prio, task)) = heap.pop() {
        if live.get(task) == Some(&prio) {
            order.push((task, prio)); // only entries that still match the live table count
        }
    }
    println!("  priority queue with lazy deletion: {order:?}");
    let (a, b): (Vec<usize>, Vec<usize>) = (0..6).partition(|i| i % 2 == 0);
    println!("  Iterator::partition split: {a:?} / {b:?}");
}
