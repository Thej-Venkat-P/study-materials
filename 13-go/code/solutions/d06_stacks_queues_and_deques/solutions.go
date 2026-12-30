// Package d06 holds the solutions for "Stacks, queues and deques".
package d06

import "strconv"

// LeetCode 20, Valid Parentheses.
func isValid(s string) bool {
	var expected []byte // the closing brackets that must come, the next one on top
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

// LeetCode 150, Evaluate Reverse Polish Notation.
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
				a /= b
			}
			st = append(st, a)
		default:
			n, _ := strconv.Atoi(tok) // the problem promises valid numbers
			st = append(st, n)
		}
	}
	return st[0]
}

// MyCircularQueue is LeetCode 622, Design Circular Queue.
type MyCircularQueue struct {
	buf  []int
	head int
	size int
}

func Constructor(k int) MyCircularQueue {
	return MyCircularQueue{buf: make([]int, k)}
}

func (q *MyCircularQueue) EnQueue(value int) bool {
	if q.IsFull() {
		return false
	}
	q.buf[(q.head+q.size)%len(q.buf)] = value
	q.size++
	return true
}

func (q *MyCircularQueue) DeQueue() bool {
	if q.IsEmpty() {
		return false
	}
	q.head = (q.head + 1) % len(q.buf)
	q.size--
	return true
}

func (q *MyCircularQueue) Front() int {
	if q.IsEmpty() {
		return -1
	}
	return q.buf[q.head]
}

func (q *MyCircularQueue) Rear() int {
	if q.IsEmpty() {
		return -1
	}
	return q.buf[(q.head+q.size-1)%len(q.buf)]
}

func (q *MyCircularQueue) IsEmpty() bool { return q.size == 0 }

func (q *MyCircularQueue) IsFull() bool { return q.size == len(q.buf) }

// LeetCode 994, Rotting Oranges.
func orangesRotting(grid [][]int) int {
	fresh := 0
	var rotten [][2]int // all rotten oranges start at the same time
	for r, row := range grid {
		for c, v := range row {
			switch v {
			case 1:
				fresh++
			case 2:
				rotten = append(rotten, [2]int{r, c})
			}
		}
	}
	minutes := 0
	for fresh > 0 && len(rotten) > 0 {
		var next [][2]int
		for _, p := range rotten {
			for _, d := range [4][2]int{{-1, 0}, {0, 1}, {1, 0}, {0, -1}} {
				r, c := p[0]+d[0], p[1]+d[1]
				if r < 0 || r >= len(grid) || c < 0 || c >= len(grid[r]) || grid[r][c] != 1 {
					continue
				}
				grid[r][c] = 2
				fresh--
				next = append(next, [2]int{r, c})
			}
		}
		rotten = next
		minutes++
	}
	if fresh > 0 {
		return -1
	}
	return minutes
}

// LeetCode 503, Next Greater Element II.
func nextGreaterElements(nums []int) []int {
	n := len(nums)
	out := make([]int, n)
	for i := range out {
		out[i] = -1
	}
	var waiting []int // indexes without a greater number so far
	for i := range 2 * n {
		v := nums[i%n]
		for len(waiting) > 0 && nums[waiting[len(waiting)-1]] < v {
			out[waiting[len(waiting)-1]] = v
			waiting = waiting[:len(waiting)-1]
		}
		if i < n { // in the second round nobody new starts waiting
			waiting = append(waiting, i)
		}
	}
	return out
}

// LeetCode 84, Largest Rectangle in Histogram.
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
