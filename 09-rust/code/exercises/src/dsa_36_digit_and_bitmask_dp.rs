//! DSA lesson 36 — Digit and bitmask DP (exercises).
//!
//! The lesson is `08-dsa/36_digit_and_bitmask_dp.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! Run the tests with `cargo test -p exercises dsa_36` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

use std::collections::VecDeque;

pub struct Solution;

const MOD: u64 = 1_000_000_007;

/// How many numbers from 0 to the number with these digits have a digit sum of at most `limit`? (mod 10⁹ + 7)
/// Works from left to right and keeps the one "tight" prefix apart from all smaller, "free" ones.
fn sum_at_most(digits: &[u8], limit: i32) -> u64 {
    todo!(
        "digit by digit: each free prefix may take any digit 0..=9, the tight prefix a smaller digit (then it is free) or exactly the digit of the bound (then it stays tight)"
    )
}

/// Travelling salesman: the cheapest round trip from city 0 through all cities, O(2^n · n²).
pub fn shortest_tour(dist: &[Vec<u32>]) -> (u32, Vec<usize>) {
    todo!(
        "best[mask][last] = cheapest way from 0 through the cities in mask, ending at last; remember where you came from; add the way home at the end"
    )
}

/// Number of ways to cover a board with dominoes, cell by cell ("broken profile").
pub fn domino_tilings(rows: usize, cols: usize) -> u64 {
    todo!(
        "one cell at a time; bit r = cell in row r is covered already; covered: clear the bit; else place a domino to the right (set bit r) or downwards (set bit r + 1)"
    )
}

impl Solution {
    /// LeetCode 2719 — Count of Integers: digit DP with the trick f(num2) − f(num1 − 1).
    pub fn count(num1: String, num2: String, min_sum: i32, max_sum: i32) -> i32 {
        todo!(
            "numbers with sum <= max_sum minus numbers with sum <= min_sum - 1, for num2 and for num1; num1 itself counts"
        )
    }

    /// LeetCode 847 — Shortest Path Visiting All Nodes: BFS over (node, visited set).
    pub fn shortest_path_length(graph: Vec<Vec<i32>>) -> i32 {
        todo!("BFS with the states (node, visited mask); start at every node at once")
    }

    /// LeetCode 1986 — Minimum Number of Work Sessions to Finish the Tasks, O(2^n · n).
    pub fn min_sessions(tasks: Vec<i32>, session_time: i32) -> i32 {
        todo!(
            "best[mask] = (sessions, time used in the last session); add one task at a time and keep the smaller pair"
        )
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
