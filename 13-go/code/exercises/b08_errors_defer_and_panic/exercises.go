// Package b08 holds the exercises for "Errors, defer and panic".
// Fill in the functions, then run
//
//	go test ./exercises/b08...
package b08

import (
	"errors"
	"io"
)

// ErrPortRange says that a port is not between 1 and 65535.
var ErrPortRange = errors.New("port must be between 1 and 65535")

// ParsePort reads a port number. Its errors wrap the error of strconv or ErrPortRange,
// and their text contains the input.
func ParsePort(text string) (int, error) {
	return 0, nil // TODO: exercise 1
}

// ParsePorts reads all ports. It doesn't stop at the first error: it returns
// the good ports in order, and all errors joined.
func ParsePorts(texts []string) ([]int, error) {
	return nil, nil // TODO: exercise 2
}

// FieldError says which field of a form is wrong.
type FieldError struct {
	Field string
	Err   error
}

// Error returns the text "field: message".
func (e *FieldError) Error() string {
	return "" // TODO: exercise 3
}

// TODO: exercise 3, one more method, so that errors.Is finds the error inside

// WrongField returns the name of the wrong field, or "" if err has no FieldError in its chain.
func WrongField(err error) string {
	return "?" // TODO: exercise 3
}

// Save writes text to w and closes it. This code has two bugs.
func Save(w io.WriteCloser, text string) error { // TODO: exercise 4, repair it
	if _, err := io.WriteString(w, text); err != nil {
		return err
	}
	w.Close()
	return nil
}

// Safely runs f and returns nil, or an error if f panics. If the panic value is
// an error, errors.Is must find it.
func Safely(f func()) (err error) {
	return errors.New("not written yet") // TODO: exercise 5
}

// ErrPermanent marks errors that another attempt can't fix.
var ErrPermanent = errors.New("permanent error")

// Retry calls f up to n times (n is at least 1) until it succeeds. It gives up at once if the
// error is an ErrPermanent. The error at the end wraps the last error of f and says how many
// attempts there were.
func Retry(n int, f func() error) error {
	return nil // TODO: exercise 6
}
