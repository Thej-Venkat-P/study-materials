// Package d08 holds the exercises for "Linked lists and LRU cache".
// Replace the lines marked TODO with your solution, then run
//
//	go test ./exercises/d08...
//
// All functions have the signatures of LeetCode. Don't paste ListNode there, LeetCode has its own.
package d08

// ListNode is a node of a singly linked list.
type ListNode struct {
	Val  int
	Next *ListNode
}

// removeElements removes all nodes with the value val and returns the new head. (LeetCode 203)
// This code has two bugs.
func removeElements(head *ListNode, val int) *ListNode { // TODO: exercise 1, repair it
	for n := head; n != nil && n.Next != nil; n = n.Next {
		if n.Next.Val == val {
			n.Next = n.Next.Next
		}
	}
	return head
}

// isPalindrome says whether the values read the same from both ends. (LeetCode 234)
func isPalindrome(head *ListNode) bool {
	return false // TODO: exercise 2
}

// removeNthFromEnd removes the n-th node from the end and returns the new head.
// n is between 1 and the length of the list. (LeetCode 19)
func removeNthFromEnd(head *ListNode, n int) *ListNode {
	return nil // TODO: exercise 3
}

// reorderList changes first, second, ..., last into first, last, second, last but one, ...
// It moves the nodes and creates no new ones. (LeetCode 143)
func reorderList(head *ListNode) {
	// TODO: exercise 4
}

// LRUCache is a cache that drops the entry that wasn't used for the longest time. (LeetCode 146)
type LRUCache struct {
	// TODO: exercise 5, add the fields that you need
}

// Constructor returns an empty cache for capacity entries.
func Constructor(capacity int) LRUCache {
	return LRUCache{} // TODO: exercise 5
}

// Get returns the value of key, or -1. The entry counts as used.
func (c *LRUCache) Get(key int) int {
	return 0 // TODO: exercise 5
}

// Put stores a value. The entry counts as used.
func (c *LRUCache) Put(key int, value int) {
	// TODO: exercise 5
}

// reverseKGroup turns every group of k nodes around. A shorter rest at the end stays
// as it is. (LeetCode 25)
func reverseKGroup(head *ListNode, k int) *ListNode {
	return nil // TODO: exercise 6
}
