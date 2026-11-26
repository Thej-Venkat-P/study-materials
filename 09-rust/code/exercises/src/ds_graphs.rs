//! DS lesson 11 — Graphs, union-find and arenas (exercises).

// Hint: you will need `use std::cmp::Reverse;` and `use std::collections::{BinaryHeap, VecDeque};`.

/// The four straight neighbours of a grid cell as (row, column) steps.
pub const DIRS4: [(isize, isize); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];
/// All eight neighbours, diagonals included.
pub const DIRS8: [(isize, isize); 8] = [
    (0, 1),
    (1, 1),
    (1, 0),
    (1, -1),
    (0, -1),
    (-1, -1),
    (-1, 0),
    (-1, 1),
];

/// The in-bounds neighbours of `(r, c)` in a `rows x cols` grid. `checked_add_signed` returns
/// `None` instead of underflowing when `r` or `c` is 0 and the step is -1.
pub fn grid_neighbours(
    r: usize,
    c: usize,
    rows: usize,
    cols: usize,
    dirs: &[(isize, isize)],
) -> impl Iterator<Item = (usize, usize)> {
    dirs.iter().filter_map(move |&(dr, dc)| {
        let nr = r.checked_add_signed(dr)?;
        let nc = c.checked_add_signed(dc)?;
        (nr < rows && nc < cols).then_some((nr, nc))
    })
}

/// Kahn's algorithm: a topological order of `n` nodes for directed `edges` (from, to),
/// or `None` when there is a cycle.
pub fn topo_sort(n: usize, edges: &[(usize, usize)]) -> Option<Vec<usize>> {
    todo!("Kahn: indegree counts, queue of zero-indegree nodes")
}

/// Dijkstra from `src` on a weighted adjacency list; `None` marks unreachable nodes.
pub fn dijkstra(adj: &[Vec<(usize, i64)>], src: usize) -> Vec<Option<i64>> {
    todo!("BinaryHeap<Reverse<(dist, node)>>, skip stale entries")
}

/// Disjoint-set union with path compression and union by size.
pub struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
    components: usize,
}

impl UnionFind {
    pub fn new(n: usize) -> Self {
        todo!("parent[i] = i, size 1")
    }

    /// The representative of `x`'s set; every node on the way is re-pointed at it.
    pub fn find(&mut self, x: usize) -> usize {
        todo!("find the root, then re-point the path at it")
    }

    /// Merge the sets of `a` and `b`; `false` when they were already one set.
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        todo!("find both roots, attach the smaller under the bigger")
    }

    /// Number of separate sets.
    pub fn components(&self) -> usize {
        self.components
    }

    /// Size of the set that contains `x`.
    pub fn set_size(&mut self, x: usize) -> usize {
        todo!("size of the root")
    }
}

pub struct Solution;

impl Solution {
    /// LeetCode 200 — Number of Islands (iterative DFS on a grid).
    pub fn num_islands(grid: Vec<Vec<char>>) -> i32 {
        todo!("DFS with a stack; seen[][]; grid_neighbours(..., &DIRS4)")
    }

    /// LeetCode 1091 — Shortest Path in Binary Matrix (BFS, 8 directions).
    pub fn shortest_path_binary_matrix(grid: Vec<Vec<i32>>) -> i32 {
        todo!("BFS, dist counts cells, DIRS8")
    }

    /// LeetCode 207 — Course Schedule: can every course be taken (no prerequisite cycle)?
    pub fn can_finish(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> bool {
        todo!("edges needs -> course, then topo_sort")
    }

    /// LeetCode 743 — Network Delay Time: when does the signal from `k` reach everyone?
    pub fn network_delay_time(times: Vec<Vec<i32>>, n: i32, k: i32) -> i32 {
        todo!("build adj, dijkstra, max distance or -1")
    }

    /// LeetCode 684 — Redundant Connection: the last edge that closes a cycle.
    pub fn find_redundant_connection(edges: Vec<Vec<i32>>) -> Vec<i32> {
        todo!("the first edge whose union returns false")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(rows: &[&str]) -> Vec<Vec<char>> {
        rows.iter().map(|r| r.chars().collect()).collect()
    }

    #[test]
    fn grid_neighbours_cases() {
        let corner: Vec<_> = grid_neighbours(0, 0, 3, 3, &DIRS4).collect();
        assert_eq!(corner, vec![(0, 1), (1, 0)]);
        let middle = grid_neighbours(1, 1, 3, 3, &DIRS4).count();
        assert_eq!(middle, 4);
        assert_eq!(grid_neighbours(2, 2, 3, 3, &DIRS8).count(), 3);
    }

    #[test]
    fn num_islands_cases() {
        let a = grid(&["11110", "11010", "11000", "00000"]);
        assert_eq!(Solution::num_islands(a), 1);
        let b = grid(&["11000", "11000", "00100", "00011"]);
        assert_eq!(Solution::num_islands(b), 3);
        assert_eq!(Solution::num_islands(vec![]), 0);
        assert_eq!(Solution::num_islands(grid(&["0"])), 0);
    }

    #[test]
    fn shortest_path_binary_matrix_cases() {
        assert_eq!(
            Solution::shortest_path_binary_matrix(vec![vec![0, 1], vec![1, 0]]),
            2
        );
        assert_eq!(
            Solution::shortest_path_binary_matrix(vec![
                vec![0, 0, 0],
                vec![1, 1, 0],
                vec![1, 1, 0]
            ]),
            4
        );
        assert_eq!(
            Solution::shortest_path_binary_matrix(vec![
                vec![1, 0, 0],
                vec![1, 1, 0],
                vec![1, 1, 0]
            ]),
            -1
        );
        assert_eq!(Solution::shortest_path_binary_matrix(vec![vec![0]]), 1);
    }

    #[test]
    fn topo_sort_and_can_finish() {
        let order = topo_sort(4, &[(0, 1), (0, 2), (1, 3), (2, 3)]).unwrap();
        let pos = |x: usize| order.iter().position(|&y| y == x).unwrap();
        assert!(pos(0) < pos(1) && pos(0) < pos(2) && pos(1) < pos(3) && pos(2) < pos(3));
        assert_eq!(topo_sort(2, &[(0, 1), (1, 0)]), None);
        assert_eq!(topo_sort(3, &[]).map(|o| o.len()), Some(3));
        assert!(Solution::can_finish(2, vec![vec![1, 0]]));
        assert!(!Solution::can_finish(2, vec![vec![1, 0], vec![0, 1]]));
        assert!(Solution::can_finish(1, vec![]));
    }

    #[test]
    fn dijkstra_and_network_delay_time() {
        let adj = vec![
            vec![(1, 4), (2, 1)],
            vec![(3, 1)],
            vec![(1, 2), (3, 5)],
            vec![],
        ];
        assert_eq!(dijkstra(&adj, 0), vec![Some(0), Some(3), Some(1), Some(4)]);
        assert_eq!(dijkstra(&adj, 3), vec![None, None, None, Some(0)]);
        let times = vec![vec![2, 1, 1], vec![2, 3, 1], vec![3, 4, 1]];
        assert_eq!(Solution::network_delay_time(times.clone(), 4, 2), 2);
        assert_eq!(Solution::network_delay_time(vec![vec![1, 2, 1]], 2, 1), 1);
        assert_eq!(Solution::network_delay_time(vec![vec![1, 2, 1]], 2, 2), -1);
        assert_eq!(Solution::network_delay_time(times, 4, 1), -1);
    }

    #[test]
    fn union_find_cases() {
        let mut uf = UnionFind::new(6);
        assert_eq!(uf.components(), 6);
        assert!(uf.union(0, 1));
        assert!(uf.union(1, 2));
        assert!(!uf.union(0, 2));
        assert_eq!(uf.components(), 4);
        assert_eq!(uf.find(0), uf.find(2));
        assert_ne!(uf.find(0), uf.find(3));
        assert_eq!(uf.set_size(2), 3);
        assert_eq!(uf.set_size(5), 1);
        // a long chain stays usable: union by size keeps the trees shallow
        let mut big = UnionFind::new(100_000);
        for i in 1..100_000 {
            big.union(i - 1, i);
        }
        assert_eq!(big.components(), 1);
        assert_eq!(big.set_size(99_999), 100_000);
    }

    #[test]
    fn find_redundant_connection_cases() {
        let e = vec![vec![1, 2], vec![1, 3], vec![2, 3]];
        assert_eq!(Solution::find_redundant_connection(e), vec![2, 3]);
        let e = vec![vec![1, 2], vec![2, 3], vec![3, 4], vec![1, 4], vec![1, 5]];
        assert_eq!(Solution::find_redundant_connection(e), vec![1, 4]);
    }
}
