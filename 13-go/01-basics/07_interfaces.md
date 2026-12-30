# Interfaces — ask for behaviour, not for a type

**13 · Go › Basics · Lesson 07** · ~75 min · Level: Core · Prerequisites: [Structs, methods and pointers](06_structs_methods_and_pointers.md), [Python type hints](../../01-python/02-intermediate/12_type_hints.ipynb) (`Protocol`), [Rust traits](../../09-rust/02-intermediate/02_traits.md) · updated: 2026-12-30

> **Run the example** (from `13-go/code`): `go run ./examples/b07...`
> **Check your exercises:** `go test ./exercises/b07...`, one exercise only: `go test ./exercises/b07... -run TestDescribe` · solutions in `code/solutions/b07_interfaces/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Define an interface and satisfy it without naming it.
- Use the two most common interfaces of the standard library, `fmt.Stringer` and `io.Writer`.
- Draw an interface value as a pair of type and value, and use that picture to predict `==`.
- Get the concrete type back with type assertions and type switches.
- Explain why a function that "returns nil" may give you an error that isn't nil, and avoid it.
- Compare Go interfaces with Python's `Protocol` and with Rust traits.

## Big picture

An interface is a list of methods. Every type that has these methods fits, and nobody has to write that down.

Think of a wall socket. It doesn't ask whether you bring a lamp or a phone charger. It asks for a plug of the right shape. The maker of the lamp doesn't register with the electricity company either. An interface is the shape of the plug.

Go uses this for nearly everything that should be replaceable: files and network connections (`io.Reader`, `io.Writer`), errors (`error` is an interface with one method), HTTP handlers, and fake databases in tests.

| Question | Python | Rust | Go |
|---|---|---|---|
| Must a type say that it fits? | no | yes, `impl Shape for Circle` | no |
| Who checks it, and when? | nobody, or a type checker if you use `Protocol` | the compiler | the compiler |

So Go is in the middle: as relaxed as duck typing when you write the type, as strict as Rust when you use it.

## 1. Satisfied without saying so

```go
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
```

```go
shapes := []Shape{Circle{R: 1}, Square{Side: 2}}
fmt.Printf("%.2f\n", total(shapes))
fmt.Println(Circle{R: 1}, Square{Side: 2}) // Square has a String method
```

```text
7.14
{1} 2x2 square
```

**What just happened:** `total` adds up `s.Area()` for a list of shapes, and it knows neither circles nor squares. `Println` printed the square differently, because `Square` has a method `String() string`. The package `fmt` checks every value for exactly this method. It's Go's `__str__`, and the interface is called `fmt.Stringer`.

If a method is missing or has a different signature, the compiler tells you where you **use** the type as a `Shape`:

```console
cannot use Line{} (value of struct type Line) as Shape value in variable declaration: Line does not implement Shape (wrong type for method Area)
		have Area() int
		want Area() float64
```

Through a `Shape` you can reach only the methods of the interface. `s.Side` gives `s.Side undefined (type Shape has no field or method Side)`, even if there's a square inside.

## 2. Small interfaces

The most useful interfaces have one method. `io.Writer` is the best example:

```go sketch
type Writer interface {
	Write(p []byte) (n int, err error)
}
```

`fmt.Fprintf` writes into anything that has this method:

```go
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
```

```go
report(os.Stdout, "Ada", 42) // the terminal

var text strings.Builder // a string in memory
report(&text, "Bob", 7)
fmt.Printf("%q\n", text.String())

var counter ByteCounter // our own type
report(&counter, "Cleo", 100)
fmt.Println(counter.N, "bytes")
```

```text
Ada has 42 points
"Bob has 7 points\n"
20 bytes
```

**What just happened:** one function wrote to the terminal, into a string and into our own counter. The authors of `fmt` never heard of `ByteCounter`. It would work in the same way with a file, a network connection or a compressor. And `report` is easy to test, because a test can pass a `strings.Builder` and look at the result.

The fewer methods an interface has, the more types fit. If you need two abilities, combine small interfaces. The standard library does this with `io.ReadWriter`, which embeds `Reader` and `Writer`. Interfaces with one method usually have the name of the method plus "er": `Reader`, `Closer`, `Stringer`.

**Who defines the interface?** In Go, usually the package that **uses** it. If your report function needs only `Load(key)`, declare an interface with only `Load` next to that function, even if the database type has thirty methods. The rule behind it is "accept interfaces, return structs": ask for as little as possible and give back the concrete type. Lesson 09 of the intermediate section works with it.

## 3. An interface value is a type and a value

What is in the variable `s` after `var s Shape = Square{Side: 2}`? Two words: which type is inside, and where the value is.

```go
func show(s Shape) {
	fmt.Printf("type %T, value %v, nil: %t\n", s, s, s == nil)
}
```

```go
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
```

```text
type <nil>, value <nil>, nil: true
type main.Square, value 2x2 square, nil: false
type main.Circle, value {1}, nil: false
{1} true
```

```mermaid
flowchart LR
    S["s, a variable of type Shape<br/>word 1: type and methods<br/>word 2: value"]
    S -->|"word 1"| T["type Square<br/>Area: code of Square.Area"]
    S -->|"word 2"| V["the value<br/>Side = 2"]
```

**What just happened:**

- The variable keeps its type `Shape` all the time. The type **inside** changes with each assignment. `%T` shows it.
- A call `s.Area()` looks up the method in word 1 and passes word 2 as the receiver. This is a lookup at run time, like `dyn Trait` in Rust.
- An assignment copies the value, as always in Go. The change to `c.R` didn't reach `s`. If you want to share, put a pointer into the interface.
- `==` compares both parts: same type and same value.
- The zero value of an interface is `nil`: no type, no value. Calling a method on it panics with the same message as a nil pointer.

## 4. The method set decides

[Lesson 06](06_structs_methods_and_pointers.md) had a table: `T` has the methods with a value receiver, `*T` has all of them. Here it matters.

```go
// Resize needs a pointer receiver, because it changes the box.
func (b *Box) Resize(factor float64) {
	b.W *= factor
	b.H *= factor
}
```

```go
b := Box{W: 2, H: 3}
var r Resizer = &b // Resizer = b doesn't compile
r.Resize(10)
fmt.Println(b)
```

```text
{20 30}
```

With `Box{}` instead of a pointer:

```console
cannot use Box{} (value of struct type Box) as Resizer value in variable declaration: Box does not implement Resizer (method Resize has pointer receiver)
```

**What just happened:** `*Box` has the method `Resize`, `Box` doesn't. A direct call `b.Resize(10)` works because Go inserts the `&`. For an interface it doesn't do that, and for a good reason: the interface would hold a copy, `Resize` would change the copy, and you'd wonder why `b` stays small. So when you see "has pointer receiver", pass `&b`.

## 5. Type assertions

A type assertion takes the concrete value out again: `s.(Square)` means "there's a Square inside, give it to me".

```go
var s Shape = Square{Side: 3}

sq := s.(Square) // the caller is sure
fmt.Println(sq.Side)

c, ok := s.(Circle) // the caller asks
fmt.Println(c, ok)

if str, ok := s.(fmt.Stringer); ok { // does it have more methods?
	fmt.Println("as text:", str.String())
}
```

```text
3
{0} false
as text: 3x3 square
panic: interface conversion: main.Shape is main.Square, not main.Circle
```

**What just happened:** with one result, a wrong guess panics. That's the last line, from `s.(Circle)`. With two results you get the zero value and `false`, the same "comma ok" as for maps.

The third form asks for another **interface**: does the value inside also have a `String` method? The standard library uses this a lot. `io.Copy`, for example, checks whether the source knows a faster way to write itself.

An assertion isn't a conversion. `any(3).(float64)` panics; it doesn't turn 3 into 3.0.

## 6. Type switches

For more than two cases there's a `switch` over the type:

```go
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
```

```text
nothing
int, doubled 42
text tea
text milk
Stringer 2x2 square
something else: float64
```

**What just happened:** in each case `x` has the type of that case, so `x*2` is allowed under `case int`. If a case lists two types, `x` keeps the type of `v`. Go tries the cases from top to bottom and takes the first that fits, so put special types before general interfaces.

It looks like `match` on a Rust enum, with one important difference. The compiler doesn't know all possible types, so it can't tell you that a case is missing. Always write a `default`.

## 7. `any`

`any` is another name for `interface{}`, the interface without methods. Every value fits. You need it where the type is really unknown: `fmt.Println`, JSON of unknown shape.

```go
var a, b any = 1, 1.0
fmt.Println(a == b, a == 1) // int against float64, int against int

defer func() { fmt.Println("panic:", recover()) }()
a, b = []int{1}, []int{1}
fmt.Println(a == b)
```

```text
false true
panic: runtime error: comparing uncomparable type []int
```

**What just happened:** 1 and 1.0 are different, because their types differ. For slices the compiler couldn't help, since it saw only `any`, and the comparison panicked at run time.

You can do almost nothing with an `any` until you have taken the type out: `x + 1` doesn't compile (`mismatched types any and untyped int`). So `any` isn't Go's way to write Python. If a function should work for several types and return the same type, use generics (lesson 01 of the intermediate section).

A `[]Square` isn't a `[]Shape` and a `[]string` isn't a `[]any`. The memory looks different: an interface has two words per element. Write a loop that fills a new slice.

## 8. The nil trap

This function looks correct:

```go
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
```

```go
good, bad := check(30), checkWrong(30)
// ...
fmt.Println(good == nil, bad == nil)
fmt.Println("the error is:", bad)
fmt.Printf("%T %T\n", good, bad)
```

```text
true false
the error is: <nil>
<nil> *main.AgeError
```

**What just happened:** 30 is a fine age, and `problem` stayed nil. But `return problem` packed that nil **pointer** into an `error`. The result has a type (`*main.AgeError`) and a value (nil). An interface is equal to `nil` only if both parts are empty. So the caller's `if err != nil` is true, although nothing went wrong. The printed text `<nil>` makes it worse, because the log seems to say that all is well.

Two rules keep you out of the trap:

1. Return the word `nil` when there's no error. Don't return a pointer variable that happens to be nil.
2. Let functions return `error`, never `*AgeError`.

`go vet` doesn't report this function. `staticcheck` does, at the place of the comparison:

```console
main.go:21:14: this comparison is never true (SA4023)
	main.go:20:9: the lhs of the comparison is the 1st return value of this function call
	main.go:9:6: example.com/e06/trap.checkWrong never returns a nil interface value
```

## 9. Let the compiler check it early

Because a type never says which interfaces it fits, a typing mistake in a method name shows up only where the type is used, perhaps in another package. One line moves the check next to the type:

```go
// These lines cost nothing at run time. They fail to compile if a method is missing.
var (
	_ io.Writer = (*ByteCounter)(nil)
	_ Shape     = Circle{}
)
```

`(*ByteCounter)(nil)` is a nil pointer of type `*ByteCounter`, so nothing is created. The name `_` throws the variable away. What remains is the question "does it fit?". The line is also good documentation. You don't need it if the package uses the type as that interface anyway.

## From Python and Rust

| Question | Python | Rust | Go |
|---|---|---|---|
| Describe behaviour | `class Shape(Protocol)` | `trait Shape` | `type Shape interface` |
| Say that a type fits | not needed | `impl Shape for Circle` | not needed |
| Accept any shape | `def f(s: Shape)` | `fn f(s: &dyn Shape)` | `func f(s Shape)` |
| The same, decided at compile time | – | `fn f<T: Shape>(s: &T)` | `func f[T Shape](s T)`, see generics |
| Method with a default body | yes, in a base class | yes, in the trait | no |
| Text for printing | `__str__` | `impl Display` | `String() string` |
| Ask for the concrete type | `isinstance(s, Circle)` | `match` on an enum, rarely `Any` | `c, ok := s.(Circle)` |
| Anything at all | `Any`, `object` | `Box<dyn Any>` | `any` |
| Add behaviour to a foreign type | patching at run time | your trait on their type | no, wrap it in a type of your own |

**The shift from Python.** You already think in duck typing. Go does the same, but the compiler looks at the duck first. An interface matches a `Protocol` almost one to one, only that Go really refuses to build the program. New is the habit of keeping interfaces tiny, and of remembering that an interface which holds a nil pointer isn't `None`.

**The shift from Rust.** A Go interface value is a `dyn Trait` pointer: two words, one for the data and one for the method table. Go writes it without `dyn` and without `Box`, so the cost is easy to overlook: the value may move to the heap, and the call usually can't be inlined. You lose default methods, associated types and exhaustive `match`. You gain that a type can satisfy an interface that was written years later, in a package that knows nothing about it. There's no orphan rule, because there's no `impl`.

## Visualize it

The nil trap is easy to see once you draw the two words. Here are the three states of an `error`:

```mermaid
flowchart TD
    subgraph A["return nil"]
        A1["type: empty<br/>value: empty"]
    end
    subgraph B["return problem, a nil pointer"]
        B1["type: *AgeError<br/>value: nil"]
    end
    subgraph C["return &AgeError{...}"]
        C1["type: *AgeError<br/>value: address of the struct"]
    end
    A1 --> R1["err == nil is true"]
    B1 --> R2["err == nil is FALSE<br/>although nothing is wrong"]
    C1 --> R3["err == nil is false<br/>a real error"]
```

**Reading the diagram:** `err == nil` asks whether **both** words are empty. In the middle box, word 1 is filled. The comparison never looks at the kind of value in word 2.

## Common mistakes

- **Returning a typed nil pointer as an interface.** → Return the word `nil`, and use `error` as the result type.
- **Passing a value where the methods have pointer receivers.** You get "has pointer receiver". → Pass `&x`.
- **Writing a large interface first and one type for it.** That's a habit from Java. → Write the type first. Add an interface when a second type or a test needs it.
- **Defining the interface next to the implementation.** Then every user depends on all its methods. → Define a small one where you use it.
- **Using an assertion without `ok`** on data from outside. → Use the two-value form or a type switch with `default`.
- **Using a pointer to an interface**, such as `*io.Writer`. An interface already holds a reference if you put a pointer in. → Take `io.Writer`.
- **Calling `fmt.Sprintf("%v", m)` inside `m.String()`.** It calls `String` again, forever. → Convert first: `int(m)`. Exercise 1 is a good place to meet this.
- **Using `any` to save work.** The compiler can't help you any more. → A concrete type, a small interface or generics.

## Interview corner

**Q1. How does a type implement an interface in Go?**

<details><summary>Answer</summary>

By having all methods of the interface with the same signatures. There's no `implements` keyword. The compiler checks it where a value is assigned or passed as the interface. This allows you to define an interface later, in the package that uses it, and types from other packages fit without a change.
</details>

**Q2. What is stored in an interface value?**

<details><summary>Answer</summary>

Two words: a description of the concrete type (with the table of its methods) and a pointer to the value. The zero value has both empty and equals `nil`. Two interface values are equal if types and values are equal. If the type can't be compared, `==` panics.
</details>

**Q3. A function returns a nil `*MyError` as `error`. Why is `err != nil` true?**

<details><summary>Answer</summary>

The conversion to `error` stores the type `*MyError` next to the nil pointer. The interface has a type inside, so it isn't nil. Fix: declare the result as `error` and return a literal `nil` in the good case. Never keep "maybe an error" in a variable of a concrete pointer type.
</details>

**Q4. `T` has a method with a pointer receiver. Why can `*T` be used as the interface, but `T` can't?**

<details><summary>Answer</summary>

The method set of `T` contains only methods with value receivers. An interface holds a copy of the value, and that copy has no address that the method could use. If Go took the address of the copy, changes would be lost silently. So the compiler refuses.
</details>

**Q5. What does "accept interfaces, return structs" mean?**

<details><summary>Answer</summary>

Parameters should ask for the smallest interface that the function needs, so that callers can pass files, buffers or fakes. Results should be concrete types, so that callers can use all methods, and you can add more later without breaking an interface. It's a guideline: `error` is always returned as an interface, and a function that hides several implementations may return one too.
</details>

**Q6. Compare Go interfaces with Rust traits.**

<details><summary>Answer</summary>

Traits need an explicit `impl`, may have default methods and associated types, and are normally resolved at compile time through generics; `dyn Trait` is the dynamic form. Go interfaces are satisfied implicitly, contain only method signatures (plus type lists for generic constraints), and calls through them are always dynamic. Go is more flexible for types that you don't own. Rust checks more and can inline.
</details>

## Exercises

Open `code/exercises/b07_interfaces/exercises.go`. All tests fail at the start.

### Exercise 1 — money that prints itself (easy)

`Money` is an amount in cents. Give it the right method, so that `fmt.Println(Money(1250))` prints `€12.50` and `Money(-5)` prints `-€0.05`. (`TestMoney`)

<details><summary>Solution</summary>

```go
// String makes Money a fmt.Stringer.
func (m Money) String() string {
	sign := ""
	if m < 0 {
		sign, m = "-", -m
	}
	return fmt.Sprintf("%s€%d.%02d", sign, int(m)/100, int(m)%100)
}
```
The value receiver matters: with `(m *Money)`, `fmt.Println(Money(5))` wouldn't find the method. The sign needs its own step, because `-5/100` is 0 in Go and has no sign.
</details>

### Exercise 2 — close what can be closed (easy)

`CloseAll(values)` gets a mix of values. Close those that are an `io.Closer`, ignore the errors, and return how many there were. (`TestCloseAll`)

<details><summary>Solution</summary>

```go
func CloseAll(values []any) int {
	closed := 0
	for _, v := range values {
		if c, ok := v.(io.Closer); ok {
			c.Close()
			closed++
		}
	}
	return closed
}
```
The assertion asks for an interface, not for a type. A `nil` in the list is no problem: an empty interface value holds no `Closer`, so `ok` is false.
</details>

### Exercise 3 — describe a value (medium)

Write a type switch for these cases. (`TestDescribe`)

| Input | Result |
|---|---|
| `nil` | `nothing` |
| `true`, `false` | `yes`, `no` |
| an `int` or a `float64` | `number 42`, `number 2.5` |
| a string | `text of 3 bytes` |
| a `[]string` | `list of 2` |
| any error | `error: ` and its message |
| everything else | `unknown type ` and the type |

<details><summary>Solution</summary>

```go
func Describe(v any) string {
	switch x := v.(type) {
	case nil:
		return "nothing"
	case bool:
		if x {
			return "yes"
		}
		return "no"
	case int, float64:
		return fmt.Sprintf("number %v", x)
	case string:
		return fmt.Sprintf("text of %d bytes", len(x))
	case []string:
		return fmt.Sprintf("list of %d", len(x))
	case error:
		return "error: " + x.Error()
	default:
		return fmt.Sprintf("unknown type %T", x)
	}
}
```
`error` is an interface like any other, so it may stand in a case. For `int, float64` the variable `x` stays an `any`, and `%v` can print that.
</details>

### Exercise 4 — a writer around a writer (medium)

`NewUpperWriter(w)` returns an `io.Writer` that passes everything on to `w` in capital letters. Errors of `w` must reach the caller, and `Write` must not change the bytes that it gets. (`TestUpperWriter`)

<details><summary>Solution</summary>

```go
type upperWriter struct{ inner io.Writer }

func (u upperWriter) Write(p []byte) (int, error) {
	return u.inner.Write(bytes.ToUpper(p))
}

// NewUpperWriter returns a writer that passes everything on to w in capital letters.
func NewUpperWriter(w io.Writer) io.Writer {
	return upperWriter{inner: w}
}
```
`bytes.ToUpper` returns a new slice, so the input stays as it was. The standard library stacks writers in this way, for example `gzip.NewWriter(file)`. One weak point: `Write` should report how many bytes of `p` were used. For a few letters the capital form has a different number of bytes, and then the count is slightly wrong.
</details>

### Exercise 5 — the password that is never good enough (medium)

`CheckPassword` reports an error for every password, also for good ones. Explain the reason with the picture of the two words, then repair it. (`TestCheckPassword`)

<details><summary>Solution</summary>

```go
func CheckPassword(password string) error {
	if len(password) < 8 {
		return &LengthError{Got: len(password), Min: 8}
	}
	return nil
}
```
`return err` put the type `*LengthError` into word 1, even when the pointer was nil. Now the good case returns an empty interface.
</details>

### Exercise 6 — a cache in front of anything (hard)

`Loader` is an interface with one method. `NewCached(inner)` returns a `Loader` that asks `inner` only once per key. It should also remember that a key **doesn't** exist, and a key with an empty text is a normal hit. The test uses a fake loader that writes down every question. (`TestCached`)

<details><summary>Solution</summary>

```go
type answer struct {
	text string
	ok   bool
}

type cached struct {
	inner Loader
	known map[string]answer
}

func (c *cached) Load(key string) (string, bool) {
	a, seen := c.known[key]
	if !seen {
		a.text, a.ok = c.inner.Load(key)
		c.known[key] = a
	}
	return a.text, a.ok
}

// NewCached returns a Loader that asks inner only once for every key,
// and also remembers keys that inner doesn't have.
func NewCached(inner Loader) Loader {
	return &cached{inner: inner, known: map[string]answer{}}
}
```
The cache takes a `Loader` and is a `Loader`, so callers don't notice it, and you can put several layers on top of each other. The same idea appears as "middleware" in the lesson on HTTP services. This version isn't safe for several goroutines. That needs a mutex.
</details>

## Recap

- A type satisfies an interface by having its methods. Nobody declares it, and the compiler checks it.
- Small interfaces fit more types. `io.Writer` and `fmt.Stringer` have one method each.
- An interface value is a pair of type and value. `==` compares both, and `nil` means that both are empty.
- Only `*T` has the methods with pointer receivers, so pass `&x`.
- `v, ok := s.(T)` asks for a type or for another interface. A type switch handles many types and needs a `default`.
- Never return a nil pointer of a concrete type as `error`. Return `nil`.
- `var _ I = (*T)(nil)` lets the compiler check the match next to the type.

## Go deeper

- [A Tour of Go: Interfaces](https://go.dev/tour/methods/9) — short pages, including nil values inside an interface.
- [Go FAQ: Why is my nil error value not equal to nil?](https://go.dev/doc/faq#nil_error) — the official answer to section 8.
- [Effective Go: Interfaces and other types](https://go.dev/doc/effective_go#interfaces_and_types) — conversions, assertions and generality.
- [Go Data Structures: Interfaces](https://research.swtch.com/interfaces) — Russ Cox draws the two words and the method table (2009, the idea is unchanged).
- [Go Code Review Comments: Interfaces](https://go.dev/wiki/CodeReviewComments#interfaces) — why the user of an interface should define it.
- [Package io](https://pkg.go.dev/io) — read the interface definitions at the top, you'll meet them everywhere.
- LeetCode: [Peeking Iterator](https://leetcode.com/problems/peeking-iterator/) (Medium) wraps one type in another with the same methods, [Flatten Nested List Iterator](https://leetcode.com/problems/flatten-nested-list-iterator/) (Medium) works with a value that is either a number or a list.

**Next:** [lesson 08 — Errors, defer and panic](08_errors_defer_and_panic.md).
