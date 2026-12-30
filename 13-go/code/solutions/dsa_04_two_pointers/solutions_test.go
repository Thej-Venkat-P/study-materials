package dsa04

import (
	"math/rand/v2"
	"slices"
	"testing"
)

func TestTwoSum(t *testing.T) {
	tests := []struct {
		numbers []int
		target  int
		want    []int
	}{
		{[]int{2, 7, 11, 15}, 9, []int{1, 2}}, {[]int{2, 3, 4}, 6, []int{1, 3}},
		{[]int{-1, 0}, -1, []int{1, 2}}, {[]int{1, 4, 6, 7, 9, 12, 15, 18, 21, 25}, 24, []int{3, 8}},
		{[]int{5}, 10, nil}, {nil, 0, nil}, {[]int{1, 2}, 9, nil},
	}
	for _, tc := range tests {
		if got := twoSum(tc.numbers, tc.target); !slices.Equal(got, tc.want) {
			t.Errorf("twoSum(%v, %d) = %v, want %v", tc.numbers, tc.target, got, tc.want)
		}
	}
}

func TestThreeSum(t *testing.T) {
	tests := []struct {
		nums []int
		want [][]int
	}{
		{[]int{-1, 0, 1, 2, -1, -4}, [][]int{{-1, -1, 2}, {-1, 0, 1}}},
		{[]int{0, 1, 1}, nil},
		{[]int{0, 0, 0}, [][]int{{0, 0, 0}}},
		{[]int{-2, 0, 0, 2, 2}, [][]int{{-2, 0, 2}}},
		{nil, nil},
	}
	for _, tc := range tests {
		input := slices.Clone(tc.nums) // threeSum sorts its argument
		if got := threeSum(tc.nums); !slices.EqualFunc(got, tc.want, slices.Equal[[]int]) {
			t.Errorf("threeSum(%v) = %v, want %v", input, got, tc.want)
		}
	}
}

// Trying every triple must agree with the two pointers.
func TestThreeSumRandom(t *testing.T) {
	rng := rand.New(rand.NewPCG(1, 2))
	for range 500 {
		nums := make([]int, rng.IntN(10))
		for i := range nums {
			nums[i] = rng.IntN(9) - 4
		}
		sorted := slices.Clone(nums)
		slices.Sort(sorted)
		var want [][]int
		for i := range sorted {
			for j := i + 1; j < len(sorted); j++ {
				for k := j + 1; k < len(sorted); k++ {
					if sorted[i]+sorted[j]+sorted[k] == 0 {
						want = append(want, []int{sorted[i], sorted[j], sorted[k]})
					}
				}
			}
		}
		slices.SortFunc(want, slices.Compare[[]int])
		want = slices.CompactFunc(want, slices.Equal[[]int])
		if got := threeSum(nums); !slices.EqualFunc(got, want, slices.Equal[[]int]) {
			t.Fatalf("threeSum(%v) = %v, want %v", sorted, got, want)
		}
	}
}

func TestMaxArea(t *testing.T) {
	tests := []struct {
		height []int
		want   int
	}{
		{[]int{1, 8, 6, 2, 5, 4, 8, 3, 7}, 49}, {[]int{1, 1}, 1}, {[]int{4, 3, 2, 1, 4}, 16},
		{[]int{1, 2, 1}, 2}, {nil, 0}, {[]int{5}, 0},
	}
	for _, tc := range tests {
		if got := maxArea(tc.height); got != tc.want {
			t.Errorf("maxArea(%v) = %d, want %d", tc.height, got, tc.want)
		}
	}
}

func TestSortColors(t *testing.T) {
	tests := []struct{ nums, want []int }{
		{[]int{2, 0, 2, 1, 1, 0}, []int{0, 0, 1, 1, 2, 2}}, {[]int{2, 0, 1}, []int{0, 1, 2}},
		{nil, nil}, {[]int{1}, []int{1}}, {[]int{2, 2, 0, 0}, []int{0, 0, 2, 2}},
	}
	for _, tc := range tests {
		got := slices.Clone(tc.nums)
		sortColors(got)
		if !slices.Equal(got, tc.want) {
			t.Errorf("sortColors(%v) gave %v, want %v", tc.nums, got, tc.want)
		}
	}
}

func TestTrap(t *testing.T) {
	tests := []struct {
		height []int
		want   int
	}{
		{[]int{0, 1, 0, 2, 1, 0, 1, 3, 2, 1, 2, 1}, 6}, {[]int{4, 2, 0, 3, 2, 5}, 9},
		{nil, 0}, {[]int{3}, 0}, {[]int{1, 2, 3}, 0}, {[]int{2, 2, 2}, 0},
	}
	for _, tc := range tests {
		if got := trap(tc.height); got != tc.want {
			t.Errorf("trap(%v) = %d, want %d", tc.height, got, tc.want)
		}
	}
}
