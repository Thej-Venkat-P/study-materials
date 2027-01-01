//! DSA lesson 34 — Queries on trees (reference solutions).
//!
//! The lesson is `08-dsa/34_queries_on_trees.ipynb`; its "In Rust" section explains them.
//! Run the tests with `cargo test -p solutions dsa_34` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

pub struct Solution;

/// "No node": the parent of the root.
const NONE: usize = usize::MAX;

/// Facts about a rooted tree, collected without recursion.
pub struct RootedTree {
    pub near: Vec<Vec<usize>>,
    pub parent: Vec<usize>, // NONE for the root
    pub depth: Vec<usize>,
    pub size: Vec<usize>,  // nodes in the subtree
    pub order: Vec<usize>, // preorder: every parent comes before its children
}

impl RootedTree {
    pub fn new(n: usize, edges: &[(usize, usize)]) -> Self {
        let mut near = vec![Vec::new(); n];
        for &(a, b) in edges {
            near[a].push(b);
            near[b].push(a);
        }
        let (mut parent, mut depth) = (vec![NONE; n], vec![0; n]);
        let (mut order, mut stack) = (Vec::with_capacity(n), vec![0]);
        while let Some(node) = stack.pop() {
            order.push(node);
            for &other in near[node].iter().rev() {
                if other != parent[node] {
                    parent[other] = node;
                    depth[other] = depth[node] + 1;
                    stack.push(other);
                }
            }
        }
        let mut size = vec![1; n];
        for &node in order[1..].iter().rev() {
            size[parent[node]] += size[node]; // children are finished before their parents
        }
        RootedTree {
            near,
            parent,
            depth,
            size,
            order,
        }
    }
}

/// Binary lifting: row j knows the ancestor 2^j steps up.
pub struct Lifting {
    up: Vec<Vec<usize>>,
    depth: Vec<usize>,
}

impl Lifting {
    pub fn new(tree: &RootedTree) -> Self {
        let mut up = vec![tree.parent.clone()];
        let deepest = tree.depth.iter().copied().max().unwrap_or(0);
        while 1 << up.len() <= deepest {
            let row = &up[up.len() - 1];
            let next = row.iter().map(|&v| if v == NONE { NONE } else { row[v] });
            let next: Vec<usize> = next.collect();
            up.push(next);
        }
        Lifting {
            up,
            depth: tree.depth.clone(),
        }
    }

    /// The node `k` steps above `node`, if there is one.
    pub fn ancestor(&self, mut node: usize, k: usize) -> Option<usize> {
        if k > self.depth[node] {
            return None;
        }
        for (j, row) in self.up.iter().enumerate() {
            if k >> j & 1 == 1 {
                node = row[node];
            }
        }
        Some(node)
    }

    /// Lowest common ancestor.
    pub fn lca(&self, a: usize, b: usize) -> usize {
        let (mut a, mut b) = if self.depth[a] >= self.depth[b] {
            (a, b)
        } else {
            (b, a)
        };
        a = self.ancestor(a, self.depth[a] - self.depth[b]).unwrap();
        if a == b {
            return a;
        }
        for row in self.up.iter().rev() {
            if row[a] != row[b] {
                (a, b) = (row[a], row[b]); // still below the meeting point
            }
        }
        self.up[0][a]
    }

    /// Number of edges between two nodes.
    pub fn distance(&self, a: usize, b: usize) -> usize {
        self.depth[a] + self.depth[b] - 2 * self.depth[self.lca(a, b)]
    }
}

/// LeetCode 1483 — Kth Ancestor of a Tree Node (the input gives the parents, node 0 is the root).
pub struct TreeAncestor {
    lifting: Lifting,
}

impl TreeAncestor {
    pub fn new(n: i32, parent: Vec<i32>) -> Self {
        let edges: Vec<(usize, usize)> = (1..n as usize).map(|v| (v, parent[v] as usize)).collect();
        TreeAncestor {
            lifting: Lifting::new(&RootedTree::new(n as usize, &edges)),
        }
    }

    pub fn get_kth_ancestor(&self, node: i32, k: i32) -> i32 {
        let found = self.lifting.ancestor(node as usize, k as usize);
        found.map_or(-1, |v| v as i32)
    }
}

/// Heavy-light decomposition with a maximum segment tree: changes of single nodes, maximum on paths.
pub struct HeavyLight {
    parent: Vec<usize>,
    depth: Vec<usize>,
    top: Vec<usize>,   // the highest node of the chain of this node
    place: Vec<usize>, // position in the array; every chain is one block
    tree: Vec<i32>,    // bottom-up segment tree, leaves at n..2n
}

impl HeavyLight {
    pub fn new(rooted: &RootedTree, values: &[i32]) -> Self {
        let n = values.len();
        let (mut top, mut place) = (vec![0; n], vec![0; n]);
        for &node in &rooted.order {
            let mut children: Vec<usize> = rooted.near[node].clone();
            children.retain(|&c| c != rooted.parent[node]);
            children.sort_by_key(|&c| std::cmp::Reverse(rooted.size[c])); // heavy child first
            let mut next = place[node] + 1;
            for (i, &child) in children.iter().enumerate() {
                top[child] = if i == 0 { top[node] } else { child };
                place[child] = next;
                next += rooted.size[child];
            }
        }
        let mut tree = vec![i32::MIN; 2 * n];
        for (node, &value) in values.iter().enumerate() {
            tree[n + place[node]] = value;
        }
        for i in (1..n).rev() {
            tree[i] = tree[2 * i].max(tree[2 * i + 1]);
        }
        HeavyLight {
            parent: rooted.parent.clone(),
            depth: rooted.depth.clone(),
            top,
            place,
            tree,
        }
    }

    pub fn set(&mut self, node: usize, value: i32) {
        let mut i = self.place.len() + self.place[node];
        self.tree[i] = value;
        while i > 1 {
            i /= 2;
            self.tree[i] = self.tree[2 * i].max(self.tree[2 * i + 1]);
        }
    }

    /// Maximum of the places `l..=r`.
    fn range_max(&self, l: usize, r: usize) -> i32 {
        let n = self.place.len();
        let (mut l, mut r, mut best) = (l + n, r + n + 1, i32::MIN);
        while l < r {
            if l % 2 == 1 {
                best = best.max(self.tree[l]);
                l += 1;
            }
            if r % 2 == 1 {
                r -= 1;
                best = best.max(self.tree[r]);
            }
            (l, r) = (l / 2, r / 2);
        }
        best
    }

    /// Largest value on the path between two nodes (both included).
    pub fn path_max(&self, mut a: usize, mut b: usize) -> i32 {
        let mut best = i32::MIN;
        while self.top[a] != self.top[b] {
            if self.depth[self.top[a]] < self.depth[self.top[b]] {
                (a, b) = (b, a); // a is on the chain whose top is deeper
            }
            best = best.max(self.range_max(self.place[self.top[a]], self.place[a]));
            a = self.parent[self.top[a]]; // over the light edge, to the next chain
        }
        let (l, r) = (self.place[a], self.place[b]);
        best.max(self.range_max(l.min(r), l.max(r)))
    }
}

/// Number of node pairs whose distance is at most `k`; edges are (a, b, length). Centroid decomposition.
pub fn pairs_within(n: usize, edges: &[(usize, usize, i64)], k: i64) -> usize {
    let mut near = vec![Vec::new(); n];
    for &(a, b, length) in edges {
        near[a].push((b, length));
        near[b].push((a, length));
    }
    let (mut removed, mut total, mut parts) = (vec![false; n], 0, vec![0]);
    while let Some(start) = parts.pop() {
        let centre = centroid(&near, &removed, start);
        total += close_pairs(distances(&near, &removed, centre, 0), k);
        removed[centre] = true;
        for &(other, length) in &near[centre] {
            if !removed[other] {
                // pairs inside one part: their path doesn't pass the centroid
                total -= close_pairs(distances(&near, &removed, other, length), k);
                parts.push(other);
            }
        }
    }
    total
}

/// Node whose removal leaves no part with more than half of the nodes of this component.
fn centroid(near: &[Vec<(usize, i64)>], removed: &[bool], start: usize) -> usize {
    let mut order = vec![(start, NONE)]; // (node, index of its parent in this list)
    let mut i = 0;
    while i < order.len() {
        let (node, above) = order[i];
        let parent = if above == NONE { NONE } else { order[above].0 };
        for &(other, _) in &near[node] {
            if other != parent && !removed[other] {
                order.push((other, i));
            }
        }
        i += 1;
    }
    let mut size = vec![1; order.len()];
    for i in (1..order.len()).rev() {
        if 2 * size[i] >= order.len() {
            return order[i].0;
        }
        size[order[i].1] += size[i];
    }
    start
}

/// Distances of all nodes that can be reached from `start`, which has the distance `first` itself.
fn distances(near: &[Vec<(usize, i64)>], removed: &[bool], start: usize, first: i64) -> Vec<i64> {
    let (mut found, mut stack) = (Vec::new(), vec![(start, NONE, first)]);
    while let Some((node, parent, distance)) = stack.pop() {
        found.push(distance);
        for &(other, length) in &near[node] {
            if other != parent && !removed[other] {
                stack.push((other, node, distance + length));
            }
        }
    }
    found
}

/// Pairs of entries with a sum of at most `k` (two pointers on the sorted list).
fn close_pairs(mut found: Vec<i64>, k: i64) -> usize {
    found.sort_unstable();
    let (mut i, mut j, mut count) = (0, found.len() - 1, 0);
    while i < j {
        if found[i] + found[j] <= k {
            count += j - i;
            i += 1;
        } else {
            j -= 1;
        }
    }
    count
}

impl Solution {
    /// LeetCode 834 — Sum of Distances in Tree: re-rooting in two passes.
    pub fn sum_of_distances_in_tree(n: i32, edges: Vec<Vec<i32>>) -> Vec<i32> {
        let pairs: Vec<(usize, usize)> = edges
            .iter()
            .map(|e| (e[0] as usize, e[1] as usize))
            .collect();
        let tree = RootedTree::new(n as usize, &pairs);
        let mut answer = vec![0; n as usize];
        answer[0] = tree.depth.iter().sum::<usize>() as i32;
        for &node in &tree.order[1..] {
            // the root moves down one edge: size nodes get closer, n - size get further away
            answer[node] = answer[tree.parent[node]] + n - 2 * tree.size[node] as i32;
        }
        answer
    }

    /// LeetCode 2858 — Minimum Edge Reversals So Every Node Is Reachable: re-rooting again.
    pub fn min_edge_reversals(n: i32, edges: Vec<Vec<i32>>) -> Vec<i32> {
        let n = n as usize;
        let mut near = vec![Vec::new(); n];
        for e in &edges {
            let (a, b) = (e[0] as usize, e[1] as usize);
            near[a].push((b, 0)); // along the arrow: free
            near[b].push((a, 1)); // against it: one reversal
        }
        let (mut answer, mut total, mut order) = (vec![0; n], 0, vec![(0, NONE)]);
        let mut i = 0;
        while i < order.len() {
            let (node, parent) = order[i];
            for &(other, cost) in &near[node] {
                if other != parent {
                    total += cost;
                    answer[other] = answer[node] + 1 - 2 * cost; // relative to node 0
                    order.push((other, node));
                }
            }
            i += 1;
        }
        answer.iter().map(|difference| difference + total).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Small deterministic random numbers (a linear congruential generator).
    struct Random(u64);

    impl Random {
        fn below(&mut self, n: usize) -> usize {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
            (self.0 >> 33) as usize % n
        }

        /// Every node gets a parent among the `reach` nodes before it: a small reach makes deep trees.
        fn tree(&mut self, n: usize, reach: usize) -> Vec<(usize, usize)> {
            (1..n)
                .map(|v| (v - 1 - self.below(reach.min(v)), v))
                .collect()
        }
    }

    /// The path between two nodes, found by climbing one step at a time.
    fn slow_path(t: &RootedTree, mut a: usize, mut b: usize) -> (usize, Vec<usize>) {
        let mut path = vec![];
        while a != b {
            if t.depth[a] < t.depth[b] {
                (a, b) = (b, a);
            }
            path.push(a);
            a = t.parent[a];
        }
        path.push(a);
        (a, path)
    }

    #[test]
    fn lifting_matches_climbing() {
        let mut rng = Random(42);
        for reach in [1, 3, 200] {
            let tree = RootedTree::new(200, &rng.tree(200, reach));
            let lifting = Lifting::new(&tree);
            for _ in 0..2000 {
                let (a, b) = (rng.below(200), rng.below(200));
                let (top, path) = slow_path(&tree, a, b);
                assert_eq!(lifting.lca(a, b), top);
                assert_eq!(lifting.distance(a, b), path.len() - 1);
            }
        }
    }

    #[test]
    fn kth_ancestor_cases() {
        let t = TreeAncestor::new(7, vec![-1, 0, 0, 1, 1, 2, 2]);
        assert_eq!(t.get_kth_ancestor(3, 1), 1);
        assert_eq!(t.get_kth_ancestor(5, 2), 0);
        assert_eq!(t.get_kth_ancestor(6, 3), -1);
        let chain = TreeAncestor::new(6, vec![-1, 0, 1, 2, 3, 4]);
        for k in 0..8 {
            assert_eq!(chain.get_kth_ancestor(5, k), (5 - k).max(-1));
        }
        assert_eq!(TreeAncestor::new(1, vec![-1]).get_kth_ancestor(0, 1), -1);
    }

    #[test]
    fn heavy_light_matches_climbing() {
        let mut rng = Random(7);
        for reach in [1, 4, 120] {
            let tree = RootedTree::new(120, &rng.tree(120, reach));
            let mut values: Vec<i32> = (0..120).map(|_| rng.below(1000) as i32).collect();
            let mut chains = HeavyLight::new(&tree, &values);
            for _ in 0..1500 {
                let (node, value) = (rng.below(120), rng.below(1000) as i32);
                values[node] = value;
                chains.set(node, value);
                let (a, b) = (rng.below(120), rng.below(120));
                let (_, path) = slow_path(&tree, a, b);
                let expected = path.iter().map(|&v| values[v]).max();
                assert_eq!(Some(chains.path_max(a, b)), expected);
            }
        }
    }

    #[test]
    fn pairs_within_matches_all_pairs() {
        let mut rng = Random(5);
        for (n, reach) in [(1, 1), (2, 1), (40, 1), (60, 4), (80, 80)] {
            let links = rng.tree(n, reach);
            let edges: Vec<(usize, usize, i64)> = links
                .iter()
                .map(|&(a, b)| (a, b, 1 + rng.below(9) as i64))
                .collect();
            let tree = RootedTree::new(n, &links);
            let mut up = vec![0; n]; // length of the edge to the parent
            for &(_, child, length) in &edges {
                up[child] = length;
            }
            let k = 15;
            let mut expected = 0;
            for a in 0..n {
                for b in 0..a {
                    let (top, path) = slow_path(&tree, a, b);
                    let length: i64 = path.iter().filter(|&&v| v != top).map(|&v| up[v]).sum();
                    expected += (length <= k) as usize;
                }
            }
            assert_eq!(pairs_within(n, &edges, k), expected);
        }
    }

    #[test]
    fn sum_of_distances_cases() {
        let edges = vec![vec![0, 1], vec![0, 2], vec![2, 3], vec![2, 4], vec![2, 5]];
        assert_eq!(
            Solution::sum_of_distances_in_tree(6, edges),
            [8, 12, 6, 10, 10, 10]
        );
        assert_eq!(Solution::sum_of_distances_in_tree(1, vec![]), [0]);
        assert_eq!(
            Solution::sum_of_distances_in_tree(2, vec![vec![1, 0]]),
            [1, 1]
        );
    }

    #[test]
    fn min_edge_reversals_cases() {
        let edges = vec![vec![2, 0], vec![2, 1], vec![1, 3]];
        assert_eq!(Solution::min_edge_reversals(4, edges), [1, 1, 0, 2]);
        let edges = vec![vec![1, 2], vec![2, 0]];
        assert_eq!(Solution::min_edge_reversals(3, edges), [2, 0, 1]);
    }

    #[test]
    fn deep_tree_needs_no_recursion() {
        let n = 200_000;
        let edges: Vec<(usize, usize)> = (1..n).map(|v| (v - 1, v)).collect();
        let tree = RootedTree::new(n, &edges);
        let lifting = Lifting::new(&tree);
        assert_eq!(lifting.ancestor(n - 1, n - 1), Some(0));
        assert_eq!(lifting.lca(n - 1, 12_345), 12_345);
    }
}
