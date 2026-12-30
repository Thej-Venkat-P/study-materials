package main

import (
	"fmt"
	"slices"
	"testing"
)

// go test -bench Fill ./examples/d01...
func BenchmarkFill(b *testing.B) {
	for _, n := range []int{10_000, 20_000, 40_000} {
		b.Run(fmt.Sprintf("front/n=%d", n), func(b *testing.B) {
			for b.Loop() {
				var s []int
				for i := range n {
					s = slices.Insert(s, 0, i)
				}
			}
		})
		b.Run(fmt.Sprintf("back/n=%d", n), func(b *testing.B) {
			for b.Loop() {
				var s []int
				for i := range n {
					s = append(s, i)
				}
				_ = s
			}
		})
	}
}

// go test -bench Lookup ./examples/d01...
func BenchmarkLookup(b *testing.B) {
	for _, n := range []int{8, 1_000, 100_000} {
		s := make([]int, n)
		set := make(map[int]bool, n)
		for i := range s {
			s[i] = 2 * i
			set[2*i] = true
		}
		b.Run(fmt.Sprintf("scan/n=%d", n), func(b *testing.B) {
			i := 0
			for b.Loop() {
				i = (i + 7919) % (2 * n) // half of the numbers are missing
				_ = slices.Contains(s, i)
			}
		})
		b.Run(fmt.Sprintf("binary/n=%d", n), func(b *testing.B) {
			i := 0
			for b.Loop() {
				i = (i + 7919) % (2 * n)
				_, _ = slices.BinarySearch(s, i)
			}
		})
		b.Run(fmt.Sprintf("map/n=%d", n), func(b *testing.B) {
			i := 0
			for b.Loop() {
				i = (i + 7919) % (2 * n)
				_ = set[i]
			}
		})
	}
}
