# 13 · Go — from scratch, for people who know some Python and Rust

> **Status: in progress (started 2026-12-30).** Lessons marked `ready` in the [curriculum](#curriculum) are written and checked: every example, solution and project is built and tested by `tools/check_go.py`. The others are planned and have no link yet.

Go from the basics to advanced topics: slices, structs and interfaces, errors as values, generics and iterators, goroutines and channels, HTTP services, performance, databases, and data structures for DSA. The track is built like the [Rust track](../09-rust/README.md), but it assumes that you know the basics of Python and Rust. No lesson explains what a loop or a struct is. Each one shows how Go does it, compares the three languages side by side, and spends its time on what is new.

**Prerequisites:** [Python basics](../01-python/README.md) and [Rust basics](../09-rust/README.md) (sections `01-basics` of both tracks).
**Format:** Markdown lessons and one Go module in [`code/`](code/). Run examples with `go run`, check your exercises with `go test`.

## Map of the track

```mermaid
flowchart LR
    B["01-basics<br/>slices, structs, interfaces, errors"] --> I["02-intermediate<br/>generics, goroutines, testing, HTTP"]
    I --> A["03-advanced<br/>runtime, performance, databases"]
    I --> P["04-projects<br/>CLI tool, key-value store, model gateway"]
    B --> D["05-data-structures<br/>DSA and LeetCode in Go"]
```

Read the basics in order. After that you have a choice: section 05 needs only the basics and lessons 01 and 02 of the intermediate section, so you can start DSA in Go early. The advanced lessons are mostly independent of each other.

## Three languages, three answers

| Question | Python | Rust | Go |
|---|---|---|---|
| Who frees memory? | reference counting and a garbage collector | ownership, decided at compile time | a garbage collector that runs next to your program |
| What does an error look like? | an exception | a `Result` | a second return value of type `error` |
| How do many things run at once? | asyncio, threads, processes | threads, or async with a runtime such as Tokio | goroutines, built into the language |
| What catches data races? | nothing built in; the GIL hides some of them | the compiler | the race detector, when a test triggers the race |
| How does a type fit an interface? | duck typing, `Protocol` | `impl Trait for Type` | it has the methods, and that's all |
| What do you deploy? | an interpreter plus packages | one binary | one binary |
| What is the price? | speed | compile time and learning time | fewer guarantees at compile time than Rust |

## Setup check

The course uses Go 1.27. Install it from [go.dev/dl](https://go.dev/dl/) ([instructions](https://go.dev/doc/install)). Then check:

```bash
go version            # go1.27.x
go env GOPATH         # where downloaded packages and tools go, usually ~/go
```

Run all commands of this track in the folder `13-go/code`, which is one Go module. The three dots save you from typing long folder names: `b01...` finds the folder that starts with `b01`.

```bash
cd 13-go/code
go run ./examples/b01...                      # the example of basics lesson 01
go test ./exercises/b01...                    # YOUR exercises: fail until you solve them
go test ./exercises/b01... -run TestArea      # one exercise
go test ./solutions/...                       # the reference solutions: all pass
```

The letter stands for the section: `b` basics, `i` intermediate, `a` advanced, `p` projects, `d` data structures.

A few examples use packages that aren't in the standard library (`golang.org/x/sync`, `golang.org/x/time`, `modernc.org/sqlite`). Go downloads them on the first build. Exercises and solutions need only the standard library.

Useful extras: the VS Code extension [Go](https://marketplace.visualstudio.com/items?itemName=golang.go) (`golang.go`), and the linter `staticcheck` (`go install honnef.co/go/tools/cmd/staticcheck@latest`, see its [documentation](https://staticcheck.dev/docs/)).

## Python to Rust to Go cheat sheet

This sheet grows with the track.

| Task | Python | Rust | Go | Learn it in |
|---|---|---|---|---|
| growable list | `a = [1, 2]` | `let mut a = vec![1, 2];` | `a := []int{1, 2}` | [Arrays, slices and maps](01-basics/04_arrays_slices_and_maps.md) |
| append | `a.append(3)` | `a.push(3);` | `a = append(a, 3)` | [Arrays, slices and maps](01-basics/04_arrays_slices_and_maps.md) |
| part of a list | `a[1:3]`, a copy | `&a[1..3]`, a borrowed view | `a[1:3]`, a view that shares memory | [Arrays, slices and maps](01-basics/04_arrays_slices_and_maps.md) |
| dictionary | `{"tea": 4}` | `HashMap::from([("tea", 4)])` | `map[string]int{"tea": 4}` | [Arrays, slices and maps](01-basics/04_arrays_slices_and_maps.md) |
| is the key there? | `k in d` | `d.contains_key(&k)` | `_, ok := d[k]` | [Arrays, slices and maps](01-basics/04_arrays_slices_and_maps.md) |

## Curriculum

### 01-basics

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Why Go and setup](01-basics/01_why_go_and_setup.md) | Core | markdown | what Go was made for; fast builds, one binary, garbage collector; where it runs today; `go mod init`, `run`, `build`, `test`, `fmt`, `vet`; how a program is compiled (picture) | ready |
| 02 | [Variables, types and zero values](01-basics/02_variables_types_and_zero_values.md) | Core | markdown | `var` and `:=`; zero values; constants and `iota`; integer sizes and wrap-around; explicit conversions; the shadowing trap | ready |
| 03 | [Control flow and functions](01-basics/03_control_flow_and_functions.md) | Core | markdown | `if` with a start statement; one `for` for everything; `range` over numbers; `switch`; several return values; variadic functions; first look at `defer` | ready |
| 04 | [Arrays, slices and maps](01-basics/04_arrays_slices_and_maps.md) | Core | markdown | the slice header; `append` and shared memory; `copy`, nil and empty; maps, comma ok, random order; packages `slices` and `maps` | ready |
| 05 | [Strings, runes and bytes](01-basics/05_strings_runes_and_bytes.md) | Core | markdown | UTF-8; indexing gives bytes; `strings.Builder`; `strconv`; `fmt` verbs | ready |
| 06 | [Structs, methods and pointers](01-basics/06_structs_methods_and_pointers.md) | Core | markdown | pointers compared with Rust references; value and pointer receivers; embedding instead of inheritance; `new(value)` | ready |
| 07 | [Interfaces](01-basics/07_interfaces.md) | Core | markdown | satisfied without saying so; small interfaces; type switches; the nil-interface trap; compared with traits and `Protocol` | ready |
| 08 | [Errors, defer and panic](01-basics/08_errors_defer_and_panic.md) | Core | markdown | errors as values; wrapping with `%w`; `errors.Is` and `errors.AsType`; order of `defer`; `panic` and `recover`; compared with exceptions and `Result` | ready |
| 09 | [Packages, modules and tooling](01-basics/09_packages_modules_and_tooling.md) | Core | markdown | exported names; `internal`; `go.mod` and `go.sum`; versions; workspaces; `go vet`, `staticcheck`, `go fix`, `go doc` | ready |

### 02-intermediate

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Generics | Core | markdown | type parameters and constraints; `cmp.Ordered`; generic methods (1.27) and their limits; cost compared with Rust; when not to use them | planned |
| 02 | Closures and iterators | Core | markdown | captured variables; `iter.Seq`; range over functions; `slices.Collect`; compared with generators and Rust iterators | planned |
| 03 | Goroutines and channels | Core | markdown | `go`; `WaitGroup.Go`; buffered and unbuffered channels; closing; deadlocks (sequence diagrams); compared with asyncio, threads and Tokio | planned |
| 04 | Select, context and concurrency patterns | Core | markdown | timeouts; cancelling with `context`; worker pool; fan-out and fan-in; pipelines; `errgroup`; goroutine leaks | planned |
| 05 | Sync and the memory model | Core | markdown | `Mutex`, `RWMutex`, `Once`, atomics; happens-before; the race detector; what Rust checks at compile time and Go doesn't | planned |
| 06 | Testing, benchmarks and fuzzing | Core | markdown | table tests and subtests; `httptest`; `testing/synctest`; `b.Loop`; fuzzing; coverage | planned |
| 07 | IO, files, JSON and time | Core | markdown | `io.Reader` and `io.Writer`; buffered I/O; `encoding/json` and v2; struct tags; time and durations | planned |
| 08 | HTTP services | Core | markdown | `net/http` with method and path patterns; middleware; client timeouts; graceful shutdown; `slog`; localhost only | planned |
| 09 | Idiomatic Go and project layout | Core | markdown | accept interfaces, return structs; functional options; naming; folder layout; common traps | planned |

### 03-advanced

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Scheduler and garbage collector | Core | markdown | goroutines, threads and processors (picture); growing stacks; the collector with `GOGC` and `GOMEMLIMIT`; the Green Tea collector | planned |
| 02 | Memory layout and performance | Core | markdown | padding; escape analysis; `pprof`; `benchstat`; profile-guided optimisation; one task measured in Python, Go and Rust | planned |
| 03 | Advanced concurrency | Core | markdown | semaphores; `singleflight`; rate limiting; backpressure; `sync.Map` and `sync.Pool`; the goroutine-leak profile | planned |
| 04 | Databases and SQL | Core | markdown | `database/sql`: pool, context, transactions; SQL injection; SQLite in one file | planned |
| 05 | Services in production | Core | markdown | configuration; health checks; logs and metrics; small container images; gRPC explained | planned |
| 06 | Reflection, code generation and cgo | Stretch | markdown | struct tags with `reflect`; `go generate`; `embed`; build tags; `unsafe` and cgo | planned |
| 07 | Go and Python | Core | markdown + lab | three bridges: HTTP, a child process, a shared library called with `ctypes`; measured in a notebook | planned |
| 08 | Go for data and AI | Stretch | markdown | where Go is strong (serving, vector databases, tools around models) and where Python stays; dated, with links | planned |

### 04-projects

Each project is a brief with milestones and acceptance tests, plus a finished reference in [`code/projects/`](code/projects/).

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | CLI tool | Core | markdown | the same search tool as in the Rust track, so that you can compare both versions line by line | planned |
| 02 | Key value store | Core | markdown | map plus append-only log; HTTP interface; recovery after a crash | planned |
| 03 | Model gateway | Stretch | markdown | a small proxy in front of a fake model server: rate limit, cache, retries, streaming; localhost only | planned |

### 05-data-structures

The Go counterpart of the data-structures sections of the Python and Rust tracks: everything you need to do DSA and LeetCode in Go.

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Complexity and DSA in Go | Core | markdown | cost of every built-in operation; LeetCode's Go format; 64-bit `int`; built-in `min` and `max`; local test setup | planned |
| 02 | Slices and sorting for DSA | Core | markdown | growth and shared memory in DSA code; `slices.SortFunc` and `cmp.Compare`; grids; two pointers and windows | planned |
| 03 | Binary search and sorted data | Core | markdown | `slices.BinarySearch` and `sort.Search`; lower and upper bound; what to do without a sorted map; binary search on the answer | planned |
| 04 | Strings and bytes for DSA | Core | markdown | `[]byte`; `[26]int` as a map key; building strings | planned |
| 05 | Maps and sets | Core | markdown | Swiss tables; struct and array keys; sets; counting; order | planned |
| 06 | Stacks, queues and deques | Core | markdown | slices as stacks and queues; the memory trap; ring buffer; monotonic stack and deque | planned |
| 07 | Heaps and priority queues | Core | markdown | `container/heap`; a generic heap of your own; top-k, merge, median, Dijkstra | planned |
| 08 | Linked lists and LRU cache | Core | markdown | `ListNode` patterns with plain pointers; `container/list`; LRU cache | planned |
| 09 | Trees and tries | Core | markdown | traversals; search trees; tries; walking a tree with an iterator | planned |
| 10 | Graphs and union-find | Core | markdown | adjacency lists; grids; BFS and DFS; topological order; Dijkstra; union-find | planned |
| 11 | Advanced structures | Stretch | markdown | bits; prefix sums; Fenwick and segment tree; DP tables | planned |
| 12 | Choosing the right structure | Core | markdown | decision guide; the complete Python → Rust → Go sheet for DSA; traps | planned |

## Track files

- `code/`: one Go module with `examples` (one per lesson), `exercises` (with tests), `solutions` (same tests) and `projects`; see its [README](code/README.md)
- `interview.md` (planned): about 50 interview questions with answers, each linked to its lesson

## Sources and further study

- [Documentation of Go](https://go.dev/doc/) and the [language specification](https://go.dev/ref/spec)
- [A Tour of Go](https://go.dev/tour/): a quick, interactive start
- [Go by Example](https://gobyexample.com/): short programs for every topic
- [Effective Go](https://go.dev/doc/effective_go): style and idioms (written in 2009 and hardly updated, so it knows neither generics nor modules)
- [Go Style Guide by Google](https://google.github.io/styleguide/go/): the current view on naming, errors and tests
- [100 Go Mistakes](https://100go.co/): summary of the book, a good check of what you know
- [Standard library](https://pkg.go.dev/std)
- [Release history](https://go.dev/doc/devel/release)
- [The Go Playground](https://go.dev/play/): try something without a local setup
