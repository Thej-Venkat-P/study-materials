// Interfaces: a runnable tour of the lesson.
//
//	go run ./examples/b07...
package main

import (
	"fmt"
	"io"
	"math"
	"os"
	"strings"
)

func main() {
	implicit()
	small()
	insideValue()
	receivers()
	assertions()
	typeSwitch()
	anyValues()
	nilTrap()
}

// Shape is satisfied by every type with an Area method.
type Shape interface {
	Area() float64
}

// Circle is a Shape, but it doesn't say so.
type Circle struct{ R float64 }

// Area returns the area of the circle.
func (c Circle) Area() float64 { return math.Pi * c.R * c.R }

// Square is a Shape too.
type Square struct{ Side float64 }

// Area returns the area of the square.
func (s Square) Area() float64 { return s.Side * s.Side }

// String makes Square a fmt.Stringer.
func (s Square) String() string { return fmt.Sprintf("%gx%g square", s.Side, s.Side) }

func total(shapes []Shape) float64 {
	sum := 0.0
	for _, s := range shapes {
		sum += s.Area()
	}
	return sum
}

func implicit() {
	fmt.Println("== 1. satisfied without saying so ==")
	shapes := []Shape{Circle{R: 1}, Square{Side: 2}}
	fmt.Printf("%.2f\n", total(shapes))
	fmt.Println(Circle{R: 1}, Square{Side: 2}) // Square has a String method
}

// ByteCounter counts what is written to it and throws it away.
type ByteCounter struct{ N int }

// Write makes *ByteCounter an io.Writer.
func (c *ByteCounter) Write(p []byte) (int, error) {
	c.N += len(p)
	return len(p), nil
}

// report writes to anything that can take bytes.
func report(w io.Writer, name string, points int) {
	fmt.Fprintf(w, "%s has %d points\n", name, points)
}

func small() {
	fmt.Println("\n== 2. small interfaces ==")
	report(os.Stdout, "Ada", 42) // the terminal

	var text strings.Builder // a string in memory
	report(&text, "Bob", 7)
	fmt.Printf("%q\n", text.String())

	var counter ByteCounter // our own type
	report(&counter, "Cleo", 100)
	fmt.Println(counter.N, "bytes")
}

func show(s Shape) {
	fmt.Printf("type %T, value %v, nil: %t\n", s, s, s == nil)
}

func insideValue() {
	fmt.Println("\n== 3. type and value ==")
	var s Shape
	show(s)
	s = Square{Side: 2}
	show(s)
	s = Circle{R: 1}
	show(s)

	c := Circle{R: 1}
	s = c // copies the circle into the interface value
	c.R = 50
	fmt.Println(s, s == Circle{R: 1}) // same type and same value
}

// Resizer changes the size of something.
type Resizer interface {
	Resize(factor float64)
}

// Box can be resized.
type Box struct{ W, H float64 }

// Resize needs a pointer receiver, because it changes the box.
func (b *Box) Resize(factor float64) {
	b.W *= factor
	b.H *= factor
}

func receivers() {
	fmt.Println("\n== 4. the method set decides ==")
	b := Box{W: 2, H: 3}
	var r Resizer = &b // Resizer = b doesn't compile
	r.Resize(10)
	fmt.Println(b)
}

func assertions() {
	fmt.Println("\n== 5. type assertions ==")
	var s Shape = Square{Side: 3}

	sq := s.(Square) // the caller is sure
	fmt.Println(sq.Side)

	c, ok := s.(Circle) // the caller asks
	fmt.Println(c, ok)

	if str, ok := s.(fmt.Stringer); ok { // does it have more methods?
		fmt.Println("as text:", str.String())
	}

	defer func() { fmt.Println("panic:", recover()) }()
	fmt.Println(s.(Circle)) // wrong and without ok
}

func describe(v any) string {
	switch x := v.(type) {
	case nil:
		return "nothing"
	case int:
		return fmt.Sprintf("int, doubled %d", x*2) // x is an int here
	case string, []byte:
		return fmt.Sprintf("text %s", x) // two types: x is still an any
	case fmt.Stringer:
		return "Stringer " + x.String()
	default:
		return fmt.Sprintf("something else: %T", x)
	}
}

func typeSwitch() {
	fmt.Println("\n== 6. type switches ==")
	for _, v := range []any{nil, 21, "tea", []byte("milk"), Square{Side: 2}, 2.5} {
		fmt.Println(describe(v))
	}
}

func anyValues() {
	fmt.Println("\n== 7. any ==")
	var a, b any = 1, 1.0
	fmt.Println(a == b, a == 1) // int against float64, int against int

	defer func() { fmt.Println("panic:", recover()) }()
	a, b = []int{1}, []int{1}
	fmt.Println(a == b)
}

// AgeError says which age was refused.
type AgeError struct{ Age int }

func (e *AgeError) Error() string { return fmt.Sprintf("age %d is not possible", e.Age) }

func checkWrong(age int) error {
	var problem *AgeError // nil
	if age < 0 {
		problem = &AgeError{Age: age}
	}
	return problem // always an error value with a type inside
}

func check(age int) error {
	if age < 0 {
		return &AgeError{Age: age}
	}
	return nil // no type, no value
}

func nilTrap() {
	fmt.Println("\n== 8. the nil trap ==")
	good, bad := check(30), checkWrong(30)
	//lint:ignore SA4023 the surprising comparison is what we want to see
	fmt.Println(good == nil, bad == nil)
	fmt.Println("the error is:", bad)
	fmt.Printf("%T %T\n", good, bad)
}

// These lines cost nothing at run time. They fail to compile if a method is missing.
var (
	_ io.Writer = (*ByteCounter)(nil)
	_ Shape     = Circle{}
)
