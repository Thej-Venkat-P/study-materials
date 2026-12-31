package main

import (
	"io"
	"strconv"
	"sync"
	"testing"
)

// BenchmarkCache reads a map with 1,000 keys from all processors. In the mixed case,
// one of 100 operations writes.
func BenchmarkCache(b *testing.B) {
	keys := make([]string, 1000)
	for i := range keys {
		keys[i] = strconv.Itoa(i)
	}
	type cache struct {
		name  string
		load  func(string) int
		store func(string, int)
	}
	var mu sync.RWMutex
	plain := map[string]int{}
	var sm sync.Map
	caches := []cache{
		{"RWMutex", func(k string) int {
			mu.RLock()
			defer mu.RUnlock()
			return plain[k]
		}, func(k string, v int) {
			mu.Lock()
			defer mu.Unlock()
			plain[k] = v
		}},
		{"sync.Map", func(k string) int {
			v, _ := sm.Load(k)
			n, _ := v.(int)
			return n
		}, func(k string, v int) { sm.Store(k, v) }},
	}
	for _, c := range caches {
		for i, k := range keys {
			c.store(k, i)
		}
		for _, writes := range []int{0, 1} {
			b.Run("writes="+strconv.Itoa(writes)+"%/map="+c.name, func(b *testing.B) {
				b.RunParallel(func(pb *testing.PB) {
					for i := 0; pb.Next(); i++ {
						if i%100 < writes {
							c.store(keys[i%1000], i)
						} else {
							c.load(keys[i%1000])
						}
					}
				})
			})
		}
	}
}

// BenchmarkRender compares a new buffer per call with a buffer from the pool.
func BenchmarkRender(b *testing.B) {
	names := make([]string, 200)
	for i := range names {
		names[i] = "gopher"
	}
	b.Run("buffer=new", func(b *testing.B) {
		b.ReportAllocs()
		for b.Loop() {
			renderNew(io.Discard, names)
		}
	})
	b.Run("buffer=pool", func(b *testing.B) {
		b.ReportAllocs()
		for b.Loop() {
			render(io.Discard, names)
		}
	})
}
