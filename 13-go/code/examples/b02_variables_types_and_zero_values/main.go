// Variables, types and zero values: a runnable tour of the lesson.
//
//	go run ./examples/b02...
package main

import (
	"fmt"
	"math"
	"unsafe"
)

func main() {
	declare()
	zeroValues()
	constants()
	enums()
	sizes()
	wrapAround()
	conversions()
	shadowing()
}

var version = "1.0" // outside a function: only the long form

func declare() {
	fmt.Println("== 1. four ways to declare ==")
	var a int // zero value: 0
	var b int = 7
	var c = 7 // the type comes from the value
	d := 7    // the short form
	fmt.Println(a, b, c, d, version)

	x, y := 1, 2
	x, y = y, x // swap
	fmt.Println(x, y)

	y, z := 20, 30 // y is assigned, z is new
	fmt.Println(x, y, z)
}

type user struct {
	name  string
	age   int
	admin bool
}

func zeroValues() {
	fmt.Println("\n== 2. zero values ==")
	var i int
	var f float64
	var b bool
	var s string
	var p *int
	var list []int
	var u user
	fmt.Printf("int %d, float64 %v, bool %t, string %q\n", i, f, b, s)
	fmt.Println("pointer is nil:", p == nil, "| slice is nil:", list == nil)
	fmt.Printf("struct %+v\n", u)
	ada := user{name: "Ada", age: 36} // admin isn't mentioned, so it is false
	fmt.Println(ada, ada.admin)
}

const (
	retries = 3
	huge    = 1 << 100 // far too large for any integer type
)

func constants() {
	fmt.Println("\n== 3. constants without a type ==")
	var n int = retries
	var f float64 = retries // the same constant fits both types
	fmt.Println(n, f/2)
	fmt.Println(huge >> 98)

	x, y := 0.1, 0.2
	fmt.Println(0.1+0.2, x+y)
}

// Level says how important a message is.
type Level int

// The levels, from low to high.
const (
	Debug Level = iota
	Info
	Warning
	Error
)

// Sizes in bytes.
const (
	KB = 1 << (10 * (iota + 1))
	MB
	GB
)

func enums() {
	fmt.Println("\n== 4. iota counts for you ==")
	fmt.Println(Debug, Info, Warning, Error)
	fmt.Println(KB, MB, GB)
	var l Level = 42 // no such level, and nobody complains
	fmt.Printf("%v %T %v\n", l, l, Warning > Info)
}

func sizes() {
	fmt.Println("\n== 5. sizes and limits ==")
	var i int
	var i32 int32
	var b byte
	var r rune
	fmt.Println("bytes:", unsafe.Sizeof(i), unsafe.Sizeof(i32), unsafe.Sizeof(b), unsafe.Sizeof(r))
	fmt.Printf("byte is %T, rune is %T\n", b, r)
	fmt.Println("int8: ", math.MinInt8, "to", math.MaxInt8)
	fmt.Println("uint8:", 0, "to", math.MaxUint8)
	fmt.Println("int:  ", math.MinInt, "to", math.MaxInt)
}

func wrapAround() {
	fmt.Println("\n== 6. wrap-around ==")
	var small uint8 = 255
	small++
	big := math.MaxInt
	big++
	var stock uint = 0
	stock--
	fmt.Println(small, big, stock)
	fmt.Println(-7/2, -7%2)
}

func conversions() {
	fmt.Println("\n== 7. conversions ==")
	sum, count := 7, 2
	fmt.Println(sum/count, float64(sum)/float64(count), float64(sum/count))

	price := 3.99
	n := 300
	fmt.Println(int(price), int(-price), uint8(n))
	fmt.Println(math.Round(price), int(math.Round(price)))
}

func shadowing() {
	fmt.Println("\n== 8. shadowing ==")
	price := 100
	member := true
	if member {
		price := price * 90 / 100 // a NEW variable, only inside these braces
		fmt.Println("inside: ", price)
	}
	fmt.Println("outside:", price)
}
