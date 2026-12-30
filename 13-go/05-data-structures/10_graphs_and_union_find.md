# Graphs and union-find — slices of slices, two walks and a few well-known algorithms

**13 · Go › Data structures · Lesson 10** · ~80 min · Level: Core · Prerequisites: [Heaps and priority queues](07_heaps_and_priority_queues.md), [Trees and tries](09_trees_and_tries.md), [Rust graphs](../../09-rust/05-data-structures/11_graphs_union_find_and_arenas.md) · updated: 2026-12-31

> **Run the example** (from `13-go/code`): `go run ./examples/d10...` · benchmarks: `go test -bench . -benchmem ./examples/d10...`
> **Check your exercises:** `go test ./exercises/d10...`, one exercise only: `go test ./exercises/d10... -run TestCanFinish` · solutions in `code/solutions/d10_graphs_and_union_find/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Turn a list of edges into an adjacency list, `[][]int` or `[][]road`.
- Write breadth-first and depth-first search from memory, and say which one gives shortest ways.
- Walk through a grid with an array of directions.
- Bring tasks with dependencies into an order, and detect cycles.
- Find shortest ways with Dijkstra's algorithm and `container/heap`.
- Write union-find in 25 lines and know which questions it answers.

## Big picture

A graph is a set of things (**nodes**) with connections (**edges**): towns and roads, web pages and links, courses and their prerequisites, cells of a grid and their neighbours. A tree is a graph without cycles. So this lesson has one new problem compared with [the last one](09_trees_and_tries.md): **you may come back to a place where you've already been.** Everything else follows from remembering what you've seen.

Picture yourself looking for the exit of a building with a piece of chalk. You mark each room that you enter. If you always finish the nearest unmarked rooms first, you search breadth first, and you find the exit that's the fewest rooms away. If you follow one corridor to its end before you try the next, you search depth first. You find *an* exit, not necessarily the nearest one.

| Question | Tool | Cost |
|---|---|---|
| Can I get from A to B? Which parts are connected? | breadth or depth first | O(V + E) |
| Fewest steps from A to B | breadth first | O(V + E) |
| Shortest way with different lengths | Dijkstra with a heap | O(E log V) |
| Order of tasks with dependencies | topological order | O(V + E) |
| Are these two connected, while edges keep coming? | union-find | nearly O(1) per question |

V is the number of nodes, E the number of edges.

## 1. Storing a graph

LeetCode usually gives you a number of nodes and a list of edges. An algorithm needs the opposite view: "who are the neighbours of this node?" The **adjacency list** answers that, and in Go it's a slice of slices:

```go
type road struct{ to, km int }

// build makes an adjacency list. Every road goes both ways.
func build(n int, roads [][3]int) [][]road {
	graph := make([][]road, n)
	for _, r := range roads {
		a, b, km := r[0], r[1], r[2]
		graph[a] = append(graph[a], road{b, km})
		graph[b] = append(graph[b], road{a, km})
	}
	return graph
}
```

This small map with the towns A to F (the numbers 0 to 5) is the example for the whole lesson:

```mermaid
flowchart LR
    A(("A")) ---|"4"| B(("B"))
    A ---|"1"| C(("C"))
    C ---|"2"| B
    B ---|"5"| D(("D"))
    C ---|"8"| D
    D ---|"3"| E(("E"))
    F(("F"))
```

```text
A: [{1 4} {2 1}]
B: [{0 4} {2 2} {3 5}]
C: [{0 1} {1 2} {3 8}]
D: [{1 5} {2 8} {4 3}]
E: [{3 3}]
F: []
```

**What just happened:** `make([][]road, n)` creates `n` nil slices, and `append` works on nil. So you don't initialise anything, and a town without roads is simply an empty list. For a directed graph, leave out the second `append`. Without lengths, `[][]int` is enough.

If the nodes have names and not numbers, you can use `map[string][]string`. For larger graphs, give each name a number first and keep using slices. Section 4 shows what that's worth.

## 2. Breadth first

```go
// steps returns the number of roads from start to every town, or -1.
func steps(graph [][]road, start int) []int {
	dist := slices.Repeat([]int{-1}, len(graph))
	dist[start] = 0
	queue := []int{start}
	for len(queue) > 0 {
		town := queue[0]
		queue = queue[1:]
		for _, r := range graph[town] {
			if dist[r.to] == -1 { // never seen
				dist[r.to] = dist[town] + 1
				queue = append(queue, r.to)
			}
		}
	}
	return dist
}
```

```text
roads from A: [0 1 1 2 3 -1]
```

**What just happened:** the queue first holds A, then everything one road away, then everything two roads away. So the first time you see a town, you've reached it with the fewest roads. F can't be reached and keeps its -1. (`slices.Repeat` builds a slice of equal values, since Go 1.23.)

**Mark a node when you put it into the queue, not when you take it out.** Otherwise several neighbours put the same town into the queue before its turn comes. The result stays correct, but on a dense graph the queue explodes.

`queue = queue[1:]` is fine here. The queue lives only as long as the function ([lesson 06](06_stacks_queues_and_deques.md) looks at the memory behind it).

## 3. Depth first

```go
// groups returns the connected parts of the graph.
func groups(graph [][]road) [][]int {
	seen := make([]bool, len(graph))
	var part []int
	var visit func(town int)
	visit = func(town int) {
		seen[town] = true
		part = append(part, town)
		for _, r := range graph[town] {
			if !seen[r.to] {
				visit(r.to)
			}
		}
	}
	var out [][]int
	for town := range graph {
		if !seen[town] {
			part = nil
			visit(town)
			out = append(out, part)
		}
	}
	return out
}
```

```text
parts: [[0 1 2 3 4] [5]]
```

**What just happened:** the outer loop starts a search in every town that no earlier search has reached. The number of starts is the number of connected parts, A to E and the lonely F. `part = nil` begins a new slice for each part. With `part = part[:0]` all results would share one array and overwrite each other.

The recursion may go as deep as the graph has nodes. In Go that's no problem for DSA inputs ([lesson 09](09_trees_and_tries.md), section 4). A Python solution for a large grid needs a stack of its own here.

## 4. A grid is a graph

Each cell is a node, and its neighbours are up, down, left and right. You don't build an adjacency list. You calculate the neighbours from an array of directions:

```go
type cell struct{ row, col int }

var directions = [4]cell{{-1, 0}, {1, 0}, {0, -1}, {0, 1}}
```

```go
for _, d := range directions {
	next := cell{c.row + d.row, c.col + d.col}
	if next.row < 0 || next.row == len(maze) || next.col < 0 || next.col == len(maze[0]) || maze[next.row][next.col] == '#' {
		continue
	}
	if _, seen := dist[next]; !seen {
		dist[next] = dist[c] + 1
		queue = append(queue, next)
	}
}
```

The maze `S.#E`, `..#.`, `#...`, `..#.` needs seven moves, and in `S#E` there's no way:

```text
7 -1
```

**What just happened:** this is the search of section 2, with other neighbours. First check that the cell is inside, then look at it. `||` stops at the first `true`, so `maze[…]` is never read with a bad index. In Go a negative index panics, so you get no wrong answer from the other end of the row, as you might in Python.

`dist` is a `map[cell]int`, because a struct of two integers can be a key. That's easy to read, and slow. The benchmark visits all cells of a 500 × 500 grid (best of five runs with `-cpu 1`, 31 December 2026, on the author's machine):

```text sample
BenchmarkSeenMap     50665868 ns/op    50496579 B/op    2095 allocs/op
BenchmarkSeenGrid     5351520 ns/op    22854880 B/op     532 allocs/op
BenchmarkSeenFlat     5076379 ns/op    22852832 B/op      33 allocs/op
```

**What the numbers show:** with a `[][]bool` instead of a map, the whole search was nine times as fast. One flat slice with the index `row*width + col` made hardly any difference on top of that. So: **if the nodes are numbers in a small range or cells of a grid, remember them in a slice.** Take a map for small inputs or unusual nodes. If you may change the grid, mark the cells in the grid itself and save the memory altogether (exercise 1).

## 5. Topological order

Some tasks have to wait for others. A **topological order** is a list in which every task comes after everything it depends on. Kahn's algorithm counts for each task how many predecessors are still open:

```go
func order(n int, before [][2]int) []int {
	next := make([][]int, n)
	open := make([]int, n) // how many predecessors are not done yet
	for _, p := range before {
		next[p[0]] = append(next[p[0]], p[1])
		open[p[1]]++
	}
	var ready []int
	for i, k := range open {
		if k == 0 {
			ready = append(ready, i)
		}
	}
	for i := 0; i < len(ready); i++ { // ready grows while we read it
		for _, j := range next[ready[i]] {
			if open[j]--; open[j] == 0 {
				ready = append(ready, j)
			}
		}
	}
	return ready
}
```

```text
download, write docs, compile, test, deploy, done
with a cycle: 2 of 5 tasks
```

**What just happened:** `download` and `write docs` wait for nobody and start. When a task is done, its successors have one open predecessor less, and whoever reaches zero is ready. `ready` is the queue and the result at the same time.

The loop must be written with an index. `for _, t := range ready` looks at the slice once, at the beginning, and never sees what you append later.

If the tasks form a cycle, none of them ever becomes ready, and the result is too short. So `len(order(…)) < n` is a complete test for cycles in a directed graph.

## 6. Cycles with depth first

Depth-first search can find cycles too, but **two states aren't enough.** If you meet a node that you've seen before, there are two possibilities. You've come back to a node that is still waiting for you: a cycle. Or you've reached a finished node by another route: harmless.

```go
const (
	unknown = iota
	active  // we are still below this node
	done
)
state := make([]int, len(next))
var visit func(n int) bool
visit = func(n int) bool {
	state[n] = active
	for _, m := range next[n] {
		if state[m] == active || state[m] == unknown && visit(m) {
			return true
		}
	}
	state[n] = done
	return false
}
```

```text
false true
```

**What just happened:** in the first graph, 0 leads to 1 and 2, and both lead to 3. Node 3 is met twice, but it's `done` the second time. In the second graph 0, 1 and 2 form a circle, and from 2 we come back to 0, which is still `active`. Exercise 3 is a program that mixes up the two.

For **undirected** graphs the test is different, because every edge leads back at once. There, union-find is the easiest way (section 8).

## 7. Shortest ways: Dijkstra

Breadth first counts roads. For kilometres you need Dijkstra's algorithm. The only change in the idea: the queue is a priority queue, so you always continue with the **nearest** town. `nearest` is a heap of entries with the five methods from [lesson 07](07_heaps_and_priority_queues.md):

```go
// distances returns the kilometres from start to every town, and for every town the one before it.
func distances(graph [][]road, start int) (dist, from []int) {
	dist = slices.Repeat([]int{unreachable}, len(graph))
	from = slices.Repeat([]int{-1}, len(graph))
	dist[start] = 0
	q := &nearest{{0, start}}
	for q.Len() > 0 {
		e := heap.Pop(q).(entry)
		if e.km > dist[e.town] {
			continue // an old entry: we know a shorter way
		}
		for _, r := range graph[e.town] {
			if km := e.km + r.km; km < dist[r.to] {
				dist[r.to], from[r.to] = km, e.town
				heap.Push(q, entry{km, r.to})
			}
		}
	}
	return dist, from
}
```

```text
[0 3 1 8 11] true
to B: ACB to E: ACBDE
```

**What just happened:** the direct road from A to B has 4 km, but the way through C has only 1 + 2 = 3. B was put into the queue twice, first with 4 and then with 3, and the entry with 4 was skipped later. `from` remembers the previous town. To print a way, follow `from` back from the goal and reverse the result.

`unreachable` is `math.MaxInt`. An addition to it would wrap around to a negative number, and negative looks very short. It can't happen here, because we only add to distances of towns that we've reached. If you're not sure, use `math.MaxInt / 2`.

Dijkstra relies on one condition: **no negative lengths.** When the nearest town leaves the queue, its distance is final, because every detour can only add to it. A negative road would break that. Then you need Bellman-Ford, which the [lesson on shortest paths](../../08-dsa/16_shortest_paths_and_mst.ipynb) explains.

## 8. Union-find

Union-find answers one question, "are these two in the same group?", and can do one thing, merge two groups. Each group is a small tree in which every node knows only its parent. The root represents the group.

```go
// Find returns the representative of x's group.
func (u *UnionFind) Find(x int) int {
	for u.parent[x] != x {
		u.parent[x] = u.parent[u.parent[x]] // skip one: the path gets shorter with every search
		x = u.parent[x]
	}
	return x
}

// Union merges the groups of a and b. It returns false if they were already in one group.
func (u *UnionFind) Union(a, b int) bool {
	a, b = u.Find(a), u.Find(b)
	if a == b {
		return false
	}
	if u.size[a] < u.size[b] {
		a, b = b, a
	}
	u.parent[b] = a // the smaller group goes below the larger one
	u.size[a] += u.size[b]
	u.groups--
	return true
}
```

```text
C-B closes a cycle
C-D closes a cycle
2 groups; A and E together: true A and F: false
```

**What just happened:** at first every town is its own parent. Each road merges two groups, unless both ends already have the same root. Then the road closes a cycle, and `Union` says `false`. Six towns minus four successful merges leave two groups.

Two small tricks keep the trees flat: the smaller group is hung below the larger one, and `Find` shortens the path on its way (**path compression**, here in the form called path halving). Together they make each operation practically constant. With only one of them it's still O(log n) on average.

Use union-find when edges arrive one after another, or when you only need to know *whether* two things are connected. It can't tell you the way between them, and it can't remove an edge.

## From Python and Rust

| Task | Python | Rust | Go |
|---|---|---|---|
| adjacency list | `defaultdict(list)` | `vec![vec![]; n]` | `make([][]int, n)` |
| add an edge | `g[a].append(b)` | `g[a].push(b)` | `g[a] = append(g[a], b)` |
| queue | `deque`, `popleft()` | `VecDeque`, `pop_front()` | `q[0]`, then `q = q[1:]` |
| set of cells | `set()` of tuples | `HashSet<(usize, usize)>` | `[][]bool` or `map[cell]bool` |
| neighbour up | `r - 1`, check for `< 0` | `r.checked_sub(1)` with `usize` | `r - 1`, check for `< 0` |
| deep recursion | raise the limit or use a stack | careful with the stack | fine |
| priority queue | `heapq` with tuples | `BinaryHeap<Reverse<…>>` | `container/heap` with a struct |
| "infinite" | `math.inf` | `u64::MAX`, `checked_add` | `math.MaxInt`, watch the addition |
| graph with pointers | objects | indexes into a `Vec` | pointers or indexes |

**The shift from Python.** The algorithms are the same, and only the containers are plainer. A slice does the work of `list`, `deque` and, with numbered nodes, also of `dict` and `set`. Because `append` accepts nil, you don't need a `defaultdict`. The heap is the only part that takes more lines.

**The shift from Rust.** In Rust you store graphs as indexes in a `Vec`, because nodes that point to each other have no clear owner. In Go you're free to use pointers. For DSA the indexes are still the better choice: they are easy to print and compare, and they can index a `seen` slice. The other relief is `int` as an index. `row - 1` may be -1 for a moment, and you check it afterwards. In Rust, `usize` would panic in a debug build or wrap around.

## Visualize it

```mermaid
flowchart TD
    A["A graph problem"] --> B{"what is the question?"}
    B -- "fewest steps" --> C["breadth first,<br/>queue"]
    B -- "shortest way,<br/>different lengths" --> D["Dijkstra,<br/>heap"]
    B -- "which parts,<br/>can I get there" --> E["depth first,<br/>recursion"]
    B -- "order, or cycle<br/>with directed edges" --> F["Kahn: count the<br/>open predecessors"]
    B -- "connected yet,<br/>edges keep coming" --> G["union-find"]
    C --> H{"several starts?"}
    H -- "yes" --> I["put all of them into<br/>the queue at the beginning"]
```

**Reading the diagram:** many problems don't mention a graph at all. "Change one letter per step", "turn one wheel of the lock", "rotten oranges infect their neighbours": find out what a node is and what an edge is, then read off the tool. The last box is a small trick with a large effect. For "how far is the nearest zero from every cell", start from all zeros together instead of searching once per cell (exercise 2).

## Common mistakes

- **Marking a node when it leaves the queue.** It may be in the queue many times. → Mark it at the moment you append it.
- **`for _, n := range queue` while appending to `queue`.** The loop sees only the first values. → `for i := 0; i < len(queue); i++`, or `for len(queue) > 0`.
- **Depth first for the fewest steps.** It finds a way, not the shortest. → Breadth first.
- **Adding an undirected edge once.** Half of the ways are missing. → Append in both directions.
- **One `seen` slice to find cycles in a directed graph.** Two routes to the same node look like a cycle. → Three states, or Kahn.
- **Nodes from 1 to n in a slice of length n.** Index n panics. → `make([][]int, n+1)`, and leave place 0 empty.
- **`math.MaxInt + 1`.** Wraps around to a negative number without an error. → Skip unreachable nodes, or use a smaller "infinite".
- **Comparing `parent[a] == parent[b]`.** Parents aren't roots. → `Find(a) == Find(b)`.
- **Running Dijkstra with negative lengths.** The result may be wrong, without any error. → Bellman-Ford.

## Interview corner

**Q1. Adjacency list or matrix?**

<details><summary>Answer</summary>

The list needs O(V + E) memory and gives you the neighbours directly, so it fits nearly all problems, which have few edges per node. A matrix needs O(V²) memory and answers "is there an edge from a to b?" in O(1). It's fine for dense or very small graphs, and Floyd-Warshall works on one.
</details>

**Q2. Why does breadth-first search give the shortest way when all edges count the same, and why not otherwise?**

<details><summary>Answer</summary>

The queue is ordered by distance: all nodes at distance d are processed before any node at distance d + 1. So the first visit is along a shortest way. With different lengths, a way with more edges can be shorter, and the order in the queue is no longer the order of distance. A priority queue restores that order, and this is Dijkstra's algorithm.
</details>

**Q3. What does Dijkstra cost with a binary heap that has no decrease-key?**

<details><summary>Answer</summary>

Every edge can push one entry, so the heap holds up to E entries, and each push and pop costs O(log E). That gives O(E log E), and since E is at most V², it's the same as O(E log V). Outdated entries are skipped when they come out.
</details>

**Q4. How do you detect a cycle in a directed graph? In an undirected one?**

<details><summary>Answer</summary>

Directed: Kahn's algorithm, there's a cycle if not all nodes come out. Or depth first with three states, a cycle exists if you meet a node that is still active. Undirected: union-find, an edge inside one group closes a cycle. Or depth first, where meeting a seen node that isn't the one you came from means a cycle.
</details>

**Q5. What makes union-find fast?**

<details><summary>Answer</summary>

Union by size or rank keeps the trees low, and path compression flattens them during each `Find`. Together, m operations on n items cost O(m α(n)), where α is the inverse Ackermann function, which is below 5 for any practical n. Without both, the tree can become a chain, and `Find` is O(n).
</details>

**Q6. When would you prefer union-find to a simple search?**

<details><summary>Answer</summary>

When edges are added over time and questions come in between, since a new search for each question costs O(V + E). Also in Kruskal's algorithm for the minimum spanning tree. If the graph is complete from the start and there's one question, a search is just as good and can also give you the way.
</details>

**Q7. A grid has a million cells. How do you store what you've seen?**

<details><summary>Answer</summary>

In a slice: `[]bool` with the index `row*width + col`, one allocation of 1 MB, or `[][]bool`. A `map[[2]int]bool` works too, but it hashes every cell. In this lesson's benchmark the map made the search about ten times slower. If changing the input is allowed, mark the cells there.
</details>

## Exercises

Open `code/exercises/d10_graphs_and_union_find/exercises.go`. Before each exercise, say aloud what the nodes are, what the edges are, and which question of the table in "Big picture" it is.

### Exercise 1 — islands (easy)

`numIslands(grid)` counts the groups of `'1'` cells that touch each other ([LeetCode 200](https://leetcode.com/problems/number-of-islands/), Medium). You may change the grid.

<details><summary>Solution</summary>

```go
func numIslands(grid [][]byte) int {
	var sink func(row, col int)
	sink = func(row, col int) {
		if row < 0 || row == len(grid) || col < 0 || col == len(grid[0]) || grid[row][col] != '1' {
			return
		}
		grid[row][col] = '0' // under water: nobody counts it again
		for _, d := range directions {
			sink(row+d.row, col+d.col)
		}
	}
	count := 0
	for row := range grid {
		for col := range grid[row] {
			if grid[row][col] == '1' {
				count++
				sink(row, col)
			}
		}
	}
	return count
}
```
The number of starts is the number of islands, as in section 3. All checks are at the start of `sink`, so the four calls need none. The grid holds bytes, so compare with `'1'` and not with `1`.
</details>

### Exercise 2 — the nearest zero (medium)

`updateMatrix(mat)` returns for each cell how many moves the nearest 0 is away ([LeetCode 542](https://leetcode.com/problems/01-matrix/), Medium). One search per cell would be too slow.

<details><summary>Solution</summary>

```go
func updateMatrix(mat [][]int) [][]int {
	dist := make([][]int, len(mat))
	var queue []cell
	for row := range mat {
		dist[row] = make([]int, len(mat[row]))
		for col, v := range mat[row] {
			if v == 0 {
				queue = append(queue, cell{row, col}) // all zeros start together
			} else {
				dist[row][col] = -1
			}
		}
	}
	for len(queue) > 0 {
		c := queue[0]
		queue = queue[1:]
		for _, d := range directions {
			row, col := c.row+d.row, c.col+d.col
			if row >= 0 && row < len(mat) && col >= 0 && col < len(mat[0]) && dist[row][col] == -1 {
				dist[row][col] = dist[c.row][c.col] + 1
				queue = append(queue, cell{row, col})
			}
		}
	}
	return dist
}
```
Imagine one extra node that is connected to all zeros. The search starts there. Each cell is reached first from its nearest zero, so everything is done after one pass, O(rows × columns).
</details>

### Exercise 3 — repair the course check (medium)

`canFinish(numCourses, prerequisites)` says whether you can take all courses ([LeetCode 207](https://leetcode.com/problems/course-schedule/), Medium). The code finds every real cycle, but it also reports cycles where there are none. Draw the case "two courses need the same one" from the test.

<details><summary>Solution</summary>

```go
const (
	unknown = iota
	active
	done
)
state := make([]int, numCourses)
var visit func(course int) bool
visit = func(course int) bool {
	if state[course] != unknown {
		return state[course] == done // active means: we came back to a course that waits for us
	}
	state[course] = active
	for _, other := range needs[course] {
		if !visit(other) {
			return false
		}
	}
	state[course] = done
	return true
}
```
`seen` couldn't tell "still in progress" from "finished". Course 0 is needed by 1 and 2, and the second visit was taken for a cycle. The loop at the end becomes simply `if !visit(course) { return false }`. Kahn's algorithm from section 5 is an equally good answer.
</details>

### Exercise 4 — the signal (medium)

A signal starts at node `k`, and `times` lists directed connections `[from, to, time]`. `networkDelayTime(times, n, k)` returns when the last of the `n` nodes has received it, or -1 ([LeetCode 743](https://leetcode.com/problems/network-delay-time/), Medium). The nodes have the numbers 1 to n.

<details><summary>Solution</summary>

```go
func networkDelayTime(times [][]int, n int, k int) int {
	graph := make([][]entry, n+1) // node 0 stays empty
	for _, t := range times {
		graph[t[0]] = append(graph[t[0]], entry{t[2], t[1]})
	}
	arrived := make([]bool, n+1)
	missing := n
	q := &queue{{0, k}}
	for q.Len() > 0 {
		e := heap.Pop(q).(entry)
		if arrived[e.node] {
			continue
		}
		arrived[e.node] = true
		if missing--; missing == 0 {
			return e.time // the last node
		}
		for _, next := range graph[e.node] {
			if !arrived[next.node] {
				heap.Push(q, entry{e.time + next.time, next.node})
			}
		}
	}
	return -1
}
```
`queue` is a heap of `entry{time, node}`, ordered by time. This variant of Dijkstra needs no list of distances: the first time a node leaves the heap, its time is final. Nodes come out in the order of time, so the last one gives the answer.
</details>

### Exercise 5 — the edge too many (medium)

A tree got one additional edge. `findRedundantConnection(edges)` returns the edge that closes the cycle. If several would do, it's the last one in the list ([LeetCode 684](https://leetcode.com/problems/redundant-connection/), Medium).

<details><summary>Solution</summary>

```go
func findRedundantConnection(edges [][]int) []int {
	parent := make([]int, len(edges)+1)
	for i := range parent {
		parent[i] = i
	}
	find := func(x int) int {
		for parent[x] != x {
			parent[x] = parent[parent[x]]
			x = parent[x]
		}
		return x
	}
	for _, e := range edges {
		a, b := find(e[0]), find(e[1])
		if a == b {
			return e // both ends were connected already
		}
		parent[a] = b
	}
	return nil
}
```
For one function, a slice and a closure are enough. No type is needed. `find` uses a loop, so `find := func…` works without a declaration before it. This short version leaves out the sizes, which is fine for a thousand nodes.
</details>

### Exercise 6 — from word to word (hard)

Change one letter per step, and use only words from the list. `ladderLength(beginWord, endWord, wordList)` returns the number of words on the shortest way, both ends included, or 0 ([LeetCode 127](https://leetcode.com/problems/word-ladder/), Hard). Comparing all pairs of words is slow. How do you get the neighbours of a word faster?

<details><summary>Solution</summary>

```go
func ladderLength(beginWord string, endWord string, wordList []string) int {
	unused := map[string]bool{}
	for _, w := range wordList {
		unused[w] = true
	}
	level := []string{beginWord}
	for length := 1; len(level) > 0; length++ {
		var next []string
		for _, word := range level {
			if word == endWord {
				return length
			}
			letters := []byte(word)
			for i, old := range letters {
				for c := byte('a'); c <= 'z'; c++ {
					letters[i] = c
					if unused[string(letters)] {
						w := string(letters)
						next = append(next, w)
						delete(unused, w)
					}
				}
				letters[i] = old
			}
		}
		level = next
	}
	return 0
}
```
A word with 5 letters has 5 × 25 possible neighbours, and a map lookup tells which of them exist. That's independent of the length of the list. Deleting a word from the set is the "chalk mark". A lookup with `m[string(bytes)]` doesn't allocate a string, the compiler has a special case for it.
</details>

## Recap

- Build an adjacency list with `make([][]int, n)` and `append`. For grids, calculate the neighbours from an array of directions.
- Breadth first uses a queue and finds the fewest steps. Mark nodes when you append them.
- Depth first is a recursive closure and finds connected parts. Go's stack copes with large graphs.
- With numbered nodes or cells, a slice remembers the visited ones several times faster than a map.
- Kahn's algorithm gives a topological order, and a result that's too short means there's a cycle.
- Dijkstra is breadth first with a heap. Skip old entries, and never use it with negative lengths.
- Union-find merges groups and answers "connected?" in practically constant time.

## Go deeper

- [Graph fundamentals](../../08-dsa/14_graphs_fundamentals.ipynb), [Topological sort and union-find](../../08-dsa/15_topological_sort_and_union_find.ipynb) and [Shortest paths](../../08-dsa/16_shortest_paths_and_mst.ipynb) in the DSA track — every algorithm with pictures and more problems.
- [Algorithms by Jeff Erickson](https://jeffe.cs.illinois.edu/teaching/algorithms/) — free textbook, chapters 5 to 8 cover this lesson with proofs.
- [Graph search visualised](https://www.redblobgames.com/pathfinding/a-star/introduction.html) — breadth first, Dijkstra and A* side by side, interactive.
- [Disjoint Set Union](https://cp-algorithms.com/data_structures/disjoint_set_union.html) — union-find with all its extensions.
- [Compiler optimisations for maps with byte-slice keys](https://go.dev/wiki/CompilerOptimizations) — the special case used in exercise 6.
- LeetCode, in this order: [Flood Fill](https://leetcode.com/problems/flood-fill/) (Easy) · [Max Area of Island](https://leetcode.com/problems/max-area-of-island/) (Medium) · [Clone Graph](https://leetcode.com/problems/clone-graph/) (Medium) · [Course Schedule II](https://leetcode.com/problems/course-schedule-ii/) (Medium) · [Pacific Atlantic Water Flow](https://leetcode.com/problems/pacific-atlantic-water-flow/) (Medium) · [Min Cost to Connect All Points](https://leetcode.com/problems/min-cost-to-connect-all-points/) (Medium) · [Accounts Merge](https://leetcode.com/problems/accounts-merge/) (Medium) · [Swim in Rising Water](https://leetcode.com/problems/swim-in-rising-water/) (Hard).

**Next:** [lesson 11 — Advanced structures](11_advanced_structures.md).
