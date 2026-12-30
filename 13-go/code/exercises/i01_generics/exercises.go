// Package i01 holds the exercises for "Generics".
// Fill in the functions, then run
//
//	go test ./exercises/i01...
package i01

import (
	"cmp"
	"errors"
)

// Last returns the last value of s. The second result is false if s is empty.
func Last[T any](s []T) (T, bool) {
	var zero T
	return zero, false // TODO: exercise 1
}

// MaxBy returns the value of s with the largest key. If two keys are equal, the
// first value wins. The second result is false if s is empty.
func MaxBy[T any, K cmp.Ordered](s []T, key func(T) K) (T, bool) {
	var zero T
	return zero, false // TODO: exercise 2
}

// GroupBy puts all values with the same key into one slice, in their old order.
func GroupBy[T any, K comparable](s []T, key func(T) K) map[K][]T {
	return nil // TODO: exercise 3
}

// Set is a set of values. Create one with NewSet.
type Set[T comparable] map[T]struct{}

// NewSet returns a set with the given values.
func NewSet[T comparable](values ...T) Set[T] {
	return nil // TODO: exercise 4
}

// Has reports whether v is in the set.
func (s Set[T]) Has(v T) bool {
	return false // TODO: exercise 4
}

// Intersect returns a new set with the values that are in both sets.
func (s Set[T]) Intersect(other Set[T]) Set[T] {
	return nil // TODO: exercise 4
}

// Unique returns a new slice in which every value appears once, in the order of
// the first appearance. The body is correct, but the result loses the type of s.
func Unique[E comparable](s []E) []E { // TODO: exercise 5, repair the signature
	var out []E
	seen := map[E]bool{}
	for _, v := range s {
		if !seen[v] {
			seen[v] = true
			out = append(out, v)
		}
	}
	return out
}

// ErrMissing says that a setting doesn't exist.
var ErrMissing = errors.New("no such setting")

// Settings holds values of different types under their names.
type Settings struct {
	values map[string]any
}

// Put stores v under the name.
func (s *Settings) Put(name string, v any) {
	if s.values == nil {
		s.values = map[string]any{}
	}
	s.values[name] = v
}

// Get returns the setting as a T. If the name is missing, the error wraps
// ErrMissing. If the value has another type, the error names both types:
// setting "port" is a string, not a int
func (s *Settings) Get[T any](name string) (T, error) {
	var zero T
	return zero, nil // TODO: exercise 6
}
