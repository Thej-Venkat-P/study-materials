// Package dsa15 holds the Go templates of the DSA lesson "Topological sort and union-find".
//
// Lesson: 08-dsa/15_topological_sort_and_union_find.ipynb, section "In Go". Run: go test ./solutions/dsa_15...
package dsa15

// UnionFind keeps the nodes 0 to n-1 in groups that can be merged.
type UnionFind struct {
	parent, size []int
	groups       int
}

// NewUnionFind puts every node in a group of its own.
func NewUnionFind(n int) *UnionFind {
	u := &UnionFind{parent: make([]int, n), size: make([]int, n), groups: n}
	for i := range n {
		u.parent[i], u.size[i] = i, 1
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

// Groups returns the number of groups.
func (u *UnionFind) Groups() int { return u.groups }

// LeetCode 207, Course Schedule: a depth-first search with three states finds a cycle.
func canFinish(numCourses int, prerequisites [][]int) bool {
	needs := make([][]int, numCourses)
	for _, p := range prerequisites {
		needs[p[0]] = append(needs[p[0]], p[1])
	}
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
	for course := range numCourses {
		if !visit(course) {
			return false
		}
	}
	return true
}

// LeetCode 210, Course Schedule II: Kahn's algorithm takes the courses that wait for nothing.
func findOrder(numCourses int, prerequisites [][]int) []int {
	next := make([][]int, numCourses)
	open := make([]int, numCourses) // how many prerequisites are not done yet
	for _, p := range prerequisites {
		course, before := p[0], p[1]
		next[before] = append(next[before], course)
		open[course]++
	}
	var order []int // the queue and the answer at the same time
	for course, k := range open {
		if k == 0 {
			order = append(order, course)
		}
	}
	for i := 0; i < len(order); i++ { // order grows while we read it
		for _, c := range next[order[i]] {
			if open[c]--; open[c] == 0 {
				order = append(order, c)
			}
		}
	}
	if len(order) < numCourses {
		return nil // the rest waits in a cycle
	}
	return order
}

// LeetCode 684, Redundant Connection: the first edge whose ends are connected already.
func findRedundantConnection(edges [][]int) []int {
	u := NewUnionFind(len(edges) + 1) // the nodes are 1 to n
	for _, e := range edges {
		if !u.Union(e[0], e[1]) {
			return e
		}
	}
	return nil
}

// LeetCode 310, Minimum Height Trees: cut off the leaves, layer by layer, until 1 or 2 nodes are left.
func findMinHeightTrees(n int, edges [][]int) []int {
	if n == 1 {
		return []int{0}
	}
	graph := make([][]int, n)
	for _, e := range edges {
		graph[e[0]] = append(graph[e[0]], e[1])
		graph[e[1]] = append(graph[e[1]], e[0])
	}
	degree := make([]int, n)
	var leaves []int
	for node := range n {
		degree[node] = len(graph[node])
		if degree[node] == 1 {
			leaves = append(leaves, node)
		}
	}
	for left := n; left > 2; {
		left -= len(leaves)
		var next []int
		for _, leaf := range leaves {
			for _, node := range graph[leaf] {
				if degree[node]--; degree[node] == 1 {
					next = append(next, node) // it has become a leaf
				}
			}
		}
		leaves = next
	}
	return leaves
}
