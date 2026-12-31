// Reflection, code generation and cgo: the tools below the surface.
//
//	go run ./examples/a06...
//	CGO_ENABLED=0 go run ./examples/a06...    # the same program without C
package main

import (
	"fmt"
	"io/fs"
	"reflect"
	"unsafe"
)

func main() {
	reflection()
	changing()
	generated()
	embedded()
	withoutCopy()
	c()
}

func reflection() {
	fmt.Println("== 1. reading struct tags ==")
	field, _ := reflect.TypeFor[SignUp]().FieldByName("Name")
	fmt.Println(field.Name, field.Type, field.Tag.Get("check"))
	fmt.Println(Check(SignUp{Name: "Ada", Age: 36}))
	fmt.Println(Check(SignUp{Name: "Ada Lovelace", Age: 200}))
	fmt.Println(Check(SignUp{}))
	fmt.Println(Check(42))
}

func changing() {
	fmt.Println("\n== 2. changing a value ==")
	form := SignUp{Name: "Ada"}
	age := reflect.ValueOf(&form).Elem().FieldByName("Age") // the pointer is the way in
	fmt.Println("through a pointer:", age.CanSet())
	age.SetInt(36)
	fmt.Println(form)

	defer func() { fmt.Println("panic:", recover()) }()
	reflect.ValueOf(form).FieldByName("Age").SetInt(37) // a copy: nobody would see the change
}

func generated() {
	fmt.Println("\n== 3. generated code ==")
	fmt.Println(Open, Paid, Shipped, Status(7))
}

func embedded() {
	fmt.Println("\n== 4. files inside the binary ==")
	names, _ := fs.Glob(letters, "letters/*")
	fmt.Println(names)
	text, err := letter(Shipped, "Ada")
	fmt.Print(text)
	fmt.Println(err)
	_, err = letter(Open, "Ada")
	fmt.Println(err)
}

func withoutCopy() {
	fmt.Println("\n== 6. a string without a copy ==")
	data := []byte("tea")
	safe := string(data)
	fast := unsafe.String(unsafe.SliceData(data), len(data)) // points into data
	data[0] = 's'
	fmt.Println("safe:", safe, "| fast:", fast)
}

func c() {
	fmt.Println("\n== 7. calling C ==")
	fmt.Println("sum:", Sum([]int32{1, 2, 3, 4}), "| length:", Length("tea"))
}
