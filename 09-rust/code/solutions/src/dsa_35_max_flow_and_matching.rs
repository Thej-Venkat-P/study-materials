//! DSA lesson 35 — Max flow and matching (reference solutions).
//!
//! The lesson is `08-dsa/35_max_flow_and_matching.ipynb`; its "In Rust" section explains them.
//! Run the tests with `cargo test -p solutions dsa_35` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

use std::collections::VecDeque;

pub struct Solution;

/// A network with capacities. Edges live in pairs: edge `e` and its backward edge `e ^ 1`.
pub struct FlowNetwork {
    near: Vec<Vec<usize>>, // numbers of the edges that leave each vertex
    to: Vec<usize>,
    room: Vec<u64>, // free capacity
}

impl FlowNetwork {
    pub fn new(n: usize) -> Self {
        FlowNetwork {
            near: vec![Vec::new(); n],
            to: Vec::new(),
            room: Vec::new(),
        }
    }

    /// Adds an edge a → b and returns its number.
    pub fn add(&mut self, a: usize, b: usize, capacity: u64) -> usize {
        let e = self.to.len();
        self.near[a].push(e);
        self.near[b].push(e + 1);
        self.to.extend([b, a]);
        self.room.extend([capacity, 0]); // the backward edge starts empty
        e
    }

    /// Flow on edge `e`: what was pushed is the room of the backward edge.
    pub fn flow(&self, e: usize) -> u64 {
        self.room[e ^ 1]
    }

    /// Distance from `s` in steps, over edges with free capacity.
    fn levels(&self, s: usize) -> Vec<Option<u32>> {
        let mut level = vec![None; self.near.len()];
        level[s] = Some(0);
        let mut queue = VecDeque::from([(s, 0)]);
        while let Some((v, depth)) = queue.pop_front() {
            for &e in &self.near[v] {
                let w = self.to[e];
                if self.room[e] > 0 && level[w].is_none() {
                    level[w] = Some(depth + 1);
                    queue.push_back((w, depth + 1));
                }
            }
        }
        level
    }

    /// Dinic's algorithm. `s` and `t` must be different.
    pub fn max_flow(&mut self, s: usize, t: usize) -> u64 {
        let mut total = 0;
        loop {
            let level = self.levels(s);
            if level[t].is_none() {
                return total;
            }
            let mut next = vec![0; self.near.len()]; // edges before next[v] are useless in this round
            loop {
                let pushed = self.push(s, t, u64::MAX, &level, &mut next);
                if pushed == 0 {
                    break;
                }
                total += pushed;
            }
        }
    }

    /// Sends up to `limit` from `v` to `t`, always one level down. The depth is at most the number of levels.
    fn push(
        &mut self,
        v: usize,
        t: usize,
        limit: u64,
        level: &[Option<u32>],
        next: &mut [usize],
    ) -> u64 {
        if v == t {
            return limit;
        }
        while let Some(&e) = self.near[v].get(next[v]) {
            let w = self.to[e];
            if self.room[e] > 0 && level[w] == level[v].map(|depth| depth + 1) {
                let pushed = self.push(w, t, limit.min(self.room[e]), level, next);
                if pushed > 0 {
                    self.room[e] -= pushed;
                    self.room[e ^ 1] += pushed;
                    return pushed;
                }
            }
            next[v] += 1; // full or a dead end: never look at this edge again in this round
        }
        0
    }

    /// After `max_flow`: true for every vertex on the source side of a minimum cut.
    pub fn source_side(&self, s: usize) -> Vec<bool> {
        self.levels(s).iter().map(Option::is_some).collect()
    }
}

/// Kuhn's algorithm. `near[a]` lists the right vertices that `a` may have.
/// Returns for every right vertex its partner on the left.
pub fn bipartite_matching(near: &[Vec<usize>], right: usize) -> Vec<Option<usize>> {
    fn place(
        a: usize,
        near: &[Vec<usize>],
        seen: &mut [bool],
        partner: &mut [Option<usize>],
    ) -> bool {
        for &b in &near[a] {
            if !seen[b] {
                seen[b] = true;
                if partner[b].is_none_or(|other| place(other, near, seen, partner)) {
                    partner[b] = Some(a);
                    return true;
                }
            }
        }
        false
    }
    let mut partner = vec![None; right];
    for a in 0..near.len() {
        place(a, near, &mut vec![false; right], &mut partner);
    }
    partner
}

/// Hungarian algorithm: gives every row its own column (rows <= columns) with the smallest total cost.
/// Returns the total and the column of each row. O(rows² · columns).
pub fn cheapest_assignment(cost: &[Vec<i64>]) -> (i64, Vec<usize>) {
    let (n, m) = (cost.len(), cost.first().map_or(0, Vec::len));
    let (mut u, mut v) = (vec![0; n], vec![0; m + 1]); // prices of rows and columns
    let mut row_of = vec![None; m + 1]; // column m is a helper: the new row waits there
    for i in 0..n {
        row_of[m] = Some(i);
        let (mut slack, mut came) = (vec![i64::MAX; m], vec![m; m]);
        let mut done = vec![false; m + 1];
        let mut j0 = m;
        while let Some(i0) = row_of[j0] {
            done[j0] = true;
            let (mut delta, mut j1) = (i64::MAX, m);
            for j in (0..m).filter(|&j| !done[j]) {
                let gap = cost[i0][j] - u[i0] - v[j];
                if gap < slack[j] {
                    (slack[j], came[j]) = (gap, j0);
                }
                if slack[j] < delta {
                    (delta, j1) = (slack[j], j);
                }
            }
            for j in 0..=m {
                if done[j] {
                    u[row_of[j].expect("visited columns are taken")] += delta;
                    v[j] -= delta;
                } else if j < m {
                    slack[j] -= delta;
                }
            }
            j0 = j1;
        }
        while j0 != m {
            row_of[j0] = row_of[came[j0]]; // everybody on the path moves one column
            j0 = came[j0];
        }
    }
    let mut column = vec![0; n];
    for (j, row) in row_of[..m].iter().enumerate() {
        if let Some(i) = row {
            column[*i] = j;
        }
    }
    let total = column.iter().enumerate().map(|(i, &j)| cost[i][j]).sum();
    (total, column)
}

impl Solution {
    /// LeetCode 1349 — Maximum Students Taking Exam: good seats minus a largest matching of conflicts.
    pub fn max_students(seats: Vec<Vec<char>>) -> i32 {
        let (rows, cols) = (seats.len(), seats[0].len());
        let good = |r: usize, c: usize| r < rows && c < cols && seats[r][c] == '.';
        let mut near = Vec::new(); // one list per good seat in an even column
        for r in 0..rows {
            for c in (0..cols).step_by(2).filter(|&c| good(r, c)) {
                let mut conflicts = Vec::new();
                for other_r in r.saturating_sub(1)..=r + 1 {
                    for other_c in [c.wrapping_sub(1), c + 1] {
                        if good(other_r, other_c) {
                            conflicts.push(other_r * cols + other_c);
                        }
                    }
                }
                near.push(conflicts);
            }
        }
        let seats_left = seats.iter().flatten().filter(|&&seat| seat == '.').count();
        let partner = bipartite_matching(&near, rows * cols);
        (seats_left - partner.iter().flatten().count()) as i32
    }

    /// LeetCode 1879 — Minimum XOR Sum of Two Arrays: an assignment problem.
    pub fn minimum_xor_sum(nums1: Vec<i32>, nums2: Vec<i32>) -> i32 {
        let row = |a: &i32| nums2.iter().map(|b| i64::from(a ^ b)).collect();
        let cost: Vec<Vec<i64>> = nums1.iter().map(row).collect();
        cheapest_assignment(&cost).0 as i32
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

    #[test]
    fn needs_the_backward_edge() {
        let mut net = FlowNetwork::new(4);
        for (a, b, c) in [(0, 1, 3), (0, 2, 2), (1, 2, 2), (1, 3, 2), (2, 3, 3)] {
            net.add(a, b, c);
        }
        assert_eq!(net.max_flow(0, 3), 5);
        assert_eq!(net.source_side(0), [true, false, false, false]);
    }

    #[test]
    fn max_flow_equals_the_smallest_cut() {
        let mut rng = Lcg(1);
        for _ in 0..400 {
            let n = 2 + rng.below(5);
            let edges: Vec<(usize, usize, u64)> = (0..rng.below(14))
                .map(|_| (rng.below(n), rng.below(n), rng.below(8) as u64))
                .collect();
            let mut net = FlowNetwork::new(n);
            let numbers: Vec<usize> = edges.iter().map(|&(a, b, c)| net.add(a, b, c)).collect();
            let value = net.max_flow(0, n - 1);
            let cut = |side: usize| -> u64 {
                let leaves =
                    |&&(a, b, _): &&(usize, usize, u64)| side >> a & 1 == 1 && side >> b & 1 == 0;
                edges.iter().filter(leaves).map(|e| e.2).sum()
            };
            let all = 0..1usize << n;
            let smallest = all
                .filter(|s| s & 1 == 1 && s >> (n - 1) & 1 == 0)
                .map(cut)
                .min();
            assert_eq!(Some(value), smallest);
            let side = net.source_side(0);
            assert_eq!(
                cut((0..n).filter(|&v| side[v]).map(|v| 1 << v).sum()),
                value
            );
            let mut balance = vec![0i64; n]; // out minus in
            for (&(a, b, c), &e) in edges.iter().zip(&numbers) {
                assert!(net.flow(e) <= c);
                balance[a] += net.flow(e) as i64;
                balance[b] -= net.flow(e) as i64;
            }
            assert!(balance[1..n - 1].iter().all(|&b| b == 0));
            assert_eq!(balance[0], value as i64);
        }
    }

    #[test]
    fn matching_agrees_with_max_flow() {
        let mut rng = Lcg(2);
        for _ in 0..300 {
            let (left, right) = (1 + rng.below(7), 1 + rng.below(7));
            let near: Vec<Vec<usize>> = (0..left)
                .map(|_| (0..right).filter(|_| rng.below(3) == 0).collect())
                .collect();
            let partner = bipartite_matching(&near, right);
            let mut net = FlowNetwork::new(left + right + 2);
            for (a, list) in near.iter().enumerate() {
                net.add(left + right, a, 1);
                for &b in list {
                    net.add(a, left + b, 1);
                }
            }
            for b in 0..right {
                net.add(left + b, left + right + 1, 1);
            }
            let size = partner.iter().flatten().count() as u64;
            assert_eq!(size, net.max_flow(left + right, left + right + 1));
            let mut used: Vec<usize> = partner.iter().flatten().copied().collect();
            used.sort();
            assert!(used.windows(2).all(|w| w[0] != w[1]));
            assert!(
                partner
                    .iter()
                    .enumerate()
                    .all(|(b, a)| a.is_none_or(|a| near[a].contains(&b)))
            );
        }
    }

    /// Cheapest assignment by trying every free column for row `i`.
    fn slow(cost: &[Vec<i64>], i: usize, used: &mut Vec<bool>) -> i64 {
        if i == cost.len() {
            return 0;
        }
        let mut best = i64::MAX;
        for j in 0..used.len() {
            if !used[j] {
                used[j] = true;
                best = best.min(cost[i][j] + slow(cost, i + 1, used));
                used[j] = false;
            }
        }
        best
    }

    #[test]
    fn assignment_matches_trying_everything() {
        let mut rng = Lcg(3);
        for _ in 0..200 {
            let n = 1 + rng.below(5);
            let m = n + rng.below(3);
            let cost: Vec<Vec<i64>> = (0..n)
                .map(|_| (0..m).map(|_| rng.below(30) as i64 - 10).collect())
                .collect();
            let (total, column) = cheapest_assignment(&cost);
            assert_eq!(total, slow(&cost, 0, &mut vec![false; m]));
            let mut different = column.clone();
            different.sort();
            different.dedup();
            assert_eq!(different.len(), n);
        }
    }

    #[test]
    fn max_students_examples() {
        let room = |rows: &[&str]| {
            rows.iter()
                .map(|r| r.chars().collect())
                .collect::<Vec<Vec<char>>>()
        };
        assert_eq!(
            Solution::max_students(room(&["#.##.#", ".####.", "#.##.#"])),
            4
        );
        assert_eq!(
            Solution::max_students(room(&[".#", "##", "#.", "##", ".#"])),
            3
        );
        assert_eq!(
            Solution::max_students(room(&["#...#", ".#.#.", "..#..", ".#.#.", "#...#"])),
            10
        );
    }

    #[test]
    fn minimum_xor_sum_examples() {
        assert_eq!(Solution::minimum_xor_sum(vec![1, 2], vec![2, 3]), 2);
        assert_eq!(Solution::minimum_xor_sum(vec![1, 0, 3], vec![5, 3, 4]), 8);
    }
}
