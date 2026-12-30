// Linked lists and an LRU cache: a runnable tour of the lesson.
//
//	go run ./examples/d08...
//	go test -bench . -benchmem ./examples/d08...
package main

import (
	"container/list"
	"fmt"
)

func main() {
	nodes()
	walking()
	dummyHead()
	reversing()
	fastAndSlow()
	containerList()
	lruCache()
}

// ListNode is LeetCode's node of a singly linked list.
type ListNode struct {
	Val  int
	Next *ListNode
}

// fromSlice builds a list from the values.
func fromSlice(values ...int) *ListNode {
	var head *ListNode
	for i := len(values) - 1; i >= 0; i-- {
		head = &ListNode{values[i], head} // from the back: every new node is the new head
	}
	return head
}

// toSlice reads the values of a list.
func toSlice(head *ListNode) []int {
	var out []int
	for n := head; n != nil; n = n.Next {
		out = append(out, n.Val)
	}
	return out
}

func nodes() {
	fmt.Println("== 1. a node ==")
	third := &ListNode{Val: 30}
	second := &ListNode{20, third}
	head := &ListNode{10, second}
	fmt.Println(head.Val, head.Next.Val, head.Next.Next.Val, head.Next.Next.Next == nil)
	fmt.Println(toSlice(fromSlice(10, 20, 30)), len(toSlice(nil)))
}

func insertAfter(n *ListNode, val int) {
	n.Next = &ListNode{val, n.Next}
}

func deleteAfter(n *ListNode) {
	if n.Next != nil {
		n.Next = n.Next.Next
	}
}

func walking() {
	fmt.Println("\n== 2. walking and changing ==")
	head := fromSlice(1, 2, 4)
	n := head
	for n.Val != 2 {
		n = n.Next
	}
	insertAfter(n, 3)
	fmt.Println(toSlice(head))
	deleteAfter(head)
	fmt.Println(toSlice(head))

	defer func() { fmt.Println("panic:", recover()) }()
	var none *ListNode
	fmt.Println(none.Val)
}

// mergeTwoLists merges two sorted lists. (LeetCode 21)
func mergeTwoLists(a, b *ListNode) *ListNode {
	var dummy ListNode // stands in front of the first real node
	tail := &dummy
	for a != nil && b != nil {
		if b.Val < a.Val {
			a, b = b, a // now a has the smaller first value
		}
		tail.Next = a
		tail, a = a, a.Next
	}
	tail.Next = a
	if a == nil {
		tail.Next = b
	}
	return dummy.Next
}

func dummyHead() {
	fmt.Println("\n== 3. the dummy head ==")
	fmt.Println(toSlice(mergeTwoLists(fromSlice(1, 4, 6), fromSlice(1, 2, 7, 9))))
	fmt.Println(toSlice(mergeTwoLists(nil, fromSlice(5))))
}

// reverseList turns the list around and returns the new head. (LeetCode 206)
func reverseList(head *ListNode) *ListNode {
	var prev *ListNode
	for cur := head; cur != nil; {
		cur.Next, prev, cur = prev, cur, cur.Next
	}
	return prev
}

func reversing() {
	fmt.Println("\n== 4. reversing ==")
	head := fromSlice(1, 2, 3, 4)
	reversed := reverseList(head)
	fmt.Println(toSlice(reversed), "old head:", toSlice(head))
}

// middle returns the middle node, or the second of two middle nodes. (LeetCode 876)
func middle(head *ListNode) *ListNode {
	slow, fast := head, head
	for fast != nil && fast.Next != nil {
		slow, fast = slow.Next, fast.Next.Next
	}
	return slow
}

// cycleStart returns the node where a cycle begins, or nil. (LeetCode 142)
func cycleStart(head *ListNode) *ListNode {
	slow, fast := head, head
	for fast != nil && fast.Next != nil {
		slow, fast = slow.Next, fast.Next.Next
		if slow == fast { // same node, not only the same value
			for slow = head; slow != fast; {
				slow, fast = slow.Next, fast.Next
			}
			return slow
		}
	}
	return nil
}

func fastAndSlow() {
	fmt.Println("\n== 5. fast and slow ==")
	fmt.Println(middle(fromSlice(1, 2, 3, 4, 5)).Val, middle(fromSlice(1, 2, 3, 4, 5, 6)).Val)

	head := fromSlice(1, 2, 3, 4, 5)
	fmt.Println(cycleStart(head) == nil)
	head.Next.Next.Next.Next.Next = head.Next.Next // 5 points back to 3
	fmt.Println(cycleStart(head).Val)
}

func containerList() {
	fmt.Println("\n== 6. container/list ==")
	l := list.New()
	tea := l.PushBack("tea")
	l.PushBack("milk")
	l.PushFront("bread")
	l.MoveToFront(tea) // O(1), because tea knows its neighbours
	for e := l.Front(); e != nil; e = e.Next() {
		fmt.Print(e.Value, " ")
	}
	length := len(l.Front().Value.(string)) // Value is an any
	l.Remove(tea)
	fmt.Println("-> tea has", length, "letters;", l.Len(), "items left")
}

func lruCache() {
	fmt.Println("\n== 7. LRU cache ==")
	c := NewLRU[string, int](2)
	c.Put("a", 1)
	c.Put("b", 2)
	c.Get("a")    // a is now the newest
	c.Put("c", 3) // no room: b was not used for the longest time
	for _, key := range []string{"a", "b", "c"} {
		value, ok := c.Get(key)
		fmt.Println(key, value, ok)
	}
}
