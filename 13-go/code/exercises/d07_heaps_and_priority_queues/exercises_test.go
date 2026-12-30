package d07

import (
	"fmt"
	"slices"
	"testing"
)

func TestLastStoneWeight(t *testing.T) {
	tests := []struct {
		stones []int
		want   int
	}{
		{[]int{2, 7, 4, 1, 8, 1}, 1},
		{[]int{3}, 3},
		{[]int{5, 5}, 0},
		{[]int{10, 4, 2, 10}, 2},
	}
	for _, tc := range tests {
		if got := lastStoneWeight(slices.Clone(tc.stones)); got != tc.want {
			t.Errorf("lastStoneWeight(%v) = %d, want %d", tc.stones, got, tc.want)
		}
	}
}

func TestKthLargest(t *testing.T) {
	h := Constructor(3, []int{4, 5, 8, 2})
	for _, step := range [][2]int{{3, 4}, {5, 5}, {10, 5}, {9, 8}, {4, 8}} {
		if got := h.Add(step[0]); got != step[1] {
			t.Fatalf("k = 3: Add(%d) = %d, want %d", step[0], got, step[1])
		}
	}
	h = Constructor(1, nil)
	if got := h.Add(-3); got != -3 {
		t.Errorf("k = 1, no numbers: Add(-3) = %d, want -3", got)
	}
	if got := h.Add(-5); got != -3 {
		t.Errorf("k = 1 after -3: Add(-5) = %d, want -3", got)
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
		{[][]int{{0, 1}, {9, 9}, {0, 0}, {-7, 0}}, 3, "[[-7 0] [0 0] [0 1]]"},
		{[][]int{{1, 1}, {2, 2}}, 2, "[[1 1] [2 2]]"},
	}
	for _, tc := range tests {
		got := slices.Clone(kClosest(slices.Clone(tc.points), tc.k))
		slices.SortFunc(got, slices.Compare[[]int])
		if fmt.Sprint(got) != tc.want {
			t.Errorf("kClosest(%v, %d) = %v (sorted), want %s", tc.points, tc.k, got, tc.want)
		}
	}
}

func TestRunOrder(t *testing.T) {
	names := []string{"a", "b", "c", "d", "e", "f"}
	priorities := []int{10, 20, 30, 40, 50, 60}
	tests := []struct {
		changes []Change
		want    string
	}{
		{nil, "[f e d c b a]"},
		{[]Change{{0, 70}}, "[a f e d c b]"},
		{[]Change{{5, 5}}, "[e d c b a f]"},
		{[]Change{{5, 5}, {1, 45}, {0, 99}}, "[a e b d c f]"},
	}
	for _, tc := range tests {
		if got := fmt.Sprint(RunOrder(names, priorities, tc.changes)); got != tc.want {
			t.Errorf("changes %+v: order %s, want %s", tc.changes, got, tc.want)
		}
	}
}

func TestKSmallestPairs(t *testing.T) {
	tests := []struct {
		a, b []int
		k    int
		want []int // the sums, sorted
	}{
		{[]int{1, 7, 11}, []int{2, 4, 6}, 3, []int{3, 5, 7}},
		{[]int{1, 1, 2}, []int{1, 2, 3}, 2, []int{2, 2}},
		{[]int{1, 2}, []int{3}, 5, []int{4, 5}},
		{[]int{-5, 0, 4}, []int{-1, 6}, 4, []int{-6, -1, 1, 3}},
		{[]int{1}, nil, 1, nil},
	}
	for _, tc := range tests {
		got := kSmallestPairs(tc.a, tc.b, tc.k)
		var sums []int
		for _, p := range got {
			if len(p) != 2 || !slices.Contains(tc.a, p[0]) || !slices.Contains(tc.b, p[1]) {
				t.Fatalf("kSmallestPairs(%v, %v, %d) = %v, but %v isn't a pair", tc.a, tc.b, tc.k, got, p)
			}
			sums = append(sums, p[0]+p[1])
		}
		slices.Sort(sums)
		if !slices.Equal(sums, tc.want) {
			t.Errorf("kSmallestPairs(%v, %v, %d) = %v with the sums %v, want the sums %v", tc.a, tc.b, tc.k, got, sums, tc.want)
		}
	}
	// 100,000 x 100,000 pairs: looking at all of them would take minutes.
	big := make([]int, 100_000)
	for i := range big {
		big[i] = i
	}
	if got := kSmallestPairs(big, big, 3); len(got) != 3 {
		t.Errorf("two slices with 100,000 numbers, k = 3: got %d pairs", len(got))
	}
}

func TestFindMaximizedCapital(t *testing.T) {
	tests := []struct {
		k, w             int
		profits, capital []int
		want             int
	}{
		{2, 0, []int{1, 2, 3}, []int{0, 1, 1}, 4},
		{3, 0, []int{1, 2, 3}, []int{0, 1, 2}, 6},
		{1, 0, []int{5}, []int{3}, 0},
		{10, 1, []int{4, 1}, []int{5, 1}, 2},
		{2, 5, []int{1, 9, 3, 7}, []int{0, 6, 5, 9}, 17},
	}
	for _, tc := range tests {
		got := findMaximizedCapital(tc.k, tc.w, slices.Clone(tc.profits), slices.Clone(tc.capital))
		if got != tc.want {
			t.Errorf("k = %d, w = %d, profits %v, capital %v: got %d, want %d", tc.k, tc.w, tc.profits, tc.capital, got, tc.want)
		}
	}
}
