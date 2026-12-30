# Closures and iterators — functions that remember, and loops over your own types

**13 · Go › Intermediate · Lesson 02** · ~75 min · Level: Core · Prerequisites: [Generics](01_generics.md), [Control flow and functions](../01-basics/03_control_flow_and_functions.md), [Python generators](../../01-python/03-advanced/01_generators.ipynb), [Rust closures](../../09-rust/02-intermediate/04_closures.md) and [iterators](../../09-rust/02-intermediate/05_iterators.md) · updated: 2026-12-31

> **Run the example** (from `13-go/code`): `go run ./examples/i02...`
> **Check your exercises:** `go test ./exercises/i02...`, one exercise only: `go test ./exercises/i02... -run TestRange` · solutions in `code/solutions/i02_closures_and_iterators/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Explain what a closure captures, and why two counters don't disturb each other.
- Write wrappers: memoise a function, add logging, change a result.
- Write an iterator as `iter.Seq` or `iter.Seq2` and use it with `for … range`.
- Say what `yield` returns, who decides it, and what goes wrong if you ignore it.
- Use the iterator functions of `slices`, `maps` and `strings`.
- Build lazy chains, and turn an iterator around with `iter.Pull`.

## Big picture

A **closure** is a function plus the variables that it uses from outside. Go has had them since the beginning. An **iterator** in Go is nothing more than a function of a certain form, and since Go 1.23 (August 2024) `for … range` can loop over it. That's why one lesson covers both.

Python and Rust iterators work like a vending machine: you press a button (`next`) and get one item. A Go iterator works like a friend who reads a list to you over the phone. The friend does the talking and asks after each item: "Shall I go on?" You say yes or no. The question is the function `yield`, and your answer is its return value.

| | Python generator | Rust iterator | Go iterator |
|---|---|---|---|
| what it is | an object with `__next__` | a value with a method `next` | a function |
| who is in charge | the loop pulls | the loop pulls | the iterator pushes |
| how it stops early | the loop stops asking | the loop stops asking | `yield` returns `false` |

## 1. A closure keeps its variables

```go
// newCounter returns a function with its own private variable.
func newCounter() func() int {
	n := 0
	return func() int {
		n++
		return n
	}
}
```

```go
a, b := newCounter(), newCounter()
fmt.Println(a(), a(), a(), b())

price := 10
show := func() { fmt.Println("price is", price) }
price = 12 // show sees the variable, not a copy of the 10
show()
```

```text
1 2 3 1
price is 12
```

**What just happened:** every call of `newCounter` creates a new `n`, and the returned function keeps it alive. So `a` and `b` count on their own. Nobody else can reach `n`, which makes the closure a tiny object with one private field and one method.

The second part shows the rule: a closure captures the **variable**, not its value. The change to 12 came after the function was written, and `show` still saw it. This also works in the other direction, as `n++` shows. Python needs `nonlocal` for that.

## 2. Memoise

A closure can hold a cache. With generics, one function does it for all functions with one argument:

```go
// Memo returns a version of f that computes every result only once.
func Memo[K comparable, V any](f func(K) V) func(K) V {
	known := map[K]V{}
	return func(k K) V {
		if v, ok := known[k]; ok {
			return v
		}
		v := f(k)
		known[k] = v
		return v
	}
}
```

```go
calls := 0
var fib func(int) int // declared first, so that the function can call itself
fib = Memo(func(n int) int {
	calls++
	if n < 2 {
		return n
	}
	return fib(n-1) + fib(n-2)
})
fmt.Println(fib(80), "after", calls, "calls")
```

```text
23416728348467685 after 81 calls
```

**What just happened:** `Memo` is `functools.cache` in ten lines. The inner calls `fib(n-1)` go through the variable `fib`, which holds the version with the cache. That's why 81 calls were enough, one for each number from 0 to 80.

The line `var fib func(int) int` is necessary. In `fib := func(n int) int { … fib(n-1) … }` the name doesn't exist yet inside the function, and you get `undefined: fib`.

`Memo` isn't safe if several goroutines call the function at the same time, because they'd write to one map. [Lesson 05](05_sync_and_the_memory_model.md) of this section repairs that.

## 3. Wrappers instead of decorators

A decorator in Python takes a function and returns a function. Go can do this too, only without the `@`:

```go
// Greeter is the kind of function that we wrap.
type Greeter func(name string) string

// Loud returns a Greeter that calls g and changes the result.
func Loud(g Greeter) Greeter {
	return func(name string) string {
		return strings.ToUpper(g(name)) + "!"
	}
}

// Logged writes a line to log before and after every call of g.
func Logged(log *[]string, g Greeter) Greeter {
	return func(name string) string {
		*log = append(*log, "start "+name)
		defer func() { *log = append(*log, "end "+name) }()
		return g(name)
	}
}
```

```go
var log []string
greet := Logged(&log, Loud(hello))
fmt.Println(greet("Ada"))
fmt.Printf("%q\n", log)
```

```text
HELLO ADA!
["start Ada" "end Ada"]
```

**What just happened:** `Logged` wraps `Loud`, and `Loud` wraps `hello`. The outermost function runs first. The `defer` writes "end" even if `g` panics.

There are two differences from Python. A wrapper fits only functions with the same signature, since Go has no `*args, **kwargs`. And the original `hello` stays as it is: you get a new function under a new name. Web servers use exactly this pattern under the name *middleware* ([lesson 08](08_http_services.md) of this section).

## 4. A function that `range` can loop over

```go
// Countdown hands out n, n-1, …, 1.
func Countdown(n int) iter.Seq[int] {
	return func(yield func(int) bool) {
		for i := n; i > 0; i-- {
			if !yield(i) {
				return
			}
		}
	}
}
```

```go
seq := Countdown(3)
for v := range seq {
	fmt.Print(v, " ")
}
for v := range seq { // starts again from 3
	fmt.Print(v, " ")
}
fmt.Println()

// The same without range: the loop body is a function.
seq(func(v int) bool {
	fmt.Print(v, " ")
	return true
})
fmt.Println()
```

```text
3 2 1 3 2 1 
3 2 1 
```

**What just happened:** three functions are involved, so take them one by one.

1. `Countdown(3)` runs nothing yet. It returns an iterator, a closure over `n`.
2. The iterator has the type `iter.Seq[int]`, which is short for `func(yield func(int) bool)`.
3. `yield` is the **loop body**. The compiler makes a function out of the lines between the braces and passes it to the iterator. `yield(i)` means "run the body with this value".

`yield` isn't a keyword as in Python. It's the usual name for the parameter. And Go doesn't pause the iterator: it calls the body in the middle of its own loop, like any other function call.

You can loop over `seq` twice, because each `range` calls the function from the start. A Python generator would be empty the second time.

## 5. How `break` reaches the iterator

What if the loop has a `break`? The body is a function now, and it tells the iterator by its result. `Traced` counts up forever and prints the answers of `yield`:

```go
for v := range Traced() {
	fmt.Println("body gets", v)
	if v == 2 {
		break
	}
}
fmt.Println("after the loop")
```

```text
body gets 1
  yield(1) returned true
body gets 2
  yield(2) returned false
after the loop
```

```mermaid
sequenceDiagram
    participant L as loop (range)
    participant I as iterator
    L->>I: call with yield = loop body
    I->>L: yield(1)
    Note over L: body runs with 1
    L-->>I: true, go on
    I->>L: yield(2)
    Note over L: body runs with 2, break
    L-->>I: false, stop
    I-->>L: return
    Note over L: code after the loop
```

**What just happened:** at the end of the body `yield` returned `true`. The `break` made it return `false`. The iterator's duty is to stop at once and return. The same happens with a `return` or a jump to an outer loop inside the body: the compiler lets `yield` return `false` first and then does what you wrote.

If the iterator ignores the answer and calls `yield` again, the program stops:

```console
panic: runtime error: range function continued iteration after function for loop body returned false
```

So write every `yield` in your iterators as `if !yield(…) { return }`.

## 6. Two values, and a method `All`

`iter.Seq2[K, V]` hands out pairs. It's what you need for index and value, key and value, or value and error. By convention, a container has a method `All`:

```go
// All hands out position and title of every song.
func (p *Playlist) All() iter.Seq2[int, string] {
	return func(yield func(int, string) bool) {
		for i, song := range p.songs {
			if !yield(i+1, song) {
				return
			}
		}
	}
}
```

```go
p := &Playlist{songs: []string{"Intro", "Blue", "Outro"}}
for i, song := range p.All() {
	fmt.Printf("%d. %s\n", i, song)
}
```

```text
1. Intro
2. Blue
3. Outro
```

**What just happened:** the field `songs` is private, and the caller still loops over it like over a slice. You could replace the slice by a linked list or a tree, and no loop outside would have to change. Before 1.23, every package invented its own way (`Next()`, `Scan()`, a callback, a channel), and you'll still meet these in older code.

With one name on the left, `for i := range p.All()`, you get the first value. If the iterator is a `Seq`, two names are an error: `range over count(3) (value of func type iter.Seq[int]) permits only one iteration variable`.

## 7. Iterators in the standard library

```go
stock := map[string]int{"tea": 4, "milk": 2, "fig": 9}
fmt.Println(slices.Sorted(maps.Keys(stock)))
fmt.Println(slices.Collect(Countdown(4)))

for i, v := range slices.Backward([]string{"a", "b", "c"}) {
	fmt.Print(i, v, " ")
}
fmt.Println()
for part := range strings.SplitSeq("a,b,c", ",") { // no slice is built
	fmt.Print(part, ";")
}
fmt.Println()
copied := maps.Collect(maps.All(stock))
fmt.Println(len(copied), copied["fig"])
```

```text
[fig milk tea]
[4 3 2 1]
2c 1b 0a 
a;b;c;
3 9
```

| Direction | Functions |
|---|---|
| container → iterator | `slices.Values`, `slices.All`, `slices.Backward`, `slices.Chunk`, `maps.Keys`, `maps.Values`, `maps.All`, `strings.SplitSeq`, `strings.Lines`, `strings.FieldsSeq` (the three from `strings` since 1.24) |
| iterator → container | `slices.Collect`, `slices.Sorted`, `slices.SortedFunc`, `slices.AppendSeq`, `maps.Collect` |

**What just happened:** the functions fit together because they all speak `iter.Seq`. `maps.Keys` knows nothing about sorting, and `slices.Sorted` knows nothing about maps. What you **can't** do with an iterator is `len(seq)` or `seq[0]`. It isn't a container. Collect it first if you need these.

Notice what's missing: there's no `Map`, `Filter`, `Take` or `Sum` for iterators in the standard library. For most Go programmers a loop with an `if` is the filter. But they're easy to write.

## 8. A lazy chain

```go
// Naturals hands out 1, 2, 3, … and never ends by itself.
func Naturals() iter.Seq[int] {
	return func(yield func(int) bool) {
		for i := 1; yield(i); i++ {
		}
	}
}

// Filter hands on the values for which ok says yes.
func Filter[T any](seq iter.Seq[T], ok func(T) bool) iter.Seq[T] {
	return func(yield func(T) bool) {
		for v := range seq {
			if ok(v) && !yield(v) {
				return
			}
		}
	}
}
```

`Map` and `Take` look much the same. Together they form a chain:

```go
tested := 0
even := Filter(Naturals(), func(n int) bool { tested++; return n%2 == 0 })
squares := Map(even, func(n int) int { return n * n })
firstThree := Take(squares, 3)
fmt.Println("tested so far:", tested)
fmt.Println(slices.Collect(firstThree))
fmt.Println("tested so far:", tested)
```

```text
tested so far: 0
[4 16 36]
tested so far: 6
```

**What just happened:** building the chain ran nothing. `Collect` started it, and the source had to produce only 1 to 6, although it could go on forever. When `Take` had its three values, it returned, and the `false` travelled back through `Map` and `Filter` to `Naturals`.

This is the behaviour of Python generators and Rust adapters. The syntax isn't as nice, because the functions are nested and not chained with dots. Since Go 1.27 you could write a type with generic methods to get the dots, as `List` did in [lesson 01](01_generics.md).

## 9. `iter.Pull`: the vending machine

Sometimes the loop has to be in charge, for example when you walk through two sequences at once. `iter.Pull` turns a Go iterator into a `next` function:

```go
next, stop := iter.Pull(Countdown(2))
defer stop()
fmt.Println(next())
fmt.Println(next())
fmt.Println(next())
```

```go
// Zip hands out pairs until one of the sequences ends.
func Zip[A, B any](as iter.Seq[A], bs iter.Seq[B]) iter.Seq2[A, B] {
	return func(yield func(A, B) bool) {
		next, stop := iter.Pull(bs)
		defer stop()
		for a := range as {
			b, ok := next()
			if !ok || !yield(a, b) {
				return
			}
		}
	}
}
```

```text
2 true
1 true
0 false
1=one 2=two 
```

**What just happened:** `next()` returns a value and `true`, or the zero value and `false` at the end. Now the iterator really is paused between two calls. Behind the scenes it runs on a stack of its own, and `next` switches to it and back.

**Always `defer stop()`.** If you leave before the end, the iterator is still waiting in the middle of its loop, with its open files. `stop` lets its `yield` return `false`, so that it can finish.

The switching has a price. This benchmark adds up 1,000 numbers in four ways (`go test -bench . ./examples/i02...`, measured on 30 December 2026 on the author's machine, a laptop with an i5-1335U):

| Way | Time for 1,000 numbers |
|---|---|
| `for _, v := range slice` | about 0.25 µs |
| `for v := range slices.Values(slice)` | about 0.27 µs |
| three steps, `Take(Map(Map(…)))` | about 10 µs |
| `iter.Pull` | about 150 µs |

A simple iterator costs nearly nothing, because the compiler builds the calls into the loop. In the chain it managed this for only some of the calls, so each value still goes through several real function calls. `Pull` is the slowest by far, but 150 ns per value is still nothing if each value is a line from a file.

## 10. Cleaning up, and errors

An iterator can open something and close it again. `Rows` reads from a pretended database connection:

```go
// Rows pretends to read from a source that must be closed.
func Rows(n int) iter.Seq2[string, error] {
	return func(yield func(string, error) bool) {
		fmt.Println("  open")
		defer fmt.Println("  close")
		for i := 1; ; i++ {
			if i > n {
				yield("", fmt.Errorf("row %d: connection lost", i))
				return
			}
			if !yield(fmt.Sprintf("row %d", i), nil) {
				return
			}
		}
	}
}
```

```go
for row := range Rows(5) {
	fmt.Println(row)
	break
}
for row, err := range Rows(1) {
	if err != nil {
		fmt.Println("error:", err)
		break
	}
	fmt.Println(row)
}
```

```text
  open
row 1
  close
  open
row 1
error: row 2: connection lost
  close
```

**What just happened:** the first loop left after one row, and the connection was closed all the same. `break` lets the iterator return, and a returning function runs its `defer`. In Python you'd have to wrap the generator in `contextlib.closing` to be sure about the moment.

A `Seq` has no place for an error. The usual solution is `Seq2[T, error]`, and the caller checks `err` in every round. The first loop above ignores the second value, and nothing in the compiler complains. That's the weak point of this pattern.

## From Python and Rust

| Task | Python | Rust | Go |
|---|---|---|---|
| closure that changes a variable | `nonlocal n` | `let mut f = \|\| { n += 1; n }` | just do it |
| capture | the variable | borrow, or take with `move` | the variable |
| wrap a function | `@logged` | a function with `impl Fn` | `logged(f)` |
| cache | `@functools.cache` | by hand with a `HashMap` | by hand with a `map` |
| write an iterator | `yield v` in a function | `impl Iterator for T`, or `iter::from_fn` | `if !yield(v) { return }` |
| type of an iterator | `Iterator[int]` | `impl Iterator<Item = i32>` | `iter.Seq[int]` |
| next value by hand | `next(it)` | `it.next()` | `next, stop := iter.Pull(seq)` |
| second loop over it | empty | not possible, it was moved | starts again |
| filter and map | `(n*n for n in xs if n > 0)` | `.iter().filter(…).map(…)` | a loop, or functions of your own |
| into a list | `list(it)` | `.collect::<Vec<_>>()` | `slices.Collect(seq)` |
| index and value | `enumerate(xs)` | `.iter().enumerate()` | `range xs` |

**The shift from Python.** The word `yield` misleads you. In Python, `yield` pauses the function and hands control to the loop. In Go, `yield` **calls** the loop body and comes back with a yes or no. If you forget to look at the answer, `break` breaks your program. And think of the plain loop first. Go has no comprehensions, and three lines with `append` are normal, not clumsy.

**The shift from Rust.** You lose the rich set of adapters and the promise that a chain is as fast as a loop. You gain something that's hard in Rust: a recursive iterator, for example over a tree, is just a recursive function, and it can borrow whatever it wants. Closures need no `Fn`, `FnMut` or `move`. The price is the usual one: two closures may change the same variable, and no compiler tells you.

## Visualize it

A chain is a row of functions that call each other. Values go to the right, answers come back to the left:

```mermaid
flowchart LR
    N["Naturals<br/>1, 2, 3, …"] -- "yield(n)" --> F["Filter<br/>even?"]
    F -- "yield(n)" --> M["Map<br/>n * n"]
    M -- "yield(n * n)" --> T["Take<br/>counts to 3"]
    T -- "yield(v)" --> C["Collect<br/>append"]
    C -. "true / false" .-> T
    T -. "true / false" .-> M
    M -. "true / false" .-> F
    F -. "true / false" .-> N
```

**Reading the diagram:** the solid arrows are calls, the dotted ones are return values. An odd number stops at `Filter`, which goes on without asking anybody. As soon as one station answers `false`, every station to its left returns. If only one of them ignores the answer, the panic from section 5 follows.

## Common mistakes

- **Ignoring the result of `yield`.** It works until somebody writes `break`. → `if !yield(v) { return }`.
- **Using `break` after a `false` in nested loops.** It leaves only the inner loop, and the outer one calls `yield` again. → `return`.
- **Recursion without passing on the answer.** A tree walk has to stop on all levels. → Let the helper return a `bool`: `return walk(left) && yield(v) && walk(right)`.
- **Forgetting `stop` after `iter.Pull`.** → `defer stop()` on the next line.
- **Expecting a closure to keep the old value.** It sees later changes. → Pass the value as a parameter, or copy it into a new variable.
- **`len(seq)` or looping twice over an expensive sequence.** Every `range` does all the work again. → `slices.Collect` once.
- **Turning every slice into an iterator.** If you already have a slice, return the slice. → Iterators for large, endless or hidden data.
- **`f := func() { … f() … }`.** `undefined: f`. → `var f func()` first.

## Interview corner

**Q1. What does a closure capture in Go, the value or the variable?**

<details><summary>Answer</summary>

The variable. The closure sees later changes and can change it itself. The variable lives as long as some closure needs it, on the heap if necessary. Loop variables are new in every round since Go 1.22, so closures created in a loop no longer share one variable.
</details>

**Q2. What is `iter.Seq[V]`, exactly?**

<details><summary>Answer</summary>

A named function type: `type Seq[V any] func(yield func(V) bool)`. The iterator calls `yield` for every value, and `yield` returns `false` if no more values are wanted. `for v := range seq` calls the function and passes the loop body as `yield`. `Seq2[K, V]` is the same with two values.
</details>

**Q3. What happens on `break` in a loop over an iterator function?**

<details><summary>Answer</summary>

The compiler has turned the body into a function. `break` makes it return `false`. A correct iterator then returns, its deferred calls run, and the program continues after the loop. If the iterator calls `yield` again, the runtime panics with "range function continued iteration after function for loop body returned false".
</details>

**Q4. What is the difference between push and pull iterators, and how do you get from one to the other?**

<details><summary>Answer</summary>

A push iterator controls the loop and calls the consumer (Go's `iter.Seq`). A pull iterator is asked for the next value by the consumer (Python's `__next__`, Rust's `Iterator`). Push is easy to write, above all for recursive structures. Pull is needed to walk through several sequences in step. `iter.Pull` converts push to pull and returns `next` and `stop`. It costs more, because it has to switch between two stacks.
</details>

**Q5. How do you report an error from an iterator?**

<details><summary>Answer</summary>

Two patterns are common. `iter.Seq2[T, error]` hands out an error next to each value, and the caller checks it in every round. Or the iterator belongs to an object with a method `Err()` that the caller asks after the loop, as `bufio.Scanner` does. The first is harder to overlook, but the compiler enforces neither.
</details>

**Q6. Why would you return an iterator instead of a slice?**

<details><summary>Answer</summary>

If the data is large or endless, if the caller often stops early, or if you don't want to show how the data is stored. Nothing has to be allocated for the whole result. If the caller needs all values anyway, or needs length and index, a slice is simpler.
</details>

**Q7. Write a memoised Fibonacci function without a global variable. What is the catch?**

<details><summary>Answer</summary>

Create the map in an outer function and return a closure that uses it. For the recursion, declare the variable first (`var fib func(int) int`), then assign the function, so that the inner calls go through the cache. The catch: the closure writes to a map, so it must not be called from several goroutines without a mutex.
</details>

## Exercises

Open `code/exercises/i02_closures_and_iterators/exercises.go` and fill in the functions. The tests are in the file next to it. All of them fail at the start.

### Exercise 1 — every n-th time (easy)

`EveryNth(n)` returns a function that answers `true` on every n-th call and `false` otherwise. Two such functions must not influence each other.

<details><summary>Solution</summary>

```go
func EveryNth(n int) func() bool {
	calls := 0
	return func() bool {
		calls++
		return calls%n == 0
	}
}
```
`calls` belongs to one returned function, because every call of `EveryNth` creates a new variable.
</details>

### Exercise 2 — remember only successes (easy)

`MemoErr(f)` works like `Memo`, but `f` can fail. A result is stored, an error isn't: the next call has to try again.

<details><summary>Solution</summary>

```go
func MemoErr[K comparable, V any](f func(K) (V, error)) func(K) (V, error) {
	known := map[K]V{}
	return func(k K) (V, error) {
		if v, ok := known[k]; ok {
			return v, nil
		}
		v, err := f(k)
		if err == nil {
			known[k] = v
		}
		return v, err
	}
}
```
Storing errors would turn a short network problem into a permanent one.
</details>

### Exercise 3 — Python's `range` (medium)

`Range(start, stop, step)` hands out the numbers of Python's `range`, also with a negative step. A step of 0 gives an empty sequence.

<details><summary>Solution</summary>

```go
func Range(start, stop, step int) iter.Seq[int] {
	return func(yield func(int) bool) {
		for i := start; (step > 0 && i < stop) || (step < 0 && i > stop); i += step {
			if !yield(i) {
				return
			}
		}
	}
}
```
With a step of 0, both halves of the condition are false, and the loop ends before it starts. A simple `i < stop` would run forever here. Python raises a `ValueError` instead.
</details>

### Exercise 4 — as long as it's true (medium)

`TakeWhile(seq, ok)` hands on values until `ok` says no for the first time. The source must stop too, and it must not produce more values than needed.

<details><summary>Solution</summary>

```go
func TakeWhile[T any](seq iter.Seq[T], ok func(T) bool) iter.Seq[T] {
	return func(yield func(T) bool) {
		for v := range seq {
			if !ok(v) || !yield(v) {
				return
			}
		}
	}
}
```
The `return` leaves the loop over `seq`, and this makes the `yield` of the source return `false`. So stopping needs no extra code. The order in the condition matters: a value that isn't `ok` is never handed on.
</details>

### Exercise 5 — repair Flatten (medium)

`Flatten(rows)` hands out all values of a table, row by row. It works if the loop runs to the end. With a `break` in the caller's loop it panics. Find out why, and change one word.

<details><summary>Solution</summary>

```go
if !yield(v) {
	return
}
```
`break` left only the loop over the row. The loop over the rows went on, and with the next row `yield` was called again.
</details>

### Exercise 6 — merge two sorted sequences (hard)

`Merge(a, b)` hands out the values of two sorted sequences in sorted order, without collecting them first. The sources may be endless. If the caller stops, both sources must be stopped.

<details><summary>Solution</summary>

```go
func Merge[T cmp.Ordered](a, b iter.Seq[T]) iter.Seq[T] {
	return func(yield func(T) bool) {
		nextA, stopA := iter.Pull(a)
		defer stopA()
		nextB, stopB := iter.Pull(b)
		defer stopB()

		x, okA := nextA()
		y, okB := nextB()
		for okA || okB {
			if okA && (!okB || x <= y) {
				if !yield(x) {
					return
				}
				x, okA = nextA()
			} else {
				if !yield(y) {
					return
				}
				y, okB = nextB()
			}
		}
	}
}
```
Two sequences have to move at different speeds, so at least one must be pulled. The condition `okA && (!okB || x <= y)` says "take from `a` if it has a value and `b` is empty or not smaller". The two `defer` lines handle every way out.
</details>

## Recap

- A closure captures variables, not values. Each call of the outer function creates new ones.
- Memoise, log or change a function by wrapping it: a function goes in, a function comes out.
- An iterator is a function that calls `yield` for every value. `yield` is the loop body.
- `yield` returns `false` on `break` or `return`. Then the iterator must return at once.
- `iter.Seq` for one value, `iter.Seq2` for two. Containers offer a method `All`.
- `slices.Collect` and `slices.Sorted` turn an iterator into a slice.
- Chains are lazy: nothing runs before somebody loops.
- `iter.Pull` gives you `next` and `stop`. Always defer `stop`.

## Go deeper

- [Range Over Function Types](https://go.dev/blog/range-functions) — the official explanation, including why Go chose push iterators.
- [Package iter](https://pkg.go.dev/iter) — the conventions for names, single use and errors.
- [For statements with range clause](https://go.dev/ref/spec#For_range) — the exact rules in the specification.
- [Coroutines for Go](https://research.swtch.com/coro) — the idea behind `iter.Pull`, by Russ Cox.
- [Storing Data in Control Flow](https://research.swtch.com/pcdata) — why a function that keeps its place is often the simplest program.
- LeetCode, iterators by hand: [Peeking Iterator](https://leetcode.com/problems/peeking-iterator/) (Medium) · [Flatten Nested List Iterator](https://leetcode.com/problems/flatten-nested-list-iterator/) (Medium).

**Next:** [lesson 03 — Goroutines and channels](03_goroutines_and_channels.md).
