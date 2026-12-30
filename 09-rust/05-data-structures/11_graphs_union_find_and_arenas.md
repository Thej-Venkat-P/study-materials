# Graphs, union-find and arenas — adjacency lists, BFS, Dijkstra and the index pattern

**09 · Rust › Data structures · Lesson 11** · ~90 min · Level: Core · Prerequisites: [Lesson 10 — Trees in Rust](10_trees_in_rust.md), [Lesson 08 — Heaps and priority queues](08_heaps_and_priority_queues.md), [Lesson 07 — Stacks, queues and deques](07_stacks_queues_and_deques.md), [Lesson 02 — Vec and slices internals](02_vec_and_slices_internals.md), [Lesson 06 — Smart pointers and interior mutability](../02-intermediate/06_smart_pointers_and_interior_mutability.md), [Python collections module](../../01-python/04-data-structures/04_collections_module.ipynb) · updated: 2026-11-26

> **Run the example:** `cargo run -p examples --bin d11_graphs_union_find_and_arenas` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises ds_graphs` · solutions in `code/solutions/src/ds_graphs.rs` (`cargo test -p solutions`)
> **Toolchain used for the outputs and errors below:** `rustc 1.99.1 (2026-10-13)`, `petgraph 0.8.3`, as of November 2026. `petgraph` is installed in the `examples` crate only; the exercises and solutions use the standard library, like LeetCode's judge.

## What you'll learn

- Store a graph as an edge list, an adjacency list (`Vec<Vec<usize>>`, weighted `Vec<Vec<(usize, i64)>>`) or an adjacency matrix, and pick the right one.
- Treat a grid as an implicit graph: direction arrays and bounds checks that never underflow a `usize`.
- Write BFS (queue) and DFS (explicit stack) with no recursion limit worries, and recover a shortest path from a parent array.
- Write Kahn's topological sort with cycle detection and Dijkstra's algorithm with `BinaryHeap<Reverse<(i64, usize)>>`.
- Implement union-find with path compression and union by size, and use it for connectivity and cycle questions.
- Explain the arena pattern for pointer-heavy structures, and compare your std code with `petgraph`'s `Graph`, `dijkstra` and `toposort`.

## Big picture

A **graph** is a set of **nodes** (vertices) joined by **edges**. Edges may be **directed** (a one-way street) or **undirected**, and may carry a **weight** (a distance or cost). Maps, social networks, course prerequisites, state machines and puzzle boards are all graphs. A tree is a graph with no cycles and one path between any two nodes; so the BFS and DFS below are the same walks as the traversals of [lesson 10](10_trees_in_rust.md), plus a `seen` array to avoid going round in circles.

In Python a graph is usually `defaultdict(list)` keyed by anything hashable. In Rust, with nodes numbered `0..n`, the idiomatic form is `Vec<Vec<usize>>`: the outer index is the node, the inner `Vec` its neighbours. Numbering is cheap (LeetCode already gives you numbered nodes or a grid) and **a graph of indices has no ownership problem at all**: nodes do not point at each other, they name each other.

| Representation | Space | Edge `a→b` exists? | Neighbours of `a` | Use when |
|---|---|---|---|---|
| edge list `Vec<(usize, usize)>` | O(E) | O(E) | O(E) | sorting edges (Kruskal), union-find, input format |
| adjacency list `Vec<Vec<usize>>` | O(V + E) | O(deg a) | O(deg a) | almost always: BFS, DFS, Dijkstra |
| adjacency matrix `Vec<Vec<bool>>` | O(V²) | O(1) | O(V) | dense graphs, V up to a few thousand |
| implicit (a grid) | O(1) extra | O(1) | computed from the coordinates | board and maze problems |

| Algorithm | Time | Extra space | Answers |
|---|---|---|---|
| BFS | O(V + E) | O(V) | fewest edges from a source (unweighted) |
| DFS | O(V + E) | O(V) | reachability, components, cycles, orderings |
| Kahn's topological sort | O(V + E) | O(V) | an order respecting dependencies, or "there is a cycle" |
| Dijkstra with a binary heap | O((V + E) log V) | O(V + E) | cheapest paths, **non-negative** weights |
| union-find (path compression + size) | almost O(1) per operation (inverse Ackermann) | O(V) | "are these connected?", counting components |

## From Python

```python
from collections import defaultdict, deque
import heapq

graph = defaultdict(list)
for a, b in edges:
    graph[a].append(b)
    graph[b].append(a)

def bfs(start):
    dist = {start: 0}
    queue = deque([start])
    while queue:
        u = queue.popleft()
        for v in graph[u]:
            if v not in dist:
                dist[v] = dist[u] + 1
                queue.append(v)
    return dist

heap = [(0, src)]               # Dijkstra: heapq keeps the smallest (dist, node) first
while heap:
    d, u = heapq.heappop(heap)
```

| Python | Rust |
|---|---|
| `defaultdict(list)` keyed by any hashable | `vec![Vec::new(); n]` indexed by `0..n` |
| `graph[a].append(b)` | `adj[a].push(b);` |
| `dist = {}` / `if v not in dist` | `vec![None; n]` of `Option<usize>` / `if dist[v].is_none()` |
| `deque` | `VecDeque` |
| `heapq.heappush(heap, (d, u))` | `heap.push(Reverse((d, u)))` (`BinaryHeap` is a max-heap) |
| `float("inf")` for "unreached" | `Option<i64>` (clearer), or `i64::MAX / 2` as "infinity" |
| `grid[r + dr][c + dc]` (negative indices wrap!) | `r.checked_add_signed(dr)?` then a bounds check |
| recursion limit 1000 stops deep DFS | no limit counter, but a deep recursion overflows the stack: use an explicit `Vec` |
| `networkx` | the `petgraph` crate (not on LeetCode) |

The mental-model shifts:

1. **Nodes are numbers.** Map labels to `0..n` once (with a `HashMap<String, usize>` if needed) and use plain `Vec`s from then on: array speed, no hashing, no lifetimes.
2. **No negative-index surprises.** Python's `grid[-1]` silently reads the last row; in Rust `usize` cannot be negative, so an unchecked `r - 1` **panics in debug builds** (and wraps to a huge number in release). That makes grid bugs loud, and it forces the checked arithmetic of section 2.
3. **`Option` replaces sentinels.** "Not reached yet" is `None`, not `-1` or `inf`, so the compiler makes you handle it.
4. **A graph of indices needs no `Rc`, no `RefCell`, no `Weak`.** Cycles are just numbers pointing at numbers.

## 1. Representations

One graph, five nodes, written four ways (the example prints all of them):

```rust
let edges = [(0, 1), (0, 2), (1, 3), (2, 3), (3, 4)];
let adj = adjacency(5, &edges, false);          // false = undirected: add both directions

fn adjacency(n: usize, edges: &[(usize, usize)], directed: bool) -> Vec<Vec<usize>> {
    let mut adj = vec![Vec::new(); n];
    for &(a, b) in edges {
        adj[a].push(b);
        if !directed { adj[b].push(a); }
    }
    adj
}
```

```text
== 1. representations of one graph ==
  edge list:      [(0, 1), (0, 2), (1, 3), (2, 3), (3, 4)]
  adjacency list: [[1, 2], [0, 3], [0, 3], [1, 2, 4], [3]]
  matrix row 3:   [false, true, true, false, true]
  weighted list:  [[(1, 4), (2, 1)], [(3, 1)], [(1, 2), (3, 5)], [(4, 3)], []]
```

**What just happened:** the adjacency list reads "node 0 touches 1 and 2; node 3 touches 1, 2 and 4". `vec![Vec::new(); n]` makes `n` independent empty vectors (each `Vec::new()` is cloned, which is free for an empty `Vec`). Row 3 of the matrix marks 1, 2 and 4 as neighbours of 3: the same facts, but the matrix spends V² cells even if the graph has few edges. The weighted list stores `(neighbour, weight)` pairs: node 0 reaches node 1 at cost 4 and node 2 at cost 1. LeetCode usually hands you an edge list (`edges: Vec<Vec<i32>>`); building the adjacency list is the first thing you do, and it is O(V + E).

## 2. Grids as implicit graphs

In a grid problem every cell is a node and its up/down/left/right cells are its neighbours; there is no list to build. The standard trick is a **direction array**:

```rust
const DIRS4: [(isize, isize); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];   // right, down, left, up
```

The index is a `usize` (it indexes a `Vec`) and the step is signed (it may be -1), so the sum needs care. Written naively it does not compile:

```rust
let (r, c) = (1usize, 1usize);
let dirs: [(isize, isize); 2] = [(0, 1), (-1, 0)];
for (dr, dc) in dirs {
    let (nr, nc) = (r + dr, c + dc);
    println!("{}", grid[nr][nc]);
}
```

```text
error[E0308]: mismatched types
 --> src/main.rs:6:29
  |
6 |         let (nr, nc) = (r + dr, c + dc);
  |                             ^^ expected `usize`, found `isize`

error[E0277]: cannot add `isize` to `usize`
   --> src/main.rs:6:27
    |
  6 |         let (nr, nc) = (r + dr, c + dc);
    |                           ^ no implementation for `usize + isize`
    |
    = help: the trait `Add<isize>` is not implemented for `usize`
```

(The compiler also lists the types that do implement `Add`; trimmed. The same pair of errors appears for `c + dc`.) **How to read it:** Rust never converts between integer types silently. The "obvious" fixes are traps. Casting both to `isize` (`r as isize + dr`) works but then you cast back with `as usize`, and a negative result **wraps** to a huge number that happens to fail the bounds check only by luck. Subtracting on `usize` directly panics:

```rust
let r: usize = 0;            // a cell in the top row
let above = r - 1;
```

```text
thread 'main' panicked at src/main.rs:3:17:
attempt to subtract with overflow
```

(In a `--release` build the subtraction wraps silently instead; the panic is debug-only, so test in debug.) The clean answer is `usize::checked_add_signed`, which returns `None` when the result would go below zero:

```rust
fn grid_neighbours(r: usize, c: usize, rows: usize, cols: usize)
    -> impl Iterator<Item = (usize, usize)>
{
    DIRS4.iter().filter_map(move |&(dr, dc)| {
        let nr = r.checked_add_signed(dr)?;     // None if r + dr < 0
        let nc = c.checked_add_signed(dc)?;
        (nr < rows && nc < cols).then_some((nr, nc))   // the upper bound is an ordinary check
    })
}
```

```text
== 2. grids as graphs ==
  corner (0,0) of a 3x3 grid: [(0, 1), (1, 0)]
  centre (1,1):               [(1, 2), (2, 1), (1, 0), (0, 1)]
  bottom right (2,2):         [(2, 1), (1, 2)]
  0usize.checked_add_signed(-1) = None
```

**What just happened:** the corner has two neighbours (the up and left steps returned `None` and were dropped by `filter_map`), the centre has four, and the bottom-right cell lost its right and down neighbours to the `< rows` / `< cols` test. `checked_add_signed` is stable since Rust 1.66. For the 8-direction version (diagonals, LeetCode 1091) only the array changes: eight pairs instead of four. A helper that returns an iterator of valid neighbours keeps every grid algorithm free of index arithmetic: `for (nr, nc) in grid_neighbours(r, c, rows, cols) { … }`.

## 3. BFS and DFS

**BFS** (breadth-first search) explores in rings: all nodes at distance 1, then 2, and so on. A `VecDeque` is the queue, and an `Option<usize>` per node records the distance and doubles as the "seen" flag. A **parent** array records how each node was first reached, so a shortest path can be rebuilt by walking back from the target.

```rust
fn bfs(adj: &[Vec<usize>], start: usize) -> (Vec<Option<usize>>, Vec<Option<usize>>) {
    let mut dist = vec![None; adj.len()];
    let mut parent = vec![None; adj.len()];
    let mut queue = VecDeque::from([start]);
    dist[start] = Some(0);
    while let Some(u) = queue.pop_front() {
        for &v in &adj[u] {
            if dist[v].is_none() {                       // first time we reach v: this IS the shortest way
                dist[v] = Some(dist[u].unwrap() + 1);
                parent[v] = Some(u);
                queue.push_back(v);
            }
        }
    }
    (dist, parent)
}
```

**DFS** (depth-first search) follows one branch to its end before backing up. Write it with an explicit `Vec` as the stack: a recursive version of this loop works for small inputs, but a path graph with 10⁵ nodes needs 10⁵ nested calls and can overflow the thread's stack, which aborts the program ([lesson 10](10_trees_in_rust.md) §8).

```rust
fn dfs_order(adj: &[Vec<usize>], start: usize) -> Vec<usize> {
    let mut seen = vec![false; adj.len()];
    let mut order = Vec::new();
    let mut stack = vec![start];
    while let Some(u) = stack.pop() {
        if seen[u] { continue; }                         // marked when popped: u may be pushed twice
        seen[u] = true;
        order.push(u);
        for &v in adj[u].iter().rev() {                  // reversed: the first neighbour pops first
            if !seen[v] { stack.push(v); }
        }
    }
    order
}
```

```text
== 3. BFS and DFS ==
  BFS distances from 0: [Some(0), Some(1), Some(1), Some(2), Some(3)]
  path 0 -> 4:          [0, 1, 3, 4]
  DFS (explicit stack): [0, 1, 3, 2, 4]
  DFS (recursive):      [0, 1, 3, 2, 4]
  components of a 7-node graph with 3 edges and a self-loop: 4
```

**What just happened:** nodes 1 and 2 are one edge from node 0, node 3 is two edges away and node 4 three, and the parent chain gives the path `0 → 1 → 3 → 4` (node 3 was first reached through 1, because 1 was queued before 2). DFS dived `0 → 1 → 3` and only then backed up to `2`, which is why it prints `[0, 1, 3, 2, 4]`; the recursive version agrees. The last line counts **connected components** by starting a search from every unseen node: `{0,1,2}`, `{3,4}`, `{5}` (a self-loop does not connect it to anything) and `{6}`: four.

Two details cost beginners hours. First, **when to mark a node seen**: BFS marks on *push* (so a node enters the queue once); a stack-based DFS marks on *pop* as above (to get the true DFS order) or on push (when you only need reachability or counting, which is cheaper and what the grid code below does). Second, **a neighbour list cannot be mutated while you loop over it** (`for &v in &adj[u] { adj[v].push(…) }` is a borrow error); collect the changes first, or index by position.

The same BFS on a grid is `LeetCode 1091` (shortest path in a binary matrix); the same DFS on a grid counts islands (`LeetCode 200`), and those are exercises 1 and 2.

## 4. Topological sort (Kahn's algorithm)

A **topological order** lists the nodes of a directed graph so that every edge `a → b` has `a` before `b`: a valid order to take courses, compile files or run tasks. It exists exactly when the graph has no directed cycle (it is a **DAG**). **Kahn's algorithm**: count each node's **in-degree** (incoming edges); start a queue with every node whose in-degree is 0; repeatedly take one, output it, and decrease its neighbours' in-degrees, queueing those that reach 0. If fewer than n nodes come out, a cycle is blocking the rest.

```rust
fn topo_sort(n: usize, edges: &[(usize, usize)]) -> Option<Vec<usize>> {
    let adj = adjacency(n, edges, true);
    let mut indegree = vec![0usize; n];
    for &(_, to) in edges { indegree[to] += 1; }
    let mut queue: VecDeque<usize> = (0..n).filter(|&u| indegree[u] == 0).collect();
    let mut order = Vec::with_capacity(n);
    while let Some(u) = queue.pop_front() {
        order.push(u);
        for &v in &adj[u] {
            indegree[v] -= 1;
            if indegree[v] == 0 { queue.push_back(v); }
        }
    }
    (order.len() == n).then_some(order)     // None = a cycle: some nodes never reached in-degree 0
}
```

```text
== 4. topological sort (Kahn) ==
  DAG order:   Some([0, 1, 2, 3, 4])
  with a cycle 3 -> 1: None
```

**What just happened:** in the first graph (`0→1, 0→2, 1→3, 2→3, 3→4`) only node 0 starts with in-degree 0; removing it frees 1 and 2, then 3, then 4. In the second graph, nodes 1 and 3 point at each other, so neither ever reaches in-degree 0, only 0 is output, and `topo_sort` returns `None`. Many valid orders can exist (here `[0, 2, 1, 3, 4]` is valid too); tests should check the **ordering property**, not one specific sequence. `indegree[v] -= 1` cannot underflow: `v` is only reached through an edge that was counted.

## 5. Dijkstra's algorithm

BFS counts edges. When edges have **weights**, the shortest path by weight can use more edges, and you need **Dijkstra's algorithm** (non-negative weights only; with negative weights use Bellman-Ford, which is not covered here). Idea: keep the best known distance to each node; repeatedly settle the unsettled node with the smallest distance, using a min-heap, and relax its outgoing edges. [Lesson 08](08_heaps_and_priority_queues.md) previewed it; here it is in full.

`BinaryHeap` is a max-heap, so wrap entries in `Reverse` to pop the smallest first, and put the distance **first** in the tuple, because tuples compare field by field:

```rust
fn dijkstra(adj: &[Vec<(usize, i64)>], src: usize) -> Vec<Option<i64>> {
    let mut dist: Vec<Option<i64>> = vec![None; adj.len()];
    let mut heap = BinaryHeap::new();
    dist[src] = Some(0);
    heap.push(Reverse((0i64, src)));
    while let Some(Reverse((d, u))) = heap.pop() {
        if dist[u].is_some_and(|best| d > best) {
            continue;                                   // a stale entry: a shorter way to u was found after this push
        }
        for &(v, w) in &adj[u] {
            let nd = d + w;
            if dist[v].is_none_or(|best| nd < best) {   // a better way to v
                dist[v] = Some(nd);
                heap.push(Reverse((nd, v)));
            }
        }
    }
    dist
}
```

```text
== 5. Dijkstra ==
  (skipped 2 stale heap entries)
  distances from 0: [Some(0), Some(3), Some(1), Some(4), Some(7)]
```

(The example version also counts the skipped entries; the line above is its extra output.) **What just happened:** from node 0, the direct edge to node 1 costs 4, but `0 → 2 → 1` costs 1 + 2 = 3, so the first (4) entry for node 1 in the heap became stale when the cheaper one was found; the heap cannot update an entry in place, so Rust's idiom is **lazy deletion**: push the improved distance as a new entry and skip the old one when it pops (`d > best`). Node 3 is at `3 + 1 = 4`, node 4 at `4 + 3 = 7`. Two skipped entries: the old node-1 entry (4) and the old node-3 entry via 2 (6). Distances use `i64`, so the sums of many `i32` weights cannot overflow; `Option` marks unreachable nodes (LeetCode 743 returns `-1` for those).

Complexity: each edge relaxation pushes at most once, so the heap holds at most E entries; total O((V + E) log E), which is O((V + E) log V). Using `f64` weights needs a wrapper with `total_cmp` (lesson 08 §floats), because `f64` is not `Ord`.

## 6. Union-find (disjoint sets)

Sometimes you do not need paths, only **"are a and b connected?"**, while edges arrive one by one. **Union-find** keeps a forest where each set is a tree and the root represents the set. `find(x)` walks up to the root; `union(a, b)` hangs one root under the other. Two optimisations make it nearly O(1): **union by size** (the smaller tree goes under the bigger one, so trees stay shallow) and **path compression** (after `find`, every node on the path points straight at the root).

```rust
struct UnionFind { parent: Vec<usize>, size: Vec<usize>, components: usize }

impl UnionFind {
    fn new(n: usize) -> Self {
        UnionFind { parent: (0..n).collect(), size: vec![1; n], components: n }
    }

    fn find(&mut self, x: usize) -> usize {
        let mut root = x;
        while self.parent[root] != root { root = self.parent[root]; }
        let mut cur = x;
        while self.parent[cur] != root {         // second pass: re-point the whole path at the root
            let next = self.parent[cur];
            self.parent[cur] = root;
            cur = next;
        }
        root
    }

    fn union(&mut self, a: usize, b: usize) -> bool {
        let (mut ra, mut rb) = (self.find(a), self.find(b));
        if ra == rb { return false; }            // already connected: a cycle if this was an edge
        if self.size[ra] < self.size[rb] { std::mem::swap(&mut ra, &mut rb); }
        self.parent[rb] = ra;                    // the smaller tree goes under the bigger
        self.size[ra] += self.size[rb];
        self.components -= 1;
        true
    }
}
```

`find` takes `&mut self` because compression **writes**: this is the first operation in this track where a "read" mutates, and it is why a union-find is usually a struct, not a free function (a `find` that only reads would be correct but slower). The loop form avoids recursion, so a 10⁵-long chain cannot overflow the stack.

```text
== 6. union-find ==
  components after 7 unions: 1
  union(1, 7) again: false
  depths before find: [0, 1, 1, 2, 1, 2, 1, 1]
  depths after find:  [0, 1, 1, 1, 1, 1, 1, 1]
  100000 chained unions: deepest node has depth 1
```

**What just happened:** eight singletons and seven successful unions leave one component; the eighth call, `union(1, 7)`, finds both nodes already together and returns `false`. Before the extra `find` calls, nodes 3 and 5 sit at depth 2 (their set's root was later hung under another root). Node 7 was at depth 3 until the `union(1, 7)` call itself compressed its path, which is why it already shows depth 1: **`find` repairs the path as a side effect**. After one `find` on every node they all point directly at the root (depth 1). The last line chains 100 000 nodes one by one: union by size always hangs the new singleton under the big tree, so the deepest node is at depth 1 and even the first `find` is cheap. The return value of `union` solves **cycle detection in an undirected graph**: the first edge for which it returns `false` closes a cycle (LeetCode 684, exercise 6).

## 7. The arena pattern

Lessons 09 and 10 met it already; here is the pattern stated once. Whenever a structure has nodes that point at each other (graphs, doubly linked lists, trees with parent links, an LRU cache), store the nodes in a `Vec` and let them refer to each other by **index**. A typed index makes the code readable and stops you passing a node number where an edge number is expected:

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct NodeId(usize);

struct Edge { to: NodeId, weight: i64 }

struct ArenaGraph<N> { labels: Vec<N>, out: Vec<Vec<Edge>> }

impl<N> ArenaGraph<N> {
    fn add_node(&mut self, label: N) -> NodeId {
        self.labels.push(label);
        self.out.push(Vec::new());
        NodeId(self.labels.len() - 1)        // the id is the position: no search, no hashing
    }
    fn add_edge(&mut self, from: NodeId, to: NodeId, weight: i64) {
        self.out[from.0].push(Edge { to, weight });
    }
}
```

```text
== 7. an arena graph ==
  out-edges of a: ["b(4)", "c(1)"]
  size of NodeId = 8 bytes, of Edge = 16 bytes
```

**What just happened:** `add_node` returns the new node's position as a `NodeId`, and an edge stores only the target id and the weight (16 bytes). Nothing owns anything else: the graph owns two `Vec`s, and cycles, self-loops and parallel edges all work because an edge is just a number. Compared with `Rc<RefCell<Node>>` the arena has no reference counts, no run-time borrow checks, no leaks from cycles, one allocation per `Vec` instead of one per node, and contiguous memory. Its costs: an id is only meaningful for the arena that issued it, and removing a node either invalidates ids or needs a tombstone (a "deleted" marker) or a free list. The compiler cannot tell you that you used a stale or foreign id; that is the arena's one real hazard.

## 8. `petgraph` compared with your std versions

`petgraph` is the standard graph crate. It is an arena at heart: `Graph<N, E>` keeps nodes and edges in `Vec`s and hands out `NodeIndex` / `EdgeIndex` values, exactly like section 7. It adds many algorithms. It is **not** available on LeetCode, so use it for real programs and for checking your own code. This lesson's example depends on it (`petgraph = "0.8.3"` in the `examples` crate, as of November 2026):

```rust
let mut pg: DiGraph<&str, i64> = DiGraph::new();
let nodes: Vec<NodeIndex> = ["a", "b", "c", "d", "e"].iter().map(|&n| pg.add_node(n)).collect();
for (u, row) in weighted.iter().enumerate() {
    for &(v, w) in row { pg.add_edge(nodes[u], nodes[v], w); }
}
let scores = petgraph::algo::dijkstra(&pg, nodes[0], None, |e| *e.weight());   // HashMap<NodeIndex, i64>
let order = petgraph::algo::toposort(&dag, None);                               // Result<Vec<NodeIndex>, Cycle<NodeIndex>>
```

```text
== 8. petgraph (a crate: compiled here, not available on LeetCode) ==
  petgraph dijkstra: [("a", 0), ("b", 3), ("c", 1), ("d", 4), ("e", 7)]
  (skipped 2 stale heap entries)
  identical to our distances: true
  petgraph toposort: ["a", "c", "b", "d", "e"]
  with a cycle: Err(Cycle) at node "d"
  connected components of an undirected graph: 2
```

**What just happened:** `petgraph`'s `dijkstra` returned the same distances as ours (the example asserts every entry; the "skipped" line is printed by our own run being compared). Differences worth noticing: it returns a `HashMap<NodeIndex, i64>` that **omits unreachable nodes**, where ours returns `Option` per node; the third argument is an optional goal to stop early; and the weights come from a closure. Its `toposort` returned `a, c, b, d, e` where our Kahn returned `a, b, c, d, e`: **both are valid**, because the graph has two correct orders, and the library uses a DFS-based method rather than a queue. When a cycle exists, `toposort` returns `Err(Cycle)` that carries one node on the cycle (the exact node is an implementation detail; do not depend on it). The practical rule: in interviews and on LeetCode write the std version (the 15 lines above); in production, reach for `petgraph` rather than maintaining your own.

## Visualize it

```mermaid
flowchart TD
    Q["What do you need from the graph?"] --> A{"Edges have weights?"}
    A -- "yes, all non-negative" --> D["Dijkstra:<br/>BinaryHeap of Reverse (dist, node)"]
    A -- "no" --> B{"What is the question?"}
    B -- "fewest steps from a source" --> BFS["BFS with VecDeque"]
    B -- "dependency order or a cycle<br/>in a directed graph" --> K["Kahn: in-degrees plus a queue"]
    B -- "are a and b connected?<br/>edges arrive one by one" --> U["Union-find"]
    B -- "reachability, components,<br/>exploring every path" --> DFS["DFS with an explicit stack"]
```

```text
Grid BFS from (0,0), 4 directions, '#' = wall, numbers = distance in steps

  0 1 2 #          row 0:  (0,0)=0  (0,1)=1  (0,2)=2  wall
  1 # 3 4          row 1:  (1,0)=1  wall     (1,2)=3  (1,3)=4
  2 3 4 5          row 2:  (2,0)=2  (2,1)=3  (2,2)=4  (2,3)=5

queue by rounds:   [(0,0)] -> [(0,1),(1,0)] -> [(0,2),(2,0)] -> [(1,2),(2,1)] -> [(1,3),(2,2)] -> [(2,3)]
```

**Reading the plot:** the flowchart is the decision procedure: weights and non-negativity pick Dijkstra, the shape of the question picks the rest. In the grid, BFS fills the board in rings: every cell in one round has the same distance, and each round is exactly the queue's contents at that moment. Cell `(1,2)` is reached from `(0,2)` after the walls make the route through `(1,1)` impossible, and the final cell `(2,3)` is 5 steps away. The first time BFS reaches a cell is the shortest way to it, so a `dist == 0` ("not reached") check doubles as the seen flag.

## Common mistakes

- **`r - 1` on a `usize` row.** Panics in debug (wraps in release) when `r` is 0. Use `checked_add_signed` or `checked_sub`, and check the upper bound separately.
- **Casting to `isize` and back with `as usize`.** A negative result wraps to a huge number; it only works if you also bounds-check. Prefer `checked_add_signed`.
- **Marking a node visited too late in BFS.** If you mark on pop, the same node can be queued many times: correct but slow, and on grids it explodes. Mark when you push.
- **Recursive DFS on large inputs.** A 10⁵-deep path overflows the stack and aborts. Use an explicit `Vec` stack.
- **Dijkstra with negative weights.** It silently gives wrong answers. Check the constraints; use Bellman-Ford if negatives are allowed.
- **Putting the node before the distance in the heap tuple.** `Reverse((node, dist))` orders by node first. Distance goes first.
- **Using `i32` distances.** A path of many `i32` weights overflows. Use `i64`, and `Option` (or a large sentinel such as `i64::MAX / 2`) for infinity: adding to `i64::MAX` overflows.
- **Not skipping stale heap entries.** Without `if d > dist[u] { continue }` the algorithm is still correct but may be far slower on dense graphs.
- **Testing a topological sort against one exact sequence.** Several orders can be valid: check that every edge goes forward.
- **A `find` without path compression, or a `union` without a size rule.** A chain makes `find` O(n) and the whole algorithm quadratic.
- **Confusing node numbering.** LeetCode problems number nodes from 1 in some inputs (`times[i] = [u, v, w]` in 743) and from 0 in others; subtract 1 once when building the list.
- **Looping over `adj[u]` while pushing into `adj`.** E0502. Collect the new edges in a temporary `Vec`, then apply them.

## Interview corner

**Q1. How would you represent a graph in Rust, and why not `Rc<RefCell<Node>>`?**

<details><summary>Answer</summary>

Number the nodes `0..n` and use an adjacency list `Vec<Vec<usize>>` (or `Vec<Vec<(usize, i64)>>` with weights). Nodes name each other by index, so there is no ownership puzzle, no reference counts, no run-time borrow panics, no leaks from cycles, and the data is contiguous. `Rc<RefCell<Node>>` makes every access a counted, checked indirection and leaks on cycles unless you use `Weak`. For labelled nodes keep a `HashMap<Label, usize>` once and work with numbers afterwards.
</details>

**Q2. BFS or DFS: how do you choose, and how do you write each without recursion?**

<details><summary>Answer</summary>

BFS (a `VecDeque`) finds the fewest edges in an unweighted graph and explores level by level. DFS (a `Vec` used as a stack) suits reachability, components, cycle detection and exhaustive search. Both are O(V + E). Write DFS with an explicit stack because Rust has no recursion-depth exception: a deep recursion overflows the stack and aborts the process. In both, mark a node seen when you push it (BFS) so it enters the structure once.
</details>

**Q3. How do you move around a grid without underflowing a `usize`?**

<details><summary>Answer</summary>

Keep a direction array of `(isize, isize)` and compute each neighbour with `r.checked_add_signed(dr)?` and `c.checked_add_signed(dc)?`, which return `None` instead of going below 0, then compare with `rows` and `cols` for the upper bound. Plain `r - 1` panics in debug builds and wraps in release; `r as isize + dr` needs a cast back that wraps silently if the value is negative. Wrapping the logic in a `grid_neighbours` iterator keeps every algorithm free of index arithmetic.
</details>

**Q4. Explain Kahn's algorithm and how it detects a cycle.**

<details><summary>Answer</summary>

Compute each node's in-degree. Queue every node with in-degree 0. Pop a node, append it to the order, and decrement the in-degree of each neighbour, queueing the ones that reach 0. If the final order has fewer than n nodes, some nodes were never freed: they lie on or behind a cycle, so there is no topological order. O(V + E). The order is not unique, so tests must check the edge property, not a fixed sequence.
</details>

**Q5. Implement Dijkstra with `BinaryHeap`. Why `Reverse`, and what are stale entries?**

<details><summary>Answer</summary>

`BinaryHeap` pops the largest item, so push `Reverse((dist, node))` to pop the smallest distance first (the distance must be the first tuple field). `BinaryHeap` has no decrease-key, so when a shorter path to a node is found you push a new entry and leave the old one in the heap; when an old entry pops with `d > dist[node]`, skip it. O((V + E) log V). Requires non-negative weights; use `i64` for the sums and `Option<i64>` for unreachable.
</details>

**Q6. What is union-find, what are its two optimisations, and what does it cost?**

<details><summary>Answer</summary>

A forest of trees, one per set, with the root as representative. `find` walks to the root; `union` links two roots. Union by size attaches the smaller tree under the larger, keeping depth at O(log n); path compression re-points every node on a `find` path at the root. Together each operation is amortised O(α(n)), the inverse Ackermann function, below 5 for any practical n. It answers connectivity and counts components online as edges arrive, and `union` returning `false` detects the edge that closes a cycle in an undirected graph. It cannot split a set (no deletions).
</details>

**Q7. What is the arena pattern and what are its hazards?**

<details><summary>Answer</summary>

Store all nodes in a `Vec` and refer to them by `usize` (or a newtype like `NodeId`) instead of by reference or `Rc`. It removes per-node allocation and the ownership puzzle of cyclic structures, makes parent links trivial and drops in one go. Hazards: an index is only valid for its own arena and the compiler cannot detect a stale or foreign one (after removing or recycling a slot); and you cannot hold two `&mut` elements of the `Vec` at once (copy values out, keep indices, or `split_at_mut`).
</details>

## Exercises

Open `09-rust/code/exercises/src/ds_graphs.rs`, replace each `todo!()`, then run `cargo test -p exercises ds_graphs` (from `09-rust/code`) until all seven tests pass. Reference solutions: `09-rust/code/solutions/src/ds_graphs.rs`. The module provides `DIRS4`, `DIRS8` and the `grid_neighbours` helper from section 2, so you can focus on the algorithms.

### Exercise 1 — Number of Islands (medium)

`Solution::num_islands(grid: Vec<Vec<char>>) -> i32` ([LeetCode 200](https://leetcode.com/problems/number-of-islands/), Medium): count the groups of `'1'` cells connected up, down, left or right.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn num_islands(grid: Vec<Vec<char>>) -> i32 {
        let (rows, cols) = (grid.len(), grid.first().map_or(0, |row| row.len()));
        let mut seen = vec![vec![false; cols]; rows];
        let mut islands = 0;
        for r in 0..rows {
            for c in 0..cols {
                if grid[r][c] != '1' || seen[r][c] {
                    continue;
                }
                islands += 1; // an unseen land cell starts a new island
                seen[r][c] = true;
                let mut stack = vec![(r, c)];
                while let Some((cr, cc)) = stack.pop() {
                    for (nr, nc) in grid_neighbours(cr, cc, rows, cols, &DIRS4) {
                        if grid[nr][nc] == '1' && !seen[nr][nc] {
                            seen[nr][nc] = true; // mark when pushed, so a cell is pushed once
                            stack.push((nr, nc));
                        }
                    }
                }
            }
        }
        islands
    }
}
```
Scan every cell; an unseen land cell starts a new island, and a stack-based DFS marks the whole island seen. Cells are marked when pushed, so each is pushed once. O(rows × cols).
</details>

### Exercise 2 — Shortest Path in Binary Matrix (medium)

`Solution::shortest_path_binary_matrix(grid: Vec<Vec<i32>>) -> i32` ([LeetCode 1091](https://leetcode.com/problems/shortest-path-in-binary-matrix/), Medium): the length (in cells) of the shortest clear path (`0` cells, 8 directions) from the top-left to the bottom-right cell, or `-1`.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn shortest_path_binary_matrix(grid: Vec<Vec<i32>>) -> i32 {
        let n = grid.len();
        if n == 0 || grid[0][0] == 1 || grid[n - 1][n - 1] == 1 {
            return -1;
        }
        let mut dist = vec![vec![0i32; n]; n]; // 0 = not reached yet
        dist[0][0] = 1;
        let mut queue = VecDeque::from([(0usize, 0usize)]);
        while let Some((r, c)) = queue.pop_front() {
            if (r, c) == (n - 1, n - 1) {
                return dist[r][c];
            }
            for (nr, nc) in grid_neighbours(r, c, n, n, &DIRS8) {
                if grid[nr][nc] == 0 && dist[nr][nc] == 0 {
                    dist[nr][nc] = dist[r][c] + 1;
                    queue.push_back((nr, nc));
                }
            }
        }
        -1
    }
}
```
BFS over `DIRS8`; the first time the target is reached is the shortest path. `dist` is both the distance and the seen flag (`0` means not reached, the start has distance 1). A blocked start or end returns `-1` immediately.
</details>

### Exercise 3 — Course Schedule (medium)

`topo_sort(n, edges) -> Option<Vec<usize>>` (Kahn's algorithm, section 4) and `Solution::can_finish(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> bool` ([LeetCode 207](https://leetcode.com/problems/course-schedule/), Medium). Each prerequisite `[a, b]` means "take `b` before `a`".

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn topo_sort(n: usize, edges: &[(usize, usize)]) -> Option<Vec<usize>> {
        let mut adj = vec![Vec::new(); n];
        let mut indegree = vec![0usize; n];
        for &(from, to) in edges {
            adj[from].push(to);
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
        (order.len() == n).then_some(order) // fewer than n nodes sorted means a cycle blocked the rest
    }

    pub fn can_finish(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> bool {
        let edges: Vec<(usize, usize)> = prerequisites
            .iter()
            .map(|p| (p[1] as usize, p[0] as usize)) // [course, needs] gives the edge needs -> course
            .collect();
        topo_sort(num_courses as usize, &edges).is_some()
    }
}
```
`topo_sort` returns `None` when fewer than `n` nodes were output. `can_finish` turns each `[course, needs]` pair into the edge `needs → course` (the direction is where mistakes happen) and asks whether an order exists.
</details>

### Exercise 4 — Network Delay Time (medium)

`dijkstra(adj, src) -> Vec<Option<i64>>` and `Solution::network_delay_time(times: Vec<Vec<i32>>, n: i32, k: i32) -> i32` ([LeetCode 743](https://leetcode.com/problems/network-delay-time/), Medium): `times[i] = [from, to, weight]` with nodes numbered from 1; return the time for a signal sent from `k` to reach all `n` nodes, or `-1`.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn dijkstra(adj: &[Vec<(usize, i64)>], src: usize) -> Vec<Option<i64>> {
        let mut dist: Vec<Option<i64>> = vec![None; adj.len()];
        let mut heap = BinaryHeap::new();
        dist[src] = Some(0);
        heap.push(Reverse((0i64, src)));
        while let Some(Reverse((d, u))) = heap.pop() {
            if dist[u].is_some_and(|best| d > best) {
                continue; // a stale entry: a shorter way to u was found after this push
            }
            for &(v, w) in &adj[u] {
                let nd = d + w;
                if dist[v].is_none_or(|best| nd < best) {
                    dist[v] = Some(nd);
                    heap.push(Reverse((nd, v)));
                }
            }
        }
        dist
    }

    pub fn network_delay_time(times: Vec<Vec<i32>>, n: i32, k: i32) -> i32 {
        let mut adj = vec![Vec::new(); n as usize];
        for t in &times {
            adj[(t[0] - 1) as usize].push(((t[1] - 1) as usize, t[2] as i64));
        }
        let dist = dijkstra(&adj, (k - 1) as usize);
        let mut worst = 0;
        for d in dist {
            match d {
                Some(d) => worst = worst.max(d),
                None => return -1, // someone is never reached
            }
        }
        worst as i32
    }
}
```
Build the adjacency list with 0-based ids, run Dijkstra, and take the largest distance; one unreachable node (`None`) makes the answer `-1`. The heap holds `Reverse((dist, node))` entries and stale ones are skipped.
</details>

### Exercise 5 — Union-find (medium)

`UnionFind` ([section 6](#6-union-find-disjoint-sets)): `new(n)`, `find(x)` with path compression, `union(a, b) -> bool` by size, `components()` and `set_size(x)`. The stub keeps `components`.

<details><summary>Solution</summary>

```rust
/// Disjoint-set union with path compression and union by size.
pub struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
    components: usize,
}

impl UnionFind {
    pub fn new(n: usize) -> Self {
        UnionFind {
            parent: (0..n).collect(),
            size: vec![1; n],
            components: n,
        }
    }

    /// The representative of `x`'s set; every node on the way is re-pointed at it.
    pub fn find(&mut self, x: usize) -> usize {
        let mut root = x;
        while self.parent[root] != root {
            root = self.parent[root];
        }
        let mut cur = x;
        while self.parent[cur] != root {
            let next = self.parent[cur];
            self.parent[cur] = root; // path compression
            cur = next;
        }
        root
    }

    /// Merge the sets of `a` and `b`; `false` when they were already one set.
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let (mut ra, mut rb) = (self.find(a), self.find(b));
        if ra == rb {
            return false;
        }
        if self.size[ra] < self.size[rb] {
            std::mem::swap(&mut ra, &mut rb); // the bigger tree stays on top
        }
        self.parent[rb] = ra;
        self.size[ra] += self.size[rb];
        self.components -= 1;
        true
    }

    /// Number of separate sets.
    pub fn components(&self) -> usize {
        self.components
    }

    /// Size of the set that contains `x`.
    pub fn set_size(&mut self, x: usize) -> usize {
        let root = self.find(x);
        self.size[root]
    }
}
```
`find` runs two passes (find the root, then re-point the path), `union` swaps the roots so the bigger set stays on top and returns `false` when both were already connected. The test chains 100 000 unions, which would be slow without the two optimisations.
</details>

### Exercise 6 — Redundant Connection (medium)

`Solution::find_redundant_connection(edges: Vec<Vec<i32>>) -> Vec<i32>` ([LeetCode 684](https://leetcode.com/problems/redundant-connection/), Medium): a tree with one extra edge is given as `n` edges over nodes `1..=n`; return the edge to remove (if several, the one that appears last).

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn find_redundant_connection(edges: Vec<Vec<i32>>) -> Vec<i32> {
        let mut uf = UnionFind::new(edges.len() + 1);
        for e in &edges {
            if !uf.union(e[0] as usize, e[1] as usize) {
                return e.clone(); // both ends already connected: this edge closes a cycle
            }
        }
        Vec::new()
    }
}
```
Feed the edges to a `UnionFind` of size `n + 1` (node 0 is unused). The first edge whose `union` returns `false` connects two nodes that were already connected, so it closes the cycle.
</details>

## Recap

- Number the nodes and use `Vec<Vec<usize>>` (or `Vec<Vec<(usize, i64)>>`): indices need no `Rc`, no `RefCell` and no lifetimes. Edge lists feed union-find and sorting; matrices only for dense graphs.
- A grid is an implicit graph: a direction array plus `checked_add_signed` and a bounds check gives neighbours without `usize` underflow.
- BFS (`VecDeque`) gives fewest edges and doubles `dist` as the seen flag; DFS uses an explicit `Vec` stack because deep recursion aborts.
- Kahn's algorithm sorts a DAG by in-degree and reports a cycle when fewer than n nodes come out; test the edge property, not one order.
- Dijkstra: `BinaryHeap<Reverse<(dist, node)>>`, lazy deletion of stale entries, `i64` sums, non-negative weights only.
- Union-find with path compression and union by size is almost O(1); `union` returning `false` detects a cycle.
- The arena pattern (nodes in a `Vec`, ids as `usize` or a newtype) is the answer to pointer-heavy structures; `petgraph` is that pattern as a library, and not available on LeetCode.

## Go deeper

- [petgraph documentation](https://docs.rs/petgraph/0.8.3/petgraph/) — `Graph`, `StableGraph`, `GraphMap` and the algorithms module (`dijkstra`, `toposort`, `connected_components`, `astar`, `min_spanning_tree`).
- [std docs — `usize::checked_add_signed`](https://doc.rust-lang.org/std/primitive.usize.html#method.checked_add_signed) — the method that makes grid neighbours safe.
- [std docs — `std::collections::BinaryHeap`](https://doc.rust-lang.org/std/collections/struct.BinaryHeap.html) — the heap behind Dijkstra, including the note on using `Reverse`.
- [Algorithms (Jeff Erickson, free book)](https://jeffe.cs.illinois.edu/teaching/algorithms/) — chapters on graph traversal, topological sort, shortest paths and minimum spanning trees.
- [CP-Algorithms — Disjoint Set Union](https://cp-algorithms.com/data_structures/disjoint_set_union.html) — path compression, union by size and rank, and the complexity analysis.
- [Learn Rust With Entirely Too Many Linked Lists](https://rust-unofficial.github.io/too-many-lists/) — why pointer-heavy structures are hard in Rust, the background for the arena pattern.
- LeetCode, practise in this order: [Number of Islands](https://leetcode.com/problems/number-of-islands/) (Medium) · [Flood Fill](https://leetcode.com/problems/flood-fill/) (Easy) · [Shortest Path in Binary Matrix](https://leetcode.com/problems/shortest-path-in-binary-matrix/) (Medium) · [Course Schedule](https://leetcode.com/problems/course-schedule/) (Medium) · [Network Delay Time](https://leetcode.com/problems/network-delay-time/) (Medium) · [Redundant Connection](https://leetcode.com/problems/redundant-connection/) (Medium) · [Number of Provinces](https://leetcode.com/problems/number-of-provinces/) (Medium)

**Next:** [lesson 12 — Advanced structures for DSA](12_advanced_structures_for_dsa.md).
