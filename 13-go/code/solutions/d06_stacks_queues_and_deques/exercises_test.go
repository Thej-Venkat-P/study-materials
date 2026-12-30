package d06

import (
	"slices"
	"testing"
)

func TestIsValid(t *testing.T) {
	tests := []struct {
		s    string
		want bool
	}{
		{"()[]{}", true},
		{"{[()]}", true},
		{"(]", false},
		{"([)]", false},
		{"((", false},
		{"))", false},
	}
	for _, tc := range tests {
		if got := isValid(tc.s); got != tc.want {
			t.Errorf("isValid(%q) = %t, want %t", tc.s, got, tc.want)
		}
	}
}

func TestEvalRPN(t *testing.T) {
	tests := []struct {
		tokens []string
		want   int
	}{
		{[]string{"2", "1", "+", "3", "*"}, 9},
		{[]string{"4", "13", "5", "/", "+"}, 6},
		{[]string{"7", "-2", "/"}, -3}, // cut towards zero
		{[]string{"10", "4", "-"}, 6},
		{[]string{"-18"}, -18},
	}
	for _, tc := range tests {
		if got := evalRPN(tc.tokens); got != tc.want {
			t.Errorf("evalRPN(%q) = %d, want %d", tc.tokens, got, tc.want)
		}
	}
}

func TestMyCircularQueue(t *testing.T) {
	q := Constructor(3)
	flag := func(call string, got, want bool) {
		t.Helper()
		if got != want {
			t.Errorf("%s = %t, want %t", call, got, want)
		}
	}
	number := func(call string, got, want int) {
		t.Helper()
		if got != want {
			t.Errorf("%s = %d, want %d", call, got, want)
		}
	}
	flag("IsEmpty() of a new queue", q.IsEmpty(), true)
	number("Front() of a new queue", q.Front(), -1)
	number("Rear() of a new queue", q.Rear(), -1)
	flag("EnQueue(1)", q.EnQueue(1), true)
	flag("EnQueue(2)", q.EnQueue(2), true)
	flag("EnQueue(3)", q.EnQueue(3), true)
	flag("EnQueue(4) into a full queue", q.EnQueue(4), false)
	flag("IsFull()", q.IsFull(), true)
	number("Rear()", q.Rear(), 3)
	flag("DeQueue()", q.DeQueue(), true)
	flag("EnQueue(4)", q.EnQueue(4), true)
	number("Rear()", q.Rear(), 4)
	number("Front()", q.Front(), 2)
	for range 3 {
		flag("DeQueue()", q.DeQueue(), true)
	}
	flag("DeQueue() of an empty queue", q.DeQueue(), false)
	flag("IsEmpty()", q.IsEmpty(), true)
}

func TestOrangesRotting(t *testing.T) {
	tests := []struct {
		name string
		grid [][]int
		want int
	}{
		{"all rot", [][]int{{2, 1, 1}, {1, 1, 0}, {0, 1, 1}}, 4},
		{"one is out of reach", [][]int{{2, 1, 1}, {0, 1, 1}, {1, 0, 1}}, -1},
		{"none is fresh", [][]int{{0, 2}}, 0},
		{"two start at once", [][]int{{2, 1, 1, 1, 2}}, 2},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			if got := orangesRotting(tc.grid); got != tc.want {
				t.Errorf("got %d, want %d", got, tc.want)
			}
		})
	}
}

func TestNextGreaterElements(t *testing.T) {
	tests := []struct{ nums, want []int }{
		{[]int{1, 2, 1}, []int{2, -1, 2}},
		{[]int{1, 2, 3, 4, 3}, []int{2, 3, 4, -1, 4}},
		{[]int{5, 5}, []int{-1, -1}},
		{[]int{3, 1, 2}, []int{-1, 2, 3}},
	}
	for _, tc := range tests {
		if got := nextGreaterElements(tc.nums); !slices.Equal(got, tc.want) {
			t.Errorf("nextGreaterElements(%v) = %v, want %v", tc.nums, got, tc.want)
		}
	}
}

func TestLargestRectangleArea(t *testing.T) {
	tests := []struct {
		heights []int
		want    int
	}{
		{[]int{2, 1, 5, 6, 2, 3}, 10},
		{[]int{2, 4}, 4},
		{[]int{3, 3, 3}, 9},
		{[]int{1, 2, 3, 4, 5}, 9},
		{[]int{4, 0, 4}, 4},
	}
	for _, tc := range tests {
		if got := largestRectangleArea(tc.heights); got != tc.want {
			t.Errorf("largestRectangleArea(%v) = %d, want %d", tc.heights, got, tc.want)
		}
	}
}
