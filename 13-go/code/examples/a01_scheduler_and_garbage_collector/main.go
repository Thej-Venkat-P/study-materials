// Scheduler and garbage collector: a runnable tour of the lesson.
//
//	go run ./examples/a01...
//	go test -run '^$' -bench . ./examples/a01...
//
// The folder garbage holds a second program, for the experiments with GOGC and GOMEMLIMIT.
package main

import (
	"fmt"
	"os"
	"runtime"
	"runtime/debug"
	"runtime/metrics"
	"sync"
	"sync/atomic"
	"time"
	"unsafe"
	"weak"
)

func main() {
	manyGoroutines()
	preemption()
	waiting()
	growingStacks()
	reachable()
	heapGoal()
	memoryLimit()
}

// metric reads one whole number from the runtime.
func metric(name string) int {
	s := []metrics.Sample{{Name: name}}
	metrics.Read(s)
	return int(s[0].Value.Uint64())
}

const (
	threads    = "/sched/threads/total:threads" // since Go 1.26
	stackBytes = "/memory/classes/heap/stacks:bytes"
	gcCycles   = "/gc/cycles/total:gc-cycles"
	liveHeap   = "/gc/heap/live:bytes"
	goalHeap   = "/gc/heap/goal:bytes"
)

func manyGoroutines() {
	fmt.Println("== 1. many goroutines, few threads ==")
	const n = 10_000
	before := metric(stackBytes)
	stop := make(chan struct{})
	var wg sync.WaitGroup
	for range n {
		wg.Go(func() { <-stop })
	}
	fmt.Println("goroutines:", runtime.NumGoroutine())
	fmt.Println("fewer than 50 threads:", metric(threads) < 50)
	fmt.Println("KB of stack for each:", (metric(stackBytes)-before)/n/1024)
	close(stop)
	wg.Wait()
}

func preemption() {
	fmt.Println("\n== 2. nobody keeps the processor ==")
	old := runtime.GOMAXPROCS(1) // one P: only one goroutine can run at a time
	defer runtime.GOMAXPROCS(old)

	var stop atomic.Bool
	rounds := 0
	done := make(chan struct{})
	go func() {
		defer close(done)
		for !stop.Load() { // never waits, never calls a function
			rounds++
		}
	}()
	time.Sleep(time.Millisecond) // main gives its P away
	fmt.Println("main is back")
	stop.Store(true)
	<-done
	fmt.Println("the loop did more than 1000 rounds:", rounds > 1000)
}

func waiting() {
	fmt.Println("\n== 3. two ways to wait ==")
	const n = 200
	before := metric(threads)
	var wg sync.WaitGroup
	var writers []*os.File
	for range n {
		r, w, err := os.Pipe()
		if err != nil {
			panic(err)
		}
		writers = append(writers, w)
		wg.Go(func() {
			defer r.Close()
			r.Read(make([]byte, 1)) // nothing to read: the goroutine waits
		})
	}
	time.Sleep(50 * time.Millisecond)
	fmt.Println("200 goroutines wait for a pipe, fewer than 20 new threads:", metric(threads)-before < 20)
	for _, w := range writers {
		w.Close()
	}
	wg.Wait()

	before = metric(threads)
	release := blockInSystemCalls(n)
	time.Sleep(50 * time.Millisecond)
	fmt.Println("200 goroutines block in a system call, at least 180 new threads:", metric(threads)-before >= 180)
	release()
}

// depth calls itself n times. Every call needs its own piece of stack.
func depth(n int) int {
	if n == 0 {
		return 0
	}
	return 1 + depth(n-1)
}

func growingStacks() {
	fmt.Println("\n== 4. stacks grow and move ==")
	done := make(chan struct{})
	go func() {
		defer close(done)
		x := 42
		before := uintptr(unsafe.Pointer(&x)) // the address as a plain number
		fmt.Println("depth:", depth(1_000_000))
		after := uintptr(unsafe.Pointer(&x))
		fmt.Println("x is still", x, "and has moved:", before != after)
	}()
	<-done
}

type node struct {
	next *node
	_    [1 << 20]byte // 1 MB, only to be large
}

func reachable() {
	fmt.Println("\n== 5. what the collector keeps ==")
	a, b := &node{}, &node{}
	a.next, b.next = b, a // a cycle: each one points to the other
	watch := weak.Make(a) // since Go 1.24: knows a, but doesn't keep it alive

	runtime.GC()
	fmt.Println("a is still there:", watch.Value() != nil)
	runtime.KeepAlive(a) // the last use of a and b

	runtime.GC()
	fmt.Println("a is still there:", watch.Value() != nil)
}

var kept []byte // a global variable is a root

func heapGoal() {
	fmt.Println("\n== 6. GOGC sets the goal ==")
	kept = make([]byte, 100<<20)
	fmt.Println("in use:", len(kept)>>20, "MB")
	for _, percent := range []int{50, 100, 400} {
		debug.SetGCPercent(percent) // the same as the variable GOGC
		runtime.GC()
		fmt.Printf("GOGC=%-3d live %d MB, next collection at %d MB\n",
			percent, metric(liveHeap)>>20, metric(goalHeap)>>20)
	}
	kept = nil
	debug.SetGCPercent(100)
	runtime.GC()
}

// litter allocates mb megabytes and keeps none of them.
func litter(mb int) {
	for range mb {
		kept = make([]byte, 1<<20)
	}
	kept = nil
}

func memoryLimit() {
	fmt.Println("\n== 7. GOMEMLIMIT is a brake ==")
	defer debug.SetGCPercent(debug.SetGCPercent(-1)) // GOGC=off
	before := metric(gcCycles)
	litter(200)
	fmt.Println("no limit, collections:", metric(gcCycles)-before)

	defer debug.SetMemoryLimit(debug.SetMemoryLimit(100 << 20)) // GOMEMLIMIT=100MiB
	before = metric(gcCycles)
	litter(200)
	fmt.Println("limit of 100 MiB, at least one collection:", metric(gcCycles)-before > 0)
}
