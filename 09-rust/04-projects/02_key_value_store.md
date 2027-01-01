# Project 02 — A persistent key-value store: a HashMap on top of an append-only log

**09 · Rust › Projects · Project 02** · ~150 min · Level: Core · Prerequisites: [Lesson 10 — Collections](../01-basics/10_collections.md), [Lesson 11 — Error handling](../01-basics/11_error_handling.md), [Lesson 07 — References and borrowing](../01-basics/07_references_and_borrowing.md), [Lesson 08 — Strings, text and formatting](../02-intermediate/08_strings_text_and_formatting_deep_dive.md), [Project 01 — CLI tool](01_cli_tool.md) · updated: 2026-11-13

> **This is a project.** Build it yourself in a new crate (`cargo new kv_mine`), milestone by milestone. A finished reference is in [`code/projects/kv_store`](../code/projects/kv_store/) (`cargo test -p kv_store`, from `09-rust/code`). **Standard library only**: no crates at all, so you also see how much `thiserror` saved you in project 01.

## What you'll learn

- Build a small database from a `HashMap` for speed and a log file for durability.
- Explain why an **append-only log** is crash-friendly, and replay it to rebuild memory.
- Recover from a **torn write** (the program died half-way through a line).
- Write an error type by hand: `Display`, `Error`, `source` and `From`.
- Rewrite the log safely with **compaction** (write a temporary file, then rename).
- Read a borrow-checker error that protects you from a real bug (a stale reference into a store).

## Big picture

A program's memory vanishes when the program ends. A database must not lose data, so it writes to disk. The simplest honest way to do that is a **log**: a file you only ever add to. Setting a key appends a line; deleting a key appends another. The file is the history of every change, and the current state is "what you get by replaying the history from the top".

Think of a **ledger book** in a shop: you never erase an entry, you add a new line ("price of tea is now 12"), and to know today's price you read down the page and keep the last line for each item. A separate **sticky note** on the till holds today's prices so you do not re-read the book for every customer. In the store, the book is the log file and the sticky note is the `HashMap`.

| Piece | Job | Cost |
|---|---|---|
| Log file | durability: survives a crash or restart | append is cheap and sequential; replay reads everything once |
| `HashMap` in memory | fast `get` | O(1) on average; must fit in RAM |
| Compaction | stop the log growing without bound | rewrites the file, so do it rarely |

This is exactly the idea behind real systems: **Bitcask** (the Riak storage engine), the write-ahead log of a database ([transactions lesson](../../02-core-cs/01-databases/11_transactions_and_concurrency.md)), Redis's append-only file, and the write path of an LSM-tree store like RocksDB ([NoSQL fundamentals](../../02-core-cs/01-databases/13_nosql_fundamentals.md)). Your version is the smallest one that is still correct.

```mermaid
flowchart LR
    C["set / del command"] --> L["append one line to the log file"]
    L --> M["update the HashMap"]
    G["get command"] --> M
    S["open: replay the log top to bottom"] --> M
    K["compact: write live keys to a new file, rename it over the old log"] --> L
```

## 1. The requirements

A command-line program `kv FILE COMMAND ...`:

| Command | Effect | Exit code |
|---|---|---|
| `set KEY VALUE` | store the value | 0 |
| `get KEY` | print the value | 0, or 1 if the key does not exist (prints nothing) |
| `del KEY` | remove the key | 0, or 1 if it did not exist |
| `list` | print all keys, sorted | 0 |
| `stats` | print `keys: N, log lines: M` | 0 |
| `compact` | shrink the log | 0 |

Anything else (or an unusable file) prints `error: ...` on standard error and exits with code **2**. State must survive between runs, because every run is a new process.

## 2. Design: the log format

One record per line, fields separated by a tab:

```text
set<TAB>city<TAB>Pune
del<TAB>lang
```

Plain text is chosen on purpose: you can read it with `cat`, and a test can compare it byte for byte. The catch is that a value may itself contain a tab or a newline, which would break the one-line-per-record rule. So the writer **escapes** four characters (`\` becomes `\\`, tab `\t`, newline `\n`, carriage return `\r`) and the reader reverses it.

Real log after the commands in section 7, before compaction:

```text
set	city	Chennai
set	city	Pune
set	lang	Rust
del	lang
```

Four lines, one live key (`city = Pune`). Reading from the top: the second line overrides the first, the fourth cancels the third. Compaction shrinks it to `set	city	Pune`.

## 3. Milestone 1 — escaping

```rust
pub fn escape(s: &str) -> String { todo!() }
pub fn unescape(s: &str) -> Option<String> { todo!() }
```

**Acceptance tests:** for each of `"plain"`, `"a\tb"`, `"line1\nline2"`, `"back\\slash"`, `"\\n"`, `""`, `"é\r\n"`, `unescape(&escape(s))` gives back `Some(s)`. Malformed input returns `None`: `unescape("bad\\")` (dangling backslash) and `unescape("bad\\x")` (unknown escape).

**Hints.** Walk `s.chars()`; for `unescape` use `let mut chars = s.chars(); while let Some(c) = chars.next()` so you can pull the *next* character after a backslash with `chars.next()?` (the `?` turns "no next char" into `None`). `"\\n"` (backslash then `n` as two characters) must survive the round trip as two characters, not become a newline; escaping the backslash first is what guarantees it.

## 4. Milestone 2 — the store in memory

```rust
pub struct Store {
    map: HashMap<String, String>,
    path: PathBuf,
    log: File,
    entries: usize,
}

impl Store {
    pub fn open(path: impl AsRef<Path>) -> Result<Store, KvError>;
    pub fn get(&self, key: &str) -> Option<&str>;
    pub fn set(&mut self, key: &str, value: &str) -> Result<(), KvError>;
    pub fn delete(&mut self, key: &str) -> Result<bool, KvError>;
}
```

Note the shapes. `get` takes `&self` and returns `Option<&str>`: a **borrow into the store**, no copy. `set` and `delete` take `&mut self`: they change the store. **Write the log line first, then update the map**, so memory never claims something the disk does not know. Deleting a missing key writes nothing and returns `Ok(false)`.

Try to use a borrowed value after changing the store:

```rust
let mut store = Store::open("demo.log").unwrap();
store.set("city", "Chennai").unwrap();
let city = store.get("city").unwrap();
store.set("city", "Pune").unwrap();
println!("{city}");
```

```text
error[E0502]: cannot borrow `store` as mutable because it is also borrowed as immutable
 --> src/main.rs:7:5
  |
6 |     let city = store.get("city").unwrap();
  |                ----- immutable borrow occurs here
7 |     store.set("city", "Pune").unwrap();
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
8 |     println!("{city}");
  |                ---- immutable borrow later used here
```

**What just happened:** `city` is a `&str` pointing at the value *inside* the map. `set` may replace that value or grow the map and move everything, which would leave `city` pointing at freed memory. In Python you would silently print the old or new value depending on timing; in C++ you would have a dangling pointer. Rust refuses to compile. The fix is to finish with `city` first (print it), or copy it: `.get("city").map(str::to_string)`.

**Acceptance test (in-memory behaviour):** after `set("a","1")` and `set("a","2")`, `get("a")` is `Some("2")`; `delete("a")` returns `true` once and `false` the second time; `set("", "v")` fails with `EmptyKey`.

## 5. Milestone 3 — replay the log (and survive a torn write)

`open` reads the file (a missing file means an empty store, not an error), parses each line, and applies it to a fresh map: `set` inserts, `del` removes. Two failure situations need different treatment:

| Situation | What it means | What to do |
|---|---|---|
| A bad line in the **middle** | the file was edited or damaged | return `Corrupt { line, reason }` (1-based line number) |
| A bad line at the **end**, with no trailing newline | the program died while appending (**torn write**) | drop it, cut the file back to the last newline, carry on |

Every complete record ends with `\n`, so the rule is simple: only the text up to the last newline counts. `text.rfind('\n')` finds the cut point, and `File::set_len` truncates the file. Without the truncation, the next append would glue a new record onto the half-written one.

```rust
let complete_len = text.rfind('\n').map_or(0, |i| i + 1);
for (i, line) in text[..complete_len].lines().enumerate() {
    match parse_line(line).map_err(|reason| KvError::Corrupt { line: i + 1, reason })? {
        Entry::Set(k, v) => { map.insert(k, v); }
        Entry::Del(k)    => { map.remove(&k); }
    }
}
```

**A write can also fail while the program keeps running,** for example because the disk is full. Then nobody calls `open`, and the next `set` would glue its record to the half line. That makes a bad line in the **middle**, and the store can't be opened any more. So the store repairs the log itself:

```rust
fn append(&mut self, line: &str) -> Result<(), KvError> {
    let old_len = self.log.metadata()?.len();
    if let Err(e) = self.log.write_all(line.as_bytes()) {
        self.log.set_len(old_len)?;
        return Err(e.into());
    }
    self.entries += 1;
    Ok(())
}
```

`set` and `delete` build the whole line with `format!` and pass it on. Don't use `writeln!` directly on a `File`: it writes every part of the line on its own (five small writes for one `set`), and each one can fail. If `set_len` fails too, the half line stays. A real database then refuses all further writes until it's opened again.

**Acceptance tests:**
- file `"set\ta\t1\nset\tb\t2\nset\tc\t"` (last line unfinished): `get("a")` is `Some("1")`, `get("c")` is `None`, and after `set("d","4")` the file is exactly `"set\ta\t1\nset\tb\t2\nset\td\t4\n"`.
- file `"set\ta\t1\nbogus\nset\tb\t2\n"`: `open` returns `Corrupt` with `line == 2`.
- values containing newlines and tabs survive closing and reopening the store, and `log_entries()` counts all four lines written.
- a `set` that fails halfway returns an error and changes neither the map nor the file; the next `set` works, and the store opens again. To get a real error, run the test in a process with a limit on the file size (`ulimit -f`); the reference crate shows how.

**What just happened (design note):** crash safety comes from the *order* of operations and the *format*. A record is either completely on disk (ends with a newline) or recognisably incomplete; replay can tell which. Real databases add a checksum per record to catch partial writes that happen to end with a newline, and call `fsync` to force data to the physical disk (stretch goal 2).

## 6. Milestone 4 — an error type by hand

```rust
#[derive(Debug)]
pub enum KvError {
    Io(io::Error),
    Corrupt { line: usize, reason: String },
    EmptyKey,
    Usage(String),
}

impl fmt::Display for KvError { /* one message per variant */ }

impl std::error::Error for KvError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self { KvError::Io(e) => Some(e), _ => None }
    }
}

impl From<io::Error> for KvError {
    fn from(e: io::Error) -> Self { KvError::Io(e) }
}
```

Three small impls, about thirty lines: this is what `#[derive(thiserror::Error)]` generated for you in [project 01](01_cli_tool.md). The `From` impl is what makes `?` work on every `io::Result` inside a function that returns `Result<_, KvError>`: `?` calls `From::from` on the error before returning it.

## 7. Milestone 5 — compaction

After many updates the log holds mostly obsolete lines. `compact` rewrites it with one `set` line per live key, **safely**: write `<file>.tmp`, `sync_all` it, then `fs::rename` it over the old log (the same write-then-rename trick as in the [Python to-do project](../../01-python/05-projects/01_cli_todo_app.ipynb)). Reopen the append handle afterwards, because the old handle points at the replaced file.

**Acceptance test:** set `counter` 50 times, set and delete `other`: `log_entries()` is 52. After `compact()` it is 1; the data is intact, a following `set` works, and a reopened store has the keys `["after", "counter"]` with `counter == "49"`.

## 8. Milestone 6 — the command line

`main` is about twenty lines: collect `std::env::args()`, split the file name from the command words, parse them with a function that returns a `Command` enum, open the store, execute, translate errors to exit code 2. Matching on a slice pattern keeps the parser short:

```rust
match rest.as_slice() {
    ["set", k, v] => Ok(Command::Set(k.to_string(), v.to_string())),
    ["get", k]    => Ok(Command::Get(k.to_string())),
    ["list"]      => Ok(Command::List),
    _             => Err(usage()),
}
```

A real session (each line is a separate process):

```text
$ kv d.log set city Chennai      [exit 0]
$ kv d.log set city Pune         [exit 0]
$ kv d.log set lang Rust         [exit 0]
$ kv d.log get city
Pune                             [exit 0]
$ kv d.log get nope              [exit 1]
$ kv d.log del lang              [exit 0]
$ kv d.log stats
keys: 1, log lines: 4            [exit 0]
$ kv d.log compact               [exit 0]
$ kv d.log stats
keys: 1, log lines: 1            [exit 0]
$ kv d.log bogus
error: usage: kv <FILE> set KEY VALUE | get KEY | del KEY | list | compact | stats   [exit 2]
```

**What just happened:** `stats` before compaction says 4 log lines (two `set city`, `set lang`, `del lang`) for one live key; after `compact` the log has 1 line. Each command opened the file, replayed it, did one thing and exited; the file is the program's only memory between runs.

## Acceptance checklist

The reference crate has 15 tests (`cargo test -p kv_store`, from `09-rust/code`):

| Test | Proves |
|---|---|
| `escape_round_trips` | escaping is reversible, bad input gives `None` |
| `set_get_delete_in_memory`, `empty_key_is_rejected` | milestone 2 |
| `data_survives_reopening` | replay rebuilds the state, escapes survive |
| `torn_last_line_is_dropped_and_file_repaired`, `corrupt_middle_line_is_an_error_with_line_number` | the two recovery rules |
| `failed_write_leaves_no_half_line` (Linux and macOS) | a write that fails halfway damages nothing |
| `compact_shrinks_the_log_and_keeps_data` | compaction |
| `parse_command_accepts_and_rejects` | command parsing |
| `state_persists_between_processes`, `delete_then_get`, `missing_key_exits_one_and_prints_nothing` | binary: persistence and exit codes |
| `list_is_sorted_and_stats_and_compact_work`, `bad_usage_exits_two`, `log_file_is_human_readable` | binary: the remaining commands and the file format |

Unit tests use `std::env::temp_dir()` with a name containing the process id and delete their files in a `Drop` guard; no test writes inside the repository.

## From Python

| Python | Rust |
|---|---|
| `dict` plus `open(path, "a")`, `json.dumps` per record | `HashMap<String, String>` plus `OpenOptions::new().append(true)`; a hand-made line format |
| `d.get(k)` returns the value (a reference you may keep for ever) | `map.get(k)` returns `Option<&String>` tied to the map's lifetime; you cannot keep it across a mutation |
| `class KvError(Exception)`, `raise`, `except` | an `enum` of failures, `Result`, `?` |
| `with open(...) as f:` closes the file | the `File` closes when it is dropped (RAII); no `with` needed |
| `os.replace(tmp, path)` | `fs::rename(tmp, path)`; same atomic rename on the same file system |
| `shelve` / `sqlite3` give persistence for free | here you build the persistence yourself, which is the point |

The mental-model shift: Python's dictionary values are shared references that the garbage collector keeps alive, so "get, then mutate" is always legal. In Rust, ownership decides who may change what and when; the E0502 error above is the compiler asking you to say whether you want a copy or a short-lived borrow.

## Visualize it

```mermaid
flowchart TD
    A["Log has 4 lines: set city Chennai, set city Pune, set lang Rust, del lang"] --> B["Replay line 1: city = Chennai"]
    B --> C["Replay line 2: city = Pune"]
    C --> D["Replay line 3: lang = Rust"]
    D --> E["Replay line 4: lang removed"]
    E --> F["Map holds one key: city = Pune"]
    F --> G["compact writes one line: set city Pune"]
```

**Reading the diagram:** replay is a left-to-right fold over the history, and later lines win. The map is always *derivable* from the log, which is why the log is the source of truth and the map is only a cache. Compaction keeps the result of the fold and throws away the history that produced it.

## Stretch goals

1. **A TCP front end.** After project 03 (the concurrent line server), put a server in front of `Store` so several clients can share one store.
2. **Durability.** Call `File::sync_data` after each append (and measure the slowdown): what does a write survive that a plain `write` does not (power loss, not just a process crash)?
3. **A checksum per record**, so a torn write that happens to end in `\n` is detected.
4. **Automatic compaction** when `log_entries()` exceeds three times `len()`.
5. **Byte offsets (Bitcask style).** Keep only `key -> (offset, length)` in memory and read values from the file on `get`. What now limits the data size: RAM or disk?
6. **Binary-safe values**: store bytes (`Vec<u8>`) with a length prefix instead of escaped text.

## Common mistakes

- **Updating memory before the log.** If the write fails, memory and disk disagree. Log first, memory second.
- **Forgetting to escape.** A value with a newline splits one record into two and corrupts the file; test with awkward values.
- **Escaping in the wrong order when reversing.** Handle the backslash as an escape *introducer* while walking forwards; naive `replace` chains turn `\\n` into a newline.
- **Treating a torn last line as corruption** (refusing to start after any crash), or the opposite, **ignoring bad middle lines** (silently losing data). The two cases need different rules.
- **Truncating nothing after a torn or failed write.** The next append is glued to the half line and the log is permanently damaged.
- **Compacting by overwriting the log in place.** A crash during the rewrite loses everything. Write a temporary file and rename.
- **Keeping the old file handle after `rename`.** It still points at the replaced file; later appends go to a file nobody can see. Reopen.
- **Holding a `&str` from `get` across a `set`.** The compiler stops this (E0502); copy the value if you need it later.

## Interview corner

**Q1. Why is an append-only log a good storage format?**

<details><summary>Answer</summary>

Appending is sequential I/O (fast on disks and SSDs), never overwrites existing data (so a crash cannot damage old records), and the file is a complete history you can replay, audit or ship to another machine (replication). The price is that old values pile up, so you need compaction.
</details>

**Q2. What is a torn write and how do you handle it?**

<details><summary>Answer</summary>

A write interrupted part-way, for example by a crash or power loss, which leaves a partial record at the end of the file. Make records self-delimiting (a trailing newline, a length prefix, or a checksum), and on startup discard and truncate anything after the last complete record. A checksum also catches a torn record that looks complete.
</details>

**Q3. Why does `Store::get` return `Option<&str>` instead of `Option<String>`?**

<details><summary>Answer</summary>

Returning a borrow avoids copying the value for every lookup. The cost is that the caller cannot mutate the store while it holds that reference; the borrow checker enforces this. If the caller needs the value longer, it calls `.to_string()` explicitly.
</details>

**Q4. How do you make compaction crash-safe?**

<details><summary>Answer</summary>

Write the compacted data to a temporary file in the same directory, flush it to disk (`sync_all`), then atomically `rename` it over the old file. A reader or a restart sees either the whole old log or the whole new one, never a mixture. Renames across file systems are not atomic, which is why the temporary file must be next to the target.
</details>

**Q5. What are the limits of this design?**

<details><summary>Answer</summary>

All keys and values must fit in memory; startup time grows with the log length (replay); a single process owns the file (no locking against a second writer); and there is no checksum or `fsync` by default. Bitcask keeps only offsets in memory and adds hint files for faster startup; LSM-tree engines add sorted files and merging so data may exceed RAM.
</details>

## Exercises

### Exercise 1 — a `keys_with_prefix` method (easy)

Return the sorted keys that start with a given prefix. Which standard method on `str` helps?

<details><summary>Solution</summary>

```rust
pub fn keys_with_prefix(&self, prefix: &str) -> Vec<&str> {
    let mut keys: Vec<&str> = self.map.keys()
        .map(String::as_str)
        .filter(|k| k.starts_with(prefix))
        .collect();
    keys.sort_unstable();
    keys
}
```

Test with keys `user:1`, `user:2`, `post:1` and prefix `user:`: the result has two keys.
</details>

### Exercise 2 — a `count` command (easy)

Add `kv FILE count` that prints the number of live keys. Which three places change?

<details><summary>Solution</summary>

Add `Count` to the `Command` enum, a `["count"] => Ok(Command::Count)` arm to `parse_command`, and `Command::Count => writeln!(out, "{}", store.len())?` to `execute`. The compiler points you at `execute` because the `match` must be exhaustive.
</details>

### Exercise 3 — automatic compaction (medium)

After every `set` or `delete`, compact when `log_entries() > 3 * len() + 10`. Why the `+ 10`?

<details><summary>Solution</summary>

Call a private `maybe_compact` at the end of `set` and `delete`. The constant stops a tiny store (one key, four lines) from compacting on every command. Test: 100 `set` calls on one key leave far fewer than 100 log lines, and the value is correct after reopening.
</details>

### Exercise 4 — a checksum per record (hard)

Append a hexadecimal checksum field to each line (for example a simple sum of the bytes modulo 65536, or FNV-1a) and verify it during replay. A wrong checksum at the end is a torn write; in the middle it is `Corrupt`.

<details><summary>Solution</summary>

Compute the checksum over the escaped payload and write `set\tkey\tvalue\tCHECK`. In `parse_line`, split off the last field, recompute, compare. In `open`, if the **last** complete line fails the check, treat it as torn (drop and truncate); any earlier failure is `Corrupt`. FNV-1a is five lines of code and needs no crate. Test by flipping one character in a middle line and in the last line.
</details>

## Recap

- A log plus an in-memory map gives a simple, fast, durable store; the log is the truth, the map a cache.
- Escape separators so every record is exactly one line.
- Write the log before updating memory.
- A torn last line is dropped and truncated; a bad middle line is an error.
- Write each record with one `write_all`, and cut the file back if it fails.
- Rewrite files by writing a temporary file and renaming it.
- `get` returns a borrow; the borrow checker prevents using it across a mutation.
- A hand-written error type is `Display` + `Error` + `From`; `?` uses `From`.

## Go deeper

- [Bitcask: a log-structured hash table for fast key/value data](https://riak.com/assets/bitcask-intro.pdf) — the short design paper this project resembles.
- [Designing Data-Intensive Applications, chapter 3](https://dataintensive.net/) — storage engines, logs and LSM-trees explained (book site).
- [PingCAP talent plan: Rust key-value store (PNA)](https://github.com/pingcap/talent-plan/tree/master/courses/rust) — a full course that grows this exact project into a networked, concurrent database.
- [The Book, chapter 9: error handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html) — `Result`, `?` and the `From` conversion.
- [`std::fs::rename`](https://doc.rust-lang.org/std/fs/fn.rename.html) — the platform notes on atomicity.
- [`std::fs::File::sync_all`](https://doc.rust-lang.org/std/fs/struct.File.html#method.sync_all) — what flushing to disk really promises.

**Next:** [Project 03 — A concurrent line server with Tokio: shared state, many clients, clean shutdown](03_concurrent_server_or_scraper.md).
