// Package b06 holds the exercises for "Structs, methods and pointers".
// Fill in the functions, then run
//
//	go test ./exercises/b06...
package b06

// Rect is a rectangle.
type Rect struct{ W, H float64 }

// Area returns the area of the rectangle.
func (r Rect) Area() float64 {
	return 0 // TODO: exercise 1
}

// Scale multiplies both sides by f.
func (r Rect) Scale(f float64) { // TODO: exercise 1, is this the right receiver?
}

// Employee is a person with a salary per month.
type Employee struct {
	Name   string
	Salary int
}

// Raise adds amount to the salary of everybody in the team. This code has a bug.
func Raise(team []Employee, amount int) { // TODO: exercise 2, find the bug and repair it
	for _, e := range team {
		e.Salary += amount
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
	return Profile{} // TODO: exercise 3
}

// Inventory counts goods.
type Inventory struct {
	stock map[string]int
}

// NewInventory returns an empty inventory that is ready to use.
func NewInventory() *Inventory {
	return &Inventory{} // TODO: exercise 4
}

// Add puts n pieces of an item into the inventory.
func (inv *Inventory) Add(item string, n int) {
	// TODO: exercise 4
}

// Count returns how many pieces of an item are there.
func (inv *Inventory) Count(item string) int {
	return 0 // TODO: exercise 4
}

// Clone returns a second inventory with the same content that shares no memory with the first.
func (inv *Inventory) Clone() *Inventory {
	return inv // TODO: exercise 4
}

// Node is one element of a linked list. The empty list is nil.
type Node struct {
	Val  int
	Next *Node
}

// Len returns the number of nodes. It must also work for a nil list.
func (n *Node) Len() int {
	return -1 // TODO: exercise 5
}

// Reverse turns the list around without creating new nodes and returns the new first node.
func Reverse(head *Node) *Node {
	return head // TODO: exercise 5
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

// CountingStore is a Store that counts how many values were written. This code has a bug.
type CountingStore struct { // TODO: exercise 6, repair it without changing Store
	Store
	Writes int
}

// Put saves one value and counts it.
func (c *CountingStore) Put(key, value string) {
	c.Writes++
	c.Store.Put(key, value)
}
