# Key value store — a map, a log, and nothing lost after a crash

**13 · Go › Projects · Lesson 02** · ~150 min · Level: Core · Prerequisites: [Sync and the memory model](../02-intermediate/05_sync_and_the_memory_model.md), [Testing, benchmarks and fuzzing](../02-intermediate/06_testing_benchmarks_and_fuzzing.md), [I/O, files, JSON and time](../02-intermediate/07_io_files_json_and_time.md), [HTTP services](../02-intermediate/08_http_services.md), [CLI tool](01_cli_tool.md) · updated: 2026-12-31

> **This is a project.** Build it yourself, milestone by milestone, in a module of your own. The finished version is in [`code/projects/p02_key_value_store`](../code/projects/p02_key_value_store/).
> **Run it** (from `13-go/code`): `go run ./projects/p02... shop.log set tea 4.50`, then `get tea` · **its tests:** `go test -race ./projects/p02_key_value_store/...`
> **Go version used for all output and error messages:** go1.27.5, December 2026. Only the standard library is used. Tested on Linux.

## What you'll learn

- Store data in a map and an append-only log, with a checksum for each record.
- Say exactly what is safe after `Set` returns: after a crash, and after a power cut.
- Repair the end of the log after a torn write, and refuse a log that is damaged in the middle.
- Use two mutexes so that readers never wait for the disk.
- Replace a file safely, and keep a second program out.
- Test crashes: cut the file after every byte, damage every byte, kill the process.

## Big picture

[Project 02 of the Rust track](../../09-rust/04-projects/02_key_value_store.md) built the same store: a shop's ledger, in which nobody erases anything, plus a sticky note with today's prices. The ledger is the log on disk, the sticky note is the map in memory. If you don't remember why that's a good design, read its "Big picture" first.

That version has one user. This one runs as a **server**: many goroutines read and write at the same time, while the disk is slow and may fail. Four things are new:

| | Rust version | Go version |
|---|---|---|
| damaged records | found if the format is broken | found by a checksum |
| users | one, the compiler makes sure (`&mut self`) | many, protected by locks |
| after `set` returns | the data is with the operating system | the data is on the disk |
| second program on the same file | not noticed | refused |
| access | command line | command line and HTTP |

```mermaid
flowchart LR
    A["Set"] --> W["append a line<br/>to the log"]
    W --> F["Sync: wait<br/>for the disk"]
    F -- "then change" --> M["the map<br/>in memory"]
    G["Get"] -- "reads" --> M
    O["Open: read<br/>the whole log"] -- "fills" --> M
```

The same idea runs in real systems: the write-ahead log of a database ([transactions](../../02-core-cs/01-databases/11_transactions_and_concurrency.md)), the append-only file of Redis, and Bitcask, which works nearly like this project.

## 1. The requirements

The commands, outputs and exit codes are those of the Rust version, plus `serve`:

| `kv FILE …` | Prints | Exit code |
|---|---|---|
| `set KEY VALUE` | nothing | 0 |
| `get KEY` | the value | 0, or 1 if the key doesn't exist |
| `del KEY` | nothing | 0, or 1 if the key didn't exist |
| `list` | all keys in order | 0 |
| `stats` | `keys: 1, log lines: 4` | 0 |
| `compact` | nothing | 0 |
| `serve [ADDRESS]` | `listening on http://127.0.0.1:8080` | 0 after Ctrl+C |

Any error gives exit code 2. The files follow [lesson 09](../02-intermediate/09_idiomatic_go_and_project_layout.md):

```text sample
p02_key_value_store/
  main.go               command line, starts the server
  internal/store/       record.go (format), store.go (everything else)
  internal/web/         HTTP handlers
```

## 2. Milestone 1: one record, one line

```console
$ kv d.log set city Chennai
$ kv d.log set city Pune
$ kv d.log set lang Rust
$ kv d.log del lang
$ cat d.log
5b4bf850 set "city" "Chennai"
2d931498 set "city" "Pune"
8cada23d set "lang" "Rust"
4d227046 del "lang"
```

```go
func (r record) encode() []byte {
	body := r.op + " " + strconv.Quote(r.key)
	if r.op == opSet {
		body += " " + strconv.Quote(r.value)
	}
	return []byte(checksum(body) + " " + body + "\n")
}

func checksum(body string) string {
	return fmt.Sprintf("%08x", crc32.ChecksumIEEE([]byte(body)))
}
```

**What just happened:** in Rust you wrote `escape` and `unescape` by hand. Here `strconv.Quote` does the work: line breaks, quotation marks and bytes that aren't UTF-8 become escapes such as `\n` and `\xff`. So a record is always exactly one line. `strconv.QuotedPrefix` and `strconv.Unquote` read it back.

The first field is a **CRC-32** of the rest, a number of 32 bits that changes with nearly every damage to the line. It protects against accidents, not against people: anybody who edits the file can calculate a new one.

**Acceptance tests:** a fuzz test encodes and decodes any key and value, and gets the same back. A line with the wrong checksum is rejected, and so is a line like `del "a" "b"` whose checksum is right.

## 3. Milestone 2: the map and two locks

A server has many readers. The obvious design is one `RWMutex` around everything. But a write includes waiting for the disk, and all readers would wait with it. So the store has two locks:

```go
// writeMu allows one change at a time. It is held while the disk works.
writeMu sync.Mutex
log     logFile
failed  error // if set, every further change is refused with it

// dataMu protects the fields below. It is held only for a moment, and only
// by goroutines that also hold writeMu if they want to change something.
dataMu  sync.RWMutex
data    map[string]string
```

```go
func (s *Store) Set(key, value string) error {
	if key == "" {
		return ErrEmptyKey
	}
	s.writeMu.Lock()
	defer s.writeMu.Unlock()
	return s.change(record{opSet, key, value})
}
```

**What just happened:** `Set` takes `writeMu`, writes to the disk, and takes `dataMu` only for the moment in which the map changes. `Get` needs `dataMu.RLock()` alone. Until the disk is done, readers see the old value. That's right, because the new one isn't safe yet.

`Get` returns a `string` without a copy, and nobody can damage the store with it, because strings never change. With `[]byte` you'd have to clone the value on the way in and out. In Rust, `get` returns a borrowed `&str`, and the compiler forbids a `set` while you hold it (error E0502).

**Acceptance tests:** 8 goroutines set, read, delete and compact at the same time, and `-race` stays quiet. One test uses a disk that never finishes, and checks that `Get` answers anyway.

## 4. Milestone 3: first the log, then the map

```go
line := rec.encode()
if _, err := s.log.Write(line); err != nil {
	// Perhaps half of the line is in the file. The next record must not follow it.
	if cutErr := s.log.Truncate(s.size); cutErr != nil {
		s.failed = fmt.Errorf("the end of the log is damaged: %w", cutErr)
	}
	return err
}
if !s.opts.NoSync {
	if err := s.log.Sync(); err != nil {
		// Nobody knows what is on the disk now, and a second try may lie.
		s.failed = fmt.Errorf("the log may be incomplete: %w", err)
		return s.failed
	}
}
s.apply(rec, len(line))
```

**What just happened:** three things can go wrong here, and each has its own answer.

1. **The line is written only in part,** for example because the disk is full. If the program went on, the next record would be glued to the half line. So the log is cut back to its last good length.
2. **The computer loses power.** `Write` only hands the data to the operating system, which writes it to the disk some seconds later. `Sync` waits until the disk has it.
3. **`Sync` fails.** Then you can't just try again. On Linux, the system may drop the unsaved data, and the next `Sync` reports success. The PostgreSQL developers [learned this in 2018](https://lwn.net/Articles/752063/). The store accepts no more changes until somebody opens it anew.

The whole line goes out in **one** call. That isn't a matter of course. I looked at three programs with `strace`. The first is an older version of the Rust project, which used `writeln!` directly on the file:

```console
$ strace -f -e trace=write ./kv_rust_old r.log set city Pune
write(3, "set\t", 4)                    = 4
write(3, "city", 4)                     = 4
write(3, "\t", 1)                       = 1
write(3, "Pune", 4)                     = 4
write(3, "\n", 1)                       = 1
$ strace -f -e trace=write ./kv_rust r.log set city Pune
write(3, "set\tcity\tPune\n", 14)       = 14
$ strace -f -e trace=write,fsync ./kv g.log set city Pune
fsync(7)                                = 0
write(6, "2d931498 set \"city\" \"Pune\"\n", 27) = 27
fsync(6)                                = 0
```

(I left out the process numbers. The first `fsync` belongs to the folder, because the file is new. Section 6 explains it.)

Rust's `writeln!` writes each part directly to the file, so a crash has four more places to stop in the middle. Today's Rust version builds a `String` first and calls `write_all`. Go's `fmt.Fprintf` always builds the text first and writes once.

How expensive is safety? On the author's machine (SSD with ext4, 31 December 2026, median of 5 runs):

| | Time |
|---|---|
| `Set` with `Sync` | 0.28 ms |
| `Set` without `Sync` | 0.0007 ms |
| `Get` | 0.000016 ms |

The difference is a factor of 400, and it depends on the disk. Repeat it with `TMPDIR=$HOME go test ./projects/p02_key_value_store/internal/store -run '^$' -bench .`. On many systems `/tmp` is in memory, and there `Sync` costs nothing. The option is called `NoSync` and not `Sync`, so that the zero value of `Options` is the safe choice.

**Acceptance tests:** the store works with a small interface `logFile`, so that a test can put a broken disk in its place. After a failed write, the key isn't there, and the next `Set` works. After a failed `Sync`, every further change fails, and `Get` still answers.

## 5. Milestone 4: read the log, repair the end

```go
text, complete := strings.CutSuffix(line, "\n")
rec, bad := decode(text)
if !complete {
	bad = io.ErrUnexpectedEOF
}
if bad == nil {
	s.apply(rec, len(line))
	continue
}
if _, err := r.Peek(1); err != io.EOF {
	return &CorruptError{Line: s.records + 1, Reason: bad} // it isn't the last line
}
s.dropped = int64(len(line))
return errors.Join(f.Truncate(s.size), f.Sync())
```

| Where is the bad line? | Probable reason | Answer |
|---|---|---|
| at the end | the program stopped in the middle of a write | cut it off, tell the user, go on |
| in the middle | a bad disk, or somebody edited the file | an error with the line number |

```console
$ kv d.log get city
warning: the last record was unfinished, 16 bytes removed
Pune
```

**What just happened:** a torn record can only be the last one, because the store never writes behind a bad record. So good lines **behind** a bad one mean that something else is wrong, and guessing would lose data. The rule isn't perfect. If the disk damages the last line weeks later, that looks like a torn write too. That's why the program says what it removed.

`errors.AsType[*CorruptError](err)` gives the caller the line number. It's the counterpart to the variant `KvError::Corrupt { line, reason }`.

**Acceptance tests:** see section 8.

## 6. Milestone 5: compaction

After 50 changes to one key, the log has 50 lines and one is needed. `Compact` writes a new log and puts it in the place of the old one:

```go
tmp := s.path + ".tmp"
f, size, err := s.writeAll(tmp)
if err != nil {
	return err
}
if err := os.Rename(tmp, s.path); err != nil {
	return errors.Join(err, f.Close(), os.Remove(tmp))
}
// From here on the new file is the log. f stays open, only its name has changed.
old := s.log
s.log = f
```

**What just happened:** `writeAll` ends with a `Sync`, and only then comes the rename, which replaces the old file in one step. Whenever the program stops, there's a complete log under the right name. On Unix systems, an open file keeps working when its name changes, so `f` becomes the log without opening it again. (Windows doesn't allow such a rename while the files are open.)

One step is easy to miss. The new **name** is part of the folder, and the folder reaches the disk on its own schedule. Without a `Sync` of the folder, a power cut could bring back the old log, without the changes made since. The function `syncDir` takes care of it.

During all this, `writeMu` is locked and `dataMu` isn't. Changes wait, reading goes on.

**Acceptance tests:** 52 lines shrink to 1, the next `Set` lands in the new file, and everything is there after reopening. If the new file can't be written, the old log stays in use.

## 7. Milestones 6 and 7: one program, and HTTP

A server has the store open, and you type `kv shop.log set …` in another window. Two programs with two maps, one file: after the next compaction, changes are lost. The remedy is a lock from the operating system:

```go
err = syscall.Flock(int(f.Fd()), syscall.LOCK_EX|syscall.LOCK_NB)
if errors.Is(err, syscall.EWOULDBLOCK) {
	err = ErrLocked
}
```

The lock is on a second file, `shop.log.lock`, because compaction replaces the log itself. The system removes the lock when the process ends, however it ends. A file that only says "I'm running" would stay behind after a crash. `flock` doesn't exist on Windows, so this code is in a file that begins with `//go:build unix`. [Reflection, code generation and cgo](../03-advanced/06_reflection_code_generation_and_cgo.md) explains such build tags.

The HTTP part is short, because the store already does the hard work:

```go
mux.HandleFunc("GET /kv/{key}", a.get)
mux.HandleFunc("PUT /kv/{key}", a.set)
mux.HandleFunc("DELETE /kv/{key}", a.delete)
mux.HandleFunc("GET /kv", a.list)
mux.HandleFunc("GET /stats", a.stats)
mux.HandleFunc("POST /compact", a.compact)
// Without this, any web page in your browser could send a PUT to this server.
return http.NewCrossOriginProtection().Handler(mux)
```

A session, with the server in one window and `curl` in the other:

```console
$ kv shop.log serve 127.0.0.1:0
listening on http://127.0.0.1:41123
```

```console
$ U=http://127.0.0.1:41123
$ curl -X PUT --data-binary 4.50 $U/kv/tea
$ curl -X PUT --data-binary 3.20 $U/kv/milk
$ curl -X PUT --data-binary 4.80 $U/kv/tea
$ curl $U/kv/tea
4.80
$ curl $U/stats
{"keys":2,"records":3,"bytes":79,"dropped":0}
$ kv shop.log get tea
error: shop.log: the store is in use by another program
$ curl -X POST $U/compact
$ curl $U/stats
{"keys":2,"records":2,"bytes":53,"dropped":0}
```

**What just happened:** a value is just the body of the request, so it can be any bytes up to 1 MB. The second program was refused with exit code 2. After Ctrl+C, the server finishes the running requests and closes the store, as in [HTTP services](../02-intermediate/08_http_services.md).

There is no login. So `serve` refuses every address that isn't on your own computer. Even there, a web page in your browser could send requests, and `CrossOriginProtection` (since Go 1.25) rejects them.

**Acceptance tests:** 16 requests in a table, among them a key with a slash (`a%2Fb`), a value that is too large (413) and a wrong method (405). `TestServe` starts the server, stores a value, stops it, and finds the value in the file.

## 8. Make it crash

You believe in the design now. Three tests should shake that belief.

**Cut the file after every byte.** A crash can stop a write anywhere, and a log of 110 bytes has only 111 places. So try them all:

```go
for cut := range len(log) + 1 {
	if err := os.WriteFile(path, log[:cut], 0o600); err != nil {
		t.Fatal(err)
	}
	s, err := Open(path, Options{NoSync: true})
	if err != nil {
		t.Fatalf("log cut after %d bytes: %v", cut, err)
	}
	complete := bytes.Count(log[:cut], []byte("\n"))
	if !maps.Equal(s.data, states[complete]) {
		t.Errorf("log cut after %d bytes: got %q, want %q", cut, s.data, states[complete])
	}
```

**Damage every byte,** in four ways each. `Open` must report an error or show a state that really existed. It must never invent a value.

**Kill a real process.** The test program starts itself as a victim (the trick from [project 01](01_cli_tool.md)). The victim writes key after key and prints each number **after** `Set` has returned. After 200 numbers, the parent calls `cmd.Process.Kill()`. Then it opens the store and looks for every number that it saw.

**What just happened:** together, these tests check the one sentence that a database promises: *what was confirmed is still there*. When I removed the `Truncate` in `Open` as an experiment, the first test failed at once. Without the comparison of checksums, the second one did.

One gap remains. After a kill, the operating system still has the data and writes it later. So `TestKill` would pass without `Sync` too. Only a power cut shows the difference, and no unit test can pull the plug.

## Acceptance checklist

| Test | Shows |
|---|---|
| `FuzzRecord`, `TestDecodeRejects` | milestone 1 |
| `TestSetGetDelete`, `TestManyGoroutines`, `TestReadersDontWaitForTheDisk` | milestone 2 |
| `TestFullDisk`, `TestFailedSyncStopsChanges` | milestone 3 |
| `TestReopen`, `TestCutAtEveryByte`, `TestDamageEveryByte`, `TestCorruptLineNumber` | milestone 4 |
| `TestCompact`, `TestFailedCompactKeepsTheLog` | milestone 5 |
| `TestOnlyOneProgram`, `TestCommands`, `TestWarningAfterTornWrite` | milestone 6 |
| `TestRoutes`, `TestServe` | milestone 7 |
| `TestKill` | the whole store, as a real process |

## From Python and Rust

| | Python | Rust | Go |
|---|---|---|---|
| map with a lock | `dict` and `threading.Lock` | `RwLock<HashMap<…>>`, the data is inside the lock | `sync.RWMutex` next to the map |
| quote a text | `repr`, `json.dumps` | by hand, or `{:?}` | `strconv.Quote` |
| checksum | `zlib.crc32` | a crate, or by hand | `hash/crc32` |
| wait for the disk | `f.flush()`, `os.fsync(f.fileno())` | `file.sync_all()` | `f.Sync()` |
| replace a file | `os.replace` | `fs::rename` | `os.Rename` |
| errors to recognize | exception classes | `enum KvError` | variables (`ErrLocked`) and types (`*CorruptError`) |
| ready-made | `shelve`, `sqlite3` | crates such as `redb` | modules such as `bbolt` |

**The shift from Python.** `dict` operations look atomic because of the GIL, so many Python programs work without a lock by luck. In Go, one write to a map during another access is an error that can end the program. And Python's `with open(…)` flushes its buffer, but it doesn't wait for the disk either.

**The shift from Rust.** `RwLock<HashMap>` makes it impossible to touch the map without the lock. In Go, only the comment above the field says which lock belongs to it. Rust's `&mut self` would also reject `Compact` during a `Get`. Here you need the race detector and good tests. What the Rust compiler can't see either: the order of log and map, the missing `Sync`, the half line after an error. Those need the tests of section 8 in both languages.

## Visualize it

Two goroutines, two locks, and a slow disk:

```mermaid
sequenceDiagram
    participant W as Set tea 4.80
    participant D as disk
    participant M as map
    participant R as Get tea
    W->>W: lock writeMu
    W->>D: Write, then Sync
    R->>M: RLock dataMu
    M->>R: 4.50, the old value
    D->>W: saved
    W->>M: lock dataMu, change, unlock
    W->>W: unlock writeMu
    R->>M: RLock dataMu
    M->>R: 4.80
```

**Reading the diagram:** the slow part is between "Write, then Sync" and "saved". In this time only `writeMu` is locked, so the first `Get` is answered at once, with the old value. The map changes after the disk has confirmed. With one lock for everything, the first `Get` would wait until the end.

## Common mistakes

- **Changing the map first.** If the write fails, readers have seen a value that never existed. → Log, `Sync`, map.
- **Thinking that `Write` means "on the disk".** It survives a crash of your program, not a power cut. → `Sync`, or say clearly that you don't.
- **Ignoring the error of `Sync` or trying again.** → Stop accepting changes.
- **Holding the readers' lock during disk work.** One slow write stops the whole server. → Two locks.
- **Locking the same mutex twice.** Go's mutexes don't notice that you hold them already, and the goroutine waits for ever. → A public method with the lock, a private one without (exercise 2).
- **Continuing after a half-written line.** → `Truncate` to the last good length.
- **Writing the compacted log over the old one.** A crash in between loses everything. → New file, `Sync`, `Rename`, `Sync` of the folder.
- **Skipping bad lines silently.** The user finds out months later. → An error in the middle, a warning at the end.

## Interview corner

**Q1. When may a database tell the client "saved"?**

<details><summary>Answer</summary>

When the change survives the failures that you promise to survive. After `write`, the data is in the memory of the operating system: safe if the process crashes, lost if the power fails. After `fsync`, it's on the disk. Replicated systems wait for a second machine instead of the disk, or for both. Many databases let you choose, for example Redis with `appendfsync always`, `everysec` or `no`.
</details>

**Q2. How do you tell a torn write from a damaged file?**

<details><summary>Answer</summary>

Each record has a checksum and a clear end (a line break or a length). A torn write can only be the last record, because nothing is written after it. So if the bad record is at the end, cut it off. If good records follow, the file is damaged for another reason: stop and report the place.
</details>

**Q3. `fsync` for every write is slow. What do real databases do?**

<details><summary>Answer</summary>

Group commit: while one `fsync` runs, the other writers append their records and wait. The next `fsync` covers all of them. Each client still gets its answer only after its data is safe, but 100 clients share one disk operation. Alternatively a system syncs once per second and accepts the loss of the last second.
</details>

**Q4. Why does replacing a file need two or even three syncs?**

<details><summary>Answer</summary>

First sync the content of the new file. Otherwise the rename could reach the disk before the content, and after a power cut the right name points at an empty file. Then rename. Then sync the folder, because the name is stored there. Until that's done, the old file may come back. The old file is a valid state, but changes that you wrote to the new one in the meantime would be gone.
</details>

**Q5. What are the limits of this store, and what would you change first?**

<details><summary>Answer</summary>

All keys and values must fit into memory, starting takes longer the longer the log is (100,000 records took 42 ms on the author's machine), and only one machine has the data. First I'd keep only the position of each value in memory and read the values from the file, as Bitcask does. For data that must be sorted or is much larger than memory, I'd take an LSM tree or a B-tree. For more machines, see the [distributed key-value store](../../10-system-design/02-case-studies/03_distributed_key_value_store_and_cache.md).
</details>

## Exercises

### Exercise 1 — `list` with a prefix (easy)

`kv shop.log list user:` prints only the keys that begin with `user:`. How many lines change?

<details><summary>Solution</summary>

`Keys` already takes a prefix. In `main.go`, allow one word in the table, and pass it on:

```go sketch
"list": {0, 1}, "compact": {}, "stats": {}, "serve": {0, 1},
```

```go sketch
prefix := strings.Join(words, "") // no word or one
for _, key := range s.Keys(prefix) {
```
</details>

### Exercise 2 — compact automatically (medium)

After a change, compact the log if it has more than 1,000 records and more than four times as many records as keys. Your first attempt will probably hang. Why?

<details><summary>Solution</summary>

`change` runs while `Set` holds `writeMu`. `Compact` locks `writeMu` again and waits for itself. So split it: `Compact` takes the lock and calls `compact`, which has the rest of the code.

```go sketch
func (s *Store) Compact() error {
	s.writeMu.Lock()
	defer s.writeMu.Unlock()
	return s.compact()
}
```

At the end of `change`:

```go sketch
if s.records > 1000 && s.records > 4*len(s.data) {
	s.compact() // the change is safe already, whatever happens here
}
return nil
```

An error of `compact` isn't an error of `Set`. If the store can't be used any more, `s.failed` stops the next change. The limit of 1,000 prevents a store with two keys from compacting all the time.
</details>

### Exercise 3 — count without losing anything (medium)

Two clients read `visits` (7), add 1, and both store 8. Write `Update(key, f)`, which calls `f` with the old value and stores its result. No other change may come between. Test it with 8 goroutines that each count up 100 times.

<details><summary>Solution</summary>

```go sketch
func (s *Store) Update(key string, f func(old string, ok bool) string) error {
	if key == "" {
		return ErrEmptyKey
	}
	s.writeMu.Lock()
	defer s.writeMu.Unlock()
	return s.change(record{opSet, key, f(s.Get(key))})
}
```

`writeMu` is held from reading to writing, so nobody can change the key in between. `Get` takes only `dataMu`, so there's no deadlock. But `f` must not call `Set` on the same store. Over HTTP a function can't be sent. There the client sends the version it has read (`ETag` and `If-Match`), and the server answers 412 if it's no longer current.
</details>

### Exercise 4 — all or nothing (hard)

Money moves from one account to another: two keys must change together. Write `SetAll(map[string]string) error`. After a crash, either all values are there or none. Test it by cutting the log after every byte.

<details><summary>Solution</summary>

Several lines won't do, because a crash can come after the first one. But **one** record is always complete or absent. So put all the lines into the value of a single record with the new operation `all`:

```go sketch
func (s *Store) SetAll(values map[string]string) error {
	var lines strings.Builder
	for key, value := range values {
		if key == "" {
			return ErrEmptyKey
		}
		lines.Write(record{opSet, key, value}.encode())
	}
	s.writeMu.Lock()
	defer s.writeMu.Unlock()
	return s.change(record{op: opAll, value: lines.String()})
}
```

`encode` and `decode` treat `all` like `set`, with an empty key. `apply` unpacks it:

```go sketch
case opAll:
	for line := range strings.Lines(rec.value) {
		inner, _ := decode(strings.TrimSuffix(line, "\n")) // the outer checksum was right
		s.data[inner.key] = inner.value
	}
```

In the file it looks like this:

```console
c146eef1 all "" "c7fd496d set \"a\" \"1\"\n68b5eb25 set \"b\" \"two\\nlines\"\n"
```

`apply` holds `dataMu` the whole time, so no single `Get` runs in the middle of the change. This is the core of a transaction: many changes become valid through one write.
</details>

**More ideas:** group commit (question 3) · values that expire · keep only positions in memory, as Bitcask does · a metric for the time that `Sync` takes.

## Recap

- The log is the truth, the map is a fast copy. Log first, `Sync`, then the map.
- One record is one line, written in one call, with a checksum.
- A bad record at the end is cut off, a bad record in the middle is an error.
- `Write` protects against a crash of the program, `Sync` against a power cut. After a failed `Sync`, stop.
- Two locks: one for the order of changes, one for the map. Readers don't wait for the disk.
- Replace files with a new file, `Sync`, `Rename` and a `Sync` of the folder.
- Test crashes by cutting and damaging the file at every byte, and by killing a real process.

## Go deeper

- [Bitcask: A Log-Structured Hash Table for Fast Key/Value Data](https://riak.com/assets/bitcask-intro.pdf) — six pages about a real database that is close to this project.
- [Files are hard](https://danluu.com/file-consistency/) — which mistakes well-known programs made when they saved files.
- [PostgreSQL's fsync() surprise](https://lwn.net/Articles/752063/) — why a failed sync must not be tried again.
- [fsync(2)](https://man7.org/linux/man-pages/man2/fsync.2.html) — the manual page, with the remark about the folder.
- [bbolt](https://github.com/etcd-io/bbolt) — a store in one file, in pure Go, used by etcd. Compare its interface with yours.
- [Designing Data-Intensive Applications](https://dataintensive.net/) — the chapter on storage engines leads from this log to LSM trees and B-trees.

**Next:** [lesson 03 — Model gateway](03_model_gateway.md).
