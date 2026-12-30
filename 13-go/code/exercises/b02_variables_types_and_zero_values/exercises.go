// Package b02 holds the exercises for "Variables, types and zero values".
// Replace the lines marked with TODO, then run
//
//	go test ./exercises/b02...
package b02

// Average returns the mean of a and b, with decimals.
func Average(a, b int) float64 {
	return 0 // TODO: exercise 1
}

// Exercise 2: give each constant its value, in bytes. Use iota and write only one expression.
const (
	KiB = 0 // TODO: exercise 2
	MiB = 0
	GiB = 0
	TiB = 0
)

// Price returns the price in cents. Members get 10 % off. This code has a bug.
func Price(cents int, member bool) (int, string) { // TODO: exercise 3, find the bug and repair it
	result := cents
	note := "full price"
	if member {
		result, note := cents*90/100, "member price"
		_, _ = result, note
	}
	return result, note
}

// Day is a day of the week.
type Day int

// The days of the week.
const (
	Monday Day = iota
	Tuesday
	Wednesday
	Thursday
	Friday
	Saturday
	Sunday
)

// AddDays returns the day that comes n days after d. n may be negative.
func AddDays(d Day, n int) Day {
	return -1 // TODO: exercise 4
}

// AddClamped adds a and b. If the sum doesn't fit into an int8, it returns the nearest limit.
func AddClamped(a, b int8) int8 {
	return 0 // TODO: exercise 5
}

// Overflows reports whether a + b is too large or too small for an int64.
func Overflows(a, b int64) bool {
	return false // TODO: exercise 6
}
