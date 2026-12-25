//! DSA lesson 15 — Topological sort and union–find (exercises).
//!
//! The lesson is `08-dsa/15_topological_sort_and_union_find.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! Run the tests with `cargo test -p exercises dsa_15` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

#[allow(unused_imports)] // used once you write Kahn's algorithm
use std::collections::VecDeque;

pub struct Solution;

/// Disjoint-set union (union–find) with path compression and union by size.
pub struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
    components: usize,
}

impl UnionFind {
    /// `n` singletons: every element is its own root.
    pub fn new(n: usize) -> Self {
        todo!("parent = (0..n).collect(), size = vec![1; n], components = n")
    }

    /// The root of `x`'s set; every node on the way is re-pointed straight at the root.
    pub fn find(&mut self, x: usize) -> usize {
        todo!(
            "walk up to the root, then a second loop re-points every node on the path at the root"
        )
    }

    /// Merges the sets of `a` and `b`; `false` if they were already in the same set.
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        todo!(
            "find both roots; equal → false; hang the smaller-size root under the bigger; components -= 1"
        )
    }

    /// The number of disjoint sets.
    pub fn components(&self) -> usize {
        todo!("return the counter")
    }
}

/// Three-colour DFS: 0 = white (unvisited), 1 = grey (on the current path), 2 = black (finished).
fn has_cycle(u: usize, adj: &[Vec<usize>], state: &mut [u8]) -> bool {
    todo!(
        "state[u] = 1 (grey); an edge to a grey vertex → true; recurse into white ones; state[u] = 2"
    )
}

impl Solution {
    /// LeetCode 207 — Course Schedule: can every course be finished? (no directed cycle)
    pub fn can_finish(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> bool {
        todo!("adj[b].push(a) for [a, b]; run has_cycle from every white vertex")
    }

    /// LeetCode 210 — Course Schedule II: a valid order (Kahn's algorithm), or `[]` if impossible.
    pub fn find_order(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> Vec<i32> {
        todo!(
            "Kahn: in-degrees, VecDeque of the zeros, decrement neighbours; [] if order.len() < n"
        )
    }

    /// LeetCode 684 — Redundant Connection: the last edge (1-based vertices) that closes a cycle.
    pub fn find_redundant_connection(edges: Vec<Vec<i32>>) -> Vec<i32> {
        todo!("UnionFind::new(edges.len() + 1); return the first edge whose union fails")
    }

    /// LeetCode 310 — Minimum Height Trees: peel leaves layer by layer; the last 1–2 are centres.
    pub fn find_min_height_trees(n: i32, edges: Vec<Vec<i32>>) -> Vec<i32> {
        todo!("n <= 2 → all; else peel degree-1 leaves layer by layer until <= 2 vertices remain")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(mut v: Vec<i32>) -> Vec<i32> {
        v.sort();
        v
    }

    /// True if `order` lists every course once and respects every prerequisite.
    fn respects(order: &[i32], n: usize, prerequisites: &[Vec<i32>]) -> bool {
        let mut pos = vec![usize::MAX; n];
        for (i, &c) in order.iter().enumerate() {
            pos[c as usize] = i;
        }
        order.len() == n
            && prerequisites
                .iter()
                .all(|p| pos[p[1] as usize] < pos[p[0] as usize])
    }

    #[test]
    fn union_find_basics() {
        let mut uf = UnionFind::new(5);
        assert!(uf.union(0, 1));
        assert!(uf.union(3, 4));
        assert!(!uf.union(1, 0));
        assert_eq!(uf.components(), 3);
        assert_eq!(uf.find(0), uf.find(1));
        assert_ne!(uf.find(0), uf.find(3));
        assert!(uf.union(1, 4));
        assert_eq!(uf.find(0), uf.find(3));
        assert_eq!(uf.components(), 2);
    }

    #[test]
    fn can_finish_cases() {
        assert!(Solution::can_finish(2, vec![vec![1, 0]]));
        assert!(!Solution::can_finish(2, vec![vec![1, 0], vec![0, 1]]));
        // a diamond is not a cycle: a plain visited set would wrongly report one
        let diamond = vec![vec![1, 0], vec![2, 0], vec![3, 1], vec![3, 2]];
        assert!(Solution::can_finish(4, diamond));
        assert!(!Solution::can_finish(
            3,
            vec![vec![1, 0], vec![2, 1], vec![0, 2]]
        ));
        assert!(Solution::can_finish(1, vec![]));
    }

    #[test]
    fn find_order_cases() {
        let pre = vec![vec![1, 0], vec![2, 0], vec![3, 1], vec![3, 2]];
        let order = Solution::find_order(4, pre.clone());
        assert!(respects(&order, 4, &pre));
        assert_eq!(Solution::find_order(2, vec![vec![1, 0]]), vec![0, 1]);
        assert_eq!(
            Solution::find_order(2, vec![vec![1, 0], vec![0, 1]]),
            Vec::<i32>::new()
        );
        assert_eq!(Solution::find_order(1, vec![]), vec![0]);
    }

    #[test]
    fn redundant_connection_cases() {
        let edges = vec![vec![1, 2], vec![1, 3], vec![2, 3]];
        assert_eq!(Solution::find_redundant_connection(edges), vec![2, 3]);
        let edges = vec![vec![1, 2], vec![2, 3], vec![3, 4], vec![1, 4], vec![1, 5]];
        assert_eq!(Solution::find_redundant_connection(edges), vec![1, 4]);
    }

    #[test]
    fn min_height_trees_cases() {
        let star = vec![vec![1, 0], vec![1, 2], vec![1, 3]];
        assert_eq!(sorted(Solution::find_min_height_trees(4, star)), vec![1]);
        let edges = vec![vec![3, 0], vec![3, 1], vec![3, 2], vec![3, 4], vec![5, 4]];
        assert_eq!(
            sorted(Solution::find_min_height_trees(6, edges)),
            vec![3, 4]
        );
        assert_eq!(Solution::find_min_height_trees(1, vec![]), vec![0]);
        assert_eq!(
            sorted(Solution::find_min_height_trees(2, vec![vec![0, 1]])),
            vec![0, 1]
        );
    }
}
