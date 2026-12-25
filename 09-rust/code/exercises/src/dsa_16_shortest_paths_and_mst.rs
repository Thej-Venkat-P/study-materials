//! DSA lesson 16 — Shortest paths and minimum spanning trees (exercises).
//!
//! The lesson is `08-dsa/16_shortest_paths_and_mst.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! Run the tests with `cargo test -p exercises dsa_16` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

#[allow(unused_imports)] // used once you write the heap solutions
use std::cmp::Reverse;
#[allow(unused_imports)] // used once you write the heap and 0-1 BFS solutions
use std::collections::{BinaryHeap, VecDeque};

pub struct Solution;

/// The four grid directions as (row step, column step).
const DIRS: [(isize, isize); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

/// The in-bounds neighbours of `(r, c)` in a `rows × cols` grid (no `usize` underflow).
fn neighbours(
    r: usize,
    c: usize,
    rows: usize,
    cols: usize,
) -> impl Iterator<Item = (usize, usize)> {
    DIRS.iter().filter_map(move |&(dr, dc)| {
        let nr = r.checked_add_signed(dr)?;
        let nc = c.checked_add_signed(dc)?;
        (nr < rows && nc < cols).then_some((nr, nc))
    })
}

impl Solution {
    /// LeetCode 743 — Network Delay Time: Dijkstra from `k`; the answer is the largest distance.
    pub fn network_delay_time(times: Vec<Vec<i32>>, n: i32, k: i32) -> i32 {
        todo!(
            "adj[u] = (v, w); BinaryHeap of Reverse((dist, vertex)); skip entries with d > dist[u]; answer = max distance or -1"
        )
    }

    /// LeetCode 787 — Cheapest Flights Within K Stops: Bellman–Ford limited to `k + 1` edges.
    pub fn find_cheapest_price(n: i32, flights: Vec<Vec<i32>>, src: i32, dst: i32, k: i32) -> i32 {
        todo!(
            "k + 1 rounds; clone dist into next and relax every flight from the OLD dist; i64::MAX = unreachable"
        )
    }

    /// LeetCode 2290 — Minimum Obstacle Removal to Reach Corner: 0-1 BFS with a deque.
    pub fn minimum_obstacles(grid: Vec<Vec<i32>>) -> i32 {
        todo!(
            "0-1 BFS: VecDeque; entering a 0 → push_front, entering a 1 → push_back; relax with dist"
        )
    }

    /// LeetCode 1584 — Min Cost to Connect All Points: Prim's algorithm, O(V²) for a complete graph.
    pub fn min_cost_connect_points(points: Vec<Vec<i32>>) -> i32 {
        todo!(
            "Prim: best[v] = cheapest edge into the tree; n times take the smallest best outside the tree"
        )
    }

    /// LeetCode 778 — Swim in Rising Water: Dijkstra where a path costs its highest cell.
    pub fn swim_in_water(grid: Vec<Vec<i32>>) -> i32 {
        todo!(
            "Dijkstra with max instead of +: Reverse((highest cell so far, r, c)); return when the corner is popped"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn network_delay_time_cases() {
        let times = vec![vec![2, 1, 1], vec![2, 3, 1], vec![3, 4, 1]];
        assert_eq!(Solution::network_delay_time(times, 4, 2), 2);
        assert_eq!(Solution::network_delay_time(vec![vec![1, 2, 1]], 2, 1), 1);
        assert_eq!(Solution::network_delay_time(vec![vec![1, 2, 1]], 2, 2), -1);
        // the direct edge is slower than the detour
        let times = vec![vec![1, 2, 10], vec![1, 3, 1], vec![3, 2, 2]];
        assert_eq!(Solution::network_delay_time(times, 3, 1), 3);
    }

    #[test]
    fn cheapest_price_cases() {
        let flights = vec![
            vec![0, 1, 100],
            vec![1, 2, 100],
            vec![2, 0, 100],
            vec![1, 3, 600],
            vec![2, 3, 200],
        ];
        assert_eq!(Solution::find_cheapest_price(4, flights, 0, 3, 1), 700);
        let flights = vec![vec![0, 1, 100], vec![1, 2, 100], vec![0, 2, 500]];
        assert_eq!(
            Solution::find_cheapest_price(3, flights.clone(), 0, 2, 1),
            200
        );
        assert_eq!(Solution::find_cheapest_price(3, flights, 0, 2, 0), 500);
        assert_eq!(Solution::find_cheapest_price(2, vec![], 0, 1, 1), -1);
    }

    #[test]
    fn minimum_obstacles_cases() {
        let g = vec![vec![0, 1, 1], vec![1, 1, 0], vec![1, 1, 0]];
        assert_eq!(Solution::minimum_obstacles(g), 2);
        let g = vec![
            vec![0, 1, 0, 0, 0],
            vec![0, 1, 0, 1, 0],
            vec![0, 0, 0, 1, 0],
        ];
        assert_eq!(Solution::minimum_obstacles(g), 0);
        assert_eq!(Solution::minimum_obstacles(vec![vec![0]]), 0);
    }

    #[test]
    fn min_cost_connect_points_cases() {
        let pts = vec![vec![0, 0], vec![2, 2], vec![3, 10], vec![5, 2], vec![7, 0]];
        assert_eq!(Solution::min_cost_connect_points(pts), 20);
        let pts = vec![vec![3, 12], vec![-2, 5], vec![-4, 1]];
        assert_eq!(Solution::min_cost_connect_points(pts), 18);
        assert_eq!(Solution::min_cost_connect_points(vec![vec![0, 0]]), 0);
    }

    #[test]
    fn swim_in_water_cases() {
        assert_eq!(Solution::swim_in_water(vec![vec![0, 2], vec![1, 3]]), 3);
        let g = vec![
            vec![0, 1, 2, 3, 4],
            vec![24, 23, 22, 21, 5],
            vec![12, 13, 14, 15, 16],
            vec![11, 17, 18, 19, 20],
            vec![10, 9, 8, 7, 6],
        ];
        assert_eq!(Solution::swim_in_water(g), 16);
        assert_eq!(Solution::swim_in_water(vec![vec![0]]), 0);
    }
}
