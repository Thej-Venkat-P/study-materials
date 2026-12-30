package dsa15

import (
	"math/rand/v2"
	"slices"
	"testing"
)

func TestUnionFind(t *testing.T) {
	u := NewUnionFind(5)
	if !u.Union(0, 1) || !u.Union(3, 4) || u.Union(1, 0) {
		t.Fatal("Union must return true for two groups and false for one")
	}
	if u.Groups() != 3 || u.Find(0) != u.Find(1) || u.Find(0) == u.Find(3) {
		t.Errorf("after two unions: %d groups, want 3 ({0,1}, {2}, {3,4})", u.Groups())
	}
	u.Union(1, 4)
	if u.Groups() != 2 || u.Find(0) != u.Find(3) {
		t.Errorf("after the third union: %d groups, want 2", u.Groups())
	}
}

// respects says whether order lists every course once, each after its prerequisites.
func respects(order []int, n int, prerequisites [][]int) bool {
	if len(order) != n {
		return false
	}
	place := make([]int, n)
	for i := range place {
		place[i] = -1
	}
	for i, course := range order {
		if place[course] != -1 {
			return false
		}
		place[course] = i
	}
	for _, p := range prerequisites {
		if place[p[1]] >= place[p[0]] {
			return false
		}
	}
	return true
}

func TestCourses(t *testing.T) {
	tests := []struct {
		n    int
		pre  [][]int
		want bool
	}{
		{2, [][]int{{1, 0}}, true},
		{2, [][]int{{1, 0}, {0, 1}}, false},
		{4, [][]int{{1, 0}, {2, 0}, {3, 1}, {3, 2}}, true}, // a diamond is not a cycle
		{3, [][]int{{1, 0}, {2, 1}, {0, 2}}, false},
		{1, nil, true},
		{1, [][]int{{0, 0}}, false},
	}
	for _, tc := range tests {
		if got := canFinish(tc.n, tc.pre); got != tc.want {
			t.Errorf("canFinish(%d, %v) = %v, want %v", tc.n, tc.pre, got, tc.want)
		}
		order := findOrder(tc.n, tc.pre)
		if tc.want && !respects(order, tc.n, tc.pre) || !tc.want && len(order) != 0 {
			t.Errorf("findOrder(%d, %v) = %v", tc.n, tc.pre, order)
		}
	}
}

func TestFindRedundantConnection(t *testing.T) {
	tests := []struct {
		edges [][]int
		want  []int
	}{
		{[][]int{{1, 2}, {1, 3}, {2, 3}}, []int{2, 3}},
		{[][]int{{1, 2}, {2, 3}, {3, 4}, {1, 4}, {1, 5}}, []int{1, 4}},
		{nil, nil},
	}
	for _, tc := range tests {
		if got := findRedundantConnection(tc.edges); !slices.Equal(got, tc.want) {
			t.Errorf("findRedundantConnection(%v) = %v, want %v", tc.edges, got, tc.want)
		}
	}
}

func TestFindMinHeightTrees(t *testing.T) {
	tests := []struct {
		n     int
		edges [][]int
		want  []int
	}{
		{4, [][]int{{1, 0}, {1, 2}, {1, 3}}, []int{1}},
		{6, [][]int{{3, 0}, {3, 1}, {3, 2}, {3, 4}, {5, 4}}, []int{3, 4}},
		{1, nil, []int{0}},
		{2, [][]int{{0, 1}}, []int{0, 1}},
	}
	for _, tc := range tests {
		got := findMinHeightTrees(tc.n, tc.edges)
		slices.Sort(got)
		if !slices.Equal(got, tc.want) {
			t.Errorf("findMinHeightTrees(%d, %v) = %v, want %v", tc.n, tc.edges, got, tc.want)
		}
	}
}

// The simple version tries to take any course whose prerequisites are done, again and again.
func TestCoursesRandom(t *testing.T) {
	rng := rand.New(rand.NewPCG(1, 2))
	for range 1000 {
		n := 1 + rng.IntN(6)
		var pre [][]int
		for range rng.IntN(8) {
			pre = append(pre, []int{rng.IntN(n), rng.IntN(n)})
		}
		done := make([]bool, n)
		for range n {
			for c := range n {
				ready := true
				for _, p := range pre {
					ready = ready && (p[0] != c || done[p[1]])
				}
				done[c] = done[c] || ready
			}
		}
		want := !slices.Contains(done, false)
		if got := canFinish(n, pre); got != want {
			t.Fatalf("canFinish(%d, %v) = %v, want %v", n, pre, got, want)
		}
		if order := findOrder(n, pre); want && !respects(order, n, pre) || !want && len(order) != 0 {
			t.Fatalf("findOrder(%d, %v) = %v", n, pre, order)
		}
	}
}
