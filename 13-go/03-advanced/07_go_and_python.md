# Go and Python — three bridges, what each one costs, and how to choose

**13 · Go › Advanced · Lesson 07** · ~75 min + lab · Level: Core · Prerequisites: [HTTP services](../02-intermediate/08_http_services.md), [I/O, files, JSON and time](../02-intermediate/07_io_files_json_and_time.md), [Reflection, code generation and cgo](06_reflection_code_generation_and_cgo.md) (sections 6 and 7) · updated: 2026-12-31

> **Lab notebook:** [07_go_and_python_lab.ipynb](07_go_and_python_lab.ipynb) builds the Go code of this lesson, calls it from Python over all three bridges, and measures them. All Python code below comes from there.
> **Run the Go side alone** (from `13-go/code`): `go run ./examples/a07...`
> **Check your exercises:** `go test ./exercises/a07...` · solutions in `code/solutions/a07_go_and_python/`
> **Versions used for all output:** go1.27.5 and Python 3.14, December 2026.

## What you'll learn

- Connect Go and Python over HTTP, through a child process, and with a shared library.
- Write a worker that speaks JSON lines, and avoid its three classic mistakes.
- Export Go functions to C, and call them with `ctypes`.
- Say who frees a string that crosses the border.
- Hand over a NumPy array without a copy.
- Choose a bridge with numbers instead of a feeling.

## Big picture

You have a Python program, and one part of it is too slow, or already exists in Go. Or your service is in Go, and it needs a model that only Python can run. Nobody rewrites everything. You build a bridge.

Think of two offices that work together. They can send **letters** (HTTP): slow, but it works across the world, and nobody cares who sits on the other side. They can share a **desk with a tray** (a child process): notes go in, answers come out. Or both work **at the same desk** (a shared library): no waiting, but if one of them spills the coffee, both papers are wet.

```mermaid
flowchart LR
    P1["Python process"] -- "HTTP: JSON over a socket" --> G1["Go process, maybe on<br/>another machine"]
    P2["Python process"] -- "JSON lines over pipes" --> G2["Go process,<br/>started by Python"]
    subgraph ONE["one process"]
        P3["Python"] -- "ctypes: a function call" --> G3["Go library"]
    end
```

| | HTTP | child process | shared library |
|---|---|---|---|
| where does Go run? | anywhere | same machine | inside the Python process |
| one side crashes | the other gets an error | the other gets an error | both are gone |
| what crosses | JSON, or any format | lines of text | C types and raw memory |
| you need | a port, a deployment | a binary next to your code | a library for each platform |

The [Rust lesson on the same subject](../../09-rust/03-advanced/08_rust_and_python_interop.md) took a fourth way, a real Python module. Section 7 explains why Go projects rarely do that.

## 1. The job

Find the word that is closest to a misspelt one, by counting letters to insert, delete or replace. It's much work with little data, the best case for a bridge.

```go
// Request asks for the word that is closest to Query. The JSON names are the contract with Python.
type Request struct {
	Query   string   `json:"query"`
	Words   []string `json:"words"`
	Workers int      `json:"workers"` // how many goroutines; 0 means 1
}

// Match is the answer.
type Match struct {
	Word     string `json:"word"`
	Distance int    `json:"distance"`
}
```

```text
1 2 2
{Word:coffee Distance:1}
```

"cofee" and "coffee" are one letter apart. The function `Closest(Request) Match` knows nothing about bridges. Keep it that way: all three below are thin layers around the same function.

## 2. Bridge 1: HTTP

You know the server side from [HTTP services](../02-intermediate/08_http_services.md). What's new is that a program starts it, and not a person:

```go
func serve(in io.Reader, out io.Writer) error {
	ln, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		return err
	}
	fmt.Fprintln(out, ln.Addr())
	srv := &http.Server{Handler: handler(), ReadHeaderTimeout: 5 * time.Second}
	go func() {
		io.Copy(io.Discard, in)
		srv.Close()
	}()
```

```python
server = subprocess.Popen([program, "-serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
address = server.stdout.readline().strip()
conn = http.client.HTTPConnection(address, timeout=30)
```

```text
200 {"word":"coffee","distance":1}
```

**What just happened:** three small habits make this reliable.

- **Port 0** means "any free port", so two copies never fight for one. The server prints the address that it got.
- **`readline` waits** until this address is there, and then the port is open. No `sleep(1)`.
- **The server stops when its input ends.** If Python crashes, the system closes the pipe, `io.Copy` returns, and no orphan keeps running.

In production, the Go service usually runs on its own, and Python only knows its address. Then all rules of [lesson 05](05_services_in_production.md) apply: time limits, retries, health checks. For large or many messages, gRPC replaces JSON.

## 3. Bridge 2: a child process

Without a network it's even simpler. The child reads one JSON text per line and answers with one line:

```go
func work(in io.Reader, out io.Writer) error {
	lines := bufio.NewReader(in)
	for {
		line, err := lines.ReadBytes('\n') // no limit, unlike bufio.Scanner
		if len(bytes.TrimSpace(line)) > 0 {
			if err := json.NewEncoder(out).Encode(answer(line)); err != nil {
				return err
			}
		}
		if err == io.EOF { // Python has closed the pipe
			return nil
		}
		if err != nil {
			return err
		}
	}
}
```

```python
child = subprocess.Popen([program, "-work"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)


def closest_child(query, words, workers=1):
    child.stdin.write(json.dumps({"query": query, "words": words, "workers": workers}) + "\n")
    child.stdin.flush()  # without this line both sides wait for ever
    answer = json.loads(child.stdout.readline())
    return answer["word"], answer["distance"]
```

The Go example sends three lines, and the second one is garbage:

```text
{"word":"coffee","distance":1}
{"error":"not a valid request"}
{"word":"milk","distance":2}
```

**What just happened:** a broken line got an answer too, and the work went on. If the worker stopped or stayed silent, Python would wait at `readline` for ever.

Three mistakes happen again and again:

1. **Nobody flushes.** The text sits in a buffer, and both sides wait for each other. In Go, write whole lines directly to `os.Stdout`, or call `Flush` after each answer.
2. **A log line on stdout.** One `fmt.Println("starting")`, and Python tries to read it as JSON. Stdout belongs to the answers, everything else goes to stderr.
3. **`bufio.Scanner` with its default limit of 64 KB.** A long list of words is one line. The loop ends, and only `scanner.Err()` would tell you why.

This pattern is more common than it looks. Editors talk to language servers in a similar way, and the [Model Context Protocol](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/stdio) (MCP), which gives tools to language models, uses JSON lines over stdin and stdout for local tools.

## 4. Bridge 3: a shared library

Go can build a library with the interface of C, and Python can load it. The comment `//export` makes a function visible:

```go
import "C"
// ...
//export GoDistance
func GoDistance(a, b *C.char) C.int {
	return C.int(Distance(C.GoString(a), C.GoString(b))) // GoString copies
}
```

```console
go build -buildmode=c-shared -o libmatch.so ./examples/a07...
```

```python
lib = ctypes.CDLL(library)
lib.GoDistance.argtypes = [ctypes.c_char_p, ctypes.c_char_p]
lib.GoDistance.restype = ctypes.c_int

print(lib.GoDistance(b"cofee", b"coffee"))    # 1
```

**What just happened:** `c-shared` needs a `package main` with a `main` function, but nobody calls it. Python loads the file, and the Go runtime starts inside the Python process, with its scheduler and garbage collector. That's why the library has 11 MB.

`ctypes` sees only names and addresses. **You** tell it the types. Without `argtypes` it accepts anything, and without `restype` it takes every result for a C `int`. An address of 64 bits then loses its upper half, and the program crashes somewhere else.

During the call, `ctypes` releases the GIL. Other Python threads go on, and Go may use as many goroutines as it likes.

## 5. Who frees the string?

Numbers are copied. A string is an address, so somebody has to keep the memory alive, and somebody has to free it. Go's garbage collector can't know whether Python still reads it. So the text goes into memory of C, outside both garbage collectors:

```go
//export GoClosest
func GoClosest(query, words *C.char, workers C.int) *C.char {
	m := Closest(Request{C.GoString(query), strings.Fields(C.GoString(words)), int(workers)})
	text, err := json.Marshal(m)
	if err != nil {
		return nil
	}
	return C.CString(string(text))
}

//export GoFree
func GoFree(p *C.char) { C.free(unsafe.Pointer(p)) }
```

```python
lib.GoClosest.restype = ctypes.c_void_p  # not c_char_p: we need the address for GoFree

address = lib.GoClosest(query.encode(), "\n".join(words).encode(), workers)
try:
    answer = json.loads(ctypes.string_at(address))  # copies the text into Python
finally:
    lib.GoFree(address)  # and only then Go's side may go away
```

```mermaid
sequenceDiagram
    participant P as Python
    participant G as Go
    participant M as memory of C
    P->>G: GoClosest(query, words)
    G->>M: C.CString allocates and copies
    G->>P: the address
    P->>M: string_at copies the text
    P->>G: GoFree(address)
    G->>M: C.free
```

**What just happened:** take the address, copy, give it back. The tempting shortcut is `restype = ctypes.c_char_p`. `ctypes` then converts the result to `bytes` by itself, and the address is lost. It works perfectly and leaks every answer. In the lab, 900 answers of 100 KB leave 87 MB behind.

For the way in, the rule is easy: `ctypes` keeps the `bytes` object alive during the call, and `C.GoString` copies it. Never store the C pointer in Go for later.

## 6. Numbers without a copy

A NumPy array is one block of memory. Go can look at it directly:

```go
//export GoSumSquares
func GoSumSquares(p *C.double, n C.size_t) C.double {
	var sum float64
	for _, v := range unsafe.Slice((*float64)(p), int(n)) {
		sum += v * v
	}
	return C.double(sum)
}
```

```python
lib.GoSumSquares.argtypes = [np.ctypeslib.ndpointer(np.float64, flags="C_CONTIGUOUS"), ctypes.c_size_t]
lib.GoSumSquares.restype = ctypes.c_double
```

**What just happened:** `unsafe.Slice` made a Go slice over Python's memory. No byte was copied, whether the array has ten values or ten million. The price is trust. If `n` is wrong, Go reads foreign memory. If the array holds integers, Go reads nonsense. `ndpointer` checks type and layout on the Python side, and an array of `int64` gives an error instead of a wrong number:

```console
ArgumentError: argument 1: TypeError: array must have data type float64
```

Many strings can travel in the same way: one block with all bytes, and one array with the positions. Exercise 3 builds it. It's how [Apache Arrow](https://arrow.apache.org/docs/format/Columnar.html) stores text columns.

## 7. What a shared library can do to you

**A panic ends Python.** `GoFirstLetter` reads `s[0]` of an empty text:

```console
first letter: t
exit code: -6
panic: runtime error: index out of range [0] with length 0
```

There's no exception, and no `except` helps. The process with all its requests is gone. So each exported function needs a `recover` of its own (exercise 2), and that still doesn't cover goroutines that it starts.

**`fork` and Go don't mix.** `os.fork` copies the process with **one** thread, and the Go runtime needs several. On the author's machine, a child process that called the library after a fork simply hung. Since Python 3.14, `multiprocessing` [no longer uses `fork` by default](https://docs.python.org/3/library/multiprocessing.html#contexts-and-start-methods). Older versions on Linux do, and so do some web servers that load your code before they create workers. Load the library in the worker, not in the parent.

**One file per platform.** The `.so` for Linux on Intel doesn't run on a Mac or on an ARM server. You build and test each of them, with a C compiler for each. A Go program without cgo is cross-compiled in one line.

And why not a real Python module, as with PyO3 in Rust? [gopy](https://github.com/go-python/gopy) generates one from a Go package. But a Go object can't simply live in Python, because two garbage collectors would have to agree about it. So Python gets a handle, a number that stands for the object. Rust has no garbage collector of its own, so it fits into Python much better. If you start from zero and want a fast **library** for Python, take Rust or C. If you have **Go code** that Python should use, take one of the first two bridges, and the third only if the numbers say so.

## 8. What it costs

From the lab, fastest of many calls, author's machine, 31 December 2026:

| Words in one call | pure Python | `ctypes` | child process | HTTP |
|---|---|---|---|---|
| 1 | 6 µs | 7 µs | 8 µs | 53 µs |
| 100 | 311 µs | 15 µs | 23 µs | 72 µs |
| 10,000 | 28.8 ms | 1.0 ms | 1.9 ms | 2.2 ms |

Starting a new process for every call: about 1.5 ms.

**What this shows:** each bridge has a fixed price, and after that you pay for the data and the work. With one word, no bridge helps. With 100 words all of them do. With 10,000 words, Go is ten to thirty times faster than Python, and the choice of the bridge matters far less than the decision to cross at all. HTTP's price of about 0.05 ms holds for one machine. Over a network, add the [round trip](../../10-system-design/01-fundamentals/01_estimation_and_latency_numbers.md).

So the first rule of all bridges: **cross rarely, with much work.** One call with 10,000 words, not 10,000 calls with one word. The second rule: measure Python's own fast tools first. If NumPy or a library in C solves the problem, you need no bridge.

The other direction works in the same way. Go starts a Python script with `os/exec` and sends it lines, or it calls a Python service over HTTP. For models this is the normal case: the model server is Python, and everything around it is Go. That's the subject of [Go for data and AI](08_go_for_data_and_ai.md).

## From Python and Rust

| Task | Python | Rust | Go |
|---|---|---|---|
| start a child and talk to it | `subprocess.Popen` | `std::process::Command` | `os/exec`, `exec.Command` |
| export a function for C | not usual | `#[unsafe(no_mangle)] extern "C"` | `//export` and `-buildmode=c-shared` |
| a real Python module | (is one) | PyO3 and maturin | `gopy`, rarely used |
| what comes along | the interpreter | nothing | runtime and garbage collector |
| an error at the border | exception | PyO3 turns `Result` and panics into exceptions | your own error text; a panic ends the process |
| several cores | processes, or a build without the GIL | threads, after releasing the GIL | goroutines, inside one call |

**The shift from Python.** You're used to libraries that hide their C code well. Here you build the border yourself, and you see what NumPy does for you every day: types, layout, ownership.

**The shift from Rust.** PyO3 checks types at compile time and turns panics into exceptions. Go has nothing comparable, because its runtime wants to be the main program. That's why Go prefers bridges between **processes**. They're easy to write, a crash stays on one side, and each side can be deployed alone.

## Visualize it

```mermaid
flowchart TD
    A["Python needs Go code"] --> B{"other users too,<br/>or another machine?"}
    B -- "yes" --> H["HTTP or gRPC"]
    B -- "no" --> C{"is 10 µs per call<br/>plus JSON fast enough?"}
    C -- "yes" --> K["child process<br/>with JSON lines"]
    C -- "no" --> D{"can you send more<br/>work per call?"}
    D -- "yes" --> K
    D -- "no" --> S["shared library:<br/>recover, free, no fork"]
```

**Reading the diagram:** the shared library is the last exit, not the first. It has the lowest price per call and the highest price per mistake. The child process is the best start for most tools. It can become an HTTP service later, because the function behind it stays the same.

## Common mistakes

- **One call per item in a Python loop.** The border costs more than the work. → Send a list.
- **A new process for every call.** → Keep the child alive.
- **Logs on stdout of a worker.** → stderr.
- **No `flush`.** Both sides wait. → Flush after each message, on both sides.
- **`restype` forgotten, or `c_char_p` for a string that you should free.** → `c_void_p`, `string_at`, free.
- **Freeing memory with the wrong function.** Two libraries may use two allocators. → The library that allocates also exports the function that frees.
- **An exported function without `recover`.** → A guard around each of them.
- **Loading a Go library before `fork`.** → Load it in the worker, or use `spawn` or `forkserver`.
- **Sleeping until the server is up.** → Let it print its address, or ask `/healthz` until it answers.

## Interview corner

**Q1. How would you call Go code from Python?**

<details><summary>Answer</summary>

First as a separate process: an HTTP or gRPC service if others use it too, or a child process with JSON lines for a local tool. Both keep a crash on one side and need no C compiler. If the calls are too small and too many for that, a shared library with `-buildmode=c-shared` and `ctypes` or `cffi`. Then I have to care for types, freeing strings, `recover`, and one build per platform.
</details>

**Q2. A Python service with a Go library grows by some megabytes per hour. What do you look at?**

<details><summary>Answer</summary>

Strings that cross the border. `C.CString` allocates with `malloc`, and no garbage collector knows about it. Neither Go's heap profile nor Python's `tracemalloc` shows it. Typical reasons: `restype = c_char_p`, which loses the address, or an early return before the free. I'd compare the memory of the process with the numbers of both profilers. The difference is memory of C.
</details>

**Q3. Why does a Go library stop a Python process when it panics?**

<details><summary>Answer</summary>

A panic unwinds the stack of its goroutine. At the border to C there's nothing that could catch it, so the runtime prints it and aborts the process. Python never gets control back. Each exported function therefore needs `defer` with `recover`, and returns the problem as a value. Goroutines started inside need the same.
</details>

**Q4. What limits the speed-up when you move a loop from Python to Go?**

<details><summary>Answer</summary>

The part that stays outside: converting the data, copying it, the call itself. If JSON for a list takes 2 ms and the work in Go takes 1 ms, a faster algorithm in Go gains little. So send compact data (a NumPy buffer, Arrow), send much work per call, and compare with vectorized NumPy first.
</details>

**Q5. Does a call through `ctypes` block other Python threads?**

<details><summary>Answer</summary>

No. `CDLL` releases the GIL before the call and takes it again afterwards. (`PyDLL` doesn't.) So several Python threads can be in Go at the same time, which means that the Go code must be safe for concurrent use. Inside one call, Go can also use many goroutines.
</details>

## Exercises

Open `code/exercises/a07_go_and_python/exercises.go`. No exercise needs Python or a C compiler. The lab has three more, on the Python side.

### Exercise 1 — is it worth it? (easy)

`BreakEven(call, perGo, perPy)` returns the smallest number of items for which one call over a bridge is faster than Python, or 0 if it never is.

<details><summary>Solution</summary>

```go
func BreakEven(call, perGo, perPy time.Duration) int {
	if perGo >= perPy {
		return 0
	}
	return int(call/(perPy-perGo)) + 1
}
```
Each item saves `perPy - perGo`. The division tells how many items just pay for the call, and one more makes a profit.
</details>

### Exercise 2 — a guard for the border (easy)

`Guard(f)` calls `f` and always returns a JSON text: the result, the error, or the panic as an error.

<details><summary>Solution</summary>

```go
func Guard(f func() (any, error)) (text string) {
	defer func() {
		if p := recover(); p != nil {
			text = encode(map[string]any{"error": fmt.Sprint("panic: ", p)})
		}
	}()
	v, err := f()
	if err != nil {
		return encode(map[string]any{"error": err.Error()})
	}
	return encode(map[string]any{"result": v})
}
```
The named result `text` is the trick: a deferred function can still change it after the panic. `encode` has a second attempt for values that aren't JSON, such as a channel.
</details>

### Exercise 3 — many strings in one block (medium)

`Pack(words)` returns one block of bytes and the positions of the words in it. `Unpack` is the way back, and it must survive wrong positions, because they come from another language.

<details><summary>Solution</summary>

```go
func Pack(words []string) (data []byte, offsets []int32) {
	offsets = make([]int32, 1, len(words)+1)
	for _, w := range words {
		data = append(data, w...)
		offsets = append(offsets, int32(len(data)))
	}
	return data, offsets
}
```

```go
	for i, start := range offsets[:len(offsets)-1] {
		end := offsets[i+1]
		if end < start || int(end) > len(data) {
			return nil, fmt.Errorf("word %d goes from %d to %d", i, start, end)
		}
		words = append(words, string(data[start:end]))
	}
```
Two pointers cross the border instead of one per word, and no separator can appear inside a word. Before the loop, the solution checks that the positions start at 0 and end at `len(data)`.
</details>

### Exercise 4 — the worker that hangs (medium)

`Work` is the worker of section 3 with IDs, and it has three bugs. The test stops waiting after 3 seconds, and then tells you which answer never came.

<details><summary>Solution</summary>

```go
	lines := bufio.NewReader(in)
	for {
		line, readErr := lines.ReadString('\n')
		if strings.TrimSpace(line) != "" {
			// Encode writes the whole line at once, so there is nothing to flush.
			if err := json.NewEncoder(out).Encode(answer([]byte(line), handle)); err != nil {
				return err
			}
		}
```
The bugs: the answers stayed in the `bufio.Writer` until the end, `bufio.Scanner` gave up at 64 KB without a word, and one broken line ended everything. `answer` turns a broken line into an `Answer` with an error.
</details>

### Exercise 5 — one connection, many callers (hard)

`Client` is the other side of `Work`. Many goroutines call `Call` at the same time over **one** connection, and the answers come back in any order. Whoever waits must get the answer with the right ID, or an error if the worker dies.

<details><summary>Solution</summary>

```go
func (c *Client) read(in io.Reader) {
	answers := json.NewDecoder(in)
	for {
		var a Answer
		err := answers.Decode(&a)
		c.mu.Lock()
		if err != nil {
			c.broken = fmt.Errorf("the worker is gone: %w", err)
			for _, ch := range c.waiting {
				close(ch)
			}
			clear(c.waiting)
			c.mu.Unlock()
			return
		}
		if ch, ok := c.waiting[a.ID]; ok {
			ch <- a // has a buffer of 1, so this never blocks
			delete(c.waiting, a.ID)
		}
		c.mu.Unlock()
	}
}
```
One goroutine reads, and a map says which channel waits for which ID. `Call` puts its channel into the map **before** it writes, because the answer may be very fast. Writing has a lock of its own. If `Call` held `mu` while the pipe is full, `read` couldn't take answers out, and the worker would never get to the next request: a deadlock. Many JSON-RPC clients are built like this.
</details>

## Recap

- Three bridges: HTTP, a child process with JSON lines, a shared library.
- Keep the real function free of bridge code. Each bridge is a thin layer.
- A server that is started by a program: port 0, print the address, stop at the end of stdin.
- A worker: one line per message, flush, logs to stderr, an answer for every request.
- A shared library: declare the types, copy and free strings, recover from panics, never fork afterwards.
- NumPy memory can be used without a copy, if type and layout are checked.
- Cross rarely, with much work. Then the bridge hardly matters, and the simplest one wins.

## Go deeper

- [Command cgo: C references to Go](https://pkg.go.dev/cmd/cgo#hdr-C_references_to_Go) — the exact rules for `//export` and for pointers.
- [ctypes](https://docs.python.org/3/library/ctypes.html) — the Python side of bridge 3.
- [Package os/exec](https://pkg.go.dev/os/exec) — pipes, `CommandContext`, and how a child is stopped.
- [JSON Lines](https://jsonlines.org/) — the format of bridge 2 on one page.
- [JSON-RPC 2.0 Specification](https://www.jsonrpc.org/specification) — requests, answers and errors with IDs, as in exercise 5.
- [MCP: stdio transport](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/stdio) — the same pattern in the world of language models.
- [Rust and Python interop](../../09-rust/03-advanced/08_rust_and_python_interop.md) — PyO3, for comparison.

**Next:** [lesson 08 — Go for data and AI](08_go_for_data_and_ai.md).
