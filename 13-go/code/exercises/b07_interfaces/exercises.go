// Package b07 holds the exercises for "Interfaces".
// Fill in the functions, then run
//
//	go test ./exercises/b07...
package b07

import "io"

// Money is an amount in cents.
type Money int

// TODO: exercise 1, give Money a method so that fmt prints 1250 as "€12.50" and -5 as "-€0.05"

// CloseAll closes every value that has a Close method and returns how many that were.
func CloseAll(values []any) int {
	return 0 // TODO: exercise 2
}

// Describe says what is inside v, see the table in the lesson.
func Describe(v any) string {
	return "" // TODO: exercise 3
}

// NewUpperWriter returns a writer that passes everything on to w in capital letters.
func NewUpperWriter(w io.Writer) io.Writer {
	return w // TODO: exercise 4
}

// LengthError says that a password has the wrong length.
type LengthError struct{ Got, Min int }

func (e *LengthError) Error() string { return "the password is too short" }

// CheckPassword returns an error if the password has fewer than 8 bytes. This code has a bug.
func CheckPassword(password string) error { // TODO: exercise 5, find the bug and repair it
	var err *LengthError
	if len(password) < 8 {
		err = &LengthError{Got: len(password), Min: 8}
	}
	return err
}

// Loader finds the text for a key. The bool is false if there is none.
type Loader interface {
	Load(key string) (string, bool)
}

// NewCached returns a Loader that asks inner only once for every key,
// and also remembers keys that inner doesn't have.
func NewCached(inner Loader) Loader {
	return inner // TODO: exercise 6
}
