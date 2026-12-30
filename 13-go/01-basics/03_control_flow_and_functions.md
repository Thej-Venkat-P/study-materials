# Control flow and functions — one loop, a better switch, several results

**13 · Go › Basics · Lesson 03** · ~70 min · Level: Core · Prerequisites: [Variables, types and zero values](02_variables_types_and_zero_values.md), [Python functions](../../01-python/01-basics/11_functions.ipynb), [Rust functions and expressions](../../09-rust/01-basics/04_functions_and_expressions.md), [Rust control flow](../../09-rust/01-basics/05_control_flow.md) · updated: 2026-12-30

> **Run the example** (from `13-go/code`): `go run ./examples/b03...`
> **Check your exercises:** `go test ./exercises/b03...`, one exercise only: `go test ./exercises/b03... -run TestGrade` · solutions in `code/solutions/b03_control_flow_and_functions/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Write an `if` that declares its own variable, and read the pattern `if …; err != nil`.
- Use the one keyword `for` for counting, "while", endless loops and `range`.
- Use `switch` with and without a value, and leave nested loops with a label.
- Return several results, and give the results names when that helps the reader.
- Accept any number of arguments, and pass functions around as values.
- Read `defer`, and say when the deferred call runs.

## Big picture

Go has few words for control flow: `if`, `for`, `switch`, and a handful of helpers such as `break` and `defer`. There is no `while`, no `loop`, no `? :`, no list comprehension, and no `match`. (`select`, a `switch` for channels, comes in the intermediate section.)

It's like a toolbox with one good adjustable wrench in place of twenty fixed ones. You look at the opening once and know the tool. The result is code that looks a little longer than Python and a little plainer than Rust, and that anybody can read.

Functions add two habits that you'll see in every Go program from now on: they return a result **and an error**, and they clean up with `defer`.

## 1. `if` with a start statement

An `if` has no parentheses, always has braces, and may start with a short statement:

```go
for _, text := range []string{"42", "forty"} {
	if n, err := strconv.Atoi(text); err != nil {
		fmt.Println("not a number:", text)
	} else {
		fmt.Println("double:", n*2)
	}
}
```

```text
double: 84
not a number: forty
```

**What just happened:** `strconv.Atoi` turns text into a number and returns two values, the number and an error. The part before the semicolon runs first and declares `n` and `err`. The part after it is the condition. `err != nil` means "something went wrong". Both variables live only in the `if` and its `else`. Afterwards they are gone:

```console
undefined: n
```

If you need `n` after the check, use two lines. This is the most common form in real code:

```go sketch
n, err := strconv.Atoi(text)
if err != nil {
	return err
}
// go on with n, without an else
```

The condition must be a `bool`. An empty slice or a 0 isn't "false":

```console
non-boolean condition in if statement
```

An `if` is a statement and has no value, so Rust's `let x = if … {…} else {…};` doesn't work. Set the default first and change it in the `if`. For the common cases there are the built-in functions `min` and `max`.

## 2. One `for` for everything

```go
for i := 0; i < 3; i++ { // start; condition; step
	fmt.Print(i, " ")
}
fmt.Println()

n := 100
for n > 10 { // only a condition: this is "while"
	n /= 2
}
fmt.Println(n)

tries := 0
for { // nothing at all: this is "loop"
	tries++
	if tries == 5 {
		break
	}
}
fmt.Println(tries)
```

```text
0 1 2 
6
5
```

**What just happened:** three forms, one keyword. Leave out the start and the step, and you have `while`. Leave out the condition too, and the loop runs until a `break` or a `return`. `continue` goes on with the next round, as everywhere.

`i++` is a statement and not an expression. It stands alone on its line. `x = i++` and `++i` don't exist.

## 3. `range`

```go
for i := range 3 {
	fmt.Print(i, " ")
}
fmt.Println()

names := []string{"Ada", "Bob"}
for i, name := range names {
	fmt.Print(i, "=", name, " ")
}
fmt.Println()

for _, name := range names { // only the value
	fmt.Print(name, " ")
}
for i := range names { // only the index
	fmt.Print(i, " ")
}
fmt.Println()
```

```text
0 1 2 
0=Ada 1=Bob 
Ada Bob 0 1 
```

**What just happened:** `range` over a number counts from 0 up to the number before it, like Python's `range(3)` and Rust's `0..3`. This form exists [since Go 1.22](https://go.dev/doc/go1.22#language) (February 2024), so older code uses the long form. Over a slice, `range` gives index and value, like `enumerate`. With only one name you get the **index**. This is the opposite of Python, and a frequent first mistake.

| `range` over | First value | Second value |
|---|---|---|
| a number `n` | 0 … n-1 | – |
| slice, array | index | a copy of the value |
| string | position in bytes | the character ([lesson 05](05_strings_runes_and_bytes.md)) |
| map | key | value, in random order |
| channel | the received value | – |
| function (since 1.23) | whatever it hands out | whatever it hands out |

Channels and functions belong to the intermediate section.

## 4. Every round has its own variable

```go
var prints []func()
for i := 0; i < 3; i++ {
	prints = append(prints, func() { fmt.Print(i, " ") })
}
for _, p := range prints {
	p()
}
```

```text
0 1 2 
```

**What just happened:** the loop stored three small functions that print `i` later. Each one remembers the `i` of its own round.

That's worth a section because it was different for a long time. Up to Go 1.21, all rounds shared one `i`, and the same code printed `3 3 3`. The [change came with Go 1.22](https://go.dev/blog/loopvar-preview), and it depends on the line `go 1.xx` in `go.mod`: a module that says `go 1.21` still gets the old behaviour, even from a new compiler. I tried both, with Go 1.27.5 in both cases:

```console
3 3 3        (go.mod says go 1.21)
0 1 2        (go.mod says go 1.22)
```

In older code you'll find the line `i := i` at the top of a loop. It was the workaround and does no harm. Python still has the old behaviour: `[lambda: print(i) for i in range(3)]` prints 2 three times.

## 5. `switch`

A `case` can list several values, and only the matching case runs. You don't write `break`:

```go
func kind(day string) string {
	switch day {
	case "Sat", "Sun":
		return "weekend"
	case "Fri":
		return "nearly there"
	default:
		return "workday"
	}
}
```

Without a value, `switch` takes the first case whose condition is true. That's the tidy form of a long `if … else if … else`:

```go
func size(n int) string {
	switch {
	case n < 10:
		return "small"
	case n < 100: // reached only if n >= 10
		return "medium"
	default:
		return "large"
	}
}
```

```text
weekend | nearly there | workday
small medium large
```

**What just happened:** Go checks the cases from top to bottom and stops at the first match. The order matters in `size`: with `n < 100` first, 7 would be "medium".

In C and Java, a case runs on into the next one unless you write `break`. In Go you have to ask for that with the word `fallthrough`, and you'll hardly ever see it. Compared with Rust's `match`, a `switch` gives no value, takes nothing apart, and doesn't complain when you forget a case. It does reject the same constant twice:

```console
duplicate case 6 (constant of type int) in expression switch
```

## 6. Leaving two loops at once

`break` leaves the innermost `for`, `switch` or `select`. A **label** in front of a loop lets you name the one you mean:

```go
search:
	for r, row := range grid {
		for c, v := range row {
			checked++
			if v == 0 {
				fmt.Printf("found 0 in row %d, column %d\n", r, c)
				break search // leaves both loops
			}
		}
	}
```

```text
found 0 in row 1, column 1
checked 5 of 9
```

**What just happened:** `break search` ended both loops, and four cells were never checked. `continue search` would go on with the next row. Rust has the same idea with `'search:`. Python has nothing like it, so you'd use a flag or a function.

The label matters most with a `switch` inside a loop. There, a plain `break` leaves only the `switch`, and the loop goes on. Exercise 4 has that bug.

## 7. Several results

```go
func divide(a, b int) (int, int, error) {
	if b == 0 {
		return 0, 0, fmt.Errorf("can't divide %d by 0", a)
	}
	return a / b, a % b, nil
}
```

```go
q, r, err := divide(17, 5)
fmt.Println(q, r, err)
_, _, err = divide(17, 0)
fmt.Println(err)
```

```text
3 2 <nil>
can't divide 17 by 0
```

**What just happened:** the types of the results stand in parentheses after the parameters. The error comes last, and `nil` means "no error". `fmt.Errorf` creates an error with a text. The blank name `_` drops the results that you don't want. [Lesson 08](08_errors_defer_and_panic.md) is all about errors.

These are really several results, and not a tuple as in Python and Rust. You can't store them in one variable:

```console
assignment mismatch: 1 variable but strconv.Atoi returns 2 values
```

You may give the results names:

```go
// bounds shows named results: the names tell the reader which number is which.
func bounds(nums []int) (lowest, highest int) {
	lowest, highest = nums[0], nums[0]
	for _, n := range nums {
		lowest = min(lowest, n)
		highest = max(highest, n)
	}
	return lowest, highest
}
```

Named results are ordinary variables that start at their zero value. They are good documentation when two results have the same type. Go also allows a bare `return` that returns whatever the names hold at that moment. In a function longer than a few lines, this makes the reader search. Write the values out.

If a function has a result, every path has to end with `return`. Otherwise the compiler says `missing return`. There is no "last expression is the result" as in Rust.

## 8. Any number of arguments

```go
func total(label string, nums ...int) string {
	sum := 0
	for _, n := range nums { // nums is a slice
		sum += n
	}
	return fmt.Sprintf("%s: %d values, sum %d", label, len(nums), sum)
}
```

```go
fmt.Println(total("none"))
fmt.Println(total("three", 1, 2, 3))
scores := []int{10, 20}
fmt.Println(total("slice", scores...)) // hand over a slice
```

```text
none: 0 values, sum 0
three: 3 values, sum 6
slice: 2 values, sum 30
```

**What just happened:** `...int` in the last parameter collects the remaining arguments in a slice, like `*args`. `scores...` does the reverse and hands over a slice that you already have. Nothing is copied in that case: the function works on your array ([lesson 04](04_arrays_slices_and_maps.md) shows what follows from that).

Go has no default values, no named arguments, and no two functions with the same name and different parameters. If a function needs many settings, pass a struct. Fields that you leave out are zero.

## 9. Functions are values

```go
func apply(nums []int, f func(int) int) []int {
	out := make([]int, 0, len(nums))
	for _, n := range nums {
		out = append(out, f(n))
	}
	return out
}

func square(n int) int { return n * n }
```

```go
fmt.Println(apply([]int{1, 2, 3}, square))
offset := 100
fmt.Println(apply([]int{1, 2, 3}, func(n int) int { return n + offset }))

words := []string{"pear", "fig", "banana"}
slices.SortFunc(words, func(a, b string) int { return len(a) - len(b) })
fmt.Println(strings.Join(words, " "))
```

```text
[1 4 9]
[101 102 103]
fig pear banana
```

**What just happened:** `func(int) int` is a type like any other. You can pass a named function or write one on the spot. The one on the spot sees the variables around it, here `offset`. `slices.SortFunc` wants a function that returns a negative number if `a` comes first, 0 if they're equal, and a positive number otherwise.

There is no short form like `lambda n: n + 1` or `|n| n + 1`. You always write the types. That's one reason why Go programmers often prefer a plain loop. What functions capture and how to build iterators from them is a lesson of the intermediate section.

## 10. A first look at `defer`

`defer` puts a call on a list. It runs when the function returns, whichever way that happens:

```go
func visit(name string) {
	fmt.Println("open ", name)
	defer fmt.Println("close", name) // runs when visit returns
	defer fmt.Println("flush", name)
	if strings.HasSuffix(name, ".txt") {
		fmt.Println("read ", name)
		return // both deferred calls still run
	}
	fmt.Println("skip ", name)
}
```

```text
open  report.txt
read  report.txt
flush report.txt
close report.txt
back in the caller
```

```mermaid
sequenceDiagram
    participant V as visit
    participant L as list of deferred calls
    V->>V: open
    V->>L: defer close
    V->>L: defer flush
    V->>V: read, then return
    L->>V: flush (last in, first out)
    L->>V: close
    Note over V: now the caller goes on
```

**What just happened:** the two deferred calls ran after `return`, in reverse order. That's the order you want when you clean up: what was opened last is closed first. The line that closes something stands right below the line that opens it, so nobody forgets it when a new `return` is added later.

It plays the role of Python's `with` and Rust's `Drop`, with one difference: it waits for the end of the **function**, and not for the end of the block. [Lesson 08](08_errors_defer_and_panic.md) covers the details, together with `panic` and `recover`.

## From Python and Rust

| Task | Python | Rust | Go |
|---|---|---|---|
| count | `for i in range(3):` | `for i in 0..3 {` | `for i := range 3 {` |
| index and value | `for i, x in enumerate(a):` | `for (i, x) in a.iter().enumerate()` | `for i, x := range a {` |
| values only | `for x in a:` | `for x in &a {` | `for _, x := range a {` |
| while | `while n > 10:` | `while n > 10 {` | `for n > 10 {` |
| endless | `while True:` | `loop {` | `for {` |
| several cases | `match` | `match` | `switch` |
| choose a value | `a if ok else b` | `if ok { a } else { b }` | `if` statement with a variable |
| leave the outer loop | a flag or a function | `break 'outer` | `break outer` |
| several results | a tuple | a tuple | several results |
| any number of arguments | `def f(*nums)` | a slice or a macro | `func f(nums ...int)` |
| small function | `lambda n: n + 1` | <code>&#124;n&#124; n + 1</code> | `func(n int) int { return n + 1 }` |
| clean up | `with`, `finally` | `Drop` | `defer` |

**The shift from Python.** You lose comprehensions, default values and keyword arguments. In their place you write a loop with `append`, or a struct with settings. Take care with `for x := range a`: `x` is the index. And no value except `true` counts as true, so write `len(a) > 0`.

**The shift from Rust.** `if` and `switch` don't produce values, so you'll use more variables that change. Nothing forces you to handle every case of a `switch`, or to look at an error that a function returned. In exchange, closures are easy: there's no `Fn`, `FnMut` or `move`, because the garbage collector keeps captured variables alive as long as they're needed.

## Visualize it

This is the path through the long form of `for`, and where the jump words lead:

```mermaid
flowchart TD
    A["start: i := 0"] --> B{"i < 3 ?"}
    B -- "no" --> E["code after the loop"]
    B -- "yes" --> C["body, with its own i"]
    C -- "end of the body<br/>or continue" --> D["copy i for the next round,<br/>then i++"]
    D --> B
    C -- "break" --> E
    C -- "break outer" --> F["code after the loop<br/>with the label outer"]
```

**Reading the diagram:** `continue` still runs the step, so `i++` is never skipped. In a "while" loop there's no step, and a `continue` before `n /= 2` would loop forever. The box "copy i" is the change of Go 1.22: the next round gets a fresh variable that starts with the current value.

## Common mistakes

- **`for x := range words`, and `x` is a number.** With one name you get the index. → `for _, x := range words`.
- **`break` inside a `switch` inside a loop.** It leaves the `switch`, and the loop goes on. → Use a label, or put the loop in a function and `return`.
- **`defer` in a loop that opens many files.** All of them stay open until the function ends. → Move the body of the loop into its own function.
- **Ordering the cases of a `switch` from general to special.** The first match wins, and the special case is never reached. → Special cases first.
- **Changing `v` in `for _, v := range s`.** `v` is a copy. → Write `s[i] = …`.
- **Using `n` after `if n, err := …; err == nil { … }`.** It exists only inside. → Declare it on its own line before the `if`.
- **Ignoring an error by leaving the call alone on its line**, such as `os.Remove(name)`. That compiles. → Assign the error and check it, or write `_ = os.Remove(name)` to show that you mean it.
- **Leaving out the three dots** when you pass a slice: `cannot use []int{…} (value of type []int) as int value in argument to sum`. → `sum(nums...)`.

## Interview corner

**Q1. Go has only `for`. How do you write `while` and an endless loop?**

<details><summary>Answer</summary>

`for condition { … }` is a while loop, and `for { … }` runs until `break` or `return`. There is no `do … while`. You write an endless loop with a check at the end.
</details>

**Q2. What changed for loop variables in Go 1.22, and why?**

<details><summary>Answer</summary>

Before, a loop had one variable for all rounds, and closures or goroutines that used it later all saw its last value. Since 1.22 every round has its own variable. The change applies only to modules whose `go.mod` says `go 1.22` or later, so old code keeps its behaviour. The workaround `i := i` isn't needed any more.
</details>

**Q3. How does Go's `switch` differ from the one in C or Java?**

<details><summary>Answer</summary>

Only the matching case runs, without `break`. `fallthrough` asks for the old behaviour. A case can list several values and needn't be a constant. Without a value, `switch` works like an `if`/`else if` chain. There's also a form that switches on the type inside an interface.
</details>

**Q4. When does a deferred call run, and in which order?**

<details><summary>Answer</summary>

When the surrounding function returns: after a `return`, at the end of the body, or during a panic. Several deferred calls run in reverse order. The arguments are evaluated at the `defer` line and not later. The end of a block or of a loop round doesn't trigger it.
</details>

**Q5. What are named results good for, and what's the danger?**

<details><summary>Answer</summary>

They document what the results mean, and a deferred function can still read or change them. The danger is the bare `return` in a long function: the reader has to find out what the names hold at that point. They can also be shadowed by a `:=` in an inner block.
</details>

**Q6. Go has no default arguments. How do you design a function with many optional settings?**

<details><summary>Answer</summary>

Pass a struct in which the zero value of each field means "default", as `http.Server` does. Or use functional options, functions that each change one setting. Two functions with clear names are often enough for one optional setting.
</details>

## Exercises

Open `code/exercises/b03_control_flow_and_functions/exercises.go`. All tests fail at the start.

### Exercise 1 — grades (easy)

`Grade(points)` returns `"A"` from 90 points, `"B"` from 75, `"C"` from 50 and `"F"` below. Use a `switch` without a value.

<details><summary>Solution</summary>

```go
func Grade(points int) string {
	switch {
	case points >= 90:
		return "A"
	case points >= 75:
		return "B"
	case points >= 50:
		return "C"
	default:
		return "F"
	}
}
```
The highest limit comes first. Each case can rely on the ones above it having failed.
</details>

### Exercise 2 — sum of digits (easy)

`SumDigits(2026)` is 10. Work with numbers and not with text: `n % 10` is the last digit, `n / 10` is the rest.

<details><summary>Solution</summary>

```go
func SumDigits(n int) int {
	sum := 0
	for n > 0 {
		sum += n % 10
		n /= 10
	}
	return sum
}
```
This is the "while" form of `for`. `n` is a copy, so the caller's number doesn't change. For 0 the loop doesn't run at all, and the sum is right anyway.
</details>

### Exercise 3 — smallest and largest (medium)

`MinMax(4, 9, 2)` returns `2, 9, true`. Without any number, the third result is `false`. Be careful with numbers that are all negative or all positive.

<details><summary>Solution</summary>

```go
func MinMax(nums ...int) (lowest, highest int, ok bool) {
	if len(nums) == 0 {
		return 0, 0, false
	}
	lowest, highest = nums[0], nums[0]
	for _, n := range nums[1:] {
		lowest = min(lowest, n)
		highest = max(highest, n)
	}
	return lowest, highest, true
}
```
Starting with the first number avoids the classic bug of starting at 0: then `MinMax(3, 8)` would report 0 as the smallest number. The third result has the same job as `ok` in a map lookup.
</details>

### Exercise 4 — repair the loop that doesn't stop (medium)

`Until` should return the words before the first `"stop"`, without empty ones. For `go, "", fast, stop, now` it also returns `now`. Find out what the `break` leaves.

<details><summary>Solution</summary>

```go
loop:
	for _, w := range words {
		switch w {
		case "":
			continue
		case "stop":
			break loop
		default:
			out = append(out, w)
		}
	}
```
`break` left the `switch`, and the loop went on with the next word. `continue` had no such problem, because it always means a loop. `return out` in the case would also be right. `go vet` is silent here, but `staticcheck` reports the bug: `ineffective break statement. Did you mean to break out of the outer loop? (SA4011)`.
</details>

### Exercise 5 — a chain of functions (medium)

`Apply(nums, double, addOne)` sends every number through all the functions, in the given order. The input slice must stay as it is.

<details><summary>Solution</summary>

```go
func Apply(nums []int, fs ...func(int) int) []int {
	out := make([]int, 0, len(nums))
	for _, n := range nums {
		for _, f := range fs {
			n = f(n)
		}
		out = append(out, n)
	}
	return out
}
```
Here it helps that `n` is a copy: you can change it without touching `nums`. Without any function, the inner loop doesn't run and you get a copy of the input.
</details>

### Exercise 6 — primes with a labelled `continue` (hard)

`Primes(30)` returns all prime numbers up to and including 30. Try each candidate against the primes you've already found. As soon as one divides it, go on with the next candidate: `continue` with a label. You can stop trying when `p*p > n`.

<details><summary>Solution</summary>

```go
func Primes(limit int) []int {
	var primes []int
candidates:
	for n := 2; n <= limit; n++ {
		for _, p := range primes {
			if p*p > n {
				break
			}
			if n%p == 0 {
				continue candidates
			}
		}
		primes = append(primes, n)
	}
	return primes
}
```
Both jumps are here: `break` ends the search for divisors and the number is a prime, `continue candidates` skips the `append`. Python would use `for … else` for this. If a number has a divisor larger than its square root, it also has one below it, so the search can stop there.
</details>

## Recap

- `if` can declare a variable that lives only as long as the `if`. Conditions must be `bool`.
- `for` is the only loop: with three parts, with a condition, with nothing, or with `range`.
- `range` over a slice gives the index first. `range 10` counts from 0 to 9.
- Since Go 1.22 every round has its own loop variable.
- `switch` runs one case, needs no `break`, and works without a value.
- `break` leaves the innermost `for` or `switch`. A label names another loop.
- Functions return several results, the error last. `nums ...int` accepts any number of arguments.
- `defer` runs a call when the function returns, last in, first out.

## Go deeper

- [A Tour of Go: flow control](https://go.dev/tour/flowcontrol/1) — short interactive pages for `if`, `for`, `switch` and `defer`.
- [Fixing For Loops in Go 1.22](https://go.dev/blog/loopvar-preview) — how a small language change was prepared and tested on real code.
- [Effective Go: control structures](https://go.dev/doc/effective_go#control-structures) — the idioms, with more examples for `switch`.
- [Language specification: for statements](https://go.dev/ref/spec#For_statements) — everything that `range` accepts.
- [Defer, Panic, and Recover](https://go.dev/blog/defer-panic-and-recover) — a preview of [lesson 08](08_errors_defer_and_panic.md).
- [Go by Example: variadic functions](https://gobyexample.com/variadic-functions) — a small program to change and run.
- LeetCode, in this order: [Fizz Buzz](https://leetcode.com/problems/fizz-buzz/) (Easy) · [Happy Number](https://leetcode.com/problems/happy-number/) (Easy) · [Count Primes](https://leetcode.com/problems/count-primes/) (Medium).

**Next:** [lesson 04 — Arrays, slices and maps](04_arrays_slices_and_maps.md).
