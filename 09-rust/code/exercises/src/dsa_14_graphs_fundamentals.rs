//! DSA lesson 14 — Graphs fundamentals (exercises).
//!
//! The lesson is `08-dsa/14_graphs_fundamentals.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! Run the tests with `cargo test -p exercises dsa_14` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

#[allow(unused_imports)] // used once you write the BFS solutions
use std::collections::VecDeque;

pub struct Solution;

/// The four grid directions as (row step, column step).
const DIRS: [(isize, isize); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

/// The in-bounds neighbours of `(r, c)` in a `rows × cols` grid.
///
/// `checked_add_signed` returns `None` instead of underflowing below 0; the `<` tests catch the
/// other two edges. (Given helper — the same in the exercises file.)
pub fn neighbours(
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
    /// LeetCode 1971 — Find if Path Exists in Graph: BFS on an adjacency list built from `edges`.
    pub fn valid_path(n: i32, edges: Vec<Vec<i32>>, source: i32, destination: i32) -> bool {
        todo!(
            "adj: Vec<Vec<usize>> with both directions; VecDeque BFS from source, mark visited when pushed"
        )
    }

    /// LeetCode 200 — Number of Islands: count the connected groups of `'1'` cells.
    pub fn num_islands(grid: Vec<Vec<char>>) -> i32 {
        todo!("for every unseen '1': islands += 1, then flood it with a Vec stack and neighbours()")
    }

    /// LeetCode 733 — Flood Fill: recolour the 4-connected region of `(sr, sc)`.
    pub fn flood_fill(image: Vec<Vec<i32>>, sr: i32, sc: i32, color: i32) -> Vec<Vec<i32>> {
        todo!(
            "old = image[sr][sc]; return early if old == color; stack-based fill, recolouring = visited"
        )
    }

    /// LeetCode 994 — Rotting Oranges: multi-source BFS, one layer per minute.
    pub fn oranges_rotting(grid: Vec<Vec<i32>>) -> i32 {
        todo!(
            "queue every 2, count the 1s; per minute pop queue.len() cells; -1 if fresh > 0 at the end"
        )
    }

    /// LeetCode 542 — 01 Matrix: distance from every cell to the nearest 0 (multi-source BFS).
    pub fn update_matrix(mat: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        todo!(
            "dist = -1 everywhere, 0 and queued for every 0 cell; BFS sets dist[n] = dist[cur] + 1"
        )
    }

    /// LeetCode 785 — Is Graph Bipartite?: 2-colour every component with BFS.
    pub fn is_bipartite(graph: Vec<Vec<i32>>) -> bool {
        todo!(
            "colour: Vec<i8> = -1; BFS from every uncoloured start; same colour on an edge → false"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chars(rows: &[&str]) -> Vec<Vec<char>> {
        rows.iter().map(|r| r.chars().collect()).collect()
    }

    #[test]
    fn neighbours_stay_in_bounds() {
        let mut corner: Vec<_> = neighbours(0, 0, 3, 4).collect();
        corner.sort();
        assert_eq!(corner, vec![(0, 1), (1, 0)]);
        assert_eq!(neighbours(1, 1, 3, 3).count(), 4);
        assert_eq!(neighbours(0, 0, 1, 1).count(), 0);
    }

    #[test]
    fn valid_path_cases() {
        let edges = vec![vec![0, 1], vec![1, 2], vec![2, 0]];
        assert!(Solution::valid_path(3, edges, 0, 2));
        let edges = vec![vec![0, 1], vec![0, 2], vec![3, 5], vec![5, 4], vec![4, 3]];
        assert!(!Solution::valid_path(6, edges, 0, 5));
        assert!(Solution::valid_path(1, vec![], 0, 0));
    }

    #[test]
    fn num_islands_cases() {
        let g = chars(&["11110", "11010", "11000", "00000"]);
        assert_eq!(Solution::num_islands(g), 1);
        let g = chars(&["11000", "11000", "00100", "00011"]);
        assert_eq!(Solution::num_islands(g), 3);
        assert_eq!(Solution::num_islands(chars(&["0"])), 0);
        assert_eq!(Solution::num_islands(chars(&["101", "010", "101"])), 5); // diagonals don't join
    }

    #[test]
    fn flood_fill_cases() {
        let img = vec![vec![1, 1, 1], vec![1, 1, 0], vec![1, 0, 1]];
        let want = vec![vec![2, 2, 2], vec![2, 2, 0], vec![2, 0, 1]];
        assert_eq!(Solution::flood_fill(img, 1, 1, 2), want);
        let img = vec![vec![0, 0, 0], vec![0, 0, 0]];
        assert_eq!(Solution::flood_fill(img.clone(), 0, 0, 0), img); // same colour: unchanged
    }

    #[test]
    fn oranges_rotting_cases() {
        let g = vec![vec![2, 1, 1], vec![1, 1, 0], vec![0, 1, 1]];
        assert_eq!(Solution::oranges_rotting(g), 4);
        let g = vec![vec![2, 1, 1], vec![0, 1, 1], vec![1, 0, 1]];
        assert_eq!(Solution::oranges_rotting(g), -1);
        assert_eq!(Solution::oranges_rotting(vec![vec![0, 2]]), 0);
        assert_eq!(Solution::oranges_rotting(vec![vec![0]]), 0);
    }

    #[test]
    fn update_matrix_cases() {
        let m = vec![vec![0, 0, 0], vec![0, 1, 0], vec![1, 1, 1]];
        let want = vec![vec![0, 0, 0], vec![0, 1, 0], vec![1, 2, 1]];
        assert_eq!(Solution::update_matrix(m), want);
        let m = vec![vec![1, 1, 1], vec![1, 1, 1], vec![1, 1, 0]];
        let want = vec![vec![4, 3, 2], vec![3, 2, 1], vec![2, 1, 0]];
        assert_eq!(Solution::update_matrix(m), want);
    }

    #[test]
    fn is_bipartite_cases() {
        let square = vec![vec![1, 3], vec![0, 2], vec![1, 3], vec![0, 2]];
        assert!(Solution::is_bipartite(square));
        let odd = vec![vec![1, 2, 3], vec![0, 2], vec![0, 1, 3], vec![0, 2]];
        assert!(!Solution::is_bipartite(odd));
        // two components; the second one is a triangle
        let split = vec![vec![1], vec![0], vec![3, 4], vec![2, 4], vec![2, 3]];
        assert!(!Solution::is_bipartite(split));
        assert!(Solution::is_bipartite(vec![vec![], vec![]]));
    }
}
