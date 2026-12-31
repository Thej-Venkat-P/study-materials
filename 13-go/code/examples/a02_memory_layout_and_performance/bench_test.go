package main

import (
	"sync"
	"sync/atomic"
	"testing"
)

const size = 4000

// BenchmarkGrid adds up 16 million numbers, once along the rows and once along the columns.
func BenchmarkGrid(b *testing.B) {
	flat := make([]int, size*size)
	grid := make([][]int, size)
	for r := range grid {
		grid[r] = flat[r*size : (r+1)*size]
	}
	b.Run("order=rows", func(b *testing.B) {
		for b.Loop() {
			total := 0
			for _, row := range grid {
				for _, v := range row {
					total += v
				}
			}
			flat[0] = total
		}
	})
	b.Run("order=columns", func(b *testing.B) {
		for b.Loop() {
			total := 0
			for c := range size {
				for r := range size {
					total += grid[r][c]
				}
			}
			flat[0] = total
		}
	})
}

type particle struct {
	speed float64
	_     [3]float64 // the position, not used here
}

// BenchmarkSum adds up one field of a million particles in three arrangements.
func BenchmarkSum(b *testing.B) {
	const n = 1_000_000
	values := make([]particle, n)
	b.Run("in=values", func(b *testing.B) {
		for b.Loop() {
			total := 0.0
			for i := range values {
				total += values[i].speed
			}
			values[0].speed = total
		}
	})
	pointers := make([]*particle, n)
	for i := range pointers {
		// 7919 and n have no common factor, so every place is filled, in a scattered order.
		pointers[i*7919%n] = &particle{speed: 1}
	}
	b.Run("in=pointers", func(b *testing.B) {
		for b.Loop() {
			total := 0.0
			for _, p := range pointers {
				total += p.speed
			}
			pointers[0].speed = total
		}
	})
}

// BenchmarkCounters lets two goroutines count, each one with its own counter.
func BenchmarkCounters(b *testing.B) {
	run := func(b *testing.B, one, two *atomic.Int64) {
		for b.Loop() {
			var wg sync.WaitGroup
			for _, c := range []*atomic.Int64{one, two} {
				wg.Go(func() {
					for range 100_000 {
						c.Add(1)
					}
				})
			}
			wg.Wait()
		}
	}
	b.Run("apart=8", func(b *testing.B) {
		var c struct{ one, two atomic.Int64 }
		run(b, &c.one, &c.two)
	})
	b.Run("apart=64", func(b *testing.B) {
		var c struct {
			one atomic.Int64
			_   [56]byte // fills the cache line
			two atomic.Int64
		}
		run(b, &c.one, &c.two)
	})
}
