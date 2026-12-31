// Package escape shows what the compiler puts on the stack and what on the heap:
//
//	go build -gcflags=-m ./examples/a02.../escape
package escape

import "fmt"

// Point is a small value.
type Point struct{ X, Y int }

// Dist only reads through the pointer.
func Dist(p *Point) int { return p.X*p.X + p.Y*p.Y }

// Local uses a pointer, but only inside the function.
func Local() int {
	p := &Point{3, 4}
	return Dist(p)
}

// New returns a pointer, so the point has to outlive the function.
func New(x, y int) *Point {
	return &Point{x, y}
}

// Print passes the point to a parameter of type any.
func Print(p Point) {
	fmt.Println(p)
}

// Counter returns a function that uses n later.
func Counter() func() int {
	n := 0
	return func() int { n++; return n }
}
