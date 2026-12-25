//! DSA lesson 14 — Graphs fundamentals (reference solutions).
//!
//! The lesson is `08-dsa/14_graphs_fundamentals.ipynb`; its "In Rust" section explains them.
//! Run the tests with `cargo test -p solutions dsa_14` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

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
        let n = n as usize;
        let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
        for e in &edges {
            let (u, v) = (e[0] as usize, e[1] as usize);
            adj[u].push(v); // undirected: store both directions
            adj[v].push(u);
        }
        let mut visited = vec![false; n];
        let mut queue = VecDeque::from([source as usize]);
        visited[source as usize] = true; // mark when enqueued, not when dequeued
        while let Some(u) = queue.pop_front() {
            if u == destination as usize {
                return true;
            }
            for &v in &adj[u] {
                if !visited[v] {
                    visited[v] = true;
                    queue.push_back(v);
                }
            }
        }
        false
    }

    /// LeetCode 200 — Number of Islands: count the connected groups of `'1'` cells.
    pub fn num_islands(grid: Vec<Vec<char>>) -> i32 {
        let (rows, cols) = (grid.len(), grid.first().map_or(0, Vec::len));
        let mut seen = vec![vec![false; cols]; rows];
        let mut islands = 0;
        for r in 0..rows {
            for c in 0..cols {
                if grid[r][c] != '1' || seen[r][c] {
                    continue;
                }
                islands += 1; // a new island: flood it with an explicit stack (no recursion limit)
                seen[r][c] = true;
                let mut stack = vec![(r, c)];
                while let Some((cr, cc)) = stack.pop() {
                    for (nr, nc) in neighbours(cr, cc, rows, cols) {
                        if grid[nr][nc] == '1' && !seen[nr][nc] {
                            seen[nr][nc] = true;
                            stack.push((nr, nc));
                        }
                    }
                }
            }
        }
        islands
    }

    /// LeetCode 733 — Flood Fill: recolour the 4-connected region of `(sr, sc)`.
    pub fn flood_fill(mut image: Vec<Vec<i32>>, sr: i32, sc: i32, color: i32) -> Vec<Vec<i32>> {
        let (sr, sc) = (sr as usize, sc as usize);
        let old = image[sr][sc];
        if old == color {
            return image; // nothing to do — and without this check the fill never ends
        }
        let (rows, cols) = (image.len(), image[0].len());
        image[sr][sc] = color;
        let mut stack = vec![(sr, sc)];
        while let Some((r, c)) = stack.pop() {
            for (nr, nc) in neighbours(r, c, rows, cols) {
                if image[nr][nc] == old {
                    image[nr][nc] = color; // recolouring doubles as the visited mark
                    stack.push((nr, nc));
                }
            }
        }
        image
    }

    /// LeetCode 994 — Rotting Oranges: multi-source BFS, one layer per minute.
    pub fn oranges_rotting(mut grid: Vec<Vec<i32>>) -> i32 {
        let (rows, cols) = (grid.len(), grid[0].len());
        let mut queue = VecDeque::new();
        let mut fresh = 0;
        for (r, row) in grid.iter().enumerate() {
            for (c, &cell) in row.iter().enumerate() {
                match cell {
                    2 => queue.push_back((r, c)), // every rotten orange is a source
                    1 => fresh += 1,
                    _ => {}
                }
            }
        }
        let mut minutes = 0;
        while !queue.is_empty() && fresh > 0 {
            for _ in 0..queue.len() {
                let (r, c) = queue.pop_front().unwrap();
                for (nr, nc) in neighbours(r, c, rows, cols) {
                    if grid[nr][nc] == 1 {
                        grid[nr][nc] = 2;
                        fresh -= 1;
                        queue.push_back((nr, nc));
                    }
                }
            }
            minutes += 1;
        }
        if fresh == 0 { minutes } else { -1 }
    }

    /// LeetCode 542 — 01 Matrix: distance from every cell to the nearest 0 (multi-source BFS).
    pub fn update_matrix(mat: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let (rows, cols) = (mat.len(), mat[0].len());
        let mut dist = vec![vec![-1; cols]; rows]; // -1 = not reached yet
        let mut queue = VecDeque::new();
        for r in 0..rows {
            for c in 0..cols {
                if mat[r][c] == 0 {
                    dist[r][c] = 0;
                    queue.push_back((r, c));
                }
            }
        }
        while let Some((r, c)) = queue.pop_front() {
            for (nr, nc) in neighbours(r, c, rows, cols) {
                if dist[nr][nc] == -1 {
                    dist[nr][nc] = dist[r][c] + 1;
                    queue.push_back((nr, nc));
                }
            }
        }
        dist
    }

    /// LeetCode 785 — Is Graph Bipartite?: 2-colour every component with BFS.
    pub fn is_bipartite(graph: Vec<Vec<i32>>) -> bool {
        let n = graph.len();
        let mut colour: Vec<i8> = vec![-1; n]; // -1 = uncoloured, else 0 or 1
        for start in 0..n {
            if colour[start] != -1 {
                continue; // already coloured as part of an earlier component
            }
            colour[start] = 0;
            let mut queue = VecDeque::from([start]);
            while let Some(u) = queue.pop_front() {
                for &v in &graph[u] {
                    let v = v as usize;
                    if colour[v] == -1 {
                        colour[v] = 1 - colour[u];
                        queue.push_back(v);
                    } else if colour[v] == colour[u] {
                        return false; // an edge inside one colour class: odd cycle
                    }
                }
            }
        }
        true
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
