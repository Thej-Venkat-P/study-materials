package main

import (
	"runtime"
	"testing"
)

// BenchmarkSwitch passes a ball between two goroutines: two switches per round.
// With LockOSThread each goroutine has its own thread, so the operating system has to switch.
func BenchmarkSwitch(b *testing.B) {
	for _, bc := range []struct {
		name string
		lock bool
	}{{"goroutines", false}, {"threads", true}} {
		b.Run("between="+bc.name, func(b *testing.B) {
			ping, pong := make(chan int), make(chan int)
			go func() {
				if bc.lock {
					runtime.LockOSThread()
				}
				for v := range ping {
					pong <- v
				}
			}()
			if bc.lock {
				runtime.LockOSThread()
				defer runtime.UnlockOSThread()
			}
			for b.Loop() {
				ping <- 1
				<-pong
			}
			close(ping)
		})
	}
}

// BenchmarkCollect measures one full collection while 80 MB are in use.
func BenchmarkCollect(b *testing.B) {
	const n = 10_000_000
	b.Run("live=numbers", func(b *testing.B) {
		numbers := make([]int, n)
		for b.Loop() {
			runtime.GC()
		}
		runtime.KeepAlive(numbers)
	})
	b.Run("live=pointers", func(b *testing.B) {
		pointers := make([]*int, n)
		for i := range pointers {
			pointers[i] = new(i)
		}
		for b.Loop() {
			runtime.GC()
		}
		runtime.KeepAlive(pointers)
	})
}
