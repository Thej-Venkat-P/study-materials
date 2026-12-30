package dsa23

import (
	"math/rand/v2"
	"slices"
	"testing"
)

func TestNumArray(t *testing.T) {
	a := Constructor([]int{1, 3, 5})
	if got := a.SumRange(0, 2); got != 9 {
		t.Errorf("SumRange(0, 2) = %d, want 9", got)
	}
	a.Update(1, 2)
	if got, one := a.SumRange(0, 2), a.SumRange(1, 1); got != 8 || one != 2 {
		t.Errorf("after Update(1, 2): sums %d and %d, want 8 and 2", got, one)
	}
	b := Constructor([]int{5, 3, 7, 9, 6, 4, 1, 2})
	if got := b.SumRange(2, 6); got != 27 {
		t.Errorf("SumRange(2, 6) = %d, want 27", got)
	}
	c := Constructor([]int{-4})
	if got := c.SumRange(0, 0); got != -4 {
		t.Errorf("one value: got %d, want -4", got)
	}
}

func TestMyCalendar(t *testing.T) {
	c := NewMyCalendar()
	steps := []struct {
		start, end int
		want       bool
	}{
		{10, 20, true}, {15, 25, false}, {20, 30, true}, {5, 40, false}, {5, 10, true}, {10, 11, false},
	}
	for _, s := range steps {
		if got := c.Book(s.start, s.end); got != s.want {
			t.Errorf("Book(%d, %d) = %v, want %v", s.start, s.end, got, s.want)
		}
	}
}

func TestSparseTable(t *testing.T) {
	if got := NewSparseTable([]int{8}).Min(0, 0); got != 8 {
		t.Errorf("one value: Min = %d, want 8", got)
	}
}

func TestCreateSortedArray(t *testing.T) {
	tests := []struct {
		in   []int
		want int
	}{
		{[]int{1, 5, 6, 2}, 1},
		{[]int{1, 2, 3, 6, 5, 4}, 3},
		{[]int{1, 3, 3, 3, 2, 4, 2, 1, 2}, 4},
		{[]int{7}, 0},
		{nil, 0},
	}
	for _, tc := range tests {
		if got := createSortedArray(tc.in); got != tc.want {
			t.Errorf("createSortedArray(%v) = %d, want %d", tc.in, got, tc.want)
		}
	}
}

// The trees and the calendar must agree with plain loops.
func TestRandom(t *testing.T) {
	rng := rand.New(rand.NewPCG(1, 2))
	for range 300 {
		nums := make([]int, 1+rng.IntN(20))
		for i := range nums {
			nums[i] = rng.IntN(21) - 10
		}
		array, table := Constructor(nums), NewSparseTable(nums)
		for range 20 {
			left := rng.IntN(len(nums))
			right := left + rng.IntN(len(nums)-left)
			if got, want := table.Min(left, right), slices.Min(nums[left:right+1]); got != want {
				t.Fatalf("Min(%d, %d) of %v = %d, want %d", left, right, nums, got, want)
			}
		}
		for range 20 {
			i, v := rng.IntN(len(nums)), rng.IntN(21)-10
			nums[i] = v
			array.Update(i, v)
			left := rng.IntN(len(nums))
			right := left + rng.IntN(len(nums)-left)
			want := 0
			for _, x := range nums[left : right+1] {
				want += x
			}
			if got := array.SumRange(left, right); got != want {
				t.Fatalf("SumRange(%d, %d) of %v = %d, want %d", left, right, nums, got, want)
			}
		}
		calendar := NewMyCalendar()
		var taken [40]bool
		for range 20 {
			start := rng.IntN(35)
			end := start + 1 + rng.IntN(5)
			want := !slices.Contains(taken[start:end], true)
			if got := calendar.Book(start, end); got != want {
				t.Fatalf("Book(%d, %d) = %v, want %v", start, end, got, want)
			}
			if want {
				for x := start; x < end; x++ {
					taken[x] = true
				}
			}
		}
	}
}
