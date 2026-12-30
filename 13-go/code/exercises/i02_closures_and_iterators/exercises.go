// Package i02 holds the exercises for "Closures and iterators".
// Fill in the functions, then run
//
//	go test ./exercises/i02...
package i02

import (
	"cmp"
	"iter"
)

// EveryNth returns a function that answers true on every n-th call:
// EveryNth(3) gives false, false, true, false, false, true, …
func EveryNth(n int) func() bool {
	return func() bool { return false } // TODO: exercise 1
}

// MemoErr is Memo for functions that can fail. A result is computed only once.
// A failed call isn't stored, so the next call tries again.
func MemoErr[K comparable, V any](f func(K) (V, error)) func(K) (V, error) {
	return f // TODO: exercise 2
}

// Range hands out the same numbers as Python's range(start, stop, step).
// The step may be negative. If it is 0, the sequence is empty.
func Range(start, stop, step int) iter.Seq[int] {
	return func(yield func(int) bool) {
		// TODO: exercise 3
	}
}

// TakeWhile hands on values until ok says no for the first time. That value and
// everything behind it is dropped.
func TakeWhile[T any](seq iter.Seq[T], ok func(T) bool) iter.Seq[T] {
	return func(yield func(T) bool) {
		// TODO: exercise 4
	}
}

// Flatten hands out all values of all rows. This code has a bug.
func Flatten[T any](rows [][]T) iter.Seq[T] { // TODO: exercise 5, find the bug and repair it
	return func(yield func(T) bool) {
		for _, row := range rows {
			for _, v := range row {
				if !yield(v) {
					break
				}
			}
		}
	}
}

// Merge hands out the values of two sorted sequences in sorted order. It asks a
// sequence for a value only when it needs one, and stops both at the end.
func Merge[T cmp.Ordered](a, b iter.Seq[T]) iter.Seq[T] {
	return func(yield func(T) bool) {
		// TODO: exercise 6
	}
}
