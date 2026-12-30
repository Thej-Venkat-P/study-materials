// Package i09 holds the exercises for "Idiomatic Go and project layout".
// All of them are about repairing and improving code. Solve the places marked with TODO, then run
//
//	go test ./exercises/i09...
package i09

import (
	"errors"
	"io"
	"os"
	"strconv"
	"strings"
)

// Price returns the price of a ticket in cents:
//
//	a negative age is an error
//	children under 6 pay nothing
//	members pay 400, others 800
//	on weekends everybody who pays at all pays 200 more
//
// The code is hard to read, and that hides a bug.
func Price(age int, member, weekend bool) (int, error) { // TODO: exercise 1, flatten and repair it
	if age >= 0 {
		if age >= 6 {
			if member {
				return 400, nil
			} else {
				if weekend {
					return 1000, nil
				} else {
					return 800, nil
				}
			}
		} else {
			return 0, nil
		}
	} else {
		return 0, errors.New("negative age")
	}
}

// Tags is a set of words. Its zero value should be ready to use, without a constructor.
type Tags struct {
	words map[string]bool
}

// Add adds a word.
func (t *Tags) Add(word string) { // TODO: exercise 2
	t.words[word] = true
}

// Has reports whether a word was added.
func (t *Tags) Has(word string) bool {
	return t.words[word]
}

// Sum adds up the numbers in r, one per line. Empty lines are fine. For a wrong line
// it returns an error that contains the line number and wraps the error of strconv.
func Sum(r io.Reader) (int, error) {
	return 0, nil // TODO: exercise 3, move the work from SumFile to this function
}

// SumFile adds up the numbers in a file. After exercise 3 it only opens the file and calls Sum.
func SumFile(path string) (int, error) {
	data, err := os.ReadFile(path)
	if err != nil {
		return 0, err
	}
	total := 0
	for _, line := range strings.Split(string(data), "\n") {
		if line != "" {
			n, _ := strconv.Atoi(line)
			total += n
		}
	}
	return total, nil
}

// Pool is a group of workers.
type Pool struct {
	Name string
	Size int
}

// PoolOption changes a setting of a Pool.
type PoolOption func(*Pool) error

// WithName sets the name. The default is "pool".
func WithName(name string) PoolOption {
	return nil // TODO: exercise 4
}

// WithSize sets the number of workers. The default is 4. Less than 1 is an error.
func WithSize(n int) PoolOption {
	return nil // TODO: exercise 4
}

// NewPool returns a pool with the given options, or the first error of an option.
func NewPool(opts ...PoolOption) (*Pool, error) {
	return nil, nil // TODO: exercise 4
}

// EmailFinder is what Invite needs from a user database.
type EmailFinder any // TODO: exercise 5, an interface with one method: Email(id int) (string, error)

// Invite writes "invite <email>" and a line break for every user. Users without an email are
// left out, and the result contains all their errors.
func Invite(w io.Writer, users EmailFinder, ids ...int) error {
	return nil // TODO: exercise 5
}

// Item is one thing in a cart.
type Item struct {
	Name  string
	Cents int
}

// EmptyError says that a cart has no items.
type EmptyError struct{ Cart string }

func (e *EmptyError) Error() string { return e.Cart + " is empty" }

// Cart is a shopping cart. This code compiles and has five bugs. You know all of them
// from the basics section.
type Cart struct { // TODO: exercise 6, find and repair them
	name  string
	items []Item
	notes map[string]string
}

// NewCart returns a cart with a copy of the items.
func NewCart(name string, items []Item) *Cart {
	return &Cart{name: name, items: items}
}

// SetNote stores a note for an item.
func (c *Cart) SetNote(item, note string) {
	c.notes[item] = note
}

// Note returns the note for an item, or "".
func (c *Cart) Note(item string) string {
	return c.notes[item]
}

// Rename changes the name of the cart.
func (c Cart) Rename(name string) {
	c.name = name
}

// Name returns the name of the cart.
func (c *Cart) Name() string {
	return c.name
}

// Without returns the items without the one at position i. The cart doesn't change.
func (c *Cart) Without(i int) []Item {
	return append(c.items[:i], c.items[i+1:]...)
}

// Check returns an *EmptyError if the cart is empty, and nil otherwise.
func (c *Cart) Check() error {
	var problem *EmptyError
	if len(c.items) == 0 {
		problem = &EmptyError{Cart: c.name}
	}
	return problem
}
