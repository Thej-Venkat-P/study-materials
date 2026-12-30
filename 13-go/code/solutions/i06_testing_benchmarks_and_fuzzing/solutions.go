// Package i06 holds the solutions for "Testing, benchmarks and fuzzing".
package i06

import (
	"slices"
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
	return []Case{
		{[]int{7}, 7},            // the smallest input
		{[]int{9, 1, 2}, 9},      // first
		{[]int{1, 9, 2}, 9},      // middle
		{[]int{1, 2, 9}, 9},      // last
		{[]int{-5, -2, -9}, -2},  // all below zero
		{[]int{-100, 3, 50}, 50}, // a large number with a minus
	}
}

// TB is the part of *testing.T that AssertEqual needs.
type TB interface {
	Helper()
	Errorf(format string, args ...any)
}

// AssertEqual reports one error with both slices if they aren't equal.
// The error belongs to the line that called AssertEqual.
func AssertEqual(t TB, got, want []int) {
	t.Helper()
	if !slices.Equal(got, want) {
		t.Errorf("got %v, want %v", got, want)
	}
}

// JoinInts joins the numbers with sep in between: JoinInts([]int{1, 2}, ", ") is "1, 2".
func JoinInts(nums []int, sep string) string {
	buf := make([]byte, 0, len(nums)*(8+len(sep)))
	for i, n := range nums {
		if i > 0 {
			buf = append(buf, sep...)
		}
		buf = strconv.AppendInt(buf, int64(n), 10)
	}
	return string(buf)
}

// escaper puts a backslash in front of every comma and every backslash.
var escaper = strings.NewReplacer(`\`, `\\`, ",", `\,`)

// EncodeList turns one or more texts into a single text. DecodeList turns it back.
// A comma separates the texts.
func EncodeList(items []string) string {
	out := make([]string, len(items))
	for i, item := range items {
		out[i] = escaper.Replace(item)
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
	deadline := time.Now().Add(limit)
	for !check() {
		if time.Now().Add(pause).After(deadline) {
			return false
		}
		time.Sleep(pause)
	}
	return true
}

// Shrink makes a failing input shorter. fails(input) is true at the start.
// The result still fails, but no single byte can be removed from it any more.
func Shrink(input string, fails func(string) bool) string {
	size := max(len(input)/2, 1)
	for {
		removed := false
		for start := 0; start+size <= len(input); {
			shorter := input[:start] + input[start+size:]
			if fails(shorter) {
				input, removed = shorter, true // the next piece has moved to start
			} else {
				start += size
			}
		}
		if removed {
			continue // other pieces may be superfluous now
		}
		if size == 1 {
			return input
		}
		size /= 2
	}
}
