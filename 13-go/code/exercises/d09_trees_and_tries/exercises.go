// Package d09 holds the exercises for "Trees and tries".
// Replace the lines marked TODO with your solution, then run
//
//	go test ./exercises/d09...
//
// Except for leaves, all functions have the signatures of LeetCode.
// Don't paste TreeNode there, LeetCode has its own.
package d09

import "iter"

// TreeNode is a node of a binary tree.
type TreeNode struct {
	Val         int
	Left, Right *TreeNode
}

// diameterOfBinaryTree returns the length of the longest way between two nodes,
// counted in edges. (LeetCode 543)
func diameterOfBinaryTree(root *TreeNode) int {
	return 0 // TODO: exercise 1
}

// isValidBST says whether root is a search tree without equal values. (LeetCode 98)
// This code has a bug.
func isValidBST(root *TreeNode) bool { // TODO: exercise 2, find a tree that it gets wrong, then repair it
	if root == nil {
		return true
	}
	if root.Left != nil && root.Left.Val >= root.Val {
		return false
	}
	if root.Right != nil && root.Right.Val <= root.Val {
		return false
	}
	return isValidBST(root.Left) && isValidBST(root.Right)
}

// kthSmallest returns the k-th smallest value of a search tree; k starts at 1. (LeetCode 230)
func kthSmallest(root *TreeNode, k int) int {
	return 0 // TODO: exercise 3
}

// leaves gives the values of the leaves from left to right.
func leaves(root *TreeNode) iter.Seq[int] {
	return func(yield func(int) bool) {
		// TODO: exercise 4
	}
}

// leafSimilar says whether two trees have the same leaves in the same order. (LeetCode 872)
func leafSimilar(root1 *TreeNode, root2 *TreeNode) bool {
	return false // TODO: exercise 4, use leaves
}

// Trie stores words of the letters a to z. (LeetCode 208)
type Trie struct {
	// TODO: exercise 5, add the fields that you need
}

// Constructor returns an empty trie.
func Constructor() Trie {
	return Trie{}
}

// Insert adds a word.
func (t *Trie) Insert(word string) {
	// TODO: exercise 5
}

// Search says whether the word was inserted.
func (t *Trie) Search(word string) bool {
	return false // TODO: exercise 5
}

// StartsWith says whether an inserted word starts with prefix.
func (t *Trie) StartsWith(prefix string) bool {
	return false // TODO: exercise 5
}

// findWords returns all words that can be read on the board. A word goes from a cell to a
// neighbour (up, down, left, right) and uses no cell twice. Any order. (LeetCode 212)
func findWords(board [][]byte, words []string) []string {
	return nil // TODO: exercise 6
}
