package dsa21

import (
	"math/rand/v2"
	"testing"
)

func TestCanPartition(t *testing.T) {
	tests := []struct {
		nums []int
		want bool
	}{
		{[]int{1, 5, 11, 5}, true},
		{[]int{1, 2, 3, 5}, false}, // odd total
		{[]int{2, 2, 6}, false},    // 5 would need a number twice
		{[]int{3, 3}, true},
		{[]int{1}, false},
		{nil, true},
	}
	for _, tc := range tests {
		if got := canPartition(tc.nums); got != tc.want {
			t.Errorf("canPartition(%v) = %v, want %v", tc.nums, got, tc.want)
		}
	}
}

func TestLengthOfLIS(t *testing.T) {
	tests := []struct {
		nums []int
		want int
	}{
		{[]int{5, 2, 8, 6, 3, 6, 9, 7}, 4},
		{[]int{7, 7, 7}, 1},
		{[]int{3, 2, 1}, 1},
		{[]int{1, 2, 3}, 3},
		{nil, 0},
	}
	for _, tc := range tests {
		if got := lengthOfLIS(tc.nums); got != tc.want {
			t.Errorf("lengthOfLIS(%v) = %d, want %d", tc.nums, got, tc.want)
		}
	}
}

func TestMinDistance(t *testing.T) {
	tests := []struct {
		a, b string
		want int
	}{
		{"kitten", "sitting", 3}, {"horse", "ros", 3}, {"", "abc", 3},
		{"abc", "", 3}, {"same", "same", 0}, {"", "", 0},
	}
	for _, tc := range tests {
		if got := minDistance(tc.a, tc.b); got != tc.want {
			t.Errorf("minDistance(%q, %q) = %d, want %d", tc.a, tc.b, got, tc.want)
		}
	}
}

func TestMaxCoins(t *testing.T) {
	tests := []struct {
		nums []int
		want int
	}{
		{[]int{3, 1, 5, 8}, 167}, {[]int{1, 5}, 10}, {[]int{7}, 7}, {nil, 0},
	}
	for _, tc := range tests {
		if got := maxCoins(tc.nums); got != tc.want {
			t.Errorf("maxCoins(%v) = %d, want %d", tc.nums, got, tc.want)
		}
	}
}

func TestMaxProfit(t *testing.T) {
	tests := []struct {
		prices []int
		want   int
	}{
		{[]int{1, 2, 3, 0, 2}, 3}, {[]int{1}, 0}, {[]int{5, 4, 3}, 0}, {[]int{1, 4, 2, 7}, 6}, {nil, 0},
	}
	for _, tc := range tests {
		if got := maxProfit(tc.prices); got != tc.want {
			t.Errorf("maxProfit(%v) = %d, want %d", tc.prices, got, tc.want)
		}
	}
}

// bruteLIS and brutePartition try every subset.
func bruteLIS(nums []int) int {
	best := 0
	for mask := range 1 << len(nums) {
		last, length, rising := -1000, 0, true
		for i, x := range nums {
			if mask&(1<<i) != 0 {
				rising = rising && x > last
				last, length = x, length+1
			}
		}
		if rising {
			best = max(best, length)
		}
	}
	return best
}

func brutePartition(nums []int) bool {
	for mask := range 1 << len(nums) {
		diff := 0
		for i, x := range nums {
			if mask&(1<<i) != 0 {
				diff += x
			} else {
				diff -= x
			}
		}
		if diff == 0 {
			return true
		}
	}
	return false
}

func TestRandom(t *testing.T) {
	rng := rand.New(rand.NewPCG(1, 2))
	for range 500 {
		nums := make([]int, 1+rng.IntN(9))
		for i := range nums {
			nums[i] = 1 + rng.IntN(9)
		}
		if got, want := lengthOfLIS(nums), bruteLIS(nums); got != want {
			t.Fatalf("lengthOfLIS(%v) = %d, want %d", nums, got, want)
		}
		if got, want := canPartition(nums), brutePartition(nums); got != want {
			t.Fatalf("canPartition(%v) = %v, want %v", nums, got, want)
		}
	}
}
