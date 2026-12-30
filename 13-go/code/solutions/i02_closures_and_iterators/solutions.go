// Package i02 holds the reference solutions for "Closures and iterators".
package i02

import (
	"cmp"
	"iter"
)

// EveryNth returns a function that answers true on every n-th call:
// EveryNth(3) gives false, false, true, false, false, true, …
func EveryNth(n int) func() bool {
	calls := 0
	return func() bool {
		calls++
		return calls%n == 0
	}
}

// MemoErr is Memo for functions that can fail. A result is computed only once.
// A failed call isn't stored, so the next call tries again.
func MemoErr[K comparable, V any](f func(K) (V, error)) func(K) (V, error) {
	known := map[K]V{}
	return func(k K) (V, error) {
		if v, ok := known[k]; ok {
			return v, nil
		}
		v, err := f(k)
		if err == nil {
			known[k] = v
		}
		return v, err
	}
}

// Range hands out the same numbers as Python's range(start, stop, step).
// The step may be negative. If it is 0, the sequence is empty.
func Range(start, stop, step int) iter.Seq[int] {
	return func(yield func(int) bool) {
		for i := start; (step > 0 && i < stop) || (step < 0 && i > stop); i += step {
			if !yield(i) {
				return
			}
		}
	}
}

// TakeWhile hands on values until ok says no for the first time. That value and
// everything behind it is dropped.
func TakeWhile[T any](seq iter.Seq[T], ok func(T) bool) iter.Seq[T] {
	return func(yield func(T) bool) {
		for v := range seq {
			if !ok(v) || !yield(v) {
				return
			}
		}
	}
}

// Flatten hands out all values of all rows.
func Flatten[T any](rows [][]T) iter.Seq[T] {
	return func(yield func(T) bool) {
		for _, row := range rows {
			for _, v := range row {
				if !yield(v) {
					return
				}
			}
		}
	}
}

// Merge hands out the values of two sorted sequences in sorted order. It asks a
// sequence for a value only when it needs one, and stops both at the end.
func Merge[T cmp.Ordered](a, b iter.Seq[T]) iter.Seq[T] {
	return func(yield func(T) bool) {
		nextA, stopA := iter.Pull(a)
		defer stopA()
		nextB, stopB := iter.Pull(b)
		defer stopB()

		x, okA := nextA()
		y, okB := nextB()
		for okA || okB {
			if okA && (!okB || x <= y) {
				if !yield(x) {
					return
				}
				x, okA = nextA()
			} else {
				if !yield(y) {
					return
				}
				y, okB = nextB()
			}
		}
	}
}
