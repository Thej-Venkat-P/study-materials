package main

// LRU is a cache with a fixed number of entries. If it is full, it forgets
// the entry that hasn't been used for the longest time.
type LRU[K comparable, V any] struct {
	max   int
	nodes map[K]*node[K, V]
	root  *node[K, V] // no entry: root.next is the newest one, root.prev the oldest
}

type node[K comparable, V any] struct {
	key        K
	value      V
	prev, next *node[K, V]
}

// NewLRU returns an empty cache for max entries.
func NewLRU[K comparable, V any](max int) *LRU[K, V] {
	root := &node[K, V]{}
	root.prev, root.next = root, root // a ring with nobody in it
	return &LRU[K, V]{max: max, nodes: make(map[K]*node[K, V], max), root: root}
}

// Get returns the value of key and marks the entry as used: O(1).
func (c *LRU[K, V]) Get(key K) (V, bool) {
	n, ok := c.nodes[key]
	if !ok {
		var zero V
		return zero, false
	}
	c.unlink(n)
	c.linkFirst(n)
	return n.value, true
}

// Put stores a value and drops the oldest entry if there is no room: O(1).
func (c *LRU[K, V]) Put(key K, value V) {
	if n, ok := c.nodes[key]; ok {
		n.value = value
		c.unlink(n)
		c.linkFirst(n)
		return
	}
	if len(c.nodes) == c.max {
		oldest := c.root.prev
		c.unlink(oldest)
		delete(c.nodes, oldest.key) // that's why a node knows its key
	}
	n := &node[K, V]{key: key, value: value}
	c.nodes[key] = n
	c.linkFirst(n)
}

func (c *LRU[K, V]) unlink(n *node[K, V]) {
	n.prev.next, n.next.prev = n.next, n.prev
}

func (c *LRU[K, V]) linkFirst(n *node[K, V]) {
	n.prev, n.next = c.root, c.root.next
	n.prev.next, n.next.prev = n, n
}
