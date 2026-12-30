// Package dsa12 holds the Go templates of the DSA lesson "Binary search trees".
//
// Lesson: 08-dsa/12_binary_search_trees.ipynb, section "In Go". Run: go test ./solutions/dsa_12...
package dsa12

import "math"

// TreeNode is LeetCode's node of a binary tree.
type TreeNode struct {
	Val         int
	Left, Right *TreeNode
}

// LeetCode 701, Insert into a Binary Search Tree: walk down to the empty link.
func insertIntoBST(root *TreeNode, val int) *TreeNode {
	link := &root // points to the field (or variable) that we may have to fill
	for *link != nil {
		if val < (*link).Val {
			link = &(*link).Left
		} else {
			link = &(*link).Right
		}
	}
	*link = &TreeNode{Val: val}
	return root
}

// LeetCode 98, Validate Binary Search Tree: in sorted order, every value must rise.
func isValidBST(root *TreeNode) bool {
	last := math.MinInt // below every value: LeetCode's values have 32 bits
	var rising func(n *TreeNode) bool
	rising = func(n *TreeNode) bool {
		if n == nil {
			return true
		}
		if !rising(n.Left) || n.Val <= last {
			return false
		}
		last = n.Val
		return rising(n.Right)
	}
	return rising(root)
}

// LeetCode 230, Kth Smallest Element in a BST: in order with your own stack, stop early.
func kthSmallest(root *TreeNode, k int) int {
	var stack []*TreeNode
	for n := root; n != nil || len(stack) > 0; {
		for ; n != nil; n = n.Left {
			stack = append(stack, n)
		}
		n = stack[len(stack)-1]
		stack = stack[:len(stack)-1]
		if k--; k == 0 {
			return n.Val
		}
		n = n.Right
	}
	return -1 // fewer than k values
}

// LeetCode 235, Lowest Common Ancestor of a BST: walk down until p and q part.
func lowestCommonAncestor(root, p, q *TreeNode) *TreeNode {
	for root != nil {
		switch {
		case p.Val < root.Val && q.Val < root.Val:
			root = root.Left
		case p.Val > root.Val && q.Val > root.Val:
			root = root.Right
		default:
			return root
		}
	}
	return nil
}

// LeetCode 220, Contains Duplicate III: buckets over a window, in place of a sorted set.
func containsNearbyAlmostDuplicate(nums []int, indexDiff int, valueDiff int) bool {
	width := valueDiff + 1 // two values in one bucket differ by at most valueDiff
	bucket := func(x int) int {
		if x < 0 {
			return (x+1)/width - 1 // round down: / alone rounds towards zero
		}
		return x / width
	}
	window := map[int]int{} // bucket -> its only value
	for i, x := range nums {
		b := bucket(x)
		if _, ok := window[b]; ok {
			return true
		}
		if y, ok := window[b-1]; ok && x-y <= valueDiff {
			return true
		}
		if y, ok := window[b+1]; ok && y-x <= valueDiff {
			return true
		}
		window[b] = x
		if i >= indexDiff {
			delete(window, bucket(nums[i-indexDiff])) // keep the last indexDiff values
		}
	}
	return false
}
