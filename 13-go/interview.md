# Go interview questions — from slices to services

**13 · Go › Interview bank** · 60 questions · Level: Core · updated: 2026-12-31

**How to use this.** Read a question and answer it **aloud** before you open the answer. For "what does this print?", decide first and then compare. The questions differ from those in the "Interview corner" of the lessons: here you mostly read code, look for a bug or make a choice. Each answer starts with the short version and ends with the lesson that teaches the topic. All code was run with Go 1.27.5, and outputs, compiler messages and panics are copied from these runs. Often you see only the part of the program that matters. If a feature is newer than Go 1.21, the version is named.

**Groups:** [Values, slices, maps and strings](#values-slices-maps-and-strings) (Q1–Q9) · [Interfaces and errors](#interfaces-and-errors) (Q10–Q17) · [Generics and iterators](#generics-and-iterators) (Q18–Q21) · [Goroutines, channels and context](#goroutines-channels-and-context) (Q22–Q31) · [Testing, tools and project layout](#testing-tools-and-project-layout) (Q32–Q35) · [Services](#services) (Q36–Q40) · [Runtime, memory and performance](#runtime-memory-and-performance) (Q41–Q47) · [Databases, cgo and other languages](#databases-cgo-and-other-languages) (Q48–Q50) · [Data structures for DSA](#data-structures-for-dsa) (Q51–Q57) · [Python, Rust or Go?](#python-rust-or-go) (Q58–Q60) · [Where to practise](#where-to-practise)

---

## Values, slices, maps and strings

**Q1. What does this print, and why?**

```go
base := make([]int, 0, 4)
base = append(base, 1, 2)
a := append(base, 3)
b := append(base, 4)
fmt.Println(a, b)
```

<details><summary>Answer</summary>

`[1 2 4] [1 2 4]`. `base` has length 2 and capacity 4, so both appends find room and write into the same third place of the same array. The second one overwrites the 3.

`append` returns a new header, but not always a new array. With `make([]int, 0, 2)` the result would be `[1 2 3] [1 2 4]`, because each append would have to allocate. That's what makes the bug nasty: it depends on the capacity, which you don't see in the code.

Two safe forms: `append(slices.Clone(base), 3)`, or `append(base[:len(base):len(base)], 3)`, which hides the free places. A good rule for reviews: the result of `append(x, …)` goes back into `x`. If it goes into another variable, look twice. Python's `base + [3]` always makes a new list, so the habit doesn't carry over.

Lesson: [Arrays, slices and maps](01-basics/04_arrays_slices_and_maps.md)
</details>

**Q2. Find the bug. The caller expects `[1 3 4]`.**

```go
func removeAt(s []int, i int) {
	s = slices.Delete(s, i, i+1)
}

func main() {
	nums := []int{1, 2, 3, 4}
	removeAt(nums, 1)
	fmt.Println(nums, len(nums))
}
```

<details><summary>Answer</summary>

It prints `[1 3 4 0] 4`. The function got a **copy of the header**. `slices.Delete` moved the values inside the shared array, and the caller sees that. The new length is stored only in the local `s`, and the caller still has 4.

The 0 at the end is there because `Delete` clears the places that become free (since Go 1.22), so that old pointers don't keep memory alive.

The fix is the convention of the standard library: return the slice, and let the caller write `nums = removeAt(nums, 1)`. If you call `slices.Delete(nums, 1, 2)` directly and drop the result, `go vet` helps: `result of slices.Delete call not used`. Inside a function like this one, no tool complains, so a test has to compare the whole slice.

Lesson: [Arrays, slices and maps](01-basics/04_arrays_slices_and_maps.md), [Slices and sorting for DSA](05-data-structures/02_slices_and_sorting_for_dsa.md)
</details>

**Q3. Two loops that look the same. What do they print?**

```go
arr := [3]int{1, 2, 3}
for i, v := range arr {
	arr[2] = 10
	if i == 2 {
		fmt.Println("array:", v)
	}
}
s := []int{1, 2, 3}
for i, v := range s {
	s[2] = 10
	if i == 2 {
		fmt.Println("slice:", v)
	}
}
```

<details><summary>Answer</summary>

`array: 3` and `slice: 10`. `range` evaluates its expression once, before the first round, and works on that copy. Copying an array copies all its values, so the loop never sees the 10. Copying a slice copies only the header, and the loop reads the shared array.

The same difference shows up in assignments and function calls: `b := arr` gives you three new integers, `t := s` a second view of the same ones. You can also compare arrays with `==` and use them as map keys. Neither works with slices.

In practice you nearly always use slices. Arrays are good for small, fixed sizes, such as `[26]int` for letters or `[32]byte` for a hash.

Lesson: [Arrays, slices and maps](01-basics/04_arrays_slices_and_maps.md)
</details>

**Q4. Find the bug. The limit from the configuration is ignored.**

```go
func limit(text string) int {
	n := 100
	if text != "" {
		n, err := strconv.Atoi(text)
		if err != nil {
			fmt.Println("bad limit, using", n)
		}
	}
	return n
}
```

<details><summary>Answer</summary>

`limit("20")` returns 100. The `:=` inside the `if` declares a **new** `n`, because the block is a new scope. The parsed 20 lives in that inner variable and is gone at the closing brace. The compiler says nothing, since the inner `n` is used in the `Println`.

For `"abc"` the message is wrong too: `bad limit, using 0`, although 100 is returned.

Repair it by giving the parsed value its own name and returning early: `v, err := strconv.Atoi(text)`, then `if err != nil { … return n }`, then `return v`. The other way is `var err error` before, and `n, err = …` with a plain `=`.

In Python the assignment would have changed the outer `n`, because an `if` has no scope of its own. In Rust, shadowing works as in Go, but there you'd usually write `let n = …` as one expression.

Lesson: [Variables, types and zero values](01-basics/02_variables_types_and_zero_values.md)
</details>

**Q5. What does this print, and why are the two comparisons different?**

```go
a, b := 0.1, 0.2
fmt.Println(0.1+0.2 == 0.3, a+b == 0.3)
fmt.Println(a + b)
fmt.Println(7/2, 7/2.0, 7/2*2.0)
```

<details><summary>Answer</summary>

```text
true false
0.30000000000000004
3 3.5 6
```

`0.1+0.2` consists of **constants**. The compiler calculates it exactly, so the result is 0.3. `a` and `b` are variables of type `float64`. They hold rounded binary values, and the addition happens at run time, as in Python and Rust.

In the last line the constants have no type yet, but a kind. `7/2` has two integer constants, so it's an integer division. With `2.0` it isn't. And `7/2*2.0` goes from left to right: first 3, then 6.

What a good candidate adds: never compare calculated floats with `==`, but check whether the difference is small. And count money in cents, as `int64`.

Lesson: [Variables, types and zero values](01-basics/02_variables_types_and_zero_values.md)
</details>

**Q6. This service panics on the first request. Why, and how would you design the type?**

```go
type Stats struct {
	total int
	hits  map[string]int
}

func (s *Stats) Add(path string) {
	s.total++
	s.hits[path]++
}

func main() {
	var s Stats
	fmt.Println(s.hits["/home"], len(s.hits))
	s.Add("/home")
}
```

<details><summary>Answer</summary>

The first line prints `0 0`, then comes `panic: assignment to entry in nil map`. The zero value of a map is `nil`. You can read from it, take its length and loop over it, but not write to it.

Two good designs. Make the zero value work by creating the map when it's first needed: `if s.hits == nil { s.hits = map[string]int{} }` at the start of `Add`. Or offer a constructor `NewStats()`, and say in the comment that it's required. The first one is friendlier, because `var s Stats` compiles for everybody.

One more detail for a service: `net/http` catches the panic of a handler and goes on serving. `total` was already raised, so the numbers don't match any more. And every request runs in its own goroutine, so the type needs a mutex as well.

Lesson: [Arrays, slices and maps](01-basics/04_arrays_slices_and_maps.md), [Structs, methods and pointers](01-basics/06_structs_methods_and_pointers.md)
</details>

**Q7. A colleague from Python asks: "May I delete from a map while I loop over it?"**

```go
ages := map[string]int{"Ada": 36, "Ben": 12, "Cleo": 9, "Dan": 41}
for name, age := range ages {
	if age < 18 {
		delete(ages, name)
	}
}
fmt.Println(ages)
```

<details><summary>Answer</summary>

Yes. It prints `map[Ada:36 Dan:41]`, in every run. The specification allows it: an entry that is deleted before the loop reaches it doesn't come up any more. In Python the same loop raises a `RuntimeError`, and in Rust the borrow checker rejects it, and you use `retain`. Go has a short form as well: `maps.DeleteFunc`.

**Adding** entries during the loop is also allowed, but there the result is open: a new entry may come up or not. In a test with three entries, where each one added another, 1,000 loops took between 3 and 6 rounds. So collect new entries in a second map and add them afterwards.

The output of `fmt.Println` is sorted by key. The loop itself has a random order. And all this holds for **one** goroutine. If another one writes at the same time, the program may stop with a fatal error.

Lesson: [Arrays, slices and maps](01-basics/04_arrays_slices_and_maps.md), [Maps and sets](05-data-structures/05_maps_and_sets.md)
</details>

**Q8. Long log messages are cut with `msg[:n]`. Some lines in the log then end with "�". Why?**

```go
msg := "Grüße aus Köln"
short := msg[:3]
line, err := json.Marshal(short)
fmt.Println(string(line), err)
fmt.Println(utf8.ValidString(short), len(msg), utf8.RuneCountInString(msg))
```

<details><summary>Answer</summary>

It prints `"Gr�" <nil>` and `false 17 14`. A string is a row of bytes, and slicing counts bytes. The `ü` takes two of them, and the cut went through the middle. The rest isn't valid UTF-8, and `encoding/json` replaces the broken byte with the character U+FFFD, without an error. The new package `encoding/json/v2` (Go 1.27) returns an error there.

If the limit is a number of bytes, step back to the beginning of a character:

```go
for n > 0 && !utf8.RuneStart(s[n]) {
	n--
}
return s[:n]
```

If it's a number of characters, convert to `[]rune`, or count with `range`. A quick repair for text that is already cut is `strings.ToValidUTF8(s, "")`. Python cuts strings by code points, so there the problem appears only with `bytes`. Rust panics if you cut a `str` inside a character.

Lesson: [Strings, runes and bytes](01-basics/05_strings_runes_and_bytes.md)
</details>

**Q9. Explain to a Python colleague what `b := a` does here. What are the two lines of output?**

```go
type Order struct {
	ID    int
	Items []string
	Notes map[string]string
}

func main() {
	a := Order{ID: 1, Items: []string{"tea", "milk"}, Notes: map[string]string{}}
	b := a
	b.ID = 2
	b.Items[0] = "coffee"
	b.Items = append(b.Items, "sugar")
	b.Notes["gift"] = "yes"
	fmt.Println(a)
	fmt.Println(b)
}
```

<details><summary>Answer</summary>

```text
{1 [coffee milk] map[gift:yes]}
{2 [coffee milk sugar] map[gift:yes]}
```

In Python, `b = a` gives the same object a second name. In Go it **copies the struct**, field by field. That's like Python's `copy.copy`: one level deep.

So `ID` is independent. `Items` is a copied header over the same array, so `coffee` appears in both. The `append` found no room, moved `b` to a new array and changed only the length of `b`. A map is a pointer to its table, so both orders share the notes.

If you need independent copies, write a method `Clone` that uses `slices.Clone` and `maps.Clone`. If you want one shared object, use a pointer: `b := &a`. Rust forces you to decide: `let b = a` moves the value, and a copy needs `.clone()`.

Lesson: [Structs, methods and pointers](01-basics/06_structs_methods_and_pointers.md)
</details>

## Interfaces and errors

**Q10. The log is optional, and the function checks for nil. Why does it still crash?**

```go
func run(log io.Writer) {
	if log != nil {
		fmt.Fprintln(log, "started")
	}
}

func main() {
	debug := false
	var buf *bytes.Buffer
	if debug {
		buf = new(bytes.Buffer)
	}
	run(buf)
}
```

<details><summary>Answer</summary>

`panic: runtime error: invalid memory address or nil pointer dereference`. An interface value is a pair of type and value. `run(buf)` packs a nil pointer **with its type** `*bytes.Buffer` into the interface. The pair isn't empty, so `log != nil` is true, and `Write` is called on a nil pointer.

Declare the variable with the interface type: `var log io.Writer`, and assign the buffer only if `debug` is set. Then the interface stays really empty. Even simpler is `io.Discard`, a writer that throws everything away: no nil, no check.

The rule behind it: convert to an interface only when you have something to put in. It's the same trap as a function that returns a nil `*MyError` as `error`. A check with `reflect` inside `run` would hide the mistake of the caller.

Lesson: [Interfaces](01-basics/07_interfaces.md)
</details>

**Q11. You want to count how many bytes are read from any `io.Reader`. How does this type work, and what does it lose?**

```go
type CountingReader struct {
	io.Reader
	N int
}

func (c *CountingReader) Read(p []byte) (int, error) {
	n, err := c.Reader.Read(p)
	c.N += n
	return n, err
}
```

<details><summary>Answer</summary>

It embeds the **interface**. So it has all methods of `io.Reader`, whatever type is inside, and its own `Read` takes precedence. That's the decorator pattern without a framework. After `io.Copy(io.Discard, c)` over "hello, reader", `N` is 13. With a bigger interface you'd write only the method that you want to change, and all others are passed on.

What it loses: the wrapper offers only the methods of the interface. If the inner reader could also `Seek`, `any(c).(io.Seeker)` is false now. This matters for `http.ResponseWriter`: middleware that wraps it hides `Flush`, and streaming stops working. The solution there is a method `Unwrap`, which `http.ResponseController` uses.

It isn't inheritance. If the inner type calls its own `Read`, it doesn't reach yours.

Lesson: [Interfaces](01-basics/07_interfaces.md), [HTTP services](02-intermediate/08_http_services.md)
</details>

**Q12. "My `String` method is ignored." What's wrong?**

```go
type Temp struct{ Deg float64 }

func (t *Temp) String() string { return fmt.Sprintf("%.1f °C", t.Deg) }

func main() {
	t := Temp{21.5}
	fmt.Println(t)
	fmt.Println(&t)
	fmt.Println([]Temp{t})
}
```

<details><summary>Answer</summary>

```text
{21.5}
21.5 °C
[{21.5}]
```

The method has a pointer receiver, so only `*Temp` satisfies `fmt.Stringer`. `Println(t)` passes a value. `fmt` asks at run time whether it's a `Stringer`, gets a no, and prints the fields. The compiler can't warn you, because `Println` accepts `any`.

The fix is a value receiver: `func (t Temp) String() string`. It works for values, pointers and the elements of a slice. `String` changes nothing and `Temp` is small, so a value receiver fits anyway.

A good candidate adds a check that finds this at compile time: `var _ fmt.Stringer = Temp{}`. And a warning: calling `fmt.Sprintf("%v", t)` inside `String` calls `String` again, without an end.

Lesson: [Interfaces](01-basics/07_interfaces.md), [Structs, methods and pointers](01-basics/06_structs_methods_and_pointers.md)
</details>

**Q13. Three comparisons. What happens?**

```go
var a, b any = 1, int64(1)
fmt.Println(a == b)
a, b = "x", "x"
fmt.Println(a == b)
a, b = []int{1}, []int{1}
fmt.Println(a == b)
```

<details><summary>Answer</summary>

`false`, `true`, and then `panic: runtime error: comparing uncomparable type []int`.

Two interface values are equal if they hold the **same type** and equal values. `int` and `int64` are different types, so 1 and 1 differ. Slices can't be compared. With two `[]int` variables the compiler would tell you, but behind `any` it doesn't know, so the check happens at run time.

Where this bites: a `map[any]string` accepts every key at compile time and panics if somebody uses a slice. JSON decoded into `any` gives `float64` for numbers, so a comparison with the `int` 1 is always false. In tests, use `slices.Equal`, `maps.Equal` or `reflect.DeepEqual`.

Python compares the content of lists with `==`. Rust decides at compile time through `PartialEq`.

Lesson: [Interfaces](01-basics/07_interfaces.md)
</details>

**Q14. A colleague added "helpful context" to an error. Since then, missing users give status 500 and not 404. What happened?**

```go
var ErrNotFound = errors.New("not found")

func load(id int) error {
	return fmt.Errorf("load user %d: %w", id, ErrNotFound)
}

func status(err error) int {
	switch err {
	case nil:
		return 200
	case ErrNotFound:
		return 404
	}
	return 500
}
```

<details><summary>Answer</summary>

`status(load(7))` returns 500. Before, `load` returned `ErrNotFound` itself. Now it returns a new error that **contains** it, and `switch err` compares with `==`, so only the outer value counts.

The context is good, the comparison was wrong from the beginning: `errors.Is(err, ErrNotFound)` walks through the chain and gives 404. For an error type with fields you use `errors.AsType[*LimitError](err)` (Go 1.26) or `errors.As`.

If the colleague had written `%v`, even `errors.Is` wouldn't help, because the cause would only be text. So `%w` makes the cause a part of what you promise to your callers. A test for the 404 path, through all layers, would have found this at once.

Lesson: [Errors, defer and panic](01-basics/08_errors_defer_and_panic.md)
</details>

**Q15. Reports are sometimes incomplete, and nobody has seen an error. What do you change?**

```go
func save(f io.WriteCloser, text string) error {
	defer f.Close()
	_, err := io.WriteString(f, text)
	return err
}
```

<details><summary>Answer</summary>

The error of `Close` is thrown away. Some systems report a full disk or a lost network drive only when the file is closed. In a test with a writer whose `Close` returns `no space left on device`, `save` returns `<nil>`. With this version the caller hears about it:

```go
func saveOK(f io.WriteCloser, text string) (err error) {
	defer func() { err = errors.Join(err, f.Close()) }()
	_, err = io.WriteString(f, text)
	return err
}
```

The result has a name, so the deferred function can still change it. `errors.Join` keeps both errors and returns nil if both are nil.

For **reading**, a plain `defer f.Close()` is fine. If there's a `bufio.Writer` or a compressor in between, its `Flush` or `Close` has to be checked too. And if the data must survive a power failure, call `f.Sync()`, write to a second file and rename it.

Lesson: [Errors, defer and panic](01-basics/08_errors_defer_and_panic.md), [Key-value store](04-projects/02_key_value_store.md)
</details>

**Q16. `a()` survives its panic, `b()` doesn't. Why?**

```go
func logPanic() {
	if r := recover(); r != nil {
		fmt.Println("recovered:", r)
	}
}

func a() {
	defer logPanic()
	panic("in a")
}

func b() {
	defer func() {
		logPanic()
	}()
	panic("in b")
}
```

<details><summary>Answer</summary>

`recover` works only if the **deferred function itself** calls it. In `a`, `logPanic` is the deferred function. In `b`, the deferred function is the closure, and `logPanic` is one call further down. There, `recover` returns nil, and the program ends with `panic: in b`.

So write `defer logPanic()`, or put `recover()` directly into the closure and pass the value on.

The second limit is the goroutine: a `recover` in `main` or in a middleware doesn't catch a panic in a goroutine that was started from there. It ends the whole program. `net/http` protects only the goroutine of the request.

And a word about style: `recover` belongs at the border of a job, such as a request or a plugin. Log the value together with `debug.Stack()`. For expected problems, functions return errors.

Lesson: [Errors, defer and panic](01-basics/08_errors_defer_and_panic.md)
</details>

**Q17. You write a package for orders. Which errors do you offer: a variable, a type, or only text?**

<details><summary>Answer</summary>

It depends on what the caller will do with it.

- **Only text**, `fmt.Errorf("read order file: %w", err)`: the caller can only report it. That's most errors.
- **A variable**, `var ErrNotFound = errors.New("not found")`: the caller wants to react, and the case has no details. Check with `errors.Is`.
- **A type**, `type LimitError struct{ Max, Got int }`: the caller needs the details, for example to show the limit. Check with `errors.AsType[*LimitError](err)` (Go 1.26), or with `errors.As`.

Start with text and add the others when a caller needs them. Everything you export is a promise: people will write code that depends on it, and with `%w` also on the errors of the packages below you. Should a database error be visible to callers? If not, use `%v` or translate it.

Rust pushes you towards an `enum` with all cases, and the compiler checks the `match`. Go has no such list, so document which errors a function can return.

Lesson: [Errors, defer and panic](01-basics/08_errors_defer_and_panic.md)
</details>

## Generics and iterators

**Q18. This doesn't compile. Which one word do you change, and what can't you call afterwards?**

```go
func Index[T any](items []T, x T) int {
	for i, v := range items {
		if v == x {
			return i
		}
	}
	return -1
}
```

<details><summary>Answer</summary>

The compiler says `invalid operation: v == x (incomparable types in type set)`. `any` allows every type, also slices and maps, which have no `==`. The body may only do what **all** allowed types can do. So change `any` to `comparable`.

Then `Index([]string{"a", "b"}, "b")` gives 1, and `Index([][]int{{1}, {2}}, []int{2})` is refused with `[]int does not satisfy comparable`. For such cases, pass a function: `slices.IndexFunc(items, func(v []int) bool { return slices.Equal(v, x) })`.

In a review I'd also say that this function exists already: `slices.Index`.

Rust works in the same way with `T: PartialEq`. A C++ template would be checked only when somebody uses it with a certain type. In Go the error appears in the function itself, whether it's called or not.

Lesson: [Generics](02-intermediate/01_generics.md)
</details>

**Q19. `City` has a `String` method. Why doesn't this compile, and what are the two ways out?**

```go
func PrintAll(items []fmt.Stringer) {
	for _, it := range items {
		fmt.Println(it)
	}
}

func main() {
	cities := []City{"Oslo", "Lima"}
	PrintAll(cities)
}
```

<details><summary>Answer</summary>

`cannot use cities (variable of type []City) as []fmt.Stringer value in argument to PrintAll`. One `City` fits a `fmt.Stringer`, but a slice of cities isn't a slice of interfaces. The memory looks different: here a row of strings, there a row of pairs of type and value. Go doesn't convert silently, because it would cost a loop and an allocation.

Way 1: build the `[]fmt.Stringer` in a loop. That's right if different types should be mixed in one list.

Way 2: a type parameter, `func PrintAll[T fmt.Stringer](items []T)`. It accepts `[]City` as it is, but all elements have the same type.

This is one of the best reasons for generics in Go. For a **single** value, `func Print(s fmt.Stringer)` is simpler. In Rust the two ways are `&[Box<dyn Display>]` and `&[T] where T: Display`.

Lesson: [Generics](02-intermediate/01_generics.md), [Interfaces](01-basics/07_interfaces.md)
</details>

**Q20. This iterator worked for weeks. Then somebody added a `break`. What happens, and why?**

```go
func Evens(limit int) iter.Seq[int] {
	return func(yield func(int) bool) {
		for i := 0; i < limit; i += 2 {
			yield(i)
		}
	}
}

func main() {
	for n := range Evens(10) {
		if n > 3 {
			break
		}
		fmt.Println(n)
	}
}
```

<details><summary>Answer</summary>

It prints 0 and 2, and then: `panic: runtime error: range function continued iteration after function for loop body returned false`.

`range` over a function (Go 1.23) turns the body of the loop into the function `yield`. On `break`, `yield` returns `false`, which means "stop now". `Evens` ignores that and calls `yield` again, and the runtime ends the program, because the loop is over already.

The fix is one line: `if !yield(i) { return }`. Use `return` and not `break`, since a `break` in nested loops leaves only the inner one. In recursive iterators, the answer has to be passed up through all levels.

Write a test that breaks early for every iterator. A loop over all values never finds this bug.

Lesson: [Closures and iterators](02-intermediate/02_closures_and_iterators.md)
</details>

**Q21. When is the resource opened and closed? Give the order of the output.**

```go
func Lines() iter.Seq[string] {
	return func(yield func(string) bool) {
		fmt.Println("open")
		defer fmt.Println("close")
		for _, line := range []string{"one", "two", "three"} {
			if !yield(line) {
				return
			}
		}
	}
}

func main() {
	seq := Lines()
	fmt.Println("ready")
	for line := range seq {
		fmt.Println(line)
		if line == "two" {
			break
		}
	}
	fmt.Println("after the loop")
}
```

<details><summary>Answer</summary>

`ready`, `open`, `one`, `two`, `close`, `after the loop`.

`Lines()` only returns a function. Nothing is opened before somebody loops. The `break` makes `yield` return `false`, the iterator returns, and its `defer` runs **before** the program goes on after the loop. So an iterator can manage a file or a database cursor safely.

Compare that with a Python generator: if you leave the loop early, its `finally` runs only when the generator is closed or cleaned up. In CPython that's usually soon, but the language doesn't promise it. The other difference is that a second `range seq` in Go starts from the beginning and opens again, while a generator is used up.

With `iter.Pull` you control the steps yourself, and then `defer stop()` is your job.

Lesson: [Closures and iterators](02-intermediate/02_closures_and_iterators.md)
</details>

## Goroutines, channels and context

**Q22. The function asks all servers and returns the fastest answer. After a day the service needs 3 GB. Why?**

```go
func first(servers []string) string {
	ch := make(chan string)
	for _, s := range servers {
		go func() { ch <- ask(s) }()
	}
	return <-ch
}
```

<details><summary>Answer</summary>

One answer is received, and nobody reads the others. Each slower goroutine stays at `ch <- …` forever, with its stack and everything it refers to. After 100 calls with three servers, `runtime.NumGoroutine()` returns 201: two lost goroutines per call, plus `main`.

The smallest fix is a buffer with room for everybody: `make(chan string, len(servers))`. Then all of them can send and end, and the count is back to 1. Better is a context in addition: cancel it when the first answer is there, so that the slower requests stop working.

You find such leaks by watching the number of goroutines over time, and with the profile `goroutineleak` (Go 1.27). In tests, `testing/synctest` (Go 1.25) complains about goroutines that are left behind.

In asyncio you'd call `cancel()` on the remaining tasks. In Go, nobody can stop a goroutine from outside.

Lesson: [Select, context and concurrency patterns](02-intermediate/04_select_context_and_concurrency_patterns.md)
</details>

**Q23. The program stops with a deadlock. Explain it, and repair it with as few lines as possible.**

```go
ch := make(chan int)
var wg sync.WaitGroup
for i := range 3 {
	wg.Go(func() { ch <- i * i })
}
wg.Wait()
close(ch)
for v := range ch {
	fmt.Println(v)
}
```

<details><summary>Answer</summary>

`fatal error: all goroutines are asleep - deadlock!`, with `goroutine 1 [sync.WaitGroup.Wait]` and three goroutines in `[chan send]`. The channel has no buffer, so each sender waits for a receiver. `main` receives only after `Wait`, and `Wait` waits for the senders. It's a circle.

The usual repair moves waiting and closing into a goroutine of their own:

```go
go func() {
	wg.Wait()
	close(ch)
}()
```

Now `main` starts to receive at once, and the loop ends when the channel is closed. A buffer of 3 works too, but only if you know the number of results. Without a channel it's even simpler: a slice `out := make([]int, 3)`, and each goroutine writes to its own `out[i]`. That also keeps the order.

`wg.Go` is new in Go 1.25. In older code you see `Add` and `Done`.

Lesson: [Goroutines and channels](02-intermediate/03_goroutines_and_channels.md)
</details>

**Q24. What does this print?**

```go
visits := 0
var wg sync.WaitGroup
for range 1000 {
	wg.Go(func() { visits++ })
}
wg.Wait()
fmt.Println(visits)
```

<details><summary>Answer</summary>

Nobody can say. It's a **data race**, and such a program has no defined result. In 50 runs on the author's machine it never printed 1000; the values were between 898 and 998. On another machine it may print 1000 every time, and it's still wrong.

`visits++` is three steps: read, add, write. Two goroutines can read the same old value, and one of the additions is lost. `go run -race` reports `WARNING: DATA RACE` with both places in the code.

Repairs: `var visits atomic.Int64` with `visits.Add(1)` for a single number, or a mutex if several values belong together. Or let every goroutine count for itself and add the results at the end.

Rust refuses this program at compile time. In Python it's a race too, because `x += 1` isn't one step there either. The GIL only makes it rarer.

Lesson: [Sync and the memory model](02-intermediate/05_sync_and_the_memory_model.md)
</details>

**Q25. The timeout is 50 ms, but clients wait for 300 ms. What's missing?**

```go
func handle(ctx context.Context) string {
	ctx, cancel := context.WithTimeout(ctx, 50*time.Millisecond)
	defer cancel()
	text := report()
	if ctx.Err() != nil {
		return "too late: " + ctx.Err().Error()
	}
	return text
}
```

<details><summary>Answer</summary>

`report()` doesn't know the context. A context doesn't stop anything. It's only a signal, and somebody has to listen. Here the function finishes its 300 ms of work, and then the handler finds out: `too late: context deadline exceeded`. The client waits and gets nothing for it.

Pass the context on: `report(ctx)`. Inside, use calls that accept it, such as `http.NewRequestWithContext`, `db.QueryContext` or `exec.CommandContext`. In a long calculation, check `ctx.Err()` in every round, or add `case <-ctx.Done()` to each `select`. The changed version returned in under 100 ms.

What if a library takes no context? Then you can run it in a goroutine and stop waiting. But the work goes on in the background, so limit how many such calls may run.

Lesson: [Select, context and concurrency patterns](02-intermediate/04_select_context_and_concurrency_patterns.md)
</details>

**Q26. Load 50 pages, at most 5 at the same time, and stop everything at the first error. What do you use?**

<details><summary>Answer</summary>

`errgroup` from `golang.org/x/sync`, with a limit and a context:

```go
func fetchAll(ctx context.Context, n int) error {
	g, ctx := errgroup.WithContext(ctx)
	g.SetLimit(5)
	for id := range n {
		g.Go(func() error {
			if ctx.Err() != nil {
				return ctx.Err()
			}
			return fetch(ctx, id)
		})
	}
	return g.Wait()
}
```

`g.Go` blocks when five are running. The first error cancels the context, and `Wait` returns that error after all goroutines have ended. In a test where page 7 fails, the result was `page 7 is missing`, never more than 5 ran at once, and fewer than 50 were started.

The details that count: `fetch` has to use the `ctx` of the group, or nothing stops early. The check at the start saves the work for the remaining pages. And if one missing page is no reason to give up, `errgroup` is the wrong tool: use a `WaitGroup`, and store the errors next to the results.

Lesson: [Select, context and concurrency patterns](02-intermediate/04_select_context_and_concurrency_patterns.md)
</details>

**Q27. This function adds up two channels until both are closed. Why are the lines `a = nil` and `b = nil` there?**

```go
func sum(a, b <-chan int) (total, rounds int) {
	for a != nil || b != nil {
		rounds++
		select {
		case v, ok := <-a:
			if !ok {
				a = nil
				continue
			}
			total += v
		case v, ok := <-b:
			if !ok {
				b = nil
				continue
			}
			total += v
		}
	}
	return total, rounds
}
```

<details><summary>Answer</summary>

A closed channel is always ready to receive: it gives the zero value and `ok == false`, at once and as often as you like. Without the `nil`, the `select` would choose this case again and again while it waits for the other channel, and burn a processor core.

A **nil channel** is never ready. Setting the variable to `nil` switches this case off, and the `select` waits only for the other one. When both are nil, the loop ends. With the values 1, 2, 3 and 10 the function returns `16 6`: four values and two closings, no round wasted.

Without `ok` there'd be a second bug: the zeros of the closed channel would count as values. In a sum you wouldn't notice, in a list or a minimum you would.

The variables are copies, so the channels of the caller aren't changed.

Lesson: [Select, context and concurrency patterns](02-intermediate/04_select_context_and_concurrency_patterns.md)
</details>

**Q28. One ticket is left, ten people click at once. Every method has a lock, and the race detector is silent. Is the code correct?**

```go
func (t *Tickets) Left() int { t.mu.Lock(); defer t.mu.Unlock(); return t.left }
func (t *Tickets) Take()     { t.mu.Lock(); defer t.mu.Unlock(); t.left-- }

func buy(t *Tickets) {
	if t.Left() > 0 {
		time.Sleep(time.Millisecond) // take the money
		t.Take()
	}
}
```

<details><summary>Answer</summary>

No. All ten see "1 left" before the first one takes it. In 20 runs with `-race`, the program printed `left: -9` every time and reported no race.

There's no **data race**, because each access is protected. There's a **race condition**: between the check and the action, the lock is free, and the answer of `Left` is already old when you use it.

Check and act belong under one lock: a method `TryTake() bool` that looks and takes in one step. Then `Left` is only good for a display.

The payment mustn't happen under the lock, or everybody waits for the bank. So reserve first (`TryTake`), then pay, and give the ticket back if that fails. With several servers, a mutex doesn't help at all. Then the database decides: `UPDATE … SET free = free - 1 WHERE free > 0`, and you look at the number of changed rows.

Rust's compiler doesn't find this mistake either.

Lesson: [Sync and the memory model](02-intermediate/05_sync_and_the_memory_model.md)
</details>

**Q29. A service hangs from time to time. The goroutine dump shows hundreds of goroutines in `sync.Mutex.Lock`, one of them in this code. What do you see?**

```go
func (s *Store) Get(k string) int { s.mu.Lock(); defer s.mu.Unlock(); return s.data[k] }

func (s *Store) Double(k string) {
	s.mu.Lock()
	defer s.mu.Unlock()
	s.data[k] = 2 * s.Get(k)
}
```

<details><summary>Answer</summary>

`Double` holds the lock and calls `Get`, which wants the same lock. A Go mutex can't be locked twice by one goroutine, so `Double` waits for itself, and from then on everybody waits behind it.

In a small program, the runtime notices: `fatal error: all goroutines are asleep - deadlock!`, `goroutine 1 [sync.Mutex.Lock]`. In a server, other goroutines are still waiting for the network, so there's no message at all.

Fix: a private helper `getLocked` that expects the lock to be held, and two public methods that lock and call it.

If the dump shows something else, I check in this order: is the lock held during a network call or a slow write? Do two functions take two locks in different orders? Is there a `return` without `Unlock`? You get the dump from `/debug/pprof/goroutine?debug=2`. Look for the one goroutine that has the lock and does something else.

Lesson: [Sync and the memory model](02-intermediate/05_sync_and_the_memory_model.md), [Advanced concurrency](03-advanced/03_advanced_concurrency.md)
</details>

**Q30. `singleflight` was added to protect the database. Now Ben sees Ada's profile. Find the bug.**

```go
var group singleflight.Group

func profile(user string) string {
	v, _, _ := group.Do("profile", func() (any, error) {
		time.Sleep(50 * time.Millisecond) // the database
		return "profile of " + user, nil
	})
	return v.(string)
}
```

<details><summary>Answer</summary>

The key is `"profile"` for everybody. `singleflight` lets one call per key run, and all others that arrive in the meantime get the same result. Ada's call was first, Ben's came 10 ms later, and the output was `Ben sees: profile of Ada`.

Everything that changes the answer belongs in the key: the user, the language, the rights. So `"profile:" + user`. The same rule holds for every cache.

It's a dangerous kind of bug. It needs two users within 50 ms, so it hardly ever shows up in a test by hand, and it leaks private data. Write a test with two users that call at the same time.

Two more things to know. The error is thrown away here, and it must be checked. And the waiting callers depend on the first one: if its request is cancelled and the function uses its context, all of them get the error.

Lesson: [Advanced concurrency](03-advanced/03_advanced_concurrency.md)
</details>

**Q31. A partner allows 100 calls per minute. A colleague builds a semaphore with 100 places. Does that work?**

<details><summary>Answer</summary>

No. A semaphore limits how many calls run **at the same time**, not how many start per minute. If a call takes 200 ms, 100 places allow 500 calls per second, which is 30,000 per minute.

What fits is a rate limiter with a token bucket, `golang.org/x/time/rate`:

```go
limiter := rate.NewLimiter(rate.Every(600*time.Millisecond), 5)
```

One call every 600 ms, and up to 5 at once after a quiet phase. In a simulated minute with ten requests per second, it let 104 of 600 pass: the burst comes on top. If the partner counts strictly, choose a slightly lower rate.

Before each call, `limiter.Wait(ctx)` waits for a token, and gives up if the deadline of the context would pass. For requests from outside, `Allow()` with status 429 is better than a long line.

Ask one more question: how many copies of the service are running? Each has its own limiter, so divide the rate, or keep the count in a shared place.

Lesson: [Advanced concurrency](03-advanced/03_advanced_concurrency.md)
</details>

## Testing, tools and project layout

**Q32. This test passes on your laptop and fails now and then in CI. What's wrong with it, and what else do you check in such cases?**

```go
func Join(users map[string]bool) string {
	var names []string
	for name := range users {
		names = append(names, name)
	}
	return strings.Join(names, ",")
}

func TestJoin(t *testing.T) {
	got := Join(map[string]bool{"Ada": true, "Ben": true})
	if got != "Ada,Ben" {
		t.Errorf("Join = %q, want %q", got, "Ada,Ben")
	}
}
```

<details><summary>Answer</summary>

The order of a map is random. In 300 runs, 43 failed with `Join = "Ben,Ada", want "Ada,Ben"`. It isn't the test that has to change here, but the function: `names := slices.Sorted(maps.Keys(users))` (Go 1.23). An output with a random order is a problem for users too.

To repeat a rare failure, run the test often: `go test -run TestJoin -count=300`. Add `-race`, and `-shuffle=on` to change the order of the tests.

The other usual reasons: `time.Sleep` used for waiting (use `testing/synctest`, Go 1.25), tests that share a global variable or a file (use `t.TempDir`), a fixed port, the time zone, and `t.Parallel` with shared data.

Don't add a retry in CI. A test that fails sometimes often shows a real bug.

Lesson: [Testing, benchmarks and fuzzing](02-intermediate/06_testing_benchmarks_and_fuzzing.md)
</details>

**Q33. Your code calls a weather service that costs money per request. How do you test it?**

<details><summary>Answer</summary>

On two levels.

**The client itself**, against a small server in the test. The address must be a field, not a constant in the code:

```go
srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
	if r.URL.Path != "/temp/Oslo" {
		http.Error(w, "no such city", http.StatusNotFound)
		return
	}
	fmt.Fprint(w, `{"celsius": -3.5}`)
}))
defer srv.Close()
c := &Client{BaseURL: srv.URL, HTTP: srv.Client()}
```

This tests paths, JSON, status codes and timeouts, without the real service. Since Go 1.27, `httptest.NewTestServer` does it with a network in memory.

**The code that uses the client**: define a small interface there, `type thermometer interface { Temp(ctx context.Context, city string) (float64, error) }`, and pass a fake with fixed values. You need no mocking library for one method.

What no fake can tell you is whether the real service has changed. For that, keep one test against it, behind a build tag or an environment variable, and run it once a day. In Python you might patch the function; Go has no such trick, so the dependency has to come in as a parameter.

Lesson: [Testing, benchmarks and fuzzing](02-intermediate/06_testing_benchmarks_and_fuzzing.md), [Idiomatic Go and project layout](02-intermediate/09_idiomatic_go_and_project_layout.md)
</details>

**Q34. This benchmark reports 0.13 ns per operation. Do you believe it?**

```go
func shard(id, n uint64) uint64 { return (id/(n|1) + id) % (n | 1) }

func BenchmarkShard(b *testing.B) {
	for i := 0; i < b.N; i++ {
		shard(uint64(i), 97)
	}
}
```

<details><summary>Answer</summary>

No. In 0.13 ns a processor doesn't even finish one clock cycle, and this function divides twice. The compiler put the code of `shard` into the loop, saw that nobody uses the result, and removed it. The benchmark measures an empty loop.

Use `for b.Loop()` (Go 1.24), which keeps arguments and results alive. And let the input change, for example from a slice of random values. If everything is a constant, the compiler can still calculate much in advance. Written this way, the same function took about 4.4 ns (31 December 2026, on the author's machine).

So a good first question for every result is: is that physically possible? Then: `-count=10`, compare with `benchstat`, use data of realistic size, and add `-benchmem`, because allocations often explain more than the time.

Lesson: [Testing, benchmarks and fuzzing](02-intermediate/06_testing_benchmarks_and_fuzzing.md), [Memory layout and performance](03-advanced/02_memory_layout_and_performance.md)
</details>

**Q35. It builds on your machine, but not in CI. Which messages do you expect, and what do they mean?**

<details><summary>Answer</summary>

Read the message first. Three are typical for Go:

- `missing go.sum entry for module providing package …`: `go.sum` wasn't committed, or `go mod tidy` wasn't run after the last import.
- `cannot find module providing package example.com/lib`: on your disk a `go.work` or a `replace` points to a local folder, and CI doesn't have it. You can repeat the problem at home with `GOWORK=off go build ./...`.
- `go.mod requires go >= 1.99.0 (running go 1.27.5; GOTOOLCHAIN=local)`: the version in CI is too old, and it isn't allowed to download a newer one.

Other causes: a file that `.gitignore` swallowed, a generated file that nobody committed, a file name such as `x_windows.go` that is built only on one system, a missing C compiler for cgo, or folder names that differ only in upper and lower case.

As a precaution, CI runs `go mod tidy -diff` (Go 1.23), `go vet ./...` and `go test -race ./...`.

Lesson: [Packages, modules and tooling](01-basics/09_packages_modules_and_tooling.md)
</details>

## Services

**Q36. What does a client receive that calls this handler without a name? Find two bugs.**

```go
func hello(w http.ResponseWriter, r *http.Request) {
	name := r.FormValue("name")
	if name == "" {
		http.Error(w, "name is missing", http.StatusBadRequest)
	}
	fmt.Fprintf(w, "Hello, %s!\n", name)
	w.Header().Set("X-Greeting", "yes")
}
```

<details><summary>Answer</summary>

Status 400 with this body:

```text
name is missing
Hello, !
```

**Bug 1:** the `return` after `http.Error` is missing. `http.Error` only writes the answer; it doesn't end the function. Here it's just ugly. If the next line stored something in the database, it would be serious.

**Bug 2:** the header is set after the first write. At that moment status and headers are already on their way, and `X-Greeting` is dropped without a message. The order is always headers, status, body.

A pattern that prevents bug 1: handlers with the signature `func(w, r) error`, and one adapter that turns errors into answers. Then `return errBadRequest` is the natural thing to write.

A test with `httptest.NewRecorder` finds bug 1 if it compares the **whole** body and not only the status. For bug 2, look at `rec.Result().Header`: it holds what the client really gets. `rec.Header()` shows `X-Greeting: yes` even here, so a test with it would pass.

Lesson: [HTTP services](02-intermediate/08_http_services.md)
</details>

**Q37. A service calls other services. Its memory rises slowly, and it has 30,000 goroutines. What do you check?**

<details><summary>Answer</summary>

First **where** they are: `/debug/pprof/goroutine?debug=1` on the internal port groups goroutines with the same stack. 30,000 are usually two or three groups.

- Many in `net/http` waiting for an answer: the client has no time limit. `http.Get` and `http.DefaultClient` wait forever. Use one shared `http.Client` with `Timeout`, and requests with the context of the caller.
- Many in `readLoop` and `writeLoop`: connections that are never given back. Somewhere `defer res.Body.Close()` is missing, or a new `http.Transport` is created for each request.
- Many at `chan send` or `chan receive`: a leak in your own code. The profile `goroutineleak` (Go 1.27) names them.
- Many in the server's own handlers: incoming connections without `ReadHeaderTimeout` and `IdleTimeout`.

Then compare two profiles, taken an hour apart. What grows is the leak; the rest is just traffic. Afterwards add a metric with the number of goroutines, so that next time you see it on the first day.

Lesson: [HTTP services](02-intermediate/08_http_services.md), [Services in production](03-advanced/05_services_in_production.md)
</details>

**Q38. What JSON does this produce? Name three things that a client may stumble over.**

```go
type User struct {
	Name  string    `json:"name"`
	email string    `json:"email"`
	Tags  []string  `json:"tags"`
	Seen  time.Time `json:"seen,omitempty"`
}

func main() {
	out, err := json.Marshal(User{Name: "Ada", email: "ada@example.com"})
	fmt.Println(string(out), err)
}
```

<details><summary>Answer</summary>

`{"name":"Ada","tags":null,"seen":"0001-01-01T00:00:00Z"} <nil>`

1. **`email` is missing.** It starts with a small letter, so the JSON package can't see it, tag or not. `go vet` reports `struct field email has json tag but is not exported`.
2. **`tags` is `null`**, because the slice is nil. JavaScript code that calls `tags.map(…)` crashes. Fill it with `[]string{}`.
3. **`seen` is in the year 1.** `omitempty` doesn't work for structs, and `time.Time` is one. Use `omitzero` (Go 1.24).

With these repairs you get `{"name":"Ada","email":"ada@example.com","tags":[]}`. The new package `encoding/json/v2` (Go 1.27) writes `[]` for a nil slice by itself. That's nicer, but it changes the output, so test your clients before you switch.

A test that compares the complete JSON text finds all three.

Lesson: [I/O, files, JSON and time](02-intermediate/07_io_files_json_and_time.md)
</details>

**Q39. Since you added retries, some customers are charged twice. How does that happen, and what do you do?**

<details><summary>Answer</summary>

A timeout means "I don't know", not "nothing happened". The payment went through, only the answer got lost, and the second attempt pays again.

So repeat only what is safe to repeat, such as a `GET`. A `POST` that creates something isn't, unless both sides agree on an **idempotency key**: the client invents an ID per order and sends the same one with each attempt. The server stores it together with the result, in one transaction, and answers a known ID with the stored result.

Also: only for errors that may pass (timeouts, 429, 502, 503, 504, not 400), three or four attempts, growing pauses with a random part, and one deadline for everything. And retry on one level only: three layers with three attempts each make 27 calls.

Go's HTTP client itself sometimes repeats a request on a broken connection. According to its documentation, only for methods such as `GET`, or if the header `Idempotency-Key` is set.

Lesson: [Services in production](03-advanced/05_services_in_production.md)
</details>

**Q40. An import counts the lines of a file. For one file with four lines it says 1. There's no error. Why?**

```go
func count(text string) int {
	sc := bufio.NewScanner(strings.NewReader(text))
	n := 0
	for sc.Scan() {
		n++
	}
	return n
}
```

<details><summary>Answer</summary>

The second line has 100,000 characters. A `bufio.Scanner` accepts lines up to 64 KB. When one is longer, `Scan` returns `false`, exactly as at the end of the file. The reason is in `sc.Err()`: `bufio.Scanner: token too long`. The function never asks.

Two changes: a larger limit with `sc.Buffer(nil, 1<<20)` before the first `Scan`, and `return n, sc.Err()`. Then the result is `4 <nil>`.

If lines can have any length, use `bufio.Reader` with `ReadString('\n')`. Its last line may arrive together with `io.EOF`, so use the text first and look at the error afterwards.

The general lesson: in Go, a loop that ends says nothing about why. `sc.Err()`, `rows.Err()` for a database and the `ok` of a channel belong after the loop. In Python, an exception would have come by itself.

Lesson: [I/O, files, JSON and time](02-intermediate/07_io_files_json_and_time.md)
</details>

## Runtime, memory and performance

**Q41. To save allocations, a colleague reuses buffers. What does this print?**

```go
var pool = sync.Pool{New: func() any { return new(bytes.Buffer) }}

func greet(name string) []byte {
	buf := pool.Get().(*bytes.Buffer)
	defer pool.Put(buf)
	buf.Reset()
	fmt.Fprintf(buf, "Hello, %s", name)
	return buf.Bytes()
}

func main() {
	a := greet("Ada")
	b := greet("Ben")
	fmt.Println(string(a), "|", string(b))
}
```

<details><summary>Answer</summary>

In 50 of 50 runs: `Hello, Ben | Hello, Ben`. Nobody promises that, because the pool may also hand out a new buffer. And that's the worst part: the mistake can stay hidden for a long time.

`buf.Bytes()` returns a slice of the memory **inside** the buffer. After `Put`, the buffer belongs to the next caller, who overwrites it. In a server, that would be the answer of another user.

Two repairs: return a copy with `bytes.Clone(buf.Bytes())`. Or let the caller pass an `io.Writer`, and write the buffer out before `Put`. The second one saves the copy.

A `sync.Pool` is for short-lived objects at a place where a profile shows many allocations. Without a profile, `var buf bytes.Buffer` in the function is right: simple and safe. Rust rejects such code, because the slice would borrow from the buffer.

Lesson: [Advanced concurrency](03-advanced/03_advanced_concurrency.md)
</details>

**Q42. Which of `a`, `b` and `c` end up on the heap? How do you find out?**

```go
func newPoint(x, y int) *Point {
	p := Point{x, y}
	return &p
}

var last *Point

func main() {
	a := Point{1, 2}
	sum := byValue(a)

	b := newPoint(3, 4)
	sum += b.X

	c := newPoint(5, 6)
	last = c

	fmt.Println(sum)
}
```

<details><summary>Answer</summary>

Only the point behind `c`. Its address goes into a global variable, so it must live on after `main` has moved on. `a` is an ordinary value on the stack.

`b` is the interesting one. `newPoint` returns an address, so by itself it allocates: `moved to heap: p`. But the function is so small that the compiler copies its code into `main` (inlining). There it sees that `b` never leaves `main`, and the point stays on the stack.

`go build -gcflags=-m` shows the decisions. Besides the lines about inlining, it says `moved to heap: p` for the function itself and for the line with `c`, and `sum escapes to heap`, because `Println` takes its arguments as interfaces.

So "returning a pointer allocates" is only half true. Don't guess. Use `-m` for the reason, and `testing.AllocsPerRun` or `-benchmem` for the number.

Lesson: [Memory layout and performance](03-advanced/02_memory_layout_and_performance.md)
</details>

**Q43. What does `unsafe.Sizeof` give for these two types with the same fields?**

```go
type A struct {
	Active bool
	Score  float64
	Level  uint8
	Count  int32
}

type B struct {
	Score  float64
	Count  int32
	Active bool
	Level  uint8
}
```

<details><summary>Answer</summary>

24 bytes for `A` and 16 for `B`, on a 64-bit machine. Each value has to start at a multiple of its alignment. In `A`, the `float64` needs an address that is divisible by 8, so 7 bytes after `Active` stay empty. After `Level`, 3 more are lost before the `int32`. In `B`, the large fields come first, and only 2 bytes at the end are lost, because the total size is rounded up to a multiple of 8.

Go keeps the fields in the order that you write. Rust sorts them itself, unless you ask for `#[repr(C)]`.

When does it matter? With 10 million elements in a slice it saves 80 MB, and more elements fit into the caches. For a configuration that exists once, order the fields so that people can read them.

Lesson: [Memory layout and performance](03-advanced/02_memory_layout_and_performance.md)
</details>

**Q44. "Go has a garbage collector, so it can't leak memory." What do you answer?**

<details><summary>Answer</summary>

The collector frees what nobody can **reach**. It can't know what you no longer **need**. Typical leaks:

- A map as a cache without a limit. It grows with each new key, and `delete` doesn't make the table smaller.
- A small slice of a large array: `return data[:16]` keeps the whole 50 MB. Return a clone.
- Goroutines that wait forever. Their stacks and everything they refer to stay.
- Things that must be closed: response bodies, rows, files.
- A queue of pointers with `q = q[1:]`: the old places still refer to their objects.
- Memory allocated by C. The heap profile doesn't show it at all.

How to find them: take two heap profiles with some time between them and compare them (`go tool pprof -base old new`), sorted by `inuse_space`. If the heap is stable but the process grows, look at the number of goroutines and at cgo.

Lesson: [Memory layout and performance](03-advanced/02_memory_layout_and_performance.md), [Scheduler and garbage collector](03-advanced/01_scheduler_and_garbage_collector.md)
</details>

**Q45. A profile shows that this function causes 40% of all allocations. The result is used as a key of a map. What are your options?**

```go
func key1(user, item int) string { return fmt.Sprintf("%d:%d", user, item) }
```

<details><summary>Answer</summary>

Measured with `testing.AllocsPerRun`, for a user ID of 100,000 and an item 7:

| Variant | Allocations per call |
|---|---|
| `fmt.Sprintf` | 2 |
| `strconv.AppendInt` into a small buffer, then `string(b)` | 1 |
| `struct{ user, item int }` as the key | 0 |

The struct is the best answer, and also the shortest code. A map accepts every type that can be compared, so the text was never needed. `Sprintf` puts its arguments into interfaces, which can cost an allocation each, and then allocates the string.

If the key must be text, because it goes to Redis or into a file, use `AppendInt`.

What a good candidate adds: 40% of the allocations isn't 40% of the time. So look at the CPU profile first and check how much time the allocations and the collector take. Then change one thing and compare with `benchstat`.

Lesson: [Memory layout and performance](03-advanced/02_memory_layout_and_performance.md)
</details>

**Q46. A long calculation is split among goroutines. Are 1,000 goroutines faster than 12 on a machine with 12 logical processors?**

<details><summary>Answer</summary>

No. Only as many goroutines calculate at the same time as `GOMAXPROCS` allows, here 12. The others wait in queues. One measurement, with the same total work (31 December 2026, on the author's machine, median of 5 runs):

| Goroutines | Time |
|---|---|
| 1 | 536 ms |
| 4 | 184 ms |
| 12 | 84 ms |
| 1,000 | 90 ms |
| 100,000 | 99 ms |

The last three rows are equal within the noise: a second run gave 77, 70 and 79 ms. So more goroutines bring nothing, but cost little. Only if the pieces get tiny, starting them costs more than the work. The factor is about 6 and not 12, because logical processors share cores, and not all cores of this machine are equally fast.

For **waiting**, for example for 1,000 web pages, 1,000 goroutines are useful, because hardly any of them needs a processor.

Compared with Python: threads don't speed up a calculation as long as there's the GIL. Go needs no processes for that.

Lesson: [Scheduler and garbage collector](03-advanced/01_scheduler_and_garbage_collector.md)
</details>

**Q47. A container has a limit of 512 MB. The service keeps 300 MB in a cache and is killed again and again (`OOMKilled`). There's no leak. What's going on?**

<details><summary>Answer</summary>

With the default `GOGC=100`, the next collection comes when the heap has **doubled** compared with what was alive after the last one. 300 MB alive means a goal of about 600 MB, and the kernel ends the process before that. In a small program with 200 MB alive, the goal was about 400 MB.

`GOMEMLIMIT` tells the runtime about the limit. In the same program, a limit of 300 MB moved the goal to 285 MB. For this container I'd set about 90%, so `GOMEMLIMIT=460MiB`, because memory outside the runtime needs some room.

The limit is soft. If the live heap comes close to it, the collector runs nearly all the time, and the service gets slow instead of being killed. So 300 of 460 MB is fine, 440 isn't. Then only a smaller cache or a bigger container helps.

Since Go 1.25, `GOMAXPROCS` follows the CPU limit of the container by itself. For memory, you have to do it.

Lesson: [Scheduler and garbage collector](03-advanced/01_scheduler_and_garbage_collector.md)
</details>

## Databases, cgo and other languages

**Q48. Somebody mistypes the receiver. The function returns an error, and the money is gone anyway. Find the bug.**

```go
func transfer(ctx context.Context, db *sql.DB, from, to string, cents int) error {
	tx, err := db.BeginTx(ctx, nil)
	if err != nil {
		return err
	}
	defer tx.Rollback()
	if _, err := db.ExecContext(ctx, "UPDATE accounts SET cents = cents - ? WHERE name = ?", cents, from); err != nil {
		return err
	}
	res, err := tx.ExecContext(ctx, "UPDATE accounts SET cents = cents + ? WHERE name = ?", cents, to)
	if err != nil {
		return err
	}
	if n, err := res.RowsAffected(); err != nil || n != 1 {
		return fmt.Errorf("no account %q", to)
	}
	return tx.Commit()
}
```

<details><summary>Answer</summary>

The first `UPDATE` runs on `db` and not on `tx`. `sql.DB` is a pool, so the statement gets another connection and takes effect at once. The rollback covers only what ran on `tx`. In a test with SQLite, Ada had 1000 cents, the transfer to "Bne" returned `no account "Bne"`, and Ada had 700.

The test that finds it checks the balance **after an error**, not only the success. With `SetMaxOpenConns(1)`, the function hangs, because `db` waits for the connection that `tx` holds. That's a handy trick in tests.

To make it hard to get wrong, helper functions take only `tx`, or a small interface with `ExecContext` that both types satisfy.

What's already good here: the placeholders, `defer tx.Rollback()`, the check of the affected rows, and the error of `Commit`. What's still missing is a check that Ada has enough money.

Lesson: [Databases and SQL](03-advanced/04_databases_and_sql.md)
</details>

**Q49. You need a feature that exists only in a mature C library. Do you use cgo?**

<details><summary>Answer</summary>

Maybe, but I'd look at two other ways first.

1. **A version in pure Go.** For SQLite, for example, there's one, and this course uses it. It may be slower, but the build stays simple.
2. **A separate process.** If there's a command, `os/exec` is enough, and a crash in C doesn't take the service with it.
3. **cgo**, if there are many small calls or large data in memory.

What cgo costs isn't mainly speed. A call took 26 ns in the lesson's measurement, which matters only for tiny functions. The real price: a C compiler for each target system, a binary that may depend on system libraries, longer builds, memory that you free by hand, and errors in C that crash the process.

If it has to be cgo, put it into **one** small package with a Go interface, so that the rest of the program doesn't notice.

Lesson: [Reflection, code generation and cgo](03-advanced/06_reflection_code_generation_and_cgo.md)
</details>

**Q50. A Python loop scores 10,000 words, one by one. A colleague moves the scoring function to a Go library and calls it with `ctypes`. It isn't faster. Why?**

<details><summary>Answer</summary>

Because the loop still crosses the border 10,000 times. Each crossing converts the text and costs a few microseconds, about as much as the work itself. The measurements of the lesson show it:

| Words in one call | pure Python | `ctypes` | HTTP |
|---|---|---|---|
| 1 | 6 µs | 7 µs | 53 µs |
| 10,000 | 28.8 ms | 1.0 ms | 2.2 ms |

So hand over the whole list in **one** call. Then the library is almost 30 times faster than Python, and even HTTP is 13 times faster.

This changes the choice, too. With large portions, all bridges are quick enough, and you can take the one that is easiest to run: a small HTTP service, or a child process with one line of JSON per message. Both survive a crash on the other side. With a shared library, a panic in Go ends the Python process, and you need one build per platform.

Before all that: would NumPy do the job?

Lesson: [Go and Python](03-advanced/07_go_and_python.md)
</details>

## Data structures for DSA

**Q51. "All subsets", and the output is nonsense. Find the bug.**

```go
func subsets(nums []int) [][]int {
	var out [][]int
	var path []int
	var walk func(i int)
	walk = func(i int) {
		if i == len(nums) {
			out = append(out, path)
			return
		}
		path = append(path, nums[i])
		walk(i + 1)
		path = path[:len(path)-1]
		walk(i + 1)
	}
	walk(0)
	return out
}
```

<details><summary>Answer</summary>

For `[1 2 3]` it returns `[[3 3 3] [3 3] [3 3] [3] [3 3] [3] [3] []]`. The number and the lengths are right, the values aren't.

`out = append(out, path)` stores only the header. `path` is shortened and refilled all the time, in the same array, so later steps overwrite what the stored headers point to. Store a copy: `out = append(out, slices.Clone(path))`. Then the result is `[[1 2 3] [1 2] [1 3] [1] [2 3] [2] [3] []]`.

Python has the same trap, and there you write `out.append(path[:])`. In Rust you need `path.clone()` anyway, because you can't move the vector out.

Say the costs as well: there are 2ⁿ subsets with up to n values, so O(n · 2ⁿ) time, and the copies don't change that. The recursion is only n deep.

Lesson: [Slices and sorting for DSA](05-data-structures/02_slices_and_sorting_for_dsa.md), [Choosing the right structure](05-data-structures/12_choosing_the_right_structure.md)
</details>

**Q52. The type implements `heap.Interface` correctly. Why does this print `2 1` and not `1 2`?**

```go
h := &MinHeap{5, 2, 8}
heap.Push(h, 1)
fmt.Println(h.Pop(), heap.Pop(h))
```

<details><summary>Answer</summary>

`h.Pop()` is the **method**. It only removes the last element of the slice, whatever that is. The **function** `heap.Pop(h)` swaps the top with the last element, repairs the order and then calls the method. In your own code, `heap.` always stands in front.

There's a second mistake: `heap.Init(h)` is missing. `{5, 2, 8}` isn't a heap, because 5 is on top of 2. With `Init` and two calls of `heap.Pop`, the output is `1 2`.

Both mistakes give plausible numbers and no error. So test a heap by popping everything and comparing with a sorted copy.

How to say it in an interview: "`container/heap` contains the algorithm, my type contains the storage." If you may write your own heap, a generic one with `less func(a, b T) bool` is about 30 lines and avoids the `any` conversions. Python's `heapq` and Rust's `BinaryHeap` need less code here, and that's a fair point against Go.

Lesson: [Heaps and priority queues](05-data-structures/07_heaps_and_priority_queues.md)
</details>

**Q53. This breadth-first search finds only the direct neighbours. Why?**

```go
func reach(next map[string][]string, start string) []string {
	seen := map[string]bool{start: true}
	queue := []string{start}
	for _, node := range queue {
		for _, n := range next[node] {
			if !seen[n] {
				seen[n] = true
				queue = append(queue, n)
			}
		}
	}
	return queue
}
```

<details><summary>Answer</summary>

`range queue` looks at the header **once**, before the first round. At that time the length is 1. The appended nodes are in `queue`, but the loop doesn't know them. With the edges a → b, a → c, b → d and d → e it returns `[a b c]`.

Use a loop that reads the length again in each round:

```go
for i := 0; i < len(queue); i++ {
	node := queue[i]
```

Now the result is `[a b c d e]`. The other usual form is `for len(queue) > 0` with `node := queue[0]; queue = queue[1:]`.

In Python, a `for` loop over a growing list does see the new elements, so translated code breaks here without a message. In Rust, the borrow checker refuses the push during the loop.

What's right in the code: a node is marked when it **enters** the queue. If you mark it on the way out, it can be in the queue many times.

Lesson: [Graphs and union-find](05-data-structures/10_graphs_and_union_find.md)
</details>

**Q54. Design a leaderboard: set the score of a player, show the top 10, tell a player's rank. Which structures do you take in Go?**

<details><summary>Answer</summary>

Ask for the size first. For up to some ten thousand players, I'd take two structures: a `map[string]int` from name to score, and a **sorted slice** of entries.

- **Set**: find the old entry with `slices.BinarySearchFunc`, delete it, find the new place, insert it. The search is O(log n), moving the rest is O(n), but that's one fast copy of memory.
- **Top 10**: `sorted[:10]`, O(1).
- **Rank**: a binary search, O(log n).

The order must be unique, so equal scores are compared by name: `cmp.Or(cmp.Compare(b.Score, a.Score), cmp.Compare(a.Name, b.Name))` (`cmp.Or` since Go 1.22). Otherwise the search doesn't find the right entry.

A heap isn't enough, since it can't tell a rank. For millions of players: a balanced tree that stores the sizes of its subtrees, or a Fenwick tree that counts players per score, if scores are small whole numbers. The standard library has neither. In a real product, a sorted set in Redis does the job.

Lesson: [Binary search and sorted data](05-data-structures/03_binary_search_and_sorted_data.md), [Advanced structures](05-data-structures/11_advanced_structures.md)
</details>

**Q55. Translate to Go: the k most frequent words, equal counts in alphabetical order. In Python it's `sorted(count, key=lambda w: (-count[w], w))[:k]`.**

<details><summary>Answer</summary>

```go
func topWords(words []string, k int) []string {
	count := map[string]int{}
	for _, w := range words {
		count[w]++
	}
	keys := make([]string, 0, len(count))
	for w := range count {
		keys = append(keys, w)
	}
	slices.SortFunc(keys, func(a, b string) int {
		return cmp.Or(cmp.Compare(count[b], count[a]), cmp.Compare(a, b))
	})
	return keys[:min(k, len(keys))]
}
```

For `tea milk tea egg milk jam` and k = 3 the result is `[milk tea egg]`.

Go has no sort key, but a function that compares two elements. `cmp.Or` (Go 1.22) returns the first result that isn't 0, so it reads like a tuple. For descending order, swap `a` and `b`. The second criterion isn't optional: `keys` comes from a map in random order, and without it equal counts would change places from run to run.

Two details for the interviewer: `keys[:k]` panics if there are fewer words, therefore the `min`. And with m different words this is O(n + m log m). A heap of size k makes it O(n + m log k), which pays off only for large m and small k.

Lesson: [Slices and sorting for DSA](05-data-structures/02_slices_and_sorting_for_dsa.md), [Maps and sets](05-data-structures/05_maps_and_sets.md)
</details>

**Q56. Your solution has the right complexity, but it's too slow. What do you check in Go code?**

<details><summary>Answer</summary>

The usual suspects, most important first:

1. **A map where a slice would do.** For cells of a grid, numbered nodes or letters, use `[]bool` with the index `r*n+c`, or `[26]int`. Marking a million cells took about 140 ms with a `map[[2]int]bool` and 0.6 ms with a `[]bool` (31 December 2026, on the author's machine).
2. **A hidden loop inside a loop:** `slices.Contains`, `slices.Insert(s, 0, x)`, `strings.Contains`, or `s += x` with a long string.
3. **Conversions in the loop,** such as `[]rune(s)[i]`. Each round copies the whole text. Convert once.
4. **Output without a buffer.** 1,000 calls of `fmt.Fprintln` are 1,000 writes; with a `bufio.Writer` it was a single one. Reading is the same.
5. **Growing step by step** although the size is known: `make([]int, 0, n)`.
6. **A memo as a map** where a table fits.

If n is 10⁵ and the solution is O(n²), none of these points helps.

Lesson: [Complexity and DSA in Go](05-data-structures/01_complexity_and_dsa_in_go.md), [Choosing the right structure](05-data-structures/12_choosing_the_right_structure.md)
</details>

**Q57. Does this compile?**

```go
fib := func(n int) int {
	if n < 2 {
		return n
	}
	return fib(n-1) + fib(n-2)
}
fmt.Println(fib(10))
```

<details><summary>Answer</summary>

No: `undefined: fib`. With `:=`, the new name exists only **after** the statement. The function on the right side is part of the statement, so it can't see the name yet.

Declare first, assign afterwards:

```go
var fib func(n int) int
fib = func(n int) int {
```

It prints 55. You need this form all the time in DSA code, because an inner function can use `nums`, `memo` or `out` without parameters. Python allows recursion in an inner `def` directly. Rust closures can't call themselves directly, and there you write a separate `fn` with parameters.

Two more points. This version takes exponential time; a memo or two variables make it O(n). And a loop variable or a result that the closure changes is shared by all levels of the recursion, which is often what you want (`best`), and sometimes the bug (`path`).

Lesson: [Closures and iterators](02-intermediate/02_closures_and_iterators.md), [Trees and tries](05-data-structures/09_trees_and_tries.md)
</details>

## Python, Rust or Go?

**Q58. "Our Python API is slow. Let's rewrite it in Go." What do you ask before you agree?**

<details><summary>Answer</summary>

**Where does the time go?** If a request waits 180 of 200 ms for the database, a Go version takes about as long. Then an index, a cache or fewer queries help, in any language.

**What is slow?** Many open connections that mostly wait: asyncio can do that too. Calculations in plain Python: Go helps a lot, but NumPy might be enough. Much memory for many worker processes: here one Go process helps, since goroutines use all cores and share their memory.

**Can we do it in parts?** Move the busiest endpoint first, compare the numbers, then decide about the rest. A complete rewrite stops all other work and brings back old bugs.

**Who maintains it?** Two languages mean two sets of tools and libraries.

Besides speed, Go gives you one binary, checked types and simple concurrency. You lose the libraries for data and models, and quick experiments. Those parts stay in Python.

Lesson: [Why Go and setup](01-basics/01_why_go_and_setup.md), [Go and Python](03-advanced/07_go_and_python.md), [Go for data and AI](03-advanced/08_go_for_data_and_ai.md)
</details>

**Q59. A Rust developer joins your Go team. What does the Go compiler not check, and how do you make up for it?**

<details><summary>Answer</summary>

| Rust checks | In Go | What the team does |
|---|---|---|
| data races | compile fine | `go test -race` in CI, few shared variables |
| `Option` instead of null | nil pointers panic at run time | useful zero values, comma ok, return an error with "nothing" |
| all cases of a `match` | a `switch` may forget one | a `default` that reports it, a linter for constants |
| unused `Result` | an ignored error compiles | a linter such as `errcheck` |
| values that were moved | slices and maps stay shared | clone at the borders, document who owns the data |
| `Drop` closes things | `defer`, or it stays open | reviews, linters, tests that count connections |

In return they get quick builds, no lifetimes, and no split into `async` and other functions.

My advice: don't rebuild `Result` and iterator chains. Write the plain loop and `if err != nil`. And always run the race detector. It replaces a part of the compiler, but only for code that your tests execute.

Lesson: [Sync and the memory model](02-intermediate/05_sync_and_the_memory_model.md), [Idiomatic Go and project layout](02-intermediate/09_idiomatic_go_and_project_layout.md)
</details>

**Q60. Three projects: a pipeline that trains a model, a gateway in front of several model servers, and a parser that runs inside other programs. Which language for which, and why?**

<details><summary>Answer</summary>

**Training pipeline: Python.** The libraries are there, and the heavy work runs in C++ and on the GPU anyway.

**Gateway: Go.** It holds thousands of open connections, passes on streams, limits rates and repeats failed calls. That's what goroutines, `net/http` and `context` were made for. The pauses of the garbage collector are tiny compared with the time that a model needs. Rust could do it too, with more effort, and Python is fine for a small one.

**Embedded parser: Rust.** A library without a runtime can be used from C, Python and many others. A Go library brings its scheduler and garbage collector into the foreign process. And safe Rust rules out memory errors with input from strangers.

The reasons matter more than the names. Ask back: what does the team know, how long will it live, and which failure is the most expensive? If the team knows only one of the languages well, that can outweigh everything else.

Lesson: [Go for data and AI](03-advanced/08_go_for_data_and_ai.md), [Model gateway](04-projects/03_model_gateway.md)
</details>

## Where to practise

- The [exercises](README.md#curriculum) of the lessons: each one has a test, `go test ./exercises/b04...` in the folder `13-go/code`.
- The projects: [CLI tool](04-projects/01_cli_tool.md), [key-value store](04-projects/02_key_value_store.md) and [model gateway](04-projects/03_model_gateway.md). Be ready to explain one of them for ten minutes, with the decisions that you made.
- The [DSA track](../08-dsa/README.md): every lesson ends with a section "In Go", with tested templates. Solve a problem in Python first, then again in Go.
- [A Tour of Go](https://go.dev/tour/): the exercises on slices, maps, readers and web crawling are good warm-ups.
- [Go by Example](https://gobyexample.com/): short programs for a quick look before an interview.
- [100 Go Mistakes](https://100go.co/): a summary of typical mistakes. Cover the solution and explain it yourself.
- [Exercism, Go track](https://exercism.org/tracks/go): small tasks with tests and, if you like, a mentor.
- [Go Code Review Comments](https://go.dev/wiki/CodeReviewComments): what reviewers look for. Useful for all "find the bug" questions.
