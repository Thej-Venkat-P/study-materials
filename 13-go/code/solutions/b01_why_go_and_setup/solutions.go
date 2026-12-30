// Package b01 holds the reference solutions for "Why Go and setup".
package b01

import (
	"fmt"
	"runtime"
)

// Greeting returns "Hello, Ada!" for the name "Ada".
func Greeting(name string) string {
	return fmt.Sprintf("Hello, %s!", name)
}

// Area returns the area of a rectangle.
func Area(width, height int) int {
	return width * height
}

// Receipt returns a line such as "3 x tea = 7.50": count, item, and the total with two decimals.
func Receipt(item string, count int, price float64) string {
	total := float64(count) * price
	return fmt.Sprintf("%d x %s = %.2f", count, item, total)
}

// Platform returns the system and the processor that this program was built for, such as "linux/amd64".
func Platform() string {
	return runtime.GOOS + "/" + runtime.GOARCH
}

// BinaryName returns the file name that a program gets on a system: "tool.exe" on "windows", "tool" elsewhere.
func BinaryName(program, goos string) string {
	if goos == "windows" {
		return program + ".exe"
	}
	return program
}
