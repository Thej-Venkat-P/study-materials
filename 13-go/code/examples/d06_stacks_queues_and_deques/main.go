// Stacks, queues and deques: a runnable tour of the lesson.
//
//	go run ./examples/d06...
//	go test -bench . ./examples/d06...   (the timings of section 3)
package main

import "fmt"

func main() {
	stack()
	minStack()
	queue()
	ring()
	levels()
	monotonicStack()
	monotonicDeque()
}

func stack() {
	fmt.Println("== 1. a slice is a stack ==")
	var st []int
	st = append(st, 10) // push
	st = append(st, 20, 30)
	top := st[len(st)-1] // peek
	st = st[:len(st)-1]  // pop
	fmt.Println(top, st)
	for len(st) > 0 { // until it's empty
		fmt.Print(st[len(st)-1], " ")
		st = st[:len(st)-1]
	}
	fmt.Println()
}

// MinStack is LeetCode 155. Each entry knows the minimum of everything below it.
type MinStack struct {
	entries []entry
}

type entry struct{ value, min int }

func Constructor() MinStack { return MinStack{} }

func (s *MinStack) Push(value int) {
	e := entry{value, value}
	if len(s.entries) > 0 {
		e.min = min(value, s.GetMin())
	}
	s.entries = append(s.entries, e)
}

func (s *MinStack) Pop()        { s.entries = s.entries[:len(s.entries)-1] }
func (s *MinStack) Top() int    { return s.entries[len(s.entries)-1].value }
func (s *MinStack) GetMin() int { return s.entries[len(s.entries)-1].min }

func minStack() {
	fmt.Println("\n== 2. a stack that knows its minimum ==")
	s := Constructor()
	for _, v := range []int{5, 3, 8, 3} {
		s.Push(v)
	}
	fmt.Println(s.GetMin(), s.Top())
	s.Pop()
	s.Pop()
	s.Pop()
	fmt.Println(s.GetMin(), s.Top())
}

func queue() {
	fmt.Println("\n== 3. a slice as a queue ==")
	q := make([]int, 0, 4)
	q = append(q, 1, 2, 3, 4)
	fmt.Println(q, len(q), cap(q))
	front := q[0]
	q = q[1:] // the place of the 1 is lost
	fmt.Println(front, q, len(q), cap(q))
	q = append(q, 5) // no room at the end, although only 3 of 4 places are used
	fmt.Println(q, len(q), cap(q))

	moves := 0
	q = []int{1, 2, 3}
	for i := range 1_000_000 { // one in, one out: the queue never holds more than 4
		if len(q) == cap(q) {
			moves++
		}
		q = append(q, i)
		q = q[1:]
	}
	fmt.Println(len(q), "values left,", moves > 100_000, "that append moved more than 100,000 times")
}

func ring() {
	fmt.Println("\n== 4. a ring buffer ==")
	var d Deque[int]
	for i := 1; i <= 4; i++ {
		d.PushBack(i)
	}
	fmt.Println(d.buf, "head", d.head, "size", d.size)
	fmt.Println(d.PopFront(), d.PopFront())
	d.PushBack(5)
	fmt.Println(d.buf, "head", d.head, "size", d.size)
	d.PushFront(9)
	d.PushFront(8) // full: the buffer grows and is put in order
	fmt.Println(d.buf, "head", d.head, "size", d.size)
	fmt.Println(d.PopBack(), d.Front(), d.Back(), d.Len())
}

// levelsFrom returns the nodes of a graph, grouped by their distance from start.
func levelsFrom(graph [][]int, start int) [][]int {
	seen := make([]bool, len(graph))
	seen[start] = true
	level := []int{start}
	var out [][]int
	for len(level) > 0 {
		out = append(out, level)
		var next []int
		for _, node := range level {
			for _, nb := range graph[node] {
				if !seen[nb] {
					seen[nb] = true // mark it when it enters the queue
					next = append(next, nb)
				}
			}
		}
		level = next
	}
	return out
}

func levels() {
	fmt.Println("\n== 5. level by level ==")
	graph := [][]int{{1, 2}, {0, 3}, {0, 3, 4}, {1, 2, 5}, {2}, {3}}
	fmt.Println(levelsFrom(graph, 0))
}

// LeetCode 739, Daily Temperatures.
func dailyTemperatures(temperatures []int) []int {
	out := make([]int, len(temperatures))
	var waiting []int // days without a warmer day so far
	for day, t := range temperatures {
		for len(waiting) > 0 && temperatures[waiting[len(waiting)-1]] < t {
			top := waiting[len(waiting)-1]
			waiting = waiting[:len(waiting)-1]
			out[top] = day - top
		}
		waiting = append(waiting, day)
	}
	return out
}

func monotonicStack() {
	fmt.Println("\n== 6. a monotonic stack ==")
	fmt.Println(dailyTemperatures([]int{73, 74, 75, 71, 69, 72, 76, 73}))
}

// LeetCode 239, Sliding Window Maximum.
func maxSlidingWindow(nums []int, k int) []int {
	var out []int
	var dq []int // indexes; their values get smaller from front to back
	for i, v := range nums {
		for len(dq) > 0 && nums[dq[len(dq)-1]] <= v {
			dq = dq[:len(dq)-1] // smaller and older than v: never needed again
		}
		dq = append(dq, i)
		if dq[0] <= i-k {
			dq = dq[1:] // has left the window
		}
		if i >= k-1 {
			out = append(out, nums[dq[0]])
		}
	}
	return out
}

func monotonicDeque() {
	fmt.Println("\n== 7. a monotonic deque ==")
	fmt.Println(maxSlidingWindow([]int{1, 3, -1, -3, 5, 3, 6, 7}, 3))
}
