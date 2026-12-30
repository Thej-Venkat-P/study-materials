// Package d08 holds the reference solutions for "Linked lists and LRU cache".
package d08

import "container/list"

// ListNode is a node of a singly linked list.
type ListNode struct {
	Val  int
	Next *ListNode
}

// removeElements removes all nodes with the value val and returns the new head. (LeetCode 203)
func removeElements(head *ListNode, val int) *ListNode {
	dummy := &ListNode{Next: head}
	for n := dummy; n.Next != nil; {
		if n.Next.Val == val {
			n.Next = n.Next.Next // stay here: the new neighbour may have to go too
		} else {
			n = n.Next
		}
	}
	return dummy.Next
}

func reverse(head *ListNode) *ListNode {
	var prev *ListNode
	for cur := head; cur != nil; {
		cur.Next, prev, cur = prev, cur, cur.Next
	}
	return prev
}

// isPalindrome says whether the values read the same from both ends. (LeetCode 234)
func isPalindrome(head *ListNode) bool {
	slow, fast := head, head
	for fast != nil && fast.Next != nil {
		slow, fast = slow.Next, fast.Next.Next
	}
	for back := reverse(slow); back != nil; back, head = back.Next, head.Next {
		if back.Val != head.Val {
			return false
		}
	}
	return true
}

// removeNthFromEnd removes the n-th node from the end and returns the new head.
// n is between 1 and the length of the list. (LeetCode 19)
func removeNthFromEnd(head *ListNode, n int) *ListNode {
	dummy := &ListNode{Next: head}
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

// reorderList changes first, second, ..., last into first, last, second, last but one, ...
// It moves the nodes and creates no new ones. (LeetCode 143)
func reorderList(head *ListNode) {
	if head == nil {
		return
	}
	slow, fast := head, head
	for fast.Next != nil && fast.Next.Next != nil {
		slow, fast = slow.Next, fast.Next.Next
	}
	back := reverse(slow.Next)
	slow.Next = nil // cut the list in two
	for front := head; back != nil; {
		front.Next, back.Next, front, back = back, front.Next, front.Next, back.Next
	}
}

type entry struct{ key, value int }

// LRUCache is a cache that drops the entry that wasn't used for the longest time. (LeetCode 146)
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
	return e.Value.(entry).value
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
		delete(c.places, oldest.key)
	}
	c.places[key] = c.order.PushFront(entry{key, value})
}

// reverseKGroup turns every group of k nodes around. A shorter rest at the end stays
// as it is. (LeetCode 25)
func reverseKGroup(head *ListNode, k int) *ListNode {
	dummy := &ListNode{Next: head}
	for before := dummy; ; {
		last := before
		for range k {
			if last = last.Next; last == nil {
				return dummy.Next // fewer than k nodes are left
			}
		}
		first, after := before.Next, last.Next
		prev := after // the first node of the group will point behind the group
		for cur := first; cur != after; {
			cur.Next, prev, cur = prev, cur, cur.Next
		}
		before.Next = last
		before = first
	}
}
