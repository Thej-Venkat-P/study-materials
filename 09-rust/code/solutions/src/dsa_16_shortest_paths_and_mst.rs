//! DSA lesson 16 — Shortest paths and minimum spanning trees (reference solutions).
//!
//! The lesson is `08-dsa/16_shortest_paths_and_mst.ipynb`; its "In Rust" section explains them.
//! Run the tests with `cargo test -p solutions dsa_16` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

use std::cmp::Reverse;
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
        let n = n as usize;
        let mut adj: Vec<Vec<(usize, u64)>> = vec![Vec::new(); n + 1]; // vertices are 1..=n
        for t in &times {
            adj[t[0] as usize].push((t[1] as usize, t[2] as u64));
        }
        let mut dist = vec![u64::MAX; n + 1];
        let mut heap = BinaryHeap::new(); // a max-heap: Reverse turns it into a min-heap
        dist[k as usize] = 0;
        heap.push(Reverse((0u64, k as usize)));
        while let Some(Reverse((d, u))) = heap.pop() {
            if d > dist[u] {
                continue; // stale entry: u was already settled with a smaller distance
            }
            for &(v, w) in &adj[u] {
                let nd = d + w;
                if nd < dist[v] {
                    dist[v] = nd;
                    heap.push(Reverse((nd, v)));
                }
            }
        }
        let worst = dist[1..].iter().copied().max().unwrap_or(0);
        if worst == u64::MAX { -1 } else { worst as i32 }
    }

    /// LeetCode 787 — Cheapest Flights Within K Stops: Bellman–Ford limited to `k + 1` edges.
    pub fn find_cheapest_price(n: i32, flights: Vec<Vec<i32>>, src: i32, dst: i32, k: i32) -> i32 {
        let mut dist = vec![i64::MAX; n as usize];
        dist[src as usize] = 0;
        for _ in 0..=k {
            let mut next = dist.clone(); // relax from last round's values only
            for f in &flights {
                let (u, v, w) = (f[0] as usize, f[1] as usize, f[2] as i64);
                if dist[u] != i64::MAX && dist[u] + w < next[v] {
                    next[v] = dist[u] + w;
                }
            }
            dist = next;
        }
        let d = dist[dst as usize];
        if d == i64::MAX { -1 } else { d as i32 }
    }

    /// LeetCode 2290 — Minimum Obstacle Removal to Reach Corner: 0-1 BFS with a deque.
    pub fn minimum_obstacles(grid: Vec<Vec<i32>>) -> i32 {
        let (rows, cols) = (grid.len(), grid[0].len());
        let mut dist = vec![vec![i32::MAX; cols]; rows];
        let mut deque = VecDeque::from([(0, 0)]);
        dist[0][0] = 0;
        while let Some((r, c)) = deque.pop_front() {
            for (nr, nc) in neighbours(r, c, rows, cols) {
                let w = grid[nr][nc]; // entering an obstacle costs 1, an empty cell 0
                if dist[r][c] + w < dist[nr][nc] {
                    dist[nr][nc] = dist[r][c] + w;
                    if w == 0 {
                        deque.push_front((nr, nc)); // same distance: front
                    } else {
                        deque.push_back((nr, nc)); // one more: back
                    }
                }
            }
        }
        dist[rows - 1][cols - 1]
    }

    /// LeetCode 1584 — Min Cost to Connect All Points: Prim's algorithm, O(V²) for a complete graph.
    pub fn min_cost_connect_points(points: Vec<Vec<i32>>) -> i32 {
        let n = points.len();
        let mut in_tree = vec![false; n];
        let mut best = vec![i32::MAX; n]; // cheapest edge from the tree to each vertex
        best[0] = 0;
        let mut total = 0;
        for _ in 0..n {
            let u = (0..n)
                .filter(|&i| !in_tree[i])
                .min_by_key(|&i| best[i])
                .unwrap();
            in_tree[u] = true;
            total += best[u];
            for v in 0..n {
                if !in_tree[v] {
                    let d =
                        (points[u][0] - points[v][0]).abs() + (points[u][1] - points[v][1]).abs();
                    best[v] = best[v].min(d);
                }
            }
        }
        total
    }

    /// LeetCode 778 — Swim in Rising Water: Dijkstra where a path costs its highest cell.
    pub fn swim_in_water(grid: Vec<Vec<i32>>) -> i32 {
        let n = grid.len();
        let mut best = vec![vec![i32::MAX; n]; n];
        let mut heap = BinaryHeap::from([Reverse((grid[0][0], 0usize, 0usize))]);
        best[0][0] = grid[0][0];
        while let Some(Reverse((t, r, c))) = heap.pop() {
            if (r, c) == (n - 1, n - 1) {
                return t; // popped = final, as in Dijkstra
            }
            if t > best[r][c] {
                continue;
            }
            for (nr, nc) in neighbours(r, c, n, n) {
                let nt = t.max(grid[nr][nc]);
                if nt < best[nr][nc] {
                    best[nr][nc] = nt;
                    heap.push(Reverse((nt, nr, nc)));
                }
            }
        }
        unreachable!("the grid is connected")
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
