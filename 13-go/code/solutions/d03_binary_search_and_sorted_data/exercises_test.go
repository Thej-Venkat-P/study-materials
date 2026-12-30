package d03

import (
	"math"
	"slices"
	"testing"
)

func TestSearchInsert(t *testing.T) {
	nums := []int{1, 3, 5, 6}
	tests := []struct{ target, want int }{{5, 2}, {2, 1}, {7, 4}, {0, 0}}
	for _, tc := range tests {
		if got := searchInsert(nums, tc.target); got != tc.want {
			t.Errorf("searchInsert(%v, %d) = %d, want %d", nums, tc.target, got, tc.want)
		}
	}
}

func TestMySqrt(t *testing.T) {
	tests := []struct{ x, want int }{{4, 2}, {8, 2}, {9, 3}, {0, 0}, {1, 1}, {math.MaxInt32, 46340}}
	for _, tc := range tests {
		if got := mySqrt(tc.x); got != tc.want {
			t.Errorf("mySqrt(%d) = %d, want %d", tc.x, got, tc.want)
		}
	}
}

func TestSearchRange(t *testing.T) {
	tests := []struct {
		nums   []int
		target int
		want   []int
	}{
		{[]int{5, 7, 7, 8, 8, 10}, 8, []int{3, 4}},
		{[]int{5, 7, 7, 8, 8, 10}, 6, []int{-1, -1}},
		{[]int{2, 2, 2}, 2, []int{0, 2}},
		{[]int{1}, 1, []int{0, 0}},
		{nil, 0, []int{-1, -1}},
	}
	for _, tc := range tests {
		if got := searchRange(tc.nums, tc.target); !slices.Equal(got, tc.want) {
			t.Errorf("searchRange(%v, %d) = %v, want %v", tc.nums, tc.target, got, tc.want)
		}
	}
}

func TestShipWithinDays(t *testing.T) {
	tests := []struct {
		weights []int
		days    int
		want    int
	}{
		{[]int{1, 2, 3, 4, 5, 6, 7, 8, 9, 10}, 5, 15},
		{[]int{3, 2, 2, 4, 1, 4}, 3, 6},
		{[]int{1, 2, 3, 1, 1}, 4, 3},
		{[]int{500}, 1, 500},
	}
	for _, tc := range tests {
		if got := shipWithinDays(tc.weights, tc.days); got != tc.want {
			t.Errorf("shipWithinDays(%v, %d) = %d, want %d", tc.weights, tc.days, got, tc.want)
		}
	}
}

func TestTimeMap(t *testing.T) {
	m := Constructor()
	m.Set("light", "on", 10)
	m.Set("light", "off", 20)
	m.Set("door", "open", 15)
	tests := []struct {
		key  string
		time int
		want string
	}{
		{"light", 10, "on"},
		{"light", 19, "on"},
		{"light", 20, "off"},
		{"light", 99, "off"},
		{"light", 9, ""},
		{"door", 15, "open"},
		{"window", 15, ""},
	}
	for _, tc := range tests {
		if got := m.Get(tc.key, tc.time); got != tc.want {
			t.Errorf("Get(%q, %d) = %q, want %q", tc.key, tc.time, got, tc.want)
		}
	}
}

func TestSearch(t *testing.T) {
	tests := []struct {
		nums   []int
		target int
		want   int
	}{
		{[]int{4, 5, 6, 7, 0, 1, 2}, 0, 4},
		{[]int{4, 5, 6, 7, 0, 1, 2}, 5, 1},
		{[]int{4, 5, 6, 7, 0, 1, 2}, 3, -1},
		{[]int{3, 1}, 1, 1},
		{[]int{1, 2, 3}, 3, 2},
		{[]int{1}, 0, -1},
	}
	for _, tc := range tests {
		if got := search(tc.nums, tc.target); got != tc.want {
			t.Errorf("search(%v, %d) = %d, want %d", tc.nums, tc.target, got, tc.want)
		}
	}
}
