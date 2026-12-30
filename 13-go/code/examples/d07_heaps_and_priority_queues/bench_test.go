package main

import (
	"cmp"
	"container/heap"
	"math/rand/v2"
	"slices"
	"testing"
)

func numbers(n int) []int {
	r := rand.New(rand.NewPCG(1, 2))
	s := make([]int, n)
	for i := range s {
		s[i] = r.IntN(1_000_000)
	}
	return s
}

// Every benchmark puts 10,000 numbers in and takes them all out again, in order.

func BenchmarkContainerHeap(b *testing.B) {
	nums := numbers(10_000)
	for b.Loop() {
		h := make(MinHeap, 0, len(nums))
		for _, x := range nums {
			heap.Push(&h, x)
		}
		for h.Len() > 0 {
			_ = heap.Pop(&h).(int)
		}
	}
}

func BenchmarkGenericHeap(b *testing.B) {
	nums := numbers(10_000)
	for b.Loop() {
		h := NewHeap(cmp.Less[int])
		h.data = make([]int, 0, len(nums))
		for _, x := range nums {
			h.Push(x)
		}
		for h.Len() > 0 {
			h.Pop()
		}
	}
}

func BenchmarkSort(b *testing.B) {
	nums := numbers(10_000)
	for b.Loop() {
		slices.Sort(slices.Clone(nums))
	}
}

// The 10 largest of 100,000 numbers.

func BenchmarkTopKHeap(b *testing.B) {
	nums := numbers(100_000)
	for b.Loop() {
		largest(nums, 10)
	}
}

func BenchmarkTopKSort(b *testing.B) {
	nums := numbers(100_000)
	for b.Loop() {
		s := slices.Clone(nums)
		slices.Sort(s)
		_ = s[len(s)-10:]
	}
}
