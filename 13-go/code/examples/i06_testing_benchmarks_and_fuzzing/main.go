// Testing, benchmarks and fuzzing: a tour of the package that the lesson tests.
//
//	go run ./examples/i06...
//
// The interesting part of this lesson is in the test files:
//
//	go test -v ./examples/i06.../price
package main

import (
	"fmt"
	"net/http/httptest"
	"testing"

	"example.com/studygo/examples/i06_testing_benchmarks_and_fuzzing/price"
)

func main() {
	parsing()
	receipt()
	handler()
	theBug()
	allocations()
}

func parsing() {
	fmt.Println("== 1. the function under test ==")
	fmt.Println(price.Parse("12.50"))
	fmt.Println(price.Parse("12,50"))
	fmt.Println(price.Format(1250), price.Format(-5))
}

func receipt() {
	fmt.Println("\n== 2. a receipt ==")
	fmt.Print(price.Receipt([]price.Item{{Name: "tea", Cents: 450}, {Name: "voucher", Cents: -100}}))
}

func handler() {
	fmt.Println("\n== 3. a handler without a network ==")
	for _, target := range []string{"/cents?price=12.50", "/cents?price=abc"} {
		rec := httptest.NewRecorder()
		price.Handler().ServeHTTP(rec, httptest.NewRequest("GET", target, nil))
		fmt.Printf("%d %q\n", rec.Code, rec.Body.String())
	}
}

func theBug() {
	fmt.Println("\n== 4. what the fuzzer found ==")
	for _, text := range []string{"-3.20", "-0.05"} {
		old, _ := price.ParseOld(text)
		cents, _ := price.Parse(text)
		fmt.Printf("%s: ParseOld gives %d, Parse gives %d\n", text, old, cents)
	}
}

func allocations() {
	fmt.Println("\n== 5. counted allocations ==")
	fmt.Println("ParseOld:", testing.AllocsPerRun(1000, func() { price.ParseOld("12.50") }))
	fmt.Println("Parse:   ", testing.AllocsPerRun(1000, func() { price.Parse("12.50") }))
}
