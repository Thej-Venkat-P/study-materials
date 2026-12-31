// Garbage keeps a tree in memory and produces about 2 GB of garbage next to it. Try:
//
//	go build -o garbage ./examples/a01.../garbage
//	./garbage
//	GOGC=400 ./garbage
//	GOGC=off GOMEMLIMIT=300MiB ./garbage
//	GODEBUG=gctrace=1 ./garbage
package main

import (
	"fmt"
	"runtime/metrics"
	"time"
)

type tree struct {
	left, right *tree
	value       int
}

func build(depth int) *tree {
	if depth == 0 {
		return nil
	}
	return &tree{build(depth - 1), build(depth - 1), depth}
}

func (t *tree) count() int {
	if t == nil {
		return 0
	}
	return t.left.count() + 1 + t.right.count()
}

func main() {
	start := time.Now()
	live := build(21) // about 2 million nodes stay in use
	nodes := 0
	for range 1200 {
		nodes += build(16).count() // about 65 thousand nodes, used once
	}

	samples := []metrics.Sample{
		{Name: "/gc/cycles/total:gc-cycles"},
		{Name: "/memory/classes/total:bytes"},
		{Name: "/cpu/classes/gc/total:cpu-seconds"},
		{Name: "/cpu/classes/gc/mark/idle:cpu-seconds"}, // on processors that had nothing else to do
	}
	metrics.Read(samples)
	all, idle := samples[2].Value.Float64(), samples[3].Value.Float64()
	fmt.Printf("%.2f s, %d collections, %d MB of memory, collector: %.2f s CPU + %.2f s on idle processors\n",
		time.Since(start).Seconds(), samples[0].Value.Uint64(), samples[1].Value.Uint64()>>20, all-idle, idle)
	if live.count()+nodes == 0 {
		fmt.Println("never printed: this line only uses the results")
	}
}
