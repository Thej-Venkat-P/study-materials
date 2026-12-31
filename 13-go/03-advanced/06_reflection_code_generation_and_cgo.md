# Reflection, code generation and cgo — the tools below the surface, and what each one costs

**13 · Go › Advanced · Lesson 06** · ~60 min · Level: Stretch · Prerequisites: [Generics](../02-intermediate/01_generics.md), [I/O, files, JSON and time](../02-intermediate/07_io_files_json_and_time.md), [Packages, modules and tooling](../01-basics/09_packages_modules_and_tooling.md) · updated: 2026-12-31

> **Run the example** (from `13-go/code`): `go run ./examples/a06...`, and without C: `CGO_ENABLED=0 go run ./examples/a06...`
> **Benchmarks:** `go test -bench=. ./examples/a06...`
> **Check your exercises:** `go test ./exercises/a06...` · solutions in `code/solutions/a06_reflection_code_generation_and_cgo/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Read struct tags with `reflect`, as `encoding/json` does, and know what it costs.
- Generate code with `go generate`, and put files into the binary with `embed`.
- Choose files with build tags.
- Say what `unsafe` allows, and recognise the bug that it invites.
- Call a C function, and explain why most Go projects avoid it.

## Big picture

`json.Marshal` accepts any struct, although nobody told it about yours. How? There are two moments at which a program can work with types it doesn't know: **while it runs** (reflection) and **before it's compiled** (generated code). This lesson shows both, and then two doors that lead out of Go's safe world.

```mermaid
flowchart LR
    A["go generate<br/>writes .go files"] --> B["go build<br/>build tags choose files<br/>embed adds data<br/>cgo calls the C compiler"]
    B --> C["the program runs<br/>reflect looks at types"]
```

Reflection is like a customs officer who opens every parcel to see what's inside. It works for all parcels, and it takes time. Generated code is a label that somebody wrote beforehand.

## 1. Reading struct tags

A tag is a text behind a field. The compiler stores it and does nothing with it:

```go
type SignUp struct {
	Name string `check:"required,max=10"`
	Age  int    `check:"max=130"`
	Note string
}
```

The package `reflect` makes types and values visible at run time. A validator for any struct needs one loop:

```go
func Check(v any) error {
	val := reflect.ValueOf(v)
	if val.Kind() != reflect.Struct {
		return fmt.Errorf("check: want a struct, got %T", v)
	}
	var problems []error
	for field, value := range val.Fields() { // an iterator, since Go 1.26
		for rule := range strings.SplitSeq(field.Tag.Get("check"), ",") {
			if err := apply(rule, value); err != nil {
				problems = append(problems, fmt.Errorf("%s: %w", field.Name, err))
			}
		}
	}
	return errors.Join(problems...)
}
```

```text
Name string required,max=10
<nil>
Name: 12 is more than 10
Age: 200 is more than 130
Name: missing
check: want a struct, got int
```

**What just happened:** `reflect.ValueOf` unpacked the `any`. `Fields` gave us each field twice: its description (name, type, tag) and its value. `apply` then asks for the `Kind`, the basic form of a type, and reads the value with `value.Int()` or `value.String()`. Older code writes the loop as `for i := range val.NumField()`.

What the compiler used to check now happens at run time. A method for the wrong kind panics, and so does reading a private field:

```console
panic: reflect.Value.Interface: cannot return value obtained from unexported field or method
```

A misspelt rule is found only when the code runs. `go vet` checks at least the form of the tag, here for `check:required` without quotes:

```console
struct field tag `check:required` not compatible with reflect.StructTag.Get: bad syntax for struct tag value
```

**The price.** On the author's machine (31 December 2026, medians of 5 runs), `Check` takes about 320 ns and 5 allocations for a valid form. The same rules written by hand take 4 ns and none. For one HTTP request that's nothing. In an inner loop it's a lot.

## 2. Changing a value

```go
form := SignUp{Name: "Ada"}
age := reflect.ValueOf(&form).Elem().FieldByName("Age") // the pointer is the way in
fmt.Println("through a pointer:", age.CanSet())
age.SetInt(36)
fmt.Println(form)
// ...
reflect.ValueOf(form).FieldByName("Age").SetInt(37) // a copy: nobody would see the change
```

```text
through a pointer: true
{Ada 36 }
panic: reflect: reflect.Value.SetInt using unaddressable value
```

**What just happened:** Go passes copies, also to `reflect.ValueOf`. A change to the copy would be lost, so `reflect` refuses. That's why `json.Unmarshal` wants a pointer.

**When to use it:** for libraries that must work with types they've never seen. If you know the types, use an interface. If the code is the same for all types, use generics.

## 3. Generated code

The second way: a program writes Go code, and you commit the result. A comment says how:

```go
//go:generate go run gen.go Status status.go

// Status is the state of an order.
type Status int
```

`go generate ./...` looks for such comments and runs the commands. Our generator, `gen.go`, reads `status.go` with `go/parser`, collects the constants and writes `status_string.go`:

```go
// Code generated by gen.go from status.go; DO NOT EDIT.
// ...
func (v Status) String() string {
	switch v {
	case Open:
		return "open"
```

```text
open paid shipped Status(7)
```

**What just happened:** there's no magic at run time, only a `switch` that you can read and debug. The first line has a fixed form, so editors and linters know that a machine wrote the file. The well-known generator for this job is [`stringer`](https://pkg.go.dev/golang.org/x/tools/cmd/stringer). `protoc` for gRPC and `sqlc` for SQL work in the same way.

`go build` **never** runs `go generate`. If somebody adds a constant and forgets it, the old code stays. So let the CI run it and fail if `git diff --exit-code` finds a change. Since Go 1.24, `go.mod` can list generators with a version (`tool` lines), and `go tool stringer` runs exactly that one.

## 4. Files inside the binary

```go
//go:embed letters/*.txt
var letters embed.FS // a small read-only file system inside the binary

func letter(s Status, name string) (string, error) {
	text, err := letters.ReadFile("letters/" + s.String() + ".txt")
	return strings.ReplaceAll(string(text), "{name}", name), err
}
```

```text
[letters/paid.txt letters/shipped.txt]
Dear Ada,
your order is on its way.
<nil>
open letters/open.txt: file does not exist
```

**What just happened:** `go build` copied the files into the program. You ship one file, with its templates, web pages and SQL migrations inside. For a single file, a `string` or `[]byte` is enough, together with `import _ "embed"`. A pattern without a match stops the build: `pattern missing.txt: no matching files found`. Files outside the package folder can't be embedded. And everybody who has the binary can read them, so no secrets.

## 5. Build tags

A line at the top of a file decides whether it belongs to the build. The example has the function `Sum` twice:

| File | First line | Used when |
|---|---|---|
| `sum_cgo.go` | `//go:build cgo` | cgo is switched on |
| `sum_pure.go` | `//go:build !cgo` | cgo is switched off |
| `gen.go` | `//go:build ignore` | never; only `go run gen.go` uses it |

Conditions can be combined: `//go:build linux && !arm64`. A file name such as `open_windows.go` works like a tag. Tags of your own are switched on with `go test -tags=integration`. Keep in mind that `go vet` and your editor see only the files for the current settings. `GOOS=windows go vet ./...` looks at the others.

## 6. `unsafe`

Converting `[]byte` to `string` copies, because a string must never change. For 10,000 bytes that took about 1 µs on the author's machine. `unsafe` can skip the copy:

```go
data := []byte("tea")
safe := string(data)
fast := unsafe.String(unsafe.SliceData(data), len(data)) // points into data
data[0] = 's'
fmt.Println("safe:", safe, "| fast:", fast)
```

```text
safe: tea | fast: sea
```

**What just happened:** a "constant" string changed. `fast` and `data` share the memory, and you have to **promise** that nobody writes to `data` any more. The compiler relies on it. A map with such a key would lose it.

`unsafe.Pointer` converts between pointer types, and the [documentation](https://pkg.go.dev/unsafe#Pointer) lists six patterns that are valid. Everything else is a bug, even if it works today. The typical one is to keep an address as a number:

```go sketch
address := uintptr(unsafe.Pointer(&x[0])) + 4
p := (*int32)(unsafe.Pointer(address))
```

```console
main.go:11:16: possible misuse of unsafe.Pointer
```

For the garbage collector, a `uintptr` is only a number. It doesn't keep `x` alive, and it isn't corrected when a stack moves. `unsafe.Add(ptr, 4)` does the same thing correctly. Most Go programmers never need the package, apart from the harmless `unsafe.Sizeof`.

## 7. Calling C

With `import "C"`, the comment directly above it is C code:

```go
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

static int64_t sum(const int32_t *v, size_t n) {
	int64_t total = 0;
	for (size_t i = 0; i < n; i++) total += v[i];
	return total;
}
// ...
import "C"
```

```go
// Sum adds the numbers in C.
func Sum(v []int32) int64 {
	// C gets a pointer to our memory, and only for the time of this call.
	return int64(C.sum((*C.int32_t)(unsafe.SliceData(v)), C.size_t(len(v))))
}

// Length asks the C library for the length of a text.
func Length(s string) int {
	c := C.CString(s) // malloc and copy; the garbage collector knows nothing about it
	defer C.free(unsafe.Pointer(c))
	return int(C.strlen(c))
}
```

```text
sum: 10 | length: 3
```

Three rules cover most cases:

1. **C types are their own types.** `C.int` isn't `int`, so convert in both directions.
2. **What C allocates, you free.** That includes `C.CString`.
3. **C may use a Go pointer only during the call**, and the memory behind it must not contain other Go pointers. The runtime checks the second part:

```console
panic: runtime error: argument of cgo function has Go pointer to unpinned Go pointer
```

What does a call cost? The goroutine has to move to a stack that C can use, and the scheduler must know about it. Author's machine, 31 December 2026, medians of 5 runs, C compiled with `-O3`:

| | C | Go |
|---|---|---|
| a function that adds two numbers | 26 ns | 0.6 ns (not inlined) |
| sum of 10 numbers | 27 ns | 2.8 ns |
| sum of 100,000 numbers | 12.5 µs | 24.7 µs |

The call itself costs about 26 ns. With ten numbers it's all you see. With 100,000 numbers it doesn't matter any more, and `gcc -O3` was twice as fast here, because it adds several numbers per instruction. So cross the border rarely, with much work each time.

The speed is seldom the reason to avoid cgo. These are:

- **Cross-compiling.** `GOOS=windows GOARCH=arm64 go build` needs nothing but Go. With cgo you need a C compiler for every target.
- **One static file.** With cgo, the binary usually needs a C library at run time ([lesson 05](05_services_in_production.md)).
- **Tools and safety.** The race detector and `pprof` see little of the C code. A memory bug there breaks the whole program.
- **Threads.** A goroutine in a C call keeps a thread of the operating system busy.

That's why people write things again in pure Go: `modernc.org/sqlite` in [Databases and SQL](04_databases_and_sql.md) is SQLite, translated from C to Go by a program. Use cgo when a large, good C library exists and nobody has done that.

## From Python and Rust

| Task | Python | Rust | Go |
|---|---|---|---|
| look at types at run time | `getattr`, `vars`, `inspect` | hardly possible (`Any` for known types) | `reflect` |
| code for each struct | decorators, `dataclasses` | `#[derive(…)]`, procedural macros | `go generate`, or `reflect` |
| rules at a field | `Annotated[int, …]`, Pydantic | `#[serde(rename = "…")]` | a struct tag, a plain text |
| a file inside the program | `importlib.resources` | `include_str!` | `//go:embed` |
| code for one platform | `if sys.platform == …` | `#[cfg(target_os = "…")]` | `//go:build` or the file name |
| step outside the rules | `ctypes` | an `unsafe` block | the package `unsafe` |
| call C | `ctypes`, `cffi` | `unsafe extern "C"`, no extra cost | cgo, about 26 ns per call |

**The shift from Python.** In Python, everything is reflection, all the time. In Go it's a separate package with a price tag. Types are fixed when the program is built, and you can only look at them, not add a method.

**The shift from Rust.** Go has no macros. `#[derive(Serialize)]` creates code at every build, the compiler checks it, and it can't be outdated. Go either decides at run time (`encoding/json`) or commits generated files. `unsafe` differs too: Rust marks the block, and Go marks only the file, through the import. And [Rust calls C](../../09-rust/03-advanced/06_unsafe_rust_and_ffi.md) without switching stacks.

## Visualize it

```mermaid
flowchart TD
    A["code for many types"] --> B{"do all types share<br/>a method?"}
    B -- "yes" --> C["interface"]
    B -- "no" --> D{"same code<br/>for each type?"}
    D -- "yes" --> E["generics"]
    D -- "no, it depends<br/>on the fields" --> F{"types known<br/>when you build?"}
    F -- "yes, and speed matters" --> G["generate code"]
    F -- "no, or speed<br/>doesn't matter" --> H["reflect"]
```

**Reading the diagram:** the tools of this lesson are at the bottom, for a reason. The compiler checks interfaces and generics completely. Generated code is checked too, but only as good as its last run. With `reflect`, your tests are the only check.

## Common mistakes

- **`reflect` where an interface would do.** → Ask first whether a method solves it.
- **`SetInt` on a value instead of a pointer.** It panics. → `reflect.ValueOf(&v).Elem()`, and check `CanSet`.
- **A tag with spaces or without quotes.** `Get` returns "" and nobody complains. → `go vet`.
- **A space in `// go:generate` or `// go:embed`.** Then it's an ordinary comment. → No space after `//`.
- **Editing a generated file.** The next run removes your change. → Change the source or the generator.
- **`unsafe.String` over a buffer that is used again.** → Copy with `string(b)`. Exercise 3.
- **Forgetting `C.free`.** Memory grows, and `pprof` shows nothing, because C allocated it. → `defer C.free` in the next line.

## Interview corner

**Q1. How does `encoding/json` know the fields of my struct?**

<details><summary>Answer</summary>

Through reflection. The compiler stores a description of each type in the binary. `json` walks over the fields at run time, reads the name and the tag `json:"…"`, and caches the plan for each type. It can only see exported fields. For decoding it needs a pointer, because a change to a copy would be lost.
</details>

**Q2. Reflection or generated code?**

<details><summary>Answer</summary>

Reflection works with every type without an extra step, but it's slower, allocates, and shows mistakes only at run time. Generated code is checked by the compiler, fast and readable, but somebody has to run the generator and commit the result. Libraries with a simple interface choose reflection. Where speed or type safety matters (Protocol Buffers, SQL), code is generated.
</details>

**Q3. Why is a cgo call slower than a Go call, and does it matter?**

<details><summary>Answer</summary>

Goroutines have small stacks that can move, and C needs a large, fixed one. So the runtime switches stacks and tells the scheduler that this thread may be busy for a while. That costs tens of nanoseconds (26 ns in our measurement; Go 1.26 made it about 30 % cheaper). It matters for many tiny calls, and not for a call that works for microseconds. More important are the lost advantages: easy cross-compiling and static binaries.
</details>

**Q4. What does a `uintptr` have to do with the garbage collector?**

<details><summary>Answer</summary>

Nothing, and that's the danger. An `unsafe.Pointer` counts as a reference, while a `uintptr` is just an integer. If the address is stored only as an integer, the object can be freed, or a stack can move, and the number points to something else. So the conversion there and back must happen in one expression, or better with `unsafe.Add`.
</details>

## Exercises

Open `code/exercises/a06_reflection_code_generation_and_cgo/exercises.go`. No exercise needs a C compiler.

### Exercise 1 — a file in the binary (easy)

`Words()` should return the content of `words.txt`, also on a machine that doesn't have the file.

<details><summary>Solution</summary>

```go
//go:embed words.txt
var wordList string
```
The import `_ "embed"` is needed as well. The compiler reminds you if it's missing.
</details>

### Exercise 2 — a struct for the log (medium)

`Describe(v)` turns any struct into a text such as `Addr=:8080 Key=[hidden]`. Fields with the tag `log:"hidden"` keep their secret.

<details><summary>Solution</summary>

```go
	for field, value := range val.Fields() {
		if !field.IsExported() {
			continue
		}
		text := "[hidden]"
		if field.Tag.Get("log") != "hidden" {
			text = fmt.Sprint(value.Interface())
		}
		parts = append(parts, field.Name+"="+text)
	}
	return strings.Join(parts, " ")
```
Without the check for exported fields, `value.Interface()` panics at `cache`. `fmt.Sprint` calls the `String` method if there is one, which is why the duration appears as `1m30s`.
</details>

### Exercise 3 — the fast version (medium)

`Keys` works with three lines and returns nonsense with 5,000. Explain it first, then repair it.

<details><summary>Solution</summary>

```go
keys = append(keys, string(line[:i])) // a copy: the scanner uses its buffer again
```
`Scanner.Bytes` returns a window onto the buffer of the scanner. When the buffer is full, new text is written over the old one, and all "strings" that point there change. With a short input the buffer never fills up, so a small test doesn't notice.
</details>

### Exercise 4 — configuration from tags (hard)

`LoadEnv(&cfg, os.Getenv)` fills a struct from environment variables, with tags such as `env:"PORT" default:"8080"`. In [lesson 05](05_services_in_production.md) you wrote that by hand. All mistakes are reported together, and nothing panics.

<details><summary>Solution</summary>

```go
	ptr := reflect.ValueOf(dst)
	if ptr.Kind() != reflect.Pointer || ptr.Elem().Kind() != reflect.Struct {
		return fmt.Errorf("LoadEnv: want a pointer to a struct, got %T", dst)
	}
	var problems []error
	for field, value := range ptr.Elem().Fields() {
		name, ok := field.Tag.Lookup("env")
		if !ok {
			continue
		}
		text := cmp.Or(getenv(name), field.Tag.Get("default"))
		if err := set(value, text); err != nil {
			problems = append(problems, fmt.Errorf("%s: %w", name, err))
		}
	}
	return errors.Join(problems...)
```

```go
	switch value.Interface().(type) {
	case string:
		value.SetString(text)
	case int:
		n, err := strconv.Atoi(text)
		if err != nil {
			return err
		}
		value.SetInt(int64(n))
```
The cases for `bool` and `time.Duration` look the same. A switch over `value.Kind()` would see a duration as a plain `Int64`. `set` asks `CanSet` first, because `Interface()` panics for unexported fields.
</details>

## Recap

- `reflect` reads types, fields and tags at run time. To change something, pass a pointer.
- It's flexible, slower, and unchecked. Interfaces and generics come first.
- `go generate` writes code before the build. You run it yourself, and commit the result.
- `//go:embed` puts files into the binary, `//go:build` chooses files.
- `unsafe` skips copies and checks. In return you make promises that nobody verifies.
- A cgo call costs tens of nanoseconds, and the project loses easy cross-compiling and the static binary.

## Go deeper

- [The Laws of Reflection](https://go.dev/blog/laws-of-reflection) — interface values, `Value` and settability in three steps.
- [Generating code](https://go.dev/blog/generate) — the idea of `go generate`, with `stringer`.
- [Package embed](https://pkg.go.dev/embed) — patterns, hidden files, and use with `net/http`.
- [Build constraints](https://pkg.go.dev/cmd/go#hdr-Build_constraints) — the complete rules for tags and file names.
- [Command cgo](https://pkg.go.dev/cmd/cgo) — types, pointers, callbacks. The reference for this subject.
- [cgo is not Go](https://dave.cheney.net/2016/01/18/cgo-is-not-go) — the arguments against it (2016, still the usual view).

**Next:** [lesson 07 — Go and Python](07_go_and_python.md).
