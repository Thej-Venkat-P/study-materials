//go:build !unix

package store

import (
	"io"
	"strings"
)

// Outside of Unix systems there is no protection against a second program.
func lockFile(string) (io.Closer, error) { return io.NopCloser(strings.NewReader("")), nil }

func syncDir(string) error { return nil }
