# 13 · Go — from scratch, for people who know some Python and Rust

> **Status: complete (2026-12-31).** All 38 lessons (26 core language and practice + 12 data structures for DSA), the Python lab, the 3 projects and the interview bank are written and checked. Every example, solution and project is built and tested by `tools/check_go.py`, which also compares the code and output in the text with the files.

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

Go features that are newer than Go 1.21 show their version. The last column tells you where the details are.

| Task | Python | Rust | Go | Learn it in |
|---|---|---|---|---|
| run, test | `python main.py`, `pytest` | `cargo run`, `cargo test` | `go run .`, `go test ./...` | [Why Go and setup](01-basics/01_why_go_and_setup.md) |
| new variable | `n = 5` | `let mut n = 5;` | `n := 5` | [Variables, types and zero values](01-basics/02_variables_types_and_zero_values.md) |
| variable without a value | `n = None` | `let n: i32;`, not readable yet | `var n int`, starts at 0 | [Variables, types and zero values](01-basics/02_variables_types_and_zero_values.md) |
| integer to float | `float(n)` | `n as f64` | `float64(n)` | [Variables, types and zero values](01-basics/02_variables_types_and_zero_values.md) |
| named constants | `class Color(Enum):` | `enum Color { Red, Green }` | `const ( Red Color = iota; Green )` | [Variables, types and zero values](01-basics/02_variables_types_and_zero_values.md) |
| count from 0 to 9 | `for i in range(10):` | `for i in 0..10 { … }` | `for i := range 10 { … }` (Go 1.22) | [Control flow and functions](01-basics/03_control_flow_and_functions.md) |
| index and value | `for i, v in enumerate(a):` | `for (i, v) in a.iter().enumerate() { … }` | `for i, v := range a { … }` | [Control flow and functions](01-basics/03_control_flow_and_functions.md) |
| repeat while true | `while n > 0:` | `while n > 0 { … }` | `for n > 0 { … }` | [Control flow and functions](01-basics/03_control_flow_and_functions.md) |
| growable list | `a = [1, 2]` | `let mut a = vec![1, 2];` | `a := []int{1, 2}` | [Arrays, slices and maps](01-basics/04_arrays_slices_and_maps.md) |
| append | `a.append(3)` | `a.push(3);` | `a = append(a, 3)` | [Arrays, slices and maps](01-basics/04_arrays_slices_and_maps.md) |
| part of a list | `a[1:3]`, a copy | `&a[1..3]`, a borrowed view | `a[1:3]`, a view that shares memory | [Arrays, slices and maps](01-basics/04_arrays_slices_and_maps.md) |
| real copy of a list | `a.copy()` | `a.clone()` | `slices.Clone(a)` | [Arrays, slices and maps](01-basics/04_arrays_slices_and_maps.md) |
| sort | `a.sort()` | `a.sort();` | `slices.Sort(a)` | [Arrays, slices and maps](01-basics/04_arrays_slices_and_maps.md) |
| dictionary | `{"tea": 4}` | `HashMap::from([("tea", 4)])` | `map[string]int{"tea": 4}` | [Arrays, slices and maps](01-basics/04_arrays_slices_and_maps.md) |
| is the key there? | `k in d` | `d.contains_key(&k)` | `_, ok := d[k]` | [Arrays, slices and maps](01-basics/04_arrays_slices_and_maps.md) |
| keys in order | `sorted(d)` | collect `d.keys()`, then sort | `slices.Sorted(maps.Keys(d))` (Go 1.23) | [Arrays, slices and maps](01-basics/04_arrays_slices_and_maps.md) |
| values in a text | `f"{name}: {n}"` | `format!("{name}: {n}")` | `fmt.Sprintf("%s: %d", name, n)` | [Strings, runes and bytes](01-basics/05_strings_runes_and_bytes.md) |
| text to number | `int(s)` | `s.parse::<i32>()` | `n, err := strconv.Atoi(s)` | [Strings, runes and bytes](01-basics/05_strings_runes_and_bytes.md) |
| characters of a text | `for c in s:` | `for c in s.chars() { … }` | `for _, r := range s { … }` | [Strings, runes and bytes](01-basics/05_strings_runes_and_bytes.md) |
| split a text | `s.split(",")` | `s.split(',')` | `strings.Split(s, ",")` | [Strings, runes and bytes](01-basics/05_strings_runes_and_bytes.md) |
| type with fields | `@dataclass` | `struct P { x: i32 }` | `type P struct { X int }` | [Structs, methods and pointers](01-basics/06_structs_methods_and_pointers.md) |
| method that reads | `def area(self):` | `fn area(&self) -> f64` | `func (s Square) Area() float64` | [Structs, methods and pointers](01-basics/06_structs_methods_and_pointers.md) |
| method that changes | `def inc(self):` | `fn inc(&mut self)` | `func (c *Counter) Inc()` | [Structs, methods and pointers](01-basics/06_structs_methods_and_pointers.md) |
| build on another type | `class Dog(Animal):` | a field `animal: Animal` | `type Dog struct { Animal }` | [Structs, methods and pointers](01-basics/06_structs_methods_and_pointers.md) |
| create such a value | `Dog("Rex")` | `Dog { animal: Animal { name } }` | `Dog{Animal: Animal{Name: "Rex"}}`; the short `Dog{Name: "Rex"}` needs Go 1.27 | [Structs, methods and pointers](01-basics/06_structs_methods_and_pointers.md) |
| value or "not set" | `limit: int \| None = None` | `Option<i32>` | `*int`, set with `new(5)` (Go 1.26) | [Structs, methods and pointers](01-basics/06_structs_methods_and_pointers.md) |
| describe behaviour | `class Shape(Protocol):` | `trait Shape { fn area(&self) -> f64; }` | `type Shape interface { Area() float64 }` | [Interfaces](01-basics/07_interfaces.md) |
| which type is inside? | `isinstance(x, str)` | `match` on an `enum` | `s, ok := x.(string)` | [Interfaces](01-basics/07_interfaces.md) |
| report an error | `raise ValueError("bad")` | `return Err("bad".into());` | `return errors.New("bad")` | [Errors, defer and panic](01-basics/08_errors_defer_and_panic.md) |
| pass an error on | happens by itself | `let v = load()?;` | `if err != nil { return fmt.Errorf("load: %w", err) }` | [Errors, defer and panic](01-basics/08_errors_defer_and_panic.md) |
| recognise an error | `except FileNotFoundError:` | `e.kind() == ErrorKind::NotFound` | `errors.Is(err, os.ErrNotExist)` | [Errors, defer and panic](01-basics/08_errors_defer_and_panic.md) |
| close at the end | `with open(p) as f:` | by itself, through `Drop` | `defer f.Close()` | [Errors, defer and panic](01-basics/08_errors_defer_and_panic.md) |
| public or private | `_name` is private by convention | `pub fn name()` is public | `Name` is public, `name` is private | [Packages, modules and tooling](01-basics/09_packages_modules_and_tooling.md) |
| generic function | `def first[T](a: list[T]) -> T:` | `fn first<T>(a: &[T]) -> &T` | `func First[T any](a []T) T` | [Generics](02-intermediate/01_generics.md) |
| values one by one | `yield v` | `impl Iterator<Item = i32>` | `iter.Seq[int]` (Go 1.23) | [Closures and iterators](02-intermediate/02_closures_and_iterators.md) |
| start tasks and wait | `await asyncio.gather(f(), g())` | `thread::spawn(f).join()` | `wg.Go(f)`, then `wg.Wait()` (Go 1.25) | [Goroutines and channels](02-intermediate/03_goroutines_and_channels.md) |
| channel with 10 places | `queue.Queue(10)` | `mpsc::sync_channel(10)` | `make(chan int, 10)` | [Goroutines and channels](02-intermediate/03_goroutines_and_channels.md) |
| time limit | `async with asyncio.timeout(2):` | `rx.recv_timeout(limit)` | `context.WithTimeout(ctx, 2*time.Second)` | [Select, context and concurrency patterns](02-intermediate/04_select_context_and_concurrency_patterns.md) |
| protect shared data | `with lock:` | `*m.lock().unwrap() += 1;` | `mu.Lock()`, then `defer mu.Unlock()` | [Sync and the memory model](02-intermediate/05_sync_and_the_memory_model.md) |
| write a test | `def test_add():` with `assert` | `#[test]` with `assert_eq!` | `func TestAdd(t *testing.T)` with `t.Errorf` | [Testing, benchmarks and fuzzing](02-intermediate/06_testing_benchmarks_and_fuzzing.md) |
| value to JSON | `json.dumps(v)` | `serde_json::to_string(&v)` (crate) | `json.Marshal(v)` | [I/O, files, JSON and time](02-intermediate/07_io_files_json_and_time.md) |
| HTTP with a time limit | `urlopen(url, timeout=5)` | a crate, for example `reqwest` | `http.Client{Timeout: 5 * time.Second}` | [HTTP services](02-intermediate/08_http_services.md) |
| query with a value | `cur.execute(sql, (id,))` | a crate, for example `sqlx` | `db.QueryContext(ctx, sql, id)` | [Databases and SQL](03-advanced/04_databases_and_sql.md) |
| everything for DSA | sheet in lesson 12 | sheet in lesson 12 | sheet in lesson 12 | [Choosing the right structure](05-data-structures/12_choosing_the_right_structure.md) |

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
| 01 | [Generics](02-intermediate/01_generics.md) | Core | markdown | type parameters and constraints; `cmp.Ordered`; generic methods (1.27) and their limits; cost compared with Rust; when not to use them | ready |
| 02 | [Closures and iterators](02-intermediate/02_closures_and_iterators.md) | Core | markdown | captured variables; `iter.Seq`; range over functions; `slices.Collect`; compared with generators and Rust iterators | ready |
| 03 | [Goroutines and channels](02-intermediate/03_goroutines_and_channels.md) | Core | markdown | `go`; `WaitGroup.Go`; buffered and unbuffered channels; closing; deadlocks (sequence diagrams); compared with asyncio, threads and Tokio | ready |
| 04 | [Select, context and concurrency patterns](02-intermediate/04_select_context_and_concurrency_patterns.md) | Core | markdown | timeouts; cancelling with `context`; worker pool; fan-out and fan-in; pipelines; `errgroup`; goroutine leaks | ready |
| 05 | [Sync and the memory model](02-intermediate/05_sync_and_the_memory_model.md) | Core | markdown | `Mutex`, `RWMutex`, `Once`, atomics; happens-before; the race detector; what Rust checks at compile time and Go doesn't | ready |
| 06 | [Testing, benchmarks and fuzzing](02-intermediate/06_testing_benchmarks_and_fuzzing.md) | Core | markdown | table tests and subtests; `httptest`; `testing/synctest`; `b.Loop`; fuzzing; coverage | ready |
| 07 | [I/O, files, JSON and time](02-intermediate/07_io_files_json_and_time.md) | Core | markdown | `io.Reader` and `io.Writer`; buffered I/O; `encoding/json` and v2; struct tags; time and durations | ready |
| 08 | [HTTP services](02-intermediate/08_http_services.md) | Core | markdown | `net/http` with method and path patterns; middleware; client timeouts; graceful shutdown; `slog`; localhost only | ready |
| 09 | [Idiomatic Go and project layout](02-intermediate/09_idiomatic_go_and_project_layout.md) | Core | markdown | accept interfaces, return structs; functional options; naming; folder layout; common traps | ready |

### 03-advanced

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Scheduler and garbage collector](03-advanced/01_scheduler_and_garbage_collector.md) | Core | markdown | goroutines, threads and processors (picture); growing stacks; the collector with `GOGC` and `GOMEMLIMIT`; the Green Tea collector | ready |
| 02 | [Memory layout and performance](03-advanced/02_memory_layout_and_performance.md) | Core | markdown | padding; escape analysis; `pprof`; `benchstat`; profile-guided optimisation; one task measured in Python, Go and Rust | ready |
| 03 | [Advanced concurrency](03-advanced/03_advanced_concurrency.md) | Core | markdown | semaphores; `singleflight`; rate limiting; backpressure; `sync.Map` and `sync.Pool`; the goroutine-leak profile | ready |
| 04 | [Databases and SQL](03-advanced/04_databases_and_sql.md) | Core | markdown | `database/sql`: pool, context, transactions; SQL injection; SQLite in one file | ready |
| 05 | [Services in production](03-advanced/05_services_in_production.md) | Core | markdown | configuration; health checks; logs and metrics; small container images; gRPC explained | ready |
| 06 | [Reflection, code generation and cgo](03-advanced/06_reflection_code_generation_and_cgo.md) | Stretch | markdown | struct tags with `reflect`; `go generate`; `embed`; build tags; `unsafe` and cgo | ready |
| 07 | [Go and Python](03-advanced/07_go_and_python.md) · [lab](03-advanced/07_go_and_python_lab.ipynb) | Core | markdown + lab | three bridges: HTTP, a child process, a shared library called with `ctypes`; measured in a notebook | ready |
| 08 | [Go for data and AI](03-advanced/08_go_for_data_and_ai.md) | Stretch | markdown | where Go is strong (serving, vector databases, tools around models) and where Python stays; dated, with links | ready |

### 04-projects

Each project is a brief with milestones and acceptance tests, plus a finished reference in [`code/projects/`](code/projects/).

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [CLI tool](04-projects/01_cli_tool.md) | Core | markdown | the same search tool as in the Rust track, so that you can compare both versions line by line | ready |
| 02 | [Key value store](04-projects/02_key_value_store.md) | Core | markdown | map plus append-only log; HTTP interface; recovery after a crash | ready |
| 03 | [Model gateway](04-projects/03_model_gateway.md) | Stretch | markdown | a small proxy in front of a fake model server: rate limit, cache, retries, streaming; localhost only | ready |

### 05-data-structures

The Go counterpart of the data-structures sections of the Python and Rust tracks: everything you need to do DSA and LeetCode in Go.

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Complexity and DSA in Go](05-data-structures/01_complexity_and_dsa_in_go.md) | Core | markdown | cost of every built-in operation; LeetCode's Go format; 64-bit `int`; built-in `min` and `max`; local test setup | ready |
| 02 | [Slices and sorting for DSA](05-data-structures/02_slices_and_sorting_for_dsa.md) | Core | markdown | growth and shared memory in DSA code; `slices.SortFunc` and `cmp.Compare`; grids; two pointers and windows | ready |
| 03 | [Binary search and sorted data](05-data-structures/03_binary_search_and_sorted_data.md) | Core | markdown | `slices.BinarySearch` and `sort.Search`; lower and upper bound; what to do without a sorted map; binary search on the answer | ready |
| 04 | [Strings and bytes for DSA](05-data-structures/04_strings_and_bytes_for_dsa.md) | Core | markdown | `[]byte`; `[26]int` as a map key; building strings | ready |
| 05 | [Maps and sets](05-data-structures/05_maps_and_sets.md) | Core | markdown | Swiss tables; struct and array keys; sets; counting; order | ready |
| 06 | [Stacks, queues and deques](05-data-structures/06_stacks_queues_and_deques.md) | Core | markdown | slices as stacks and queues; the memory trap; ring buffer; monotonic stack and deque | ready |
| 07 | [Heaps and priority queues](05-data-structures/07_heaps_and_priority_queues.md) | Core | markdown | `container/heap`; a generic heap of your own; top-k, merge, median, Dijkstra | ready |
| 08 | [Linked lists and LRU cache](05-data-structures/08_linked_lists_and_lru_cache.md) | Core | markdown | `ListNode` patterns with plain pointers; `container/list`; LRU cache | ready |
| 09 | [Trees and tries](05-data-structures/09_trees_and_tries.md) | Core | markdown | traversals; search trees; tries; walking a tree with an iterator | ready |
| 10 | [Graphs and union-find](05-data-structures/10_graphs_and_union_find.md) | Core | markdown | adjacency lists; grids; BFS and DFS; topological order; Dijkstra; union-find | ready |
| 11 | [Advanced structures](05-data-structures/11_advanced_structures.md) | Stretch | markdown | bits; prefix sums; Fenwick and segment tree; DP tables | ready |
| 12 | [Choosing the right structure](05-data-structures/12_choosing_the_right_structure.md) | Core | markdown | decision guide; the complete Python → Rust → Go sheet for DSA; traps | ready |

## Track files

- `code/`: one Go module with `examples` (one per lesson), `exercises` (with tests), `solutions` (same tests) and `projects`; see its [README](code/README.md)
- [`interview.md`](interview.md): 60 interview questions with collapsible answers, mostly code to read and bugs to find, each linked to its lesson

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
