// Package dsa08 holds the Go templates of the DSA lesson "Linked lists".
//
// Lesson: 08-dsa/08_linked_lists.ipynb, section "In Go". Run: go test ./solutions/dsa_08...
package dsa08

import "container/list"

// ListNode is LeetCode's node of a singly linked list.
type ListNode struct {
	Val  int
	Next *ListNode
}

// LeetCode 206, Reverse Linked List: turn one arrow around per step.
func reverseList(head *ListNode) *ListNode {
	var prev *ListNode
	for curr := head; curr != nil; {
		// the right side is read first, so no temporary variable is needed
		curr.Next, prev, curr = prev, curr, curr.Next
	}
	return prev
}

// LeetCode 876, Middle of the Linked List: slow makes one step, fast makes two.
func middleNode(head *ListNode) *ListNode {
	slow, fast := head, head
	for fast != nil && fast.Next != nil {
		slow, fast = slow.Next, fast.Next.Next
	}
	return slow // the second middle for an even length
}

// LeetCode 21, Merge Two Sorted Lists: hang the smaller node on the tail.
func mergeTwoLists(list1 *ListNode, list2 *ListNode) *ListNode {
	var dummy ListNode // the result starts at dummy.Next
	tail := &dummy
	for list1 != nil && list2 != nil {
		if list1.Val <= list2.Val {
			tail.Next, list1 = list1, list1.Next
		} else {
			tail.Next, list2 = list2, list2.Next
		}
		tail = tail.Next
	}
	if list1 != nil {
		tail.Next = list1
	} else {
		tail.Next = list2
	}
	return dummy.Next
}

// LeetCode 19, Remove Nth Node From End of List: two pointers that are n apart.
func removeNthFromEnd(head *ListNode, n int) *ListNode {
	dummy := &ListNode{Next: head} // so that removing the head is no special case
	front, back := dummy, dummy
	for range n {
		front = front.Next
	}
	for front.Next != nil {
		front, back = front.Next, back.Next
	}
	back.Next = back.Next.Next
	return dummy.Next
}

// LeetCode 287, Find the Duplicate Number: Floyd's cycle detection on i -> nums[i].
func findDuplicate(nums []int) int {
	slow, fast := nums[0], nums[0]
	for {
		slow, fast = nums[slow], nums[nums[fast]]
		if slow == fast {
			break
		}
	}
	for p := nums[0]; ; p, slow = nums[p], nums[slow] {
		if p == slow {
			return p // the entry of the cycle
		}
	}
}

type entry struct{ key, value int }

// LRUCache is LeetCode 146, LRU Cache: a map into a doubly linked list.
type LRUCache struct {
	capacity int
	order    *list.List // of entry, the newest in front
	places   map[int]*list.Element
}

// Constructor returns an empty cache for capacity entries.
func Constructor(capacity int) LRUCache {
	return LRUCache{capacity, list.New(), map[int]*list.Element{}}
}

// Get returns the value of key, or -1. The entry counts as used.
func (c *LRUCache) Get(key int) int {
	e, ok := c.places[key]
	if !ok {
		return -1
	}
	c.order.MoveToFront(e)
	return e.Value.(entry).value // Value has the type any
}

// Put stores a value. The entry counts as used.
func (c *LRUCache) Put(key int, value int) {
	if e, ok := c.places[key]; ok {
		e.Value = entry{key, value}
		c.order.MoveToFront(e)
		return
	}
	if c.order.Len() == c.capacity {
		oldest := c.order.Remove(c.order.Back()).(entry)
		delete(c.places, oldest.key) // this is why an entry knows its key
	}
	c.places[key] = c.order.PushFront(entry{key, value})
}
