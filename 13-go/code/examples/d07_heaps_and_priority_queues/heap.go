package main

// Heap is a binary heap for any type. before(a, b) says whether a comes out before b.
type Heap[T any] struct {
	data   []T
	before func(a, b T) bool
}

// NewHeap builds a heap from the values in O(n).
func NewHeap[T any](before func(a, b T) bool, values ...T) *Heap[T] {
	h := &Heap[T]{data: values, before: before}
	for i := len(values)/2 - 1; i >= 0; i-- {
		h.down(i)
	}
	return h
}

// Len returns the number of values.
func (h *Heap[T]) Len() int { return len(h.data) }

// Top returns the first value without removing it. The heap must not be empty.
func (h *Heap[T]) Top() T { return h.data[0] }

// Push adds v in O(log n).
func (h *Heap[T]) Push(v T) {
	h.data = append(h.data, v)
	i := len(h.data) - 1
	for i > 0 {
		parent := (i - 1) / 2
		if !h.before(h.data[i], h.data[parent]) {
			break
		}
		h.data[i], h.data[parent] = h.data[parent], h.data[i]
		i = parent
	}
}

// Pop removes and returns the first value in O(log n). The heap must not be empty.
func (h *Heap[T]) Pop() T {
	top, last := h.data[0], len(h.data)-1
	h.data[0] = h.data[last]
	clear(h.data[last:]) // don't keep a pointer alive behind the end
	h.data = h.data[:last]
	h.down(0)
	return top
}

// down moves the value at i to its place among the values below it.
func (h *Heap[T]) down(i int) {
	for {
		first := i
		for child := 2*i + 1; child <= 2*i+2 && child < len(h.data); child++ {
			if h.before(h.data[child], h.data[first]) {
				first = child
			}
		}
		if first == i {
			return
		}
		h.data[i], h.data[first] = h.data[first], h.data[i]
		i = first
	}
}
