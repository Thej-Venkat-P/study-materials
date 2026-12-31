// Package a02 holds the solutions for "Memory layout and performance".
package a02

import (
	"fmt"
	"math/bits"
	"strconv"
	"strings"
)

// Order is one order of a shop. Programs keep millions of them in a slice.
type Order struct {
	Total    int64
	Customer int64
	Items    int32
	Country  [2]byte
	Paid     bool
	Gift     bool
}

// Field describes a field of a struct: how many bytes it has, and the number
// that its address must be a multiple of.
type Field struct{ Size, Align int }

// Layout returns the offset of every field and the size of the whole struct.
func Layout(fields []Field) (offsets []int, size int) {
	largest := 1
	for _, f := range fields {
		size = roundUp(size, f.Align)
		offsets = append(offsets, size)
		size += f.Size
		largest = max(largest, f.Align)
	}
	return offsets, roundUp(size, largest)
}

// roundUp returns the next multiple of m that isn't smaller than n.
func roundUp(n, m int) int { return (n + m - 1) / m * m }

// NewGrid returns a grid full of zeros. All rows lie in one block of memory, one after another.
// An append to one row must not change the next row.
func NewGrid(rows, cols int) [][]float64 {
	block := make([]float64, rows*cols)
	grid := make([][]float64, rows)
	for r := range grid {
		grid[r] = block[r*cols : (r+1)*cols : (r+1)*cols]
	}
	return grid
}

// Entry is one line of the log.
type Entry struct {
	Method, Path string
	Status, MS   int
}

// ParseLine reads a line such as "GET /shop 200 12ms", without a single allocation.
func ParseLine(line string) (Entry, error) {
	method, rest, _ := strings.Cut(line, " ")
	path, rest, _ := strings.Cut(rest, " ")
	status, last, _ := strings.Cut(rest, " ")
	digits, ok := strings.CutSuffix(last, "ms")
	code, err1 := strconv.Atoi(status)
	ms, err2 := strconv.Atoi(digits)
	if !ok || err1 != nil || err2 != nil {
		return Entry{}, fmt.Errorf("bad line %q", line)
	}
	return Entry{method, path, code, ms}, nil
}

// CountPrimes returns how many prime numbers are smaller than n.
// It needs one bit for every odd number, so about n/16 bytes.
func CountPrimes(n int) int {
	if n <= 2 {
		return 0
	}
	half := n / 2 // the odd numbers below n are 1, 3, 5, …; number i is 2*i+1
	composite := make([]uint64, (half+63)/64)
	for i := 1; (2*i+1)*(2*i+1) < n; i++ {
		if composite[i/64]>>(i%64)&1 == 1 {
			continue
		}
		p := 2*i + 1
		for j := p * p / 2; j < half; j += p {
			composite[j/64] |= 1 << (j % 64)
		}
	}
	count := half // 2 takes the place of 1, which isn't a prime number
	for _, word := range composite {
		count -= bits.OnesCount64(word)
	}
	return count
}
