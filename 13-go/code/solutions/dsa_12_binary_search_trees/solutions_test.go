package dsa12

import (
	"math"
	"math/rand/v2"
	"slices"
	"testing"
)

const null = math.MinInt

// build makes a tree from LeetCode's level order; null marks a missing child.
func build(values ...int) *TreeNode {
	if len(values) == 0 || values[0] == null {
		return nil
	}
	root := &TreeNode{Val: values[0]}
	queue := []*TreeNode{root}
	for i := 1; i < len(values); i += 2 {
		n := queue[0]
		queue = queue[1:]
		for side, link := range []**TreeNode{&n.Left, &n.Right} {
			if i+side < len(values) && values[i+side] != null {
				*link = &TreeNode{Val: values[i+side]}
				queue = append(queue, *link)
			}
		}
	}
	return root
}

// flat writes a tree back in level order, without trailing nulls.
func flat(root *TreeNode) []int {
	var out []int
	for queue := []*TreeNode{root}; len(queue) > 0; queue = queue[1:] {
		n := queue[0]
		if n == nil {
			out = append(out, null)
			continue
		}
		out = append(out, n.Val)
		queue = append(queue, n.Left, n.Right)
	}
	for len(out) > 0 && out[len(out)-1] == null {
		out = out[:len(out)-1]
	}
	return out
}

func find(root *TreeNode, val int) *TreeNode {
	if root == nil || root.Val == val {
		return root
	}
	if n := find(root.Left, val); n != nil {
		return n
	}
	return find(root.Right, val)
}

func TestInsertIntoBST(t *testing.T) {
	tests := []struct {
		in   []int
		val  int
		want []int
	}{
		{[]int{4, 2, 7, 1, 3}, 5, []int{4, 2, 7, 1, 3, 5}},
		{[]int{40, 20, 60, 10, 30, 50, 70}, 25, []int{40, 20, 60, 10, 30, 50, 70, null, null, 25}},
		{nil, 5, []int{5}},
	}
	for _, tc := range tests {
		if got := flat(insertIntoBST(build(tc.in...), tc.val)); !slices.Equal(got, tc.want) {
			t.Errorf("insertIntoBST(%v, %d) = %v, want %v", tc.in, tc.val, got, tc.want)
		}
	}
}

func TestIsValidBST(t *testing.T) {
	tests := []struct {
		in   []int
		want bool
	}{
		{[]int{2, 1, 3}, true}, {[]int{5, 1, 4, null, null, 3, 6}, false},
		{[]int{5, 4, 6, null, null, 3, 7}, false}, // 3 is in the right part of 5
		{[]int{2, 2, 2}, false}, {[]int{math.MaxInt32}, true},
		{[]int{math.MinInt32, null, math.MaxInt32}, true}, {nil, true},
	}
	for _, tc := range tests {
		if got := isValidBST(build(tc.in...)); got != tc.want {
			t.Errorf("isValidBST(%v) = %v, want %v", tc.in, got, tc.want)
		}
	}
}

func TestKthSmallest(t *testing.T) {
	tests := []struct {
		in      []int
		k, want int
	}{
		{[]int{3, 1, 4, null, 2}, 1, 1}, {[]int{5, 3, 6, 2, 4, null, null, 1}, 3, 3},
		{[]int{8, 3, 10, 1, 6, null, 14, null, null, 4, 7, 13}, 9, 14}, {[]int{1}, 1, 1},
	}
	for _, tc := range tests {
		if got := kthSmallest(build(tc.in...), tc.k); got != tc.want {
			t.Errorf("kthSmallest(%v, %d) = %d, want %d", tc.in, tc.k, got, tc.want)
		}
	}
}

func TestLowestCommonAncestor(t *testing.T) {
	root := build(6, 2, 8, 0, 4, 7, 9, null, null, 3, 5)
	for _, tc := range []struct{ p, q, want int }{{2, 8, 6}, {2, 4, 2}, {3, 5, 4}, {9, 7, 8}} {
		if got := lowestCommonAncestor(root, find(root, tc.p), find(root, tc.q)); got.Val != tc.want {
			t.Errorf("lowestCommonAncestor(%d, %d) = %d, want %d", tc.p, tc.q, got.Val, tc.want)
		}
	}
}

func TestContainsNearbyAlmostDuplicate(t *testing.T) {
	tests := []struct {
		nums                 []int
		indexDiff, valueDiff int
		want                 bool
	}{
		{[]int{1, 2, 3, 1}, 3, 0, true}, {[]int{1, 5, 9, 1, 5, 9}, 2, 3, false},
		{[]int{1, 3, 6, 2}, 1, 2, true}, {[]int{math.MinInt32, math.MaxInt32}, 1, 1, false},
		{[]int{1, 2}, 0, 5, false}, {[]int{-3, 3}, 1, 4, false}, {nil, 1, 1, false},
	}
	for _, tc := range tests {
		if got := containsNearbyAlmostDuplicate(tc.nums, tc.indexDiff, tc.valueDiff); got != tc.want {
			t.Errorf("containsNearbyAlmostDuplicate(%v, %d, %d) = %v, want %v",
				tc.nums, tc.indexDiff, tc.valueDiff, got, tc.want)
		}
	}
}

// Comparing every near pair must agree with the buckets.
func TestContainsNearbyAlmostDuplicateRandom(t *testing.T) {
	rng := rand.New(rand.NewPCG(1, 2))
	for range 1000 {
		nums := make([]int, rng.IntN(10))
		for i := range nums {
			nums[i] = rng.IntN(31) - 15
		}
		indexDiff, valueDiff := rng.IntN(5), rng.IntN(5)
		want := false
		for i := range nums {
			for j := i + 1; j < len(nums) && j-i <= indexDiff; j++ {
				if max(nums[i]-nums[j], nums[j]-nums[i]) <= valueDiff {
					want = true
				}
			}
		}
		if got := containsNearbyAlmostDuplicate(nums, indexDiff, valueDiff); got != want {
			t.Fatalf("containsNearbyAlmostDuplicate(%v, %d, %d) = %v, want %v", nums, indexDiff, valueDiff, got, want)
		}
	}
}
