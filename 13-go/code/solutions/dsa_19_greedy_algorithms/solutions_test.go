package dsa19

import (
	"math/rand/v2"
	"slices"
	"testing"
)

func TestJumps(t *testing.T) {
	tests := []struct {
		nums  []int
		can   bool
		jumps int // only checked if can
	}{
		{[]int{2, 3, 1, 1, 4}, true, 2},
		{[]int{2, 3, 1, 1, 4, 2, 1, 1, 1}, true, 3},
		{[]int{3, 2, 1, 0, 4}, false, 0},
		{[]int{0}, true, 0},
		{[]int{5, 1, 1}, true, 1},
		{[]int{0, 1}, false, 0},
	}
	for _, tc := range tests {
		if got := canJump(tc.nums); got != tc.can {
			t.Errorf("canJump(%v) = %v, want %v", tc.nums, got, tc.can)
		}
		if tc.can {
			if got := jump(tc.nums); got != tc.jumps {
				t.Errorf("jump(%v) = %d, want %d", tc.nums, got, tc.jumps)
			}
		}
	}
}

func TestCanCompleteCircuit(t *testing.T) {
	tests := []struct {
		gas, cost []int
		want      int
	}{
		{[]int{3, 1, 4, 5, 2, 6}, []int{4, 3, 2, 4, 6, 2}, 5},
		{[]int{2, 3, 4}, []int{3, 4, 3}, -1},
		{[]int{5}, []int{4}, 0},
		{[]int{2, 2}, []int{2, 2}, 0},
	}
	for _, tc := range tests {
		if got := canCompleteCircuit(tc.gas, tc.cost); got != tc.want {
			t.Errorf("canCompleteCircuit(%v, %v) = %d, want %d", tc.gas, tc.cost, got, tc.want)
		}
	}
}

func TestPartitionLabels(t *testing.T) {
	tests := map[string][]int{
		"cabcadedffgf": {5, 3, 4}, "abc": {1, 1, 1}, "abca": {4}, "a": {1}, "": nil, "aaaa": {4},
	}
	for s, want := range tests {
		if got := partitionLabels(s); !slices.Equal(got, want) {
			t.Errorf("partitionLabels(%q) = %v, want %v", s, got, want)
		}
	}
}

func TestIsNStraightHand(t *testing.T) {
	tests := []struct {
		hand []int
		size int
		want bool
	}{
		{[]int{1, 2, 3, 6, 2, 3, 4, 7, 8}, 3, true},
		{[]int{1, 2, 3, 4, 5}, 4, false},
		{[]int{1, 1, 2, 2}, 2, true},
		{[]int{1, 1, 2, 3}, 2, false},
		{[]int{9, 5}, 1, true},
		{nil, 3, true},
	}
	for _, tc := range tests {
		if got := isNStraightHand(tc.hand, tc.size); got != tc.want {
			t.Errorf("isNStraightHand(%v, %d) = %v, want %v", tc.hand, tc.size, got, tc.want)
		}
	}
}

// The greedy answers must agree with trying every way.
func TestJumpRandom(t *testing.T) {
	rng := rand.New(rand.NewPCG(1, 2))
	for range 1000 {
		nums := make([]int, 1+rng.IntN(10))
		for i := range nums {
			nums[i] = rng.IntN(4)
		}
		// fewest[i] is the smallest number of jumps to index i, or len(nums) if there is no way.
		fewest := slices.Repeat([]int{len(nums)}, len(nums))
		fewest[0] = 0
		for i := range nums {
			if fewest[i] < len(nums) {
				for j := i + 1; j <= i+nums[i] && j < len(nums); j++ {
					fewest[j] = min(fewest[j], fewest[i]+1)
				}
			}
		}
		want := fewest[len(nums)-1]
		if got := canJump(nums); got != (want < len(nums)) {
			t.Fatalf("canJump(%v) = %v", nums, got)
		}
		if want < len(nums) {
			if got := jump(nums); got != want {
				t.Fatalf("jump(%v) = %d, want %d", nums, got, want)
			}
		}
	}
}
