package dsa02

import (
	"math"
	"math/rand/v2"
	"slices"
	"testing"
)

func TestProductExceptSelf(t *testing.T) {
	tests := []struct{ nums, want []int }{
		{[]int{1, 2, 3, 4}, []int{24, 12, 8, 6}},
		{[]int{-1, 1, 0, -3, 3}, []int{0, 0, 9, 0, 0}},
		{[]int{2, 3}, []int{3, 2}},
		{[]int{5}, []int{1}},
		{[]int{0, 0}, []int{0, 0}},
	}
	for _, tc := range tests {
		if got := productExceptSelf(tc.nums); !slices.Equal(got, tc.want) {
			t.Errorf("productExceptSelf(%v) = %v, want %v", tc.nums, got, tc.want)
		}
	}
}

func TestSubarraySum(t *testing.T) {
	tests := []struct {
		nums []int
		k    int
		want int
	}{
		{[]int{1, 1, 1}, 2, 2}, {[]int{1, 2, 3}, 3, 2}, {[]int{1, -1, 1}, 1, 3},
		{[]int{3, 4, 7, 2, -3, 1, 4, 2}, 7, 4}, {[]int{0, 0}, 0, 3}, {nil, 0, 0},
	}
	for _, tc := range tests {
		if got := subarraySum(tc.nums, tc.k); got != tc.want {
			t.Errorf("subarraySum(%v, %d) = %d, want %d", tc.nums, tc.k, got, tc.want)
		}
	}
}

// Adding up every part must agree with the map of prefix sums.
func TestSubarraySumRandom(t *testing.T) {
	rng := rand.New(rand.NewPCG(1, 2))
	for range 500 {
		nums := make([]int, rng.IntN(12))
		for i := range nums {
			nums[i] = rng.IntN(7) - 3
		}
		k := rng.IntN(7) - 3
		want := 0
		for i := range nums {
			sum := 0
			for _, x := range nums[i:] {
				sum += x
				if sum == k {
					want++
				}
			}
		}
		if got := subarraySum(nums, k); got != want {
			t.Fatalf("subarraySum(%v, %d) = %d, want %d", nums, k, got, want)
		}
	}
}

func TestCorpFlightBookings(t *testing.T) {
	tests := []struct {
		bookings [][]int
		n        int
		want     []int
	}{
		{[][]int{{1, 2, 10}, {2, 3, 20}, {2, 5, 25}}, 5, []int{10, 55, 45, 25, 25}},
		{[][]int{{1, 2, 10}, {2, 2, 15}}, 2, []int{10, 25}},
		{nil, 3, []int{0, 0, 0}},
		{[][]int{{1, 1, 7}}, 1, []int{7}},
	}
	for _, tc := range tests {
		if got := corpFlightBookings(tc.bookings, tc.n); !slices.Equal(got, tc.want) {
			t.Errorf("corpFlightBookings(%v, %d) = %v, want %v", tc.bookings, tc.n, got, tc.want)
		}
	}
}

func TestMaxSubArray(t *testing.T) {
	tests := []struct {
		nums []int
		want int
	}{
		{[]int{-2, 1, -3, 4, -1, 2, 1, -5, 4}, 6}, {[]int{1}, 1}, {[]int{5, 4, -1, 7, 8}, 23},
		{[]int{-3, -1, -2}, -1},
	}
	for _, tc := range tests {
		if got := maxSubArray(tc.nums); got != tc.want {
			t.Errorf("maxSubArray(%v) = %d, want %d", tc.nums, got, tc.want)
		}
	}
}

func TestMyAtoi(t *testing.T) {
	tests := []struct {
		s    string
		want int
	}{
		{"42", 42}, {"   -042", -42}, {"1337c0d3", 1337}, {"0-1", 0}, {"words and 987", 0},
		{"-91283472332", math.MinInt32}, {"2147483648", math.MaxInt32}, {"+", 0}, {"", 0},
		{"  +7 8", 7}, {"99999999999999999999999", math.MaxInt32},
	}
	for _, tc := range tests {
		if got := myAtoi(tc.s); got != tc.want {
			t.Errorf("myAtoi(%q) = %d, want %d", tc.s, got, tc.want)
		}
	}
}
