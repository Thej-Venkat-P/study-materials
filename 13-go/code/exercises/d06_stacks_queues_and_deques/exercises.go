// Package d06 holds the exercises for "Stacks, queues and deques".
// The functions have the names and types of the LeetCode problems, so you can paste them there.
//
//	go test ./exercises/d06...
package d06

// LeetCode 20: is every bracket closed by the right kind, in the right order?
func isValid(s string) bool {
	return false // TODO: exercise 1
}

// LeetCode 150: evaluate an expression in which the operator follows its two numbers.
func evalRPN(tokens []string) int {
	return 0 // TODO: exercise 2
}

// MyCircularQueue is LeetCode 622: a queue for at most k values that never allocates again.
type MyCircularQueue struct {
	// TODO: exercise 3
}

func Constructor(k int) MyCircularQueue {
	return MyCircularQueue{}
}

// EnQueue adds a value at the end. It returns false if the queue is full.
func (q *MyCircularQueue) EnQueue(value int) bool {
	return false
}

// DeQueue removes the value at the front. It returns false if the queue is empty.
func (q *MyCircularQueue) DeQueue() bool {
	return false
}

// Front returns the value at the front, or -1.
func (q *MyCircularQueue) Front() int {
	return 0
}

// Rear returns the value at the end, or -1.
func (q *MyCircularQueue) Rear() int {
	return 0
}

func (q *MyCircularQueue) IsEmpty() bool {
	return false
}

func (q *MyCircularQueue) IsFull() bool {
	return false
}

// LeetCode 994: 0 is empty, 1 a fresh orange, 2 a rotten one. Each minute, rotten oranges infect
// their four neighbours. Return the minutes until no fresh one is left, or -1.
func orangesRotting(grid [][]int) int {
	return 0 // TODO: exercise 4
}

// LeetCode 503: for each number, the next greater one to the right, or -1.
// After the last number, the search goes on at the first one.
func nextGreaterElements(nums []int) []int {
	return nil // TODO: exercise 5
}

// LeetCode 84: the area of the largest rectangle that fits into a bar chart with bars of width 1.
func largestRectangleArea(heights []int) int {
	return 0 // TODO: exercise 6
}
