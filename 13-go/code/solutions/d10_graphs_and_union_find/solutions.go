// Package d10 holds the reference solutions for "Graphs and union-find".
package d10

import "container/heap"

type cell struct{ row, col int }

var directions = [4]cell{{-1, 0}, {1, 0}, {0, -1}, {0, 1}}

// numIslands counts the groups of '1' cells that touch each other up, down, left or right.
// It may change the grid. (LeetCode 200)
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

// updateMatrix returns for every cell the number of moves to the nearest 0. (LeetCode 542)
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

// canFinish says whether all courses can be taken. A pair [a, b] means: b comes before a.
// (LeetCode 207)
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

type entry struct{ time, node int }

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

// networkDelayTime returns the time until a signal from node k has reached all n nodes, or -1.
// Nodes have the numbers 1 to n; times holds [from, to, time]. (LeetCode 743)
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

// findRedundantConnection returns the last edge that closes a cycle. Nodes have the
// numbers 1 to len(edges). (LeetCode 684)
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

// ladderLength returns the number of words on the shortest way from beginWord to endWord,
// both included, or 0. Each step changes one letter, and every word after beginWord must
// be in wordList. (LeetCode 127)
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
