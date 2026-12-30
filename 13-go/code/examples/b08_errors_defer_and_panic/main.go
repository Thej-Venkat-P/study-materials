// Errors, defer and panic: a runnable tour of the lesson.
//
//	go run ./examples/b08...
package main

import (
	"errors"
	"fmt"
	"io"
	"io/fs"
	"os"
	"path/filepath"
	"strconv"
)

func main() {
	values()
	wrapping()
	sentinels()
	ownTypes()
	joining()
	deferOrder()
	namedResults()
	files()
	panicking()
}

func double(text string) (int, error) {
	n, err := strconv.Atoi(text)
	if err != nil {
		return 0, err
	}
	return 2 * n, nil
}

func values() {
	fmt.Println("== 1. errors are values ==")
	fmt.Println(double("21"))
	fmt.Println(double("tea"))
}

// ErrOutOfStock says that nothing is left of an item.
var ErrOutOfStock = errors.New("out of stock")

var stock = map[string]int{"tea": 3, "coffee": 0}

func take(item string) error {
	if stock[item] == 0 {
		return ErrOutOfStock
	}
	stock[item]--
	return nil
}

func order(customer, item string) error {
	if err := take(item); err != nil {
		return fmt.Errorf("order for %s: take %q: %w", customer, item, err)
	}
	return nil
}

func wrapping() {
	fmt.Println("\n== 2. adding context ==")
	fmt.Println(order("Ada", "tea"))
	err := order("Bob", "coffee")
	fmt.Println(err)
	fmt.Println(errors.Unwrap(err) == ErrOutOfStock)
}

func sentinels() {
	fmt.Println("\n== 3. errors.Is ==")
	err := order("Bob", "coffee")
	fmt.Println(err == ErrOutOfStock, errors.Is(err, ErrOutOfStock))

	flat := fmt.Errorf("order failed: %v", ErrOutOfStock) // %v keeps only the text
	fmt.Println(errors.Is(flat, ErrOutOfStock))

	_, err = os.Open("no-such-file.txt")
	fmt.Println(err)
	fmt.Println(errors.Is(err, fs.ErrNotExist))
}

// LimitError says how much was wanted and how much is allowed.
type LimitError struct {
	Wanted, Max int
}

func (e *LimitError) Error() string {
	return fmt.Sprintf("%d is over the limit of %d", e.Wanted, e.Max)
}

func withdraw(amount int) error {
	const limit = 500
	if amount > limit {
		return fmt.Errorf("withdraw: %w", &LimitError{Wanted: amount, Max: limit})
	}
	return nil
}

func ownTypes() {
	fmt.Println("\n== 4. error types ==")
	err := withdraw(800)
	fmt.Println(err)

	if limit, ok := errors.AsType[*LimitError](err); ok { // since Go 1.26
		fmt.Println("try", limit.Max, "instead of", limit.Wanted)
	}

	var limit *LimitError // the older form
	if errors.As(err, &limit) {
		fmt.Println("the same:", limit.Max)
	}
}

func checkOrder(name string, amount int) error {
	var problems []error
	if name == "" {
		problems = append(problems, errors.New("the name is missing"))
	}
	if amount > 10 {
		problems = append(problems, &LimitError{Wanted: amount, Max: 10})
	}
	return errors.Join(problems...) // nil if there are no problems
}

func joining() {
	fmt.Println("\n== 5. several errors at once ==")
	fmt.Println(checkOrder("Ada", 2) == nil)
	err := checkOrder("", 99)
	fmt.Println(err)
	_, found := errors.AsType[*LimitError](err)
	fmt.Println(found)
}

func deferOrder() {
	fmt.Println("\n== 6. defer ==")
	step := 1
	defer fmt.Println("first defer, step was", step) // the argument is evaluated now
	defer func() { fmt.Println("second defer, step is", step) }()
	for i := range 3 {
		defer fmt.Print("loop ", i, "\n")
	}
	step = 2
	fmt.Println("end of the function")
}

func half(n int) (result int, err error) {
	defer func() {
		if err != nil {
			err = fmt.Errorf("half(%d): %w", n, err)
		}
	}()
	if n%2 != 0 {
		return 0, errors.New("odd number")
	}
	return n / 2, nil
}

func namedResults() {
	fmt.Println("\n== 7. defer can change a named result ==")
	fmt.Println(half(8))
	fmt.Println(half(7))
}

// save writes text to a file and reports an error of Close too.
func save(path, text string) (err error) {
	f, err := os.Create(path)
	if err != nil {
		return err
	}
	defer func() { err = errors.Join(err, f.Close()) }()

	_, err = io.WriteString(f, text)
	return err
}

func files() {
	fmt.Println("\n== 8. closing files ==")
	dir, err := os.MkdirTemp("", "b08")
	if err != nil {
		fmt.Println(err)
		return
	}
	defer os.RemoveAll(dir)

	path := filepath.Join(dir, "note.txt")
	fmt.Println(save(path, "buy milk"))
	text, err := os.ReadFile(path)
	fmt.Println(string(text), err)
}

func first(s []int) int {
	return s[0]
}

// safely runs f and turns a panic into an error.
func safely(f func()) (err error) {
	defer func() {
		if r := recover(); r != nil {
			err = fmt.Errorf("recovered: %v", r)
		}
	}()
	f()
	return nil
}

func panicking() {
	fmt.Println("\n== 9. panic and recover ==")
	err := safely(func() {
		defer fmt.Println("deferred calls still run")
		fmt.Println(first(nil))
		fmt.Println("never printed")
	})
	fmt.Println(err)
	fmt.Println(safely(func() {}))
}
