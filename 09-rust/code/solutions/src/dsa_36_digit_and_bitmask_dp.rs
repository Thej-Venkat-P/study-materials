//! DSA lesson 36 — Digit and bitmask DP (reference solutions).
//!
//! The lesson is `08-dsa/36_digit_and_bitmask_dp.ipynb`; its "In Rust" section explains them.
//! Run the tests with `cargo test -p solutions dsa_36` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

use std::collections::VecDeque;

pub struct Solution;

const MOD: u64 = 1_000_000_007;

/// How many numbers from 0 to the number with these digits have a digit sum of at most `limit`? (mod 10⁹ + 7)
/// Works from left to right and keeps the one "tight" prefix apart from all smaller, "free" ones.
fn sum_at_most(digits: &[u8], limit: i32) -> u64 {
    if limit < 0 {
        return 0;
    }
    let limit = limit as usize;
    let mut free = vec![0u64; limit + 1]; // free[s]: smaller prefixes with digit sum s
    let mut tight = Some(0usize); // digit sum of the prefix that equals the bound
    for &digit in digits {
        let mut next = vec![0u64; limit + 1];
        for (sum, &count) in free.iter().enumerate().filter(|&(_, &count)| count > 0) {
            for d in 0..=9.min(limit - sum) {
                next[sum + d] = (next[sum + d] + count) % MOD;
            }
        }
        if let Some(sum) = tight {
            for d in 0..digit as usize {
                if sum + d <= limit {
                    next[sum + d] += 1; // a smaller digit: from here on the prefix is free
                }
            }
        }
        tight = tight
            .map(|sum| sum + digit as usize)
            .filter(|&sum| sum <= limit);
        free = next;
    }
    (free.iter().sum::<u64>() + u64::from(tight.is_some())) % MOD
}

/// Travelling salesman: the cheapest round trip from city 0 through all cities, O(2^n · n²).
pub fn shortest_tour(dist: &[Vec<u32>]) -> (u32, Vec<usize>) {
    let n = dist.len();
    let full = (1usize << n) - 1;
    let mut best = vec![vec![u32::MAX; n]; 1 << n]; // best[visited][last]
    let mut came = vec![vec![usize::MAX; n]; 1 << n];
    best[1][0] = 0;
    for mask in (1..=full).step_by(2) {
        for last in 0..n {
            let here = best[mask][last];
            if here == u32::MAX {
                continue; // not reachable, and MAX + 1 would overflow
            }
            for city in (0..n).filter(|&city| mask >> city & 1 == 0) {
                let bigger = mask | 1 << city;
                let length = here + dist[last][city];
                if length < best[bigger][city] {
                    best[bigger][city] = length;
                    came[bigger][city] = last;
                }
            }
        }
    }
    let home = |last: usize| best[full][last].saturating_add(dist[last][0]);
    let mut last = (0..n).min_by_key(|&last| home(last)).unwrap_or(0);
    let total = home(last);
    let (mut tour, mut mask) = (Vec::with_capacity(n), full);
    while last != usize::MAX {
        tour.push(last);
        let before = came[mask][last];
        mask ^= 1 << last;
        last = before;
    }
    tour.reverse();
    (total, tour)
}

/// Number of ways to cover a board with dominoes, cell by cell ("broken profile").
pub fn domino_tilings(rows: usize, cols: usize) -> u64 {
    let mut ways = vec![0u64; 1 << rows]; // index: which cells at the frontier are covered already
    ways[0] = 1;
    for _ in 0..cols {
        for r in 0..rows {
            let mut next = vec![0u64; 1 << rows];
            for (mask, &count) in ways.iter().enumerate().filter(|&(_, &count)| count > 0) {
                if mask >> r & 1 == 1 {
                    next[mask ^ 1 << r] += count; // covered: nothing to place
                } else {
                    next[mask | 1 << r] += count; // a domino to the right
                    if r + 1 < rows && mask >> (r + 1) & 1 == 0 {
                        next[mask | 1 << (r + 1)] += count; // a domino downwards
                    }
                }
            }
            ways = next;
        }
    }
    ways[0]
}

impl Solution {
    /// LeetCode 2719 — Count of Integers: digit DP with the trick f(num2) − f(num1 − 1).
    pub fn count(num1: String, num2: String, min_sum: i32, max_sum: i32) -> i32 {
        let digits = |s: &str| s.bytes().map(|b| b - b'0').collect::<Vec<u8>>();
        let in_range = |d: &[u8]| sum_at_most(d, max_sum) + MOD - sum_at_most(d, min_sum - 1);
        let (low, high) = (digits(&num1), digits(&num2));
        // num1 − 1 is awkward with strings: subtract everything up to num1 and add num1 itself again
        let sum_of_low: i32 = low.iter().map(|&d| i32::from(d)).sum();
        let low_counts = u64::from((min_sum..=max_sum).contains(&sum_of_low));
        ((in_range(&high) + 2 * MOD - in_range(&low) + low_counts) % MOD) as i32
    }

    /// LeetCode 847 — Shortest Path Visiting All Nodes: BFS over (node, visited set).
    pub fn shortest_path_length(graph: Vec<Vec<i32>>) -> i32 {
        let n = graph.len();
        let full = (1usize << n) - 1;
        let mut seen = vec![vec![false; n]; 1 << n];
        let mut queue = VecDeque::new();
        for v in 0..n {
            seen[1 << v][v] = true;
            queue.push_back((v, 1usize << v, 0));
        }
        while let Some((v, mask, steps)) = queue.pop_front() {
            if mask == full {
                return steps;
            }
            for &w in &graph[v] {
                let w = w as usize;
                let bigger = mask | 1 << w;
                if !seen[bigger][w] {
                    seen[bigger][w] = true;
                    queue.push_back((w, bigger, steps + 1));
                }
            }
        }
        -1 // cannot happen: the graph is connected
    }

    /// LeetCode 1986 — Minimum Number of Work Sessions to Finish the Tasks, O(2^n · n).
    pub fn min_sessions(tasks: Vec<i32>, session_time: i32) -> i32 {
        let n = tasks.len();
        // best[mask] = (sessions used, time used in the last one); smaller pairs are better
        let mut best = vec![(i32::MAX, i32::MAX); 1 << n];
        best[0] = (0, session_time); // no session is open yet
        for mask in 0..1usize << n {
            let (sessions, used) = best[mask];
            for (i, &time) in tasks.iter().enumerate() {
                if mask >> i & 1 == 0 {
                    let next = if used + time <= session_time {
                        (sessions, used + time)
                    } else {
                        (sessions + 1, time)
                    };
                    let bigger = mask | 1 << i;
                    best[bigger] = best[bigger].min(next);
                }
            }
        }
        best[(1 << n) - 1].0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tiny random generator, so that the tests need no crate.
    struct Lcg(u64);

    impl Lcg {
        fn below(&mut self, n: usize) -> usize {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (self.0 >> 33) as usize % n
        }
    }

    /// Calls `visit` with every order of `items[from..]`.
    fn permutations(items: &mut Vec<usize>, from: usize, visit: &mut dyn FnMut(&[usize])) {
        if from == items.len() {
            return visit(items);
        }
        for i in from..items.len() {
            items.swap(from, i);
            permutations(items, from + 1, visit);
            items.swap(from, i);
        }
    }

    #[test]
    fn count_of_integers_examples_and_brute_force() {
        let count = |a: u64, b: u64, lo, hi| Solution::count(a.to_string(), b.to_string(), lo, hi);
        assert_eq!(count(1, 12, 1, 8), 11);
        assert_eq!(count(1, 5, 1, 5), 5);
        let digit_sum = |mut x: u64| {
            let mut sum = 0;
            while x > 0 {
                sum += (x % 10) as i32;
                x /= 10;
            }
            sum
        };
        let mut rng = Lcg(1);
        for _ in 0..200 {
            let a = 1 + rng.below(3000) as u64;
            let b = a + rng.below(3000) as u64;
            let lo = 1 + rng.below(12) as i32;
            let hi = lo + rng.below(12) as i32;
            let slow = (a..=b)
                .filter(|&x| (lo..=hi).contains(&digit_sum(x)))
                .count();
            assert_eq!(count(a, b, lo, hi), slow as i32, "{a} {b} {lo} {hi}");
        }
        let top = format!("1{}", "0".repeat(22));
        assert!(Solution::count("1".into(), top, 1, 400) > 0);
    }

    #[test]
    fn tours_match_all_orders() {
        let mut rng = Lcg(2);
        for n in 1..=7 {
            for _ in 0..10 {
                let dist: Vec<Vec<u32>> = (0..n)
                    .map(|a| {
                        (0..n)
                            .map(|b| if a == b { 0 } else { 1 + rng.below(50) as u32 })
                            .collect()
                    })
                    .collect();
                let length = |tour: &[usize]| -> u32 {
                    (0..n).map(|i| dist[tour[i]][tour[(i + 1) % n]]).sum()
                };
                let mut slow = u32::MAX;
                permutations(&mut (0..n).collect(), 1, &mut |tour| {
                    slow = slow.min(length(tour))
                });
                let (total, tour) = shortest_tour(&dist);
                assert_eq!((total, length(&tour)), (slow, slow));
                let mut cities = tour.clone();
                cities.sort();
                assert_eq!((tour[0], cities), (0, (0..n).collect()));
            }
        }
    }

    #[test]
    fn known_numbers_of_tilings() {
        let two_rows: Vec<u64> = (1..=8).map(|cols| domino_tilings(2, cols)).collect();
        assert_eq!(two_rows, [1, 2, 3, 5, 8, 13, 21, 34]);
        assert_eq!(domino_tilings(3, 3), 0);
        assert_eq!(domino_tilings(4, 5), domino_tilings(5, 4));
        assert_eq!(domino_tilings(8, 8), 12_988_816);
    }

    #[test]
    fn shortest_path_visiting_all_nodes_examples() {
        let star = vec![vec![1, 2, 3], vec![0], vec![0], vec![0]];
        assert_eq!(Solution::shortest_path_length(star), 4);
        let house = vec![vec![1], vec![0, 2, 4], vec![1, 3, 4], vec![2], vec![1, 2]];
        assert_eq!(Solution::shortest_path_length(house), 4);
        assert_eq!(Solution::shortest_path_length(vec![vec![]]), 0);
    }

    #[test]
    fn min_sessions_matches_trying_all_orders() {
        assert_eq!(Solution::min_sessions(vec![1, 2, 3], 3), 2);
        assert_eq!(Solution::min_sessions(vec![3, 1, 3, 1, 1], 8), 2);
        assert_eq!(Solution::min_sessions(vec![1, 2, 3, 4, 5], 15), 1);
        let mut rng = Lcg(3);
        for _ in 0..60 {
            let tasks: Vec<i32> = (0..1 + rng.below(6))
                .map(|_| 1 + rng.below(10) as i32)
                .collect();
            let limit = tasks.iter().max().unwrap() + rng.below(5) as i32;
            let mut slow = i32::MAX;
            permutations(&mut (0..tasks.len()).collect(), 0, &mut |order| {
                let (mut sessions, mut used) = (0, limit);
                for &i in order {
                    if used + tasks[i] > limit {
                        (sessions, used) = (sessions + 1, 0);
                    }
                    used += tasks[i];
                }
                slow = slow.min(sessions);
            });
            assert_eq!(Solution::min_sessions(tasks, limit), slow);
        }
    }
}
