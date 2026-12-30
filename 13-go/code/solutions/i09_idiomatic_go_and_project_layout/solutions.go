// Package i09 holds the solutions for "Idiomatic Go and project layout".
package i09

import (
	"bufio"
	"errors"
	"fmt"
	"io"
	"os"
	"slices"
	"strconv"
)

// Price returns the price of a ticket in cents:
//
//	a negative age is an error
//	children under 6 pay nothing
//	members pay 400, others 800
//	on weekends everybody who pays at all pays 200 more
func Price(age int, member, weekend bool) (int, error) {
	if age < 0 {
		return 0, fmt.Errorf("negative age %d", age)
	}
	if age < 6 {
		return 0, nil
	}
	price := 800
	if member {
		price = 400
	}
	if weekend {
		price += 200
	}
	return price, nil
}

// Tags is a set of words. Its zero value is ready to use, without a constructor.
type Tags struct {
	words map[string]bool
}

// Add adds a word.
func (t *Tags) Add(word string) {
	if t.words == nil {
		t.words = map[string]bool{}
	}
	t.words[word] = true
}

// Has reports whether a word was added.
func (t *Tags) Has(word string) bool {
	return t.words[word]
}

// Sum adds up the numbers in r, one per line. Empty lines are fine. For a wrong line
// it returns an error that contains the line number and wraps the error of strconv.
func Sum(r io.Reader) (int, error) {
	total := 0
	sc := bufio.NewScanner(r)
	for line := 1; sc.Scan(); line++ {
		if sc.Text() == "" {
			continue
		}
		n, err := strconv.Atoi(sc.Text())
		if err != nil {
			return 0, fmt.Errorf("line %d: %w", line, err)
		}
		total += n
	}
	return total, sc.Err()
}

// SumFile adds up the numbers in a file.
func SumFile(path string) (int, error) {
	f, err := os.Open(path)
	if err != nil {
		return 0, err
	}
	defer f.Close()
	return Sum(f)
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
	return func(p *Pool) error {
		p.Name = name
		return nil
	}
}

// WithSize sets the number of workers. The default is 4. Less than 1 is an error.
func WithSize(n int) PoolOption {
	return func(p *Pool) error {
		if n < 1 {
			return fmt.Errorf("pool size %d, want at least 1", n)
		}
		p.Size = n
		return nil
	}
}

// NewPool returns a pool with the given options, or the first error of an option.
func NewPool(opts ...PoolOption) (*Pool, error) {
	p := &Pool{Name: "pool", Size: 4}
	for _, opt := range opts {
		if err := opt(p); err != nil {
			return nil, err
		}
	}
	return p, nil
}

// EmailFinder is what Invite needs from a user database.
type EmailFinder interface {
	Email(id int) (string, error)
}

// Invite writes "invite <email>" and a line break for every user. Users without an email are
// left out, and the result contains all their errors.
func Invite(w io.Writer, users EmailFinder, ids ...int) error {
	var problems []error
	for _, id := range ids {
		email, err := users.Email(id)
		if err != nil {
			problems = append(problems, fmt.Errorf("invite user %d: %w", id, err))
			continue
		}
		if _, err := fmt.Fprintln(w, "invite", email); err != nil {
			return errors.Join(append(problems, err)...) // the writer is broken: stop
		}
	}
	return errors.Join(problems...)
}

// Item is one thing in a cart.
type Item struct {
	Name  string
	Cents int
}

// EmptyError says that a cart has no items.
type EmptyError struct{ Cart string }

func (e *EmptyError) Error() string { return e.Cart + " is empty" }

// Cart is a shopping cart.
type Cart struct {
	name  string
	items []Item
	notes map[string]string
}

// NewCart returns a cart with a copy of the items.
func NewCart(name string, items []Item) *Cart {
	return &Cart{name: name, items: slices.Clone(items), notes: map[string]string{}}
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
func (c *Cart) Rename(name string) {
	c.name = name
}

// Name returns the name of the cart.
func (c *Cart) Name() string {
	return c.name
}

// Without returns the items without the one at position i. The cart doesn't change.
func (c *Cart) Without(i int) []Item {
	return slices.Concat(c.items[:i], c.items[i+1:])
}

// Check returns an *EmptyError if the cart is empty, and nil otherwise.
func (c *Cart) Check() error {
	if len(c.items) == 0 {
		return &EmptyError{Cart: c.name}
	}
	return nil
}
