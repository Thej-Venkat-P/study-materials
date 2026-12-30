// Package dsa11 holds the Go templates of the DSA lesson "Trees and traversals".
//
// Lesson: 08-dsa/11_trees_and_traversals.ipynb, section "In Go". Run: go test ./solutions/dsa_11...
package dsa11

// TreeNode is LeetCode's node of a binary tree.
type TreeNode struct {
	Val         int
	Left, Right *TreeNode
}

// LeetCode 104, Maximum Depth of Binary Tree: one more than the deeper child.
func maxDepth(root *TreeNode) int {
	if root == nil {
		return 0
	}
	return 1 + max(maxDepth(root.Left), maxDepth(root.Right))
}

// LeetCode 226, Invert Binary Tree: swap the children of every node.
func invertTree(root *TreeNode) *TreeNode {
	if root != nil {
		root.Left, root.Right = invertTree(root.Right), invertTree(root.Left)
	}
	return root
}

// LeetCode 102, Binary Tree Level Order Traversal: one slice per level.
func levelOrder(root *TreeNode) [][]int {
	if root == nil {
		return nil
	}
	var out [][]int
	for level := []*TreeNode{root}; len(level) > 0; {
		var values []int
		var next []*TreeNode
		for _, n := range level {
			values = append(values, n.Val)
			if n.Left != nil {
				next = append(next, n.Left)
			}
			if n.Right != nil {
				next = append(next, n.Right)
			}
		}
		out = append(out, values)
		level = next
	}
	return out
}

// LeetCode 543, Diameter of Binary Tree: the longest way, in edges, turns at some node.
func diameterOfBinaryTree(root *TreeNode) int {
	best := 0
	var depth func(n *TreeNode) int
	depth = func(n *TreeNode) int {
		if n == nil {
			return 0
		}
		left, right := depth(n.Left), depth(n.Right)
		best = max(best, left+right) // the longest way that turns around in n
		return 1 + max(left, right)  // the parent can go on down one side only
	}
	depth(root)
	return best
}

// LeetCode 236, Lowest Common Ancestor of a Binary Tree: where p and q come from two sides.
func lowestCommonAncestor(root, p, q *TreeNode) *TreeNode {
	if root == nil || root == p || root == q { // the same node, not just the same value
		return root
	}
	left := lowestCommonAncestor(root.Left, p, q)
	right := lowestCommonAncestor(root.Right, p, q)
	switch {
	case left != nil && right != nil:
		return root
	case left != nil:
		return left
	default:
		return right
	}
}
