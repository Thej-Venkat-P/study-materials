# Errors, defer and panic — handle failure where you can see it

**13 · Go › Basics · Lesson 08** · ~80 min · Level: Core · Prerequisites: [Interfaces](07_interfaces.md), [Structs, methods and pointers](06_structs_methods_and_pointers.md), [Python errors and exceptions](../../01-python/01-basics/13_errors_and_exceptions.ipynb), [Rust error handling](../../09-rust/01-basics/11_error_handling.md) · updated: 2026-12-30

> **Run the example** (from `13-go/code`): `go run ./examples/b08...`
> **Check your exercises:** `go test ./exercises/b08...`, one exercise only: `go test ./exercises/b08... -run TestSave` · solutions in `code/solutions/b08_errors_defer_and_panic/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Return and check errors in the usual Go style, and add context with `%w`.
- Choose between a plain error, a sentinel error and an error type.
- Find an error inside a chain with `errors.Is` and `errors.AsType`.
- Say in which order deferred calls run, and when their arguments are evaluated.
- Close a file so that no error gets lost.
- Explain what `panic` and `recover` do, and when they're the right tool.

## Big picture

In Python an error flies. `raise` leaves the function, and the next fitting `except` catches it, maybe five levels up. In Go an error is an ordinary value that a function returns, like a number. Nothing flies. If you want the caller to know, you hand it over yourself.

Compare two ways to report a problem at work. An exception is a fire alarm: everybody drops what they're doing until somebody turns it off. A Go error is a note on the desk of the person who gave you the job. They read it and decide. The note is less exciting, but you always know who has it.

| | Python | Rust | Go |
|---|---|---|---|
| Normal failure | exception | `Result<T, E>` | second return value of type `error` |
| Passing it on | automatic | `?` | `if err != nil { return err }` |
| Can you see in the signature that a function may fail? | no | yes | yes |
| What if you forget it? | the program stops with a traceback | the compiler makes you deal with it before you get the value | nothing happens, and you work with a zero value |
| Bug in the program | exception | `panic!` | `panic` |

The last but one row is Go's weak spot, so checking errors is a habit that you have to build.

## 1. Errors are values

`error` is an interface with one method, `Error() string`. A function that may fail returns one as its last result, and `nil` means "no error".

```go
func double(text string) (int, error) {
	n, err := strconv.Atoi(text)
	if err != nil {
		return 0, err
	}
	return 2 * n, nil
}
```

```text
42 <nil>
0 strconv.Atoi: parsing "tea": invalid syntax
```

**What just happened:** `Atoi` returned a number and an error. For "tea" the error wasn't nil, so `double` passed it on together with a zero value. For "21" it went on.

The pattern has a shape that you'll see thousands of times: check at once, leave early, and keep the normal path on the left without `else`. When a function returns an error that isn't nil, don't use the other results, unless its documentation says that they mean something.

If you store the error and never look at it, the compiler often helps, because an unused variable is a mistake: `declared and not used: err`. It doesn't help if you ignore all the results, as in `f.Close()` on a line of its own, or if you write `n, _ := …`.

## 2. Adding context

"out of stock" alone is a poor message. Which item? Whose order? Every level can add what it knows:

```go
// ErrOutOfStock says that nothing is left of an item.
var ErrOutOfStock = errors.New("out of stock")
```

```go
func order(customer, item string) error {
	if err := take(item); err != nil {
		return fmt.Errorf("order for %s: take %q: %w", customer, item, err)
	}
	return nil
}
```

```text
<nil>
order for Bob: take "coffee": out of stock
true
```

**What just happened:** `fmt.Errorf` built a new error whose text contains the old one. The verb `%w` ("wrap") also keeps a reference to the old error. `errors.Unwrap` gives it back, and that's the `true` in the last line.

The result is a chain:

```mermaid
flowchart LR
    A["*fmt.wrapError<br/>order for Bob: take coffee: out of stock"] -->|"Unwrap()"| B["ErrOutOfStock<br/>out of stock"]
    B -->|"nothing inside"| C["end of the chain"]
```

Read the text from left to right, and you get the way through the program. That's why Go messages start with a small letter, have no full stop, and don't say "failed to" at every level. There's no stack trace, so the words that you add are all you have.

## 3. Asking "is it this error?"

A package-level variable such as `ErrOutOfStock` is a **sentinel error**. Callers compare with it. The names start with `Err`.

```go
err := order("Bob", "coffee")
fmt.Println(err == ErrOutOfStock, errors.Is(err, ErrOutOfStock))

flat := fmt.Errorf("order failed: %v", ErrOutOfStock) // %v keeps only the text
fmt.Println(errors.Is(flat, ErrOutOfStock))

_, err = os.Open("no-such-file.txt")
fmt.Println(err)
fmt.Println(errors.Is(err, fs.ErrNotExist))
```

```text
false true
false
open no-such-file.txt: no such file or directory
true
```

**What just happened:**

- `==` compares only the outermost error, which is the wrapper. `errors.Is` walks along the chain. So always use `errors.Is`.
- With `%v` the chain is cut. The text looks the same, but `errors.Is` finds nothing.
- The standard library plays by the same rules. `fs.ErrNotExist` is Go's `FileNotFoundError`.

`%w` is a promise. Once callers check for the inner error, you can't replace it without breaking them. If the cause is an internal detail (the database driver that you use today), cut the chain with `%v` on purpose.

## 4. Error types: when the caller needs data

A sentinel says only "this happened". If the caller needs numbers or names, write a type:

```go
// LimitError says how much was wanted and how much is allowed.
type LimitError struct {
	Wanted, Max int
}

func (e *LimitError) Error() string {
	return fmt.Sprintf("%d is over the limit of %d", e.Wanted, e.Max)
}
```

```go
err := withdraw(800)
fmt.Println(err)

if limit, ok := errors.AsType[*LimitError](err); ok { // since Go 1.26
	fmt.Println("try", limit.Max, "instead of", limit.Wanted)
}

var limit *LimitError // the older form
if errors.As(err, &limit) {
	fmt.Println("the same:", limit.Max)
}
```

```text
withdraw: 800 is over the limit of 500
try 500 instead of 800
the same: 500
```

**What just happened:** `errors.AsType` walked along the chain, found an error of the type `*LimitError` and returned it with its fields. It's a type assertion that looks through the wrappers.

`errors.AsType` is new in Go 1.26. The release notes call it type-safe, faster and mostly easier to use than `errors.As`. You'll still meet `errors.As` in most existing code. It needs a variable first and takes its address. A wrong argument there compiles and panics at run time, and only `go vet` warns you. With `AsType` the compiler finds the mistake:

```console
LimitError does not satisfy error (method Error has pointer receiver)
```

That message means: ask for `*LimitError`, with the star, because the method belongs to the pointer.

If your type contains another error, add a method `Unwrap() error`, and `errors.Is` can look inside. Exercise 3 does that.

| The caller wants to … | Use |
|---|---|
| show or log the message | `errors.New`, `fmt.Errorf` |
| react to one certain case | a sentinel `ErrX` and `errors.Is` |
| read details | a type `XError` and `errors.AsType` |

## 5. Several errors at once

Whoever fills in a form wants to see all mistakes, not only the first:

```go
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
```

```text
true
the name is missing
99 is over the limit of 10
true
```

**What just happened:** without problems, `errors.Join` returned nil, so the good case needs no extra `if`. With two problems it made one error with one line of text for each. `errors.Is` and `errors.AsType` search all branches, and the last `true` shows that the `LimitError` was found. Python has `ExceptionGroup` for this.

## 6. `defer`

`defer` in front of a call means: run this when the surrounding function ends, however it ends.

```go
step := 1
defer fmt.Println("first defer, step was", step) // the argument is evaluated now
defer func() { fmt.Println("second defer, step is", step) }()
for i := range 3 {
	defer fmt.Print("loop ", i, "\n")
}
step = 2
fmt.Println("end of the function")
```

```text
end of the function
loop 2
loop 1
loop 0
second defer, step is 2
first defer, step was 1
```

**What just happened:** three rules, all visible here.

1. **Last in, first out.** The latest `defer` runs first. That's what you want: open A, open B, then close B, close A.
2. **Arguments are evaluated at the `defer` line.** "first defer" printed 1, although `step` was 2 at the end.
3. **A closure reads its variables when it runs.** "second defer" printed 2.

A fourth rule follows from the loop: `defer` waits for the end of the **function**, not of the block. If you open 10,000 files in a loop with `defer f.Close()`, all stay open until the function returns. Move the body of the loop into its own function.

Python's `with` and Rust's `Drop` do the same job, but they're tied to a block or to a value. In Go you write the `defer`, directly below the line that opened the thing.

## 7. `defer` can change the result

If the results have names, a deferred closure can read and change them after `return`:

```go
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
```

```text
4 <nil>
0 half(7): odd number
```

**What just happened:** `return 0, errors.New(…)` first stored both values in `result` and `err`. Then the deferred function ran and wrapped `err`. Only then did the caller get the values. With unnamed results there'd be nothing for the closure to change.

This is handy if a function has five places that return an error and all need the same context. The next section shows the most important use.

## 8. Closing files

When you write a file, the data may reach the disk only at `Close`, and `Close` can fail, for example on a full network drive. A plain `defer f.Close()` throws that error away. The function reports success, and the file is incomplete.

```go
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
```

```text
<nil>
buy milk <nil>
```

**What just happened:** `Close` runs in every case, and its error ends up in the result. If writing and closing both fail, `errors.Join` keeps both. If neither fails, it returns nil.

Note the position of the `defer`: **after** the error check. If `Create` fails, there's nothing to close.

For files that you only **read**, the simple `defer f.Close()` is fine. No data can be lost there.

## 9. `panic` and `recover`

A panic is for things that must not happen: an index out of range, a nil pointer, a write to a nil map. The function stops, its deferred calls run, then those of its caller, and so on. If nobody stops the panic, the program ends:

```console
deferred calls still run
panic: runtime error: index out of range [0] with length 0

goroutine 1 [running]:
main.first(...)
	main.go:6
main.main()
	main.go:11 +0x53
exit status 2
```

`recover` stops a panic. It works only when it's called directly in a deferred function:

```go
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
```

```go
err := safely(func() {
	defer fmt.Println("deferred calls still run")
	fmt.Println(first(nil))
	fmt.Println("never printed")
})
fmt.Println(err)
fmt.Println(safely(func() {}))
```

```text
deferred calls still run
recovered: runtime error: index out of range [0] with length 0
<nil>
```

**What just happened:** `first(nil)` panicked. The rest of `f` was skipped, but its deferred call ran. Then the deferred function of `safely` called `recover`, got the panic value and stored an error in the named result. The program went on after the call of `safely`, not after the line that panicked.

**When to panic:** almost never in your own code. The good cases are:

- a state that only a bug can produce ("this switch covers all cases"),
- start-up code that can't go on, in functions called `MustX`, such as `regexp.MustCompile` with a fixed pattern.

**When to recover:** at a border where one failed job shouldn't stop the others. `net/http` does this for each request. Don't use the pair as `try` and `except`.

Two limits: `recover` can't reach into another goroutine. A panic in a goroutine without its own `recover` ends the **whole** program. And `os.Exit` and `log.Fatal` end the program without running any `defer`.

## From Python and Rust

| Task | Python | Rust | Go |
|---|---|---|---|
| Fail | `raise ValueError("odd")` | `Err("odd".into())` | `return 0, errors.New("odd")` |
| Pass it on | nothing to write | `f()?` | `if err != nil { return err }` |
| Add context | `raise X("…") from e` | `.map_err(…)`, `.context("…")` of `anyhow` | `fmt.Errorf("…: %w", err)` |
| Catch one kind | `except KeyError:` | `match` on the error enum | `errors.Is`, `errors.AsType` |
| Several at once | `ExceptionGroup` | a `Vec` of errors | `errors.Join` |
| Clean up | `with`, `finally` | `Drop` | `defer` |
| Stop because of a bug | `assert`, any exception | `panic!` | `panic` |
| Catch that | `except Exception:` | `catch_unwind`, rarely | `recover` in a `defer` |
| "I'm sure it works" | – | `.unwrap()` | `MustX` functions, by convention |

**The shift from Python.** You no longer ask "what might this raise?", because the signature tells you that it can fail. In exchange, every call that can fail gets three more lines. Don't save them by panicking: other Go programmers don't expect a function to panic for a missing file. And don't log an error **and** return it, or it shows up three times in the log. Either handle it or pass it on.

**The shift from Rust.** `(T, error)` looks like `Result<T, E>`, but it's a pair and not a choice between two. You can read the value without checking the error, and no compiler stops you. There's no `?` either. The Go team looked at many proposals for a shorter form and wrote in 2025 that it won't pursue any for the foreseeable future ([blog post](https://go.dev/blog/error-syntax)). Error enums with an exhaustive `match` don't exist. Document which sentinels and types your function may return.

## Visualize it

This is the way of the panic in section 9, step by step:

```mermaid
sequenceDiagram
    participant M as main
    participant S as safely
    participant F as f
    participant I as first
    M->>S: call
    S->>S: defer the function with recover
    S->>F: call
    F->>F: defer Println
    F->>I: first(nil)
    I--xF: panic, no deferred calls here
    F->>F: run deferred Println
    F--xS: the panic goes on
    S->>S: run deferred function, recover stops the panic
    S->>M: normal return with err set
```

**Reading the diagram:** solid arrows are normal calls and returns. The arrows with a cross are the panic on its way up. At each level the deferred calls run first. After `recover`, `safely` returns like any other function, and `main` never notices that there was a panic.

## Common mistakes

- **Comparing with `==` or searching in the text of an error.** Wrapping breaks the first, a new wording breaks the second. → `errors.Is` and `errors.AsType`.
- **Using `%v` where callers need the cause.** → `%w`, unless you want to hide it.
- **`defer f.Close()` before the error check.** If opening failed, `f` is nil. → Check first, then defer.
- **`defer` in a long loop.** Nothing is closed until the function ends. → Put the body into a function.
- **Ignoring the error of `Close` after writing.** → Join it into a named result.
- **Expecting a deferred call to see later values.** `defer log(time.Since(start))` measures nothing, because the argument is evaluated at once. → `defer func() { log(time.Since(start)) }()`.
- **Creating an error and dropping it.** `fmt.Errorf("lost: %w", e)` on its own line does nothing. `go vet` reports `result of fmt.Errorf call not used`. → `return` it.
- **Recovering everywhere.** The program goes on in a state that nobody planned. → Let bugs crash, and recover only at the border of a job.

## Interview corner

**Q1. Why does Go use return values for errors and not exceptions?**

<details><summary>Answer</summary>

So that failure is part of the normal flow: you see in the signature that a function can fail and at the call what happens then. No hidden path leaves the function in the middle. The price is more code, and the compiler doesn't force you to check. Panics exist too, but for bugs and not for expected failures.
</details>

**Q2. What is the difference between `errors.Is` and `errors.As` (or `errors.AsType`)?**

<details><summary>Answer</summary>

Both search the whole tree of wrapped errors. `errors.Is(err, target)` asks for one certain **value**, such as `fs.ErrNotExist`. `errors.As` and `errors.AsType` ask for a **type** and return the error of this type, so that you can read its fields. `AsType[E]` came with Go 1.26. It returns `(E, bool)`, and the compiler checks the type.
</details>

**Q3. When do you wrap with `%w`, and when do you use `%v`?**

<details><summary>Answer</summary>

`%w` if callers should be able to check for the cause. The cause then belongs to your API. `%v` if it's an internal detail, for example at the border of a service, where you don't want to show which database driver is behind it. In both cases add what the caller doesn't know yet, such as an ID or a file name.
</details>

**Q4. In which order do deferred calls run, and when are the arguments evaluated?**

<details><summary>Answer</summary>

In reverse order, when the function returns or panics. The arguments are evaluated when the `defer` statement is executed. A closure without arguments reads its variables when it runs. So `for i := range 3 { defer fmt.Print(i) }` prints 210.
</details>

**Q5. How can a deferred function change what a function returns?**

<details><summary>Answer</summary>

With named results. `return x` stores `x` in the named result, then the deferred functions run, and then the caller gets the result. A deferred closure may assign to it in between. This is used to add the error of `Close` and to turn a panic into an error.
</details>

**Q6. What happens if a goroutine panics?**

<details><summary>Answer</summary>

Its deferred calls run. If none of them recovers, the whole program ends with a stack trace and exit code 2, even if `main` has a `recover`. Each goroutine needs its own. Servers such as `net/http` recover per request, but not in goroutines that you start inside a handler.
</details>

**Q7. Is it fine to use `panic` for errors inside a package?**

<details><summary>Answer</summary>

It's possible for deeply nested code such as a parser, if the package recovers at its public functions and returns an ordinary error. A panic shouldn't cross the border of a package for an expected failure. The usual exceptions are `MustX` functions for values that are fixed in the program.
</details>

## Exercises

Open `code/exercises/b08_errors_defer_and_panic/exercises.go`. All tests fail at the start.

### Exercise 1 — a port number (easy)

`ParsePort(text)` returns a number between 1 and 65535. If `strconv.Atoi` fails, wrap its error. If the number is out of range, wrap `ErrPortRange`. The text of the error must contain the input. (`TestParsePort`)

<details><summary>Solution</summary>

```go
func ParsePort(text string) (int, error) {
	port, err := strconv.Atoi(text)
	if err != nil {
		return 0, fmt.Errorf("parse port: %w", err)
	}
	if port < 1 || port > 65535 {
		return 0, fmt.Errorf("parse port %q: %w", text, ErrPortRange)
	}
	return port, nil
}
```
The error of `strconv` already contains the input, so the first message doesn't repeat it. `errors.Is(err, strconv.ErrSyntax)` works through two levels: your wrapper and the `*strconv.NumError`.
</details>

### Exercise 2 — all problems at once (medium)

`ParsePorts(texts)` returns the good ports in order and all errors together. Without errors the result must be nil. (`TestParsePorts`)

<details><summary>Solution</summary>

```go
func ParsePorts(texts []string) ([]int, error) {
	var ports []int
	var problems []error
	for _, text := range texts {
		port, err := ParsePort(text)
		if err != nil {
			problems = append(problems, err)
			continue
		}
		ports = append(ports, port)
	}
	return ports, errors.Join(problems...)
}
```
Here both results are useful at the same time, which is unusual in Go. The comment of the function has to say so, and it does.
</details>

### Exercise 3 — an error with a field (medium)

Give `*FieldError` its text `field: message` and one more method, so that `errors.Is` finds the error inside. `WrongField(err)` returns the name of the field, or an empty string. (`TestFieldError`)

<details><summary>Solution</summary>

```go
func (e *FieldError) Error() string { return e.Field + ": " + e.Err.Error() }

// Unwrap lets errors.Is and errors.AsType look at the error inside.
func (e *FieldError) Unwrap() error { return e.Err }

// WrongField returns the name of the wrong field, or "" if err has no FieldError in its chain.
func WrongField(err error) string {
	if e, ok := errors.AsType[*FieldError](err); ok {
		return e.Field
	}
	return ""
}
```
Nobody tells the package `errors` about your type. It checks with a type assertion whether there's an `Unwrap` method, as in [lesson 07](07_interfaces.md). A nil error is fine too: `AsType` returns false.
</details>

### Exercise 4 — repair Save (medium)

`Save` has two bugs. When writing fails, the file stays open. When closing fails, nobody hears about it. Repair both, and if both steps fail, return both errors. (`TestSave`)

<details><summary>Solution</summary>

```go
func Save(w io.WriteCloser, text string) (err error) {
	defer func() { err = errors.Join(err, w.Close()) }()
	_, err = io.WriteString(w, text)
	return err
}
```
The result needs a name, otherwise the deferred function couldn't change it. The test uses a fake file whose `Write` and `Close` fail on request. That works because `Save` asks for an interface and not for an `*os.File`.
</details>

### Exercise 5 — from panic to error (medium)

`Safely(f)` runs `f` and returns nil or an error. If the panic value is itself an error, `errors.Is` must find it in the result. (`TestSafely`)

<details><summary>Solution</summary>

```go
func Safely(f func()) (err error) {
	defer func() {
		switch r := recover().(type) {
		case nil:
		case error:
			err = fmt.Errorf("panic: %w", r)
		default:
			err = fmt.Errorf("panic: %v", r)
		}
	}()
	f()
	return nil
}
```
`recover` returns an `any`, so a type switch fits. `%w` works only for errors, and that's why the cases are separate. Run-time panics such as a nil map write are errors too, of the type `runtime.Error`.
</details>

### Exercise 6 — try again (hard)

`Retry(n, f)` calls `f` until it succeeds, at most `n` times. If the error is an `ErrPermanent`, stop at once. The final error wraps the last error and contains the number of attempts. (`TestRetry`)

<details><summary>Solution</summary>

```go
func Retry(n int, f func() error) error {
	for attempt := 1; ; attempt++ {
		err := f()
		if err == nil {
			return nil
		}
		if attempt == n || errors.Is(err, ErrPermanent) {
			return fmt.Errorf("gave up after attempt %d: %w", attempt, err)
		}
	}
}
```
`==` instead of `errors.Is` would miss the wrapped `ErrPermanent` in the test. A real version also waits between the attempts, longer each time, and stops when the caller cancels. Lesson 04 of the intermediate section has the tools for that.
</details>

## Recap

- An error is a value of the interface `error`, returned last. `nil` means success. Check it at once.
- Add context with `fmt.Errorf("…: %w", err)`. `%w` keeps the chain, `%v` cuts it.
- `errors.Is` looks for a value, `errors.AsType` (1.26) for a type, `errors.Join` packs several into one.
- Deferred calls run last in, first out, at the end of the function. Their arguments are evaluated at the `defer` line.
- A deferred closure can change named results. Use this to report the error of `Close` after writing.
- `panic` is for bugs. `recover` works only directly in a deferred function and only in its own goroutine.
- Handle an error or return it. Don't do both.

## Go deeper

- [Error handling and Go](https://go.dev/blog/error-handling-and-go) — the basic idea, from the Go team.
- [Working with Errors in Go 1.13](https://go.dev/blog/go1.13-errors) — wrapping, `Is` and `As`, and when not to wrap.
- [Errors are values](https://go.dev/blog/errors-are-values) — Rob Pike shows how to write fewer `if err != nil`.
- [Defer, Panic, and Recover](https://go.dev/blog/defer-panic-and-recover) — the three rules of `defer` with examples.
- [On | No syntactic support for error handling](https://go.dev/blog/error-syntax) — why there's no `?` (2025).
- [Package errors](https://pkg.go.dev/errors) — short, worth reading completely; `AsType` is explained there.
- [Google Go Style: errors](https://google.github.io/styleguide/go/best-practices#error-handling) — advice on wrapping and on messages.
- LeetCode has no problems about errors, but a stack behaves like `defer`: [Valid Parentheses](https://leetcode.com/problems/valid-parentheses/) (Easy) · [Simplify Path](https://leetcode.com/problems/simplify-path/) (Medium).

**Next:** [lesson 09 — Packages, modules and tooling](09_packages_modules_and_tooling.md).
