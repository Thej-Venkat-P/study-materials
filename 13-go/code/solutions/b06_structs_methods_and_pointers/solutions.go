// Package b06 holds the reference solutions for "Structs, methods and pointers".
package b06

import "maps"

// Rect is a rectangle.
type Rect struct{ W, H float64 }

// Area returns the area of the rectangle.
func (r *Rect) Area() float64 {
	return r.W * r.H
}

// Scale multiplies both sides by f.
func (r *Rect) Scale(f float64) {
	r.W *= f
	r.H *= f
}

// Employee is a person with a salary per month.
type Employee struct {
	Name   string
	Salary int
}

// Raise adds amount to the salary of everybody in the team.
func Raise(team []Employee, amount int) {
	for i := range team {
		team[i].Salary += amount
	}
}

// Profile is what we know about a user.
type Profile struct {
	Name string
	Age  int
}

// Patch describes changes to a Profile. A nil field means "leave it as it is".
type Patch struct {
	Name *string
	Age  *int
}

// Apply returns a copy of p with the changes of the patch. p itself doesn't change.
func Apply(p Profile, patch Patch) Profile {
	if patch.Name != nil {
		p.Name = *patch.Name
	}
	if patch.Age != nil {
		p.Age = *patch.Age
	}
	return p
}

// Inventory counts goods.
type Inventory struct {
	stock map[string]int
}

// NewInventory returns an empty inventory that is ready to use.
func NewInventory() *Inventory {
	return &Inventory{stock: map[string]int{}}
}

// Add puts n pieces of an item into the inventory.
func (inv *Inventory) Add(item string, n int) {
	inv.stock[item] += n
}

// Count returns how many pieces of an item are there.
func (inv *Inventory) Count(item string) int {
	return inv.stock[item]
}

// Clone returns a second inventory with the same content that shares no memory with the first.
func (inv *Inventory) Clone() *Inventory {
	return &Inventory{stock: maps.Clone(inv.stock)}
}

// Node is one element of a linked list. The empty list is nil.
type Node struct {
	Val  int
	Next *Node
}

// Len returns the number of nodes. It must also work for a nil list.
func (n *Node) Len() int {
	count := 0
	for ; n != nil; n = n.Next {
		count++
	}
	return count
}

// Reverse turns the list around without creating new nodes and returns the new first node.
func Reverse(head *Node) *Node {
	var done *Node // the part that is already reversed
	for head != nil {
		next := head.Next
		head.Next = done
		done = head
		head = next
	}
	return done
}

// Store is a small key-value store.
type Store struct {
	data map[string]string
}

// Put saves one value.
func (s *Store) Put(key, value string) {
	if s.data == nil {
		s.data = map[string]string{}
	}
	s.data[key] = value
}

// PutAll saves several values.
func (s *Store) PutAll(values map[string]string) {
	for k, v := range values {
		s.Put(k, v)
	}
}

// Len returns the number of keys.
func (s *Store) Len() int { return len(s.data) }

// CountingStore is a Store that counts how many values were written.
type CountingStore struct {
	Store
	Writes int
}

// Put saves one value and counts it.
func (c *CountingStore) Put(key, value string) {
	c.Writes++
	c.Store.Put(key, value)
}

// PutAll saves several values and counts each of them.
func (c *CountingStore) PutAll(values map[string]string) {
	for k, v := range values {
		c.Put(k, v)
	}
}
