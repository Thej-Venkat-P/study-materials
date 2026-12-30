package dsa06

import (
	"math/rand/v2"
	"slices"
	"testing"
)

func TestFirstBadVersion(t *testing.T) {
	for _, tc := range []struct{ n, bad int }{{5, 4}, {1, 1}, {10, 1}, {10, 10}, {2126753390, 1702766719}} {
		isBadVersion = func(v int) bool { return v >= tc.bad }
		if got := firstBadVersion(tc.n); got != tc.bad {
			t.Errorf("firstBadVersion(%d) = %d, want %d", tc.n, got, tc.bad)
		}
	}
}

func TestFindMin(t *testing.T) {
	tests := []struct {
		nums []int
		want int
	}{
		{[]int{12, 15, 19, 23, 2, 6, 9}, 2}, {[]int{3, 4, 5, 1, 2}, 1}, {[]int{4, 5, 6, 7, 0, 1, 2}, 0},
		{[]int{11, 13, 15, 17}, 11}, {[]int{2, 1}, 1}, {[]int{7}, 7},
	}
	for _, tc := range tests {
		if got := findMin(tc.nums); got != tc.want {
			t.Errorf("findMin(%v) = %d, want %d", tc.nums, got, tc.want)
		}
	}
}

func TestSearch(t *testing.T) {
	tests := []struct {
		nums         []int
		target, want int
	}{
		{[]int{4, 5, 6, 7, 0, 1, 2}, 0, 4}, {[]int{4, 5, 6, 7, 0, 1, 2}, 3, -1}, {[]int{1}, 0, -1},
		{[]int{1}, 1, 0}, {[]int{3, 1}, 1, 1}, {[]int{5, 1, 3}, 5, 0}, {nil, 5, -1},
	}
	for _, tc := range tests {
		if got := search(tc.nums, tc.target); got != tc.want {
			t.Errorf("search(%v, %d) = %d, want %d", tc.nums, tc.target, got, tc.want)
		}
	}
}

// Every rotation of a random sorted slice must agree with a linear scan.
func TestSearchRandom(t *testing.T) {
	rng := rand.New(rand.NewPCG(1, 2))
	for range 500 {
		sorted := rng.Perm(20)[:1+rng.IntN(10)]
		slices.Sort(sorted)
		r := rng.IntN(len(sorted))
		nums := slices.Concat(sorted[r:], sorted[:r])
		target := rng.IntN(20)
		if got, want := search(nums, target), slices.Index(nums, target); got != want {
			t.Fatalf("search(%v, %d) = %d, want %d", nums, target, got, want)
		}
		if got := findMin(nums); got != sorted[0] {
			t.Fatalf("findMin(%v) = %d, want %d", nums, got, sorted[0])
		}
	}
}

func TestMinEatingSpeed(t *testing.T) {
	tests := []struct {
		piles   []int
		h, want int
	}{
		{[]int{3, 6, 7, 11}, 8, 4}, {[]int{30, 11, 23, 4, 20}, 5, 30}, {[]int{30, 11, 23, 4, 20}, 6, 23},
		{[]int{1}, 1, 1}, {[]int{1000000000}, 2, 500000000}, {[]int{4, 4, 4}, 3, 4},
	}
	for _, tc := range tests {
		if got := minEatingSpeed(tc.piles, tc.h); got != tc.want {
			t.Errorf("minEatingSpeed(%v, %d) = %d, want %d", tc.piles, tc.h, got, tc.want)
		}
	}
}

func TestTimeMap(t *testing.T) {
	m := Constructor()
	m.Set("foo", "bar", 1)
	m.Set("foo", "bar2", 4)
	tests := []struct {
		key  string
		time int
		want string
	}{
		{"foo", 0, ""}, {"foo", 1, "bar"}, {"foo", 3, "bar"}, {"foo", 4, "bar2"},
		{"foo", 5, "bar2"}, {"baz", 1, ""},
	}
	for _, tc := range tests {
		if got := m.Get(tc.key, tc.time); got != tc.want {
			t.Errorf("Get(%q, %d) = %q, want %q", tc.key, tc.time, got, tc.want)
		}
	}
}
