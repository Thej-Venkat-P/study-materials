// Package d07 holds the exercises for "Heaps and priority queues".
// Replace the lines marked TODO with your solution, then run
//
//	go test ./exercises/d07...
//
// Exercises 1, 2, 3, 5 and 6 have the signatures of LeetCode. Paste your heap type along with them.
package d07

import "container/heap"

// lastStoneWeight smashes the two heaviest stones until at most one is left
// and returns its weight, or 0. (LeetCode 1046)
func lastStoneWeight(stones []int) int {
	return 0 // TODO: exercise 1
}

// KthLargest knows the k-th largest number of a stream. (LeetCode 703)
type KthLargest struct {
	// TODO: exercise 2, add the fields that you need
}

// Constructor starts with the numbers of nums.
func Constructor(k int, nums []int) KthLargest {
	return KthLargest{} // TODO: exercise 2
}

// Add takes one more number and returns the k-th largest so far.
func (h *KthLargest) Add(val int) int {
	return 0 // TODO: exercise 2
}

// kClosest returns the k points that are nearest to (0, 0), in any order. (LeetCode 973)
func kClosest(points [][]int, k int) [][]int {
	return nil // TODO: exercise 3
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
func (q taskQueue) Swap(i, j int)      { q[i], q[j] = q[j], q[i] }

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
// in which the jobs run: highest priority first. This code has two bugs.
func RunOrder(names []string, priorities []int, changes []Change) []string { // TODO: exercise 4
	q := &taskQueue{}
	tasks := make([]*task, len(names))
	for i, name := range names {
		tasks[i] = &task{name: name, priority: priorities[i]}
		heap.Push(q, tasks[i])
	}
	for _, c := range changes {
		tasks[c.Job].priority = c.Priority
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
	return nil // TODO: exercise 5
}

// findMaximizedCapital starts with w money and may finish k projects one after another.
// Project i needs capital[i] to start and adds profits[i]. It returns the most money
// that you can have at the end. (LeetCode 502)
func findMaximizedCapital(k int, w int, profits []int, capital []int) int {
	return 0 // TODO: exercise 6
}
