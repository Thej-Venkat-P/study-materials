// Package a06 holds the exercises for "Reflection, code generation and cgo".
// Solve the places marked with TODO, then run
//
//	go test ./exercises/a06...
package a06

import (
	"bufio"
	"io"
	"strings"
	"unsafe"
)

// TODO: exercise 1, put the file words.txt into this variable when the program is built
var wordList string

// Words returns the words of the file words.txt. The program must also work without the file.
func Words() []string {
	return strings.Fields(wordList)
}

// Describe returns the fields of a struct as text, for a log: "Addr=:8080 Key=[hidden]".
// A field with the tag `log:"hidden"` doesn't show its value. Unexported fields are left out.
// The result for anything but a struct is "".
func Describe(v any) string {
	return "" // TODO: exercise 2
}

// Keys reads lines such as "color=red" and returns the parts before the "=".
// This code is fast, and it works with short files.
func Keys(r io.Reader) ([]string, error) { // TODO: exercise 3, find the bug and repair it
	var keys []string
	lines := bufio.NewScanner(r)
	for lines.Scan() {
		line := lines.Bytes()
		for i, c := range line {
			if c == '=' {
				keys = append(keys, unsafe.String(unsafe.SliceData(line), i))
				break
			}
		}
	}
	return keys, lines.Err()
}

// LoadEnv fills the struct that dst points to. The tags of a field say where its value comes from:
//
//	Port int `env:"PORT" default:"8080"`
//
// Fields may be of type string, int, bool and time.Duration. Fields without env stay as they are.
// All problems are reported together, each with the name of its variable: no value and no default,
// a value of the wrong form, a field of another type or an unexported one.
// If dst isn't a pointer to a struct, that is an error too, and never a panic.
func LoadEnv(dst any, getenv func(string) string) error {
	return nil // TODO: exercise 4
}
