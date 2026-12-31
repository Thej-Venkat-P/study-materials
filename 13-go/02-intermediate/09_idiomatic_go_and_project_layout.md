# Idiomatic Go and project layout — code that other Go programmers read without effort

**13 · Go › Intermediate · Lesson 09** · ~80 min · Level: Core · Prerequisites: [Interfaces](../01-basics/07_interfaces.md), [Packages, modules and tooling](../01-basics/09_packages_modules_and_tooling.md), [Testing, benchmarks and fuzzing](06_testing_benchmarks_and_fuzzing.md), [Pythonic idioms](../../01-python/03-advanced/11_pythonic_idioms_and_gotchas.ipynb), [Idiomatic Rust](../../09-rust/02-intermediate/09_idiomatic_rust_and_patterns.md) · updated: 2026-12-31

> **Run the example** (from `13-go/code`): `go run ./examples/i09...`
> **Check your exercises:** `go test ./exercises/i09...`, one exercise only: `go test ./exercises/i09... -run TestPrice` · solutions in `code/solutions/i09_idiomatic_go_and_project_layout/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Choose names that Go programmers expect.
- Keep functions flat, and make zero values useful.
- Accept small interfaces and return concrete types.
- Choose between a config struct and functional options.
- Lay out a project, and say which popular template you shouldn't copy.
- Refactor code that was written with habits from other languages.
- Review Go code with a checklist, and recognise the traps of this course.

## Big picture

"Idiomatic" means: written in the way that experienced people in this language write. It isn't about beauty. Code is read many times, mostly by others, and what looks as expected is read faster. Reviewers can then think about what the code **does**.

Think of driving in a foreign country. The rules of physics are the same, but the others expect you on a certain side of the road. Go has more such agreements than most languages, and `gofmt` enforces the first one. Nobody discusses spaces.

| Python habit | Rust habit | What Go prefers |
|---|---|---|
| short, clever expressions | chains of iterators | a plain loop that everybody understands |
| a class for everything | a type for every state | functions, and types where there's data |
| `utils.py` | many small modules | packages named after what they provide |
| exceptions | `?` | an error checked where it happens |
| optional parameters | builder pattern | a config struct, or options |

Rob Pike's [Go Proverbs](https://go-proverbs.github.io/) sum up the attitude in short sentences, for example "Clear is better than clever".

## 1. Names

The further away a name is used, the longer it should be. A loop index is `i`, a reader is `r`, and a package variable that's used in five files gets a full name. The [Go Code Review Comments](https://go.dev/wiki/CodeReviewComments#variable-names) say it plainly: prefer `c` to `lineCount`. That's unusual if you come from Java.

| Rule | Good | Not Go |
|---|---|---|
| words joined with capitals | `maxRetries`, `MaxRetries` | `max_retries`, `MAX_RETRIES` |
| abbreviations keep one case | `userID`, `HTTPClient`, `baseURL` | `userId`, `HttpClient`, `baseUrl` |
| no `Get` | `u.Name()`, `u.SetName(n)` | `u.GetName()` |
| short receiver, the same in all methods | `func (c *Cart)` | `self`, `this`, `cart` here and `c` there |
| packages: short, small letters | `sales`, `httputil` | `sales_report`, `salesReport` |
| don't repeat the package | `sales.Report`, `list.New` | `sales.SalesReport` |
| interfaces with one method: verb + "er" | `Reader`, `EmailFinder` | `IReader`, `ReaderInterface` |
| errors: small letter, no full stop | `"no user 7"` | `"Failed to get user."` |

A tool checks most of this. I put most of the mistakes from the right column into a small file and asked for all checks. A part of the answer:

```console
$ staticcheck -checks all ./http_utils
client.go:1:9: should not use underscores in package names (ST1003)
client.go:5:7: should not use ALL_CAPS in Go names; use CamelCase instead (ST1003)
client.go:7:6: type HttpClient should be HTTPClient (ST1003)
client.go:9:7: receiver name should be a reflection of its identity; don't use generic names such as "this" or "self" (ST1006)
client.go:9:25: method GetUserId should be GetUserID (ST1003)
client.go:10:12: error strings should not be capitalized (ST1005)
client.go:13:22: methods on the same type should have the same receiver name (seen 1x "c", 1x "self") (ST1016)
```

Packages called `util`, `common` or `helpers` say nothing, so everything ends up in them. Ask what the functions work with, and use that name: `price`, `slug`, `retry`.

## 2. The normal path on the left

Two functions, one job:

```go
func ticketNested(age int, member bool) (int, error) {
	if age >= 0 {
		if age >= 6 {
			if member {
				return 400, nil
			} else {
				return 800, nil
			}
		} else {
			return 0, nil
		}
	} else {
		return 0, fmt.Errorf("age %d is negative", age)
	}
}

func ticket(age int, member bool) (int, error) {
	if age < 0 {
		return 0, fmt.Errorf("age %d is negative", age)
	}
	if age < 6 {
		return 0, nil
	}
	if member {
		return 400, nil
	}
	return 800, nil
}
```

```text
both functions agree: true
```

**What just happened:** the second version checks the special cases first and leaves at once. In the first one you have to keep three open conditions in your head until you find out what the last `else` belongs to. The rule: turn conditions around, `return` early, and don't write `else` after a `return`. If you read only the left edge of a Go function, you should see its normal course.

Errors belong to this rule. Handle each one **once**: either you do something about it, or you return it with context. Logging it and returning it gives you the same message three times.

## 3. Useful zero values

`sync.Mutex`, `strings.Builder` and `bytes.Buffer` work without a constructor. Your types can do that too:

```go
type Tally struct {
	mu     sync.Mutex
	counts map[string]int
}

// Add counts one word.
func (t *Tally) Add(word string) {
	t.mu.Lock()
	defer t.mu.Unlock()
	if t.counts == nil {
		t.counts = map[string]int{}
	}
	t.counts[word]++
}
```

```go
var t Tally // no constructor
fmt.Println(t.Count("tea"))
t.Add("tea")
fmt.Println(t.Count("tea"))
```

```text
0
1
```

**What just happened:** the map is created at the first write. Reading a nil map is fine, so `Count` needs no check. A `Tally` can now be a field in another struct without any set-up. Choose fields so that 0 is a sensible default: `MaxRows int // 0 means all`. If the type can't work without set-up, offer a `New` function and say so in the comment.

## 4. Accept interfaces, return structs

[Interfaces](../01-basics/07_interfaces.md) introduced the rule. Here is what it does for you. `UserDB` stands for a large type with many methods. `Remind` needs one of them, so it asks for one:

```go
// emailFinder is what Remind needs. It is defined here, where it is used.
type emailFinder interface {
	Email(id int) (string, error)
}

// Remind writes a reminder for one user.
func Remind(w io.Writer, users emailFinder, id int) error {
	email, err := users.Email(id)
	if err != nil {
		return fmt.Errorf("remind user %d: %w", id, err)
	}
	_, err = fmt.Fprintf(w, "to %s: please return your books\n", email)
	return err
}

// sameEmail is a fake for tests: everybody has the same address.
type sameEmail string

func (s sameEmail) Email(int) (string, error) { return string(s), nil }
```

```text
to ada@example.com: please return your books
<nil>
remind user 8: no user 8
"to test@example.com: please return your books\n" <nil>
```

**What just happened:** the signature tells you everything: `Remind` writes somewhere and looks up emails. It can't delete a user, because it can't see that method. The fake for tests has two lines and needs no library for mocks.

The other half of the rule: `NewUserDB` should return `*UserDB` and not an interface. Callers can then use all methods, and you can add one later without breaking anyone who implemented your interface.

Don't invent an interface before there are two implementations or a test that needs one. One struct with one matching interface next to it is a habit from Java, and it only adds a step for every reader.

The same thinking applies to `io.Reader`. A function that takes a file **name** works with files only. If it takes a reader, it works with files, network, compressed data and a string in a test.

## 5. Settings: config struct or options

Go has no default values for parameters. `New("x", true, 0, nil, false)` is unreadable, so there are two common ways out.

**A config struct.** The caller names what they set, and the zero value of a field means "default":

```go
type Config struct {
	BaseURL string
	Timeout time.Duration // 0 means 10 seconds
	Retries int           // 0 means no retries
}
```

**Functional options.** Each setting is a function that changes the object:

```go
// Option changes one setting of a Client.
type Option func(*Client)

// WithTimeout sets the limit for one request. The default is 10 seconds.
func WithTimeout(d time.Duration) Option {
	return func(c *Client) { c.timeout = d }
}
```

```go
func NewClient(baseURL string, opts ...Option) *Client {
	c := &Client{baseURL: baseURL, timeout: 10 * time.Second, retries: 2}
	for _, opt := range opts {
		opt(c)
	}
	return c
}
```

```go
show(NewClient(url))
show(NewClient(url, WithTimeout(time.Second), WithRetries(0)))
show(NewClientFromConfig(Config{BaseURL: url, Retries: 5}))
```

```text
timeout 10s retries 2
timeout 1s retries 0
timeout 10s retries 5
```

**What just happened:** the first call needs no options and gets sensible defaults. In the second, `WithRetries(0)` really means zero. In a config struct, "0" and "not set" look the same. If the default for retries should be 2, a struct can't express "none" without a trick (a pointer, or −1).

| | Config struct | Functional options |
|---|---|---|
| code to write | little | a function per setting |
| "0" against "not set" | the same | different |
| load from a JSON file | direct | needs a detour |
| see all settings at a glance | yes, one type | spread over functions |
| good for | your own services, many settings | libraries with few, rarely used settings |

Google's style guide says that options need [a substantial amount of extra code](https://google.github.io/styleguide/go/best-practices#variadic-options) and should be used only if the advantages outweigh it. So start with a struct. If there are only one or two parameters, you need neither.

## 6. Where the files go

Start with one package in one folder. A program with 1,000 lines in four files next to `go.mod` is good Go.

```mermaid
flowchart TD
    A["one folder<br/>go.mod, main.go, sales.go"] --> B{"part of it is a topic<br/>of its own?"}
    B -- "yes" --> C["internal/sales<br/>internal/store"]
    C --> D{"more than one program?"}
    D -- "yes" --> E["cmd/server/main.go<br/>cmd/import/main.go"]
    E --> F{"should others import<br/>a package?"}
    F -- "yes" --> G["move it out of internal,<br/>for example to sales/"]
```

A service that has grown looks like this:

```text sample
shop/
  go.mod
  cmd/
    server/main.go      reads the configuration, connects the parts, starts
    import/main.go      a second program
  internal/
    sales/              one topic: types, logic and its tests
      sales.go
      sales_test.go
    store/              the database
    web/                HTTP handlers
```

This is what the [official guide](https://go.dev/doc/modules/layout) recommends for servers: programs below `cmd`, everything else below `internal`. A `main` function should be short. It reads settings, builds the parts, passes them to each other and starts. Everything that deserves a test lives elsewhere.

**Cut by topic, not by layer.** Folders called `models`, `controllers` and `services` come from web frameworks. In Go they lead to import cycles, and every change touches all of them. A package `sales` with its type, its logic and its errors is better.

**What not to copy.** The repository `golang-standards/project-layout` appears at the top of many searches. In spite of its name it isn't a standard. Russ Cox, for many years the technical lead of Go, wrote in [an issue there](https://github.com/golang-standards/project-layout/issues/117) that most Go projects are much simpler and that the vast majority don't put packages into a folder `pkg`. The README itself calls the layout overkill for people who are learning Go. Don't create empty folders for later. Moving a package is easy, and the compiler finds every place that you have to change.

## 7. Before and after

Here's a report over the sales of a shop, written with habits from elsewhere. It compiles, `go vet` and `staticcheck` in its default setting have no complaints, and it gives the right result:

```go
type ReportManagerInterface interface {
	GetTitle() string
	SetTitle(title string)
	GenerateReport() (string, error)
}
// ...
func NewReportManager(filePath string, title string, maxRows int) ReportManagerInterface {
	return &ReportManagerImpl{filePath: filePath, title: title, maxRows: maxRows}
}
// ...
func (manager *ReportManagerImpl) GenerateReport() (string, error) {
	fileData, err := os.ReadFile(manager.filePath)
	if err == nil {
		totalsByProduct := make(map[string]int)
		for _, currentLine := range strings.Split(string(fileData), "\n") {
			parts := strings.Split(currentLine, ",")
			if len(parts) == 3 {
				count, err := strconv.Atoi(parts[1])
				if err == nil {
					// ...
				} else {
					return "", errors.New("parsing count failed")
				}
			}
		}
		// ...
	} else {
		return "", errors.New("reading file failed")
	}
}
```

Before you read on, find five things that you'd change. The complete file is `examples/i09…/reportutils/manager.go`.

The second version is a package called `sales`:

```go
// Read reads lines of the form "tea,3,450".
func Read(r io.Reader) ([]Sale, error) {
	var sales []Sale
	sc := bufio.NewScanner(r)
	for line := 1; sc.Scan(); line++ {
		s, err := parse(sc.Text())
		if err != nil {
			return nil, fmt.Errorf("line %d: %w", line, err)
		}
		sales = append(sales, s)
	}
	return sales, sc.Err()
}
```

```go
// Report prints totals. The zero value prints all products without a title.
type Report struct {
	Title   string
	MaxRows int // 0 means all
}

// Write writes one line per product, in alphabetical order.
func (r Report) Write(w io.Writer, sales []Sale) error {
	totals := map[string]int{}
	for _, s := range sales {
		totals[s.Product] += s.Count * s.Cents
	}
	products := slices.Sorted(maps.Keys(totals))
	if r.MaxRows > 0 {
		products = products[:min(r.MaxRows, len(products))]
	}

	out := bufio.NewWriter(w) // remembers the first error until Flush
	if r.Title != "" {
		fmt.Fprintln(out, r.Title)
	}
	for _, p := range products {
		fmt.Fprintf(out, "%-8s%6.2f\n", p, float64(totals[p])/100)
	}
	return out.Flush()
}
```

```text
Week 53
milk      2.40
tea      18.00
same text: true
before: "tea      13.50\n" <nil>
after:  line 2: 1 fields, want 3
```

**What just happened:** for good input both print the same. Then one line had semicolons instead of commas. The old version left it out **without a word**, and the shop reported less than it sold. The missing `else` was hidden between all the others. The flat version had to decide what happens with a wrong line.

| Before | After | Why |
|---|---|---|
| `reportutils.ReportManagerImpl` | `sales.Report` | the name says what it is |
| an interface for one type | no interface | nobody needs it |
| getter and setter | exported fields | there's nothing to protect |
| file name as input | `io.Reader` | testable without a file |
| returns a string | writes to an `io.Writer` | works for a file, a web page, a test |
| reading, adding up and printing in one | three functions | each can be tested alone |
| `errors.New("parsing count failed")` | `line 2: …` with `%w` | you can find the line, and callers can ask for the cause |
| `sort.Strings` over collected keys | `slices.Sorted(maps.Keys(m))` | shorter, since Go 1.23 |

## 8. The traps of this course

Every one of them compiles. If you know them, you'll find most bugs in other people's Go code too.

| Trap | Way out | Lesson |
|---|---|---|
| `:=` in a block creates a second variable | `=`, or declare before the block | [Variables, types and zero values](../01-basics/02_variables_types_and_zero_values.md) |
| `break` in a `switch` doesn't leave the loop | a label, or `return` | [Control flow and functions](../01-basics/03_control_flow_and_functions.md) |
| `append` to a part writes into the original | `s[:i:i]`, `slices.Clone` | [Arrays, slices and maps](../01-basics/04_arrays_slices_and_maps.md) |
| writing to a nil map panics | create it, also in structs | [Arrays, slices and maps](../01-basics/04_arrays_slices_and_maps.md) |
| `s[i]` is a byte and not a character | `range`, `[]rune` | [Strings, runes and bytes](../01-basics/05_strings_runes_and_bytes.md) |
| a value receiver changes a copy | `(c *Cart)` | [Structs, methods and pointers](../01-basics/06_structs_methods_and_pointers.md) |
| a nil pointer in an `error` isn't nil | return the word `nil` | [Interfaces](../01-basics/07_interfaces.md) |
| `defer` in a loop waits for the end of the function | a function for the body | [Errors, defer and panic](../01-basics/08_errors_defer_and_panic.md) |
| a goroutine that nobody can stop | `context`, `select` | [Select, context and concurrency patterns](04_select_context_and_concurrency_patterns.md) |
| two goroutines, one variable | a mutex or a channel, `go test -race` | [Sync and the memory model](05_sync_and_the_memory_model.md) |
| `bufio.Scanner` stops at a long line | check `sc.Err()` | [I/O, files, JSON and time](07_io_files_json_and_time.md) |
| `http.Get` can wait for ever | a client with `Timeout` | [HTTP services](08_http_services.md) |

One trap has gone. Until Go 1.21, all rounds of a `for` loop shared one loop variable, and closures saw its last value. Since 1.22 each round has its own. The line `x := x` in old code was the workaround. In a module whose `go.mod` says `go 1.22` or later, you can delete it.

## 9. A checklist for reviews

Let the tools go first: `gofmt -l .`, `go vet ./...`, `staticcheck ./...`, `go test -race ./...`. Then read:

1. **Purpose:** Does the comment above each exported name say what it does, and what callers must know?
2. **Errors:** Is each one checked, wrapped with context, handled only once?
3. **Goroutines:** Who stops each one, and who waits for it?
4. **Shared data:** Which mutex protects it? Does a method return an internal slice or map?
5. **Resources:** Is there a `defer Close` directly after the error check? Are there limits for time and size?
6. **Interfaces:** Are they small, and defined where they're used? Is there more than one implementation?
7. **Zero values:** What happens with `var x T`?
8. **Tests:** Do they cover the error paths, and do the messages help?
9. **Less:** Can something go away? Is this dependency worth it for thirty lines?

## From Python and Rust

| Topic | Python | Rust | Go |
|---|---|---|---|
| style guide | PEP 8 | Rust API Guidelines | Code Review Comments, Google Go Style |
| names | `snake_case` | `snake_case`, types `CamelCase` | `camelCase`, exported `CamelCase` |
| constants | `MAX_RETRIES` | `MAX_RETRIES` | `maxRetries` |
| optional settings | `def f(x, timeout=10)` | `Default` with `..`, builder | config struct, options |
| reading a field | attribute, `@property` | method `name()` | field, or method `Name()` |
| structure | modules by topic | `src/lib.rs`, `src/main.rs`, modules | packages, `cmd`, `internal` |
| private to the project | `_name` | `pub(crate)` | `internal` |
| tests | folder `tests/` | in the module, and `tests/` | `x_test.go` next to `x.go` |
| short code | comprehensions | iterator chains | loops, some help from `slices` and `maps` |

**The shift from Python.** You'll write more lines for the same thing, and that's fine. Resist the wish to rebuild comprehensions, decorators and `**kwargs`. A loop with four lines needs no explanation. Fewer third-party packages are normal too: the standard library covers HTTP, JSON, tests and logs.

**The shift from Rust.** In Rust you put as much as possible into types, so that wrong states can't be written down. Go's type system can't do that: no enums with data, no exhaustive `match`, no ownership. Go replaces it by convention, small packages and tests. Types with three type parameters and clever constraints are possible in Go, but reviewers will ask you to simplify them.

## Visualize it

This is how the parts of a small service depend on each other. `main` knows everybody, and nobody knows `main`:

```mermaid
flowchart TD
    M["cmd/server<br/>main"] --> W["internal/web<br/>handlers"]
    M --> D["internal/store<br/>database"]
    M --> S["internal/sales<br/>types and logic"]
    W --> S
    D --> S
    W -. "small interface,<br/>defined in web" .-> D
```

**Reading the diagram:** solid arrows are imports. They all point down to `sales`, which imports nobody, so there can't be a cycle. The dotted line isn't an import. `web` defines an interface with the two or three methods that it needs. `store` happens to have them, and `main` puts one into the other. So you can test `web` with a fake, and replace the database without touching `web`.

## Common mistakes

- **Writing Java in Go**: `IReader`, `ReaderImpl`, getters, factories. → A struct with fields and a few methods.
- **An interface with fifteen methods.** Every fake needs all of them. → Several small ones, where they're used.
- **A package `utils`.** → Name it after its topic.
- **Panicking for ordinary errors.** Callers can't expect it. → Return an error.
- **Global variables for the database or the logger.** Tests disturb each other. → Fields of a struct, set in `main`.
- **`init` functions that connect to something.** They run in every test and can't report an error. → An ordinary function called from `main`.
- **Functional options for two settings.** → A parameter or a config struct.
- **Twenty folders on the first day.** → One package, and split when it hurts.
- **Comments that repeat the code** (`// increment i`). → Say why, or say nothing.

## Interview corner

**Q1. What does "accept interfaces, return structs" bring you, and when do you deviate?**

<details><summary>Answer</summary>

Callers can pass anything that fits, including fakes, and they get a concrete type with all its methods, to which you can add more without breaking anyone. You deviate if the function really hides several implementations (`error`, `io.MultiWriter`), and you don't invent an interface where only one type will ever be used.
</details>

**Q2. Functional options or a config struct?**

<details><summary>Answer</summary>

A struct is simpler, shows all settings in one place and can be loaded from a file. Its weak spot is that zero and "not set" look the same. Options solve that, keep the simple call short and can check values, but cost a function per setting. Libraries with rarely used settings profit most. For internal code the struct is usually enough.
</details>

**Q3. How would you lay out a new Go service?**

<details><summary>Answer</summary>

`go.mod` at the top, programs in `cmd/<name>/main.go`, everything else in packages below `internal`, cut by topic. A small tool stays in one folder. There's no official standard beyond the guide on go.dev, and a `pkg` folder isn't required. `main` only connects the parts.
</details>

**Q4. What is wrong with a package called `utils`?**

<details><summary>Answer</summary>

The name says nothing at the place of the call (`utils.Parse` of what?). It attracts unrelated code, soon everything imports it, and import cycles follow. Better: small packages named after what they provide, or an unexported helper in the package that uses it. Copying three lines is better than a dependency.
</details>

**Q5. Why do Go programmers care about the zero value?**

<details><summary>Answer</summary>

Because `var x T` is always possible, and the compiler can't force anyone to use your constructor. If the zero value works, there's no wrong way to create the type, it can be embedded or used as a field, and the API gets smaller. `sync.Mutex` and `bytes.Buffer` are the models.
</details>

**Q6. You review 500 lines of Go from a colleague who usually writes Java. What do you look for first?**

<details><summary>Answer</summary>

First the tools: `gofmt`, `go vet`, `staticcheck`, tests with `-race`. Then interfaces with one implementation, getters and setters, deep nesting, errors that are swallowed or logged several times, goroutines without an end, missing limits for time, and shared slices or maps. I'd explain the reasons and suggest one refactoring as an example, not rewrite everything.
</details>

## Exercises

Open `code/exercises/i09_idiomatic_go_and_project_layout/exercises.go`. All tests fail at the start. This time you repair and improve given code.

### Exercise 1 — flatten and find the bug (easy)

`Price` calculates a ticket price with four levels of `if`. One case is wrong. Rewrite it with early returns, and the bug disappears almost by itself. (`TestPrice`)

<details><summary>Solution</summary>

```go
func Price(age int, member, weekend bool) (int, error) {
	if age < 0 {
		return 0, fmt.Errorf("negative age %d", age)
	}
	if age < 6 {
		return 0, nil
	}
	price := 800
	if member {
		price = 400
	}
	if weekend {
		price += 200
	}
	return price, nil
}
```
Members didn't pay more on weekends, because the weekend was checked only in the `else` branch for non-members. Two independent questions should be two independent `if`s.
</details>

### Exercise 2 — a useful zero value (easy)

`var tags Tags; tags.Add("go")` panics. Repair it without a constructor. (`TestTags`)

<details><summary>Solution</summary>

```go
func (t *Tags) Add(word string) {
	if t.words == nil {
		t.words = map[string]bool{}
	}
	t.words[word] = true
}
```
`Has` needs no change, because reading a nil map gives `false`. The pointer receiver is necessary: a value receiver would create the map in a copy.
</details>

### Exercise 3 — from file name to reader (medium)

`SumFile` does everything and ignores wrong lines. Move the work into `Sum(r io.Reader)`. A wrong line gives an error with its number that wraps the error of `strconv`. `SumFile` only opens the file and calls `Sum`. (`TestSum`)

<details><summary>Solution</summary>

```go
func Sum(r io.Reader) (int, error) {
	total := 0
	sc := bufio.NewScanner(r)
	for line := 1; sc.Scan(); line++ {
		if sc.Text() == "" {
			continue
		}
		n, err := strconv.Atoi(sc.Text())
		if err != nil {
			return 0, fmt.Errorf("line %d: %w", line, err)
		}
		total += n
	}
	return total, sc.Err()
}

// SumFile adds up the numbers in a file.
func SumFile(path string) (int, error) {
	f, err := os.Open(path)
	if err != nil {
		return 0, err
	}
	defer f.Close()
	return Sum(f)
}
```
With `n, _ :=`, the word "three" counted as 0. The test can now pass a broken reader, which would be hard to do with a file. `continue` in this loop still runs `line++`, because that's the third part of the `for`.
</details>

### Exercise 4 — options that can fail (medium)

Write `WithName`, `WithSize` and `NewPool`. The defaults are "pool" and 4. A size below 1 is an error, and then `NewPool` returns nil. (`TestNewPool`)

<details><summary>Solution</summary>

```go
func WithSize(n int) PoolOption {
	return func(p *Pool) error {
		if n < 1 {
			return fmt.Errorf("pool size %d, want at least 1", n)
		}
		p.Size = n
		return nil
	}
}

// NewPool returns a pool with the given options, or the first error of an option.
func NewPool(opts ...PoolOption) (*Pool, error) {
	p := &Pool{Name: "pool", Size: 4}
	for _, opt := range opts {
		if err := opt(p); err != nil {
			return nil, err
		}
	}
	return p, nil
}
```
Defaults first, then the options in order, so the last one wins. If options return an error, the check stands next to the setting that it belongs to.
</details>

### Exercise 5 — ask for less (medium)

`EmailFinder` is an `any` at the moment. Turn it into an interface with the one method that `Invite` needs, and write `Invite`. Users without an email are left out, and all their errors come back together. (`TestInvite`)

<details><summary>Solution</summary>

```go
// EmailFinder is what Invite needs from a user database.
type EmailFinder interface {
	Email(id int) (string, error)
}

// Invite writes "invite <email>" and a line break for every user. Users without an email are
// left out, and the result contains all their errors.
func Invite(w io.Writer, users EmailFinder, ids ...int) error {
	var problems []error
	for _, id := range ids {
		email, err := users.Email(id)
		if err != nil {
			problems = append(problems, fmt.Errorf("invite user %d: %w", id, err))
			continue
		}
		if _, err := fmt.Fprintln(w, "invite", email); err != nil {
			return errors.Join(append(problems, err)...) // the writer is broken: stop
		}
	}
	return errors.Join(problems...)
}
```
The test uses a map with one method as the database. The two kinds of errors are treated differently: a missing user concerns one line, a broken writer concerns all of them.
</details>

### Exercise 6 — five bugs in a cart (hard)

`Cart` compiles and has five bugs. You know each of them from the basics section. Find them by reading first, with the table in section 8, and only then run the tests. (`TestCart`)

<details><summary>Solution</summary>

```go
// NewCart returns a cart with a copy of the items.
func NewCart(name string, items []Item) *Cart {
	return &Cart{name: name, items: slices.Clone(items), notes: map[string]string{}}
}
// ...
// Rename changes the name of the cart.
func (c *Cart) Rename(name string) {
	c.name = name
}
// ...
// Without returns the items without the one at position i. The cart doesn't change.
func (c *Cart) Without(i int) []Item {
	return slices.Concat(c.items[:i], c.items[i+1:])
}

// Check returns an *EmptyError if the cart is empty, and nil otherwise.
func (c *Cart) Check() error {
	if len(c.items) == 0 {
		return &EmptyError{Cart: c.name}
	}
	return nil
}
```
1. `NewCart` kept the caller's slice, so both shared one array.
2. The map `notes` was never created, and `SetNote` panicked.
3. `Rename` had a value receiver and changed a copy.
4. `append(c.items[:i], …)` moved the items inside the cart.
5. `Check` returned a nil `*EmptyError` as `error`, which isn't nil.

`staticcheck` reports number 3 and can report number 5 where the result is compared. The others need tests, or a reader who knows them.
</details>

## Recap

- Short names near, longer names far away. No `Get`, no `utils`, no repeated package name.
- Special cases leave first. The normal path stays on the left edge.
- Make the zero value useful, or document the constructor.
- Ask for small interfaces where you use them, and return concrete types.
- A config struct is the default. Options are for libraries, and where 0 differs from "not set".
- One folder first, then `internal`, then `cmd`. Cut by topic. The only official advice is the short guide on go.dev.
- Tools first, then a review with a checklist.

## Go deeper

- [Go Code Review Comments](https://go.dev/wiki/CodeReviewComments) — the list that reviewers of Go itself use, half an hour of reading.
- [Google Go Style: best practices](https://google.github.io/styleguide/go/best-practices) — long and full of examples, good for looking things up.
- [Organizing a Go module](https://go.dev/doc/modules/layout) — the official guide to layouts.
- [Package names](https://go.dev/blog/package-names) — with bad examples and better ones.
- [Functional options for friendly APIs](https://dave.cheney.net/2014/10/17/functional-options-for-friendly-apis) — the article that made the pattern popular.
- [100 Go Mistakes](https://100go.co/) — short versions of all mistakes from the book.
- LeetCode, for practising flat code: solve [Validate IP Address](https://leetcode.com/problems/validate-ip-address/) (Medium) and [String to Integer (atoi)](https://leetcode.com/problems/string-to-integer-atoi/) (Medium) with early returns and small functions.

**Next:** [03-advanced · lesson 01 — Scheduler and garbage collector](../03-advanced/01_scheduler_and_garbage_collector.md).
