package main

import (
	"math"
	"runtime"
	"slices"
	"sync"
	"testing"
)

const benchDim = 384 // a common size for small embedding models

// 100,000 vectors with 384 numbers each: 154 MB.
var big = sync.OnceValue(func() *Index { return randomIndex(100_000, benchDim) })

func BenchmarkDot(b *testing.B) {
	x := big()
	query, vec := x.data[:benchDim], x.data[benchDim:2*benchDim]
	for _, f := range dots {
		b.Run(f.name, func(b *testing.B) {
			for b.Loop() {
				f.dot(query, vec)
			}
		})
	}
}

// All vectors, but no list of the best: this is the work that NumPy does in data @ query.
func BenchmarkScan(b *testing.B) {
	x := big()
	query := slices.Clone(x.data[:benchDim])
	scores := make([]float32, x.Len())
	for _, f := range dots {
		b.Run(f.name, func(b *testing.B) {
			for b.Loop() {
				for i := range scores {
					scores[i] = f.dot(query, x.data[i*benchDim:(i+1)*benchDim])
				}
			}
		})
	}
}

func BenchmarkSearch(b *testing.B) {
	x := big()
	query := slices.Clone(x.data[:benchDim])
	b.Run("1", func(b *testing.B) {
		for b.Loop() {
			x.Search(query, 10)
		}
	})
	b.Run("all", func(b *testing.B) {
		for b.Loop() {
			x.SearchParallel(query, 10, runtime.GOMAXPROCS(0))
		}
	})
}

func TestDotsAgree(t *testing.T) {
	x := randomIndex(2, 1000)
	for n := range 200 {
		a, c := x.data[:n], x.data[1000:1000+n]
		want := float64(Dot(a, c))
		for _, f := range dots {
			if got := float64(f.dot(a, c)); math.Abs(got-want) > 1e-5 {
				t.Errorf("%s with %d numbers = %g, want %g", f.name, n, got, want)
			}
		}
	}
}
