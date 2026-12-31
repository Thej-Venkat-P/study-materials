# Memory layout and performance — find the slow place, then make it fast

**13 · Go › Advanced · Lesson 02** · ~85 min · Level: Core · Prerequisites: [Scheduler and garbage collector](01_scheduler_and_garbage_collector.md), [Testing, benchmarks and fuzzing](../02-intermediate/06_testing_benchmarks_and_fuzzing.md), [Structs, methods and pointers](../01-basics/06_structs_methods_and_pointers.md), [Rust: performance and profiling](../../09-rust/03-advanced/07_performance_and_profiling.md) · updated: 2026-12-31

> **Run the example** (from `13-go/code`): `go run ./examples/a02...`, and its benchmarks: `go test -run '^$' -bench . ./examples/a02.../...`
> **Check your exercises:** `go test ./exercises/a02...`, one exercise only: `go test ./exercises/a02... -run TestLayout` · solutions in `code/solutions/a02_memory_layout_and_performance/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Work out the size of a struct with its gaps, and make it smaller by changing the order of the fields.
- Ask the compiler what goes on the stack and what on the heap, and read its answer.
- Count allocations, and avoid the most common ones.
- Say why the order of memory accesses can matter more than the number of steps.
- Find the slow place with `pprof`, for CPU time and for memory, and prove the improvement with `benchstat`.
- Use profile-guided optimisation, and know how much to expect.
- Compare Python, Go and Rust fairly on one task.

## Big picture

Most programs are fast enough. When one isn't, the reason is nearly always one of three: too much work (the algorithm), too much garbage (allocations), or memory that is scattered (the cache). Go has a tool for each of them, and all the tools come with the installation.

It's like a slow move from one flat to another. You could buy a faster van. But first look where the time goes. Maybe somebody unpacks the toolbox again for every single screw. This lesson has exactly that case: a program with a toolbox in the loop, which gets 200 times faster without any trick.

The rule for all of it: **measure, change one thing, measure again.** Guessing is wrong surprisingly often.

| Question | Tool |
|---|---|
| Is version B faster than A? | benchmark and `benchstat` |
| Where does the time go? | CPU profile, `go tool pprof` |
| Who allocates? | memory profile, `-benchmem` |
| Why is this value on the heap? | `go build -gcflags=-m` |
| Does the collector work too much? | `GODEBUG=gctrace=1` ([lesson 01](01_scheduler_and_garbage_collector.md)) |

## 1. Gaps between the fields

A struct is its fields, one after another. But an `int64` wants an address that is a multiple of 8, and an `int32` a multiple of 4. This is called **alignment**. If the address doesn't fit, the compiler leaves a gap, called **padding**:

```go
// Loose has its fields in the order in which somebody thought of them.
type Loose struct {
	Active bool
	ID     int64
	Kind   uint8
	Price  float64
	Sold   bool
}

// Tight has the same fields, the large ones first.
type Tight struct {
	ID     int64
	Price  float64
	Active bool
	Kind   uint8
	Sold   bool
}
```

```text
Active 0 ID 8 Kind 16 Price 24 Sold 32
Loose: 40 bytes, Tight: 24 bytes
```

**What just happened:** `Active` takes 1 byte at position 0, but `ID` can only start at 8. So 7 bytes are wasted. The same happens after `Kind`. The size itself must also be a multiple of the largest alignment, so that a slice of such structs works. That's why 33 became 40. In `Tight` the three small fields share one block of 8.

The rule: **large fields first, small ones last.** For ten million structs in memory, this saves 160 MB. For a struct that exists three times, a readable order is worth more. The Go compiler never changes the order itself. (Rust does.)

## 2. Stack or heap?

A local variable can live in two places. The **stack** costs nothing: when the function returns, everything is gone at once. The **heap** costs twice: once for the allocation, and again when the collector has to look after the value.

You don't choose the place in Go, neither with `&` nor with `new`. The compiler does. It checks whether a value can still be needed after the function has returned. If it can't rule that out, the value **escapes** to the heap. You can ask for its reasons:

```go
// Local uses a pointer, but only inside the function.
func Local() int {
	p := &Point{3, 4}
	return Dist(p)
}

// New returns a pointer, so the point has to outlive the function.
func New(x, y int) *Point {
	return &Point{x, y}
}

// Print passes the point to a parameter of type any.
func Print(p Point) {
	fmt.Println(p)
}

// Counter returns a function that uses n later.
func Counter() func() int {
	n := 0
	return func() int { n++; return n }
}
```

```console
$ go build -gcflags=-m ./examples/a02.../escape
escape.go:12:6: can inline Dist
escape.go:12:11: p does not escape
escape.go:16:7: &Point{...} does not escape
escape.go:22:9: &Point{...} escapes to heap
escape.go:27:14: p escapes to heap
escape.go:32:2: moved to heap: n
```

(I left out the paths and the other lines about inlining.)

```mermaid
flowchart TD
    A["a value is created"] --> B{"Can somebody still use it<br/>after the function returns?"}
    B -- "no" --> C{"Is its size known<br/>and not too large?"}
    B -- "yes, or not sure" --> H["heap"]
    C -- "yes" --> S["stack: free of charge"]
    C -- "no" --> H
```

**What just happened:** in `Local` there's a pointer, and still no heap, because `Dist` only reads through it. So passing a pointer **down** is cheap. Returning one **up** isn't. `Print` hands the point to a parameter of type `any`, and the compiler can't see what `fmt` does with it. The variable `n` must live as long as the closure.

These decisions change from version to version, usually for the better. [Since Go 1.25](https://go.dev/blog/allocation-optimizations), a small slice made with a size that's only known at run time can start on the stack too. So don't learn the list by heart. Ask the compiler.

## 3. Counting allocations

```go
count := func(name string, f func()) {
	fmt.Printf("%-28s %v\n", name, testing.AllocsPerRun(100, f))
}
count("pointer that stays local", func() { escape.Local() })
count("pointer that is stored", func() { keepPoint = escape.New(3, 4) })
count("struct in an interface", func() { keepAny = *keepPoint })
```

```text
pointer that stays local     0
pointer that is stored       1
struct in an interface       1
append 1000 numbers          9
the same with make           1
```

**What just happened:** `testing.AllocsPerRun` counts how often a function goes to the heap. Unlike times, this number is the same on every machine. The slice moved nine times while it grew. With `make([]int, 0, 1000)` it had room from the start.

These are the usual sources, and what to do about them:

| Source | Better |
|---|---|
| `append` without a known size | `make([]T, 0, n)` |
| `s += part` in a loop | `strings.Builder`, with `Grow` if the size is known |
| `strings.Split` to get at one part | `strings.Cut` |
| `fmt.Sprintf("%d", n)` in a hot loop | `strconv.Itoa`, `strconv.AppendInt` |
| `[]*T` with small structs | `[]T` |
| a new buffer for each request | reuse one, or `sync.Pool` (next lesson) |

But only in places that a profile shows you. One allocation takes some tens of nanoseconds. A single network request takes ten thousand times as long.

## 4. Memory that lies close together is fast

A processor doesn't fetch single bytes. It fetches **cache lines** of 64 bytes, and it guesses what you'll need next. If you walk through memory in order, the next value is already there. If you jump, the processor waits.

| The same result, two arrangements | Time |
|---|---|
| add up 16 million numbers of a grid, row by row | 4.6 ms |
| … column by column | 51.7 ms |
| add up a field of 1 million structs in `[]particle` | 2.8 ms |
| … in `[]*particle`, scattered over the heap | 6.2 ms |
| two goroutines, each with its own counter, 64 bytes apart | 0.45 ms |
| … 8 bytes apart | 2.6 ms |

(Medians of at least five runs of the benchmarks `Grid`, `Sum` and `Counters`, 31 December 2026, on the author's machine, a laptop with an i5-1335U.)

**What this means:** in the grid, both loops do the same 16 million additions. Column by column, every step lands in a different cache line, and that made it 11 times slower. Big O doesn't see this difference.

The last pair surprises most people. The two goroutines share **no** variable, so there's no data race. But both counters are in the same cache line, and the line travels back and forth between two cores. This is called **false sharing**. It matters only for values that several cores write all the time.

So the simple rule in Go is: put your data into slices of structs, and go through them in order.

## 5. Where does the time go? `pprof`

The package `report` in the example adds up the time per path in a web server log, with lines such as `GET /shop/cart 200 2ms`. The first version works, and 1,000 lines take 6 ms. That's 6 µs per line. Can you see why?

```go
for _, line := range lines {
	pattern := regexp.MustCompile(`^(\w+) (\S+) (\d+) (\d+)ms$`)
	m := pattern.FindStringSubmatch(line)
	if m == nil {
		return nil, fmt.Errorf("bad line %q", line)
	}
	ms, err := strconv.Atoi(m[4])
	if err != nil {
		return nil, fmt.Errorf("bad line %q: %w", line, err)
	}
	totals[m[2]] += ms
}
```

Suppose you can't. A **CPU profile** interrupts the program 100 times per second and writes down which function is running. `go test` can record one during a benchmark:

```console
$ go test -run '^$' -bench Report/v=1 -benchtime 2s -cpuprofile cpu.out ./examples/a02.../report
$ go tool pprof -top -cum cpu.out
Duration: 2.27s, Total samples = 3.14s (138.36%)
      flat  flat%   sum%        cum   cum%
     0.01s  0.32%  0.32%      2.38s 75.80%  …/report.V1
         0     0%  0.32%      2.10s 66.88%  regexp.MustCompile
     0.04s  1.27%  1.59%      2.10s 66.88%  regexp.compile
     0.01s  0.32%  1.91%      0.89s 28.34%  regexp.compileOnePass
     0.04s  1.27%  3.18%      0.83s 26.43%  runtime.mallocgc
```

**How to read it:** `flat` is the time in the function itself. `cum` (cumulative) also includes everything that it calls. `V1` does nearly nothing itself (0.01 s), but 2.38 s pass below it. Of these, 2.10 s go to `MustCompile`. The percentages refer to all samples, including those of the garbage collector on other processors. That's why there are more seconds of samples than of time.

Which line is it? `-list` prints the source with the times:

```console
$ go tool pprof -list 'report.V1' cpu.out
         .      2.10s     15:		pattern := regexp.MustCompile(`^(\w+) (\S+) (\d+) (\d+)ms$`)
      10ms      270ms     16:		m := pattern.FindStringSubmatch(line)
```

There's the toolbox: the pattern is compiled again for each line. In version 2, it moves out of the function into a package variable.

`go tool pprof -http=: cpu.out` shows the same data in the browser, as a flame graph. In a running service, the package `net/http/pprof` delivers such profiles over HTTP. That's part of [Services in production](05_services_in_production.md).

## 6. The second round: who allocates?

After a change, the profile looks different, so take a new one. This time it's about memory:

```console
$ go test -run '^$' -bench Report/v=2 -memprofile mem.out ./examples/a02.../report
$ go tool pprof -sample_index=alloc_space -top mem.out
      flat  flat%   sum%        cum   cum%
 5703.20kB 48.66% 48.66%  5712.18kB 48.74%  regexp.(*Regexp).doOnePass
 5703.12kB 48.66% 97.32% 11413.45kB 97.38%  regexp.(*Regexp).FindStringSubmatch
```

**What just happened:** everything that's left comes from the regular expression, two allocations per line. `alloc_space` counts all memory that was ever allocated. The default of a memory profile from a running service is `inuse_space`: what is in memory now. You need that one to find a leak.

The format is so simple that no pattern is needed. Version 3:

```go
_, rest, _ := strings.Cut(line, " ") // the method
path, rest, _ := strings.Cut(rest, " ")
_, last, _ := strings.Cut(rest, " ") // the status
digits, ok := strings.CutSuffix(last, "ms")
ms, err := strconv.Atoi(digits)
if !ok || err != nil {
	return nil, fmt.Errorf("bad line %q", line)
}
totals[path] += ms
```

```text
map[/:9387 /login:9405 /shop:9393 /shop/cart:9399 /static/app.js:9411]
all equal: true <nil> <nil> <nil>
```

All three versions in one comparison, by `benchstat` from [lesson 06](../02-intermediate/06_testing_benchmarks_and_fuzzing.md) of the intermediate section:

```console
$ go test -run '^$' -bench Report -count 6 ./examples/a02.../report > bench.txt
$ benchstat -col /v bench.txt
          │       1       │                  2                  │                  3                  │
          │    sec/op     │    sec/op     vs base               │    sec/op     vs base               │
Report-12   6250.15µ ± 2%   348.58µ ± 2%  -94.42% (p=0.002 n=6)   29.55µ ± 13%  -99.53% (p=0.002 n=6)
```

**What just happened:** per 1,000 lines, 6.25 ms became 0.35 ms and then 0.03 ms. The allocations fell from 108,000 to 2,000 to 2. (Measured on 31 December 2026 on the author's machine.) The first step was a repair, and everybody should do it. The second has a price: the third version checks less. It accepts `GET / abc 5ms`, because it never looks at the status. Whether that's all right is your decision, not the profiler's.

## 7. What the compiler does for you

**Inlining.** For a small function, the compiler copies the body to the place of the call. It saves the call, and it helps escape analysis, as `Dist` showed. You don't have to do anything except write small functions.

**Bounds checks.** Every `s[i]` checks the index first. If the compiler can prove that `i` is valid, it leaves the check out. `go build -gcflags=-d=ssa/check_bce` prints the checks that are left:

```go sketch
func sum4(b []byte) int {
	return int(b[0]) + int(b[1]) + int(b[2]) + int(b[3]) // 4 checks
}

func sum4hint(b []byte) int {
	_ = b[3] // 1 check, and b[0] to b[3] are proven
	return int(b[0]) + int(b[1]) + int(b[2]) + int(b[3])
}
```

A loop with `for i := range s` needs no check for `s[i]`. You'll see the line `_ = b[3]` in the standard library. In your own code it pays off only in the hottest loops.

There's no "release mode" as in Rust. `go build` always optimises. (`-race` is the exception that makes programs slow.)

## 8. Profile-guided optimisation

The compiler doesn't know which functions are hot. You can tell it with a CPU profile. This is **PGO**, in Go since 1.21. The compiler then inlines more in the hot places, and calls the usual type behind an interface directly.

```console
$ go test -run '^$' -bench Report/v=2 -cpuprofile cpu.out ./examples/a02.../report
$ go test -run '^$' -bench Report/v=2 -pgo=cpu.out ./examples/a02.../report
```

Version 2 needed 356 µs without the profile and 325 µs with it, 9% less (medians of 12 runs each, taken in turns, same machine and day). [The documentation](https://go.dev/doc/pgo) speaks of 2 to 14% for typical programs. No line of code changes.

In a real project, take the profile in production and store it as `default.pgo` next to `package main`. `go build` then finds it by itself. A somewhat old profile still helps. Compared with the factor of 200 from section 6, it's small. So PGO comes last.

## 9. One task, three languages

How many prime numbers are there below 10 million? All programs use the sieve of Eratosthenes with one byte per number, and each measures only the calculation, not its own start. The sources are in the folder `sieve` of the example.

```go
composite := make([]bool, n)
count := 0
for i := 2; i < n; i++ {
	if composite[i] {
		continue
	}
	count++
	for j := i * i; j < n; j += i {
		composite[j] = true
	}
}
return count
```

| Version | Command | Median |
|---|---|---|
| Python 3.14.4, plain loops | `python sieve.py` | 563 ms |
| Python with numpy 2.5.4 | the same program | 20 ms |
| Go 1.27.5 | `go build`, then the binary | 30 ms |
| Rust 1.99.1 | `rustc -C opt-level=3 sieve.rs` | 31 ms |
| Go, one bit per odd number (exercise 5) | benchmark of the solution | 9 ms |

(Median of three program runs, each of which takes the median of seven rounds; for the last row, five benchmark runs. 31 December 2026, on the author's machine.)

**What this means, and what it doesn't:**

- Go and Rust are equally fast here. Both turn this loop into nearly the same machine code. It's a simple loop without allocations. With a lot of small objects or vector instructions, the result may look different.
- Plain Python takes 19 times as long, because the interpreter handles every step.
- numpy is as fast as the compiled languages, because its inner loop **is** compiled C. If you can say it in arrays, Python isn't slow.
- The largest gain between two compiled programs came from the memory layout. One bit instead of one byte, and only the odd numbers: 0.6 MB instead of 10 MB, which fits into a cache.

One loop on one machine says nothing about "the fastest language". It does show what to look at first.

## From Python and Rust

| Question | Python | Rust | Go |
|---|---|---|---|
| Size of an integer in a list | a pointer (8 bytes) plus an object (28 bytes) | 8 bytes (`i64`) | 8 bytes (`int`) |
| Order of the fields | – | the compiler chooses, unless `#[repr(C)]` | as you write it |
| Stack or heap | everything on the heap | you decide: `Box`, `Vec`, `Rc` | the compiler decides |
| CPU profile | `cProfile`, `py-spy` | `perf`, `samply`, `cargo flamegraph` | `-cpuprofile`, `pprof`, built in |
| Memory profile | `tracemalloc` | `dhat`, `heaptrack` | `-memprofile`, built in |
| Benchmark | `timeit`, `pytest-benchmark` | `criterion` | `testing.B`, `benchstat` |
| Optimised build | – | `--release` | always |
| PGO | when CPython itself is built | `cargo pgo` | `default.pgo` |

**The shift from Python.** In Python you make a program fast by moving the loop into a library. In Go you may write the loop yourself. The new thing is that a list of objects isn't the natural form any more. `[]Particle` is one block of memory, like a numpy array with fields, and no value in it has an object of its own.

**The shift from Rust.** You know stack and heap from `Box` and `Vec`, where you decide. In Go, `&x` says nothing about the place, and a small change can move a value to the heap without a message. So you check with `-gcflags=-m` and a test with `AllocsPerRun`, instead of reading it from the types. In return you get profiles for CPU and memory without installing anything.

## Visualize it

The way through a performance problem:

```mermaid
flowchart TD
    A["Is it too slow?<br/>Write a benchmark."] --> B["CPU profile"]
    B --> C{"What is at the top?"}
    C -- "your own code" --> D["better algorithm,<br/>less work in the loop"]
    C -- "mallocgc, gcBgMarkWorker" --> E["memory profile,<br/>fewer allocations"]
    C -- "nearly nothing,<br/>the CPU is idle" --> F["it waits: network,<br/>database, locks"]
    D --> G["benchstat old new"]
    E --> G
    F --> H["block and mutex profile,<br/>go tool trace"]
    G -- "still too slow" --> B
    G -- "fast enough" --> I["stop"]
```

**Reading the diagram:** `mallocgc` is the function that allocates, and `gcBgMarkWorker` is the collector at work. If both are high up, count allocations. The box on the right matters too: a CPU profile only shows what runs. A program that waits for a database looks innocent there. And the most important box is the last one.

## Common mistakes

- **Optimising without a profile.** You make the code worse at a place that takes 1% of the time. → Profile first.
- **Pointers "to avoid a copy".** Copying a struct of 40 bytes takes about a nanosecond. The pointer may cost an allocation. → Values, unless the struct is large or must be changed.
- **`regexp.MustCompile` inside a function** that's called often. → A package variable. The same goes for templates, `http.Client` and database pools.
- **Comparing two single runs.** 5% difference may be noise. → `-count=10` and `benchstat`.
- **A benchmark with friendly data.** Ten elements fit into every cache. → Use sizes and values like the real ones.
- **Sorting the fields of every struct.** It makes the code harder to read and saves nothing if there are only a few. → Only for types that exist in millions.
- **Reading `flat` when you need `cum`.** The function that causes the trouble often does nothing itself. → Look at both, then use `-list`.

## Interview corner

**Q1. What is escape analysis?**

<details><summary>Answer</summary>

The compiler checks for every value whether something may still refer to it after the function has returned. If not, the value goes on the stack, which costs nothing and creates no garbage. Otherwise it goes on the heap. Typical reasons to escape: the address is returned or stored in something that lives longer, a closure captures the variable, the value goes into an interface, or the size is large. `go build -gcflags=-m` prints the decisions.
</details>

**Q2. Is it faster to pass a struct by pointer?**

<details><summary>Answer</summary>

Not in general. A small struct is copied in about a nanosecond, often in registers. A pointer costs an extra memory access and may force the value onto the heap, which is far more expensive. Pointers pay off for large structs, and you need them when the function should change the value. If in doubt: benchmark with `-benchmem`.
</details>

**Q3. A service uses too much CPU. How do you proceed?**

<details><summary>Answer</summary>

I'd take a CPU profile of about 30 seconds under real load through `net/http/pprof`, and look at it with `-top -cum` or as a flame graph. If `mallocgc` and the collector are high up, I'd take an allocation profile. Then I'd write a benchmark for the suspicious function, change one thing, compare with `benchstat`, deploy it and take a new profile. I'd change settings such as `GOGC` only after that.
</details>

**Q4. Why does the order of the fields in a struct matter?**

<details><summary>Answer</summary>

Each field must start at a multiple of its alignment, so gaps appear between small and large fields, and the total size is rounded up to the largest alignment. `bool, int64, bool` takes 24 bytes, `int64, bool, bool` takes 16. For millions of values this saves memory, and more of them fit into a cache line. Go keeps the order from the source code.
</details>

**Q5. What is false sharing?**

<details><summary>Answer</summary>

Two cores write different variables that happen to be in the same cache line of 64 bytes. The hardware keeps lines consistent, not variables, so the line moves back and forth, and both cores wait. There's no data race, and the result is correct, only slow. The cure: let each goroutine count in a local variable and add up at the end, or fill the space between the values.
</details>

**Q6. What does a CPU profile not show?**

<details><summary>Answer</summary>

Waiting. It takes samples only of what is running, so time spent waiting for the network, the database, a lock or a channel doesn't appear. For that there are the block profile, the mutex profile and `go tool trace`. It also doesn't show rare events well, since it samples only 100 times per second.
</details>

## Exercises

Open `code/exercises/a02_memory_layout_and_performance/exercises.go`. In exercises 1, 3 and 4 the code already works. The tests want it smaller or with fewer allocations.

### Exercise 1 — a smaller order (easy)

`Order` has 40 bytes. Bring it to 24 without removing a field or changing a type.

<details><summary>Solution</summary>

```go
type Order struct {
	Total    int64
	Customer int64
	Items    int32
	Country  [2]byte
	Paid     bool
	Gift     bool
}
```
8 + 8 + 4 + 2 + 1 + 1 = 24, with no gap. An array has the alignment of its elements, so `[2]byte` may stand anywhere. The tool `fieldalignment` from `golang.org/x/tools` finds such structs.
</details>

### Exercise 2 — calculate the layout (medium)

`Layout(fields)` returns the offset of each field and the size of the struct. Each field knows its size and its alignment. Section 1 has the two rules.

<details><summary>Solution</summary>

```go
func Layout(fields []Field) (offsets []int, size int) {
	largest := 1
	for _, f := range fields {
		size = roundUp(size, f.Align)
		offsets = append(offsets, size)
		size += f.Size
		largest = max(largest, f.Align)
	}
	return offsets, roundUp(size, largest)
}

// roundUp returns the next multiple of m that isn't smaller than n.
func roundUp(n, m int) int { return (n + m - 1) / m * m }
```
The last `roundUp` is the one that people forget. Without it, the second element of a slice would start at a wrong address.
</details>

### Exercise 3 — a grid in one block (medium)

`NewGrid(rows, cols)` allocates each row on its own, 201 allocations for 200 rows. Two are enough. If somebody appends to a row, the next row must not change.

<details><summary>Solution</summary>

```go
func NewGrid(rows, cols int) [][]float64 {
	block := make([]float64, rows*cols)
	grid := make([][]float64, rows)
	for r := range grid {
		grid[r] = block[r*cols : (r+1)*cols : (r+1)*cols]
	}
	return grid
}
```
One allocation for the numbers, one for the headers. The third index limits the capacity, so an `append` has to move the row ([Arrays, slices and maps](../01-basics/04_arrays_slices_and_maps.md)). All rows now lie next to each other, and a walk through the whole grid is one straight line through memory.
</details>

### Exercise 4 — read a line without garbage (medium)

`ParseLine` is correct and allocates twice per line. Bring it to 0. The bad lines in the test must still give an error.

<details><summary>Solution</summary>

```go
func ParseLine(line string) (Entry, error) {
	method, rest, _ := strings.Cut(line, " ")
	path, rest, _ := strings.Cut(rest, " ")
	status, last, _ := strings.Cut(rest, " ")
	digits, ok := strings.CutSuffix(last, "ms")
	code, err1 := strconv.Atoi(status)
	ms, err2 := strconv.Atoi(digits)
	if !ok || err1 != nil || err2 != nil {
		return Entry{}, fmt.Errorf("bad line %q", line)
	}
	return Entry{method, path, code, ms}, nil
}
```
`strings.Cut` returns parts that share the memory of the line. Only the bad case allocates, for its error message. Mind the other side of sharing: an `Entry` that you keep also keeps its whole line in memory.
</details>

### Exercise 5 — primes in little memory (hard)

`CountPrimes(n)` counts the prime numbers below `n` with one bit for each odd number. For 10 million it may allocate at most 700 KB. `math/bits.OnesCount64` counts the ones in a word.

<details><summary>Solution</summary>

```go
func CountPrimes(n int) int {
	if n <= 2 {
		return 0
	}
	half := n / 2 // the odd numbers below n are 1, 3, 5, …; number i is 2*i+1
	composite := make([]uint64, (half+63)/64)
	for i := 1; (2*i+1)*(2*i+1) < n; i++ {
		if composite[i/64]>>(i%64)&1 == 1 {
			continue
		}
		p := 2*i + 1
		for j := p * p / 2; j < half; j += p {
			composite[j/64] |= 1 << (j % 64)
		}
	}
	count := half // 2 takes the place of 1, which isn't a prime number
	for _, word := range composite {
		count -= bits.OnesCount64(word)
	}
	return count
}
```
A step of `p` in the index is a step of `2p` in the numbers, so all even multiples are skipped. Although each access needs more arithmetic, this version was three times faster than the one with a byte per number, because it touches much less memory.
</details>

## Recap

- Large fields first, small ones last. The size is rounded up to the largest alignment.
- The compiler decides between stack and heap. `-gcflags=-m` tells you how, and `AllocsPerRun` keeps it that way.
- Walk through memory in order. Prefer `[]T` to `[]*T`.
- Benchmark, CPU profile, change one thing, `benchstat`. Then again.
- `flat` is the function itself, `cum` includes what it calls, `-list` shows the line.
- `alloc_space` finds garbage, `inuse_space` finds leaks.
- PGO gives a few percent for free. The algorithm and the allocations give the large factors.

## Go deeper

- [Diagnostics](https://go.dev/doc/diagnostics) — overview of all tools: profiles, traces, debugging, statistics of the runtime.
- [Profiling Go Programs](https://go.dev/blog/pprof) — a slow program gets faster step by step; old, but still the best introduction to reading profiles.
- [Allocating on the Stack](https://go.dev/blog/allocation-optimizations) — what the compiler has learned in 1.25 and 1.26 (2026).
- [Profile-guided optimization](https://go.dev/doc/pgo) — how to collect profiles, and answers to the usual questions.
- [Optimization guide](https://go.dev/doc/gc-guide#Optimization_guide) — the second half of the guide to the garbage collector: how to find and remove allocations.
- [benchstat](https://pkg.go.dev/golang.org/x/perf/cmd/benchstat) — options for comparisons, and advice for reliable measurements.
- LeetCode: [Count Primes](https://leetcode.com/problems/count-primes/) (Medium) — hand in both versions and compare time and memory.

**Next:** [lesson 03 — Advanced concurrency](03_advanced_concurrency.md).
