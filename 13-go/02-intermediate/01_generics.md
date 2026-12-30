# Generics — write it once, keep the types

**13 · Go › Intermediate · Lesson 01** · ~75 min · Level: Core · Prerequisites: [Interfaces](../01-basics/07_interfaces.md), [Arrays, slices and maps](../01-basics/04_arrays_slices_and_maps.md), [Python type hints](../../01-python/02-intermediate/12_type_hints.ipynb), [Rust generics](../../09-rust/02-intermediate/01_generics.md) · updated: 2026-12-31

> **Run the example** (from `13-go/code`): `go run ./examples/i01...`
> **Check your exercises:** `go test ./exercises/i01...`, one exercise only: `go test ./exercises/i01... -run TestMaxBy` · solutions in `code/solutions/i01_generics/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Write functions and types with type parameters, and read the ones in `slices` and `maps`.
- Choose the smallest constraint that works: `any`, `comparable`, `cmp.Ordered`, a list of types, or methods.
- Explain what `~int` means and when a missing `~` hurts.
- Predict which type arguments Go works out by itself and which you must write.
- Use generic methods (new in Go 1.27) and name the two things they can't do.
- Decide between a type parameter, an interface and plain code.

## Big picture

In the basics you met two ways to write a function for several types. You could copy it for each type, or you could take an `any` and lose the help of the compiler. Generics are the third way: the function has a **type parameter**, a blank that is filled with a real type when somebody uses it.

Think of a form with the line "I, ______, have received ______." The form is written once. Each signed copy names one person and one thing, and mixing them up later isn't possible. `func Reverse[T any](s []T) []T` is such a form. If you pass a `[]string`, you get a `[]string` back, not "a slice of something".

You've already used generics without noticing: `slices.Sort`, `slices.Contains` and `maps.Keys` are generic functions. Go got them in version 1.18 (2022), so older code and older tutorials do without.

| Way | Written | Types checked | Mixed types in one list |
|---|---|---|---|
| copy per type | n times | at compile time | no |
| `any` | once | at run time, by assertions | yes |
| interface with methods | once | at compile time | yes |
| type parameter | once | at compile time | no |

## 1. One function for several types

```go
// Sum replaces both.
func Sum[T int | float64](s []T) T {
	var total T
	for _, v := range s {
		total += v
	}
	return total
}
```

```go
fmt.Println(SumInts([]int{1, 2, 3}), SumFloats([]float64{0.5, 0.25}))
fmt.Println(Sum([]int{1, 2, 3}), Sum([]float64{0.5, 0.25}))
```

```text
6 0.75
6 0.75
```

**What just happened:** the square brackets after the name declare the type parameter `T` and its **constraint** `int | float64`, "one of these two types". Inside the function, `T` is a type like any other: in the parameter list, as the result, and in `var total T`. The two calls filled the blank with `int` and with `float64`. `SumInts` and `SumFloats`, which do the same with two copies of the code, can go.

## 2. The constraint decides what you may do

A constraint has two sides. It limits what callers may pass, and it tells the function what it may do with a value.

```go
// Reverse needs nothing from T: it only moves values.
func Reverse[T any](s []T) []T {
// ...
// Count needs ==, so T must be comparable.
func Count[T comparable](s []T, want T) int {
// ...
// JoinAll needs a method, so the constraint is an ordinary interface.
func JoinAll[T fmt.Stringer](s []T) string {
```

```text
[c b a]
2
20.0 °C, 21.5 °C
```

| Constraint | Allows | Which types fit |
|---|---|---|
| `any` | storing and passing on, but no `==` | all |
| `comparable` | also `==` and `!=`, use as a map key | all that `==` works for; no slices, maps, functions |
| `int \| float64` | what **all** listed types can do, here `+` and `<` | exactly these |
| `cmp.Ordered` | also `<`, `>`, `+` | integers, floats, strings, and types made from them |
| an interface with methods | calling these methods | all that have them |

**What just happened:** the body of a generic function is checked once, against the constraint, before anybody calls it. Rust works like this too; C++ templates don't. So asking for too little gives an error in your function, not in the caller's code:

```console
invalid operation: operator + not defined on total (variable of type T constrained by any)
invalid operation: v == x (incomparable types in type set)
invalid operation: a > b (type parameter T cannot use operator >)
```

Start with `any` and go up only when the compiler asks for more.

One hole remains. The type `any` itself satisfies `comparable` (since Go 1.20), although it may hold a slice. If you call `Count` with a `[]any` that contains slices, `==` panics at run time, as in [basics lesson 07](../01-basics/07_interfaces.md).

## 3. The tilde and `cmp.Ordered`

`Celsius` is declared as `type Celsius float64`. Is it a `float64`? For Go it isn't, and `Sum` rejects it:

```console
Celsius does not satisfy int | float64 (possibly missing ~ for float64 in int | float64)
```

The `~` means "and every type whose underlying type is this one":

```go
// Number allows all types whose underlying type is in the list.
type Number interface {
	~int | ~int64 | ~float64
}
```

```go
week := []Celsius{19, 21.5, 20}
fmt.Println(Total(week)) // Sum(week) doesn't compile
fmt.Println(Largest(week), Largest([]string{"fig", "pear", "apple"}))
```

```text
60.5 °C
21.5 °C pear
```

**What just happened:** `Total[T Number]` accepted the temperatures and returned a `Celsius`, so its `String` method printed the unit. `Number` is an interface, but one with a list of types instead of methods. You can use it only as a constraint. As the type of a variable it gives `cannot use type Number outside a type constraint: interface contains type constraints`.

For "anything that can be sorted" you needn't write a list. The package `cmp` has `cmp.Ordered`, and `Largest` uses it. In your own lists, write the `~` unless you have a reason not to.

## 4. Type inference

You rarely write the type argument, because Go works it out from the arguments:

```go
nums, err := ParseAll([]string{"3", "4"}, strconv.Atoi) // T is int, because Atoi returns an int
fmt.Println(nums, err)
flags, err := ParseAll([]string{"true", "maybe"}, strconv.ParseBool)
fmt.Println(flags, err)

fmt.Printf("%T\n", Convert[float64](nums)) // To is written, From is inferred
largest := Largest[int]                   // without a call there's nothing to infer from
fmt.Println(largest(nums))
```

```text
[3 4] <nil>
[] strconv.ParseBool: parsing "maybe": invalid syntax
[]float64
4
```

**What just happened:** `ParseAll[T any](texts []string, parse func(string) (T, error))` got its `T` from the function we passed. `Convert[To, From Number](s []From) []To` is different: `To` appears only in the result, and Go doesn't look at what you do with the result. So you have to write it. The rest, `From`, may stay out. That's why `To` comes first in the list.

```console
in call to Convert, cannot infer To (declared at b/main.go:10:14)
```

Rust would accept `let v: Vec<f64> = convert(&nums);` because it also infers from the place where the result goes. Go doesn't.

## 5. Generic types

Types can have type parameters too:

```go
// Stack is a generic type. Stack[int] and Stack[string] are different types.
type Stack[T any] struct {
	items []T
}

// Push puts v on top.
func (s *Stack[T]) Push(v T) { s.items = append(s.items, v) }
```

```go
var s Stack[string] // the zero value is an empty stack
s.Push("a")
s.Push("b")
v, ok := s.Pop()
fmt.Println(v, ok, s.Len())

p := Pair[string, int]{"tea", 4} // Pair{"tea", 4} doesn't compile
fmt.Printf("%T %+v\n", p, p)
```

```text
b true 1
main.Pair[string,int] {First:tea Second:4}
```

**What just happened:** the receiver repeats the name of the type parameter, `*Stack[T]`, but not its constraint. A `Stack[string]` accepts only strings, and `Pop` returns a string without an assertion.

For types there's no inference. `Pair{"tea", 4}` gives `cannot use generic type Pair[A, B any] without instantiation`. If that gets in the way, write a constructor function such as `NewPair(a, b)`. For functions the inference works.

## 6. The zero value of `T`

What should `Pop` return if the stack is empty? `nil` doesn't work (`cannot use nil as T value in return statement`), because `T` may be an `int`. Declare a variable and return it:

```go
if len(s.items) == 0 {
	var zero T
	return zero, false
}
```

`*new(T)` is the same in one expression. The example uses it in `First`, with an `int` and with a pointer:

```text
0 no match
<nil> no match
```

**What just happened:** the zero value fits every type: 0 for `int`, `nil` for a pointer. But 0 could also be a real value. That's why such functions return a second result, a `bool` or an `error`. This is Go's `Option<T>`.

## 7. Keep the caller's type

`type IDs []int` has a method `Label`. Here are two versions of a filter:

```go
func Evens[E ~int](s []E) []E {
// ...
func EvensOf[S ~[]E, E ~int](s S) S {
```

```go
ids := IDs{1, 2, 3, 4}
fmt.Printf("%T %T\n", Evens(ids), EvensOf(ids))
fmt.Println(EvensOf(ids).Label()) // Evens(ids).Label() doesn't compile
```

```text
[]int main.IDs
2 ids
```

**What just happened:** `Evens` says "a slice of `E` goes in, a slice of `E` comes out", and the name `IDs` is lost on the way. `EvensOf` has a second type parameter `S` for the slice type itself. Read `S ~[]E` as "`S` is some type made from a slice of `E`". Go infers both.

This looks strange at first, but you'll see it all over the standard library: `func Clone[S ~[]E, E any](s S) S`. Use it when a function returns the slice type it was given.

## 8. Generic methods

Until Go 1.26, a method could use only the type parameters of its type. A `Map` that turns a `List[string]` into a `List[int]` had to be a function. Since **Go 1.27**, a method can have type parameters of its own:

```go
// Map has a type parameter of its own: R is the type of the results.
func (l List[E]) Map[R any](f func(E) R) List[R] {
	out := make(List[R], len(l))
	for i, v := range l {
		out[i] = f(v)
	}
	return out
}
```

```go
words := List[string]{"go", "rust", "python"}
lengths := words.
	Keep(func(w string) bool { return w != "python" }).
	Map(func(w string) int { return len(w) })
fmt.Printf("%T %v\n", lengths, lengths)

toText := lengths.Map[string] // a method value, instantiated by hand
fmt.Printf("%q\n", toText(strconv.Itoa))
```

```text
main.List[int] [2 4]
["2" "4"]
```

**What just happened:** the steps read from left to right, as in a Rust iterator chain. With functions you'd write `Map(Keep(words, …), …)` and read from the inside out. `R` was inferred from the function that we passed.

Two limits come with it:

1. **An interface can't ask for a generic method.** `Map[R any](…)` inside an interface gives `interface method must have no type parameters`.
2. **A generic method never satisfies an interface**, even if it would fit for one type:

```console
cannot use List{} (value of slice type List) as Shower value in variable declaration: List does not implement Shower (wrong type for method Show)
		have Show[T any](T) string
		want Show(int) string
```

The reason is the cost. A call through an interface needs finished code to jump to, and for a generic method the compiler can't know in advance for which types that code will be needed. The Go team explains it in [Generic Methods](https://go.dev/blog/generic-methods). A generic method is a way to **organise** code around a type, not a new kind of polymorphism.

## 9. What does it cost?

Rust makes a copy of a generic function for every type that uses it (monomorphisation). Go copies less. It makes one copy per **GC shape**, which is how a type looks to the garbage collector. Types with the same underlying type share a shape, and all pointers share one. A hidden extra argument, the *dictionary*, tells the shared code which type it's working for ([design document](https://go.googlesource.com/proposal/+/master/design/generics-implementation-dictionaries-go1.18.md)).

You can see it in the binary. This program calls `Last[T any]` with six types: `int`, `float64`, `Celsius`, `string`, `*A` and `*B`.

```console
$ go build -o s.bin ./s && go tool nm s.bin | grep 'main\.Last'
  49a100 T main.Last[go.shape.*uint8]
  49a160 T main.Last[go.shape.float64]
  49a180 T main.Last[go.shape.int]
  49a120 T main.Last[go.shape.string]
```

```mermaid
flowchart LR
    I["int"] --> SI["code for shape int"]
    F["float64"] --> SF["code for shape float64"]
    C["Celsius"] --> SF
    S["string"] --> SS["code for shape string"]
    A["*A"] --> SP["code for shape pointer"]
    B["*B"] --> SP
```

**Reading the diagram:** six types, four copies. `Celsius` uses the code of `float64`, and both pointer types use the same code. For numbers this is as good as writing the function by hand. But if you call a **method** on a `T` that is a pointer, the shared code must first look the method up in the dictionary, and that costs about what a call through an interface costs. So don't turn an interface into a type parameter in the hope of more speed. Measure first ([lesson 06](06_testing_benchmarks_and_fuzzing.md) of this section).

## 10. Interface or type parameter?

```go
// AreaOf takes a mixed list.
func AreaOf(shapes []Shape) float64 {
// ...
// Biggest returns the type that it got, not a Shape.
func Biggest[T Shape](shapes []T) T {
```

```go
fmt.Println(AreaOf([]Shape{Square{2}, Rect{1, 3}}))
best := Biggest([]Square{{2}, {5}, {3}})
fmt.Println(best.Side) // best is a Square, so the field is there
mixed := Biggest([]Shape{Square{2}, Rect{1, 3}})
fmt.Printf("%T\n", mixed)
```

```text
7
5
main.Square
```

**What just happened:** `AreaOf` only calls `Area`, and its list mixes squares and rectangles. An interface is exactly right. `Biggest` returns one of its inputs. With `[]Shape` as the parameter, the caller would get a `Shape` and lose the field `Side`. The type parameter keeps the connection between input and output.

That's the best test question: **does the same type appear more than once in the signature?** `func Print[T fmt.Stringer](v T)` uses `T` only once. `func Print(v fmt.Stringer)` says the same and is easier to read.

## From Python and Rust

| Task | Python | Rust | Go |
|---|---|---|---|
| generic function | `def last[T](s: list[T]) -> T` | `fn last<T>(s: &[T]) -> &T` | `func Last[T any](s []T) T` |
| needs `==` | not checked | `T: PartialEq` | `T comparable` |
| needs `<` | a `Protocol` with `__lt__` | `T: PartialOrd` | `T cmp.Ordered` |
| needs a method | `T: Shape` with a `Protocol` | `T: Shape` | `T Shape` |
| one of several types | `T: (int, float)` | – (a trait for each) | `T int \| float64` |
| two bounds | an own `Protocol` | `T: A + B` | `interface{ A; B }` |
| write the type argument | – | `parse::<i32>()` | `Convert[float64](s)` |
| generic type | `class Stack[T]` | `struct Stack<T>` | `type Stack[T any] struct` |
| generic method | yes | yes | yes, since 1.27 |
| … in an interface or trait | yes | yes, but not with `dyn` | no |
| nothing found | `None` | `None` in an `Option<T>` | zero value and `false` |
| who checks | a type checker, if you run one | the compiler | the compiler |

**The shift from Python.** A Python function is generic by accident: anything goes, until a line fails. The hints with `[T]` (Python 3.12) are ignored at run time. In Go the type parameter is part of the program. You must say in advance what you need from `T`, and in return the function can't fail with a type error later.

**The shift from Rust.** The idea is the same, but the toolbox is smaller. There are no associated types, no `where`, no implementations for only some `T` (`impl Stack<i32>`), no default type arguments, and no way to write "a trait with a generic method". Operators can't be overloaded, so `+` works only with lists of built-in types. In exchange, signatures stay short. And you miss `Option<T>` more than anything else.

## Visualize it

Before you write a type parameter, take this path:

```mermaid
flowchart TD
    A["The same code for<br/>more than one type?"] -- "no" --> P["plain function,<br/>concrete types"]
    A -- "yes" --> B{"Do you only call<br/>methods on the value?"}
    B -- "yes" --> C{"Must the exact type<br/>come back out?"}
    C -- "no" --> I["interface"]
    C -- "yes" --> G["type parameter with the<br/>interface as constraint"]
    B -- "no, I store, compare<br/>or calculate" --> T["type parameter with any,<br/>comparable or cmp.Ordered"]
```

**Reading the diagram:** the first box is the most important one. With one type there's no reason for generics, even if a second type "might come some day". Adding a type parameter later is easy, because most callers don't write type arguments and don't notice.

## Common mistakes

- **Writing `T any` and then using `==` or `<`.** → `comparable` or `cmp.Ordered`.
- **Leaving out the `~`.** Your function works with `float64` and rejects `time.Duration` or `Celsius`. → `~int64 | ~float64`.
- **Returning `nil` for "nothing".** → `var zero T; return zero, false`.
- **Using a `switch` on the type of a `T`.** It needs a detour through `any(v)`, and it says that your code isn't generic at all. → Separate functions or an interface.
- **Reading a field through `T`.** `p.First undefined (type T has no field or method First)`, even if every allowed type has the field. → Pass a function that reads it, such as `key func(T) K`.
- **Writing `func Handle[T io.Reader](r T)`.** → Take an `io.Reader`.
- **Expecting a generic method to satisfy an interface.** → Write a normal method that calls the generic one with a fixed type.
- **Building `Map`/`Filter` chains for everything.** Every step allocates a slice. A `for` loop is often shorter in Go. → Chains for reuse, loops for single use. The next lesson has lazy chains.

## Interview corner

**Q1. What does `~` mean in a constraint?**

<details><summary>Answer</summary>

`~int` stands for all types whose underlying type is `int`: `int` itself and types such as `type ID int`. Without the tilde only `int` is allowed. Library functions should nearly always use it, so that they work with the user's named types.
</details>

**Q2. What is the difference between `any`, `comparable` and `cmp.Ordered`?**

<details><summary>Answer</summary>

They allow more and more operations on fewer and fewer types. `any` lets you store and pass values. `comparable` adds `==` and `!=`, which map keys need. `cmp.Ordered` adds `<` and `>` and fits integers, floats, strings and types made from them. A struct can be comparable, but it's never ordered. For structs, pass a comparison function, as `slices.SortFunc` does.
</details>

**Q3. When would you use an interface and when a type parameter?**

<details><summary>Answer</summary>

An interface if the code only calls methods, or if one list has to hold different types. A type parameter if types in the signature belong together ("the result has the type of the input"), for containers, and for functions on slices and maps of any element type. If the type parameter appears only once in the signature, an interface is usually the better choice.
</details>

**Q4. How does Go implement generics, compared with Rust?**

<details><summary>Answer</summary>

Rust creates one copy of the machine code per type. Go creates one copy per GC shape: types with the same underlying type share code, and all pointer types share one version. A dictionary, passed as a hidden argument, contains what differs between the types. That keeps binaries and build times small, and the price is an indirect call when shared code calls a method of `T`.
</details>

**Q5. Why can't an interface in Go have generic methods, although methods can be generic since 1.27?**

<details><summary>Answer</summary>

A value in an interface could come from any package, and the caller could use any type argument. The compiler builds packages separately and can't know which versions of the method are needed. It would have to create code at run time or box all values and pay for it. The Go team decided to allow generic methods only for concrete types, where the call is known at compile time. As a consequence, a generic method doesn't satisfy an interface either.
</details>

**Q6. Why does `slices.Clone` have the signature `[S ~[]E, E any](s S) S` and not `[E any](s []E) []E`?**

<details><summary>Answer</summary>

To keep the caller's type. With the simple version, cloning a value of `type IDs []int` returns a plain `[]int` without the methods of `IDs`. With `S`, the result has type `IDs`. `E` is needed to describe the element, and Go infers it from `S`.
</details>

**Q7. Can `comparable` still lead to a panic?**

<details><summary>Answer</summary>

Yes. Since Go 1.20, interface types such as `any` satisfy `comparable`. If two such values hold slices, `==` panics with "comparing uncomparable type []int". With concrete types it can't happen, because the compiler rejects a slice as the type argument.
</details>

## Exercises

Open `code/exercises/i01_generics/exercises.go` and fill in the functions. The tests are in the file next to it. All of them fail at the start.

### Exercise 1 — the last value (easy)

`Last(s)` returns the last value and `true`, or the zero value and `false` if `s` is empty.

<details><summary>Solution</summary>

```go
func Last[T any](s []T) (T, bool) {
	if len(s) == 0 {
		var zero T
		return zero, false
	}
	return s[len(s)-1], true
}
```
`any` is enough, because the function only moves a value.
</details>

### Exercise 2 — the largest by a key (easy)

`MaxBy(s, key)` is Python's `max(s, key=…)`. If two keys are equal, the first value wins. Don't start with a "smallest possible" key. The test with negative numbers shows why.

<details><summary>Solution</summary>

```go
func MaxBy[T any, K cmp.Ordered](s []T, key func(T) K) (T, bool) {
	if len(s) == 0 {
		var zero T
		return zero, false
	}
	best, bestKey := s[0], key(s[0])
	for _, v := range s[1:] {
		if k := key(v); k > bestKey {
			best, bestKey = v, k
		}
	}
	return best, true
}
```
The zero value of `K` isn't the smallest key, so the search must start with the first element. Only the key needs an order. `T` itself can be any struct.
</details>

### Exercise 3 — group by a key (easy)

`GroupBy(s, key)` collects the values with the same key in one slice each. Which constraint does the key of a map need?

<details><summary>Solution</summary>

```go
func GroupBy[T any, K comparable](s []T, key func(T) K) map[K][]T {
	groups := map[K][]T{}
	for _, v := range s {
		k := key(v)
		groups[k] = append(groups[k], v)
	}
	return groups
}
```
`map[K]…` compiles only if `K` is `comparable`. Both type arguments are inferred, `K` from the result of the function you pass.
</details>

### Exercise 4 — a set (medium)

`Set[T]` is a map with empty structs. Write `NewSet`, `Has` and `Intersect`. `Has` must also work on the zero value of the type.

<details><summary>Solution</summary>

```go
func NewSet[T comparable](values ...T) Set[T] {
	s := make(Set[T], len(values))
	for _, v := range values {
		s[v] = struct{}{}
	}
	return s
}

// Has reports whether v is in the set.
func (s Set[T]) Has(v T) bool {
	_, ok := s[v]
	return ok
}

// Intersect returns a new set with the values that are in both sets.
func (s Set[T]) Intersect(other Set[T]) Set[T] {
	out := Set[T]{}
	for v := range s {
		if other.Has(v) {
			out[v] = struct{}{}
		}
	}
	return out
}
```
Reading a nil map is fine, so `Has` needs no special case. `NewSet(1, 2, 3)` infers `T`, while the literal `Set[int]{}` can't.
</details>

### Exercise 5 — repair the signature (medium)

`Unique` works, but `Unique(tags{…})` returns a `[]string` and not a `tags`. Change the signature so that the type survives. The body needs one small change too.

<details><summary>Solution</summary>

```go
func Unique[S ~[]E, E comparable](s S) S {
	var out S
```
Everything else stays. Callers don't change either, because `S` and `E` are inferred.
</details>

### Exercise 6 — settings with types (hard)

`Settings` holds values of any type. Write the generic method `Get[T](name)`, so that `s.Get[int]("port")` returns an `int`. A missing name gives an error that wraps `ErrMissing`. A value of another type gives an error that names both types.

<details><summary>Solution</summary>

```go
func (s *Settings) Get[T any](name string) (T, error) {
	var zero T
	v, ok := s.values[name]
	if !ok {
		return zero, fmt.Errorf("setting %q: %w", name, ErrMissing)
	}
	t, ok := v.(T)
	if !ok {
		return zero, fmt.Errorf("setting %q is a %T, not a %T", name, v, zero)
	}
	return t, nil
}
```
`v.(T)` is allowed because `v` is an `any`. The `any` stays inside, and callers get real types. `Settings` itself isn't generic, only the method is, and `T` appears only in the result. So the caller always writes it, like `parse::<i32>()` in Rust. One detail: if `T` is an interface, `%T` of the zero value prints `<nil>`. `reflect.TypeFor[T]()` would print the right name.
</details>

## Recap

- `func F[T C](…)`: `T` is a type parameter, `C` its constraint. The constraint limits the callers and gives rights to the body.
- `any` to store, `comparable` for `==`, `cmp.Ordered` for `<`, a list with `~` for arithmetic, an interface for methods.
- `~int` includes all types made from `int`.
- Go infers type arguments from the arguments of a call, never from the result.
- `var zero T` is the empty answer; return a `bool` or an `error` with it.
- `[S ~[]E, E any]` keeps the caller's slice type.
- Since 1.27 methods can be generic, but interfaces can't ask for them and generic methods can't satisfy interfaces.
- Use generics when the same type appears more than once in the signature. If you only call methods, take an interface.

## Go deeper

- [Tutorial: Getting started with generics](https://go.dev/doc/tutorial/generics) — the official first steps, half an hour.
- [When To Use Generics](https://go.dev/blog/when-generics) — the guidelines behind section 10.
- [Generic Methods](https://go.dev/blog/generic-methods) — what 1.27 added, and why interfaces are left out.
- [Deconstructing Type Parameters](https://go.dev/blog/deconstructing-type-parameters) — why `slices.Clone` looks the way it does.
- [All your comparable types](https://go.dev/blog/comparable) — the story behind `any` and `comparable`.
- [Go 1.18 Implementation of Generics via Dictionaries and Gcshape Stenciling](https://go.googlesource.com/proposal/+/master/design/generics-implementation-dictionaries-go1.18.md) — how the compiler does it.
- [Package cmp](https://pkg.go.dev/cmp) and the signatures in [package slices](https://pkg.go.dev/slices) — good reading practice after this lesson.

**Next:** [lesson 02 — Closures and iterators](02_closures_and_iterators.md).
