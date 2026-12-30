// Why Go and setup: a runnable tour of the lesson.
//
//	go run ./examples/b01...
package main

import (
	"fmt"
	"runtime"
	"runtime/debug"
)

func main() {
	hello()
	verbs()
	inside()
	garbage()
}

func hello() {
	fmt.Println("== 1. hello ==")
	fmt.Println("Hello, Go!")
}

func verbs() {
	fmt.Println("\n== 2. Printf and its placeholders ==")
	name, cups, price := "Ada", 3, 2.5
	fmt.Println(name, cups, price)
	fmt.Printf("%s drinks %d cups for %.2f euros\n", name, cups, price)
	fmt.Printf("%v %v %v\n", name, cups, price)
	fmt.Printf("%T %T %T\n", name, cups, price)
	line := fmt.Sprintf("%d cups", cups) // returns the text and prints nothing
	fmt.Println(line)
}

func inside() {
	fmt.Println("\n== 3. what is inside the binary ==")
	info, ok := debug.ReadBuildInfo()
	if !ok {
		fmt.Println("no build information")
		return
	}
	fmt.Println("package:", info.Path)
	fmt.Println("module: ", info.Main.Path)
	fmt.Println("Go:     ", info.GoVersion)
	fmt.Println("target: ", runtime.GOOS+"/"+runtime.GOARCH)
}

var latest []byte // a package variable: what it points to is still in use

func garbage() {
	fmt.Println("\n== 4. the garbage collector at work ==")
	for range 1000 {
		latest = make([]byte, 1_000_000) // the previous million bytes is garbage now
	}
	var m runtime.MemStats
	runtime.ReadMemStats(&m)
	fmt.Println("bytes in the latest block:  ", len(latest))
	fmt.Println("requested in total, in MB:  ", m.TotalAlloc/1_000_000)
	fmt.Println("less than 20 MB held now:   ", m.HeapAlloc < 20_000_000)
	fmt.Println("the collector ran:          ", m.NumGC > 0)
}
