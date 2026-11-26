//! DS lesson 11 — Graphs, union-find and arenas.
//! Run: cargo run -p examples --bin d11_graphs_union_find_and_arenas

use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

use petgraph::algo::{connected_components, dijkstra as pg_dijkstra, toposort};
use petgraph::graph::{DiGraph, NodeIndex, UnGraph};

const DIRS4: [(isize, isize); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

/// In-bounds neighbours of a grid cell; `checked_add_signed` cannot underflow.
fn grid_neighbours(
    r: usize,
    c: usize,
    rows: usize,
    cols: usize,
) -> impl Iterator<Item = (usize, usize)> {
    DIRS4.iter().filter_map(move |&(dr, dc)| {
        let nr = r.checked_add_signed(dr)?;
        let nc = c.checked_add_signed(dc)?;
        (nr < rows && nc < cols).then_some((nr, nc))
    })
}

/// Build an adjacency list from an edge list; `directed = false` adds both directions.
fn adjacency(n: usize, edges: &[(usize, usize)], directed: bool) -> Vec<Vec<usize>> {
    let mut adj = vec![Vec::new(); n];
    for &(a, b) in edges {
        adj[a].push(b);
        if !directed {
            adj[b].push(a);
        }
    }
    adj
}

/// BFS from `start`: the number of edges to every node (`None` = unreachable) and a parent array.
fn bfs(adj: &[Vec<usize>], start: usize) -> (Vec<Option<usize>>, Vec<Option<usize>>) {
    let mut dist = vec![None; adj.len()];
    let mut parent = vec![None; adj.len()];
    let mut queue = VecDeque::from([start]);
    dist[start] = Some(0);
    while let Some(u) = queue.pop_front() {
        for &v in &adj[u] {
            if dist[v].is_none() {
                dist[v] = Some(dist[u].unwrap() + 1);
                parent[v] = Some(u);
                queue.push_back(v);
            }
        }
    }
    (dist, parent)
}

fn path_to(parent: &[Option<usize>], target: usize) -> Vec<usize> {
    let mut path = vec![target];
    let mut cur = target;
    while let Some(p) = parent[cur] {
        path.push(p);
        cur = p;
    }
    path.reverse();
    path
}

/// Iterative DFS: the order in which nodes are first reached.
fn dfs_order(adj: &[Vec<usize>], start: usize) -> Vec<usize> {
    let mut seen = vec![false; adj.len()];
    let mut order = Vec::new();
    let mut stack = vec![start];
    while let Some(u) = stack.pop() {
        if seen[u] {
            continue; // marked when popped: a node may be pushed more than once
        }
        seen[u] = true;
        order.push(u);
        for &v in adj[u].iter().rev() {
            // reversed, so the first neighbour is popped first
            if !seen[v] {
                stack.push(v);
            }
        }
    }
    order
}

/// Recursive DFS for comparison.
fn dfs_rec(adj: &[Vec<usize>], u: usize, seen: &mut Vec<bool>, order: &mut Vec<usize>) {
    seen[u] = true;
    order.push(u);
    for &v in &adj[u] {
        if !seen[v] {
            dfs_rec(adj, v, seen, order);
        }
    }
}

fn components(adj: &[Vec<usize>]) -> usize {
    let mut seen = vec![false; adj.len()];
    let mut count = 0;
    for s in 0..adj.len() {
        if seen[s] {
            continue;
        }
        count += 1;
        let mut stack = vec![s];
        seen[s] = true;
        while let Some(u) = stack.pop() {
            for &v in &adj[u] {
                if !seen[v] {
                    seen[v] = true;
                    stack.push(v);
                }
            }
        }
    }
    count
}

fn topo_sort(n: usize, edges: &[(usize, usize)]) -> Option<Vec<usize>> {
    let adj = adjacency(n, edges, true);
    let mut indegree = vec![0usize; n];
    for &(_, to) in edges {
        indegree[to] += 1;
    }
    let mut queue: VecDeque<usize> = (0..n).filter(|&u| indegree[u] == 0).collect();
    let mut order = Vec::with_capacity(n);
    while let Some(u) = queue.pop_front() {
        order.push(u);
        for &v in &adj[u] {
            indegree[v] -= 1;
            if indegree[v] == 0 {
                queue.push_back(v);
            }
        }
    }
    (order.len() == n).then_some(order)
}

fn dijkstra(adj: &[Vec<(usize, i64)>], src: usize) -> Vec<Option<i64>> {
    let mut dist: Vec<Option<i64>> = vec![None; adj.len()];
    let mut heap = BinaryHeap::new();
    dist[src] = Some(0);
    heap.push(Reverse((0i64, src)));
    let mut stale = 0;
    while let Some(Reverse((d, u))) = heap.pop() {
        if dist[u].is_some_and(|best| d > best) {
            stale += 1;
            continue;
        }
        for &(v, w) in &adj[u] {
            let nd = d + w;
            if dist[v].is_none_or(|best| nd < best) {
                dist[v] = Some(nd);
                heap.push(Reverse((nd, v)));
            }
        }
    }
    println!("  (skipped {stale} stale heap entries)");
    dist
}

struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
    components: usize,
}

impl UnionFind {
    fn new(n: usize) -> Self {
        UnionFind {
            parent: (0..n).collect(),
            size: vec![1; n],
            components: n,
        }
    }
    fn find(&mut self, x: usize) -> usize {
        let mut root = x;
        while self.parent[root] != root {
            root = self.parent[root];
        }
        let mut cur = x;
        while self.parent[cur] != root {
            let next = self.parent[cur];
            self.parent[cur] = root;
            cur = next;
        }
        root
    }
    fn union(&mut self, a: usize, b: usize) -> bool {
        let (mut ra, mut rb) = (self.find(a), self.find(b));
        if ra == rb {
            return false;
        }
        if self.size[ra] < self.size[rb] {
            std::mem::swap(&mut ra, &mut rb);
        }
        self.parent[rb] = ra;
        self.size[ra] += self.size[rb];
        self.components -= 1;
        true
    }
    fn depth(&self, mut x: usize) -> usize {
        let mut d = 0;
        while self.parent[x] != x {
            x = self.parent[x];
            d += 1;
        }
        d
    }
}

/// A tiny graph arena in the style of petgraph: nodes and edges live in `Vec`s,
/// and `NodeId` is a typed index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct NodeId(usize);

struct Edge {
    to: NodeId,
    weight: i64,
}

struct ArenaGraph<N> {
    labels: Vec<N>,
    out: Vec<Vec<Edge>>,
}

impl<N> ArenaGraph<N> {
    fn new() -> Self {
        ArenaGraph {
            labels: Vec::new(),
            out: Vec::new(),
        }
    }
    fn add_node(&mut self, label: N) -> NodeId {
        self.labels.push(label);
        self.out.push(Vec::new());
        NodeId(self.labels.len() - 1)
    }
    fn add_edge(&mut self, from: NodeId, to: NodeId, weight: i64) {
        self.out[from.0].push(Edge { to, weight });
    }
}

fn main() {
    println!("== 1. representations of one graph ==");
    let edges = [(0, 1), (0, 2), (1, 3), (2, 3), (3, 4)];
    let adj = adjacency(5, &edges, false);
    println!("  edge list:      {edges:?}");
    println!("  adjacency list: {adj:?}");
    let mut matrix = vec![vec![false; 5]; 5];
    for &(a, b) in &edges {
        matrix[a][b] = true;
        matrix[b][a] = true;
    }
    println!("  matrix row 3:   {:?}", matrix[3]);
    let weighted: Vec<Vec<(usize, i64)>> = vec![
        vec![(1, 4), (2, 1)],
        vec![(3, 1)],
        vec![(1, 2), (3, 5)],
        vec![(4, 3)],
        vec![],
    ];
    println!("  weighted list:  {weighted:?}");

    println!("\n== 2. grids as graphs ==");
    println!(
        "  corner (0,0) of a 3x3 grid: {:?}",
        grid_neighbours(0, 0, 3, 3).collect::<Vec<_>>()
    );
    println!(
        "  centre (1,1):               {:?}",
        grid_neighbours(1, 1, 3, 3).collect::<Vec<_>>()
    );
    println!(
        "  bottom right (2,2):         {:?}",
        grid_neighbours(2, 2, 3, 3).collect::<Vec<_>>()
    );
    println!(
        "  0usize.checked_add_signed(-1) = {:?}",
        0usize.checked_add_signed(-1)
    );

    println!("\n== 3. BFS and DFS ==");
    let (dist, parent) = bfs(&adj, 0);
    println!("  BFS distances from 0: {dist:?}");
    println!("  path 0 -> 4:          {:?}", path_to(&parent, 4));
    println!("  DFS (explicit stack): {:?}", dfs_order(&adj, 0));
    let (mut seen, mut order) = (vec![false; 5], Vec::new());
    dfs_rec(&adj, 0, &mut seen, &mut order);
    println!("  DFS (recursive):      {order:?}");
    let split = adjacency(7, &[(0, 1), (1, 2), (3, 4), (5, 5)], false);
    println!(
        "  components of a 7-node graph with 3 edges and a self-loop: {}",
        components(&split)
    );

    println!("\n== 4. topological sort (Kahn) ==");
    let courses = [(0, 1), (0, 2), (1, 3), (2, 3), (3, 4)];
    println!("  DAG order:   {:?}", topo_sort(5, &courses));
    println!(
        "  with a cycle 3 -> 1: {:?}",
        topo_sort(5, &[(0, 1), (1, 3), (3, 1), (3, 4)])
    );

    println!("\n== 5. Dijkstra ==");
    println!("  distances from 0: {:?}", dijkstra(&weighted, 0));

    println!("\n== 6. union-find ==");
    let mut uf = UnionFind::new(8);
    for (a, b) in [(0, 1), (2, 3), (0, 2), (4, 5), (6, 7), (4, 6), (0, 4)] {
        uf.union(a, b);
    }
    println!("  components after 7 unions: {}", uf.components);
    println!("  union(1, 7) again: {}", uf.union(1, 7));
    let before = (0..8).map(|i| uf.depth(i)).collect::<Vec<_>>();
    for i in 0..8 {
        uf.find(i);
    }
    let after = (0..8).map(|i| uf.depth(i)).collect::<Vec<_>>();
    println!("  depths before find: {before:?}");
    println!("  depths after find:  {after:?}");
    let mut chain = UnionFind::new(100_000);
    for i in 1..100_000 {
        chain.union(i - 1, i);
    }
    println!(
        "  100000 chained unions: deepest node has depth {}",
        (0..100_000).map(|i| chain.depth(i)).max().unwrap()
    );

    println!("\n== 7. an arena graph ==");
    let mut g = ArenaGraph::new();
    let names = ["a", "b", "c", "d", "e"];
    let ids: Vec<NodeId> = names.iter().map(|&n| g.add_node(n)).collect();
    for (u, row) in weighted.iter().enumerate() {
        for &(v, w) in row {
            g.add_edge(ids[u], ids[v], w);
        }
    }
    let neighbours: Vec<String> = g.out[ids[0].0]
        .iter()
        .map(|e| format!("{}({})", g.labels[e.to.0], e.weight))
        .collect();
    println!("  out-edges of a: {neighbours:?}");
    println!(
        "  size of NodeId = {} bytes, of Edge = {} bytes",
        size_of::<NodeId>(),
        size_of::<Edge>()
    );

    println!("\n== 8. petgraph (a crate: compiled here, not available on LeetCode) ==");
    let mut pg: DiGraph<&str, i64> = DiGraph::new();
    let nodes: Vec<NodeIndex> = names.iter().map(|&n| pg.add_node(n)).collect();
    for (u, row) in weighted.iter().enumerate() {
        for &(v, w) in row {
            pg.add_edge(nodes[u], nodes[v], w);
        }
    }
    let scores = pg_dijkstra(&pg, nodes[0], None, |e| *e.weight());
    let mut by_label: Vec<(&str, i64)> = scores.iter().map(|(ix, d)| (pg[*ix], *d)).collect();
    by_label.sort();
    println!("  petgraph dijkstra: {by_label:?}");
    let ours = dijkstra(&weighted, 0);
    for (i, d) in ours.iter().enumerate() {
        assert_eq!(scores.get(&nodes[i]).copied(), *d);
    }
    println!("  identical to our distances: true");
    let mut dag: DiGraph<&str, ()> = DiGraph::new();
    let d: Vec<NodeIndex> = names.iter().map(|&n| dag.add_node(n)).collect();
    for &(a, b) in &courses {
        dag.add_edge(d[a], d[b], ());
    }
    let order = toposort(&dag, None).unwrap();
    println!(
        "  petgraph toposort: {:?}",
        order.iter().map(|&ix| dag[ix]).collect::<Vec<_>>()
    );
    dag.add_edge(d[3], d[1], ());
    match toposort(&dag, None) {
        Ok(_) => println!("  no cycle"),
        Err(cycle) => println!(
            "  with a cycle: Err(Cycle) at node {:?}",
            dag[cycle.node_id()]
        ),
    }
    let und = UnGraph::<(), ()>::from_edges([(0, 1), (1, 2), (3, 4)]);
    println!(
        "  connected components of an undirected graph: {}",
        connected_components(&und)
    );
}
