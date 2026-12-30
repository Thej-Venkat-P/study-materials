package dsa01

import (
	"math"
	"math/rand/v2"
	"testing"
)

func TestContainsDuplicate(t *testing.T) {
	tests := []struct {
		nums []int
		want bool
	}{
		{[]int{1, 2, 3, 1}, true}, {[]int{1, 2, 3, 4}, false}, {nil, false},
		{[]int{7}, false}, {[]int{-1, -1}, true},
	}
	for _, tc := range tests {
		if got := containsDuplicate(tc.nums); got != tc.want {
			t.Errorf("containsDuplicate(%v) = %v, want %v", tc.nums, got, tc.want)
		}
	}
}

func TestFib(t *testing.T) {
	for _, tc := range []struct{ n, want int }{{0, 0}, {1, 1}, {2, 1}, {10, 55}, {30, 832040}} {
		if got := fib(tc.n); got != tc.want {
			t.Errorf("fib(%d) = %d, want %d", tc.n, got, tc.want)
		}
	}
}

func TestNumberOfSteps(t *testing.T) {
	for _, tc := range []struct{ num, want int }{{14, 6}, {8, 4}, {123, 12}, {0, 0}, {1, 1}} {
		if got := numberOfSteps(tc.num); got != tc.want {
			t.Errorf("numberOfSteps(%d) = %d, want %d", tc.num, got, tc.want)
		}
	}
}

func TestNumIdenticalPairs(t *testing.T) {
	tests := []struct {
		nums []int
		want int
	}{
		{[]int{1, 2, 3, 1, 1, 3}, 4}, {[]int{1, 1, 1, 1}, 6}, {[]int{1, 2, 3}, 0},
		{[]int{5}, 0}, {nil, 0},
	}
	for _, tc := range tests {
		if got := numIdenticalPairs(tc.nums); got != tc.want {
			t.Errorf("numIdenticalPairs(%v) = %d, want %d", tc.nums, got, tc.want)
		}
	}
}

// Comparing every pair must agree with the map.
func TestNumIdenticalPairsRandom(t *testing.T) {
	rng := rand.New(rand.NewPCG(1, 2))
	for range 500 {
		nums := make([]int, rng.IntN(12))
		for i := range nums {
			nums[i] = rng.IntN(5) - 2
		}
		want := 0
		for i := range nums {
			for j := i + 1; j < len(nums); j++ {
				if nums[i] == nums[j] {
					want++
				}
			}
		}
		if got := numIdenticalPairs(nums); got != want {
			t.Fatalf("numIdenticalPairs(%v) = %d, want %d", nums, got, want)
		}
		if got := containsDuplicate(nums); got != (want > 0) {
			t.Fatalf("containsDuplicate(%v) = %v, want %v", nums, got, want > 0)
		}
	}
}

func TestMyPow(t *testing.T) {
	tests := []struct {
		x    float64
		n    int
		want float64
	}{
		{2, 10, 1024}, {2.1, 3, 9.261}, {2, -2, 0.25}, {0.5, 0, 1}, {-2, 3, -8},
		{2, math.MinInt32, 0}, {1, math.MaxInt32, 1},
	}
	for _, tc := range tests {
		if got := myPow(tc.x, tc.n); math.Abs(got-tc.want) > 1e-9*max(math.Abs(tc.want), 1) {
			t.Errorf("myPow(%v, %d) = %v, want %v", tc.x, tc.n, got, tc.want)
		}
	}
}
