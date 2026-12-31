# Why Go, and setting it up — from an empty folder to your first passing test

**13 · Go › Basics · Lesson 01** · ~60 min · Level: Core · Prerequisites: [Getting started with Python](../../01-python/01-basics/01_getting_started.ipynb), [Why Rust and setup](../../09-rust/01-basics/01_why_rust_and_setup.md) · updated: 2026-12-30

> **Run the example** (from `13-go/code`): `go run ./examples/b01...`
> **Check your exercises:** `go test ./exercises/b01...`, one exercise only: `go test ./exercises/b01... -run TestGreeting` · solutions in `code/solutions/b01_why_go_and_setup/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Say what Go was made for, where it runs today, and when another language is the better choice.
- Create a module, then run, build, test, format and check it with the `go` command.
- Explain how Go turns source files into one binary, and why this is fast.
- Build a program for another operating system without leaving your own.
- Read Go's error messages: from the compiler, from `go vet` and from a failing test.
- Find your way in this course's module, and solve your first exercises.

## Big picture

You know two answers to the question "how do I run my code?". Python runs it at once, and you need an interpreter on every machine. Rust translates it first, checks it very strictly, and gives you one fast binary, but you wait for the compiler and you spend time on its rules.

Go sits between them. It is compiled and typed like Rust. Its compiler is so fast that `go run` feels like running a script. A garbage collector frees memory, so there is no ownership to learn. The language is small on purpose: after the nine lessons of this section you have met most of its syntax.

Think of three kitchens. Python is a food truck: you start cooking immediately, but the truck has to come along everywhere. Rust is a kitchen with an inspector who checks every plate before it leaves. Go is a canteen kitchen: few tools, one way to do most things, and any new cook finds their way around on the first day.

| | Python | Rust | Go |
|---|---|---|---|
| Before it runs | nothing to wait for | long compile, many checks | short compile, some checks |
| Memory is freed by | reference counts and a collector | ownership rules | a garbage collector |
| What you ship | code, interpreter, packages | one binary | one binary |
| Main strength | libraries, quick experiments | control and guarantees | services and tools that a team maintains for years |

## 1. What Go was made for

Go began at Google. Robert Griesemer, Rob Pike and Ken Thompson sketched the goals on a whiteboard on 21 September 2007, and the project became open source on 10 November 2009 ([Go FAQ](https://go.dev/doc/faq#history)). Version 1.0 followed on 28 March 2012 ([release history](https://go.dev/doc/devel/release)).

The problems they had were those of a company with very large server programs and thousands of programmers. In a [talk from 2012](https://go.dev/talks/2012/splash.article), Pike describes one C++ binary that took 45 minutes to build in 2007, on a build system that used many machines. Most features of Go answer a problem of that kind:

| Problem | Go's answer |
|---|---|
| builds take very long | a simple grammar, no circular imports, and an unused import is an error |
| servers do many things at once, on many processor cores | goroutines and channels in the language (intermediate section) |
| freeing memory by hand is hard when many tasks share data | a garbage collector |
| every team writes in its own style | one official format, applied by a tool |
| code must keep working for years | the [Go 1 promise](https://go.dev/doc/go1compat): programs written for Go 1 should still compile with later 1.x versions |

## 2. Where Go runs today

You have probably used Go programs without noticing. These projects are written in Go (as of December 2026, checked in their repositories):

| Area | Projects |
|---|---|
| containers and cloud | [Docker's engine (Moby)](https://github.com/moby/moby), [Kubernetes](https://github.com/kubernetes/kubernetes), [Terraform](https://github.com/hashicorp/terraform) |
| monitoring and web servers | [Prometheus](https://github.com/prometheus/prometheus), [Caddy](https://github.com/caddyserver/caddy) |
| running AI models locally | [Ollama](https://github.com/ollama/ollama) |
| developer tools | the TypeScript compiler since [version 7.0](https://devblogs.microsoft.com/typescript/announcing-typescript-7-0/) (July 2026), ported to Go from TypeScript |

In the [Go developer survey](https://go.dev/blog/survey2025) of September 2025, 55 % of the respondents said that they build both command-line tools and API services with Go. More than a third build tools for cloud infrastructure.

**What Go isn't good at.** This list is a judgement, but few Go programmers would dispute it:

- **Data science and training models.** There is no counterpart to NumPy, pandas and PyTorch with a comparable community. Go can serve a model. Python trains it.
- **Quick exploration.** Go has no interactive prompt and no notebooks in the standard tools.
- **Guarantees at compile time.** Go lets you use a nil pointer or change shared data from two goroutines. Rust rejects such code. Go also has no `enum` with data and no `match`.
- **Very tight limits on time or memory.** The garbage collector needs some processor time and extra memory. For hard real-time work and small microcontrollers, C and Rust fit better.
- **Short code.** Errors are handled by hand, and `if err != nil` appears often ([lesson 08](08_errors_defer_and_panic.md)).

## 3. Your first module

Install Go from [go.dev/dl](https://go.dev/dl/) (the [track README](../README.md#setup-check) has the steps) and check it:

```console
$ go version
go version go1.27.5 linux/amd64
```

A Go project is a **module**: a folder with a file `go.mod`, comparable to `pyproject.toml` or `Cargo.toml`. Create one anywhere outside this repository:

```console
$ mkdir hello && cd hello
$ go mod init example.com/hello
go: creating new go.mod: module example.com/hello
$ cat go.mod
module example.com/hello

go 1.27.5
```

`example.com/hello` is the **module path**, the name under which others would import your code. If you publish on GitHub, use the address of the repository. For private experiments, any name will do. The line `go 1.27.5` states the oldest Go version that may build the module.

Now write `main.go`:

```go sketch
package main

import "fmt"

func main() {
	fmt.Println("Hello, Go!")
}
```

```console
$ go run .
Hello, Go!
$ go build
$ ./hello
Hello, Go!
```

**What just happened:**

- Every file belongs to a **package**, and all files of a folder belong to the same one. The package `main` is special: it becomes a program, and it starts at `func main()`.
- `import "fmt"` loads the package for formatted text. You always write the package name in front of what you use: `fmt.Println`.
- `Println` starts with a capital letter. That's how Go marks names that other packages may use. There is no `pub`.
- `go run .` compiled the package in this folder (`.`) to a temporary place and started it. `go build` left the binary `hello` in the folder.

## 4. Printf and its placeholders

You'll print a lot while you learn, so here are the five placeholders you need first. Go calls them **verbs**. [Lesson 05](05_strings_runes_and_bytes.md) has the full table.

```go
name, cups, price := "Ada", 3, 2.5
fmt.Println(name, cups, price)
fmt.Printf("%s drinks %d cups for %.2f euros\n", name, cups, price)
fmt.Printf("%v %v %v\n", name, cups, price)
fmt.Printf("%T %T %T\n", name, cups, price)
line := fmt.Sprintf("%d cups", cups) // returns the text and prints nothing
fmt.Println(line)
```

```text
Ada 3 2.5
Ada drinks 3 cups for 2.50 euros
Ada 3 2.5
string int float64
3 cups
```

**What just happened:** `:=` declared three variables, and the compiler worked out their types ([lesson 02](02_variables_types_and_zero_values.md)). `Println` puts spaces between its values and a line break at the end. `Printf` does neither, so you write `\n` yourself. `%s` is for text, `%d` for whole numbers, `%.2f` for a decimal number with two places, `%v` for any value, `%T` for its type. `Sprintf` is the one you'll need in the exercises: it returns the text.

Go has no f-strings and nothing like `println!("{name}")`. The values always follow after the format text.

## 5. From source code to one binary

```mermaid
flowchart LR
    S["your .go files"] --> P["parse and<br/>check types"]
    P --> O["optimise"]
    O --> M["machine code<br/>per package"]
    M --> L["linker"]
    C["packages from the<br/>build cache"] --> L
    R["Go runtime:<br/>garbage collector,<br/>goroutines"] --> L
    L --> B["one binary"]
```

**Reading the diagram:** the compiler works on one package at a time. It reads the files, checks the types, optimises, and writes machine code ([overview by the Go team](https://go.dev/src/cmd/compile/README)). The linker joins all packages into one file and adds the **runtime**: the part of Go that collects garbage and runs goroutines. The runtime is ordinary machine code inside your program and not a virtual machine.

Finished packages go into a **build cache**. If a package and its imports haven't changed, Go doesn't compile it again. I measured both cases with the hello program on 30 December 2026, on the author's machine with 12 processor threads:

| Build | Time |
|---|---|
| everything new (60 packages, with the runtime and `fmt`) | 2.3 s |
| after a change in `main.go` | 0.1 s |

The program knows where it comes from:

```go
info, ok := debug.ReadBuildInfo()
// ...
fmt.Println("package:", info.Path)
fmt.Println("module: ", info.Main.Path)
fmt.Println("Go:     ", info.GoVersion)
fmt.Println("target: ", runtime.GOOS+"/"+runtime.GOARCH)
```

```text sample
package: example.com/studygo/examples/b01_why_go_and_setup
module:  example.com/studygo
Go:      go1.27.5
target:  linux/amd64
```

**What just happened:** Go wrote the module and the version into the binary, and the program read them back. For any Go binary on your disk, `go version -m <file>` shows the same data, with all packages it uses.

The last part of the example shows the garbage collector. The loop creates a thousand blocks of one million bytes, and each new block makes the previous one garbage:

```go
for range 1000 {
	latest = make([]byte, 1_000_000) // the previous million bytes is garbage now
}
```

```text
bytes in the latest block:   1000000
requested in total, in MB:   1007
less than 20 MB held now:    true
the collector ran:           true
```

**What just happened:** the program asked for about 1 GB (a bit more, because memory comes in pages of 8 KB) and never held more than a few MB of it. Nobody called `free` or `drop`, and no block had an owner. The collector does most of its work while your program keeps running. [Scheduler and garbage collector](../03-advanced/01_scheduler_and_garbage_collector.md) shows how, and what it costs.

## 6. One binary for every system

The binary contains everything it needs. On Linux, `ldd` lists the shared libraries of a program, and here it finds none:

```console
$ ldd hello
	not a dynamic executable
```

So you can copy this file to another Linux machine with the same type of processor and start it there. No Go, no packages, no virtual environment.

For another system you don't need another machine. Two environment variables choose the target: `GOOS` is the operating system, `GOARCH` the processor.

```console
$ GOOS=windows GOARCH=amd64 go build
$ file hello.exe
hello.exe: PE32+ executable for MS Windows 10.00 (console), x86-64, 16 sections
```

`go tool dist list` prints all 47 pairs that Go 1.27 can build for. The most common ones are `linux/amd64`, `linux/arm64` (many cloud servers), `darwin/arm64` (Macs with Apple chips) and `windows/amd64`. In Rust, you'd have to install the target first, and often a linker for it.

**One detail to remember.** On Linux with a C compiler installed, a program that uses the network package `net` is linked to the C library of the system:

```console
$ ldd server
	linux-vdso.so.1 (0x000076bc05df6000)
	libc.so.6 => /usr/lib/x86_64-linux-gnu/libc.so.6 (0x000076bc05a00000)
	/lib64/ld-linux-x86-64.so.2 (0x000076bc05df8000)
```

Such a binary fails in an empty container. Build it with `CGO_ENABLED=0 go build`, and it stands alone again.

## 7. The tools you use every day

Everything is in one command. Formatter, test runner and checker come with the language.

| Command | What it does | Python | Rust |
|---|---|---|---|
| `go run .` | compile and start | `python main.py` | `cargo run` |
| `go build` | write the binary | – | `cargo build` |
| `go test ./...` | run all tests of the module | `pytest` | `cargo test` |
| `go fmt ./...` | format all files | `ruff format` | `cargo fmt` |
| `go vet ./...` | look for suspicious code | `ruff check` | `cargo clippy` |
| `go doc fmt.Sprintf` | show documentation | `help(...)` | `cargo doc` |

`./...` means "this folder and everything below it".

**The compiler** is strict about leftovers. An import that you don't use is an error and not a warning:

```console
$ go run .
# example.com/bad
./main.go:5:2: "os" imported and not used
```

Read it from the left: file, line, column, problem. The Go extension for VS Code removes unused imports when you save.

**`go fmt`** has no options. It indents with tabs, sets the spaces and lines up comments. So all Go code looks alike.

**`go vet`** finds code that compiles but is probably wrong:

```go sketch
fmt.Printf("Hello, %s! You are %d.\n", name)
```

```console
$ go run .
Hello, Ada! You are %!d(MISSING).
$ go vet .
main.go:7:33: fmt.Printf format %d reads arg #2, but call has 1 arg
```

The compiler accepted the line, because the format is just a string to it. `go vet` knows the rules of `Printf`. `go test` runs the most reliable of these checks for you, and most editors run them all.

## 8. How this course's code works

All code of the track is one module in `13-go/code`. Every lesson has the same folder name in three places. The name starts with the letter of the section (`b` for basics) and the number of the lesson:

| Folder | What you do there |
|---|---|
| `examples/b01_why_go_and_setup/` | run it while you read: `go run ./examples/b01...` |
| `exercises/b01_why_go_and_setup/` | write your solutions in `exercises.go`; the tests are in the file next to it |
| `solutions/b01_why_go_and_setup/` | look here after you have tried; the same tests, all passing |

The three dots stand for the rest of the name. Now open `exercises.go` of this lesson. The first function looks like this:

```go
// Greeting returns "Hello, Ada!" for the name "Ada".
func Greeting(name string) string {
	return "" // TODO: exercise 1
}
```

A function in Go names its parameters first and their types second (`name string`). The type of the result comes last. This one takes a string, returns a string, and compiles already. It just returns the wrong text. Here is its test, in `exercises_test.go`:

```go
func TestGreeting(t *testing.T) {
	got := Greeting("Ada")
	want := "Hello, Ada!"
	if got != want {
		t.Errorf("Greeting(%q) = %q, want %q", "Ada", got, want)
	}
}
```

A test is a function whose name starts with `Test`, in a file whose name ends in `_test.go`. There is no `assert`. You compare with `if` and call `t.Errorf` if something is wrong. The verb `%q` prints text in quotes. Before you solve the exercise, the test fails:

```console
$ go test ./exercises/b01... -run TestGreeting
--- FAIL: TestGreeting (0.00s)
    exercises_test.go:12: Greeting("Ada") = "", want "Hello, Ada!"
FAIL
FAIL	example.com/studygo/exercises/b01_why_go_and_setup	0.002s
FAIL
```

**How to read it:** the second line is the important one. It names the line of the test, the call, what your function returned, and what it should return. When your solution is right, all that remains is one line that starts with `ok`:

```console
$ go test ./solutions/b01...
ok  	example.com/studygo/solutions/b01_why_go_and_setup	0.002s
```

Run it again, and `(cached)` replaces the time. Go noticed that nothing has changed and showed the stored result.

## From Python and Rust

| Topic | Python | Rust | Go |
|---|---|---|---|
| project file | `pyproject.toml` | `Cargo.toml` | `go.mod` |
| new project | `uv init` | `cargo new hello` | `go mod init example.com/hello` |
| start of the program | the first line of the file | `fn main()` in `main.rs` | `func main()` in package `main` |
| print | `print(f"{n} cups")` | `println!("{n} cups")` | `fmt.Printf("%d cups\n", n)` |
| text without printing | `f"{n} cups"` | `format!("{n} cups")` | `fmt.Sprintf("%d cups", n)` |
| visible to others | everything (`_name` is a hint) | `pub` | a capital first letter |
| unused import | the linter complains | compiler warning | compile error |
| a test | `def test_x(): assert …` | `#[test] fn x() { assert_eq!(…) }` | `func TestX(t *testing.T) { if … }` |
| debug and release builds | – | two profiles | one kind of build |

**The shift from Python.** Errors arrive earlier. A misspelled name or a number in the wrong place stops the build and not the running program. In return, you no longer have to think about the environment: no `venv`, no interpreter version on the server, one file to copy. What you'll miss at first is the prompt. Replace it with a small `main.go` and `go run .`, or use the [Go Playground](https://go.dev/play/).

**The shift from Rust.** You leave the borrow checker behind, and with it the safety that it gave you. The program compiles sooner, and more of the mistakes are left for `go vet`, the race detector and your tests. The language also offers less: no macros, no pattern matching, no `Option`. Expect to write plainer and longer code, and to need less time to read other people's code.

## Visualize it

Four tools look at your code, and each one catches a different kind of mistake:

```mermaid
flowchart TD
    A["you save a file"] --> B["gofmt sets the layout"]
    B --> C{"compiler:<br/>do the types fit?<br/>is everything used?"}
    C -- "no" --> C1["no program<br/><i>os imported and not used</i>"]
    C -- "yes" --> D{"go vet:<br/>anything suspicious?"}
    D -- "yes" --> D1["a report<br/><i>format %d reads arg #2</i>"]
    D -- "no" --> E{"go test:<br/>right results?"}
    E -- "no" --> E1["a failed test<br/><i>Area(3, 4) = 7, want 12</i>"]
    E -- "yes" --> F["ready to ship"]
```

**Reading the diagram:** the further down a mistake gets, the more work it is to find. The compiler can't know that an area is a product and not a sum. Only a test can tell you that, as you'll see in exercise 2.

## Common mistakes

- **Running the commands in the wrong folder.** Go answers `go.mod file not found in current directory or any parent directory`. → Change to `13-go/code` for this course, or to the folder with your own `go.mod`.
- **Running one file of several.** `go run main.go` compiles only that file, and names from the other files are `undefined`. → Write `go run .` with the dot.
- **Putting `{` on its own line.** Go ends a statement at the line break and reports `syntax error: unexpected semicolon or newline before {`. → Keep the brace on the line of `func`, `if` or `for`.
- **Misspelling a name after `-run`.** `go test` then finds nothing to do and still prints `ok … [no tests to run]`. → Look for that note before you celebrate, or add `-v` to see each test.
- **Naming a test file `test_x.go`**, as in Python. Go ignores the tests in it. → The name has to end in `_test.go`.
- **Mixing up `Println` and `Printf`.** `fmt.Println("%d cups", n)` prints the `%d` itself. → Use `Printf` for verbs, and don't forget the `\n`. `go vet` reports a `%d` in `Println`.
- **Copying a server binary into an empty container** and getting "no such file or directory", although the file is there. What's missing is the C library. → Build with `CGO_ENABLED=0`.

## Interview corner

**Q1. Why was Go created, and which of its features follow from that?**

<details><summary>Answer</summary>

It was started at Google in 2007 for large server programs maintained by many people. Slow builds led to a simple grammar and strict imports. Servers with many tasks on many cores led to goroutines, channels and a garbage collector. Large teams led to a small language, one code format and a promise that old code keeps compiling.
</details>

**Q2. Why does Go compile so quickly?**

<details><summary>Answer</summary>

The grammar is easy to parse, unused imports are errors, and imports can't form a circle. The compiler handles packages in parallel, and it needs only the compiled result of an imported package, not its source. Unchanged packages come from the build cache. The compiler also spends less time on optimisation than LLVM-based compilers such as Rust's.
</details>

**Q3. Is a Go binary really independent of the system?**

<details><summary>Answer</summary>

Mostly. It contains the runtime and all packages, so no Go installation is needed. It's still built for one operating system and one type of processor. If cgo is active and the program uses a package such as `net`, it's linked to the system's C library. `CGO_ENABLED=0` avoids that, and such a binary runs even in an empty container image.
</details>

**Q4. Go has a runtime. Is that the same as the Java virtual machine?**

<details><summary>Answer</summary>

No. Go programs are compiled to machine code in advance. The runtime is a library inside the binary, with the garbage collector, the scheduler for goroutines and the handling of stacks. There is no bytecode and no compilation while the program runs.
</details>

**Q5. When would you advise against Go?**

<details><summary>Answer</summary>

For training models and data analysis, because the libraries are in Python. For hard real-time systems or tiny devices, because of the garbage collector and the size of the runtime. If the compiler has to rule out data races and nil pointers, Rust is the better choice. Go is strong for network services, command-line tools and infrastructure.
</details>

## Exercises

Open `code/exercises/b01_why_go_and_setup/exercises.go` and fill in the functions. All tests fail at the start. To use another package, add its name to an import at the top of the file, under the `package` line:

```go
import (
	"fmt"
	"runtime"
)
```

### Exercise 1 — a greeting (easy)

`Greeting("Ada")` returns `Hello, Ada!`. Section 4 shows the function you need. If you get `undefined: fmt`, the import is missing.

<details><summary>Solution</summary>

```go
func Greeting(name string) string {
	return fmt.Sprintf("Hello, %s!", name)
}
```
`"Hello, " + name + "!"` is just as good. `+` joins strings.
</details>

### Exercise 2 — let the test find the bug (easy)

`Area(width, height)` compiles and returns a wrong number. Run `go test ./exercises/b01... -run TestArea`, read the message, and repair the line. Also look at the function's first line: two parameters with the same type can share it.

<details><summary>Solution</summary>

```go
func Area(width, height int) int {
	return width * height
}
```
The message was `Area(3, 4) = 7, want 12`. 7 is 3 + 4, and that tells you what the code does instead. With `Area(2, 2)` as the only test, nobody would have noticed: the sum and the product are both 4. So choose test values that can tell right from wrong.
</details>

### Exercise 3 — a receipt (medium)

`Receipt("tea", 3, 2.5)` returns `3 x tea = 7.50`. If you multiply `count` by `price` directly, Go answers:

```console
invalid operation: count * price (mismatched types int and float64)
```

`float64(count)` turns the whole number into a decimal one.

<details><summary>Solution</summary>

```go
func Receipt(item string, count int, price float64) string {
	total := float64(count) * price
	return fmt.Sprintf("%d x %s = %.2f", count, item, total)
}
```
Go never converts numbers by itself, just like Rust. `%.2f` rounds: 3.999 becomes `4.00`. (For real money, count in cents and use whole numbers.)
</details>

### Exercise 4 — ask the documentation (medium)

`Platform()` returns the target of the build, for example `linux/amd64`. The package `runtime` has two constants for this. Find out about them on the command line with `go doc runtime.GOOS` and `go doc runtime.GOARCH`.

<details><summary>Solution</summary>

```go
func Platform() string {
	return runtime.GOOS + "/" + runtime.GOARCH
}
```
Both are constants, fixed when the program was built. That's why a program built with `GOOS=windows` says `windows`, on whichever machine you compiled it.
</details>

### Exercise 5 — the right file name (medium)

`BinaryName("tool", "windows")` returns `tool.exe`. For every other system the name stays as it is. An `if` in Go has no parentheses around the condition, but always needs braces.

<details><summary>Solution</summary>

```go
func BinaryName(program, goos string) string {
	if goos == "windows" {
		return program + ".exe"
	}
	return program
}
```
There is no `else`. The function leaves early in the special case, and the normal case follows without indentation. You'll see this style everywhere in Go.
</details>

### Exercise 6 — your own module (hard)

This one has no prepared test. Leave the repository, create a module `example.com/coin`, and write three files: `cents.go` with `Cents(euros, cents int) int`, `main.go` that prints `Cents(12, 34)`, and `cents_test.go` with a test. Then format and vet it, and build it for Windows.

<details><summary>Solution</summary>

`cents.go`:

```go sketch
package main

// Cents turns an amount such as 12 euros and 34 cents into cents.
func Cents(euros, cents int) int {
	return euros*100 + cents
}
```

`main.go`:

```go sketch
package main

import "fmt"

func main() {
	fmt.Println(Cents(12, 34))
}
```

`cents_test.go`:

```go sketch
package main

import "testing"

func TestCents(t *testing.T) {
	if got, want := Cents(12, 34), 1234; got != want {
		t.Errorf("Cents(12, 34) = %d, want %d", got, want)
	}
}
```

```console
$ go mod init example.com/coin
go: creating new go.mod: module example.com/coin
$ go run .
1234
$ go test .
ok  	example.com/coin	0.002s
$ go vet . && go fmt .
$ GOOS=windows GOARCH=amd64 go build .
$ ls
cents.go  cents_test.go  coin.exe  go.mod  main.go
```

`main.go` uses `Cents` without an import, because both files belong to the package `main`. `go run main.go` would fail with `undefined: Cents`. `go vet` and `go fmt` print nothing when there's nothing to do.
</details>

## Recap

- Go was made for large server programs and large teams: quick builds, a small language, one code format.
- It's a strong choice for services, command-line tools and infrastructure, and a weak one for data science and for hard limits on time or memory.
- A module is a folder with `go.mod`. A program is a package `main` with a `func main()`.
- `go run .` for trying, `go build` for the binary, `go test`, `go fmt` and `go vet` for quality.
- The binary contains the runtime and all packages. `GOOS` and `GOARCH` choose the target.
- The compiler finds broken rules, `go vet` finds suspicious code, and only tests find wrong results.
- In this course: read with `go run ./examples/b01...`, practise with `go test ./exercises/b01...`.

## Go deeper

- [A Tour of Go](https://go.dev/tour/) — a quick interactive start in the browser, good for a first evening.
- [Tutorial: Get started with Go](https://go.dev/doc/tutorial/getting-started) — the official version of sections 3 and 7.
- [Go at Google: Language Design in the Service of Software Engineering](https://go.dev/talks/2012/splash.article) — why Go looks the way it does, by one of its authors (2012).
- [Frequently Asked Questions](https://go.dev/doc/faq) — short answers to "why does Go not have …?".
- [The Go command](https://pkg.go.dev/cmd/go) — the reference for every subcommand and variable.
- [Go by Example](https://gobyexample.com/) — short programs to look things up while you learn.

**Next:** [lesson 02 — Variables, types and zero values](02_variables_types_and_zero_values.md).
