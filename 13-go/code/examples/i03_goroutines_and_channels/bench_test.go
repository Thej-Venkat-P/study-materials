package main

import (
	"runtime"
	"sync"
	"testing"
)

// What goroutines and channels cost:
//
//	go test -bench . ./examples/i03...

func BenchmarkStartAndWait(b *testing.B) {
	for b.Loop() {
		var wg sync.WaitGroup
		wg.Go(func() {})
		wg.Wait()
	}
}

func handOver(b *testing.B, ch chan int) {
	go func() {
		defer close(ch)
		for i := range b.N {
			ch <- i
		}
	}()
	for range ch {
	}
}

func BenchmarkUnbuffered(b *testing.B) { handOver(b, make(chan int)) }

func BenchmarkBuffered100(b *testing.B) { handOver(b, make(chan int, 100)) }

// BenchmarkWaiting measures the memory of 100,000 goroutines that wait.
func BenchmarkWaiting(b *testing.B) {
	const n = 100_000
	for b.Loop() {
		var before, after runtime.MemStats
		stop := make(chan struct{})
		var ready, done sync.WaitGroup
		runtime.GC()
		runtime.ReadMemStats(&before)
		ready.Add(n)
		for range n {
			done.Go(func() { ready.Done(); <-stop })
		}
		ready.Wait()
		runtime.ReadMemStats(&after)
		used := after.StackInuse + after.HeapInuse - before.StackInuse - before.HeapInuse
		b.ReportMetric(float64(used)/n, "bytes/goroutine")
		close(stop)
		done.Wait()
	}
}
