// Heaps and priority queues: a runnable tour of the lesson.
//
//	go run ./examples/d07...
//	go test -bench . -benchmem ./examples/d07...
package main

import (
	"cmp"
	"container/heap"
	"fmt"
	"slices"
	"sort"
)

func main() {
	treeInASlice()
	containerHeap()
	twoPops()
	yourOrder()
	genericHeap()
	topK()
	mergeSorted()
	runningMedian()
	changePriority()
	dijkstraPreview()
}

// MinHeap is a heap of numbers, the smallest on top.
type MinHeap []int

func (h MinHeap) Len() int           { return len(h) }
func (h MinHeap) Less(i, j int) bool { return h[i] < h[j] }
func (h MinHeap) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }

// Push appends x. Only heap.Push calls it.
func (h *MinHeap) Push(x any) { *h = append(*h, x.(int)) }

// Pop removes the last value. Only heap.Pop calls it.
func (h *MinHeap) Pop() any {
	old := *h
	last := old[len(old)-1]
	*h = old[:len(old)-1]
	return last
}

func treeInASlice() {
	fmt.Println("== 1. a tree in a slice ==")
	h := &MinHeap{}
	for _, x := range []int{5, 8, 3, 9, 1, 4} {
		heap.Push(h, x)
		fmt.Println("push", x, "->", *h)
	}
	for i, x := range *h {
		if i > 0 {
			fmt.Printf("%d is under %d  ", x, (*h)[(i-1)/2])
		}
	}
	fmt.Println()
}

func containerHeap() {
	fmt.Println("\n== 2. container/heap ==")
	h := &MinHeap{5, 8, 3, 9, 1, 4}
	heap.Init(h) // O(n), cheaper than six times Push
	heap.Push(h, 2)
	fmt.Println("top:", (*h)[0], "of", h.Len())
	for h.Len() > 0 {
		fmt.Print(heap.Pop(h).(int), " ")
	}
	fmt.Println()
}

func twoPops() {
	fmt.Println("\n== 3. two functions called Pop ==")
	h := &MinHeap{1, 5, 3, 9}
	fmt.Println("h.Pop():    ", h.Pop()) // the method: the last value
	fmt.Println("heap.Pop(h):", heap.Pop(h))
	h.Push(0) // the method: 0 stays at the end
	fmt.Println(*h, "-> top is", (*h)[0])
}

// maxHeap borrows Len and Swap from sort.IntSlice and turns Less around.
type maxHeap struct{ sort.IntSlice }

func (h maxHeap) Less(i, j int) bool { return h.IntSlice[i] > h.IntSlice[j] }
func (h *maxHeap) Push(x any)        { h.IntSlice = append(h.IntSlice, x.(int)) }
func (h *maxHeap) Pop() any {
	last := h.IntSlice[len(h.IntSlice)-1]
	h.IntSlice = h.IntSlice[:len(h.IntSlice)-1]
	return last
}

type patient struct {
	name    string
	urgency int
	arrived int
}

// waitingRoom: most urgent first; equally urgent patients in order of arrival.
type waitingRoom []patient

func (w waitingRoom) Len() int      { return len(w) }
func (w waitingRoom) Swap(i, j int) { w[i], w[j] = w[j], w[i] }
func (w waitingRoom) Less(i, j int) bool {
	a, b := w[i], w[j]
	return cmp.Or(cmp.Compare(b.urgency, a.urgency), cmp.Compare(a.arrived, b.arrived)) < 0
}
func (w *waitingRoom) Push(x any) { *w = append(*w, x.(patient)) }
func (w *waitingRoom) Pop() any {
	old := *w
	last := old[len(old)-1]
	*w = old[:len(old)-1]
	return last
}

func yourOrder() {
	fmt.Println("\n== 4. Less decides the order ==")
	h := &maxHeap{sort.IntSlice{5, 8, 3, 9, 1}}
	heap.Init(h)
	fmt.Println("largest:", heap.Pop(h), heap.Pop(h))

	room := &waitingRoom{}
	for i, p := range []patient{{name: "Ada", urgency: 2}, {name: "Bob", urgency: 5}, {name: "Cleo", urgency: 2}, {name: "Dan", urgency: 5}} {
		p.arrived = i
		heap.Push(room, p)
	}
	for room.Len() > 0 {
		p := heap.Pop(room).(patient)
		fmt.Print(p.name, "(", p.urgency, ") ")
	}
	fmt.Println()
}

func genericHeap() {
	fmt.Println("\n== 5. a generic heap ==")
	low := NewHeap(cmp.Less[int], 5, 8, 3, 9, 1)
	low.Push(2)
	fmt.Println("smallest:", low.Pop(), low.Pop(), "next:", low.Top())

	long := NewHeap(func(a, b string) bool { return len(a) > len(b) }, "go", "python", "rust")
	fmt.Println("longest:", long.Pop())
}

func largest(nums []int, k int) []int {
	h := NewHeap(cmp.Less[int]) // the k largest so far, the smallest of them on top
	for _, x := range nums {
		h.Push(x)
		if h.Len() > k {
			h.Pop()
		}
	}
	out := make([]int, h.Len())
	for i := len(out) - 1; i >= 0; i-- {
		out[i] = h.Pop()
	}
	return out
}

func topK() {
	fmt.Println("\n== 6. the k largest ==")
	fmt.Println(largest([]int{5, 12, 3, 99, 41, 7, 64, 8, 23}, 3))
}

func merge(lists [][]int) []int {
	type head struct{ value, list, pos int }
	h := NewHeap(func(a, b head) bool { return a.value < b.value })
	for i, l := range lists {
		if len(l) > 0 {
			h.Push(head{l[0], i, 0})
		}
	}
	var out []int
	for h.Len() > 0 {
		x := h.Pop()
		out = append(out, x.value)
		if next := x.pos + 1; next < len(lists[x.list]) {
			h.Push(head{lists[x.list][next], x.list, next})
		}
	}
	return out
}

func mergeSorted() {
	fmt.Println("\n== 7. merge k sorted lists ==")
	fmt.Println(merge([][]int{{1, 4, 7}, {}, {2, 5}, {0, 3, 6, 9}}))
}

// Median keeps the smaller half in low (largest on top) and the larger half in high (smallest on top).
type Median struct{ low, high *Heap[int] }

// NewMedian returns a Median without numbers.
func NewMedian() *Median {
	return &Median{low: NewHeap(func(a, b int) bool { return a > b }), high: NewHeap(cmp.Less[int])}
}

// Add takes one number: O(log n).
func (m *Median) Add(x int) {
	m.low.Push(x)
	m.high.Push(m.low.Pop()) // the largest of the small ones moves over
	if m.high.Len() > m.low.Len() {
		m.low.Push(m.high.Pop())
	}
}

// Value returns the median: O(1).
func (m *Median) Value() float64 {
	if m.low.Len() > m.high.Len() {
		return float64(m.low.Top())
	}
	return float64(m.low.Top()+m.high.Top()) / 2
}

func runningMedian() {
	fmt.Println("\n== 8. running median ==")
	m := NewMedian()
	for _, x := range []int{5, 15, 1, 3, 8, 7} {
		m.Add(x)
		fmt.Printf("+%d: %g  ", x, m.Value())
	}
	fmt.Println()
}

type job struct {
	name     string
	priority int
	index    int // where the job is in the heap; Swap, Push and Pop keep it up to date
}

type jobQueue []*job

func (q jobQueue) Len() int           { return len(q) }
func (q jobQueue) Less(i, j int) bool { return q[i].priority > q[j].priority }
func (q jobQueue) Swap(i, j int) {
	q[i], q[j] = q[j], q[i]
	q[i].index, q[j].index = i, j
}
func (q *jobQueue) Push(x any) {
	j := x.(*job)
	j.index = len(*q)
	*q = append(*q, j)
}
func (q *jobQueue) Pop() any {
	old := *q
	last := old[len(old)-1]
	old[len(old)-1] = nil // the array must not keep the job alive
	*q = old[:len(old)-1]
	last.index = -1
	return last
}

func changePriority() {
	fmt.Println("\n== 9. Fix and Remove ==")
	backup, mail, report := &job{name: "backup", priority: 1}, &job{name: "mail", priority: 5}, &job{name: "report", priority: 3}
	q := &jobQueue{}
	for _, j := range []*job{backup, mail, report} {
		heap.Push(q, j)
	}
	backup.priority = 9
	heap.Fix(q, backup.index) // O(log n)
	heap.Remove(q, report.index)
	for q.Len() > 0 {
		j := heap.Pop(q).(*job)
		fmt.Print(j.name, "(", j.priority, ") ")
	}
	fmt.Println()
}

func dijkstraPreview() {
	fmt.Println("\n== 10. Dijkstra's queue ==")
	type road struct{ to, km int }
	type entry struct{ km, town int }
	roads := [][]road{{{1, 4}, {2, 1}}, {{3, 1}}, {{1, 2}, {3, 5}}, {}}
	best := slices.Repeat([]int{1 << 60}, len(roads))
	best[0] = 0
	h := NewHeap(func(a, b entry) bool { return a.km < b.km }, entry{0, 0})
	for h.Len() > 0 {
		e := h.Pop()
		if e.km > best[e.town] {
			fmt.Printf("skip the old entry %+v\n", e)
			continue
		}
		for _, r := range roads[e.town] {
			if km := e.km + r.km; km < best[r.to] {
				best[r.to] = km
				h.Push(entry{km, r.to})
			}
		}
	}
	fmt.Println("distances from town 0:", best)
}
