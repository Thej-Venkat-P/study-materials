// Graphs and union-find: a runnable tour of the lesson.
//
//	go run ./examples/d10...
//	go test -bench . -benchmem ./examples/d10...
package main

import (
	"container/heap"
	"fmt"
	"math"
	"slices"
	"strings"
)

func main() {
	store()
	breadthFirst()
	depthFirst()
	grid()
	topological()
	cycles()
	dijkstra()
	unionFind()
}

// The towns A to F are the numbers 0 to 5.
const names = "ABCDEF"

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

var roads = [][3]int{{0, 1, 4}, {0, 2, 1}, {2, 1, 2}, {1, 3, 5}, {2, 3, 8}, {3, 4, 3}}

func store() {
	fmt.Println("== 1. an adjacency list ==")
	graph := build(6, roads)
	for town, list := range graph {
		fmt.Printf("%c: %v\n", names[town], list)
	}
}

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

func breadthFirst() {
	fmt.Println("\n== 2. breadth first ==")
	fmt.Println("roads from A:", steps(build(6, roads), 0))
}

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

func depthFirst() {
	fmt.Println("\n== 3. depth first ==")
	fmt.Println("parts:", groups(build(6, roads)))
}

type cell struct{ row, col int }

var directions = [4]cell{{-1, 0}, {1, 0}, {0, -1}, {0, 1}}

// shortestWay returns the number of moves from S to E, or -1.
func shortestWay(maze []string) int {
	dist := map[cell]int{}
	var queue []cell
	for row, line := range maze {
		if col := strings.IndexByte(line, 'S'); col >= 0 {
			queue = append(queue, cell{row, col})
			dist[cell{row, col}] = 0
		}
	}
	for len(queue) > 0 {
		c := queue[0]
		queue = queue[1:]
		if maze[c.row][c.col] == 'E' {
			return dist[c]
		}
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
	}
	return -1
}

func grid() {
	fmt.Println("\n== 4. a grid is a graph ==")
	fmt.Println(shortestWay([]string{
		"S.#E",
		"..#.",
		"#...",
		"..#.",
	}), shortestWay([]string{"S#E"}))
}

// order returns the numbers 0 to n-1 so that a comes before b for every pair {a, b}.
// The result is shorter than n if there is a cycle.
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

func topological() {
	fmt.Println("\n== 5. topological order ==")
	tasks := []string{"deploy", "test", "compile", "download", "write docs"}
	before := [][2]int{{3, 2}, {2, 1}, {1, 0}, {4, 0}}
	for _, i := range order(len(tasks), before) {
		fmt.Print(tasks[i], ", ")
	}
	fmt.Println("done")
	withCycle := append(before, [2]int{0, 2})
	fmt.Println("with a cycle:", len(order(len(tasks), withCycle)), "of", len(tasks), "tasks")
}

// hasCycle looks for a cycle in a directed graph.
func hasCycle(next [][]int) bool {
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
	for n := range next {
		if state[n] == unknown && visit(n) {
			return true
		}
	}
	return false
}

func cycles() {
	fmt.Println("\n== 6. cycles ==")
	fmt.Println(hasCycle([][]int{{1, 2}, {3}, {3}, {}}), hasCycle([][]int{{1}, {2}, {0}}))
}

type entry struct{ km, town int }

// nearest is a heap, the smallest distance on top.
type nearest []entry

func (q nearest) Len() int           { return len(q) }
func (q nearest) Less(i, j int) bool { return q[i].km < q[j].km }
func (q nearest) Swap(i, j int)      { q[i], q[j] = q[j], q[i] }
func (q *nearest) Push(x any)        { *q = append(*q, x.(entry)) }
func (q *nearest) Pop() any {
	old := *q
	last := old[len(old)-1]
	*q = old[:len(old)-1]
	return last
}

const unreachable = math.MaxInt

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

func way(from []int, to int) string {
	var out []byte
	for ; to != -1; to = from[to] {
		out = append(out, names[to])
	}
	slices.Reverse(out)
	return string(out)
}

func dijkstra() {
	fmt.Println("\n== 7. Dijkstra ==")
	dist, from := distances(build(6, roads), 0)
	fmt.Println(dist[:5], dist[5] == unreachable)
	fmt.Println("to B:", way(from, 1), "to E:", way(from, 4))
}

// UnionFind keeps things in groups.
type UnionFind struct {
	parent []int
	size   []int
	groups int
}

// NewUnionFind starts with n groups of one.
func NewUnionFind(n int) *UnionFind {
	u := &UnionFind{parent: make([]int, n), size: slices.Repeat([]int{1}, n), groups: n}
	for i := range u.parent {
		u.parent[i] = i
	}
	return u
}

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

func unionFind() {
	fmt.Println("\n== 8. union-find ==")
	u := NewUnionFind(6)
	for _, r := range roads {
		if !u.Union(r[0], r[1]) {
			fmt.Printf("%c-%c closes a cycle\n", names[r[0]], names[r[1]])
		}
	}
	fmt.Println(u.groups, "groups; A and E together:", u.Find(0) == u.Find(4), "A and F:", u.Find(0) == u.Find(5))
}
