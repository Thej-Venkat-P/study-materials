// Memory layout and performance: a runnable tour of the lesson.
//
//	go run ./examples/a02...
//	go test -run '^$' -bench . ./examples/a02...
//
// The folder escape shows the decisions of the compiler, report is the program that gets
// faster with pprof, and sieve holds the same algorithm in Go, Python and Rust.
package main

import (
	"fmt"
	"maps"
	"testing"
	"unsafe"

	"example.com/studygo/examples/a02_memory_layout_and_performance/escape"
	"example.com/studygo/examples/a02_memory_layout_and_performance/report"
)

func main() {
	layout()
	allocations()
	reports()
}

// Loose has its fields in the order in which somebody thought of them.
type Loose struct {
	Active bool
	ID     int64
	Kind   uint8
	Price  float64
	Sold   bool
}

// Tight has the same fields, the large ones first.
type Tight struct {
	ID     int64
	Price  float64
	Active bool
	Kind   uint8
	Sold   bool
}

func layout() {
	fmt.Println("== 1. gaps between the fields ==")
	var l Loose
	fmt.Println("Active", unsafe.Offsetof(l.Active), "ID", unsafe.Offsetof(l.ID),
		"Kind", unsafe.Offsetof(l.Kind), "Price", unsafe.Offsetof(l.Price), "Sold", unsafe.Offsetof(l.Sold))
	fmt.Println("Loose:", unsafe.Sizeof(Loose{}), "bytes, Tight:", unsafe.Sizeof(Tight{}), "bytes")
}

var (
	keepPoint *escape.Point
	keepInts  []int
	keepAny   any
)

func allocations() {
	fmt.Println("\n== 2. counting allocations ==")
	count := func(name string, f func()) {
		fmt.Printf("%-28s %v\n", name, testing.AllocsPerRun(100, f))
	}
	count("pointer that stays local", func() { escape.Local() })
	count("pointer that is stored", func() { keepPoint = escape.New(3, 4) })
	count("struct in an interface", func() { keepAny = *keepPoint })
	count("append 1000 numbers", func() {
		var s []int
		for i := range 1000 {
			s = append(s, i)
		}
		keepInts = s
	})
	count("the same with make", func() {
		s := make([]int, 0, 1000)
		for i := range 1000 {
			s = append(s, i)
		}
		keepInts = s
	})
	fmt.Println(*keepPoint, keepAny, len(keepInts))
}

func reports() {
	fmt.Println("\n== 3. three versions, one answer ==")
	lines := report.Lines(1000)
	fmt.Println(lines[2])
	v1, err1 := report.V1(lines)
	v2, err2 := report.V2(lines)
	v3, err3 := report.V3(lines)
	fmt.Println(v3)
	fmt.Println("all equal:", maps.Equal(v1, v2) && maps.Equal(v2, v3), err1, err2, err3)
}
