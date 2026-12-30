package main

import (
	"sync"
	"sync/atomic"
	"testing"
)

// What locks cost when all cores want them at the same time:
//
//	go test -bench . ./examples/i05_sync_and_the_memory_model

func BenchmarkAddMutex(b *testing.B) {
	var mu sync.Mutex
	n := 0
	b.RunParallel(func(pb *testing.PB) {
		for pb.Next() {
			mu.Lock()
			n++
			mu.Unlock()
		}
	})
}

func BenchmarkAddAtomic(b *testing.B) {
	var n atomic.Int64
	b.RunParallel(func(pb *testing.PB) {
		for pb.Next() {
			n.Add(1)
		}
	})
}

func BenchmarkAddMutexAlone(b *testing.B) {
	var mu sync.Mutex
	n := 0
	for b.Loop() {
		mu.Lock()
		n++
		mu.Unlock()
	}
}

func readers(b *testing.B, lock, unlock func()) {
	m := map[int]int{1: 1}
	b.RunParallel(func(pb *testing.PB) {
		for pb.Next() {
			lock()
			if m[1] != 1 {
				b.Fail()
			}
			unlock()
		}
	})
}

func BenchmarkReadMutex(b *testing.B) {
	var mu sync.Mutex
	readers(b, mu.Lock, mu.Unlock)
}

func BenchmarkReadRWMutex(b *testing.B) {
	var mu sync.RWMutex
	readers(b, mu.RLock, mu.RUnlock)
}
