// Package d09 holds the reference solutions for "Trees and tries".
package d09

import (
	"iter"
	"math"
	"slices"
)

// TreeNode is a node of a binary tree.
type TreeNode struct {
	Val         int
	Left, Right *TreeNode
}

// diameterOfBinaryTree returns the length of the longest way between two nodes,
// counted in edges. (LeetCode 543)
func diameterOfBinaryTree(root *TreeNode) int {
	best := 0
	var depth func(n *TreeNode) int
	depth = func(n *TreeNode) int {
		if n == nil {
			return 0
		}
		left, right := depth(n.Left), depth(n.Right)
		best = max(best, left+right) // the longest way that turns around in n
		return 1 + max(left, right)
	}
	depth(root)
	return best
}

// isValidBST says whether root is a search tree without equal values. (LeetCode 98)
func isValidBST(root *TreeNode) bool {
	last := math.MinInt // the value before this one, in sorted order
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

// kthSmallest returns the k-th smallest value of a search tree; k starts at 1. (LeetCode 230)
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

// leaves gives the values of the leaves from left to right.
func leaves(root *TreeNode) iter.Seq[int] {
	return func(yield func(int) bool) {
		pushLeaves(root, yield)
	}
}

// pushLeaves returns false if the loop wants no more values.
func pushLeaves(n *TreeNode, yield func(int) bool) bool {
	if n == nil {
		return true
	}
	if n.Left == nil && n.Right == nil {
		return yield(n.Val)
	}
	return pushLeaves(n.Left, yield) && pushLeaves(n.Right, yield)
}

// leafSimilar says whether two trees have the same leaves in the same order. (LeetCode 872)
func leafSimilar(root1 *TreeNode, root2 *TreeNode) bool {
	return slices.Equal(slices.Collect(leaves(root1)), slices.Collect(leaves(root2)))
}

// Trie stores words of the letters a to z. (LeetCode 208)
type Trie struct {
	children [26]*Trie
	word     bool // a word ends here
}

// Constructor returns an empty trie.
func Constructor() Trie {
	return Trie{}
}

// Insert adds a word.
func (t *Trie) Insert(word string) {
	for i := range len(word) {
		c := word[i] - 'a'
		if t.children[c] == nil {
			t.children[c] = &Trie{}
		}
		t = t.children[c]
	}
	t.word = true
}

func (t *Trie) find(prefix string) *Trie {
	for i := 0; i < len(prefix) && t != nil; i++ {
		t = t.children[prefix[i]-'a']
	}
	return t
}

// Search says whether the word was inserted.
func (t *Trie) Search(word string) bool {
	n := t.find(word)
	return n != nil && n.word
}

// StartsWith says whether an inserted word starts with prefix.
func (t *Trie) StartsWith(prefix string) bool {
	return t.find(prefix) != nil
}

// findWords returns all words that can be read on the board. A word goes from a cell to a
// neighbour (up, down, left, right) and uses no cell twice. Any order. (LeetCode 212)
func findWords(board [][]byte, words []string) []string {
	root := &Trie{}
	for _, w := range words {
		root.Insert(w)
	}
	var out []string
	var walk func(row, col int, n *Trie, path []byte)
	walk = func(row, col int, n *Trie, path []byte) {
		if row < 0 || row == len(board) || col < 0 || col == len(board[0]) || board[row][col] == '#' {
			return
		}
		letter := board[row][col]
		if n = n.children[letter-'a']; n == nil {
			return // no word goes on like this
		}
		path = append(path, letter)
		if n.word {
			out = append(out, string(path))
			n.word = false // report every word once
		}
		board[row][col] = '#' // this cell is in use
		walk(row-1, col, n, path)
		walk(row+1, col, n, path)
		walk(row, col-1, n, path)
		walk(row, col+1, n, path)
		board[row][col] = letter
	}
	for row := range board {
		for col := range board[row] {
			walk(row, col, root, nil)
		}
	}
	return out
}
