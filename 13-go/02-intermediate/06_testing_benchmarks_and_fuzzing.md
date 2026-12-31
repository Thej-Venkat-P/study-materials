# Testing, benchmarks and fuzzing — let the machine look for your bugs

**13 · Go › Intermediate · Lesson 06** · ~85 min · Level: Core · Prerequisites: [Errors, defer and panic](../01-basics/08_errors_defer_and_panic.md), [Packages, modules and tooling](../01-basics/09_packages_modules_and_tooling.md), [Python testing and debugging](../../01-python/02-intermediate/11_testing_and_debugging.ipynb), [Rust testing](../../09-rust/02-intermediate/07_testing_docs_and_tooling.md) · updated: 2026-12-30

> **Run the example** (from `13-go/code`): `go run ./examples/i06...`, and its tests, which are the real subject here: `go test -v ./examples/i06.../price`
> **Check your exercises:** `go test ./exercises/i06...`, one exercise only: `go test ./exercises/i06... -run TestMaxCases` · solutions in `code/solutions/i06_testing_benchmarks_and_fuzzing/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Write table tests with subtests, and helpers that report the right line.
- Test code that touches files, HTTP and the clock, without a mess and without waiting.
- Turn documentation examples and stored output into tests.
- Measure speed and allocations with `b.Loop`, and compare two versions with `benchstat`.
- Let the fuzzer find an input that you didn't think of.
- Read a coverage report, and say what it doesn't tell you.

## Big picture

In Python you install `pytest`, and `hypothesis`, and a benchmark plugin, and a coverage tool. In Go all of that is one command, `go test`, and one package, `testing`. There's no assertion library in it. A test is ordinary Go code that compares values and calls `t.Errorf`.

Think of a car inspection. **Tests** are the checklist: brakes, lights, horn. **Benchmarks** are the test bench that measures the power. **Fuzzing** is a driver who presses all the buttons in a strange order until something breaks. Each of them finds things that the others miss.

| Name of the function | File | Runs with |
|---|---|---|
| `TestXxx(t *testing.T)` | `*_test.go` | `go test` |
| `ExampleXxx()` | `*_test.go` | `go test`, and it appears in the documentation |
| `BenchmarkXxx(b *testing.B)` | `*_test.go` | `go test -bench=.` |
| `FuzzXxx(f *testing.F)` | `*_test.go` | `go test` (known inputs), `go test -fuzz=FuzzXxx` (new inputs) |

Files that end in `_test.go` are never part of the normal program. A folder called `testdata` is ignored by the Go tools, so it's the place for test files.

The example of this lesson is a small package `price`. It turns "12.50" into 1250 cents and back:

```go
fmt.Println(price.Parse("12.50"))
fmt.Println(price.Parse("12,50"))
fmt.Println(price.Format(1250), price.Format(-5))
```

```text
1250 <nil>
0 price "12,50": want a form like 12.50
12.50 -0.05
```

## 1. Table tests and subtests

You've already seen tables in the exercises of this course. A slice of structs holds the cases, and one loop runs them all:

```go
tests := []struct {
	name string
	text string
	want int
	err  error // nil: no error expected
}{
	{"normal", "12.50", 1250, nil},
	{"only cents", "0.07", 7, nil},
	{"negative", "-3.20", -320, nil},
	// ...
	{"no point", "12", 0, ErrFormat},
	// ...
}
for _, tc := range tests {
	t.Run(tc.name, func(t *testing.T) {
		got, err := Parse(tc.text)
		if !errors.Is(err, tc.err) {
			t.Fatalf("Parse(%q): error %v, want %v", tc.text, err, tc.err)
		}
		if got != tc.want {
			t.Errorf("Parse(%q) = %d, want %d", tc.text, got, tc.want)
		}
	})
}
```

I put wrong expectations into two lines of the table to see the reports:

```console
$ go test ./examples/i06.../price -run TestParse
--- FAIL: TestParse (0.00s)
    --- FAIL: TestParse/negative (0.00s)
        price_test.go:33: Parse("-3.20") = -320, want 320
    --- FAIL: TestParse/no_point (0.00s)
        price_test.go:30: Parse("12"): error price "12": want a form like 12.50, want <nil>
```

**What just happened:** `t.Run` started a **subtest** with its own name for each line. Both failures are listed, because the second case ran although the first had failed. The name is also an address: `-run TestParse/negative` runs only that case. Spaces turn into underscores.

- `t.Errorf` reports and goes on. `t.Fatalf` reports and ends this test (or subtest). Use `Fatal` when the rest makes no sense, for example after an unexpected error.
- A good message shows input, result and expected value. Then nobody has to open the test to understand the failure.
- `errors.Is(nil, nil)` is true, so one table covers good and bad inputs.

A new case costs one line. That's the point of the form: you add the strange input at once, and don't put it off.

## 2. Helpers

Repeated steps move into a function. Without a hint, the report names the line **inside** the helper, which is the same for every caller. `t.Helper()` fixes that:

```go
func mustParse(t *testing.T, text string) int {
	t.Helper()
	cents, err := Parse(text)
	if err != nil {
		t.Fatal(err)
	}
	return cents
}
```

A wrong text in `TestSum`, first without the line `t.Helper()`, then with it:

```console
    price_test.go:43: price "50": want a form like 12.50      <- the t.Fatal in the helper
    price_test.go:50: price "50": want a form like 12.50      <- the call in TestSum
```

**What just happened:** `t.Helper()` marks the function as "not interesting", and Go reports the next line up. Go programmers write a few helpers like this and otherwise plain `if`s. Libraries with `assert.Equal` exist (`testify` is the best known), but you don't need one.

## 3. Files, cleaning up, running side by side

```go
func TestSaveReceipt(t *testing.T) {
	path := filepath.Join(t.TempDir(), "receipt.txt")
	if err := SaveReceipt(path, shopping); err != nil {
		t.Fatal(err)
	}
	// ...
	t.Cleanup(func() { t.Log("cleanup runs last") })
	t.Log("end of the test function")
}
```

```console
$ go test -v ./examples/i06.../price -run TestSaveReceipt
=== RUN   TestSaveReceipt
    receipt_test.go:44: end of the test function
    receipt_test.go:43: cleanup runs last
--- PASS: TestSaveReceipt (0.00s)
```

**What just happened:** `t.TempDir()` made a fresh folder for this test, and Go deletes it afterwards. `t.Cleanup` is a `defer` that belongs to the **test** and not to the function. So a helper can open something and register its closing in the same place. Passing tests print their logs only with `-v`.

Tests of one package run one after another. `t.Parallel()` lets them overlap:

```go
for _, name := range []string{"a", "b", "c"} {
	t.Run(name, func(t *testing.T) {
		t.Parallel()
		time.Sleep(200 * time.Millisecond) // stands for real work
	})
}
```

```console
--- PASS: TestSlowThings (0.00s)
    --- PASS: TestSlowThings/b (0.20s)
    --- PASS: TestSlowThings/a (0.20s)
    --- PASS: TestSlowThings/c (0.20s)
PASS
ok  	example.com/studygo/examples/i06_testing_benchmarks_and_fuzzing/price	0.205s
```

**What just happened:** three naps of 0.2 seconds took 0.2 seconds together. Each subtest stopped at `t.Parallel()` and waited until the function around it had **returned**. Then all three went on. That's a trap: a `defer srv.Close()` in the outer function runs before the parallel subtests do their work. Use `t.Cleanup` there.

Parallel tests must not share changing data. The race detector (`go test -race`) finds most of those mistakes. [Sync and the memory model](05_sync_and_the_memory_model.md) explains it.

## 4. Golden files

If the expected result is long, store it in a file. Such a file is called **golden**:

```go
var update = flag.Bool("update", false, "write the golden files again")
```

```go
golden := filepath.Join("testdata", "receipt.golden")
got := Receipt(shopping)
if *update {
	if err := os.WriteFile(golden, []byte(got), 0o644); err != nil {
		t.Fatal(err)
	}
}
want, err := os.ReadFile(golden)
```

**What just happened:** a normal run compares `Receipt(shopping)` with the file. After a wanted change you run `go test ./examples/i06.../price -run Golden -update`, and the test writes the file anew. The path is short because `go test` runs each test in the folder of its package.

The danger is obvious: `-update` turns any bug into the expected result. Look at the diff in Git before you commit it.

## 5. Examples are tests

```go
func ExampleParse() {
	fmt.Println(price.Parse("12.50"))
	fmt.Println(price.Parse("12"))
	// Output:
	// 1250 <nil>
	// 0 price "12": want a form like 12.50
}
```

**What just happened:** `go test` ran the function and compared what it printed with the comment below `// Output:`. The same code appears under `Parse` in the documentation, on [pkg.go.dev](https://pkg.go.dev/) for a published package. So the example in your documentation can't be out of date without a failing test. It's the idea of Python's `doctest` and Rust's doc tests.

This file starts with `package price_test`. That's the one case in which a folder may contain two packages. The test then sees only exported names, as a user of the package does. Use it for examples and for tests of the public side.

## 6. Handlers without a network

An HTTP handler is a function that gets a request and a writer. `httptest` makes both:

```go
rec := httptest.NewRecorder()
req := httptest.NewRequest("GET", "/cents?price=12.50", nil)
Handler().ServeHTTP(rec, req)
if rec.Code != http.StatusOK || rec.Body.String() != "1250\n" {
	t.Errorf("got %d %q, want 200 and 1250", rec.Code, rec.Body)
}
```

```text
200 "1250\n"
400 "bad price\n"
```

**What just happened:** no port was opened. The recorder wrote down status and body, and the test looked at them. If you want to test the client side too, `httptest.NewServer(Handler())` starts a real server on `127.0.0.1` with a free port and gives you its address in `srv.URL`. In Go 1.27 or later, `httptest.NewTestServer(t, Handler())` does the same with a network in memory, and the documentation recommends it for most tests. [HTTP services](08_http_services.md) uses it.

## 7. Time under control

This cache forgets a price after an hour. How do you test that without waiting for an hour?

```go
func TestCacheForgets(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		c := NewCache(time.Hour)
		c.Set("tea", 450)

		time.Sleep(59 * time.Minute)
		if _, ok := c.Get("tea"); !ok {
			t.Error("forgotten after 59 minutes, want one hour")
		}
		time.Sleep(2 * time.Minute)
		if got, ok := c.Get("tea"); ok {
			t.Errorf("still %d after 61 minutes", got)
		}
	})
}
```

```console
--- PASS: TestCacheForgets (0.00s)
```

**What just happened:** the package `testing/synctest` (since Go 1.25) ran the function in a **bubble** with its own clock. It starts at midnight on 1 January 2000. When everything in the bubble is asleep or waiting, the clock jumps to the next moment at which something happens. So 61 minutes took no time, and `Cache` didn't need a special "fake clock" parameter.

Goroutines that you start in the bubble belong to it. `synctest.Wait()` waits until all of them are blocked or finished, and `synctest.Sleep` (Go 1.27) is a sleep followed by a `Wait`. Two things don't work: waiting for a real network, and waiting for a goroutine outside the bubble. For HTTP, use `httptest.NewTestServer`.

## 8. Benchmarks

`Parse` has an older version, `ParseOld`, that uses `strings.Split`. Is the new one faster?

```go
func BenchmarkParse(b *testing.B) {
	b.Run("impl=old", func(b *testing.B) {
		b.ReportAllocs()
		for b.Loop() {
			ParseOld("12.50")
		}
	})
	b.Run("impl=new", func(b *testing.B) {
		b.ReportAllocs()
		for b.Loop() {
			Parse("12.50")
		}
	})
}
```

```console
$ go test -run '^$' -bench=Parse ./examples/i06.../price
cpu: 13th Gen Intel(R) Core(TM) i5-1335U
BenchmarkParse/impl=old-12 	31871887	        36.77 ns/op	      32 B/op	       1 allocs/op
BenchmarkParse/impl=new-12 	63671481	        18.70 ns/op	       0 B/op	       0 allocs/op
```

**How to read a line:** the name with the number of processors (`-12`), how many rounds ran, the average time of one round, the memory allocated per round, and the number of allocations per round. The old version allocates 32 bytes, the slice that `strings.Split` returns: two strings of 16 bytes. `strings.Cut` returns its parts without a slice.

`-run '^$'` matches no test, so only the benchmarks run. `b.Loop()` (since Go 1.24) decides how long to go on, about one second by default. Set-up code before the loop isn't measured.

**The old form.** Older code writes `for range b.N`. There the compiler may throw away a call whose result nobody uses. The example has a function `add` in both forms:

```console
BenchmarkAddOldStyle-12    	1000000000	         0.1141 ns/op
BenchmarkAdd-12            	1000000000	         0.4614 ns/op
```

0.11 ns is less than one clock cycle of this processor. The old loop measured nothing at all. `b.Loop` keeps parameters and results alive, so prefer it.

**One run is not a comparison.** Times vary with temperature and other programs. Run it ten times and let `benchstat` judge (`go install golang.org/x/perf/cmd/benchstat@latest`):

```console
$ go test -run '^$' -bench=Parse -count=10 ./examples/i06.../price > bench.txt
$ benchstat -col /impl bench.txt
         │     old     │                 new                 │
         │   sec/op    │   sec/op     vs base                │
Parse-12   36.61n ± 2%   19.43n ± 2%  -46.91% (p=0.000 n=10)
```

**What just happened:** `-col /impl` compared the parts after `impl=` in the names. The median fell by 47 %, and the small p-value says that chance is an unlikely explanation. If there's no clear difference, `benchstat` prints `~`. (Measured on 30 December 2026 on the author's machine.) To compare two versions of your code, run the same benchmark before and after the change, and call `benchstat old.txt new.txt`.

Allocation counts, unlike times, are the same in nearly every run. So a normal test can check them: `testing.AllocsPerRun`. Exercise 3 does. Where allocations come from is a topic of [Memory layout and performance](../03-advanced/02_memory_layout_and_performance.md).

## 9. Fuzzing: a real bug

This is the older version. The four cases that section 1 shows pass for it too. Can you see the bug?

```go
func ParseOld(text string) (int, error) {
	parts := strings.Split(text, ".")
	if len(parts) != 2 || len(parts[1]) != 2 {
		return 0, fmt.Errorf("price %q: %w", text, ErrFormat)
	}
	euros, err1 := strconv.Atoi(parts[0])
	cents, err2 := strconv.Atoi(parts[1])
	if err := errors.Join(err1, err2); err != nil {
		return 0, fmt.Errorf("price %q: %w", text, err)
	}
	if euros < 0 {
		cents = -cents
	}
	return euros*100 + cents, nil
}
```

A fuzz test needs no expected values. It needs a **property**, a rule that holds for every input. A good one: whatever `Format` writes, parsing gives back.

```go
func FuzzOldRoundTrip(f *testing.F) {
	f.Add(int32(1250)) // seeds: examples to start from
	f.Add(int32(-320))
	f.Fuzz(func(t *testing.T, cents int32) {
		text := Format(int(cents))
		got, err := ParseOld(text)
		if err != nil || got != int(cents) {
			t.Errorf("Format(%d) = %q, ParseOld gives %d, %v", cents, text, got, err)
		}
	})
}
```

```console
$ go test -fuzz=FuzzOldRoundTrip ./examples/i06.../price
fuzz: elapsed: 0s, gathering baseline coverage: 0/2 completed
fuzz: elapsed: 0s, gathering baseline coverage: 2/2 completed, now fuzzing with 12 workers
fuzz: elapsed: 0s, execs: 100 (777/sec), new interesting: 2 (total: 4)
--- FAIL: FuzzOldRoundTrip (0.13s)
    --- FAIL: FuzzOldRoundTrip (0.00s)
        fuzz_test.go:15: Format(-96) = "-0.96", ParseOld gives 96, <nil>
    
    Failing input written to testdata/fuzz/FuzzOldRoundTrip/c8be9e1431908f2d
    To re-run:
    go test -run=FuzzOldRoundTrip/c8be9e1431908f2d
```

**What just happened:** after about 100 tries the fuzzer had −96 cents. "-0.96" splits into "-0" and "96". `Atoi("-0")` is 0, the minus is gone, and `if euros < 0` never fires. Every discount below one euro would become a surcharge. `Parse` takes the minus off first:

```text
-3.20: ParseOld gives -320, Parse gives -320
-0.05: ParseOld gives 5, Parse gives -5
```

The fuzzer changes the seeds at random and watches which parts of your code run. Inputs that reach new code are kept and changed further. It stores a failing input in `testdata/fuzz/`. From then on every plain `go test` tries it again, so the find becomes a permanent test. Commit that file. (After trying this yourself, delete the folder `testdata/fuzz`, because `ParseOld` stays broken on purpose.)

```mermaid
flowchart LR
    S["seeds from f.Add<br/>and testdata/fuzz"] --> M["change an input"]
    M --> R["run the function"]
    R --> Q{"property holds?"}
    Q -- "no" --> W["store the input in testdata/fuzz<br/>and stop"]
    Q -- "yes" --> C{"new code reached?"}
    C -- "yes" --> K["keep the input"]
    K --> M
    C -- "no" --> M
```

Practical points:

- Without `-fuzztime=30s` it runs until it finds something or until you press Ctrl+C.
- Arguments may be strings, `[]byte`, booleans and numbers, but no structs. Build your struct inside the function.
- Good properties: a round trip, "never panics", "same result as the slow and simple version", "the output is sorted and has the same length".
- With `-fuzz`, Go runs the normal tests first and stops if one fails. `-run=FuzzOldRoundTrip` leaves them out.

## 10. Coverage

```console
$ go test -coverprofile=c.out ./examples/i06.../price
ok  	example.com/studygo/examples/i06_testing_benchmarks_and_fuzzing/price	0.206s	coverage: 95.7% of statements
$ go tool cover -func=c.out
…/price/price.go:15:	Parse		100.0%
…/price/price.go:34:	ParseOld	80.0%
…/price/price.go:51:	Format		100.0%
```

**What just happened:** Go counted which statements ran at least once. `go tool cover -html=c.out` opens the source in the browser, with the missed lines in red. Here the two error returns of `ParseOld` were never reached.

Coverage tells you what is **not** tested. It doesn't tell you what is right. A table for `ParseOld` with "-3.20" and two bad inputs reaches 100 %, and the bug is still there.

## From Python and Rust

| Task | Python | Rust | Go |
|---|---|---|---|
| run all tests | `pytest` | `cargo test` | `go test ./...` |
| run one | `pytest -k name` | `cargo test name` | `go test -run 'TestX/case' ./pkg` |
| check | `assert a == b` | `assert_eq!(a, b)` | `if a != b { t.Errorf(…) }` |
| table | `@pytest.mark.parametrize` | a loop, or a crate | slice of structs and `t.Run` |
| set-up and clean-up | fixtures | `Drop` | helper with `t.Cleanup` |
| temporary folder | `tmp_path` | crate `tempfile` | `t.TempDir()` |
| replace a part | `monkeypatch`, `mock` | a trait with a fake | an interface with a fake |
| fake clock | `freezegun`, `time-machine` | `tokio::time::pause` | `testing/synctest` |
| examples as tests | `doctest` | doc tests | `ExampleX` with `// Output:` |
| benchmark | `pytest-benchmark`, `timeit` | crate `criterion` | `BenchmarkX` with `b.Loop` |
| random inputs | `hypothesis` | `proptest`, `cargo-fuzz` | `FuzzX` |
| coverage | `coverage.py` | `cargo llvm-cov` | `go test -cover` |

**The shift from Python.** There are no fixtures that appear by name. You call a helper, and it's an ordinary function. There's no patching at run time either: if a test should replace the database, the code must accept an interface. `hypothesis` builds structured data from strategies and shrinks it well. Go's fuzzer is simpler. It only knows basic types, but it's guided by coverage, which helps with parsers and file formats.

**The shift from Rust.** Rust runs the tests of a crate in parallel threads by default. Go runs the tests **within** a package one by one, until you write `t.Parallel()`, but tests several packages at the same time. Unit tests live in their own files next to the code and not in a `mod tests`. Benchmarks and fuzzing need no extra crate.

## Visualize it

Which tool for which question?

```mermaid
flowchart TD
    A["What do you want to know?"] --> B{"Is it about speed?"}
    B -- "yes" --> C["Benchmark with b.Loop,<br/>10 runs, benchstat"]
    B -- "no" --> D{"Can you list<br/>the expected results?"}
    D -- "yes, short ones" --> E["Table test"]
    D -- "yes, but they are long" --> F["Golden file"]
    D -- "no, but I know a rule<br/>that always holds" --> G["Fuzz test"]
    E --> H{"Files, HTTP or time?"}
    H -- "files" --> I["t.TempDir"]
    H -- "HTTP" --> J["httptest"]
    H -- "time" --> K["synctest"]
```

**Reading the diagram:** start with the table. It covers most code. Fuzzing is worth it for everything that reads input from outside: parsers, decoders, protocols. A benchmark answers only the question about speed, and only for the input that you give it.

## Common mistakes

- **Messages like "wrong result".** Nobody can act on them. → Show input, result and expected value.
- **`time.Sleep(100 * time.Millisecond)` to wait for a goroutine.** Too short on a slow machine, wasted on a fast one. → `synctest`, or wait for a channel.
- **`defer` in a test with parallel subtests.** It runs too early. → `t.Cleanup`.
- **Calling `t.Fatal` in another goroutine.** It ends only that goroutine, and the documentation forbids it. → `t.Error` there, or send the error back to the test.
- **Comparing structs that contain slices with `==`.** It doesn't compile. → `slices.Equal`, `maps.Equal`, or `reflect.DeepEqual`.
- **Trusting one benchmark run.** → `-count=10` and `benchstat`.
- **Being surprised by `(cached)`.** Go shows the stored result if nothing has changed. → `-count=1` runs the tests again.
- **Testing private details.** Every refactoring breaks such tests. → Test what callers see.

## Interview corner

**Q1. What is a table-driven test, and why is it popular in Go?**

<details><summary>Answer</summary>

A slice of structs with inputs and expected results, and one loop that checks each of them, usually in a subtest with `t.Run`. New cases cost one line, all failures are reported, and every case has a name that you can select with `-run`. It fits a language without an assertion library, because the comparison is written only once.
</details>

**Q2. What is the difference between `t.Error` and `t.Fatal`?**

<details><summary>Answer</summary>

Both mark the test as failed. `Error` continues, so you see several problems in one run. `Fatal` ends the test function at once, which makes sense when later steps depend on this one. `Fatal` must be called from the goroutine that runs the test.
</details>

**Q3. How do you test code that depends on time?**

<details><summary>Answer</summary>

Since Go 1.25 with `testing/synctest`: code in the bubble sees a fake clock that jumps forward when all goroutines in it are blocked. Before that, people passed a clock as a parameter (a function `now func() time.Time` or an interface), which still works well. Real sleeps make tests slow and unreliable.
</details>

**Q4. What do the numbers in `BenchmarkX-8  1000000  1200 ns/op  64 B/op  2 allocs/op` mean?**

<details><summary>Answer</summary>

The benchmark ran with `GOMAXPROCS` 8. It did one million rounds with an average of 1,200 nanoseconds. Each round allocated 64 bytes in two allocations. To compare versions you need several runs and `benchstat`, because times vary.
</details>

**Q5. Why was `b.Loop` introduced?**

<details><summary>Answer</summary>

With `for range b.N` the compiler could remove calls whose results weren't used, set-up code was measured unless you called `b.ResetTimer`, and the whole function ran several times with a growing `b.N`. `b.Loop` (Go 1.24) keeps parameters and results alive, times only the loop and runs the function once per measurement.
</details>

**Q6. What can fuzzing find that unit tests don't? What do you need for it?**

<details><summary>Answer</summary>

Inputs that nobody thought of: odd bytes, empty strings, extreme numbers. You need a property that must hold for all inputs, such as "decode(encode(x)) equals x" or "doesn't panic". The fuzzer is guided by coverage and stores each failing input as a new test. But a minute without a failure isn't a proof that there's no bug.
</details>

**Q7. Is 100 % coverage a good goal?**

<details><summary>Answer</summary>

Coverage counts statements that ran, not results that were checked. It's useful for finding untested error paths. As a target number it leads to tests that call code without checking anything. Better: cover the important behaviour and the error paths, and look at what is missing.
</details>

## Exercises

Open `code/exercises/i06_testing_benchmarks_and_fuzzing/exercises.go`. All tests fail at the start.

### Exercise 1 — a table that finds bugs (easy)

This time you write the test data. `MaxCases()` returns cases for a function that finds the largest number in a slice. The test runs your table against a correct function, which must pass, and against six wrong ones, which your table must catch. (`TestMaxCases`)

<details><summary>Solution</summary>

```go
func MaxCases() []Case {
	return []Case{
		{[]int{7}, 7},            // the smallest input
		{[]int{9, 1, 2}, 9},      // first
		{[]int{1, 9, 2}, 9},      // middle
		{[]int{1, 2, 9}, 9},      // last
		{[]int{-5, -2, -9}, -2},  // all below zero
		{[]int{-100, 3, 50}, 50}, // a large number with a minus
	}
}
```
The case with only negative numbers catches the classic mistake of starting with `best := 0`. Testing your tests with wrong versions is a method of its own, called mutation testing.
</details>

### Exercise 2 — a helper (easy)

`AssertEqual(t, got, want)` compares two slices and reports one message with both. The error must appear at the line of the caller. (`TestAssertEqual`)

<details><summary>Solution</summary>

```go
func AssertEqual(t TB, got, want []int) {
	t.Helper()
	if !slices.Equal(got, want) {
		t.Errorf("got %v, want %v", got, want)
	}
}
```
The parameter is a small interface, so the test can hand over a fake that writes everything down. The real `testing.TB` is an interface too. It covers `*testing.T`, `*testing.B` and `*testing.F`, and it's the right parameter type for helpers in your own code.
</details>

### Exercise 3 — fewer allocations (medium)

`JoinInts` is correct but slow. Measure it first: `go test -run '^$' -bench=JoinInts ./exercises/i06...`. Then rewrite it so that it needs at most three allocations for 1,000 numbers, and measure again. (`TestJoinInts`)

<details><summary>Solution</summary>

```go
func JoinInts(nums []int, sep string) string {
	buf := make([]byte, 0, len(nums)*(8+len(sep)))
	for i, n := range nums {
		if i > 0 {
			buf = append(buf, sep...)
		}
		buf = strconv.AppendInt(buf, int64(n), 10)
	}
	return string(buf)
}
```
`strconv.AppendInt` writes the digits directly into the buffer, without a string in between. On the author's machine, time fell from 780 to 14 microseconds and allocations from 2,898 to 2. A `strings.Builder` with `Grow` works as well.
</details>

### Exercise 4 — let the fuzzer find it (medium)

`EncodeList` has a bug. Don't read the code yet. Run `go test -run=FuzzList -fuzz=FuzzList ./exercises/i06...` and look at the input that it finds. Repair the function and run the fuzzer again for ten seconds. (`TestList`)

<details><summary>Solution</summary>

```go
// escaper puts a backslash in front of every comma and every backslash.
var escaper = strings.NewReplacer(`\`, `\\`, ",", `\,`)

// EncodeList turns one or more texts into a single text. DecodeList turns it back.
// A comma separates the texts.
func EncodeList(items []string) string {
	out := make([]string, len(items))
	for i, item := range items {
		out[i] = escaper.Replace(item)
	}
	return strings.Join(out, ",")
}
```
On my machine the fuzzer answered `EncodeList(["0" "\\"]) = 0,\, and back it is ["0" ""]`. A backslash in the data was read as an escape character. Whoever escapes something must escape the escape character too. `NewReplacer` goes through the text once, so it doesn't escape its own backslashes. The failing input is now in `testdata/fuzz/FuzzList/` and stays there as a test.
</details>

### Exercise 5 — wait, but not for ever (medium)

`WaitReady(check, pause, limit)` calls `check` at once and then after every pause. It returns true when `check` does, and false as soon as the next call would come after the limit. The test uses `synctest`, so it checks the exact time and needs none. (`TestWaitReady`)

<details><summary>Solution</summary>

```go
func WaitReady(check func() bool, pause, limit time.Duration) bool {
	deadline := time.Now().Add(limit)
	for !check() {
		if time.Now().Add(pause).After(deadline) {
			return false
		}
		time.Sleep(pause)
	}
	return true
}
```
`After` is strict, so a call exactly at the limit still happens. A test with real time couldn't check this case reliably. In production code you'd also accept a `context`, so that the caller can stop the waiting. See [Select, context and concurrency patterns](04_select_context_and_concurrency_patterns.md).
</details>

### Exercise 6 — make it small (hard)

A failing input of 4,000 bytes is hard to read. `Shrink(input, fails)` removes parts as long as the rest still fails. In the end, no single byte can be removed. The test allows 200 calls of `fails`, so one byte at a time is too slow. (`TestShrink`)

<details><summary>Solution</summary>

```go
func Shrink(input string, fails func(string) bool) string {
	size := max(len(input)/2, 1)
	for {
		removed := false
		for start := 0; start+size <= len(input); {
			shorter := input[:start] + input[start+size:]
			if fails(shorter) {
				input, removed = shorter, true // the next piece has moved to start
			} else {
				start += size
			}
		}
		if removed {
			continue // other pieces may be superfluous now
		}
		if size == 1 {
			return input
		}
		size /= 2
	}
}
```
It tries to remove halves, then quarters, and so on down to single bytes. If a round removed something, the same size gets another round, because now other parts may have become superfluous. The fuzzer does something similar when it prints "minimizing", and `hypothesis` is famous for doing it well.
</details>

## Recap

- `go test` does everything: tests, examples, benchmarks, fuzzing, coverage.
- Put the cases in a table and run each with `t.Run`. Messages show input, result and expected value.
- `t.Helper`, `t.TempDir`, `t.Cleanup` keep tests short and clean. `t.Parallel` continues after the outer function has returned.
- `httptest` tests handlers without a port. `synctest` (1.25) makes hours pass in no time.
- Use `for b.Loop()` (1.24), run benchmarks ten times and compare them with `benchstat`.
- A fuzz test checks a rule for random inputs and stores every failure as a new test.
- Coverage shows what isn't tested, not what is correct.

## Go deeper

- [Go Wiki: TableDrivenTests](https://go.dev/wiki/TableDrivenTests) — the form in its variants, with parallel subtests.
- [More predictable benchmarking with testing.B.Loop](https://go.dev/blog/testing-b-loop) — what went wrong with `b.N`.
- [Testing Time (and other asynchronicities)](https://go.dev/blog/testing-time) — how the bubble works, with an HTTP example.
- [Tutorial: Getting started with fuzzing](https://go.dev/doc/tutorial/fuzz) — a second worked example: reversing a string.
- [The cover story](https://go.dev/blog/cover) — how Go measures coverage.
- [Package testing](https://pkg.go.dev/testing) — the overview at the top is worth ten minutes.
- [benchstat](https://pkg.go.dev/golang.org/x/perf/cmd/benchstat) — how to read its tables, and advice for good measurements.
- LeetCode, as code that asks for a property test: [Encode and Decode TinyURL](https://leetcode.com/problems/encode-and-decode-tinyurl/) (Medium, a round trip) · [Design Authentication Manager](https://leetcode.com/problems/design-authentication-manager/) (Medium, entries that expire).

**Next:** [lesson 07 — I/O, files, JSON and time](07_io_files_json_and_time.md).
