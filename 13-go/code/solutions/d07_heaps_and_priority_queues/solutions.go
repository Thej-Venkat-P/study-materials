// Package d07 holds the reference solutions for "Heaps and priority queues".
package d07

import (
	"cmp"
	"container/heap"
	"slices"
	"sort"
)

// maxHeap has the largest number on top.
type maxHeap struct{ sort.IntSlice }

func (h maxHeap) Less(i, j int) bool { return h.IntSlice[i] > h.IntSlice[j] }
func (h *maxHeap) Push(x any)        { h.IntSlice = append(h.IntSlice, x.(int)) }
func (h *maxHeap) Pop() any {
	last := h.IntSlice[len(h.IntSlice)-1]
	h.IntSlice = h.IntSlice[:len(h.IntSlice)-1]
	return last
}

// lastStoneWeight smashes the two heaviest stones until at most one is left
// and returns its weight, or 0. (LeetCode 1046)
func lastStoneWeight(stones []int) int {
	h := &maxHeap{slices.Clone(stones)}
	heap.Init(h)
	for h.Len() > 1 {
		a, b := heap.Pop(h).(int), heap.Pop(h).(int)
		if a > b {
			heap.Push(h, a-b)
		}
	}
	if h.Len() == 0 {
		return 0
	}
	return h.IntSlice[0]
}

// minHeap has the smallest number on top.
type minHeap struct{ sort.IntSlice }

func (h *minHeap) Push(x any) { h.IntSlice = append(h.IntSlice, x.(int)) }
func (h *minHeap) Pop() any {
	last := h.IntSlice[len(h.IntSlice)-1]
	h.IntSlice = h.IntSlice[:len(h.IntSlice)-1]
	return last
}

// KthLargest knows the k-th largest number of a stream. (LeetCode 703)
type KthLargest struct {
	k   int
	top *minHeap // the k largest numbers, the smallest of them on top
}

// Constructor starts with the numbers of nums.
func Constructor(k int, nums []int) KthLargest {
	h := KthLargest{k: k, top: &minHeap{}}
	for _, x := range nums {
		h.Add(x)
	}
	return h
}

// Add takes one more number and returns the k-th largest so far.
func (h *KthLargest) Add(val int) int {
	heap.Push(h.top, val)
	if h.top.Len() > h.k {
		heap.Pop(h.top)
	}
	return h.top.IntSlice[0]
}

// Heap is a binary heap for any type. before(a, b) says whether a comes out before b.
type Heap[T any] struct {
	data   []T
	before func(a, b T) bool
}

// Push adds v.
func (h *Heap[T]) Push(v T) {
	h.data = append(h.data, v)
	for i := len(h.data) - 1; i > 0 && h.before(h.data[i], h.data[(i-1)/2]); i = (i - 1) / 2 {
		h.data[i], h.data[(i-1)/2] = h.data[(i-1)/2], h.data[i]
	}
}

// Pop removes and returns the first value.
func (h *Heap[T]) Pop() T {
	top, last := h.data[0], len(h.data)-1
	h.data[0] = h.data[last]
	h.data = h.data[:last]
	for i := 0; ; {
		first := i
		for child := 2*i + 1; child <= 2*i+2 && child < last; child++ {
			if h.before(h.data[child], h.data[first]) {
				first = child
			}
		}
		if first == i {
			return top
		}
		h.data[i], h.data[first] = h.data[first], h.data[i]
		i = first
	}
}

// kClosest returns the k points that are nearest to (0, 0), in any order. (LeetCode 973)
func kClosest(points [][]int, k int) [][]int {
	dist := func(p []int) int { return p[0]*p[0] + p[1]*p[1] }
	h := &Heap[[]int]{before: func(a, b []int) bool { return dist(a) > dist(b) }} // farthest on top
	for _, p := range points {
		h.Push(p)
		if len(h.data) > k {
			h.Pop()
		}
	}
	return h.data
}

// Change says that the job with this number gets a new priority.
type Change struct{ Job, Priority int }

type task struct {
	name     string
	priority int
	index    int // place in the heap
}

type taskQueue []*task

func (q taskQueue) Len() int           { return len(q) }
func (q taskQueue) Less(i, j int) bool { return q[i].priority > q[j].priority }
func (q taskQueue) Swap(i, j int) {
	q[i], q[j] = q[j], q[i]
	q[i].index, q[j].index = i, j
}

func (q *taskQueue) Push(x any) {
	t := x.(*task)
	t.index = len(*q)
	*q = append(*q, t)
}

func (q *taskQueue) Pop() any {
	old := *q
	last := old[len(old)-1]
	*q = old[:len(old)-1]
	return last
}

// RunOrder queues the jobs, applies the changes and returns the names in the order
// in which the jobs run: highest priority first.
func RunOrder(names []string, priorities []int, changes []Change) []string {
	q := &taskQueue{}
	tasks := make([]*task, len(names))
	for i, name := range names {
		tasks[i] = &task{name: name, priority: priorities[i]}
		heap.Push(q, tasks[i])
	}
	for _, c := range changes {
		tasks[c.Job].priority = c.Priority
		heap.Fix(q, tasks[c.Job].index)
	}
	var order []string
	for q.Len() > 0 {
		order = append(order, heap.Pop(q).(*task).name)
	}
	return order
}

// kSmallestPairs returns the k pairs [a, b] with the smallest sums, a from nums1 and
// b from nums2. Both slices are sorted. (LeetCode 373)
func kSmallestPairs(nums1 []int, nums2 []int, k int) [][]int {
	type pair struct{ i, j int }
	sum := func(p pair) int { return nums1[p.i] + nums2[p.j] }
	h := &Heap[pair]{before: func(a, b pair) bool { return sum(a) < sum(b) }}
	for i := range min(k, len(nums1)) {
		if len(nums2) > 0 {
			h.Push(pair{i, 0}) // the smallest pair of each row
		}
	}
	var out [][]int
	for len(out) < k && len(h.data) > 0 {
		p := h.Pop()
		out = append(out, []int{nums1[p.i], nums2[p.j]})
		if p.j+1 < len(nums2) {
			h.Push(pair{p.i, p.j + 1})
		}
	}
	return out
}

// findMaximizedCapital starts with w money and may finish k projects one after another.
// Project i needs capital[i] to start and adds profits[i]. It returns the most money
// that you can have at the end. (LeetCode 502)
func findMaximizedCapital(k int, w int, profits []int, capital []int) int {
	byCapital := make([]int, len(capital)) // project numbers, cheapest first
	for i := range byCapital {
		byCapital[i] = i
	}
	slices.SortFunc(byCapital, func(a, b int) int { return cmp.Compare(capital[a], capital[b]) })
	open := &maxHeap{} // profits of the projects that we can afford
	next := 0
	for range k {
		for next < len(byCapital) && capital[byCapital[next]] <= w {
			heap.Push(open, profits[byCapital[next]])
			next++
		}
		if open.Len() == 0 {
			break
		}
		w += heap.Pop(open).(int)
	}
	return w
}
