// Choosing the right structure: templates to know by heart, and structures that work together.
//
//	go run ./examples/d12...
package main

import (
	"cmp"
	"container/heap"
	"fmt"
	"slices"
	"sort"
)

func main() {
	fmt.Println("== 1. templates ==")
	fmt.Println("window:         ", longestWindow([]int{3, 1, 2, 7, 4, 2, 1, 1, 5}, 8))
	fmt.Println("first true:     ", firstSquare(50))
	fmt.Println("monotonic stack:", nextGreater([]int{2, 1, 5, 3, 4}))
	fmt.Println("prefix and map: ", countSums([]int{1, 2, 3, -3, 3}, 3))
	fmt.Println("heap:           ", kSmallest([]int{7, 2, 9, 4, 1}, 3))
	fmt.Println("breadth first:  ", steps([][]int{{1, 2}, {3}, {3}, {4}, {}, {}}, 0))
	fmt.Println("backtracking:   ", combinations(4, 2))
	fmt.Println("union-find:     ", parts(5, [][2]int{{0, 1}, {2, 3}, {1, 0}}))

	fmt.Println("\n== 2. a map and a sorted slice ==")
	b := NewLeaderboard()
	b.Add("Ada", 50)
	b.Add("Bob", 70)
	b.Add("Cleo", 60)
	b.Add("Ada", 30)
	fmt.Println(b.Top(2), b.Rank("Cleo"))
}

// longestWindow returns the length of the longest part with a sum of at most limit. No negative numbers.
func longestWindow(nums []int, limit int) int {
	best, sum, left := 0, 0, 0
	for right, v := range nums {
		sum += v // 1. let the new value in
		for sum > limit {
			sum -= nums[left] // 2. shrink until the window is valid again
			left++
		}
		best = max(best, right-left+1) // 3. note the result
	}
	return best
}

// firstSquare returns the smallest number whose square is at least n.
func firstSquare(n int) int {
	return sort.Search(n, func(x int) bool { return x*x >= n }) // false, false, ..., true, true
}

// nextGreater returns for every value the next larger one on its right, or -1.
func nextGreater(nums []int) []int {
	out := slices.Repeat([]int{-1}, len(nums))
	var waiting []int // indexes that haven't found a larger value yet
	for i, v := range nums {
		for len(waiting) > 0 && nums[waiting[len(waiting)-1]] < v {
			out[waiting[len(waiting)-1]] = v
			waiting = waiting[:len(waiting)-1]
		}
		waiting = append(waiting, i)
	}
	return out
}

// countSums counts the parts of nums that add up to k.
func countSums(nums []int, k int) int {
	seen := map[int]int{0: 1} // how often each sum from the start has occurred
	sum, count := 0, 0
	for _, v := range nums {
		sum += v
		count += seen[sum-k]
		seen[sum]++
	}
	return count
}

type minHeap struct{ sort.IntSlice }

func (h *minHeap) Push(x any) { h.IntSlice = append(h.IntSlice, x.(int)) }
func (h *minHeap) Pop() any {
	last := h.IntSlice[len(h.IntSlice)-1]
	h.IntSlice = h.IntSlice[:len(h.IntSlice)-1]
	return last
}

func kSmallest(nums []int, k int) []int {
	h := &minHeap{slices.Clone(nums)}
	heap.Init(h)
	var out []int
	for range min(k, len(nums)) {
		out = append(out, heap.Pop(h).(int))
	}
	return out
}

// steps returns the number of edges from start to every node, or -1.
func steps(graph [][]int, start int) []int {
	dist := slices.Repeat([]int{-1}, len(graph))
	dist[start] = 0
	for queue := []int{start}; len(queue) > 0; queue = queue[1:] {
		for _, next := range graph[queue[0]] {
			if dist[next] == -1 {
				dist[next] = dist[queue[0]] + 1
				queue = append(queue, next)
			}
		}
	}
	return dist
}

// combinations returns all ways to choose k of the numbers 1 to n.
func combinations(n, k int) [][]int {
	var out [][]int
	var path []int
	var try func(first int)
	try = func(first int) {
		if len(path) == k {
			out = append(out, slices.Clone(path)) // path keeps changing
			return
		}
		for i := first; i <= n; i++ {
			path = append(path, i)    // choose
			try(i + 1)                // go on
			path = path[:len(path)-1] // take it back
		}
	}
	try(1)
	return out
}

// parts returns the number of connected parts of a graph with n nodes.
func parts(n int, edges [][2]int) int {
	parent := make([]int, n)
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
		if a, b := find(e[0]), find(e[1]); a != b {
			parent[a] = b
			n--
		}
	}
	return n
}

type entry struct {
	name   string
	points int
}

func better(a, b entry) int {
	return cmp.Or(cmp.Compare(b.points, a.points), cmp.Compare(a.name, b.name))
}

// Leaderboard finds a player by name and by rank.
type Leaderboard struct {
	points  map[string]int // name to points
	ranking []entry        // the same data, best first
}

// NewLeaderboard returns an empty leaderboard.
func NewLeaderboard() *Leaderboard {
	return &Leaderboard{points: map[string]int{}}
}

// Add gives points to a player: O(n), because the slice has to move.
func (l *Leaderboard) Add(name string, points int) {
	old, known := l.points[name]
	if known {
		i, _ := slices.BinarySearchFunc(l.ranking, entry{name, old}, better)
		l.ranking = slices.Delete(l.ranking, i, i+1)
	}
	e := entry{name, old + points}
	l.points[name] = e.points
	i, _ := slices.BinarySearchFunc(l.ranking, e, better)
	l.ranking = slices.Insert(l.ranking, i, e)
}

// Top returns the k best players.
func (l *Leaderboard) Top(k int) []entry {
	return slices.Clone(l.ranking[:min(k, len(l.ranking))])
}

// Rank returns the place of a player, starting with 1, or 0: O(log n).
func (l *Leaderboard) Rank(name string) int {
	points, ok := l.points[name]
	if !ok {
		return 0
	}
	i, _ := slices.BinarySearchFunc(l.ranking, entry{name, points}, better)
	return i + 1
}
