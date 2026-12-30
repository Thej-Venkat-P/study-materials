package dsa11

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

func TestMaxDepth(t *testing.T) {
	tests := []struct {
		in   []int
		want int
	}{
		{[]int{3, 9, 20, null, null, 15, 7}, 3}, {[]int{1, null, 2}, 2}, {nil, 0}, {[]int{1}, 1},
	}
	for _, tc := range tests {
		if got := maxDepth(build(tc.in...)); got != tc.want {
			t.Errorf("maxDepth(%v) = %d, want %d", tc.in, got, tc.want)
		}
	}
}

func TestInvertTree(t *testing.T) {
	tests := []struct{ in, want []int }{
		{[]int{4, 2, 7, 1, 3, 6, 9}, []int{4, 7, 2, 9, 6, 3, 1}},
		{[]int{2, 1}, []int{2, null, 1}}, {nil, nil},
	}
	for _, tc := range tests {
		if got := flat(invertTree(build(tc.in...))); !slices.Equal(got, tc.want) {
			t.Errorf("invertTree(%v) = %v, want %v", tc.in, got, tc.want)
		}
	}
}

func TestLevelOrder(t *testing.T) {
	tests := []struct {
		in   []int
		want [][]int
	}{
		{[]int{3, 9, 20, null, null, 15, 7}, [][]int{{3}, {9, 20}, {15, 7}}},
		{[]int{1}, [][]int{{1}}}, {nil, nil},
	}
	for _, tc := range tests {
		if got := levelOrder(build(tc.in...)); !slices.EqualFunc(got, tc.want, slices.Equal[[]int]) {
			t.Errorf("levelOrder(%v) = %v, want %v", tc.in, got, tc.want)
		}
	}
}

func TestDiameterOfBinaryTree(t *testing.T) {
	tests := []struct {
		in   []int
		want int
	}{
		{[]int{1, 2, 3, 4, 5}, 3}, {[]int{1, 2}, 1}, {[]int{1}, 0}, {nil, 0},
		// the longest way (8-6-4-2-5-7-9) doesn't go through the root
		{[]int{1, 2, 3, 4, 5, null, null, 6, null, null, 7, 8, null, null, 9}, 6},
	}
	for _, tc := range tests {
		if got := diameterOfBinaryTree(build(tc.in...)); got != tc.want {
			t.Errorf("diameterOfBinaryTree(%v) = %d, want %d", tc.in, got, tc.want)
		}
	}
}

func TestLowestCommonAncestor(t *testing.T) {
	root := build(3, 5, 1, 6, 2, 0, 8, null, null, 7, 4)
	for _, tc := range []struct{ p, q, want int }{{5, 1, 3}, {5, 4, 5}, {7, 8, 3}, {6, 4, 5}, {0, 0, 0}} {
		if got := lowestCommonAncestor(root, find(root, tc.p), find(root, tc.q)); got.Val != tc.want {
			t.Errorf("lowestCommonAncestor(%d, %d) = %d, want %d", tc.p, tc.q, got.Val, tc.want)
		}
	}
}

// The deepest node on both ways from the root must be the answer.
func TestLowestCommonAncestorRandom(t *testing.T) {
	rng := rand.New(rand.NewPCG(1, 2))
	for range 500 {
		root := &TreeNode{Val: 0}
		parent := []int{-1}
		nodes := []*TreeNode{root}
		for len(nodes) < 1+rng.IntN(12) {
			p := rng.IntN(len(nodes))
			link := &nodes[p].Left
			if rng.IntN(2) == 0 {
				link = &nodes[p].Right
			}
			if *link == nil {
				*link = &TreeNode{Val: len(nodes)}
				nodes = append(nodes, *link)
				parent = append(parent, p)
			}
		}
		p, q := rng.IntN(len(nodes)), rng.IntN(len(nodes))
		above := map[int]bool{}
		for i := p; i >= 0; i = parent[i] {
			above[i] = true
		}
		want := q
		for !above[want] {
			want = parent[want]
		}
		if got := lowestCommonAncestor(root, nodes[p], nodes[q]); got != nodes[want] {
			t.Fatalf("tree %v: lowestCommonAncestor(%d, %d) = %d, want %d", flat(root), p, q, got.Val, want)
		}
	}
}
