//! DSA lesson 15 — Topological sort and union–find (reference solutions).
//!
//! The lesson is `08-dsa/15_topological_sort_and_union_find.ipynb`; its "In Rust" section explains them.
//! Run the tests with `cargo test -p solutions dsa_15` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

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
        UnionFind {
            parent: (0..n).collect(),
            size: vec![1; n],
            components: n,
        }
    }

    /// The root of `x`'s set; every node on the way is re-pointed straight at the root.
    pub fn find(&mut self, x: usize) -> usize {
        let mut root = x;
        while self.parent[root] != root {
            root = self.parent[root];
        }
        let mut cur = x;
        while self.parent[cur] != root {
            let next = self.parent[cur];
            self.parent[cur] = root; // path compression, iteratively: no recursion depth
            cur = next;
        }
        root
    }

    /// Merges the sets of `a` and `b`; `false` if they were already in the same set.
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let (mut ra, mut rb) = (self.find(a), self.find(b));
        if ra == rb {
            return false;
        }
        if self.size[ra] < self.size[rb] {
            std::mem::swap(&mut ra, &mut rb); // union by size: the smaller tree goes under
        }
        self.parent[rb] = ra;
        self.size[ra] += self.size[rb];
        self.components -= 1;
        true
    }

    /// The number of disjoint sets.
    pub fn components(&self) -> usize {
        self.components
    }
}

/// Three-colour DFS: 0 = white (unvisited), 1 = grey (on the current path), 2 = black (finished).
fn has_cycle(u: usize, adj: &[Vec<usize>], state: &mut [u8]) -> bool {
    state[u] = 1;
    for &v in &adj[u] {
        if state[v] == 1 || (state[v] == 0 && has_cycle(v, adj, state)) {
            return true; // an edge back to a grey vertex closes a cycle
        }
    }
    state[u] = 2;
    false
}

impl Solution {
    /// LeetCode 207 — Course Schedule: can every course be finished? (no directed cycle)
    pub fn can_finish(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> bool {
        let n = num_courses as usize;
        let mut adj = vec![Vec::new(); n];
        for p in &prerequisites {
            adj[p[1] as usize].push(p[0] as usize); // [a, b] means b → a
        }
        let mut state = vec![0u8; n];
        (0..n).all(|u| state[u] != 0 || !has_cycle(u, &adj, &mut state))
    }

    /// LeetCode 210 — Course Schedule II: a valid order (Kahn's algorithm), or `[]` if impossible.
    pub fn find_order(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> Vec<i32> {
        let n = num_courses as usize;
        let mut adj = vec![Vec::new(); n];
        let mut indegree = vec![0usize; n];
        for p in &prerequisites {
            let (course, pre) = (p[0] as usize, p[1] as usize);
            adj[pre].push(course);
            indegree[course] += 1;
        }
        let mut queue: VecDeque<usize> = (0..n).filter(|&u| indegree[u] == 0).collect();
        let mut order = Vec::with_capacity(n);
        while let Some(u) = queue.pop_front() {
            order.push(u as i32);
            for &v in &adj[u] {
                indegree[v] -= 1;
                if indegree[v] == 0 {
                    queue.push_back(v); // all of v's prerequisites are done
                }
            }
        }
        if order.len() == n { order } else { Vec::new() } // leftovers sit on a cycle
    }

    /// LeetCode 684 — Redundant Connection: the last edge (1-based vertices) that closes a cycle.
    pub fn find_redundant_connection(edges: Vec<Vec<i32>>) -> Vec<i32> {
        let mut uf = UnionFind::new(edges.len() + 1);
        for e in &edges {
            if !uf.union(e[0] as usize, e[1] as usize) {
                return e.clone(); // both ends were already connected
            }
        }
        Vec::new()
    }

    /// LeetCode 310 — Minimum Height Trees: peel leaves layer by layer; the last 1–2 are centres.
    pub fn find_min_height_trees(n: i32, edges: Vec<Vec<i32>>) -> Vec<i32> {
        let n = n as usize;
        if n <= 2 {
            return (0..n as i32).collect();
        }
        let mut adj = vec![Vec::new(); n];
        let mut degree = vec![0usize; n];
        for e in &edges {
            let (u, v) = (e[0] as usize, e[1] as usize);
            adj[u].push(v);
            adj[v].push(u);
            degree[u] += 1;
            degree[v] += 1;
        }
        let mut leaves: Vec<usize> = (0..n).filter(|&u| degree[u] == 1).collect();
        let mut remaining = n;
        while remaining > 2 {
            remaining -= leaves.len();
            let mut next = Vec::new();
            for &leaf in &leaves {
                for &v in &adj[leaf] {
                    degree[v] -= 1;
                    if degree[v] == 1 {
                        next.push(v); // v just became a leaf
                    }
                }
            }
            leaves = next;
        }
        leaves.into_iter().map(|u| u as i32).collect()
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
