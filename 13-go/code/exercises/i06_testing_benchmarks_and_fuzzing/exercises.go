// Package i06 holds the exercises for "Testing, benchmarks and fuzzing".
// Solve the places marked with TODO, then run
//
//	go test ./exercises/i06...
package i06

import (
	"strconv"
	"strings"
	"time"
)

// Case is one line of a table for testing a function that returns the largest number of a slice.
type Case struct {
	In   []int // at least one number
	Want int
}

// MaxCases returns a table that a correct function passes and that every wrong one fails.
func MaxCases() []Case {
	return nil // TODO: exercise 1
}

// TB is the part of *testing.T that AssertEqual needs.
type TB interface {
	Helper()
	Errorf(format string, args ...any)
}

// AssertEqual reports one error with both slices if they aren't equal.
// The error belongs to the line that called AssertEqual.
func AssertEqual(t TB, got, want []int) {
	// TODO: exercise 2
}

// JoinInts joins the numbers with sep in between: JoinInts([]int{1, 2}, ", ") is "1, 2".
func JoinInts(nums []int, sep string) string { // TODO: exercise 3, at most 3 allocations
	out := ""
	for i, n := range nums {
		if i > 0 {
			out += sep
		}
		out += strconv.Itoa(n)
	}
	return out
}

// EncodeList turns one or more texts into a single text. DecodeList turns it back.
// A comma separates the texts. This code has a bug.
func EncodeList(items []string) string { // TODO: exercise 4, find the bug with the fuzzer
	out := make([]string, len(items))
	for i, item := range items {
		out[i] = strings.ReplaceAll(item, ",", `\,`)
	}
	return strings.Join(out, ",")
}

// DecodeList returns the texts that were given to EncodeList. It is correct.
func DecodeList(text string) []string {
	var items []string
	var item []byte
	escaped := false
	for _, b := range []byte(text) {
		switch {
		case escaped:
			item = append(item, b)
			escaped = false
		case b == '\\':
			escaped = true
		case b == ',':
			items = append(items, string(item))
			item = item[:0]
		default:
			item = append(item, b)
		}
	}
	return append(items, string(item))
}

// WaitReady calls check at once and then again after every pause, until check returns true.
// It returns false as soon as the next call would come later than limit after the start.
func WaitReady(check func() bool, pause, limit time.Duration) bool {
	return false // TODO: exercise 5
}

// Shrink makes a failing input shorter. fails(input) is true at the start.
// The result still fails, but no single byte can be removed from it any more.
func Shrink(input string, fails func(string) bool) string {
	return input // TODO: exercise 6
}
