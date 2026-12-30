package dsa09

import (
	"math/rand/v2"
	"slices"
	"testing"
)

func TestIsValid(t *testing.T) {
	tests := []struct {
		s    string
		want bool
	}{
		{"()", true}, {"()[]{}", true}, {"(]", false}, {"([]{()})", true}, {"([)]", false},
		{"(((", false}, {"])", false}, {"", true}, {")", false},
	}
	for _, tc := range tests {
		if got := isValid(tc.s); got != tc.want {
			t.Errorf("isValid(%q) = %v, want %v", tc.s, got, tc.want)
		}
	}
}

func TestEvalRPN(t *testing.T) {
	tests := []struct {
		tokens []string
		want   int
	}{
		{[]string{"2", "1", "+", "3", "*"}, 9}, {[]string{"4", "13", "5", "/", "+"}, 6},
		{[]string{"10", "6", "9", "3", "+", "-11", "*", "/", "*", "17", "+", "5", "+"}, 22},
		{[]string{"7", "-2", "/"}, -3}, {[]string{"42"}, 42},
	}
	for _, tc := range tests {
		if got := evalRPN(tc.tokens); got != tc.want {
			t.Errorf("evalRPN(%q) = %d, want %d", tc.tokens, got, tc.want)
		}
	}
}

func TestDailyTemperatures(t *testing.T) {
	tests := []struct{ temperatures, want []int }{
		{[]int{73, 74, 75, 71, 69, 72, 76, 73}, []int{1, 1, 4, 2, 1, 1, 0, 0}},
		{[]int{30, 40, 50, 60}, []int{1, 1, 1, 0}}, {[]int{50, 50, 50}, []int{0, 0, 0}},
		{[]int{40}, []int{0}}, {nil, nil},
	}
	for _, tc := range tests {
		if got := dailyTemperatures(tc.temperatures); !slices.Equal(got, tc.want) {
			t.Errorf("dailyTemperatures(%v) = %v, want %v", tc.temperatures, got, tc.want)
		}
	}
}

func TestLargestRectangleArea(t *testing.T) {
	tests := []struct {
		heights []int
		want    int
	}{
		{[]int{2, 1, 5, 6, 2, 3}, 10}, {[]int{2, 4}, 4}, {[]int{1}, 1}, {[]int{0}, 0},
		{[]int{2, 2, 2}, 6}, {[]int{6, 2, 5, 4, 5, 1, 6}, 12}, {nil, 0},
	}
	for _, tc := range tests {
		if got := largestRectangleArea(tc.heights); got != tc.want {
			t.Errorf("largestRectangleArea(%v) = %d, want %d", tc.heights, got, tc.want)
		}
	}
}

// Trying every part of the chart must agree with the stack.
func TestLargestRectangleAreaRandom(t *testing.T) {
	rng := rand.New(rand.NewPCG(1, 2))
	for range 500 {
		heights := make([]int, 1+rng.IntN(10))
		for i := range heights {
			heights[i] = rng.IntN(8)
		}
		want := 0
		for i := range heights {
			for j := i + 1; j <= len(heights); j++ {
				want = max(want, slices.Min(heights[i:j])*(j-i))
			}
		}
		if got := largestRectangleArea(heights); got != want {
			t.Fatalf("largestRectangleArea(%v) = %d, want %d", heights, got, want)
		}
	}
}

func TestMyQueue(t *testing.T) {
	q := Constructor()
	q.Push(1)
	q.Push(2)
	if got := q.Peek(); got != 1 {
		t.Errorf("Peek() = %d, want 1", got)
	}
	if got := q.Pop(); got != 1 {
		t.Errorf("Pop() = %d, want 1", got)
	}
	q.Push(3) // goes to in while 2 is still in out
	for _, want := range []int{2, 3} {
		if q.Empty() {
			t.Fatalf("Empty() = true before %d", want)
		}
		if got := q.Pop(); got != want {
			t.Errorf("Pop() = %d, want %d", got, want)
		}
	}
	if !q.Empty() {
		t.Error("Empty() = false, want true")
	}
}
