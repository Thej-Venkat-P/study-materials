// Package i01 holds the reference solutions for "Generics".
package i01

import (
	"cmp"
	"errors"
	"fmt"
)

// Last returns the last value of s. The second result is false if s is empty.
func Last[T any](s []T) (T, bool) {
	if len(s) == 0 {
		var zero T
		return zero, false
	}
	return s[len(s)-1], true
}

// MaxBy returns the value of s with the largest key. If two keys are equal, the
// first value wins. The second result is false if s is empty.
func MaxBy[T any, K cmp.Ordered](s []T, key func(T) K) (T, bool) {
	if len(s) == 0 {
		var zero T
		return zero, false
	}
	best, bestKey := s[0], key(s[0])
	for _, v := range s[1:] {
		if k := key(v); k > bestKey {
			best, bestKey = v, k
		}
	}
	return best, true
}

// GroupBy puts all values with the same key into one slice, in their old order.
func GroupBy[T any, K comparable](s []T, key func(T) K) map[K][]T {
	groups := map[K][]T{}
	for _, v := range s {
		k := key(v)
		groups[k] = append(groups[k], v)
	}
	return groups
}

// Set is a set of values. Create one with NewSet.
type Set[T comparable] map[T]struct{}

// NewSet returns a set with the given values.
func NewSet[T comparable](values ...T) Set[T] {
	s := make(Set[T], len(values))
	for _, v := range values {
		s[v] = struct{}{}
	}
	return s
}

// Has reports whether v is in the set.
func (s Set[T]) Has(v T) bool {
	_, ok := s[v]
	return ok
}

// Intersect returns a new set with the values that are in both sets.
func (s Set[T]) Intersect(other Set[T]) Set[T] {
	out := Set[T]{}
	for v := range s {
		if other.Has(v) {
			out[v] = struct{}{}
		}
	}
	return out
}

// Unique returns a new slice in which every value appears once, in the order of
// the first appearance. The result has the same slice type as s.
func Unique[S ~[]E, E comparable](s S) S {
	var out S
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
	v, ok := s.values[name]
	if !ok {
		return zero, fmt.Errorf("setting %q: %w", name, ErrMissing)
	}
	t, ok := v.(T)
	if !ok {
		return zero, fmt.Errorf("setting %q is a %T, not a %T", name, v, zero)
	}
	return t, nil
}
