# Variables, types and zero values — why nothing in Go is ever uninitialised

**13 · Go › Basics · Lesson 02** · ~60 min · Level: Core · Prerequisites: [Why Go, and setting it up](01_why_go_and_setup.md), [Python variables and types](../../01-python/01-basics/02_variables_and_types.ipynb), [Rust variables, types and mutability](../../09-rust/01-basics/02_variables_types_and_mutability.md) · updated: 2026-12-30

> **Run the example** (from `13-go/code`): `go run ./examples/b02...`
> **Check your exercises:** `go test ./exercises/b02...`, one exercise only: `go test ./exercises/b02... -run TestAverage` · solutions in `code/solutions/b02_variables_types_and_zero_values/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Choose between `var` and `:=`, and say what `:=` does when a name already exists.
- Name the zero value of every kind of type, and use it instead of an extra initialisation.
- Use constants without a type, and count with `iota`.
- Pick an integer type, and predict what happens when a number gets too large.
- Convert between number types on purpose, and see where a conversion loses something.
- Find the shadowing bug that the compiler accepts.

## Big picture

In Python, a name is a label that you can stick on any object. In Rust, a variable is an owned value that can't change unless you say `mut`. In Go, a variable is a box with a fixed type, always changeable, and **never empty**. If you don't put anything in, Go puts in the zero value of the type: 0, `false`, an empty string, or `nil`.

Think of a hotel room. Python gives you a key tag that may point to any room. Rust gives you a room and asks for your signature before you may move the furniture. In Go, the room is always made up when you arrive, and what you do with it is up to you.

Two things in this lesson cause real bugs, and the compiler reports neither: integers that wrap around, and a `:=` that creates a second variable where you wanted to change the first.

## 1. `var` and `:=`

```go
var a int // zero value: 0
var b int = 7
var c = 7 // the type comes from the value
d := 7    // the short form
fmt.Println(a, b, c, d, version)
```

```text
0 7 7 7 1.0
```

**What just happened:** the last three declarations mean the same. The type stands after the name, as in Rust but without a colon. A whole number gives an `int`, a number with a decimal point a `float64`. All variables can be changed. Go has no `mut` and no way to make a variable read-only.

| Form | Use it when |
|---|---|
| `x := 7` | you have a first value. This is the normal case inside a function. |
| `var x int` | the zero value is the right start, or the first value comes later |
| `var x float64 = 7` | the value alone would give the wrong type |
| `var x = 7` | outside of functions, where `:=` isn't allowed |

`version` in the example is a **package variable**. It is declared outside a function and visible in the whole package. There, every statement has to start with a keyword:

```console
syntax error: non-declaration statement outside function body
```

You can assign several values at once. The right side is computed first, so a swap needs no helper:

```go
x, y := 1, 2
x, y = y, x // swap
fmt.Println(x, y)

y, z := 20, 30 // y is assigned, z is new
fmt.Println(x, y, z)
```

```text
2 1
2 20 30
```

**What just happened:** the last `:=` had one new name, `z`, and one that existed already in the same block, `y`. It created `z` and only assigned to `y`. If no name is new, `:=` is an error, and you need `=`:

```console
no new variables on left side of :=
```

**A variable that nobody reads is a compile error**, not a warning:

```console
declared and not used: count
```

Rust warns, Python says nothing. This catches typing errors early. If you want to throw a value away, assign it to the blank name: `_ = count`.

## 2. Zero values

```go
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
```

```text
int 0, float64 0, bool false, string ""
pointer is nil: true | slice is nil: true
struct {name: age:0 admin:false}
{Ada 36 false} false
```

**What just happened:** none of the first seven variables got a value, and all of them have one. The rule for a struct is that each field gets its own zero value, all the way down. If you leave out a field when you create a struct, the same rule fills it.

| Type | Zero value | Usable at once? |
|---|---|---|
| all numbers | `0` | yes |
| `bool` | `false` | yes |
| `string` | `""` | yes |
| slice | `nil` | yes, `append` works |
| map | `nil` | reading works, writing panics ([lesson 04](04_arrays_slices_and_maps.md)) |
| pointer, function, interface, channel | `nil` | no, first give it something to point to |
| struct, array | every part has its zero value | depends on the parts |

Go programmers design types so that the zero value is useful. A `strings.Builder` or a `sync.Mutex` works right after `var b strings.Builder`, without a constructor.

The other side of the coin: a 0 doesn't tell you whether somebody set it. Rust and Python have `None` for that. In Go you use a second value (`n, ok := …`) or a pointer that may be `nil`.

## 3. Constants without a type

```go
const (
	retries = 3
	huge    = 1 << 100 // far too large for any integer type
)
```

```go
var n int = retries
var f float64 = retries // the same constant fits both types
fmt.Println(n, f/2)
fmt.Println(huge >> 98)

x, y := 0.1, 0.2
fmt.Println(0.1+0.2, x+y)
```

```text
3 1.5
4
0.3 0.30000000000000004
```

**What just happened:** `retries` is an **untyped constant**: just the number 3. It takes the type that the place needs. A variable `n` of type `int` couldn't be assigned to `f` without a conversion.

The compiler calculates with constants exactly. `huge` has 101 binary digits and never becomes a variable, so that's fine. `0.1+0.2` is exactly 0.3 while the compiler does the sum, and is rounded once at the end. `x+y` is ordinary `float64` arithmetic, with the small error that you know from Python and Rust.

The compiler also checks whether a constant fits:

```console
cannot use 300 (untyped int constant) as uint8 value in variable declaration (overflows)
cannot use 2.5 (untyped float constant) as int value in variable declaration (truncated)
```

A constant must be known at compile time: numbers, strings, booleans and expressions made of those. There are no constant slices, maps or structs.

## 4. `iota` counts for you

Go has no `enum`. It uses a type of its own and a group of constants:

```go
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
```

```go
fmt.Println(Debug, Info, Warning, Error)
fmt.Println(KB, MB, GB)
var l Level = 42 // no such level, and nobody complains
fmt.Printf("%v %T %v\n", l, l, Warning > Info)
```

```text
0 1 2 3
1024 1048576 1073741824
42 main.Level true
```

**What just happened:** `iota` is the number of the entry inside the `const` group, starting at 0 (empty lines and comments don't count). An entry without an expression repeats the one above. So `Info` means `Level = iota` with `iota` at 1, and `MB` means `1 << (10 * (1 + 1))`.

`Level` is a new type, and it's not interchangeable with `int`. But it isn't a closed list. The compiler accepts `Level = 42`, and it won't tell you about a case that you forgot, as Rust's `match` does. Check values that come from outside.

If 0 should mean "not set", start with `iota + 1`, or call the first constant `Unknown`. Otherwise a forgotten field looks like `Debug`.

## 5. Sizes and limits

| Type | Bits | Use it for |
|---|---|---|
| `int`, `uint` | 64 (32 on 32-bit systems) | `int` is your default for counting and indexes |
| `int8`, `int16`, `int32`, `int64` | as the name says | file formats, large arrays, a fixed size on all systems |
| `uint8` … `uint64` | as the name says | bits, hashes, raw data |
| `byte` | 8 | another name for `uint8` |
| `rune` | 32 | another name for `int32`, one Unicode character ([lesson 05](05_strings_runes_and_bytes.md)) |
| `float64`, `float32` | 64, 32 | `float64` is the default |

```text
bytes: 8 4 1 4
byte is uint8, rune is int32
int8:  -128 to 127
uint8: 0 to 255
int:   -9223372036854775808 to 9223372036854775807
```

**What just happened:** the example printed the sizes of `int`, `int32`, `byte` and `rune`, and then the limits from the package `math` (`math.MaxInt8`, `math.MaxInt` and so on). `%T` shows that `byte` and `rune` are nicknames and not types of their own.

`len` returns an `int`, and so do most functions of the standard library. Use `int` as well, unless you have a reason. Also don't choose `uint` for "can't be negative". The next section shows why.

## 6. Too large: integers wrap around

```go
var small uint8 = 255
small++
big := math.MaxInt
big++
var stock uint = 0
stock--
fmt.Println(small, big, stock)
fmt.Println(-7/2, -7%2)
```

```text
0 -9223372036854775808 18446744073709551615
-3 -1
```

```mermaid
flowchart LR
    A["254"] -- "+1" --> B["255"]
    B -- "+1" --> C["0"]
    C -- "+1" --> D["1"]
    D -. "… up to 253, +1" .-> A
```

**What just happened:** a `uint8` is like the odometer of a car. After the highest number comes 0. For `int`, the number after the largest one is the smallest one. No panic, no error, no warning. The [specification](https://go.dev/ref/spec#Integer_overflow) defines this result, so it's the same on every machine.

| Add 1 to the largest value | Result |
|---|---|
| Python | the number just gets longer |
| Rust, debug build | the program stops: `attempt to add with overflow` |
| Rust, release build | wraps around, but `checked_add` and `saturating_add` are there |
| Go | wraps around, always |

A stock of 0 pieces minus 1 became 18 quintillion pieces. With an `int` it would be -1, and a check for `< 0` would find it. That's why Go code prefers `int` even for things that can't be negative.

The second line shows division. Between integers, Go cuts off the decimals towards zero, as Rust does: `-7/2` is -3, and `%` takes the sign of the left number. Python rounds down and gives -4 and 1. To get an index from a negative number, write `((i % n) + n) % n`.

Dividing an integer by 0 stops the program with `panic: runtime error: integer divide by zero`. A `float64` gives `+Inf` or `NaN`.

## 7. Conversions are always written out

Go never converts between number types by itself, not even from `int32` to `int64`:

```console
invalid operation: i + j (mismatched types int32 and int64)
```

You write the type like a function: `int64(i)`.

```go
sum, count := 7, 2
fmt.Println(sum/count, float64(sum)/float64(count), float64(sum/count))

price := 3.99
n := 300
fmt.Println(int(price), int(-price), uint8(n))
fmt.Println(math.Round(price), int(math.Round(price)))
```

```text
3 3.5 3
3 -3 44
4 4
```

**What just happened:**

- `sum/count` divides two integers, and the result is the integer 3. Converting **before** the division gives 3.5. Converting afterwards is too late.
- `int(price)` cuts off the decimals. It doesn't round. For that, use `math.Round` first.
- `uint8(n)` kept the lowest 8 bits of 300, and that is 44. No error here either. Rust's `n as u8` does the same, but Rust also has `u8::try_from(n)`. In Go you check the limits yourself.

The same strictness protects your own types. With `type Celsius float64` and `type Fahrenheit float64`, a sum of both doesn't compile:

```console
invalid operation: c + f (mismatched types Celsius and Fahrenheit)
```

A cheap way to keep units, IDs or currencies apart.

**A trap:** `string(65)` isn't `"65"`. It's `"A"`, the character with the number 65. `go vet` warns you: `conversion from untyped int to string yields a string of one rune, not a string of digits`. For the digits use `strconv.Itoa(65)` ([lesson 05](05_strings_runes_and_bytes.md)).

## 8. The shadowing trap

Every pair of braces is a block, and `:=` always works on the **current** block:

```go
price := 100
member := true
if member {
	price := price * 90 / 100 // a NEW variable, only inside these braces
	fmt.Println("inside: ", price)
}
fmt.Println("outside:", price)
```

```text
inside:  90
outside: 100
```

**What just happened:** the inner `:=` found no `price` in its own block, so it created one. The right side still used the outer `price`. At the closing brace the new variable disappeared, and the discount with it. One character is the difference: `price = price * 90 / 100` would have changed the outer variable.

It happens most often with `err`:

```go sketch
n, err := strconv.Atoi("7")
if err == nil {
	n, err := strconv.Atoi("x") // two new variables
	fmt.Println(n, err)
}
fmt.Println(n, err) // 7 <nil>: the error from the inside is lost
```

Python has no blocks, so an `if` always changes the variable of the function. Rust has blocks and allows shadowing, but a variable without `mut` can't be changed by accident, and unused ones cause warnings. Go reports an inner variable only if nobody uses it.

`go vet` doesn't look for shadowing by default, because the check reports too much harmless code. You can switch it on in your editor: the Go language server has an [analyzer called `shadow`](https://go.dev/gopls/analyzers#shadow) that is off by default.

## From Python and Rust

| Topic | Python | Rust | Go |
|---|---|---|---|
| declare | `n = 7` | `let n = 7;` | `n := 7` |
| with a type | `n: int = 7` (a hint) | `let n: i32 = 7;` | `var n int32 = 7` |
| changeable? | yes | only with `mut` | yes |
| declared without a value | not possible | must be set before use | gets the zero value |
| constant | `LIMIT = 10` (a convention) | `const LIMIT: i32 = 10;` | `const limit = 10` |
| closed list of values | `enum.Enum` | `enum` | constants with `iota`, not closed |
| usual integer | `int`, any size | `i32` | `int`, 64 bits on today's machines |
| too large | grows | panic in debug, wraps in release | wraps |
| convert | `float(n)` | `n as f64`, `f64::from(n)` | `float64(n)` |
| mix `int` and `float` | converts by itself | error | error |
| `-7 / 2` for integers | `-7 // 2` is -4 | -3 | -3 |
| "no value" | `None` | `Option<T>` | zero value, `nil` or a second result |

**The shift from Python.** A variable keeps its type for life, and numbers have limits. You rarely write types, because `:=` finds them. But you do have to think about two moments: a conversion that loses something, and a number that leaves its range. Neither gives you a message.

**The shift from Rust.** Much feels the same: inferred types, explicit conversions, blocks. What's missing is `mut`, `Option`, and the panic on overflow in debug builds. The zero value does most of what `Default` does. It also hides some errors that Rust would have reported: a struct field that you forgot is simply 0.

## Visualize it

When you write `x := …`, Go answers one question for each name on the left:

```mermaid
flowchart TD
    A["name on the left of :="] --> B{"declared in<br/>this same block?"}
    B -- "yes" --> C["assign to it"]
    C --> D{"is any other<br/>name new?"}
    D -- "no" --> E["compile error:<br/>no new variables"]
    D -- "yes" --> F["fine"]
    B -- "no" --> G["create a new variable"]
    G --> H{"same name in an<br/>outer block?"}
    H -- "yes" --> I["the outer one is hidden<br/>until the closing brace"]
    H -- "no" --> F
```

**Reading the diagram:** the trap is the box at the lower right. Nothing on the way to it is an error. When a value "doesn't change" although you assigned it, look for a `:=` inside an `if` or a `for`.

## Common mistakes

- **Using `:=` inside a block to change an outer variable.** It creates a second one. → Write `=`. If one of several names must be new, declare it before: `var n int`, then `n, err = …`.
- **Dividing first and converting later.** `float64(a/b)` has already lost the decimals. → `float64(a) / float64(b)`.
- **Expecting `int(x)` to round.** It cuts. → `int(math.Round(x))`.
- **Choosing `uint` because a count can't be negative.** `len(s) - 1` with a `uint` 0 becomes a giant number. → Use `int`.
- **Converting a large number to a small type without a check.** The upper bits vanish. → Compare with `math.MaxInt32` and friends before you convert.
- **Letting `iota` start at 0 for a real value.** A field that nobody set looks like the first constant. → Reserve 0 for "unknown".
- **Changing the order of `iota` constants that are stored in files or databases.** All old numbers get a new meaning. → Write such numbers out.
- **Naming a variable `len`, `max`, `new` or `string`.** Go allows it and hides the built-in name: `cannot call len (variable of type int): int is not a function`. → Choose another name.
- **Using `float64` for money.** 0.1 has no exact binary form. → Count cents in an `int64`.

## Interview corner

**Q1. What is the difference between `var x int` and `x := 0`?**

<details><summary>Answer</summary>

Inside a function, both give an `int` with the value 0. `var` also works at package level, lets you name a type, and signals "the zero value is what I want". `:=` works only in functions and takes the type from the value. With several names, it reuses those that already exist in the same block.
</details>

**Q2. What are zero values, and why does Go have them?**

<details><summary>Answer</summary>

Every variable without an explicit value gets the zero value of its type: 0, `false`, `""`, `nil`, or a struct whose fields are all zero. So there is no uninitialised memory, as there is in C. Good types make the zero value useful, for example `sync.Mutex` and `strings.Builder`. The cost is that you can't tell "set to 0" from "not set".
</details>

**Q3. What happens when an `int` overflows?**

<details><summary>Answer</summary>

It wraps around silently, and the language defines the result: the largest value plus 1 gives the smallest. There's no panic in any build. If it matters, check before the operation (`a > math.MaxInt - b`), use a larger type for the calculation, or use `math/big`.
</details>

**Q4. Why does `var f float64 = 3` compile, but `n := 3; var f float64 = n` doesn't?**

<details><summary>Answer</summary>

`3` is an untyped constant and takes the type that is needed, as long as the value fits. `n` is a variable of type `int`, and Go never converts variables by itself. You write `float64(n)`.
</details>

**Q5. What does this print? `x := 1; if true { x := 2; x++ }; fmt.Println(x)`**

<details><summary>Answer</summary>

`1`. The inner `x := 2` declares a new variable for the block of the `if`, and `x++` changes that one. The outer `x` is untouched. With `x = 2` the result would be 3.
</details>

**Q6. How do you write an enum in Go, and what does it lack?**

<details><summary>Answer</summary>

Declare a type (`type Level int`) and a `const` group with `iota`. Compared with a Rust `enum`, it can't carry data, isn't closed (any number converts to `Level`), and the compiler doesn't check that a `switch` handles all cases. Linters can do the last part.
</details>

## Exercises

Open `code/exercises/b02_variables_types_and_zero_values/exercises.go`. All tests fail at the start.

### Exercise 1 — an honest average (easy)

`Average(2, 3)` returns 2.5. Two integers go in, a `float64` comes out.

<details><summary>Solution</summary>

```go
func Average(a, b int) float64 {
	return (float64(a) + float64(b)) / 2
}
```
`float64((a + b) / 2)` would give 2, because the division happens between integers. `/ 2` needs no conversion here: 2 is an untyped constant and becomes a `float64`.
</details>

### Exercise 2 — sizes with `iota` (easy)

Give `KiB`, `MiB`, `GiB` and `TiB` their values: 1024 bytes, and each one 1024 times the one before. Write only one expression.

<details><summary>Solution</summary>

```go
const (
	KiB = 1 << (10 * (iota + 1))
	MiB
	GiB
	TiB
)
```
`1 << 10` is 1024. The lines without an expression repeat the first one, and `iota` moves on by one each time.
</details>

### Exercise 3 — the lost discount (easy)

`Price` returns the price and a note (a function may return two values, more in [lesson 03](03_control_flow_and_functions.md)). Members should pay 10 % less, and yet they pay the full price. Find the one character that causes it. The line `_, _ = result, note` is there only because the compiler would have found the bug without it. Remove it when you're done.

<details><summary>Solution</summary>

```go
if member {
	result, note = cents*90/100, "member price" // = and not :=
}
```
With `:=`, both names were new in the block of the `if`. The function returned the outer ones, which nobody had changed.
</details>

### Exercise 4 — days that go round (medium)

`AddDays(Sunday, 1)` is `Monday`, and `AddDays(Monday, -1)` is `Sunday`. `n` can be large and negative. Remember what `%` does with negative numbers.

<details><summary>Solution</summary>

```go
func AddDays(d Day, n int) Day {
	return (d + Day(n%7) + 7) % 7
}
```
`n%7` lies between -6 and 6. Adding 7 makes the sum positive, and the last `% 7` brings it back to 0 … 6. `Day(…)` is needed because `Day` and `int` are different types. In Python, `(d + n) % 7` would be enough.
</details>

### Exercise 5 — stop at the limit (medium)

`AddClamped(a, b)` adds two `int8` values. If the sum is too large, it returns 127, if it's too small, -128. The functions `min` and `max` are built in.

<details><summary>Solution</summary>

```go
func AddClamped(a, b int8) int8 {
	sum := int(a) + int(b)
	return int8(max(math.MinInt8, min(sum, math.MaxInt8)))
}
```
The sum is calculated in a larger type, where it always fits. Only then is it limited and converted back. `int(a + b)` would be too late, because `a + b` has already wrapped. Rust has `a.saturating_add(b)` for this.
</details>

### Exercise 6 — see the overflow coming (hard)

`Overflows(a, b)` says whether `a + b` would leave the range of `int64`. This time there's no larger type to calculate in, and your check must not overflow itself.

<details><summary>Solution</summary>

```go
func Overflows(a, b int64) bool {
	if b > 0 {
		return a > math.MaxInt64-b
	}
	return a < math.MinInt64-b
}
```
Move `b` to the other side of the comparison. For a positive `b`, `math.MaxInt64-b` always fits, and for a negative `b` so does `math.MinInt64-b`. Rust's `a.checked_add(b).is_none()` answers the same question.
</details>

## Recap

- `:=` inside functions, `var` for zero values, for a type that you want to name, and at package level.
- Every variable starts with the zero value of its type. Nothing is uninitialised.
- Untyped constants fit wherever their value fits. Variables need a written conversion.
- `iota` counts the entries of a `const` group. It gives you names for numbers, but no closed list.
- Integers wrap around without a message. `int` is the default, also for counts.
- Convert before you divide. `int(x)` cuts, and conversions to smaller types drop bits.
- A `:=` in an inner block creates a new variable. If a change gets lost, look there first.

## Go deeper

- [Constants](https://go.dev/blog/constants) — Rob Pike explains untyped constants with many examples.
- [Language specification: iota](https://go.dev/ref/spec#Iota) — the exact rules in half a page.
- [Language specification: conversions](https://go.dev/ref/spec#Conversions) — which conversions exist and what they do with values that don't fit.
- [Effective Go: the blank identifier](https://go.dev/doc/effective_go#blank) — more uses of `_`.
- [Package math](https://pkg.go.dev/math#pkg-constants) — all limits as constants.
- [Package math/big](https://pkg.go.dev/math/big) — integers of any size, for when you miss Python.
- [100 Go Mistakes: unintended variable shadowing](https://100go.co/#unintended-variable-shadowing-1) — the same trap with a database client.

**Next:** [lesson 03 — Control flow and functions](03_control_flow_and_functions.md).
