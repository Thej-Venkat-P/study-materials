// Package b01 holds the exercises for "Why Go and setup".
// Replace each "return" line with your solution, then run
//
//	go test ./exercises/b01...
package b01

// Greeting returns "Hello, Ada!" for the name "Ada".
func Greeting(name string) string {
	return "" // TODO: exercise 1
}

// Area returns the area of a rectangle. This code has a bug.
func Area(width, height int) int {
	return width + height // TODO: exercise 2, read the test's message and repair this line
}

// Receipt returns a line such as "3 x tea = 7.50": count, item, and the total with two decimals.
func Receipt(item string, count int, price float64) string {
	return "" // TODO: exercise 3
}

// Platform returns the system and the processor that this program was built for, such as "linux/amd64".
func Platform() string {
	return "" // TODO: exercise 4
}

// BinaryName returns the file name that a program gets on a system: "tool.exe" on "windows", "tool" elsewhere.
func BinaryName(program, goos string) string {
	return "" // TODO: exercise 5
}
