package main

import (
	"fmt"
	"math/rand/v2"
	"runtime"
	"testing"
)

// go test -bench Lookup ./examples/d05...
func BenchmarkLookup(b *testing.B) {
	for _, n := range []int{100, 10_000, 1_000_000} {
		order := rand.New(rand.NewPCG(1, 2)).Perm(n)
		m := make(map[int]bool, n)
		s := make([]bool, n)
		for _, v := range order {
			m[v], s[v] = true, true
		}
		b.Run(fmt.Sprintf("map/n=%d", n), func(b *testing.B) {
			i, hits := 0, 0
			for b.Loop() {
				if m[order[i]] {
					hits++
				}
				if i++; i == n {
					i = 0
				}
			}
		})
		b.Run(fmt.Sprintf("slice of bool/n=%d", n), func(b *testing.B) {
			i, hits := 0, 0
			for b.Loop() {
				if s[order[i]] {
					hits++
				}
				if i++; i == n {
					i = 0
				}
			}
		})
	}
}

// go test -bench Fill -benchmem ./examples/d05...
func BenchmarkFill(b *testing.B) {
	const n = 100_000
	b.Run("empty map", func(b *testing.B) {
		for b.Loop() {
			m := map[int]int{}
			for i := range n {
				m[i] = i
			}
		}
	})
	b.Run("with a size hint", func(b *testing.B) {
		for b.Loop() {
			m := make(map[int]int, n)
			for i := range n {
				m[i] = i
			}
		}
	})
}

// go test -bench Visited -benchmem ./examples/d05...
func BenchmarkVisited(b *testing.B) {
	const rows, cols = 300, 300
	b.Run("map with struct key", func(b *testing.B) {
		for b.Loop() {
			visited := map[cell]bool{}
			for r := range rows {
				for c := range cols {
					visited[cell{r, c}] = true
				}
			}
		}
	})
	b.Run("flat slice", func(b *testing.B) {
		for b.Loop() {
			visited := make([]bool, rows*cols)
			for r := range rows {
				for c := range cols {
					visited[r*cols+c] = true
				}
			}
			_ = visited
		}
	})
}

// used returns the memory on the heap in MB, after a garbage collection.
func used() int {
	runtime.GC()
	var s runtime.MemStats
	runtime.ReadMemStats(&s)
	return int(s.HeapAlloc) / 1_000_000
}

// go test -run Memory -v ./examples/d05...
func TestMemory(t *testing.T) {
	const n = 1_000_000
	before := used()
	m := map[int]int{}
	for i := range n {
		m[i] = i
	}
	full := used() - before
	for i := range n {
		delete(m, i)
	}
	deleted := used() - before
	clear(m)
	cleared := used() - before
	m[1] = 1 // m is still in use, so the collector had to keep it
	m = map[int]int{}
	fresh := used() - before
	t.Logf("full: %d MB, all deleted: %d MB, cleared: %d MB, new map: %d MB", full, deleted, cleared, fresh)
	m[1] = 1
}

// go test -run SetSize -v ./examples/d05...
func TestSetSize(t *testing.T) {
	const n = 1_000_000
	start := used()
	a := map[int]bool{}
	for i := range n {
		a[i] = true
	}
	withBool := used() - start
	b := map[int]struct{}{}
	for i := range n {
		b[i] = struct{}{}
	}
	withStruct := used() - start - withBool
	t.Logf("%d keys as map[int]bool: %d MB, as map[int]struct{}: %d MB", n, withBool, withStruct)
	a[1], b[1] = true, struct{}{} // both are still in use
}
