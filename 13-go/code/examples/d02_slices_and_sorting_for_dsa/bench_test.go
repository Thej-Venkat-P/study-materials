package main

import (
	"cmp"
	"math/rand/v2"
	"slices"
	"sort"
	"testing"
)

// go test -bench Delete ./examples/d02...
func BenchmarkDelete(b *testing.B) {
	const n = 100_000
	even := func(v int) bool { return v%2 == 0 }
	b.Run("Delete in a loop", func(b *testing.B) {
		for b.Loop() {
			s := numbers(n)
			for i := len(s) - 1; i >= 0; i-- {
				if even(s[i]) {
					s = slices.Delete(s, i, i+1)
				}
			}
		}
	})
	b.Run("DeleteFunc", func(b *testing.B) {
		for b.Loop() {
			_ = slices.DeleteFunc(numbers(n), even)
		}
	})
}

func numbers(n int) []int {
	s := make([]int, n)
	for i := range s {
		s[i] = i
	}
	return s
}

// go test -bench Sort ./examples/d02...
func BenchmarkSort(b *testing.B) {
	random := rand.New(rand.NewPCG(1, 2)).Perm(1_000_000)
	s := make([]int, len(random))
	b.Run("slices.Sort", func(b *testing.B) {
		for b.Loop() {
			copy(s, random)
			slices.Sort(s)
		}
	})
	b.Run("slices.SortFunc", func(b *testing.B) {
		for b.Loop() {
			copy(s, random)
			slices.SortFunc(s, func(x, y int) int { return cmp.Compare(x, y) })
		}
	})
	b.Run("slices.SortStableFunc", func(b *testing.B) {
		for b.Loop() {
			copy(s, random)
			slices.SortStableFunc(s, func(x, y int) int { return cmp.Compare(x, y) })
		}
	})
	b.Run("sort.Slice", func(b *testing.B) {
		for b.Loop() {
			copy(s, random)
			sort.Slice(s, func(i, j int) bool { return s[i] < s[j] })
		}
	})
}

// go test -bench Grid ./examples/d02...
func BenchmarkGrid(b *testing.B) {
	const n = 3000
	grid := make([][]int, n)
	for r := range grid {
		grid[r] = numbers(n)
	}
	flat := make([]int, n*n)
	b.Run("row by row", func(b *testing.B) {
		for b.Loop() {
			sum := 0
			for r := range n {
				for c := range n {
					sum += grid[r][c]
				}
			}
			_ = sum
		}
	})
	b.Run("column by column", func(b *testing.B) {
		for b.Loop() {
			sum := 0
			for c := range n {
				for r := range n {
					sum += grid[r][c]
				}
			}
			_ = sum
		}
	})
	b.Run("flat", func(b *testing.B) {
		for b.Loop() {
			sum := 0
			for r := range n {
				for c := range n {
					sum += flat[r*n+c]
				}
			}
			_ = sum
		}
	})
}
