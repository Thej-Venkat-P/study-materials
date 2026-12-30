// Package dsa09 holds the Go templates of the DSA lesson "Stacks, queues and monotonic structures".
//
// Lesson: 08-dsa/09_stacks_queues_and_monotonic_structures.ipynb, section "In Go".
// Run: go test ./solutions/dsa_09...
package dsa09

import "strconv"

// LeetCode 20, Valid Parentheses: push the closing bracket that you now expect.
func isValid(s string) bool {
	var expected []byte // the next one that must come is on top
	for i := range len(s) {
		switch c := s[i]; c {
		case '(':
			expected = append(expected, ')')
		case '[':
			expected = append(expected, ']')
		case '{':
			expected = append(expected, '}')
		default:
			if len(expected) == 0 || expected[len(expected)-1] != c {
				return false
			}
			expected = expected[:len(expected)-1]
		}
	}
	return len(expected) == 0
}

// LeetCode 150, Evaluate Reverse Polish Notation: an operator takes the two top numbers.
func evalRPN(tokens []string) int {
	var st []int
	for _, tok := range tokens {
		switch tok {
		case "+", "-", "*", "/":
			a, b := st[len(st)-2], st[len(st)-1] // b is on top
			st = st[:len(st)-2]
			switch tok {
			case "+":
				a += b
			case "-":
				a -= b
			case "*":
				a *= b
			case "/":
				a /= b // cuts towards zero, which is what the problem wants
			}
			st = append(st, a)
		default:
			n, _ := strconv.Atoi(tok) // the problem promises valid numbers
			st = append(st, n)
		}
	}
	return st[0]
}

// LeetCode 739, Daily Temperatures: a stack of days that still wait for a warmer one.
func dailyTemperatures(temperatures []int) []int {
	answer := make([]int, len(temperatures)) // 0 means: never warmer
	var waiting []int                        // indexes, their temperatures don't rise
	for i, t := range temperatures {
		for len(waiting) > 0 && temperatures[waiting[len(waiting)-1]] < t {
			day := waiting[len(waiting)-1]
			waiting = waiting[:len(waiting)-1]
			answer[day] = i - day
		}
		waiting = append(waiting, i)
	}
	return answer
}

// LeetCode 84, Largest Rectangle in Histogram: a stack of bars with growing heights.
func largestRectangleArea(heights []int) int {
	best := 0
	var st []int // indexes of bars, their heights grow from bottom to top
	for i := 0; i <= len(heights); i++ {
		h := 0 // an extra bar of height 0 at the end closes all rectangles
		if i < len(heights) {
			h = heights[i]
		}
		for len(st) > 0 && heights[st[len(st)-1]] >= h {
			height := heights[st[len(st)-1]]
			st = st[:len(st)-1]
			left := -1 // the next lower bar on the left
			if len(st) > 0 {
				left = st[len(st)-1]
			}
			best = max(best, height*(i-left-1))
		}
		st = append(st, i)
	}
	return best
}

// MyQueue is LeetCode 232, Implement Queue using Stacks: amortised O(1) per operation.
type MyQueue struct {
	in  []int // new values are pushed here
	out []int // values leave from here, the oldest on top
}

// Constructor returns an empty queue.
func Constructor() MyQueue {
	return MyQueue{}
}

// Push adds a value at the back.
func (q *MyQueue) Push(x int) {
	q.in = append(q.in, x)
}

// Pop removes and returns the front value.
func (q *MyQueue) Pop() int {
	front := q.Peek()
	q.out = q.out[:len(q.out)-1]
	return front
}

// Peek returns the front value. It pours in into out only when out is empty.
func (q *MyQueue) Peek() int {
	if len(q.out) == 0 {
		for i := len(q.in) - 1; i >= 0; i-- {
			q.out = append(q.out, q.in[i])
		}
		q.in = q.in[:0]
	}
	return q.out[len(q.out)-1]
}

// Empty says whether the queue holds no value.
func (q *MyQueue) Empty() bool {
	return len(q.in) == 0 && len(q.out) == 0
}
