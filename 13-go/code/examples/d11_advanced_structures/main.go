// Advanced structures: a runnable tour of the lesson.
//
//	go run ./examples/d11...
//	go test -bench . -benchmem ./examples/d11...
package main

import (
	"fmt"
	"math"
	"math/bits"
)

func main() {
	bitTricks()
	prefixSums()
	fenwick()
	segmentTree()
	dynamicProgramming()
}

func bitTricks() {
	fmt.Println("== 1. bits ==")
	x := 0b101100 // 44
	fmt.Println("bit 2 set:", x>>2&1 == 1, "bit 0 set:", x&1 == 1)
	fmt.Printf("set bit 0:      %06b\n", x|1<<0)
	fmt.Printf("clear bit 2:    %06b\n", x&^(1<<2)) // "and not"
	fmt.Printf("turn bit 1:     %06b\n", x^1<<1)
	fmt.Printf("lowest bit:     %06b\n", x&-x)
	fmt.Printf("without it:     %06b\n", x&(x-1))
	fmt.Println("ones:", bits.OnesCount(uint(x)), "zeros at the end:", bits.TrailingZeros(uint(x)), "length:", bits.Len(uint(x)))
	fmt.Println("1<<3 - 1 =", 1<<3-1)

	letters := "abc"
	for mask := range 1 << len(letters) {
		subset := []byte{}
		for i := range len(letters) {
			if mask>>i&1 == 1 {
				subset = append(subset, letters[i])
			}
		}
		fmt.Printf("%q ", subset)
	}
	fmt.Println()
}

// Sums answers "sum of a rectangle" in O(1).
type Sums [][]int

// NewSums needs O(rows x columns) once.
func NewSums(m [][]int) Sums {
	s := make(Sums, len(m)+1) // one more row and column, full of zeros
	s[0] = make([]int, len(m[0])+1)
	for r, line := range m {
		s[r+1] = make([]int, len(line)+1)
		for c, v := range line {
			s[r+1][c+1] = v + s[r][c+1] + s[r+1][c] - s[r][c]
		}
	}
	return s
}

// Rect adds up the rows r1 to r2-1 and the columns c1 to c2-1.
func (s Sums) Rect(r1, c1, r2, c2 int) int {
	return s[r2][c2] - s[r1][c2] - s[r2][c1] + s[r1][c1]
}

func prefixSums() {
	fmt.Println("\n== 2. prefix sums ==")
	nums := []int{3, 1, 4, 1, 5}
	sums := make([]int, len(nums)+1)
	for i, v := range nums {
		sums[i+1] = sums[i] + v
	}
	fmt.Println(sums, "nums[1:4] adds up to", sums[4]-sums[1])

	s := NewSums([][]int{{1, 2, 3}, {4, 5, 6}, {7, 8, 9}})
	fmt.Println("lower right 2x2:", s.Rect(1, 1, 3, 3))
}

// Fenwick keeps sums of numbers that change. Place 0 isn't used.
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

func fenwick() {
	fmt.Println("\n== 3. Fenwick tree ==")
	f := NewFenwick(8)
	for i, v := range []int{3, 1, 4, 1, 5, 9, 2, 6} {
		f.Add(i, v)
	}
	fmt.Println("numbers 2 to 5:", f.Sum(6)-f.Sum(2))
	f.Add(3, 10)
	fmt.Println("after +10:     ", f.Sum(6)-f.Sum(2))
}

// SegTree combines ranges of values that change, for example with min or max.
type SegTree[T any] struct {
	n       int
	tree    []T // the values are in tree[n:], node i covers 2i and 2i+1
	neutral T   // combine(neutral, x) == x
	combine func(a, b T) T
}

// NewSegTree builds the tree in O(n).
func NewSegTree[T any](values []T, neutral T, combine func(a, b T) T) *SegTree[T] {
	n := len(values)
	t := &SegTree[T]{n, make([]T, 2*n), neutral, combine}
	copy(t.tree[n:], values)
	for i := n - 1; i > 0; i-- {
		t.tree[i] = combine(t.tree[2*i], t.tree[2*i+1])
	}
	return t
}

// Set changes value i: O(log n).
func (t *SegTree[T]) Set(i int, v T) {
	i += t.n
	t.tree[i] = v
	for i /= 2; i > 0; i /= 2 {
		t.tree[i] = t.combine(t.tree[2*i], t.tree[2*i+1])
	}
}

// Query combines the values low to high-1: O(log n).
func (t *SegTree[T]) Query(low, high int) T {
	left, right := t.neutral, t.neutral
	for low, high = low+t.n, high+t.n; low < high; low, high = low/2, high/2 {
		if low%2 == 1 {
			left = t.combine(left, t.tree[low])
			low++
		}
		if high%2 == 1 {
			high--
			right = t.combine(t.tree[high], right)
		}
	}
	return t.combine(left, right)
}

func segmentTree() {
	fmt.Println("\n== 4. segment tree ==")
	t := NewSegTree([]int{5, 2, 8, 1, 9, 3}, math.MaxInt, func(a, b int) int { return min(a, b) })
	fmt.Println(t.Query(0, 3), t.Query(2, 6))
	t.Set(3, 7)
	fmt.Println(t.Query(2, 6))
}

// lcsMemo returns the length of the longest common subsequence, top down.
func lcsMemo(a, b string) int {
	type state struct{ i, j int }
	memo := map[state]int{}
	var solve func(i, j int) int
	solve = func(i, j int) int {
		if i == len(a) || j == len(b) {
			return 0
		}
		if v, ok := memo[state{i, j}]; ok {
			return v
		}
		best := 0
		if a[i] == b[j] {
			best = 1 + solve(i+1, j+1)
		} else {
			best = max(solve(i+1, j), solve(i, j+1))
		}
		memo[state{i, j}] = best
		return best
	}
	return solve(0, 0)
}

// lcsTable fills a table with all lengths, bottom up.
func lcsTable(a, b string) int {
	table := make([][]int, len(a)+1)
	for i := range table {
		table[i] = make([]int, len(b)+1)
	}
	for i := range len(a) {
		for j := range len(b) {
			if a[i] == b[j] {
				table[i+1][j+1] = table[i][j] + 1
			} else {
				table[i+1][j+1] = max(table[i][j+1], table[i+1][j])
			}
		}
	}
	return table[len(a)][len(b)]
}

// lcsRows keeps only two rows of the table.
func lcsRows(a, b string) int {
	prev, cur := make([]int, len(b)+1), make([]int, len(b)+1)
	for i := range len(a) {
		for j := range len(b) {
			if a[i] == b[j] {
				cur[j+1] = prev[j] + 1
			} else {
				cur[j+1] = max(prev[j+1], cur[j])
			}
		}
		prev, cur = cur, prev // the old row will be overwritten
	}
	return prev[len(b)]
}

func dynamicProgramming() {
	fmt.Println("\n== 5. dynamic programming ==")
	a, b := "stone", "longest"
	fmt.Println(lcsMemo(a, b), lcsTable(a, b), lcsRows(a, b))
}
