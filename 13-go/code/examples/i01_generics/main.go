// Generics: a runnable tour of the lesson.
//
//	go run ./examples/i01...
package main

import (
	"cmp"
	"errors"
	"fmt"
	"slices"
	"strconv"
	"strings"
)

func main() {
	oneFunction()
	constraints()
	ordered()
	inference()
	genericTypes()
	zeroValue()
	keepTheType()
	genericMethods()
	interfaceOrGeneric()
}

// SumInts and SumFloats differ only in one word.
func SumInts(s []int) int {
	var total int
	for _, v := range s {
		total += v
	}
	return total
}

// SumFloats is the same function again.
func SumFloats(s []float64) float64 {
	var total float64
	for _, v := range s {
		total += v
	}
	return total
}

// Sum replaces both.
func Sum[T int | float64](s []T) T {
	var total T
	for _, v := range s {
		total += v
	}
	return total
}

func oneFunction() {
	fmt.Println("== 1. one function for several types ==")
	fmt.Println(SumInts([]int{1, 2, 3}), SumFloats([]float64{0.5, 0.25}))
	fmt.Println(Sum([]int{1, 2, 3}), Sum([]float64{0.5, 0.25}))
}

// Reverse needs nothing from T: it only moves values.
func Reverse[T any](s []T) []T {
	out := make([]T, 0, len(s))
	for i := len(s) - 1; i >= 0; i-- {
		out = append(out, s[i])
	}
	return out
}

// Count needs ==, so T must be comparable.
func Count[T comparable](s []T, want T) int {
	n := 0
	for _, v := range s {
		if v == want {
			n++
		}
	}
	return n
}

// JoinAll needs a method, so the constraint is an ordinary interface.
func JoinAll[T fmt.Stringer](s []T) string {
	var parts []string
	for _, v := range s {
		parts = append(parts, v.String())
	}
	return strings.Join(parts, ", ")
}

func constraints() {
	fmt.Println("\n== 2. constraints ==")
	fmt.Println(Reverse([]string{"a", "b", "c"}))
	fmt.Println(Count([]string{"tea", "milk", "tea"}, "tea"))
	fmt.Println(JoinAll([]Celsius{20, 21.5}))
}

// Celsius is a type of our own. Its underlying type is float64.
type Celsius float64

// String makes Celsius a fmt.Stringer.
func (c Celsius) String() string { return strconv.FormatFloat(float64(c), 'f', 1, 64) + " °C" }

// Number allows all types whose underlying type is in the list.
type Number interface {
	~int | ~int64 | ~float64
}

// Total adds up numbers, including types such as Celsius.
func Total[T Number](s []T) T {
	var total T
	for _, v := range s {
		total += v
	}
	return total
}

// Largest returns the largest value of s, which must not be empty.
func Largest[T cmp.Ordered](s []T) T {
	best := s[0]
	for _, v := range s[1:] {
		if v > best {
			best = v
		}
	}
	return best
}

func ordered() {
	fmt.Println("\n== 3. the tilde and cmp.Ordered ==")
	week := []Celsius{19, 21.5, 20}
	fmt.Println(Total(week)) // Sum(week) doesn't compile
	fmt.Println(Largest(week), Largest([]string{"fig", "pear", "apple"}))
}

// ParseAll turns texts into values with a function that the caller brings.
func ParseAll[T any](texts []string, parse func(string) (T, error)) ([]T, error) {
	out := make([]T, 0, len(texts))
	for _, text := range texts {
		v, err := parse(text)
		if err != nil {
			return nil, err
		}
		out = append(out, v)
	}
	return out, nil
}

// Convert turns numbers of one type into numbers of another type.
func Convert[To, From Number](s []From) []To {
	out := make([]To, len(s))
	for i, v := range s {
		out[i] = To(v)
	}
	return out
}

func inference() {
	fmt.Println("\n== 4. type inference ==")
	nums, err := ParseAll([]string{"3", "4"}, strconv.Atoi) // T is int, because Atoi returns an int
	fmt.Println(nums, err)
	flags, err := ParseAll([]string{"true", "maybe"}, strconv.ParseBool)
	fmt.Println(flags, err)

	fmt.Printf("%T\n", Convert[float64](nums)) // To is written, From is inferred
	largest := Largest[int]                    // without a call there's nothing to infer from
	fmt.Println(largest(nums))
}

// Stack is a generic type. Stack[int] and Stack[string] are different types.
type Stack[T any] struct {
	items []T
}

// Push puts v on top.
func (s *Stack[T]) Push(v T) { s.items = append(s.items, v) }

// Pop removes the top value. It returns false if the stack is empty.
func (s *Stack[T]) Pop() (T, bool) {
	if len(s.items) == 0 {
		var zero T
		return zero, false
	}
	v := s.items[len(s.items)-1]
	s.items = s.items[:len(s.items)-1]
	return v, true
}

// Len returns the number of values.
func (s *Stack[T]) Len() int { return len(s.items) }

// Pair holds two values of any two types.
type Pair[A, B any] struct {
	First  A
	Second B
}

func genericTypes() {
	fmt.Println("\n== 5. generic types ==")
	var s Stack[string] // the zero value is an empty stack
	s.Push("a")
	s.Push("b")
	v, ok := s.Pop()
	fmt.Println(v, ok, s.Len())

	p := Pair[string, int]{"tea", 4} // Pair{"tea", 4} doesn't compile
	fmt.Printf("%T %+v\n", p, p)
}

// First returns the first value for which ok says yes.
func First[T any](s []T, ok func(T) bool) (T, error) {
	for _, v := range s {
		if ok(v) {
			return v, nil
		}
	}
	return *new(T), errors.New("no match") // *new(T) is the zero value too
}

func zeroValue() {
	fmt.Println("\n== 6. the zero value of T ==")
	n, err := First([]int{1, 3}, func(n int) bool { return n%2 == 0 })
	fmt.Println(n, err)
	p, err := First([]*int{}, func(*int) bool { return true })
	fmt.Println(p, err)
}

// IDs is a slice type with a method.
type IDs []int

// Label shows that a value is still an IDs.
func (ids IDs) Label() string { return fmt.Sprintf("%d ids", len(ids)) }

// Evens returns a plain slice, even if s has a named slice type.
func Evens[E ~int](s []E) []E {
	var out []E
	for _, v := range s {
		if v%2 == 0 {
			out = append(out, v)
		}
	}
	return out
}

// EvensOf returns the same slice type that it got.
func EvensOf[S ~[]E, E ~int](s S) S {
	var out S
	for _, v := range s {
		if v%2 == 0 {
			out = append(out, v)
		}
	}
	return out
}

func keepTheType() {
	fmt.Println("\n== 7. keep the caller's type ==")
	ids := IDs{1, 2, 3, 4}
	fmt.Printf("%T %T\n", Evens(ids), EvensOf(ids))
	fmt.Println(EvensOf(ids).Label()) // Evens(ids).Label() doesn't compile
}

// List is a slice with methods.
type List[E any] []E

// Keep returns the values for which ok says yes.
func (l List[E]) Keep(ok func(E) bool) List[E] {
	var out List[E]
	for _, v := range l {
		if ok(v) {
			out = append(out, v)
		}
	}
	return out
}

// Map has a type parameter of its own: R is the type of the results.
func (l List[E]) Map[R any](f func(E) R) List[R] {
	out := make(List[R], len(l))
	for i, v := range l {
		out[i] = f(v)
	}
	return out
}

func genericMethods() {
	fmt.Println("\n== 8. generic methods ==")
	words := List[string]{"go", "rust", "python"}
	lengths := words.
		Keep(func(w string) bool { return w != "python" }).
		Map(func(w string) int { return len(w) })
	fmt.Printf("%T %v\n", lengths, lengths)

	toText := lengths.Map[string] // a method value, instantiated by hand
	fmt.Printf("%q\n", toText(strconv.Itoa))
}

// Shape is an ordinary interface.
type Shape interface{ Area() float64 }

// Square and Rect are Shapes.
type Square struct{ Side float64 }

// Rect is the second shape.
type Rect struct{ W, H float64 }

// Area returns the area of the square.
func (s Square) Area() float64 { return s.Side * s.Side }

// Area returns the area of the rectangle.
func (r Rect) Area() float64 { return r.W * r.H }

// AreaOf takes a mixed list.
func AreaOf(shapes []Shape) float64 {
	var total float64
	for _, s := range shapes {
		total += s.Area()
	}
	return total
}

// Biggest returns the type that it got, not a Shape.
func Biggest[T Shape](shapes []T) T {
	return slices.MaxFunc(shapes, func(a, b T) int { return cmp.Compare(a.Area(), b.Area()) })
}

func interfaceOrGeneric() {
	fmt.Println("\n== 9. interface or type parameter? ==")
	fmt.Println(AreaOf([]Shape{Square{2}, Rect{1, 3}}))
	best := Biggest([]Square{{2}, {5}, {3}})
	fmt.Println(best.Side) // best is a Square, so the field is there
	mixed := Biggest([]Shape{Square{2}, Rect{1, 3}})
	fmt.Printf("%T\n", mixed)
}
