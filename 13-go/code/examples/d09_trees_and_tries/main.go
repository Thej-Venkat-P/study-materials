// Trees and tries: a runnable tour of the lesson.
//
//	go run ./examples/d09...
//	go test -bench . -benchmem ./examples/d09...
package main

import (
	"cmp"
	"fmt"
	"iter"
	"math"
	"math/rand/v2"
	"slices"
	"unsafe"
)

func main() {
	nodesAndNotation()
	recursion()
	ownStack()
	deepTrees()
	levels()
	searchTree()
	validation()
	commonAncestor()
	iterator()
	tries()
}

// TreeNode is LeetCode's node of a binary tree.
type TreeNode struct {
	Val         int
	Left, Right *TreeNode
}

// newTree builds a tree from LeetCode's notation: level by level, nil for a missing child.
func newTree(values ...any) *TreeNode {
	if len(values) == 0 || values[0] == nil {
		return nil
	}
	root := &TreeNode{Val: values[0].(int)}
	waiting := []*TreeNode{root} // nodes that still need their children
	for i := 1; i < len(values); i += 2 {
		n := waiting[0]
		waiting = waiting[1:]
		if values[i] != nil {
			n.Left = &TreeNode{Val: values[i].(int)}
			waiting = append(waiting, n.Left)
		}
		if i+1 < len(values) && values[i+1] != nil {
			n.Right = &TreeNode{Val: values[i+1].(int)}
			waiting = append(waiting, n.Right)
		}
	}
	return root
}

func nodesAndNotation() {
	fmt.Println("== 1. a node, and LeetCode's notation ==")
	root := newTree(3, 9, 20, nil, nil, 15, 7)
	fmt.Println(root.Val, root.Left.Val, root.Right.Val, root.Left.Left == nil, root.Right.Left.Val)
}

func depth(n *TreeNode) int {
	if n == nil {
		return 0
	}
	return 1 + max(depth(n.Left), depth(n.Right))
}

func inorderValues(root *TreeNode) []int {
	var out []int
	var walk func(n *TreeNode)
	walk = func(n *TreeNode) {
		if n == nil {
			return
		}
		walk(n.Left)
		out = append(out, n.Val) // before the left walk: preorder; after the right walk: postorder
		walk(n.Right)
	}
	walk(root)
	return out
}

func recursion() {
	fmt.Println("\n== 2. recursion ==")
	root := newTree(4, 2, 6, 1, 3, 5, 7)
	fmt.Println("depth:", depth(root), "inorder:", inorderValues(root))
}

func preorderStack(root *TreeNode) []int {
	var out []int
	stack := []*TreeNode{root}
	for len(stack) > 0 {
		n := stack[len(stack)-1]
		stack = stack[:len(stack)-1]
		if n == nil {
			continue
		}
		out = append(out, n.Val)
		stack = append(stack, n.Right, n.Left) // left is on top, so it comes first
	}
	return out
}

func inorderStack(root *TreeNode) []int {
	var out []int
	var stack []*TreeNode // nodes whose left side is being visited
	for n := root; n != nil || len(stack) > 0; {
		for ; n != nil; n = n.Left {
			stack = append(stack, n)
		}
		n = stack[len(stack)-1]
		stack = stack[:len(stack)-1]
		out = append(out, n.Val)
		n = n.Right
	}
	return out
}

func ownStack() {
	fmt.Println("\n== 3. your own stack ==")
	root := newTree(4, 2, 6, 1, 3, 5, 7)
	fmt.Println("preorder:", preorderStack(root))
	fmt.Println("inorder: ", inorderStack(root))
}

func deepTrees() {
	fmt.Println("\n== 4. a very deep tree ==")
	var root *TreeNode
	for i := range 1_000_000 {
		root = &TreeNode{Val: i, Right: root} // a chain: the worst shape
	}
	fmt.Println("depth:", depth(root))
}

func levelOrder(root *TreeNode) [][]int {
	var out [][]int
	level := []*TreeNode{root}
	for len(level) > 0 {
		var values []int
		var next []*TreeNode
		for _, n := range level {
			if n != nil {
				values = append(values, n.Val)
				next = append(next, n.Left, n.Right)
			}
		}
		if len(values) > 0 {
			out = append(out, values)
		}
		level = next
	}
	return out
}

func levels() {
	fmt.Println("\n== 5. level by level ==")
	fmt.Println(levelOrder(newTree(3, 9, 20, nil, nil, 15, 7)))
}

func search(root *TreeNode, val int) *TreeNode {
	for root != nil && root.Val != val {
		if val < root.Val {
			root = root.Left
		} else {
			root = root.Right
		}
	}
	return root
}

func insert(root *TreeNode, val int) *TreeNode {
	if root == nil {
		return &TreeNode{Val: val}
	}
	if val < root.Val {
		root.Left = insert(root.Left, val)
	} else if val > root.Val {
		root.Right = insert(root.Right, val)
	}
	return root
}

func remove(root *TreeNode, val int) *TreeNode {
	switch {
	case root == nil:
		return nil
	case val < root.Val:
		root.Left = remove(root.Left, val)
	case val > root.Val:
		root.Right = remove(root.Right, val)
	case root.Left == nil:
		return root.Right
	case root.Right == nil:
		return root.Left
	default: // two children: the next larger value takes this place
		next := root.Right
		for next.Left != nil {
			next = next.Left
		}
		root.Val = next.Val
		root.Right = remove(root.Right, next.Val)
	}
	return root
}

func searchTree() {
	fmt.Println("\n== 6. a search tree ==")
	var root *TreeNode
	for _, v := range []int{50, 30, 70, 20, 40, 60, 80} {
		root = insert(root, v)
	}
	fmt.Println(levelOrder(root), search(root, 60) != nil, search(root, 65) != nil)
	root = remove(root, 50)
	fmt.Println(levelOrder(root), inorderValues(root))

	var sorted, mixed *TreeNode
	for v := range 1000 {
		sorted = insert(sorted, v)
	}
	for _, v := range rand.New(rand.NewPCG(1, 2)).Perm(1000) { // 0 to 999 in random order
		mixed = insert(mixed, v)
	}
	fmt.Println("depth with 1000 values: sorted order", depth(sorted), "random order", depth(mixed))
}

func isValidBST(root *TreeNode) bool {
	return between(root, math.MinInt, math.MaxInt)
}

func between(n *TreeNode, low, high int) bool {
	if n == nil {
		return true
	}
	return low < n.Val && n.Val < high && between(n.Left, low, n.Val) && between(n.Right, n.Val, high)
}

func validation() {
	fmt.Println("\n== 7. is it a search tree? ==")
	fmt.Println(isValidBST(newTree(5, 3, 8, 2, 4)), isValidBST(newTree(5, 3, 8, 2, 6)))
}

func lowestCommonAncestor(root, p, q *TreeNode) *TreeNode {
	if root == nil || root == p || root == q {
		return root
	}
	left := lowestCommonAncestor(root.Left, p, q)
	right := lowestCommonAncestor(root.Right, p, q)
	if left != nil && right != nil {
		return root // one on each side: here the two ways meet
	}
	return cmp.Or(left, right) // the one that isn't nil
}

func commonAncestor() {
	fmt.Println("\n== 8. lowest common ancestor ==")
	root := newTree(3, 5, 1, 6, 2, 0, 8)
	six, two, eight := root.Left.Left, root.Left.Right, root.Right.Right
	fmt.Println(lowestCommonAncestor(root, six, two).Val, lowestCommonAncestor(root, six, eight).Val,
		lowestCommonAncestor(root, root.Left, two).Val)
}

// inorder gives the values of a search tree in sorted order, one at a time.
func inorder(root *TreeNode) iter.Seq[int] {
	return func(yield func(int) bool) {
		push(root, yield)
	}
}

// push hands all values under n to yield. It returns false if the loop wants no more.
func push(n *TreeNode, yield func(int) bool) bool {
	return n == nil || push(n.Left, yield) && yield(n.Val) && push(n.Right, yield)
}

func iterator() {
	fmt.Println("\n== 9. a tree in a for loop ==")
	root := newTree(50, 30, 70, 20, 40, 60, 80)
	for v := range inorder(root) {
		if v > 55 {
			break
		}
		fmt.Print(v, " ")
	}
	fmt.Println()
	fmt.Println(slices.Collect(inorder(root)))
}

// Trie stores words of the letters a to z.
type Trie struct {
	children [26]*Trie
	word     bool // a word ends here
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

// find returns the node at the end of prefix, or nil.
func (t *Trie) find(prefix string) *Trie {
	for i := 0; i < len(prefix) && t != nil; i++ {
		t = t.children[prefix[i]-'a']
	}
	return t
}

// Words returns all words that start with prefix, in alphabetical order.
func (t *Trie) Words(prefix string) []string {
	var out []string
	var walk func(n *Trie, path []byte)
	walk = func(n *Trie, path []byte) {
		if n == nil {
			return
		}
		if n.word {
			out = append(out, string(path))
		}
		for i, child := range n.children {
			walk(child, append(path, 'a'+byte(i)))
		}
	}
	walk(t.find(prefix), []byte(prefix))
	return out
}

// MapTrie stores words of any characters.
type MapTrie struct {
	children map[rune]*MapTrie
	word     bool
}

// Insert adds a word.
func (t *MapTrie) Insert(word string) {
	for _, r := range word {
		if t.children[r] == nil {
			if t.children == nil {
				t.children = map[rune]*MapTrie{}
			}
			t.children[r] = &MapTrie{}
		}
		t = t.children[r]
	}
	t.word = true
}

func tries() {
	fmt.Println("\n== 10. tries ==")
	t := &Trie{}
	for _, w := range []string{"car", "card", "care", "cat", "dog"} {
		t.Insert(w)
	}
	fmt.Println(t.find("car").word, t.find("ca").word, t.find("cow") == nil)
	fmt.Println(t.Words("car"), t.Words("x"))

	m := &MapTrie{}
	m.Insert("tür")
	fmt.Println(m.children['t'].children['ü'].children['r'].word)
	fmt.Println("one node:", unsafe.Sizeof(Trie{}), "bytes with an array,", unsafe.Sizeof(MapTrie{}), "bytes plus the map")
}
