//! DSA lesson 37 — DP optimisations (exercises).
//!
//! The lesson is `08-dsa/37_dp_optimisations.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! Run the tests with `cargo test -p exercises dsa_37` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

use std::collections::VecDeque;

pub struct Solution;

const MOD: u64 = 1_000_000_007;

/// A line y = slope · x + start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub slope: i64,
    pub start: i64,
}

impl Line {
    pub fn at(self, x: i64) -> i64 {
        self.slope * x + self.start
    }
}

/// Convex hull trick with a queue: the smallest value of many lines.
/// Lines must arrive with falling slopes, questions with growing x.
#[derive(Default)]
pub struct Hull {
    lines: VecDeque<Line>,
}

impl Hull {
    pub fn add(&mut self, new: Line) {
        todo!(
            "drop the last line b as long as the new line meets the line before it (a) at or before the point where b does; compare by cross multiplication"
        )
    }

    /// Smallest value at `x`; `None` without lines.
    pub fn best(&mut self, x: i64) -> Option<i64> {
        todo!("drop the first line while the second one is at least as good at x")
    }
}

/// Li Chao tree: lines in any order, questions in any order, for the x values 0..size.
pub struct LiChao {
    size: usize,
    best: Vec<Option<Line>>, // one line per node of a segment tree
}

impl LiChao {
    pub fn new(size: usize) -> Self {
        let size = size.next_power_of_two();
        LiChao {
            size,
            best: vec![None; 2 * size],
        }
    }

    pub fn add(&mut self, mut new: Line) {
        todo!(
            "the winner at the middle stays in the node, the loser goes to the side where its slope helps"
        )
    }

    pub fn best(&self, x: usize) -> Option<i64> {
        todo!("smallest value over the lines on the path from the leaf of x to the root")
    }
}

type Matrix = Vec<Vec<u64>>;

/// Matrix product modulo 10⁹ + 7.
fn multiply(a: &Matrix, b: &Matrix) -> Matrix {
    todo!("row times column, modulo MOD")
}

/// `a` to the power `n` by repeated squaring.
pub fn matrix_power(mut a: Matrix, mut n: u64) -> Matrix {
    todo!("repeated squaring, starting with the identity matrix")
}

impl Solution {
    /// LeetCode 1696 — Jump Game VI: the best of the last k results, kept in a monotonic queue.
    pub fn max_result(nums: Vec<i32>, k: i32) -> i32 {
        todo!(
            "monotonic queue of (index, score) with falling scores; drop indexes smaller than i - k"
        )
    }

    /// LeetCode 3500 — Minimum Cost to Divide Array Into Subarrays: convex hull trick, O(n).
    pub fn minimum_cost(nums: Vec<i32>, cost: Vec<i32>, k: i32) -> i64 {
        todo!(
            "dp = sum·paid + k·total + min over lines with slope -paid(before) and start dp(before) - k·paid(before)"
        )
    }

    /// LeetCode 1478 — Allocate Mailboxes: divide and conquer over the best split points.
    pub fn min_distance(mut houses: Vec<i32>, k: i32) -> i32 {
        todo!(
            "best[i] for g groups from best for g - 1 groups; the best split for the middle i limits the splits on both sides"
        )
    }

    /// LeetCode 1547 — Minimum Cost to Cut a Stick: interval DP with Knuth's limits, O(m²).
    pub fn min_cost(n: i32, cuts: Vec<i32>) -> i32 {
        todo!(
            "interval DP over the sorted cut positions; search k only between split[i][j - 1] and split[i + 1][j]"
        )
    }

    /// LeetCode 3337 — Total Characters in String After Transformations II: a 26 × 26 matrix to the power t.
    pub fn length_after_transformations(s: String, t: i32, nums: Vec<i32>) -> i32 {
        todo!(
            "matrix step[a][b] = how many letters b one letter a becomes; row sums of its t-th power"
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

        fn list(&mut self, max_len: usize, max: usize) -> Vec<i32> {
            (0..1 + self.below(max_len))
                .map(|_| 1 + self.below(max) as i32)
                .collect()
        }
    }

    #[test]
    fn jump_game_examples_and_brute_force() {
        assert_eq!(Solution::max_result(vec![1, -1, -2, 4, -7, 3], 2), 7);
        assert_eq!(Solution::max_result(vec![10, -5, -2, 4, 0, 3], 3), 17);
        let mut rng = Lcg(1);
        for _ in 0..300 {
            let nums: Vec<i32> = rng.list(12, 20).iter().map(|x| x - 12).collect();
            let k = 1 + rng.below(5);
            let mut slow = vec![nums[0]];
            for i in 1..nums.len() {
                let best = slow[i.saturating_sub(k)..i].iter().max().unwrap();
                slow.push(best + nums[i]);
            }
            assert_eq!(Solution::max_result(nums, k as i32), slow[slow.len() - 1]);
        }
    }

    #[test]
    fn li_chao_matches_trying_every_line() {
        let mut rng = Lcg(2);
        for _ in 0..100 {
            let (mut tree, mut lines) = (LiChao::new(50), Vec::new());
            assert_eq!(tree.best(3), None);
            for _ in 0..30 {
                let line = Line {
                    slope: rng.below(41) as i64 - 20,
                    start: rng.below(401) as i64 - 200,
                };
                tree.add(line);
                lines.push(line);
                let x = rng.below(50);
                assert_eq!(tree.best(x), lines.iter().map(|l| l.at(x as i64)).min());
            }
        }
    }

    #[test]
    fn divide_array_examples_and_brute_force() {
        assert_eq!(Solution::minimum_cost(vec![3, 1, 4], vec![4, 6, 6], 1), 110);
        let (nums, cost) = (
            vec![4, 8, 5, 1, 14, 2, 2, 12, 1],
            vec![7, 2, 8, 4, 2, 2, 1, 1, 2],
        );
        assert_eq!(Solution::minimum_cost(nums, cost, 7), 985);
        let mut rng = Lcg(3);
        for _ in 0..300 {
            let nums = rng.list(9, 12);
            let n = nums.len();
            let cost: Vec<i32> = (0..n).map(|_| 1 + rng.below(12) as i32).collect();
            let k = 1 + rng.below(10) as i32;
            let mut slow = i64::MAX;
            for borders in 0..1u32 << (n - 1) {
                let (mut total, mut number, mut sum, mut part) = (0, 1, 0, 0);
                for i in 0..n {
                    sum += i64::from(nums[i]);
                    part += i64::from(cost[i]);
                    if i == n - 1 || borders >> i & 1 == 1 {
                        total += (sum + i64::from(k) * number) * part;
                        (number, part) = (number + 1, 0);
                    }
                }
                slow = slow.min(total);
            }
            assert_eq!(Solution::minimum_cost(nums, cost, k), slow);
        }
    }

    #[test]
    fn mailboxes_examples_and_brute_force() {
        assert_eq!(Solution::min_distance(vec![1, 4, 8, 10, 20], 3), 5);
        assert_eq!(Solution::min_distance(vec![2, 3, 5, 12, 18], 2), 9);
        let mut rng = Lcg(4);
        for _ in 0..200 {
            let mut houses = rng.list(9, 40);
            houses.sort();
            houses.dedup();
            let n = houses.len();
            let k = 1 + rng.below(n);
            let slow = (1..1u32 << n) // mailboxes at houses are enough
                .filter(|boxes| boxes.count_ones() as usize == k)
                .map(|boxes| {
                    let near = |h: &i32| {
                        let open = (0..n).filter(|b| boxes >> b & 1 == 1);
                        open.map(|b| (houses[b] - h).abs()).min().unwrap()
                    };
                    houses.iter().map(near).sum::<i32>()
                })
                .min();
            assert_eq!(Some(Solution::min_distance(houses.clone(), k as i32)), slow);
        }
    }

    fn slow_cut(from: i32, to: i32, cuts: &[i32]) -> i32 {
        let inside = cuts.iter().filter(|&&c| from < c && c < to);
        inside
            .map(|&c| to - from + slow_cut(from, c, cuts) + slow_cut(c, to, cuts))
            .min()
            .unwrap_or(0)
    }

    #[test]
    fn stick_examples_and_brute_force() {
        assert_eq!(Solution::min_cost(7, vec![1, 3, 4, 5]), 16);
        assert_eq!(Solution::min_cost(9, vec![5, 6, 1, 4, 2]), 22);
        let mut rng = Lcg(5);
        for _ in 0..200 {
            let mut cuts = rng.list(7, 29);
            cuts.sort();
            cuts.dedup();
            assert_eq!(Solution::min_cost(30, cuts.clone()), slow_cut(0, 30, &cuts));
        }
    }

    #[test]
    fn transformations_examples_and_simulation() {
        let mut nums = vec![1; 25];
        nums.push(2);
        assert_eq!(
            Solution::length_after_transformations("abcyy".into(), 2, nums),
            7
        );
        assert_eq!(
            Solution::length_after_transformations("azbk".into(), 1, vec![2; 26]),
            8
        );
        let mut rng = Lcg(6);
        let nums: Vec<i32> = (0..26).map(|_| 1 + rng.below(4) as i32).collect();
        let mut text = vec![0usize, 3, 25];
        for t in 1..=6 {
            text = text
                .iter()
                .flat_map(|&a| (1..=nums[a] as usize).map(move |next| (a + next) % 26))
                .collect();
            let fast = Solution::length_after_transformations("adz".into(), t, nums.clone());
            assert_eq!(fast as usize, text.len());
        }
    }
}
