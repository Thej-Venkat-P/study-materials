package b03

import (
	"slices"
	"testing"
)

func TestGrade(t *testing.T) {
	tests := []struct {
		points int
		want   string
	}{{100, "A"}, {90, "A"}, {89, "B"}, {75, "B"}, {50, "C"}, {49, "F"}, {0, "F"}}
	for _, tc := range tests {
		if got := Grade(tc.points); got != tc.want {
			t.Errorf("Grade(%d) = %q, want %q", tc.points, got, tc.want)
		}
	}
}

func TestSumDigits(t *testing.T) {
	tests := []struct{ n, want int }{{0, 0}, {7, 7}, {2026, 10}, {1000, 1}, {99999, 45}}
	for _, tc := range tests {
		if got := SumDigits(tc.n); got != tc.want {
			t.Errorf("SumDigits(%d) = %d, want %d", tc.n, got, tc.want)
		}
	}
}

func TestMinMax(t *testing.T) {
	tests := []struct {
		nums            []int
		lowest, highest int
		ok              bool
	}{
		{[]int{4, 9, 2}, 2, 9, true},
		{[]int{-5}, -5, -5, true},
		{[]int{3, 8}, 3, 8, true},
		{nil, 0, 0, false},
	}
	for _, tc := range tests {
		lowest, highest, ok := MinMax(tc.nums...)
		if lowest != tc.lowest || highest != tc.highest || ok != tc.ok {
			t.Errorf("MinMax(%v) = %d, %d, %t, want %d, %d, %t",
				tc.nums, lowest, highest, ok, tc.lowest, tc.highest, tc.ok)
		}
	}
}

func TestUntil(t *testing.T) {
	tests := []struct{ words, want []string }{
		{[]string{"go", "", "fast", "stop", "now"}, []string{"go", "fast"}},
		{[]string{"stop", "go"}, nil},
		{[]string{"no", "end"}, []string{"no", "end"}},
	}
	for _, tc := range tests {
		if got := Until(tc.words); !slices.Equal(got, tc.want) {
			t.Errorf("Until(%q) = %q, want %q", tc.words, got, tc.want)
		}
	}
}

func TestApply(t *testing.T) {
	double := func(n int) int { return n * 2 }
	addOne := func(n int) int { return n + 1 }
	nums := []int{1, 2, 3}
	if got, want := Apply(nums, double, addOne), []int{3, 5, 7}; !slices.Equal(got, want) {
		t.Errorf("Apply([1 2 3], double, addOne) = %v, want %v", got, want)
	}
	if got, want := Apply(nums, addOne, double), []int{4, 6, 8}; !slices.Equal(got, want) {
		t.Errorf("Apply([1 2 3], addOne, double) = %v, want %v", got, want)
	}
	if got := Apply(nums); !slices.Equal(got, nums) {
		t.Errorf("Apply([1 2 3]) = %v, want %v", got, nums)
	}
	if !slices.Equal(nums, []int{1, 2, 3}) {
		t.Errorf("the input changed to %v", nums)
	}
}

func TestPrimes(t *testing.T) {
	tests := []struct {
		limit int
		want  []int
	}{
		{1, nil},
		{2, []int{2}},
		{30, []int{2, 3, 5, 7, 11, 13, 17, 19, 23, 29}},
	}
	for _, tc := range tests {
		if got := Primes(tc.limit); !slices.Equal(got, tc.want) {
			t.Errorf("Primes(%d) = %v, want %v", tc.limit, got, tc.want)
		}
	}
	if got := len(Primes(10_000)); got != 1229 {
		t.Errorf("Primes(10000) has %d numbers, want 1229", got)
	}
}
