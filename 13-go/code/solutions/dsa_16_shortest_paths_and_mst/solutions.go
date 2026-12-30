// Package dsa16 holds the Go templates of the DSA lesson "Shortest paths and minimum spanning trees".
//
// Lesson: 08-dsa/16_shortest_paths_and_mst.ipynb, section "In Go". Run: go test ./solutions/dsa_16...
package dsa16

import (
	"container/heap"
	"math"
	"slices"
)

type entry struct{ time, node int }

// queue is a min-heap by time, for container/heap.
type queue []entry

func (q queue) Len() int           { return len(q) }
func (q queue) Less(i, j int) bool { return q[i].time < q[j].time }
func (q queue) Swap(i, j int)      { q[i], q[j] = q[j], q[i] }
func (q *queue) Push(x any)        { *q = append(*q, x.(entry)) }
func (q *queue) Pop() any {
	old := *q
	last := old[len(old)-1]
	*q = old[:len(old)-1]
	return last
}

// LeetCode 743, Network Delay Time: Dijkstra from k; the last node to arrive gives the answer.
func networkDelayTime(times [][]int, n int, k int) int {
	graph := make([][]entry, n+1) // the nodes are 1 to n
	for _, t := range times {
		graph[t[0]] = append(graph[t[0]], entry{t[2], t[1]})
	}
	arrived := make([]bool, n+1)
	missing := n
	q := &queue{{0, k}}
	for q.Len() > 0 {
		e := heap.Pop(q).(entry)
		if arrived[e.node] {
			continue // an old, slower entry
		}
		arrived[e.node] = true
		if missing--; missing == 0 {
			return e.time
		}
		for _, next := range graph[e.node] {
			if !arrived[next.node] {
				heap.Push(q, entry{e.time + next.time, next.node})
			}
		}
	}
	return -1
}

// LeetCode 787, Cheapest Flights Within K Stops: Bellman-Ford, k+1 rounds of one flight each.
func findCheapestPrice(n int, flights [][]int, src int, dst int, k int) int {
	const unreached = math.MaxInt
	dist := slices.Repeat([]int{unreached}, n)
	dist[src] = 0
	for range k + 1 {
		next := slices.Clone(dist) // read the old round, write the new one
		for _, f := range flights {
			from, to, price := f[0], f[1], f[2]
			if dist[from] != unreached { // unreached+price would wrap around
				next[to] = min(next[to], dist[from]+price)
			}
		}
		dist = next
	}
	if dist[dst] == unreached {
		return -1
	}
	return dist[dst]
}

var directions = [4][2]int{{-1, 0}, {1, 0}, {0, -1}, {0, 1}}

// LeetCode 2290, Minimum Obstacle Removal to Reach Corner: 0-1 search, one level per removal.
func minimumObstacles(grid [][]int) int {
	rows, cols := len(grid), len(grid[0])
	seen := make([]bool, rows*cols)
	level := []int{0} // cells are row*cols+col
	for removed := 0; ; removed++ {
		var next []int // cells that need one removal more
		for len(level) > 0 {
			cell := level[len(level)-1]
			level = level[:len(level)-1]
			if seen[cell] {
				continue
			}
			seen[cell] = true
			if cell == rows*cols-1 {
				return removed
			}
			for _, d := range directions {
				row, col := cell/cols+d[0], cell%cols+d[1]
				if row < 0 || row >= rows || col < 0 || col >= cols {
					continue
				}
				if grid[row][col] == 0 {
					level = append(level, row*cols+col) // costs nothing: same level
				} else {
					next = append(next, row*cols+col)
				}
			}
		}
		level = next
	}
}

// LeetCode 1584, Min Cost to Connect All Points: Prim without a heap, O(n²) for a complete graph.
func minCostConnectPoints(points [][]int) int {
	n := len(points)
	inTree := make([]bool, n)
	best := slices.Repeat([]int{math.MaxInt}, n) // cheapest edge from the tree to each point
	best[0] = 0
	total := 0
	for range n {
		u := -1
		for i := range n {
			if !inTree[i] && (u == -1 || best[i] < best[u]) {
				u = i
			}
		}
		inTree[u] = true
		total += best[u]
		for v := range n {
			if !inTree[v] {
				dx, dy := points[u][0]-points[v][0], points[u][1]-points[v][1]
				best[v] = min(best[v], max(dx, -dx)+max(dy, -dy))
			}
		}
	}
	return total
}

// LeetCode 778, Swim in Rising Water: Dijkstra where a way costs its highest cell.
func swimInWater(grid [][]int) int {
	n := len(grid)
	seen := make([]bool, n*n)
	q := &queue{{grid[0][0], 0}} // nodes are row*n+col
	for {
		e := heap.Pop(q).(entry)
		if e.node == n*n-1 {
			return e.time
		}
		if seen[e.node] {
			continue
		}
		seen[e.node] = true
		for _, d := range directions {
			row, col := e.node/n+d[0], e.node%n+d[1]
			if row >= 0 && row < n && col >= 0 && col < n && !seen[row*n+col] {
				heap.Push(q, entry{max(e.time, grid[row][col]), row*n + col})
			}
		}
	}
}
