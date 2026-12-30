// Packages, modules and tooling: a runnable tour of the lesson.
//
//	go run ./examples/b09...
package main

import (
	crand "crypto/rand" // a name of our own, because both packages are called rand
	"fmt"
	"go/version"
	"math/rand/v2"
	"runtime/debug"

	"example.com/studygo/examples/b09_packages_modules_and_tooling/greet"
)

func init() { fmt.Println("init: main") }

func main() {
	exported()
	importNames()
	buildInfo()
	compareVersions()
}

func exported() {
	fmt.Println("== 1. exported names ==")
	g := greet.New("de")
	fmt.Println(g.Hello("Ada"), g.Hello("Bob"), g.Count)
	fmt.Println(greet.New("xx").Hello("Cleo"), greet.DefaultLanguage)
}

func importNames() {
	fmt.Println("\n== 2. import path and package name ==")
	r := rand.New(rand.NewPCG(1, 2)) // math/rand/v2, always the same numbers
	fmt.Println(r.IntN(100), r.IntN(100), r.IntN(100))
	fmt.Println(len(crand.Text()), "random letters and digits for a secret")
}

func buildInfo() {
	fmt.Println("\n== 3. what the binary knows ==")
	info, ok := debug.ReadBuildInfo()
	if !ok {
		fmt.Println("no build information")
		return
	}
	fmt.Println("package:", info.Path)
	fmt.Println("module: ", info.Main.Path)
	fmt.Println("modules used by this program:", len(info.Deps))
}

func compareVersions() {
	fmt.Println("\n== 4. versions are not text ==")
	a, b := "go1.9", "go1.27.5"
	fmt.Println(a < b, version.Compare(a, b) < 0)
}
