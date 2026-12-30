package d01

import (
	"math"
	"testing"
	"time"
)

// list builds a linked list: list(1, 0, 1).
func list(values ...int) *ListNode {
	head := &ListNode{}
	last := head
	for _, v := range values {
		last.Next = &ListNode{Val: v}
		last = last.Next
	}
	return head.Next
}

// within fails the test if f needs longer than limit, like a judge.
func within(t *testing.T, limit time.Duration, f func()) {
	t.Helper()
	done := make(chan struct{})
	go func() {
		defer close(done)
		f()
	}()
	select {
	case <-done:
	case <-time.After(limit):
		t.Fatalf("time limit exceeded: no answer after %v", limit)
	}
}

func TestNumIdenticalPairs(t *testing.T) {
	tests := []struct {
		nums []int
		want int
	}{
		{[]int{1, 2, 3, 1, 1, 3}, 4},
		{[]int{1, 1, 1, 1}, 6},
		{[]int{1, 2, 3}, 0},
		{nil, 0},
	}
	for _, tc := range tests {
		if got := numIdenticalPairs(tc.nums); got != tc.want {
			t.Errorf("numIdenticalPairs(%v) = %d, want %d", tc.nums, got, tc.want)
		}
	}
}

func TestGetDecimalValue(t *testing.T) {
	tests := []struct {
		digits []int
		want   int
	}{
		{[]int{1, 0, 1}, 5},
		{[]int{0}, 0},
		{[]int{1, 0, 0, 1, 0, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0}, 18880},
	}
	for _, tc := range tests {
		if got := getDecimalValue(list(tc.digits...)); got != tc.want {
			t.Errorf("getDecimalValue(%v) = %d, want %d", tc.digits, got, tc.want)
		}
	}
}

func TestContainsNearbyDuplicate(t *testing.T) {
	tests := []struct {
		nums []int
		k    int
		want bool
	}{
		{[]int{1, 2, 3, 1}, 3, true},
		{[]int{1, 0, 1, 1}, 1, true},
		{[]int{1, 2, 3, 1, 2, 3}, 2, false},
		{[]int{7}, 0, false},
	}
	for _, tc := range tests {
		if got := containsNearbyDuplicate(tc.nums, tc.k); got != tc.want {
			t.Errorf("containsNearbyDuplicate(%v, %d) = %t, want %t", tc.nums, tc.k, got, tc.want)
		}
	}
	large := make([]int, 400_000)
	for i := range large {
		large[i] = i
	}
	within(t, 2*time.Second, func() {
		if containsNearbyDuplicate(large, len(large)) {
			t.Error("400,000 different numbers: got true, want false")
		}
	})
}

func TestReverse(t *testing.T) {
	tests := []struct{ x, want int }{
		{123, 321},
		{-123, -321},
		{120, 21},
		{0, 0},
		{1_534_236_469, 0},               // reversed, it is larger than 32 bits allow
		{-2_147_483_412, -2_143_847_412}, // just fits
	}
	for _, tc := range tests {
		if got := reverse(tc.x); got != tc.want {
			t.Errorf("reverse(%d) = %d, want %d", tc.x, got, tc.want)
		}
	}
}

func TestMyPow(t *testing.T) {
	tests := []struct {
		x    float64
		n    int
		want float64
	}{
		{2, 10, 1024},
		{2.1, 3, 9.261},
		{2, -2, 0.25},
		{5, 0, 1},
		{-1, math.MaxInt32, -1},
		{1, math.MinInt32, 1},
	}
	for _, tc := range tests {
		if got := myPow(tc.x, tc.n); math.Abs(got-tc.want) > 1e-9 {
			t.Errorf("myPow(%v, %d) = %v, want %v", tc.x, tc.n, got, tc.want)
		}
	}
	within(t, 2*time.Second, func() { // with n steps, this would take days
		if got := myPow(-1, 1<<50); got != 1 {
			t.Errorf("myPow(-1, 1<<50) = %v, want 1", got)
		}
	})
}

func TestCountGoodNumbers(t *testing.T) {
	tests := []struct {
		n    int64
		want int
	}{
		{1, 5},
		{4, 400},
		{50, 564_908_303},
		{1_000_000_000_000_000, 711_414_395},
	}
	for _, tc := range tests {
		var got int
		within(t, 2*time.Second, func() { got = countGoodNumbers(tc.n) })
		if got != tc.want {
			t.Errorf("countGoodNumbers(%d) = %d, want %d", tc.n, got, tc.want)
		}
	}
}
