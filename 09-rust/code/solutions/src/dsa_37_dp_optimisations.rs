//! DSA lesson 37 — DP optimisations (reference solutions).
//!
//! The lesson is `08-dsa/37_dp_optimisations.ipynb`; its "In Rust" section explains them.
//! Run the tests with `cargo test -p solutions dsa_37` (from `09-rust/code`).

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
        if let Some(&last) = self.lines.back()
            && last.slope == new.slope
        {
            if last.start <= new.start {
                return; // parallel and not lower
            }
            self.lines.pop_back();
        }
        while let [.., a, b] = *self.lines.make_contiguous() {
            // b is useless if the new line meets a before b does; i128 avoids an overflow
            let new_meets = i128::from(new.start - a.start) * i128::from(a.slope - b.slope);
            let b_meets = i128::from(b.start - a.start) * i128::from(a.slope - new.slope);
            if new_meets > b_meets {
                break;
            }
            self.lines.pop_back();
        }
        self.lines.push_back(new);
    }

    /// Smallest value at `x`; `None` without lines.
    pub fn best(&mut self, x: i64) -> Option<i64> {
        while self.lines.len() > 1 && self.lines[1].at(x) <= self.lines[0].at(x) {
            self.lines.pop_front(); // it can't win again for larger x
        }
        self.lines.front().map(|line| line.at(x))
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
        let (mut node, mut lo, mut hi) = (1, 0, self.size - 1);
        loop {
            let Some(old) = &mut self.best[node] else {
                self.best[node] = Some(new);
                return;
            };
            let mid = (lo + hi) / 2;
            if new.at(mid as i64) < old.at(mid as i64) {
                std::mem::swap(old, &mut new); // the winner in the middle stays here
            }
            if lo == hi {
                return;
            }
            // the loser can still win on one side: the side where its slope helps
            if new.slope > old.slope {
                (node, hi) = (2 * node, mid);
            } else {
                (node, lo) = (2 * node + 1, mid + 1);
            }
        }
    }

    pub fn best(&self, x: usize) -> Option<i64> {
        let mut node = self.size + x; // the leaf of x; its ancestors hold all candidates
        let mut smallest = None;
        while node > 0 {
            if let Some(line) = self.best[node] {
                let value = line.at(x as i64);
                smallest = Some(smallest.map_or(value, |s: i64| s.min(value)));
            }
            node /= 2;
        }
        smallest
    }
}

type Matrix = Vec<Vec<u64>>;

/// Matrix product modulo 10⁹ + 7.
fn multiply(a: &Matrix, b: &Matrix) -> Matrix {
    let mut product = vec![vec![0; b[0].len()]; a.len()];
    for (row, out) in a.iter().zip(&mut product) {
        for (&x, other) in row.iter().zip(b) {
            if x > 0 {
                for (cell, &y) in out.iter_mut().zip(other) {
                    *cell = (*cell + x * y) % MOD;
                }
            }
        }
    }
    product
}

/// `a` to the power `n` by repeated squaring.
pub fn matrix_power(mut a: Matrix, mut n: u64) -> Matrix {
    let size = a.len();
    let mut result: Matrix = (0..size)
        .map(|i| (0..size).map(|j| u64::from(i == j)).collect())
        .collect();
    while n > 0 {
        if n & 1 == 1 {
            result = multiply(&result, &a);
        }
        a = multiply(&a, &a);
        n >>= 1;
    }
    result
}

impl Solution {
    /// LeetCode 1696 — Jump Game VI: the best of the last k results, kept in a monotonic queue.
    pub fn max_result(nums: Vec<i32>, k: i32) -> i32 {
        let mut queue = VecDeque::from([(0, nums[0])]); // (index, best score), scores falling
        let mut score = nums[0];
        for (i, &x) in nums.iter().enumerate().skip(1) {
            while queue.front().is_some_and(|&(j, _)| j + (k as usize) < i) {
                queue.pop_front(); // too far away
            }
            score = queue[0].1 + x;
            while queue.back().is_some_and(|&(_, older)| older <= score) {
                queue.pop_back(); // older and not better: never needed again
            }
            queue.push_back((i, score));
        }
        score
    }

    /// LeetCode 3500 — Minimum Cost to Divide Array Into Subarrays: convex hull trick, O(n).
    pub fn minimum_cost(nums: Vec<i32>, cost: Vec<i32>, k: i32) -> i64 {
        let k = i64::from(k);
        let total: i64 = cost.iter().map(|&c| i64::from(c)).sum();
        let mut hull = Hull::default();
        let (mut sum, mut paid, mut best) = (0, 0, 0); // prefix sums of nums and cost; dp value
        for (&x, &c) in nums.iter().zip(&cost) {
            hull.add(Line {
                slope: -paid,
                start: best - k * paid,
            });
            sum += i64::from(x);
            paid += i64::from(c);
            best = sum * paid + k * total + hull.best(sum).expect("one line at least");
        }
        best
    }

    /// LeetCode 1478 — Allocate Mailboxes: divide and conquer over the best split points.
    pub fn min_distance(mut houses: Vec<i32>, k: i32) -> i32 {
        houses.sort_unstable();
        let n = houses.len();
        let mut prefix = vec![0];
        for &h in &houses {
            prefix.push(prefix[prefix.len() - 1] + h);
        }
        // one mailbox at the median house of houses[j..i]
        let cost = |j: usize, i: usize| {
            let mid = (j + i) / 2;
            let left = houses[mid] * (mid - j) as i32 - (prefix[mid] - prefix[j]);
            left + (prefix[i] - prefix[mid]) - houses[mid] * (i - mid) as i32
        };
        let mut best: Vec<i32> = (0..=n).map(|i| cost(0, i)).collect(); // one group
        for groups in 2..=k as usize {
            let mut next = vec![0; n + 1];
            let mut todo = vec![(groups, n, groups - 1, n - 1)]; // rows lo..=hi, splits from..=to
            while let Some((lo, hi, from, to)) = todo.pop() {
                let mid = (lo + hi) / 2;
                let (value, split) = (from..=to.min(mid - 1))
                    .map(|j| (best[j] + cost(j, mid), j))
                    .min()
                    .expect("there is always a split");
                next[mid] = value;
                if lo < mid {
                    todo.push((lo, mid - 1, from, split));
                }
                if mid < hi {
                    todo.push((mid + 1, hi, split, to));
                }
            }
            best = next;
        }
        best[n]
    }

    /// LeetCode 1547 — Minimum Cost to Cut a Stick: interval DP with Knuth's limits, O(m²).
    pub fn min_cost(n: i32, cuts: Vec<i32>) -> i32 {
        let mut at = cuts;
        at.extend([0, n]);
        at.sort_unstable();
        let m = at.len();
        let mut best = vec![vec![0; m]; m];
        let mut split = vec![vec![0; m]; m];
        for (i, row) in split.iter_mut().enumerate().take(m - 1) {
            row[i + 1] = i; // one piece: nothing to cut
        }
        for length in 2..m {
            for i in 0..m - length {
                let j = i + length;
                let range = split[i][j - 1].max(i + 1)..=split[i + 1][j].min(j - 1);
                let (value, k) = range
                    .map(|k| (best[i][k] + best[k][j], k))
                    .min()
                    .expect("the limits never cross");
                best[i][j] = value + at[j] - at[i];
                split[i][j] = k;
            }
        }
        best[0][m - 1]
    }

    /// LeetCode 3337 — Total Characters in String After Transformations II: a 26 × 26 matrix to the power t.
    pub fn length_after_transformations(s: String, t: i32, nums: Vec<i32>) -> i32 {
        let mut step = vec![vec![0; 26]; 26]; // step[a][b] = how many b one letter a becomes
        for (a, &count) in nums.iter().enumerate() {
            for next in 1..=count as usize {
                step[a][(a + next) % 26] += 1;
            }
        }
        let power = matrix_power(step, t as u64);
        let length = |letter: u8| power[usize::from(letter - b'a')].iter().sum::<u64>() % MOD;
        (s.bytes().map(length).sum::<u64>() % MOD) as i32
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
