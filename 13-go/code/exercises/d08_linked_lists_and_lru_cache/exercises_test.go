package d08

import (
	"slices"
	"testing"
)

func fromSlice(values []int) *ListNode {
	var head *ListNode
	for _, v := range slices.Backward(values) {
		head = &ListNode{v, head}
	}
	return head
}

// toSlice reads at most 1,000 nodes, so that a cycle doesn't stop the tests.
func toSlice(head *ListNode) []int {
	out := []int{}
	for ; head != nil && len(out) < 1000; head = head.Next {
		out = append(out, head.Val)
	}
	return out
}

func check(t *testing.T, call string, in, want []int, got *ListNode) {
	t.Helper()
	if s := toSlice(got); len(s) == 1000 {
		t.Errorf("%s of %v: the result has a cycle", call, in)
	} else if !slices.Equal(s, want) {
		t.Errorf("%s of %v = %v, want %v", call, in, s, want)
	}
}

func TestRemoveElements(t *testing.T) {
	tests := []struct {
		in, want []int
	}{
		{[]int{1, 7, 2, 3}, []int{1, 2, 3}},
		{[]int{7, 1, 2}, []int{1, 2}},
		{[]int{1, 7, 7, 2, 7}, []int{1, 2}},
		{[]int{7, 7, 7}, nil},
		{nil, nil},
	}
	for _, tc := range tests {
		check(t, "removeElements(7)", tc.in, tc.want, removeElements(fromSlice(tc.in), 7))
	}
}

func TestIsPalindrome(t *testing.T) {
	tests := []struct {
		in   []int
		want bool
	}{
		{[]int{1, 2, 2, 1}, true},
		{[]int{1, 2, 3, 2, 1}, true},
		{[]int{1, 2}, false},
		{[]int{1, 2, 3, 1}, false},
		{[]int{4}, true},
	}
	for _, tc := range tests {
		if got := isPalindrome(fromSlice(tc.in)); got != tc.want {
			t.Errorf("isPalindrome(%v) = %t, want %t", tc.in, got, tc.want)
		}
	}
}

func TestRemoveNthFromEnd(t *testing.T) {
	tests := []struct {
		in   []int
		n    int
		want []int
	}{
		{[]int{1, 2, 3, 4, 5}, 2, []int{1, 2, 3, 5}},
		{[]int{1, 2, 3}, 1, []int{1, 2}},
		{[]int{1, 2, 3}, 3, []int{2, 3}},
		{[]int{1}, 1, nil},
	}
	for _, tc := range tests {
		got := toSlice(removeNthFromEnd(fromSlice(tc.in), tc.n))
		if !slices.Equal(got, tc.want) {
			t.Errorf("removeNthFromEnd(%v, %d) = %v, want %v", tc.in, tc.n, got, tc.want)
		}
	}
}

func TestReorderList(t *testing.T) {
	tests := []struct {
		in, want []int
	}{
		{[]int{1, 2, 3, 4}, []int{1, 4, 2, 3}},
		{[]int{1, 2, 3, 4, 5}, []int{1, 5, 2, 4, 3}},
		{[]int{1, 2}, []int{1, 2}},
		{[]int{1}, []int{1}},
		{nil, nil},
	}
	for _, tc := range tests {
		head := fromSlice(tc.in)
		reorderList(head)
		check(t, "reorderList", tc.in, tc.want, head)
	}
}

func TestLRUCache(t *testing.T) {
	c := Constructor(2)
	get := func(key, want int) {
		t.Helper()
		if got := c.Get(key); got != want {
			t.Fatalf("Get(%d) = %d, want %d", key, got, want)
		}
	}
	get(1, -1)
	c.Put(1, 10)
	c.Put(2, 20)
	get(1, 10)
	c.Put(3, 30) // drops 2
	get(2, -1)
	get(3, 30)
	get(1, 10)
	c.Put(3, 33) // a new value for an old key counts as used
	c.Put(4, 40) // drops 1
	get(1, -1)
	get(3, 33)
	get(4, 40)
}

func TestReverseKGroup(t *testing.T) {
	tests := []struct {
		in   []int
		k    int
		want []int
	}{
		{[]int{1, 2, 3, 4, 5}, 2, []int{2, 1, 4, 3, 5}},
		{[]int{1, 2, 3, 4, 5, 6}, 3, []int{3, 2, 1, 6, 5, 4}},
		{[]int{1, 2, 3}, 1, []int{1, 2, 3}},
		{[]int{1, 2}, 3, []int{1, 2}},
	}
	for _, tc := range tests {
		got := toSlice(reverseKGroup(fromSlice(tc.in), tc.k))
		if !slices.Equal(got, tc.want) {
			t.Errorf("reverseKGroup(%v, %d) = %v, want %v", tc.in, tc.k, got, tc.want)
		}
	}
}
