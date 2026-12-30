# I/O, files, JSON and time — two small interfaces, and three things to know about clocks

**13 · Go › Intermediate · Lesson 07** · ~85 min · Level: Core · Prerequisites: [Interfaces](../01-basics/07_interfaces.md), [Errors, defer and panic](../01-basics/08_errors_defer_and_panic.md), [Python files and I/O](../../01-python/01-basics/12_files_and_io.ipynb), [Python dates and times](../../01-python/02-intermediate/10_dates_times_and_stdlib_tour.ipynb) · updated: 2026-12-30

> **Run the example** (from `13-go/code`): `go run ./examples/i07...`
> **Check your exercises:** `go test ./exercises/i07...`, one exercise only: `go test ./exercises/i07... -run TestCountLines` · solutions in `code/solutions/i07_io_files_json_and_time/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Read from any source with `io.Reader`, and connect readers and writers into a pipeline.
- Read text line by line, and notice when a line is too long.
- Read, write and append to files, and keep a file name from a user inside one folder.
- Turn structs into JSON and back, with the right tags.
- Say what `encoding/json/v2` does differently, and choose between the two packages.
- Work with durations, layouts and time zones without the usual accidents.

## Big picture

A file, a network connection, a text in memory, a compressor: in Go they all look the same. Whatever gives you bytes is an `io.Reader`. Whatever takes bytes is an `io.Writer`. Each is an interface with one method.

Think of garden hoses. All of them have the same connector, so you can join a tap, a filter and a sprinkler. And nobody has to collect the water in a tank first. That's the second advantage: data flows through in small portions, and a program that copies 50 GB gets by with a buffer of 32 KB.

| Where you meet it | What it is |
|---|---|
| `os.Open(name)` | a file, `Reader` and `Closer` |
| `strings.NewReader(text)`, `bytes.Buffer` | text or bytes in memory |
| `request.Body`, `response.Body` | the content of an HTTP message ([HTTP services](08_http_services.md)) |
| `gzip.NewReader(r)`, `bufio.NewReader(r)` | a reader around another reader |
| `os.Stdin`, `os.Stdout` | the terminal |

JSON and time are here because nearly every program that reads data meets both.

## 1. Reading by hand

```go sketch
type Reader interface {
	Read(p []byte) (n int, err error)
}
```

You bring the buffer. `Read` fills it, at most up to its length, and says how many bytes it got:

```go
r := strings.NewReader("tea and milk")
buf := make([]byte, 5)
for {
	n, err := r.Read(buf)
	fmt.Printf("%d %q %v\n", n, buf[:n], err)
	if err == io.EOF {
		return nil
	}
	if err != nil {
		return err
	}
}
```

```text
5 "tea a" <nil>
5 "nd mi" <nil>
2 "lk" <nil>
0 "" EOF
```

**What just happened:** three reads delivered the text in pieces, and the fourth said `io.EOF`, "end of file". That's the normal end and not a failure. Three rules for everyone who calls `Read`:

1. Use only `buf[:n]`. The rest of the buffer holds old bytes. After the third read it's `"lk mi"`.
2. Look at the `n` bytes **before** you look at the error. A reader may return the last bytes together with `io.EOF`.
3. A read may return fewer bytes than you asked for. A network does this all the time.

You'll seldom write this loop. `io.ReadAll` reads everything into memory, `io.Copy` moves everything to a writer, `io.ReadFull` fills the buffer completely.

## 2. Pipelines

`io.Copy(dst, src)` connects a reader with a writer. Here one source feeds two targets at once:

```go
source := strings.NewReader(strings.Repeat("buy milk\n", 100_000))

var packed bytes.Buffer
zip := gzip.NewWriter(&packed)
hash := sha256.New()
n, err := io.Copy(io.MultiWriter(zip, hash), source) // one source, two targets
if err != nil {
	return err
}
if err := zip.Close(); err != nil { // writes the rest
	return err
}
```

```go
unzip, err := gzip.NewReader(&packed)
if err != nil {
	return err
}
start, err := io.ReadAll(io.LimitReader(unzip, 17)) // never more than 17 bytes
```

```text
900000 bytes in, less than 5000 out: true
hash af266dad...
"buy milk\nbuy milk" <nil>
```

```mermaid
flowchart LR
    S["source<br/>io.Reader"] --> C["io.Copy<br/>32 KB at a time"]
    C --> M["io.MultiWriter"]
    M --> Z["gzip.Writer"]
    M --> H["sha256 hash"]
    Z --> B["bytes.Buffer<br/>or a file"]
```

**What just happened:** every arrow is a call of `Write`. `gzip.Writer` is a writer that needs another writer behind it. `io.Copy` knows neither gzip nor SHA-256. If you replace the buffer by a file, nothing else changes.

`zip.Close()` is needed here. The compressor holds data back until it's told that nothing more is coming. If you forget it, the result is cut off.

| Building block | What it does |
|---|---|
| `io.MultiWriter(a, b)` | writes everything to both |
| `io.TeeReader(r, w)` | copies to `w` whatever you read from `r` |
| `io.LimitReader(r, n)` | ends after `n` bytes, which protects you from huge input |
| `io.MultiReader(a, b)` | first `a`, then `b` |
| `io.Discard` | a writer that throws everything away |

## 3. Line by line

```go
sc := bufio.NewScanner(strings.NewReader("tea 4\nmilk 2\r\nbread 3"))
for sc.Scan() {
	fmt.Printf("%q ", sc.Text())
}
fmt.Println(sc.Err())
```

```text
"tea 4" "milk 2" "bread 3" <nil>
```

**What just happened:** `bufio.Scanner` cut the stream into lines and removed the line breaks, `\r\n` too. The last line didn't need one. `Scan` returns false at the end **and** after an error, so ask `sc.Err()` after the loop.

Here is why that matters. The function `countLines` gets a text of three lines, and the middle one has 70,000 characters. First it uses the default limit, then a limit of 1 MB:

```go
sc := bufio.NewScanner(strings.NewReader(text))
if limit > 0 {
	sc.Buffer(nil, limit)
}
n := 0
for sc.Scan() {
	n++
}
return n, sc.Err()
```

```text
1 bufio.Scanner: token too long
3 <nil>
```

**What just happened:** a scanner accepts lines up to 64 KB. At the long line it stopped, and without `sc.Err()` the program would report one line and go on as if all were well. JSON in one line easily gets longer than that. `sc.Buffer(nil, 1<<20)` raises the limit. For lines without any limit, use `bufio.Reader` with `ReadString('\n')`.

## 4. Writers with a buffer

Each write to a file is a call to the operating system. For many small writes, put a `bufio.Writer` in between. It collects 4 KB before it passes anything on:

```go
var target bytes.Buffer
w := bufio.NewWriter(&target)
fmt.Fprintf(w, "%d apples", 12)
fmt.Println("before Flush:", target.Len())
if err := w.Flush(); err != nil {
	return err
}
fmt.Println("after Flush: ", target.Len())
```

```text
before Flush: 0
after Flush:  9
```

**What just happened:** until `Flush`, the target had nothing. A missing `Flush` loses the end of the file, and no message tells you. Python does this when the file is closed. In Go the file knows nothing about your buffer, so the order is: `Flush`, then `Close`, and check both errors.

## 5. Files

For small files, one call does it: `os.ReadFile` and `os.WriteFile`. The second creates or replaces the file. `0o644` are the permissions for a new file: the owner may write, everybody may read.

```go
path := filepath.Join(dir, "shop", "list.txt")
err = os.WriteFile(path, []byte("tea\n"), 0o644)
fmt.Println("folder is missing:", errors.Is(err, fs.ErrNotExist))

if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
	return err
}
```

To append, open the file with flags:

```go
f, err := os.OpenFile(path, os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0o644)
if err != nil {
	return err
}
defer func() { err = errors.Join(err, f.Close()) }()
_, err = fmt.Fprintln(f, line)
return err
```

```text
folder is missing: true
"tea\nmilk\n"
. true
shop true
shop/list.txt false
```

**What just happened:** Go doesn't create missing folders, you do it with `MkdirAll`. The last three lines come from `filepath.WalkDir`, which visits everything below a folder. The `defer` with `errors.Join` is the pattern for closing written files from [the lesson on errors](../01-basics/08_errors_defer_and_panic.md).

For large files, use `os.Open` with a scanner or `io.Copy`. `filepath.Join` uses the separator of the system and cleans the path. `os.MkdirTemp("", "i07-")` creates a temporary folder, and here you delete it yourself.

## 6. File names from outside

A web page lets users download files from the folder `uploads`. A user asks for `../secret.txt`:

```go
name := "../secret.txt" // comes from a user
data, err := os.ReadFile(filepath.Join(uploads, name))
fmt.Printf("filepath.Join: %q %v\n", data, err)

safe, err := os.OpenRoot(uploads)
if err != nil {
	return err
}
defer safe.Close()
data, err = safe.ReadFile(name)
fmt.Printf("os.Root: %q %v\n", data, err)
```

```text
filepath.Join: "the password" <nil>
os.Root: "" openat ../secret.txt: path escapes from parent
```

**What just happened:** `filepath.Join` resolved the `..` and left the folder. This attack is called path traversal. `os.Root` (since Go 1.24) is a folder with a fence: all its methods refuse to leave it, also through a symbolic link that points outside. Open a root once and use it for every name that you didn't choose yourself. `ReadFile` and `WriteFile` on a root came with Go 1.25.

## 7. From Go to JSON

Struct tags are texts behind a field. The package `encoding/json` reads the part after `json:`.

```go
type Order struct {
	ID       int       `json:"id"`
	Customer string    `json:"customer"`
	Note     string    `json:"note,omitempty"` // left out if empty
	Items    []string  `json:"items"`
	Paid     time.Time `json:"paid,omitzero"` // left out if IsZero, since Go 1.24
	Password string    `json:"-"`             // never
	draft    bool      // small letter: invisible for JSON
}
```

```go
o := Order{ID: 7, Customer: "Ada", Items: []string{"tea", "milk"}, Password: "x", draft: true}
data, err := json.Marshal(o)
```

```text
{"id":7,"customer":"Ada","items":["tea","milk"]}
```

**What just happened:** `note` was empty and `paid` was the zero time, so both are missing. `Password` never appears, and `draft` neither. The package sees only exported fields. If you write a tag on a small field, `go vet` tells you: `struct field name has json tag but is not exported`.

The two `omit` options differ:

| Field value | `omitempty` | `omitzero` |
|---|---|---|
| `0`, `""`, `false`, nil pointer | left out | left out |
| empty slice or map that isn't nil | left out | stays, as `[]` or `{}` |
| `time.Time{}` or another struct with only zero values | **stays**, as `"0001-01-01T00:00:00Z"` | left out |

So use `omitzero` for times and structs. If the difference between "0" and "not given" matters, make the field a pointer: `*int`. `json.MarshalIndent` formats the text for people. Types can choose their own form with a method `MarshalJSON` or `MarshalText`, and `time.Time` does.

## 8. From JSON to Go

```go
var o Order
err := json.Unmarshal([]byte(`{"id": 8, "customer": "Bob", "colour": "red"}`), &o)
fmt.Println(o.ID, o.Customer, o.Items == nil, err)

err = json.Unmarshal([]byte(`{"id": "eight"}`), &o)
fmt.Println("wrong type:", err)

dec := json.NewDecoder(strings.NewReader(`{"id": 8, "colour": "red"}`))
dec.DisallowUnknownFields()
fmt.Println("strict:", dec.Decode(&o))
```

```text
8 Bob true <nil>
wrong type: json: cannot unmarshal string into Go struct field Order.id of type int
strict: json: unknown field "colour"
```

**What just happened:** the unknown `colour` was ignored, and the missing `items` kept its zero value. Neither is an error. So a typing mistake in a configuration file goes unnoticed, unless you ask for strictness. Missing fields never raise an error. Check them yourself after decoding, or set the defaults **before** you decode, because fields that aren't in the text keep their value.

If you don't know the shape, decode into `map[string]any`:

```go
var v map[string]any // a shape that you don't know
if err := json.Unmarshal([]byte(`{"id": 9007199254740993, "tags": ["a", null]}`), &v); err != nil {
	return err
}
fmt.Printf("%T %.0f %v\n", v["id"], v["id"], v["tags"])
```

```text
float64 9007199254740992 [a <nil>]
```

**What just happened:** every number became a `float64`, and the last digit of the ID changed from 3 to 2. A struct with an `int64` field has no such problem. So write a struct whenever you can.

A `Decoder` can also read a stream of values, one after another, such as a log with one JSON object per line. Call `Decode` until it returns `io.EOF`. The example does this in its section 9.

## 9. The new package: `encoding/json/v2`

Go 1.27 (August 2026) brought a second JSON package into the standard library. It had been an experiment since Go 1.25, switched on with `GOEXPERIMENT=jsonv2`. In 1.27 you simply import it:

```go
"encoding/json"
jsonv2 "encoding/json/v2"
```

The [release notes](https://go.dev/doc/go1.27#jsonv2) say three things about its status. `encoding/json` (now called v1) stays supported, and nobody has to migrate. It runs on the new code inside, with its old behaviour. And decoding got significantly faster. The documentation recommends v2 for new code.

The function names are the same, but the defaults are stricter:

```text
v1: {"title":"\u003cTea \u0026 Milk\u003e","tags":null}
v2: {"title":"<Tea & Milk>","tags":[]}
{"TITLE": "tea"}
  v1: "tea" <nil>
  v2: "" <nil>
{"title": "a", "title": "b"}
  v1: "b" <nil>
  v2: "a" jsontext: duplicate object member name "title"
```

| | v1 | v2 |
|---|---|---|
| nil slice, nil map | `null` | `[]`, `{}` |
| names of fields | upper and lower case don't matter | must match exactly |
| the same name twice | the last one wins | error |
| `<`, `>`, `&` | escaped for HTML | written as they are |
| `omitempty` | leaves out 0 and false too | leaves out only `null`, `""`, `[]`, `{}` |
| keys of a map | sorted | in any order, unless you pass `jsonv2.Deterministic(true)` |
| `time.Duration` | a number of nanoseconds | error, you have to choose a form |
| invalid UTF-8 | replaced silently | error |

Why does "the same name twice" matter? If two services read one message and each believes a different value, one may check a user while the other acts on another one. That has been exploited: the [Go blog](https://go.dev/blog/jsonv2-exp) names CVE-2017-12635.

v2 also has `MarshalWrite` and `UnmarshalRead`, which work directly on a writer or reader. `UnmarshalRead` reads to the end and reports leftovers as an error. The v1 `Decoder` doesn't:

```text
{"title": "tea"} and more
  v1 decoder: <nil>
  v2: jsontext: invalid character 'a' after top-level value after offset 17
```

Options are arguments, for example `jsonv2.RejectUnknownMembers(true)`. If you move an existing service from v1 to v2, its output changes in the ways above. Test it first: a client that expects `null` may stumble over `[]`.

## 10. Durations

`time.Duration` is an `int64` with nanoseconds. The constants make it readable:

```go
d := 90 * time.Second
fmt.Println(d, d.Minutes(), d+500*time.Millisecond)

seconds := 5 // a number from a configuration file
fmt.Println(time.Duration(seconds)*time.Second, time.Duration(seconds))

d, err := time.ParseDuration("1h15m")
fmt.Println(int(d.Minutes()), d.Round(time.Hour), err)
```

```text
1m30s 1.5 1m30.5s
5s 5ns
75 1h0m0s <nil>
```

**What just happened:** `90 * time.Second` works because 90 is a constant without a type. A variable needs a conversion, and the compiler insists:

```console
invalid operation: seconds * time.Second (mismatched types int and time.Duration)
```

The danger is `time.Duration(seconds)` alone: it compiles and means 5 nanoseconds. `time.Sleep(10)` has the same problem.

## 11. Text and time

Go has no `%Y-%m-%d`. You write down how a certain moment would look, and Go copies the form. That moment is Monday, 2 January 2006, 15:04:05, in a zone 7 hours behind UTC. The numbers count up: month 1, day 2, hour 3 (or 15), minute 4, second 5, year 6, zone 7.

```go
t := time.Date(2026, time.December, 30, 17, 5, 0, 0, time.UTC)
fmt.Println(t.Format("2006-01-02 15:04"))
fmt.Println(t.Format("Mon, 2 Jan 2006, 3:04 PM"))
fmt.Println(t.Format(time.RFC3339))
fmt.Println(t.Format("YYYY-MM-DD")) // a layout from another language
```

```text
2026-12-30 17:05
Wed, 30 Dec 2026, 5:05 PM
2026-12-30T17:05:00Z
YYYY-MM-DD
```

**What just happened:** Go replaces the parts that it knows and copies the others. `YYYY` means nothing, so it stays. Month and day are easy to swap. For the most frequent accident, `go vet` has a check: `2006-02-01 should be 2006-01-02`. Constants save you from remembering: `time.RFC3339`, `time.DateOnly`, `time.DateTime`.

`time.Parse` uses the same layouts and checks the calendar:

```text
2027-02-28 00:00:00 +0000 UTC <nil>
parsing time "2027-02-30": day out of range
```

Without a zone in the text, `Parse` assumes UTC. If the text means local time, use `time.ParseInLocation`.

## 12. Zones and calendars

A `time.Time` is a moment plus the zone in which it's shown. This meeting is on 27 March 2027 at 9:00 in Berlin, one day before the clocks change:

```go
meeting := time.Date(2027, 3, 27, 9, 0, 0, 0, berlin)
there := meeting.In(kolkata)
fmt.Println(meeting)
fmt.Println(there)
fmt.Println(meeting == there, meeting.Equal(there), there.Sub(meeting))

fmt.Println("24 hours later:", meeting.Add(24*time.Hour).Format("Mon 15:04 MST"))
fmt.Println("the next day:  ", meeting.AddDate(0, 0, 1).Format("Mon 15:04 MST"))
fmt.Println(time.Date(2027, 1, 31, 0, 0, 0, 0, time.UTC).AddDate(0, 1, 0).Format(time.DateOnly))
```

```text
2027-03-27 09:00:00 +0100 CET
2027-03-27 13:30:00 +0530 IST
false true 0s
24 hours later: Sun 10:00 CEST
the next day:   Sun 09:00 CEST
2027-03-03
```

**What just happened:**

- Both values are the same moment, but `==` compares the zone too. Use `Equal`, `Before`, `After` and `Compare`.
- `Add` counts real hours, `AddDate` counts on the calendar. That Sunday has only 23 hours, so the results differ. For "every day at nine", use `AddDate` or `time.Date`.
- 31 January plus one month would be 31 February. Go turns that into 3 March.

`time.LoadLocation` needs the zone database. Small container images don't have it. The import `_ "time/tzdata"` puts it into your program, about 450 KB more.

**The second clock.** `time.Now()` also stores a reading of the **monotonic clock**, which only runs forward and ignores corrections of the system time. `time.Since(start)` and `t2.Sub(t1)` use it, so measuring is safe even if somebody changes the clock meanwhile. You see it as `m=+0.000325863` when you print such a value. It's lost when you store or send the time.

Rule of thumb: store and send UTC in RFC 3339 form, and convert to a local zone only for people. For future appointments, store the name of the zone as well, because governments change the rules.

## From Python and Rust

| Task | Python | Rust | Go |
|---|---|---|---|
| read a whole file | `Path(p).read_text()` | `fs::read_to_string(p)?` | `os.ReadFile(p)` |
| line by line | `for line in f:` | `BufReader::new(f).lines()` | `bufio.NewScanner(f)` |
| copy a stream | `shutil.copyfileobj(a, b)` | `io::copy(&mut a, &mut b)?` | `io.Copy(b, a)` |
| join paths | `Path(a) / b` | `Path::new(a).join(b)` | `filepath.Join(a, b)` |
| something in memory | `io.StringIO` | `Cursor` | `strings.NewReader`, `bytes.Buffer` |
| object to JSON | `json.dumps(d)` | `serde_json::to_string(&v)?` | `json.Marshal(v)` |
| JSON to object | `json.loads(s)`, a dict | `serde_json::from_str::<T>(s)?` | `json.Unmarshal(data, &v)` |
| rename a field | – | `#[serde(rename = "id")]` | `` `json:"id"` `` |
| missing field | `KeyError` when you use it | error, unless `Option` or `default` | zero value, no error |
| refuse unknown fields | pydantic: `extra="forbid"` | `#[serde(deny_unknown_fields)]` | `RejectUnknownMembers(true)` |
| format a date | `t.strftime("%Y-%m-%d")` | crates `chrono`, `jiff` | `t.Format("2006-01-02")` |
| a time span | `timedelta(seconds=90)` | `Duration::from_secs(90)` | `90 * time.Second` |

**The shift from Python.** A file gives you bytes, always. There's no text mode and no encoding parameter, and `string(data)` assumes UTF-8. JSON goes into a struct that you declare first, not into a dict. You write more at the start, but later the compiler knows every field. And `datetime` without a zone doesn't exist: each `time.Time` has one.

**The shift from Rust.** `io.Reader` and `io.Writer` are `Read` and `Write`, but the end is an error value (`io.EOF`) and not `Ok(0)`. `serde` creates code at compile time and refuses a missing field. Go looks at the struct at run time with reflection and leaves the zero value. A wrong tag is therefore found by `go vet` or a test, not by the compiler. Files aren't closed by `Drop`, so write the `defer`.

## Visualize it

Which way to read?

```mermaid
flowchart TD
    A["I have a file or another reader"] --> B{"JSON?"}
    B -- "yes, one value" --> C["json/v2: UnmarshalRead"]
    B -- "yes, one value per line" --> D["json.Decoder in a loop"]
    B -- "no" --> E{"Must I look at the content?"}
    E -- "no, only pass it on" --> F["io.Copy"]
    E -- "yes" --> G{"Small, and size is known?"}
    G -- "yes" --> H["os.ReadFile or io.ReadAll"]
    G -- "no, lines of text" --> I["bufio.Scanner,<br/>then check Err"]
```

**Reading the diagram:** only the box with `ReadFile` and `ReadAll`, and the one with `UnmarshalRead`, hold everything in memory at once. If the data comes from outside, put an `io.LimitReader` in front of them. For HTTP there's a special version, `http.MaxBytesReader`, which the next lesson shows.

## Common mistakes

- **No `sc.Err()` after a scanner loop.** Half of the file is missing, and nobody knows. → Always check it.
- **Keeping `sc.Bytes()`.** The next `Scan` overwrites that memory. → `sc.Text()` or `bytes.Clone`.
- **Forgetting `Flush` or the `Close` of a compressor.** The end is missing. → Flush, close, and check both errors.
- **`io.ReadAll` on input from strangers.** They can fill your memory. → Set a limit.
- **Small letters in a struct for JSON.** The fields stay empty, and there's no error. → Capital letter plus tag.
- **`omitempty` on a `time.Time`.** It has no effect. → `omitzero`.
- **`==` between two times.** Zone and monotonic clock are part of the comparison. → `Equal`.
- **`Add(24 * time.Hour)` for "tomorrow".** Wrong twice a year. → `AddDate(0, 0, 1)`.
- **`time.Duration(n)` for n seconds.** Those are nanoseconds. → `time.Duration(n) * time.Second`.

## Interview corner

**Q1. Why are `io.Reader` and `io.Writer` so important in Go?**

<details><summary>Answer</summary>

They have one method each, so nearly everything that moves bytes satisfies them: files, sockets, buffers, compressors, hashes, HTTP bodies. Functions that accept them work with all of these, can be combined into pipelines and are easy to test with a string. And because data flows in pieces, memory use doesn't depend on the size of the input.
</details>

**Q2. What does a caller of `Read` have to consider?**

<details><summary>Answer</summary>

`Read` may return fewer bytes than the buffer holds. It may return `n > 0` together with an error, also with `io.EOF`, so process the bytes first. Only `buf[:n]` is valid. `io.EOF` means a normal end. Helpers such as `io.ReadFull`, `io.ReadAll` and `io.Copy` follow these rules for you.
</details>

**Q3. What is the difference between `omitempty` and `omitzero`?**

<details><summary>Answer</summary>

In v1, `omitempty` leaves out false, 0, nil pointers and empty strings, slices and maps, but never a struct. `omitzero` (Go 1.24) leaves out the zero value of any type, including structs, and it asks a method `IsZero() bool` if there is one. An empty slice that isn't nil stays with `omitzero`. In v2, `omitempty` looks at the resulting JSON instead: `null`, `""`, `[]` and `{}`.
</details>

**Q4. How do you tell a missing JSON field from a zero?**

<details><summary>Answer</summary>

With a pointer field: `Age *int`. If the field is missing, it stays nil. If the text says 0, it points to 0. An explicit `null` also gives nil. Alternatively, put a default into the struct before decoding, if you only need the default and not the difference.
</details>

**Q5. What changed with `encoding/json/v2`?**

<details><summary>Answer</summary>

It's part of the standard library since Go 1.27. Defaults are stricter: exact names, no duplicate names, no invalid UTF-8. Nil slices become `[]`. Options are passed as arguments, and there are streaming functions for readers and writers. v1 stays, runs on the new implementation and keeps its behaviour.
</details>

**Q6. What is the monotonic clock in `time.Time` for?**

<details><summary>Answer</summary>

The wall clock can jump, for example when it's synchronised or set by hand. For measuring, `time.Now` also records a clock that only runs forward, and `Sub` and `Since` use it if both values have it. It's meaningless outside the process, so it disappears when a time is formatted, encoded or changed with `Round(0)`.
</details>

**Q7. A user passes a file name to your service. What can go wrong?**

<details><summary>Answer</summary>

Path traversal: `../../etc/passwd` or an absolute path leaves the intended folder, and a symbolic link can do the same. Checking for `..` in the string isn't enough. `os.Root` (Go 1.24) limits every operation to one folder, including links. Still limit size and number of files, and never use the name from the user as the only key.
</details>

## Exercises

Open `code/exercises/i07_io_files_json_and_time/exercises.go`. All tests fail at the start.

### Exercise 1 — tags (easy)

Give `Product` the tags for the JSON form in its comment. An empty note and a zero date are left out, and the cost never appears. (`TestProduct`)

<details><summary>Solution</summary>

```go
type Product struct {
	Name       string    `json:"name"`
	PriceCents int       `json:"price_cents"`
	Tags       []string  `json:"tags"`
	Note       string    `json:"note,omitempty"`
	Added      time.Time `json:"added,omitzero"`
	Cost       int       `json:"-"`
}
```
The price has no `omit` option on purpose. A price of 0 is information, and a client that finds no `price_cents` doesn't know what to do.
</details>

### Exercise 2 — count lines of any length (medium)

`CountLines` works for small texts. It fails for a line of 300,000 characters and hides errors of the reader. Repair both. (`TestCountLines`)

<details><summary>Solution</summary>

```go
func CountLines(r io.Reader) (int, error) {
	buf := make([]byte, 32*1024)
	lines, last := 0, byte('\n')
	for {
		n, err := r.Read(buf)
		if n > 0 { // look at the bytes before the error
			lines += bytes.Count(buf[:n], []byte{'\n'})
			last = buf[n-1]
		}
		if err == io.EOF {
			if last != '\n' {
				lines++
			}
			return lines, nil
		}
		if err != nil {
			return lines, err
		}
	}
}
```
A larger scanner buffer would only move the limit. Counting line breaks needs no lines in memory at all. The variable `last` starts as `'\n'`, so an empty input has zero lines. The test also uses `iotest.DataErrReader`, which returns the last bytes together with `io.EOF`.
</details>

### Exercise 3 — your own reader (medium)

`NewRepeat(text, n)` delivers a text `n` times without building the result in memory. The test reads 100 MB from it. (`TestRepeat`)

<details><summary>Solution</summary>

```go
type repeat struct {
	text string
	left int // how many times text is still to come
	pos  int // position in the current one
}

func (r *repeat) Read(p []byte) (int, error) {
	if r.left <= 0 || r.text == "" {
		return 0, io.EOF
	}
	written := 0
	for written < len(p) && r.left > 0 {
		n := copy(p[written:], r.text[r.pos:])
		written += n
		r.pos += n
		if r.pos == len(r.text) {
			r.pos = 0
			r.left--
		}
	}
	return written, nil
}

// NewRepeat returns a reader that delivers text n times, without building the whole text in memory.
func NewRepeat(text string, n int) io.Reader {
	return &repeat{text: text, left: n}
}
```
The buffer `p` may end in the middle of a text, so the reader must remember its position. `copy` already takes the smaller of both lengths. `iotest.TestReader` from the standard library checks your reader with many different buffer sizes. Use it whenever you write one.
</details>

### Exercise 4 — a strict configuration (medium)

`LoadConfig(r)` reads `{"name": "shop", "port": 9000, "timeout": "1m30s"}`. Missing fields get their defaults. Unknown fields, wrong values and leftovers are errors. `Duration` needs a method `UnmarshalText`. (`TestLoadConfig`)

<details><summary>Solution</summary>

```go
// UnmarshalText lets the JSON packages read a Duration from a string.
func (d *Duration) UnmarshalText(text []byte) (err error) {
	d.Duration, err = time.ParseDuration(string(text))
	return err
}

// LoadConfig reads one JSON object. Missing fields get their defaults.
// Unknown fields, wrong values and anything after the object are errors.
func LoadConfig(r io.Reader) (Config, error) {
	c := Config{Port: 8080, Timeout: Duration{30 * time.Second}}
	if err := json.UnmarshalRead(r, &c, json.RejectUnknownMembers(true)); err != nil {
		return Config{}, fmt.Errorf("load config: %w", err)
	}
	if c.Port < 1 || c.Port > 65535 {
		return Config{}, fmt.Errorf("load config: port %d is out of range", c.Port)
	}
	return c, nil
}
```
Here `json` is `encoding/json/v2`. The defaults are set first, and fields that are missing in the text don't touch them. With v1 you'd need a `Decoder` with `DisallowUnknownFields`, and a second `Decode` that must return `io.EOF` to notice leftovers.
</details>

### Exercise 5 — save without an accident (medium)

If the power fails during `os.WriteFile`, half a file is left. `SaveAtomic` writes into a temporary file in the same folder and then renames it. After an error, no temporary file may stay behind. (`TestSaveAtomic`)

<details><summary>Solution</summary>

```go
func SaveAtomic(path string, data []byte) error {
	tmp, err := os.CreateTemp(filepath.Dir(path), ".save-*") // same folder, so the same disk
	if err != nil {
		return err
	}
	_, err = tmp.Write(data)
	if err == nil {
		err = tmp.Sync() // ask the system to write to the disk now
	}
	err = errors.Join(err, tmp.Close())
	if err == nil {
		err = os.Rename(tmp.Name(), path)
	}
	if err != nil {
		os.Remove(tmp.Name())
	}
	return err
}
```
On Unix systems a rename within one disk happens in one step. Other programs see the old file or the new one. `CreateTemp` makes files that only the owner may read (`0600`), so call `tmp.Chmod(0o644)` if others need access.
</details>

### Exercise 6 — the next working day at nine (hard)

`NextRun(now, hour)` returns the next moment after `now` at which a clock in the same zone shows `hour:00` on a working day. The test includes New Year, a weekend and the change to summer time. (`TestNextRun`)

<details><summary>Solution</summary>

```go
func NextRun(now time.Time, hour int) time.Time {
	year, month, day := now.Date()
	for {
		next := time.Date(year, month, day, hour, 0, 0, 0, now.Location())
		weekend := next.Weekday() == time.Saturday || next.Weekday() == time.Sunday
		if next.After(now) && !weekend {
			return next
		}
		day++ // time.Date turns 32 December into 1 January
	}
}
```
The trick is to count on the calendar and let `time.Date` find the moment. It knows the length of the months and the rules of the zone. Adding 24 hours would be wrong after the weekend in March. An hour that doesn't exist on that day, such as 2:30 in Berlin, is still a problem: then `time.Date` picks one of two possible moments, and the documentation doesn't promise which.
</details>

## Recap

- `io.Reader` and `io.Writer` connect everything. `io.Copy` moves data in small portions.
- After `Read`, first use `buf[:n]`, then look at the error. `io.EOF` is a normal end.
- `bufio.Scanner` stops at lines over 64 KB. Check `Err`. `bufio.Writer` needs `Flush`.
- Use `os.Root` for file names that come from outside.
- JSON sees only exported fields. `omitzero` is right for times. Missing and unknown fields aren't errors by default.
- `encoding/json/v2` (Go 1.27) is stricter and is recommended for new code. v1 stays.
- Layouts are written with the moment `2006-01-02 15:04:05`. Compare times with `Equal`, and count days with `AddDate`.

## Go deeper

- [Package io](https://pkg.go.dev/io) — the documentation of `Reader` contains the exact rules.
- [Traversal-resistant file APIs](https://go.dev/blog/osroot) — why checking paths by hand goes wrong, and what `os.Root` promises.
- [JSON and Go](https://go.dev/blog/json) — the classic introduction to v1.
- [encoding/json/v2 Migration Guide](https://go.dev/doc/jsonv2-migration) — how to move step by step.
- [A new experimental Go API for JSON](https://go.dev/blog/jsonv2-exp) — the reasons for a second version (2025, when it was an experiment).
- [Package time](https://pkg.go.dev/time) — read the sections on layouts and on the monotonic clock.
- LeetCode: [Read N Characters Given Read4 II](https://leetcode.com/problems/read-n-characters-given-read4-ii-call-multiple-times/) (Hard, a reader with a buffer, needs a subscription) · [Day of the Year](https://leetcode.com/problems/day-of-the-year/) (Easy).

**Next:** [lesson 08 — HTTP services](08_http_services.md).
