// Package b02 holds the reference solutions for "Variables, types and zero values".
package b02

import "math"

// Average returns the mean of a and b, with decimals.
func Average(a, b int) float64 {
	return (float64(a) + float64(b)) / 2
}

// Sizes in bytes.
const (
	KiB = 1 << (10 * (iota + 1))
	MiB
	GiB
	TiB
)

// Price returns the price in cents. Members get 10 % off.
func Price(cents int, member bool) (int, string) {
	result := cents
	note := "full price"
	if member {
		result, note = cents*90/100, "member price" // = and not :=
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
	return (d + Day(n%7) + 7) % 7
}

// AddClamped adds a and b. If the sum doesn't fit into an int8, it returns the nearest limit.
func AddClamped(a, b int8) int8 {
	sum := int(a) + int(b)
	return int8(max(math.MinInt8, min(sum, math.MaxInt8)))
}

// Overflows reports whether a + b is too large or too small for an int64.
func Overflows(a, b int64) bool {
	if b > 0 {
		return a > math.MaxInt64-b
	}
	return a < math.MinInt64-b
}
