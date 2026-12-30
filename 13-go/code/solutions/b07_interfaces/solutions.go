// Package b07 holds the reference solutions for "Interfaces".
package b07

import (
	"bytes"
	"fmt"
	"io"
)

// Money is an amount in cents.
type Money int

// String makes Money a fmt.Stringer.
func (m Money) String() string {
	sign := ""
	if m < 0 {
		sign, m = "-", -m
	}
	return fmt.Sprintf("%s€%d.%02d", sign, int(m)/100, int(m)%100)
}

// CloseAll closes every value that has a Close method and returns how many that were.
func CloseAll(values []any) int {
	closed := 0
	for _, v := range values {
		if c, ok := v.(io.Closer); ok {
			c.Close()
			closed++
		}
	}
	return closed
}

// Describe says what is inside v, see the table in the lesson.
func Describe(v any) string {
	switch x := v.(type) {
	case nil:
		return "nothing"
	case bool:
		if x {
			return "yes"
		}
		return "no"
	case int, float64:
		return fmt.Sprintf("number %v", x)
	case string:
		return fmt.Sprintf("text of %d bytes", len(x))
	case []string:
		return fmt.Sprintf("list of %d", len(x))
	case error:
		return "error: " + x.Error()
	default:
		return fmt.Sprintf("unknown type %T", x)
	}
}

type upperWriter struct{ inner io.Writer }

func (u upperWriter) Write(p []byte) (int, error) {
	return u.inner.Write(bytes.ToUpper(p))
}

// NewUpperWriter returns a writer that passes everything on to w in capital letters.
func NewUpperWriter(w io.Writer) io.Writer {
	return upperWriter{inner: w}
}

// LengthError says that a password has the wrong length.
type LengthError struct{ Got, Min int }

func (e *LengthError) Error() string { return "the password is too short" }

// CheckPassword returns an error if the password has fewer than 8 bytes.
func CheckPassword(password string) error {
	if len(password) < 8 {
		return &LengthError{Got: len(password), Min: 8}
	}
	return nil
}

// Loader finds the text for a key. The bool is false if there is none.
type Loader interface {
	Load(key string) (string, bool)
}

type answer struct {
	text string
	ok   bool
}

type cached struct {
	inner Loader
	known map[string]answer
}

func (c *cached) Load(key string) (string, bool) {
	a, seen := c.known[key]
	if !seen {
		a.text, a.ok = c.inner.Load(key)
		c.known[key] = a
	}
	return a.text, a.ok
}

// NewCached returns a Loader that asks inner only once for every key,
// and also remembers keys that inner doesn't have.
func NewCached(inner Loader) Loader {
	return &cached{inner: inner, known: map[string]answer{}}
}
