// Package a02 holds the exercises for "Memory layout and performance".
// Replace each TODO with your solution, then run
//
//	go test ./exercises/a02...
package a02

import (
	"fmt"
	"strconv"
	"strings"
)

// Order is one order of a shop. Programs keep millions of them in a slice.
type Order struct { // TODO: exercise 1, make it smaller without removing anything
	Paid     bool
	Total    int64
	Country  [2]byte
	Items    int32
	Customer int64
	Gift     bool
}

// Field describes a field of a struct: how many bytes it has, and the number
// that its address must be a multiple of.
type Field struct{ Size, Align int }

// Layout returns the offset of every field and the size of the whole struct.
func Layout(fields []Field) (offsets []int, size int) {
	return nil, 0 // TODO: exercise 2
}

// NewGrid returns a grid full of zeros. All rows lie in one block of memory, one after another.
// An append to one row must not change the next row.
func NewGrid(rows, cols int) [][]float64 { // TODO: exercise 3, use one block
	grid := make([][]float64, rows)
	for r := range grid {
		grid[r] = make([]float64, cols)
	}
	return grid
}

// Entry is one line of the log.
type Entry struct {
	Method, Path string
	Status, MS   int
}

// ParseLine reads a line such as "GET /shop 200 12ms", without a single allocation.
func ParseLine(line string) (Entry, error) { // TODO: exercise 4, get rid of the allocations
	parts := strings.Split(line, " ")
	if len(parts) != 4 || !strings.HasSuffix(parts[3], "ms") {
		return Entry{}, fmt.Errorf("bad line %q", line)
	}
	code, err1 := strconv.Atoi(parts[2])
	ms, err2 := strconv.Atoi(strings.ReplaceAll(parts[3], "ms", ""))
	if err1 != nil || err2 != nil {
		return Entry{}, fmt.Errorf("bad line %q", line)
	}
	return Entry{parts[0], parts[1], code, ms}, nil
}

// CountPrimes returns how many prime numbers are smaller than n.
// It needs one bit for every odd number, so about n/16 bytes.
func CountPrimes(n int) int {
	return 0 // TODO: exercise 5
}
