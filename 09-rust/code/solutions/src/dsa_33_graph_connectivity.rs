//! DSA lesson 33 — Graph connectivity (reference solutions).
//!
//! The lesson is `08-dsa/33_graph_connectivity.ipynb`; its "In Rust" section explains them.
//! Run the tests with `cargo test -p solutions dsa_33` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

use std::collections::HashMap;

pub struct Solution;

/// "Not visited yet" and "no edge".
const NONE: usize = usize::MAX;

/// Tarjan's algorithm with a loop. Returns the component number of every vertex.
/// The numbers run against the arrows: an edge never leads to a component with a larger number.
pub fn strong_components(graph: &[Vec<usize>]) -> Vec<usize> {
    let n = graph.len();
    let (mut index, mut low, mut comp) = (vec![NONE; n], vec![0; n], vec![NONE; n]);
    let mut next = vec![0; n]; // next[v]: which edge of v comes next
    let (mut path, mut waiting) = (Vec::new(), Vec::new());
    let (mut clock, mut found) = (0, 0);
    for start in 0..n {
        if index[start] == NONE {
            path.push(start);
        }
        while let Some(&v) = path.last() {
            if index[v] == NONE {
                (index[v], low[v]) = (clock, clock);
                clock += 1;
                waiting.push(v);
            }
            if let Some(&w) = graph[v].get(next[v]) {
                next[v] += 1;
                if index[w] == NONE {
                    path.push(w); // go down
                } else if comp[w] == NONE {
                    low[v] = low[v].min(index[w]); // w is still waiting for its component
                }
                continue;
            }
            path.pop(); // v is finished
            if let Some(&parent) = path.last() {
                low[parent] = low[parent].min(low[v]);
            }
            if low[v] == index[v] {
                while let Some(w) = waiting.pop() {
                    comp[w] = found;
                    if w == v {
                        break;
                    }
                }
                found += 1;
            }
        }
    }
    comp
}

/// A literal of a 2-SAT problem: the variable and the value it wants.
pub type Literal = (usize, bool);

/// 2-SAT: finds values for `n` variables so that each clause has at least one true literal.
pub fn two_sat(n: usize, clauses: &[(Literal, Literal)]) -> Option<Vec<bool>> {
    let node = |(variable, value): Literal| 2 * variable + usize::from(!value);
    let mut graph = vec![Vec::new(); 2 * n];
    for &(a, b) in clauses {
        graph[node(a) ^ 1].push(node(b)); // not a → b
        graph[node(b) ^ 1].push(node(a)); // not b → a
    }
    let comp = strong_components(&graph);
    (0..n)
        .map(|v| (comp[2 * v] != comp[2 * v + 1]).then(|| comp[2 * v] < comp[2 * v + 1]))
        .collect()
}

impl Solution {
    /// LeetCode 1192 — Critical Connections in a Network: all bridges.
    pub fn critical_connections(n: i32, connections: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let n = n as usize;
        let mut near = vec![Vec::new(); n];
        for (id, edge) in connections.iter().enumerate() {
            near[edge[0] as usize].push((edge[1] as usize, id));
            near[edge[1] as usize].push((edge[0] as usize, id));
        }
        let (mut disc, mut low, mut next) = (vec![NONE; n], vec![0; n], vec![0; n]);
        let (mut clock, mut answer) = (0, Vec::new());
        let mut path = vec![(0, NONE)]; // (vertex, edge we came by); the network is connected
        while let Some(&(v, came_by)) = path.last() {
            if disc[v] == NONE {
                (disc[v], low[v]) = (clock, clock);
                clock += 1;
            }
            if let Some(&(w, id)) = near[v].get(next[v]) {
                next[v] += 1;
                if disc[w] == NONE {
                    path.push((w, id));
                } else if id != came_by {
                    low[v] = low[v].min(disc[w]); // a back edge
                }
                continue;
            }
            path.pop();
            if let Some(&(parent, _)) = path.last() {
                low[parent] = low[parent].min(low[v]);
                if low[v] > disc[parent] {
                    answer.push(connections[came_by].clone()); // nothing below v leads higher
                }
            }
        }
        answer
    }

    /// LeetCode 2360 — Longest Cycle in a Graph (every vertex has at most one outgoing edge).
    pub fn longest_cycle(edges: Vec<i32>) -> i32 {
        let graph: Vec<Vec<usize>> = edges
            .iter()
            .map(|&to| usize::try_from(to).into_iter().collect()) // -1 becomes "no edge"
            .collect();
        let mut size = vec![0; edges.len()];
        for c in strong_components(&graph) {
            size[c] += 1;
        }
        match size.into_iter().max() {
            Some(largest) if largest > 1 => largest,
            _ => -1,
        }
    }

    /// LeetCode 2097 — Valid Arrangement of Pairs: an Euler path with Hierholzer's algorithm.
    pub fn valid_arrangement(pairs: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let mut out: HashMap<i32, Vec<i32>> = HashMap::new();
        let mut balance: HashMap<i32, i32> = HashMap::new(); // edges out minus edges in
        for pair in &pairs {
            out.entry(pair[0]).or_default().push(pair[1]);
            *balance.entry(pair[0]).or_default() += 1;
            *balance.entry(pair[1]).or_default() -= 1;
        }
        let extra = balance.iter().find(|&(_, &b)| b == 1);
        let start = extra.map_or(pairs[0][0], |(&v, _)| v);
        let (mut stack, mut walk) = (vec![start], Vec::with_capacity(pairs.len() + 1));
        while let Some(&v) = stack.last() {
            match out.get_mut(&v).and_then(Vec::pop) {
                Some(w) => stack.push(w),
                None => walk.extend(stack.pop()), // stuck: this vertex is finished
            }
        }
        walk.reverse();
        walk.windows(2).map(|step| step.to_vec()).collect()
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

    fn reachable(graph: &[Vec<usize>], start: usize) -> Vec<bool> {
        let mut seen = vec![false; graph.len()];
        seen[start] = true;
        let mut stack = vec![start];
        while let Some(v) = stack.pop() {
            for &w in &graph[v] {
                if !seen[w] {
                    seen[w] = true;
                    stack.push(w);
                }
            }
        }
        seen
    }

    #[test]
    fn components_match_mutual_reachability() {
        let mut rng = Lcg(1);
        for _ in 0..400 {
            let n = 1 + rng.below(8);
            let mut graph = vec![Vec::new(); n];
            for _ in 0..rng.below(2 * n + 1) {
                graph[rng.below(n)].push(rng.below(n));
            }
            let comp = strong_components(&graph);
            let reach: Vec<Vec<bool>> = (0..n).map(|v| reachable(&graph, v)).collect();
            for a in 0..n {
                for b in 0..n {
                    assert_eq!(comp[a] == comp[b], reach[a][b] && reach[b][a]);
                }
                assert!(graph[a].iter().all(|&b| comp[b] <= comp[a]));
            }
        }
    }

    #[test]
    fn a_long_chain_needs_no_deep_call_stack() {
        let n = 200_000;
        let graph: Vec<Vec<usize>> = (0..n).map(|v| vec![(v + 1) % n]).collect();
        assert!(strong_components(&graph).iter().all(|&c| c == 0));
    }

    #[test]
    fn critical_connections_examples() {
        let edges = vec![vec![0, 1], vec![1, 2], vec![2, 0], vec![1, 3]];
        assert_eq!(Solution::critical_connections(4, edges), [[1, 3]]);
        assert_eq!(
            Solution::critical_connections(2, vec![vec![0, 1]]),
            [[0, 1]]
        );
    }

    #[test]
    fn critical_connections_match_removing_each_edge() {
        let mut rng = Lcg(2);
        for _ in 0..300 {
            let n = 2 + rng.below(8);
            let mut edges: Vec<(usize, usize)> = (1..n).map(|v| (rng.below(v), v)).collect();
            for _ in 0..rng.below(n) {
                let (a, b) = (rng.below(n), rng.below(n));
                if a < b && !edges.contains(&(a, b)) {
                    edges.push((a, b));
                }
            }
            let mut slow = Vec::new();
            for skip in 0..edges.len() {
                let mut graph = vec![Vec::new(); n];
                for (i, &(a, b)) in edges.iter().enumerate() {
                    if i != skip {
                        graph[a].push(b);
                        graph[b].push(a);
                    }
                }
                if reachable(&graph, 0).contains(&false) {
                    slow.push(vec![edges[skip].0 as i32, edges[skip].1 as i32]);
                }
            }
            let input = edges
                .iter()
                .map(|&(a, b)| vec![a as i32, b as i32])
                .collect();
            let mut fast = Solution::critical_connections(n as i32, input);
            fast.sort();
            slow.sort();
            assert_eq!(fast, slow);
        }
    }

    #[test]
    fn longest_cycle_examples() {
        assert_eq!(Solution::longest_cycle(vec![3, 3, 4, 2, 3]), 3);
        assert_eq!(Solution::longest_cycle(vec![2, -1, 3, 1]), -1);
        assert_eq!(Solution::longest_cycle(vec![1, 0, 3, 4, 5, 2]), 4);
    }

    #[test]
    fn valid_arrangement_uses_every_pair_once() {
        let inputs = [
            vec![vec![5, 1], vec![4, 5], vec![11, 9], vec![9, 4]],
            vec![vec![1, 3], vec![3, 2], vec![2, 1]],
            vec![vec![1, 2], vec![1, 3], vec![2, 1]],
            vec![
                vec![0, 1],
                vec![1, 2],
                vec![2, 0],
                vec![1, 3],
                vec![3, 4],
                vec![4, 1],
            ],
        ];
        for pairs in inputs {
            let mut answer = Solution::valid_arrangement(pairs.clone());
            assert!(answer.windows(2).all(|two| two[0][1] == two[1][0]));
            let mut expected = pairs;
            answer.sort();
            expected.sort();
            assert_eq!(answer, expected);
        }
    }

    #[test]
    fn two_sat_matches_trying_all_values() {
        let mut rng = Lcg(3);
        let (mut possible, mut impossible) = (0, 0);
        for _ in 0..500 {
            let n = 1 + rng.below(5);
            let clauses: Vec<(Literal, Literal)> = (0..rng.below(3 * n + 1))
                .map(|_| {
                    (
                        (rng.below(n), rng.below(2) == 1),
                        (rng.below(n), rng.below(2) == 1),
                    )
                })
                .collect();
            let holds = |values: &[bool]| {
                clauses
                    .iter()
                    .all(|&((a, x), (b, y))| values[a] == x || values[b] == y)
            };
            let slow = (0..1u32 << n).any(|mask| {
                let values: Vec<bool> = (0..n).map(|v| mask >> v & 1 == 1).collect();
                holds(&values)
            });
            match two_sat(n, &clauses) {
                Some(values) => {
                    assert!(holds(&values));
                    possible += 1;
                }
                None => {
                    assert!(!slow);
                    impossible += 1;
                }
            }
        }
        assert!(possible > 50 && impossible > 50);
    }
}
