package dsa07

import (
	"math/rand/v2"
	"slices"
	"testing"
)

func TestSortArray(t *testing.T) {
	tests := []struct{ nums, want []int }{
		{[]int{5, 2, 3, 1}, []int{1, 2, 3, 5}}, {[]int{5, 1, 1, 2, 0, 0}, []int{0, 0, 1, 1, 2, 5}},
		{nil, nil}, {[]int{1}, []int{1}}, {[]int{-3, 10, -3, 0}, []int{-3, -3, 0, 10}},
	}
	for _, tc := range tests {
		if got := sortArray(slices.Clone(tc.nums)); !slices.Equal(got, tc.want) {
			t.Errorf("sortArray(%v) = %v, want %v", tc.nums, got, tc.want)
		}
	}
}

func TestLargestNumber(t *testing.T) {
	tests := []struct {
		nums []int
		want string
	}{
		{[]int{10, 2}, "210"}, {[]int{3, 30, 34, 5, 9}, "9534330"}, {[]int{0, 0}, "0"},
		{[]int{1}, "1"}, {[]int{432, 43243}, "43243432"},
	}
	for _, tc := range tests {
		if got := largestNumber(tc.nums); got != tc.want {
			t.Errorf("largestNumber(%v) = %q, want %q", tc.nums, got, tc.want)
		}
	}
}

func TestFindKthLargest(t *testing.T) {
	tests := []struct {
		nums    []int
		k, want int
	}{
		{[]int{3, 2, 1, 5, 6, 4}, 2, 5}, {[]int{3, 2, 3, 1, 2, 4, 5, 5, 6}, 4, 4},
		{[]int{1}, 1, 1}, {[]int{7, 7, 7}, 2, 7},
	}
	for _, tc := range tests {
		if got := findKthLargest(slices.Clone(tc.nums), tc.k); got != tc.want {
			t.Errorf("findKthLargest(%v, %d) = %d, want %d", tc.nums, tc.k, got, tc.want)
		}
	}
}

// The standard sort is the judge for both hand-written algorithms.
func TestSortingRandom(t *testing.T) {
	rng := rand.New(rand.NewPCG(1, 2))
	for range 500 {
		nums := make([]int, 1+rng.IntN(20))
		for i := range nums {
			nums[i] = rng.IntN(11) - 5
		}
		want := slices.Clone(nums)
		slices.Sort(want)
		if got := sortArray(slices.Clone(nums)); !slices.Equal(got, want) {
			t.Fatalf("sortArray(%v) = %v, want %v", nums, got, want)
		}
		k := 1 + rng.IntN(len(nums))
		if got := findKthLargest(slices.Clone(nums), k); got != want[len(want)-k] {
			t.Fatalf("findKthLargest(%v, %d) = %d, want %d", nums, k, got, want[len(want)-k])
		}
	}
}

func TestRelativeSortArray(t *testing.T) {
	tests := []struct{ arr1, arr2, want []int }{
		{[]int{2, 3, 1, 3, 2, 4, 6, 7, 9, 2, 19}, []int{2, 1, 4, 3, 9, 6}, []int{2, 2, 2, 1, 4, 3, 3, 9, 6, 7, 19}},
		{[]int{28, 6, 22, 8, 44, 17}, []int{22, 28, 8, 6}, []int{22, 28, 8, 6, 17, 44}},
		{[]int{1}, []int{1}, []int{1}},
		{[]int{5, 3, 5}, []int{7}, []int{3, 5, 5}},
	}
	for _, tc := range tests {
		if got := relativeSortArray(tc.arr1, tc.arr2); !slices.Equal(got, tc.want) {
			t.Errorf("relativeSortArray(%v, %v) = %v, want %v", tc.arr1, tc.arr2, got, tc.want)
		}
	}
}

func TestCustomSortString(t *testing.T) {
	tests := []struct{ order, s, want string }{
		{"cba", "abcd", "cbad"}, {"bcafg", "abcd", "bcad"}, {"xyz", "hello", "hello"},
		{"kqep", "pekeq", "kqeep"}, {"abc", "", ""},
	}
	for _, tc := range tests {
		if got := customSortString(tc.order, tc.s); got != tc.want {
			t.Errorf("customSortString(%q, %q) = %q, want %q", tc.order, tc.s, got, tc.want)
		}
	}
}
