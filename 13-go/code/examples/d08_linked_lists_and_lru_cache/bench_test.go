package main

import (
	"container/list"
	"math/rand/v2"
	"slices"
	"testing"
)

const n = 100_000

// Adding up 100,000 numbers.

func BenchmarkSumSlice(b *testing.B) {
	s := make([]int, n)
	for b.Loop() {
		sum := 0
		for _, v := range s {
			sum += v
		}
		_ = sum
	}
}

func BenchmarkSumList(b *testing.B) {
	head := fromSlice(make([]int, n)...)
	for b.Loop() {
		sum := 0
		for x := head; x != nil; x = x.Next {
			sum += x.Val
		}
		_ = sum
	}
}

// The same list, but neighbours in the list aren't neighbours in memory.
func BenchmarkSumListScattered(b *testing.B) {
	all := make([]*ListNode, n)
	for i := range all {
		all[i] = &ListNode{}
	}
	r := rand.New(rand.NewPCG(1, 2))
	r.Shuffle(n, func(i, j int) { all[i], all[j] = all[j], all[i] })
	for i := range n - 1 {
		all[i].Next = all[i+1]
	}
	for b.Loop() {
		sum := 0
		for x := all[0]; x != nil; x = x.Next {
			sum += x.Val
		}
		_ = sum
	}
}

// Building a sequence of 100,000 numbers, one by one.

func BenchmarkBuildSlice(b *testing.B) {
	for b.Loop() {
		var s []int
		for i := range n {
			s = append(s, i)
		}
		if len(s) != n {
			b.Fatal(len(s))
		}
	}
}

func BenchmarkBuildContainerList(b *testing.B) {
	for b.Loop() {
		l := list.New()
		for i := range n {
			l.PushBack(i)
		}
	}
}

// Inserting one value in the middle of 100,000 and taking it out again.

func BenchmarkInsertMiddleSlice(b *testing.B) {
	s := make([]int, n, n+1)
	for b.Loop() {
		s = slices.Insert(s, n/2, 7)
		s = slices.Delete(s, n/2, n/2+1)
	}
}

func BenchmarkInsertMiddleList(b *testing.B) {
	head := fromSlice(make([]int, n)...)
	for b.Loop() {
		x := head
		for range n / 2 {
			x = x.Next
		}
		insertAfter(x, 7)
		deleteAfter(x)
	}
}
