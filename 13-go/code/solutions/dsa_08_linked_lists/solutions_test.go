package dsa08

import (
	"math/rand/v2"
	"slices"
	"testing"
)

func build(values ...int) *ListNode {
	var head *ListNode
	for _, v := range slices.Backward(values) {
		head = &ListNode{v, head}
	}
	return head
}

func values(head *ListNode) []int {
	var out []int
	for p := head; p != nil; p = p.Next {
		out = append(out, p.Val)
	}
	return out
}

func TestReverseList(t *testing.T) {
	tests := []struct{ in, want []int }{
		{[]int{1, 2, 3, 4, 5}, []int{5, 4, 3, 2, 1}}, {[]int{1, 2}, []int{2, 1}}, {[]int{1}, []int{1}}, {nil, nil},
	}
	for _, tc := range tests {
		if got := values(reverseList(build(tc.in...))); !slices.Equal(got, tc.want) {
			t.Errorf("reverseList(%v) = %v, want %v", tc.in, got, tc.want)
		}
	}
}

func TestMiddleNode(t *testing.T) {
	tests := []struct{ in, want []int }{
		{[]int{1, 2, 3, 4, 5}, []int{3, 4, 5}}, {[]int{1, 2, 3, 4, 5, 6}, []int{4, 5, 6}},
		{[]int{1}, []int{1}}, {nil, nil},
	}
	for _, tc := range tests {
		if got := values(middleNode(build(tc.in...))); !slices.Equal(got, tc.want) {
			t.Errorf("middleNode(%v) = %v, want %v", tc.in, got, tc.want)
		}
	}
}

func TestMergeTwoLists(t *testing.T) {
	tests := []struct{ a, b, want []int }{
		{[]int{1, 2, 4}, []int{1, 3, 4}, []int{1, 1, 2, 3, 4, 4}}, {nil, nil, nil},
		{nil, []int{0}, []int{0}}, {[]int{5}, []int{1, 2}, []int{1, 2, 5}},
	}
	for _, tc := range tests {
		if got := values(mergeTwoLists(build(tc.a...), build(tc.b...))); !slices.Equal(got, tc.want) {
			t.Errorf("mergeTwoLists(%v, %v) = %v, want %v", tc.a, tc.b, got, tc.want)
		}
	}
}

func TestRemoveNthFromEnd(t *testing.T) {
	tests := []struct {
		in   []int
		n    int
		want []int
	}{
		{[]int{1, 2, 3, 4, 5}, 2, []int{1, 2, 3, 5}}, {[]int{1}, 1, nil},
		{[]int{1, 2}, 1, []int{1}}, {[]int{1, 2}, 2, []int{2}},
	}
	for _, tc := range tests {
		if got := values(removeNthFromEnd(build(tc.in...), tc.n)); !slices.Equal(got, tc.want) {
			t.Errorf("removeNthFromEnd(%v, %d) = %v, want %v", tc.in, tc.n, got, tc.want)
		}
	}
}

// Working on a slice must agree with the pointers.
func TestRemoveNthFromEndRandom(t *testing.T) {
	rng := rand.New(rand.NewPCG(1, 2))
	for range 500 {
		in := make([]int, 1+rng.IntN(10))
		for i := range in {
			in[i] = rng.IntN(5)
		}
		n := 1 + rng.IntN(len(in))
		want := slices.Delete(slices.Clone(in), len(in)-n, len(in)-n+1)
		if got := values(removeNthFromEnd(build(in...), n)); !slices.Equal(got, want) {
			t.Fatalf("removeNthFromEnd(%v, %d) = %v, want %v", in, n, got, want)
		}
	}
}

func TestFindDuplicate(t *testing.T) {
	tests := []struct {
		nums []int
		want int
	}{
		{[]int{1, 3, 4, 2, 2}, 2}, {[]int{3, 1, 3, 4, 2}, 3}, {[]int{3, 3, 3, 3, 3}, 3},
		{[]int{1, 1}, 1}, {[]int{2, 5, 9, 6, 9, 3, 8, 9, 7, 1}, 9},
	}
	for _, tc := range tests {
		if got := findDuplicate(tc.nums); got != tc.want {
			t.Errorf("findDuplicate(%v) = %d, want %d", tc.nums, got, tc.want)
		}
	}
}

func TestLRUCache(t *testing.T) {
	cache := Constructor(2)
	get := func(key, want int) {
		t.Helper()
		if got := cache.Get(key); got != want {
			t.Errorf("Get(%d) = %d, want %d", key, got, want)
		}
	}
	cache.Put(1, 1)
	cache.Put(2, 2)
	get(1, 1)
	cache.Put(3, 3) // evicts 2
	get(2, -1)
	cache.Put(4, 4) // evicts 1
	get(1, -1)
	get(3, 3)
	get(4, 4)
	cache.Put(3, 30) // an update makes 3 the newest
	cache.Put(5, 5)  // evicts 4
	get(4, -1)
	get(3, 30)
	get(5, 5)
}
