package main

import (
	"iter"
	"slices"
	"testing"
)

// Four ways to add up 1,000 numbers:
//
//	go test -bench . ./examples/i02...

var numbers = slices.Collect(Take(Naturals(), 1000))

func add(b *testing.B, sum func() int) {
	for b.Loop() {
		if got := sum(); got != 500500 {
			b.Fatal(got)
		}
	}
}

func BenchmarkSlice(b *testing.B) {
	add(b, func() int {
		total := 0
		for _, v := range numbers {
			total += v
		}
		return total
	})
}

func BenchmarkIterator(b *testing.B) {
	add(b, func() int {
		total := 0
		for v := range slices.Values(numbers) {
			total += v
		}
		return total
	})
}

func BenchmarkThreeSteps(b *testing.B) {
	add(b, func() int {
		same := func(n int) int { return n }
		total := 0
		for v := range Take(Map(Map(slices.Values(numbers), same), same), 1000) {
			total += v
		}
		return total
	})
}

func BenchmarkPull(b *testing.B) {
	add(b, func() int {
		next, stop := iter.Pull(slices.Values(numbers))
		defer stop()
		total := 0
		for v, ok := next(); ok; v, ok = next() {
			total += v
		}
		return total
	})
}
