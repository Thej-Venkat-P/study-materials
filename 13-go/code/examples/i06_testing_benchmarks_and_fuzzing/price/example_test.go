package price_test

import (
	"fmt"

	"example.com/studygo/examples/i06_testing_benchmarks_and_fuzzing/price"
)

func ExampleParse() {
	fmt.Println(price.Parse("12.50"))
	fmt.Println(price.Parse("12"))
	// Output:
	// 1250 <nil>
	// 0 price "12": want a form like 12.50
}

func ExampleFormat() {
	fmt.Println(price.Format(1250))
	// Output: 12.50
}
