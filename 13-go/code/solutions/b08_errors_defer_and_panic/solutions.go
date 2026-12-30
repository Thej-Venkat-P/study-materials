// Package b08 holds the reference solutions for "Errors, defer and panic".
package b08

import (
	"errors"
	"fmt"
	"io"
	"strconv"
)

// ErrPortRange says that a port is not between 1 and 65535.
var ErrPortRange = errors.New("port must be between 1 and 65535")

// ParsePort reads a port number. Its errors wrap the error of strconv or ErrPortRange,
// and their text contains the input.
func ParsePort(text string) (int, error) {
	port, err := strconv.Atoi(text)
	if err != nil {
		return 0, fmt.Errorf("parse port: %w", err)
	}
	if port < 1 || port > 65535 {
		return 0, fmt.Errorf("parse port %q: %w", text, ErrPortRange)
	}
	return port, nil
}

// ParsePorts reads all ports. It doesn't stop at the first error: it returns
// the good ports in order, and all errors joined.
func ParsePorts(texts []string) ([]int, error) {
	var ports []int
	var problems []error
	for _, text := range texts {
		port, err := ParsePort(text)
		if err != nil {
			problems = append(problems, err)
			continue
		}
		ports = append(ports, port)
	}
	return ports, errors.Join(problems...)
}

// FieldError says which field of a form is wrong.
type FieldError struct {
	Field string
	Err   error
}

// Error returns the text "field: message".
func (e *FieldError) Error() string { return e.Field + ": " + e.Err.Error() }

// Unwrap lets errors.Is and errors.AsType look at the error inside.
func (e *FieldError) Unwrap() error { return e.Err }

// WrongField returns the name of the wrong field, or "" if err has no FieldError in its chain.
func WrongField(err error) string {
	if e, ok := errors.AsType[*FieldError](err); ok {
		return e.Field
	}
	return ""
}

// Save writes text to w and closes it.
func Save(w io.WriteCloser, text string) (err error) {
	defer func() { err = errors.Join(err, w.Close()) }()
	_, err = io.WriteString(w, text)
	return err
}

// Safely runs f and returns nil, or an error if f panics. If the panic value is
// an error, errors.Is must find it.
func Safely(f func()) (err error) {
	defer func() {
		switch r := recover().(type) {
		case nil:
		case error:
			err = fmt.Errorf("panic: %w", r)
		default:
			err = fmt.Errorf("panic: %v", r)
		}
	}()
	f()
	return nil
}

// ErrPermanent marks errors that another attempt can't fix.
var ErrPermanent = errors.New("permanent error")

// Retry calls f up to n times (n is at least 1) until it succeeds. It gives up at once if the
// error is an ErrPermanent. The error at the end wraps the last error of f and says how many
// attempts there were.
func Retry(n int, f func() error) error {
	for attempt := 1; ; attempt++ {
		err := f()
		if err == nil {
			return nil
		}
		if attempt == n || errors.Is(err, ErrPermanent) {
			return fmt.Errorf("gave up after attempt %d: %w", attempt, err)
		}
	}
}
