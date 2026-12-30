package dsa13

import (
	"fmt"
	"math/rand/v2"
	"slices"
	"testing"
)

func TestFindKthLargest(t *testing.T) {
	tests := []struct {
		nums []int
		k    int
		want int
	}{
		{[]int{3, 2, 1, 5, 6, 4}, 2, 5},
		{[]int{3, 2, 3, 1, 2, 4, 5, 5, 6}, 4, 4},
		{[]int{7}, 1, 7},
		{[]int{-1, -5, -3}, 3, -5},
		{[]int{2, 2, 2}, 2, 2},
	}
	for _, tc := range tests {
		if got := findKthLargest(tc.nums, tc.k); got != tc.want {
			t.Errorf("findKthLargest(%v, %d) = %d, want %d", tc.nums, tc.k, got, tc.want)
		}
	}
}

func TestKClosest(t *testing.T) {
	tests := []struct {
		points [][]int
		k      int
		want   string // sorted
	}{
		{[][]int{{1, 3}, {-2, 2}}, 1, "[[-2 2]]"},
		{[][]int{{3, 3}, {5, -1}, {-2, 4}}, 2, "[[-2 4] [3 3]]"},
		{[][]int{{50_000, 50_000}, {0, 1}}, 1, "[[0 1]]"},
		{[][]int{{1, 1}, {1, 1}}, 2, "[[1 1] [1 1]]"},
	}
	for _, tc := range tests {
		got := slices.Clone(kClosest(tc.points, tc.k))
		slices.SortFunc(got, slices.Compare[[]int])
		if fmt.Sprint(got) != tc.want {
			t.Errorf("kClosest(%v, %d) = %v (sorted), want %s", tc.points, tc.k, got, tc.want)
		}
	}
}

func TestKthSmallest(t *testing.T) {
	matrix := [][]int{{1, 5, 9}, {10, 11, 13}, {12, 13, 15}}
	for k, want := range map[int]int{1: 1, 8: 13, 9: 15} {
		if got := kthSmallest(matrix, k); got != want {
			t.Errorf("kthSmallest(%v, %d) = %d, want %d", matrix, k, got, want)
		}
	}
	if got := kthSmallest([][]int{{-5}}, 1); got != -5 {
		t.Errorf("one cell: got %d, want -5", got)
	}
}

func TestLeastInterval(t *testing.T) {
	tests := []struct {
		tasks string
		n     int
		want  int
	}{
		{"AAABBB", 2, 8},
		{"AAABBB", 0, 6},
		{"ACABDB", 1, 6},
		{"AAAAAABCDEFG", 2, 16},
		{"A", 50, 1},
		{"", 3, 0},
	}
	for _, tc := range tests {
		if got := leastInterval([]byte(tc.tasks), tc.n); got != tc.want {
			t.Errorf("leastInterval(%q, %d) = %d, want %d", tc.tasks, tc.n, got, tc.want)
		}
	}
}

func TestMedianFinder(t *testing.T) {
	finder := Constructor()
	var medians []float64
	for _, x := range []int{5, 15, 1, 3, 8} {
		finder.AddNum(x)
		medians = append(medians, finder.FindMedian())
	}
	if want := []float64{5, 10, 5, 4, 5}; !slices.Equal(medians, want) {
		t.Errorf("medians %v, want %v", medians, want)
	}
	finder = Constructor()
	finder.AddNum(-1)
	finder.AddNum(-2)
	if got := finder.FindMedian(); got != -1.5 {
		t.Errorf("after -1 and -2: median %v, want -1.5", got)
	}
}

// The heaps must agree with plain sorting on random input.
func TestHeapsRandom(t *testing.T) {
	rng := rand.New(rand.NewPCG(1, 2))
	for range 500 {
		finder := Constructor()
		var nums []int
		for range 1 + rng.IntN(15) {
			x := rng.IntN(21) - 10
			nums = append(nums, x)
			finder.AddNum(x)
			s := slices.Clone(nums)
			slices.Sort(s)
			want := float64(s[(len(s)-1)/2]+s[len(s)/2]) / 2
			if got := finder.FindMedian(); got != want {
				t.Fatalf("median of %v = %v, want %v", nums, got, want)
			}
		}
		k := 1 + rng.IntN(len(nums))
		s := slices.Clone(nums)
		slices.Sort(s)
		if got := findKthLargest(nums, k); got != s[len(s)-k] {
			t.Fatalf("findKthLargest(%v, %d) = %d, want %d", nums, k, got, s[len(s)-k])
		}
		if got := kthSmallest([][]int{s}, k); got != s[k-1] {
			t.Fatalf("kthSmallest([%v], %d) = %d, want %d", s, k, got, s[k-1])
		}
	}
}
