// Package dsa23 holds the Go templates of the DSA lesson "Advanced data structures".
//
// Lesson: 08-dsa/23_advanced_data_structures.ipynb, section "In Go". Run: go test ./solutions/dsa_23...
package dsa23

import (
	"cmp"
	"math/bits"
	"slices"
)

// NumArray is LeetCode 307, Range Sum Query - Mutable, as a bottom-up segment tree.
type NumArray struct {
	n    int
	tree []int // the values are in tree[n:], node i covers 2i and 2i+1
}

// Constructor builds the tree in O(n).
func Constructor(nums []int) NumArray {
	n := len(nums)
	tree := make([]int, 2*n)
	copy(tree[n:], nums)
	for i := n - 1; i > 0; i-- {
		tree[i] = tree[2*i] + tree[2*i+1]
	}
	return NumArray{n, tree}
}

// Update sets value index to val and repairs the sums above it.
func (a *NumArray) Update(index int, val int) {
	i := index + a.n
	a.tree[i] = val
	for i /= 2; i > 0; i /= 2 {
		a.tree[i] = a.tree[2*i] + a.tree[2*i+1]
	}
}

// SumRange adds up the values left to right, both included.
func (a *NumArray) SumRange(left int, right int) int {
	sum := 0
	for l, r := left+a.n, right+a.n+1; l < r; l, r = l/2, r/2 {
		if l%2 == 1 {
			sum += a.tree[l] // l is a right child: its parent covers too much
			l++
		}
		if r%2 == 1 {
			r--
			sum += a.tree[r]
		}
	}
	return sum
}

type booking struct{ start, end int }

// MyCalendar is LeetCode 729, My Calendar I: the bookings in a slice, sorted by start.
type MyCalendar struct{ bookings []booking }

// NewMyCalendar returns an empty calendar. On LeetCode its name is Constructor.
func NewMyCalendar() MyCalendar { return MyCalendar{} }

// Book adds [start, end) unless it overlaps an earlier booking.
func (c *MyCalendar) Book(start int, end int) bool {
	// i is the place of the first booking that starts at start or later.
	i, _ := slices.BinarySearchFunc(c.bookings, start, func(b booking, s int) int {
		return cmp.Compare(b.start, s)
	})
	if i > 0 && c.bookings[i-1].end > start || i < len(c.bookings) && c.bookings[i].start < end {
		return false // only the two neighbours can overlap
	}
	c.bookings = slices.Insert(c.bookings, i, booking{start, end}) // O(n), fast in practice
	return true
}

// SparseTable answers "minimum of a range" in O(1) for values that never change.
type SparseTable struct {
	rows [][]int // rows[j][i] is the minimum of the 2^j values from i on
}

// NewSparseTable builds the table in O(n log n).
func NewSparseTable(nums []int) SparseTable {
	rows := [][]int{slices.Clone(nums)}
	for half := 1; 2*half <= len(nums); half *= 2 {
		prev := rows[len(rows)-1]
		next := make([]int, len(prev)-half)
		for i := range next {
			next[i] = min(prev[i], prev[i+half])
		}
		rows = append(rows, next)
	}
	return SparseTable{rows}
}

// Min returns the minimum of the values left to right, both included.
func (t SparseTable) Min(left, right int) int {
	j := bits.Len(uint(right-left+1)) - 1                // the largest power of two that fits
	return min(t.rows[j][left], t.rows[j][right+1-1<<j]) // two blocks that may overlap
}

// Fenwick keeps sums of numbers that change.
type Fenwick []int

// NewFenwick starts with n zeros.
func NewFenwick(n int) Fenwick { return make(Fenwick, n+1) }

// Add adds delta to number i: O(log n).
func (f Fenwick) Add(i, delta int) {
	for i++; i < len(f); i += i & -i {
		f[i] += delta
	}
}

// Sum adds up the first n numbers: O(log n).
func (f Fenwick) Sum(n int) int {
	sum := 0
	for ; n > 0; n -= n & -n {
		sum += f[n]
	}
	return sum
}

// LeetCode 1649, Create Sorted Array through Instructions: a Fenwick tree of counts.
func createSortedArray(instructions []int) int {
	if len(instructions) == 0 {
		return 0
	}
	seen := NewFenwick(slices.Max(instructions)) // the values are 1 or more
	cost := 0
	for i, x := range instructions {
		smaller := seen.Sum(x - 1)
		larger := i - seen.Sum(x)
		cost += min(smaller, larger)
		seen.Add(x-1, 1)
	}
	return cost % 1_000_000_007
}
