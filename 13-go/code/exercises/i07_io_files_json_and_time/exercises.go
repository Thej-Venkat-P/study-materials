// Package i07 holds the exercises for "I/O, files, JSON and time".
// Solve the places marked with TODO, then run
//
//	go test ./exercises/i07...
package i07

import (
	"bufio"
	"io"
	"os"
	"strings"
	"time"
)

// Product should look like this as JSON:
//
//	{"name":"tea","price_cents":450,"tags":["hot"],"note":"new","added":"2026-12-30T00:00:00Z"}
//
// An empty note and a zero date are left out. The cost never appears.
type Product struct { // TODO: exercise 1, add the struct tags
	Name       string
	PriceCents int
	Tags       []string
	Note       string
	Added      time.Time
	Cost       int
}

// CountLines returns the number of lines in r. A last line without a line break counts too.
// Lines may have any length. This code has two bugs.
func CountLines(r io.Reader) (int, error) { // TODO: exercise 2, repair it
	sc := bufio.NewScanner(r)
	n := 0
	for sc.Scan() {
		n++
	}
	return n, nil
}

// NewRepeat returns a reader that delivers text n times, without building the whole text in memory.
func NewRepeat(text string, n int) io.Reader {
	return strings.NewReader("") // TODO: exercise 3
}

// Config is the configuration of a service.
type Config struct {
	Name    string   `json:"name"`
	Port    int      `json:"port"`    // 1 to 65535, default 8080
	Timeout Duration `json:"timeout"` // default 30s
}

// Duration is a time.Duration that is written as text in JSON, for example "1m30s".
type Duration struct{ time.Duration }

// LoadConfig reads one JSON object. Missing fields get their defaults.
// Unknown fields, wrong values and anything after the object are errors.
func LoadConfig(r io.Reader) (Config, error) {
	return Config{}, nil // TODO: exercise 4
}

// SaveAtomic replaces the content of a file in one step: other programs see
// the old content or the new content, never a part. If it fails, the old file stays.
func SaveAtomic(path string, data []byte) error { // TODO: exercise 5
	return os.WriteFile(path, data, 0o644)
}

// NextRun returns the next moment after now at which a clock in the zone of now shows
// hour:00 on a working day (Monday to Friday).
func NextRun(now time.Time, hour int) time.Time {
	return time.Time{} // TODO: exercise 6
}
