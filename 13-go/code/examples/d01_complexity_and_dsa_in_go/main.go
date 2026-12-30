// Complexity and DSA in Go: a runnable tour of the lesson.
//
//	go run ./examples/d01...
//	go test -bench . ./examples/d01...   (the timings of section 2)
package main

import (
	"cmp"
	"fmt"
	"math"
	"slices"
)

func main() {
	countingSteps()
	judgeShape()
	listsAndTrees()
	bigNumbers()
	negativeNumbers()
	smallHelpers()
	deepRecursion()
}

func countingSteps() {
	fmt.Println("== 1. counting steps ==")
	for _, n := range []int{1_000, 1_000_000} {
		s := make([]int, n)
		for i := range s {
			s[i] = 2 * i
		}
		target := s[n-1]

		linear := 0
		for _, v := range s {
			linear++
			if v == target {
				break
			}
		}
		binary := 0
		_, _ = slices.BinarySearchFunc(s, target, func(v, t int) int {
			binary++
			return cmp.Compare(v, t)
		})
		fmt.Printf("n = %7d: scan %7d steps, binary search %2d steps\n", n, linear, binary)
	}
}

// LeetCode 1, Two Sum.
func twoSum(nums []int, target int) []int {
	seen := map[int]int{} // value -> index
	for i, n := range nums {
		if j, ok := seen[target-n]; ok {
			return []int{j, i}
		}
		seen[n] = i
	}
	return nil
}

func judgeShape() {
	fmt.Println("\n== 3. a solution in LeetCode's shape ==")
	fmt.Println(twoSum([]int{2, 7, 11, 15}, 9))
	fmt.Println(twoSum([]int{3, 3}, 6))
	fmt.Println(twoSum([]int{3}, 6))
}

type ListNode struct {
	Val  int
	Next *ListNode
}

type TreeNode struct {
	Val   int
	Left  *TreeNode
	Right *TreeNode
}

// list builds a linked list: list(1, 2, 3).
func list(values ...int) *ListNode {
	head := &ListNode{} // a helper node in front of the first one
	last := head
	for _, v := range values {
		last.Next = &ListNode{Val: v}
		last = last.Next
	}
	return head.Next
}

// values turns a list back into a slice, which is easy to compare and to print.
func values(head *ListNode) []int {
	var out []int
	for n := head; n != nil; n = n.Next {
		out = append(out, n.Val)
	}
	return out
}

// tree builds a tree from LeetCode's notation: tree(3, 9, 20, nil, nil, 15, 7).
func tree(values ...any) *TreeNode {
	var waiting []*TreeNode // nodes that still need their children
	next := func() *TreeNode {
		if len(values) == 0 {
			return nil
		}
		v := values[0]
		values = values[1:]
		if v == nil {
			return nil
		}
		node := &TreeNode{Val: v.(int)}
		waiting = append(waiting, node)
		return node
	}
	root := next()
	for len(waiting) > 0 {
		node := waiting[0]
		waiting = waiting[1:]
		node.Left = next()
		node.Right = next()
	}
	return root
}

func inorder(t *TreeNode) []int {
	if t == nil {
		return nil
	}
	return append(append(inorder(t.Left), t.Val), inorder(t.Right)...)
}

func listsAndTrees() {
	fmt.Println("\n== 4. lists and trees for local tests ==")
	head := list(1, 2, 3)
	fmt.Println(head.Val, head.Next.Val, values(head), values(list()))
	root := tree(3, 9, 20, nil, nil, 15, 7)
	fmt.Println(root.Val, root.Left.Val, root.Right.Left.Val, inorder(root))
}

func bigNumbers() {
	fmt.Println("\n== 5. int has 64 bits ==")
	big := math.MaxInt32
	fmt.Println(big+1, 100_000*100_000)
	small := int32(math.MaxInt32)
	small++
	fmt.Println(small)

	best := math.MaxInt // "infinity" for a minimum
	fmt.Println(best+1 < 0)

	const mod = 1_000_000_007
	x := mod - 1
	fmt.Println(x*x%mod, x*x > 0)
	fmt.Println(x*x*x > 0) // three factors are too many
}

func negativeNumbers() {
	fmt.Println("\n== 6. division and remainder ==")
	fmt.Println(-7/2, -7%2, 7/-2, 7%-2)
	const n = 5
	i := -1
	fmt.Println(i%n, (i%n+n)%n)
	lo, hi := 2, 5
	fmt.Println(lo+(hi-lo)/2, (7+2-1)/2) // the middle, and 7/2 rounded up
}

func abs(x int) int {
	if x < 0 {
		return -x
	}
	return x
}

func smallHelpers() {
	fmt.Println("\n== 7. small helpers ==")
	a, b := 3, -8
	fmt.Println(min(a, b), max(a, b, 5), abs(b))
	s := []int{4, 1, 9}
	fmt.Println(slices.Min(s), slices.Max(s))
	fmt.Println(math.Sqrt(2), int(math.Pow(3, 4)))
}

func depth(n int) int {
	if n == 0 {
		return 0
	}
	return 1 + depth(n-1)
}

func deepRecursion() {
	fmt.Println("\n== 8. deep recursion ==")
	fmt.Println(depth(1_000_000))
}
