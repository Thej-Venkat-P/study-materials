// Package dsa13 holds the Go templates of the DSA lesson "Heaps and priority queues".
//
// Lesson: 08-dsa/13_heaps_and_priority_queues.ipynb, section "In Go". Run: go test ./solutions/dsa_13...
package dsa13

import (
	"container/heap"
	"sort"
)

// minHeap is a heap of ints for container/heap: sort.IntSlice gives Len, Less and Swap.
type minHeap struct{ sort.IntSlice }

func (h *minHeap) Push(x any) { h.IntSlice = append(h.IntSlice, x.(int)) }
func (h *minHeap) Pop() any {
	last := h.IntSlice[len(h.IntSlice)-1]
	h.IntSlice = h.IntSlice[:len(h.IntSlice)-1]
	return last
}

// maxHeap is a minHeap with the comparison turned around.
type maxHeap struct{ minHeap }

func (h *maxHeap) Less(i, j int) bool { return h.IntSlice[i] > h.IntSlice[j] }

// LeetCode 215, Kth Largest Element in an Array: a min-heap of the k largest so far.
func findKthLargest(nums []int, k int) int {
	h := &minHeap{}
	for _, x := range nums {
		heap.Push(h, x)
		if h.Len() > k {
			heap.Pop(h) // the smallest of k+1 values can't be among the k largest
		}
	}
	return h.IntSlice[0] // the top is at index 0
}

// Heap is a binary heap for any type. before(a, b) says whether a comes out before b.
type Heap[T any] struct {
	data   []T
	before func(a, b T) bool
}

// Push adds v and lets it rise to its place.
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

// LeetCode 973, K Closest Points to Origin: the k closest so far, the farthest of them on top.
func kClosest(points [][]int, k int) [][]int {
	dist := func(p []int) int { return p[0]*p[0] + p[1]*p[1] }
	h := &Heap[[]int]{before: func(a, b []int) bool { return dist(a) > dist(b) }}
	for _, p := range points {
		h.Push(p)
		if len(h.data) > k {
			h.Pop()
		}
	}
	return h.data
}

// LeetCode 378, Kth Smallest Element in a Sorted Matrix: a k-way merge of the sorted rows.
func kthSmallest(matrix [][]int, k int) int {
	type cell struct{ row, col int }
	value := func(c cell) int { return matrix[c.row][c.col] }
	h := &Heap[cell]{before: func(a, b cell) bool { return value(a) < value(b) }}
	for row := range matrix {
		h.Push(cell{row, 0}) // the smallest unread value of each row
	}
	for range k - 1 {
		c := h.Pop()
		if c.col+1 < len(matrix[c.row]) {
			h.Push(cell{c.row, c.col + 1}) // the same row's next value
		}
	}
	return value(h.data[0])
}

// LeetCode 621, Task Scheduler: run the most frequent ready task; the others cool in a queue.
func leastInterval(tasks []byte, n int) int {
	var counts [26]int
	for _, t := range tasks {
		counts[t-'A']++
	}
	ready := &maxHeap{}
	for _, c := range counts {
		if c > 0 {
			heap.Push(ready, c)
		}
	}
	type waiting struct{ left, at int } // runs left, and the time when it is ready again
	var cooling []waiting
	time := 0
	for ; ready.Len() > 0 || len(cooling) > 0; time++ { // one slot passes, idle or not
		if len(cooling) > 0 && cooling[0].at <= time {
			heap.Push(ready, cooling[0].left)
			cooling = cooling[1:]
		}
		if ready.Len() > 0 {
			if left := heap.Pop(ready).(int) - 1; left > 0 {
				cooling = append(cooling, waiting{left, time + n + 1})
			}
		}
	}
	return time
}

// MedianFinder is LeetCode 295, Find Median from Data Stream: two heaps that meet in the middle.
type MedianFinder struct {
	low  maxHeap // the smaller half, its largest value on top
	high minHeap // the larger half, its smallest value on top
}

// Constructor returns an empty MedianFinder.
func Constructor() MedianFinder { return MedianFinder{} }

// AddNum passes num through low to high, then evens out the sizes.
func (m *MedianFinder) AddNum(num int) {
	heap.Push(&m.low, num)
	heap.Push(&m.high, heap.Pop(&m.low)) // the largest small value moves up
	if m.high.Len() > m.low.Len() {
		heap.Push(&m.low, heap.Pop(&m.high)) // low has as many as high, or one more
	}
}

// FindMedian returns the middle value, or the mean of the two middle values.
func (m *MedianFinder) FindMedian() float64 {
	if m.low.Len() > m.high.Len() {
		return float64(m.low.IntSlice[0])
	}
	return float64(m.low.IntSlice[0]+m.high.IntSlice[0]) / 2
}
