# CLI tool — the search tool from the Rust track, now in Go

**13 · Go › Projects · Lesson 01** · ~120 min · Level: Core · Prerequisites: [Errors, defer and panic](../01-basics/08_errors_defer_and_panic.md), [Closures and iterators](../02-intermediate/02_closures_and_iterators.md), [Select, context and concurrency patterns](../02-intermediate/04_select_context_and_concurrency_patterns.md), [Testing, benchmarks and fuzzing](../02-intermediate/06_testing_benchmarks_and_fuzzing.md), [I/O, files, JSON and time](../02-intermediate/07_io_files_json_and_time.md) · updated: 2026-12-31

> **This is a project.** Build the tool yourself, one milestone after the other, in a folder of your own (`go mod init example.com/mygrep`). The finished version is in [`code/projects/p01_cli_tool`](../code/projects/p01_cli_tool/). Look at it when a milestone is done, or when you've been stuck for a while.
> **Run it** (from `13-go/code`): `go run ./projects/p01... grep -i -n rust ./projects/p01_cli_tool/testdata/poem.txt` · **its tests:** `go test ./projects/p01...`
> **Go version used for all output and error messages:** go1.27.5, December 2026. Only the standard library is used.

## What you'll learn

- Build a command-line program with `flag`, and work around the two things that `flag` can't do.
- Search files of any size with constant memory, and return results through an iterator.
- Avoid the buffer trap: matches that are right in the test and wrong in large files.
- Report errors with a useful message, on the right stream, with the right exit code.
- Test the whole program with files in `testdata`, and as a real process.
- Search several files at the same time without changing the order of the output.

## Big picture

You've built this tool before: [project 01 of the Rust track](../../09-rust/04-projects/01_cli_tool.md) is a small `grep` plus a small `wc`. This version has the same options, the same output and the same exit codes. Open both next to each other. You know the problem already, so everything that looks different is about the language.

Think of a ticket machine. The front has buttons and a display, the mechanism inside does the work. You test the mechanism by calling it, and the front by pressing a few buttons. The two should know as little as possible about each other.

| | Rust version | Go version |
|---|---|---|
| parse the command line | `clap` | `flag` and 20 lines of our own |
| error types | `thiserror`, `anyhow` | `fmt.Errorf` with `%w`, one small type |
| packages from outside | 3 | 0 |
| reads a file | completely, then searches | line by line |
| selected lines | borrowed from the text (`&str`) | copied (`string`) |
| structure | library and binary | one package |

```mermaid
flowchart LR
    M["main<br/>os.Exit"] --> R["run<br/>errors, exit code"]
    R --> P["parseGrep<br/>flags"]
    R --> G["grep, wc<br/>files, output"]
    G --> S["Search, Count<br/>work on any io.Reader"]
```

## 1. The requirements

```text sample
grep_lite grep [OPTIONS] PATTERN FILE...
grep_lite wc FILE...
```

| Option of `grep` | Meaning |
|---|---|
| `-i`, `--ignore-case` | upper and lower case are the same |
| `-n`, `--line-numbers` | print the line number before each line |
| `-c`, `--count` | print only the number of selected lines per file |
| `-v`, `--invert` | select the lines **without** the pattern |
| `-w`, `--workers N` | search up to N files at the same time (new, not in the Rust version) |

- The pattern is plain text, not a regular expression. An empty pattern is an error.
- With several files, each line starts with `FILE:`.
- Exit code **0**: something was found, or `wc` ran. **1**: nothing was found. **2**: an error.
- Errors go to standard error, results to standard output.

In Rust, you split the program into `lib.rs` and `main.rs`, because the tests in `tests/` can't call functions of a binary. In Go, a test in `package main` can call everything in `package main`. So one folder with four files is enough: `main.go` (command line), `commands.go` (files and output), `search.go` (the logic), and the tests.

## 2. Milestone 1: search a reader

```go
func Search(r io.Reader, pattern string, opts SearchOptions) iter.Seq2[Match, error] {
	return func(yield func(Match, error) bool) {
		needle := []byte(pattern)
		if opts.IgnoreCase {
			needle = bytes.ToLower(needle)
		}
		sc := bufio.NewScanner(r)
		sc.Buffer(nil, math.MaxInt) // no limit for the length of a line
		for n := 1; sc.Scan(); n++ {
			line := sc.Bytes() // valid only until the next Scan
			hay := line
			if opts.IgnoreCase {
				hay = bytes.ToLower(line)
			}
			if bytes.Contains(hay, needle) == opts.Invert {
				continue
			}
			if !yield(Match{n, string(line)}, nil) { // the conversion copies the line
				return
			}
		}
		if err := sc.Err(); err != nil {
			yield(Match{}, err)
		}
	}
}
```

**What just happened:** `Search` takes an `io.Reader`, so a test passes a string and the program passes a file. It returns an iterator and not a list. The file is read while the caller asks for matches, and if the caller stops after the first one, the rest is never read. Reading can fail in the middle, so each round yields a match **and** an error, and the caller has to look at both.

Without `sc.Buffer`, the scanner gives up at the first line longer than 64 KB ([lesson 07](../02-intermediate/07_io_files_json_and_time.md)).

**Why a copy?** A first version stored `sc.Bytes()` in the match. That saves one allocation per match. I collected all matches in a slice and printed the first one, once with 10 lines and once with 10,000:

```console
   10 lines, match 1: 1 "line 1"
10000 lines, match 1: 1 "line 9"
```

The scanner reuses its buffer. With 10 lines, everything fits into the buffer and the test passes. With 10,000 lines, the old matches point at memory that now holds other text. Neither `go vet` nor the race detector says a word. In Rust, the same mistake is a compile error, because a `Match<'a>` can't live longer than the text it borrows from. In Go you need a **rule** (copy what you want to keep) and a **test with enough data**. The test is `TestSearchMatchesStayValid`.

**Acceptance tests:** on the text `"Rust is fast\npython is friendly\nRUST and Python\n"`, `is` selects lines 1 and 2, `rust` with `IgnoreCase` lines 1 and 3, and `is` with `Invert` line 3. A line of 1 MB is found. Stopping after the first match reads less than 10,000 bytes.

## 3. Milestone 2: count like `wc`

```go
func Count(r io.Reader) (Counts, error) {
	var c Counts
	br := bufio.NewReader(r)
	inWord := false
	last := '\n'
	for {
		char, size, err := br.ReadRune()
		if err == io.EOF {
			if last != '\n' {
				c.Lines++
			}
			return c, nil
		}
		// ...
		c.Bytes += size
		if char == '\n' {
			c.Lines++
		}
		space := unicode.IsSpace(char)
		if !space && !inWord {
			c.Words++
		}
		inWord = !space
		last = char
	}
}
```

**What just happened:** one pass, three counters. A word begins where a non-space follows a space. `ReadRune` takes care of characters with several bytes, even if the file system delivers only half of one. For broken UTF-8 it returns a replacement character with size 1, so the number of bytes stays right.

The Rust version is shorter: `text.lines().count()`, `text.split_whitespace().count()`, `text.len()`. The price is that the whole text must be in memory.

**Acceptance tests:** `"one two\nthree\n"` has 2 lines, 3 words, 14 bytes. `"héllo wörld"` has 1 line, 2 words, 13 bytes. The empty text has zeros everywhere.

## 4. Milestone 3: the command line

`clap` builds the parser from a struct. `flag` is simpler. You register variables, and two names may write to the same one:

```go
var o GrepOptions
fs := flag.NewFlagSet("grep", flag.ContinueOnError)
fs.SetOutput(io.Discard) // run prints the error and the help text
for _, name := range []string{"i", "ignore-case"} {
	fs.BoolVar(&o.IgnoreCase, name, false, "")
}
```

`ContinueOnError` makes `Parse` return an error. The default `ExitOnError` would end the program inside the library, and no test could check that. One dash or two makes no difference to `flag`: `-ignore-case` works too.

**The first gap:** `flag` stops at the first word that isn't a flag. In `grep an poem.txt -n`, the `-n` would be a file name. `clap` accepts flags anywhere, and so do we:

```go
func parseMixed(fs *flag.FlagSet, args []string) (words []string, err error) {
	for {
		if err := fs.Parse(args); err != nil {
			return nil, err
		}
		rest := fs.Args()
		if used := len(args) - len(rest); used > 0 && args[used-1] == "--" {
			return append(words, rest...), nil // after "--" nothing is a flag
		}
		if len(rest) == 0 {
			return words, nil
		}
		words = append(words, rest[0])
		args = rest[1:]
	}
}
```

**What just happened:** parse, take one ordinary word, parse the rest again. The special case is `--`, which means "no more flags" in nearly every Unix tool. It lets you search for text that starts with a dash: `grep_lite grep -- -n notes.txt`.

**The second gap:** `-in` as short form of `-i -n`. `flag` looks for a flag called `in` and reports an error. Exercise 2 closes this gap. If your tool has many commands and options, take a package such as [cobra](https://github.com/spf13/cobra). For five options, `flag` is enough.

**Acceptance tests:** options work before, between and after the file names. `grep poem.txt` (no file), `-z` (unknown) and `-w 0` give an error, the help text and exit code 2.

## 5. Milestone 4: files, errors and output

`grepFile` opens a file, loops over `Search` and prints. The interesting part is the error. The obvious line is this:

```go sketch
return fmt.Errorf("cannot read %s: %w", path, err)
```

```console
error: cannot read missing.txt: open missing.txt: no such file or directory
```

The path stands there twice, because the errors of package `os` are of type `*fs.PathError` and contain the operation and the path already. The Rust project had the same problem with its cause. The solution is to take out the inner reason:

```go
func readError(path string, err error) error {
	if e, ok := errors.AsType[*fs.PathError](err); ok {
		err = e.Err
	}
	return fmt.Errorf("cannot read %s: %w", path, err)
}
```

```console
$ grep_lite grep x missing.txt
error: cannot read missing.txt: no such file or directory
```

`errors.Is(err, fs.ErrNotExist)` still works, because the reason is wrapped with `%w`.

**Acceptance tests:** the message names the path exactly once. `grep an fruit.txt missing.txt` prints the matches of `fruit.txt` first and then the error.

## 6. Milestone 5: `main` and the exit code

```go
func main() {
	os.Exit(run(os.Args[1:], os.Stdout, os.Stderr))
}
```

Everything else is in `run`, which gets its surroundings as parameters:

```go
func run(args []string, stdout, stderr io.Writer) int {
	out := bufio.NewWriter(stdout)
	code, err := dispatch(args, out)
	// Flush also after an error: the results of the files before it are still good.
	if flushErr := out.Flush(); err == nil && flushErr != nil {
		err = fmt.Errorf("cannot write output: %w", flushErr)
	}
	if err != nil {
		fmt.Fprintln(stderr, "error:", err)
		if _, ok := errors.AsType[usageError](err); ok {
			fmt.Fprint(stderr, "\n", usage)
		}
		return 2
	}
	return code
}
```

**What just happened:** `os.Exit` ends the program at once, **without running any `defer`**. So it stands in `main` alone, where there's nothing left to clean up. The buffer saves a system call per line, and in return you must flush it, also after an error. `usageError` is a type of its own, because only a wrong command line should be followed by the help text.

```console
$ grep_lite grep -i -n rust poem.txt
1:Rust is fast
3:RUST and Python
$ grep_lite wc poem.txt short.txt
      3       9      48 poem.txt
      2       3      13 short.txt
      5      12      61 total
$ grep_lite grep zzz poem.txt; echo $?
1
```

Build the program before you check exit codes (`go build -o grep_lite .`). `go run` prints `exit status 2` and itself always ends with 1 when your program fails.

**A pipe that closes early.** `head -1` ends after one line, and the tool still wants to write 200,000 more. Three programs, three endings (`PIPESTATUS` shows the exit codes of all parts):

```console
$ ./grep_lite_rust grep 1 nums.txt | head -1; echo "${PIPESTATUS[*]}"
1
error: cannot write output: Broken pipe (os error 32): Broken pipe (os error 32)
2 0
$ ./grep_lite grep 1 nums.txt | head -1; echo "${PIPESTATUS[*]}"
1
141 0
$ /usr/bin/grep 1 nums.txt | head -1; echo "${PIPESTATUS[*]}"
1
141 0
```

**What just happened:** Rust programs ignore the signal `SIGPIPE` and get an error from the write. A Go program that writes to a broken pipe on standard output is ended by the signal, like the classic tools (141 is 128 + 13, the number of the signal). For a command-line tool this is what you want. For every other file or socket, Go returns an ordinary error. The [documentation of os/signal](https://pkg.go.dev/os/signal#hdr-SIGPIPE) has the rules.

## 7. Milestone 6: tests with files and with a real process

Because `run` takes words and writers, one table covers the whole program. Its files lie in `testdata`, a folder that the Go tools ignore:

```go
{args: "grep -c -v an fruit.txt", out: "2\n"},
{args: "grep an poem.txt fruit.txt", out: "poem.txt:RUST and Python\nfruit.txt:banana\n"},
// ...
{args: "grep an fruit.txt missing.txt", out: "fruit.txt:banana\n", err: "error: cannot read missing.txt: ", code: 2},
```

`t.Chdir("testdata")` (since Go 1.24) changes the folder for one test and changes it back afterwards.

Only one thing is left that `run` can't show: that `main` passes the code on to the system. Cargo hands your tests the path of the binary. In Go there's a trick: the test program starts **itself**, and an environment variable tells it to play the tool.

```go
func TestMain(m *testing.M) {
	if os.Getenv("GREP_LITE_CHILD") == "1" {
		main() // ends with os.Exit
	}
	os.Exit(m.Run())
}
```

```go
cmd := exec.CommandContext(t.Context(), program, "grep", tc.pattern, tc.file)
cmd.Env = append(os.Environ(), "GREP_LITE_CHILD=1")
out, err := cmd.Output()
```

**What just happened:** if a package has a `TestMain`, `go test` calls it instead of starting the tests directly. `program` is the path from `os.Executable()`. No build step, no leftover binary. The tests of the standard library use the same trick.

## 8. Extra milestone: several files at the same time

Search 12 files with 4 goroutines, but print the results in the order of the command line, as if there were only one. A plain worker pool delivers them in the order in which they finish. The answer is a **queue of channels**, one channel per file:

```go
// The queue holds one channel per file, in the order of the files.
queue := make(chan chan *result, o.Workers-1)
wg.Go(func() {
	defer close(queue)
	for _, path := range o.Files {
		answer := make(chan *result, 1) // room for the result, so no goroutine gets stuck
		select {
		case queue <- answer: // waits while o.Workers results are open
		case <-ctx.Done():
			return
		}
		wg.Go(func() {
			var r result
			r.selected, r.err = grepFile(&r.text, path, o)
			answer <- &r
		})
	}
})
```

```go
for answer := range queue {
	r := <-answer // the next file in order, even if a later one is ready
```

```mermaid
sequenceDiagram
    participant S as starter
    participant Q as queue
    participant P as printer
    S->>Q: channel of file 1
    S->>Q: channel of file 2
    Note over S: starts one goroutine per file
    P->>Q: take the channel of file 1
    Note over P: waits for file 1, file 2 is ready already
    P->>P: print file 1
    P->>Q: take the channel of file 2
    P->>P: print file 2 at once
```

**What just happened:** the printer takes the channels in order and waits at each one until that file is done. The capacity of the queue is the limit. With N workers, N − 1 channels lie in the queue and the printer holds one, so at most N files are open or waiting to be printed. That limits the memory too, because each result is kept in a buffer until its turn. After an error, `cancel` stops the starter, and `wg.Wait` makes sure that no goroutine survives the function.

Is it worth it? 12 files with about 60 MB in total, on the author's machine (12 logical cores, 31 December 2026, median of 6 runs of `BenchmarkWorkers`):

| Workers | 1 | 2 | 4 | 8 |
|---|---|---|---|---|
| Time | 34 ms | 24 ms | 21 ms | 18 ms |

Eight workers are not even twice as fast as one. The search itself is quick, the files were already in the memory of the operating system, and the machine was busy with other work. Repeat it on yours: `go test ./projects/p01... -run '^$' -bench Workers`. The default stays at 1.

**Acceptance tests:** 2, 3, 8 and 50 workers give exactly the same bytes as one. If the second file is missing, only the first result appears. All of it passes with `-race`.

## 9. Compare the two programs

I started both programs with 3,000 random command lines on 40 random files, and compared standard output and exit code. There were 89 differences, all with `-i` and the Greek letter Σ. Rust turns it into `ς` at the end of a word and into `σ` elsewhere, as Greek spelling wants. Go converts each character on its own and always takes `σ`. Without that letter, a second run had no difference.

More differences appear when you look for them:

| | Rust | Go |
|---|---|---|
| peak memory for a file of 285 MiB | 288 MiB | 13 MiB |
| file that isn't UTF-8 | error, exit code 2 | searched as bytes |
| reason in an error message | `No such file or directory (os error 2)` | `no such file or directory` |
| `-in` | works | exercise 2 |

The memory has nothing to do with the language. The Rust version uses `read_to_string`, and its first stretch goal is to change that. The second line does come from the languages: a Rust `String` is always valid UTF-8, a Go `string` is any sequence of bytes ([Strings, runes and bytes](../01-basics/05_strings_runes_and_bytes.md)).

## Acceptance checklist

| Test | Shows |
|---|---|
| `TestSearch`, `TestSearchLongLine`, `TestSearchStopsReading`, `TestSearchReadError` | milestone 1 |
| `TestSearchMatchesStayValid` | no match points into the buffer of the scanner |
| `TestCount` | milestone 2, even if each read delivers a single byte |
| `TestRun`, `TestEmptyPattern` | milestones 3 to 5: 23 command lines with stdout, stderr and exit code |
| `TestErrorNamesThePathOnce`, `TestWriteError` | milestones 4 and 5 |
| `TestRealProgram` | milestone 6: the exit codes that the shell sees |
| `TestWorkersGiveTheSameOutput`, `TestWorkersStopAtTheFirstError` | the extra milestone |

## From Python and Rust

| | Python | Rust | Go |
|---|---|---|---|
| command line | `argparse` | `clap` (a crate) | `flag` |
| lines of a file | `for line in f` | `BufReader::lines()` | `bufio.Scanner` |
| results one by one | generator with `yield` | `impl Iterator` | `iter.Seq2[Match, error]` |
| end with a code | `sys.exit(2)` | `ExitCode::from(2)` | `os.Exit(2)` |
| capture the output in a test | `capsys` | `W: Write` and a `Vec<u8>` | `io.Writer` and a `bytes.Buffer` |
| run the real program | `subprocess.run` | `env!("CARGO_BIN_EXE_…")` | `os.Executable()` and `TestMain` |
| input files for tests | fixtures, `tmp_path` | folder in `tests/` | `testdata`, `t.TempDir()` |
| what you hand out | script plus Python | one binary | one binary, also built for other systems |

**The shift from Python.** In Python, `sys.exit` raises an exception, so `finally` blocks and `with` still do their work. `os.Exit` stops at once. That's why a Go program has a `run` function that returns, and a `main` with one line. And a Python line that you put into a list is safe for ever, while in Go you have to ask whether a `[]byte` belongs to you.

**The shift from Rust.** The compiler checked the lifetime of each match, `clap` checked the types of the options, and `?` passed errors on. In Go you write a bit more and check less at compile time. In return, there are no lifetimes, no crates and no split into library and binary. The type `iter.Seq2[Match, error]` doesn't force anybody to look at the error. A review has to notice that.

## Visualize it

What the shell gets from one run:

```mermaid
flowchart LR
    P["grep_lite grep an fruit.txt missing.txt"] --> O["standard output<br/>fruit.txt:banana"]
    P --> E["standard error<br/>cannot read missing.txt"]
    P --> X{"exit code"}
    X -- "0" --> A["found"]
    X -- "1" --> B["nothing found"]
    X -- "2" --> C["error"]
```

**Reading the diagram:** a script can send the results into a file and still show the errors to a person. And `if grep_lite grep …; then` works, because only 0 counts as success. In this run the code is 2, although a line was found, because the answer isn't complete. A tool that prints the right text with the wrong code breaks every script that uses it.

## Common mistakes

- **Keeping `sc.Bytes()`.** The scanner overwrites it. → `sc.Text()` or `string(line)` for everything that you keep.
- **Forgetting `sc.Err()`.** A read error looks like the end of the file. → Check it after the loop.
- **`os.Exit` or `log.Fatal` in the middle of the program.** Deferred functions don't run, and the output buffer is lost. → Return an error, exit only in `main`.
- **Forgetting `Flush`,** or flushing only when all went well. → Flush in one place, and check the error.
- **Printing errors to standard output.** They end up in the next program of the pipe. → `os.Stderr`.
- **Tests only with small inputs.** The buffer trap needs more than one buffer. → One test with a few thousand lines.
- **Checking exit codes with `go run`.** You see 1 instead of 2. → `go build` first.
- **One goroutine per file without a limit.** 50,000 files need 50,000 open files, and the system refuses. → A limit, as in the extra milestone.

## Interview corner

**Q1. How do you structure a command-line program in Go so that you can test it?**

<details><summary>Answer</summary>

`main` has one line: `os.Exit(run(os.Args[1:], os.Stdout, os.Stderr))`. `run` gets the arguments and the writers as parameters and returns the exit code. Tests call it with a `bytes.Buffer`. The logic below takes `io.Reader` and `io.Writer` and knows nothing about files or the terminal. One more test starts the real process, to check the exit code.
</details>

**Q2. What happens to deferred functions when a program calls `os.Exit`?**

<details><summary>Answer</summary>

They don't run. The process ends immediately, so buffers aren't flushed and temporary files stay. `log.Fatal` calls `os.Exit(1)`, so it has the same effect. A panic, in contrast, does run the deferred functions of its goroutine.
</details>

**Q3. `bufio.Scanner` or `bufio.Reader`?**

<details><summary>Answer</summary>

`Scanner` is comfortable for lines and words, but by default it stops at tokens over 64 KB with `ErrTooLong`, and `Bytes()` is only valid until the next `Scan`. `Buffer` raises the limit. `bufio.Reader` has `ReadString`, `ReadRune` and `ReadByte`, needs more code, and is the better choice if you must know whether the last line ended with a newline.
</details>

**Q4. How do you process items in parallel and keep the order of the results?**

<details><summary>Answer</summary>

If all results fit into memory, give each goroutine its own index in a slice and wait for all. For a stream, use a queue of channels: for each item, put a channel with capacity 1 into a queue and start a goroutine that sends its result there. The consumer takes the channels in order. The capacity of the queue limits both the goroutines and the finished results. The disadvantage: one slow item at the front holds everything up.
</details>

**Q5. Why does `yourtool | head -1` often end with exit code 141, and is that a bug?**

<details><summary>Answer</summary>

`head` closes the pipe after one line. The next write triggers `SIGPIPE`, and the signal ends the program: 128 + 13 = 141. For a command-line tool that's normal, because nobody wants the rest. Go keeps this behavior for standard output and standard error, and returns an ordinary error (`EPIPE`) for all other files and sockets.
</details>

## Exercises

Work in your own copy, and start each exercise with a new line in the test table.

### Exercise 1 — stop early (easy)

Add `-m N`: print at most N lines per file. `grep -m 1 an fruit.txt poem.txt` prints one line for each file. How much of a large file do you read?

<details><summary>Solution</summary>

A field `MaxCount int` in `GrepOptions`, one more line in `parseGrep`, and at the end of the loop in `grepFile`:

```go sketch
fs.IntVar(&o.MaxCount, "m", 0, "")
```

```go sketch
	if selected == o.MaxCount {
		break
	}
```

0 means "no limit", because `selected` is at least 1 at this point. The `break` makes `yield` return false, so `Search` returns and the rest of the file isn't read. With a function that returns a slice of all matches, you'd have read everything first.
</details>

### Exercise 2 — `-in` like the real grep (medium)

`-in` should mean `-i -n`. But `-ignore-case`, `-w` with its number, and everything after `--` must stay as they are.

<details><summary>Solution</summary>

Rewrite the arguments before `parseMixed` sees them:

```go sketch
// splitShort turns -in into -i -n, if every letter is a flag without a value.
func splitShort(args []string) []string {
	var out []string
	for i, arg := range args {
		if arg == "--" {
			return append(out, args[i:]...)
		}
		letters, isFlag := strings.CutPrefix(arg, "-")
		if !isFlag || len(letters) < 2 || strings.Trim(letters, "incv") != "" {
			out = append(out, arg)
			continue
		}
		for _, letter := range letters {
			out = append(out, "-"+string(letter))
		}
	}
	return out
}
```

`strings.Trim(letters, "incv")` removes these four letters from both ends. If something is left, it isn't a group of short flags. `--count` stays, because after the first dash comes another dash.
</details>

### Exercise 3 — go on after an error (medium)

The real `grep` reports a missing file, continues with the next one, and ends with exit code 2. Change the loop in `grep`. If the **output** is broken, the program should still stop at once.

<details><summary>Solution</summary>

The loop has to tell the two kinds of errors apart, so `readError` returns a type of its own instead of using `fmt.Errorf`:

```go sketch
type fileError struct {
	Path string
	Err  error
}

func (e *fileError) Error() string { return fmt.Sprintf("cannot read %s: %v", e.Path, e.Err) }
func (e *fileError) Unwrap() error { return e.Err }
```

```go sketch
var failed []error
for _, path := range o.Files {
	n, err := grepFile(out, path, o)
	found = found || n > 0
	if _, ok := errors.AsType[*fileError](err); ok {
		failed = append(failed, err)
		continue
	}
	if err != nil {
		return found, err // the output is broken, going on makes no sense
	}
}
return found, errors.Join(failed...)
```

`errors.Join` returns nil if the list is empty. Its message has one line per error. If you want `error:` before each of them, `run` has to print them one by one. Do the same in `grepParallel`, or the option `-w` changes the behavior.
</details>

### Exercise 4 — regular expressions (hard)

Add `-e`: the pattern is a regular expression. `-i` must work with it, and a wrong expression is a mistake in the command line (exit code 2 with the help text). Rust needs a crate for this, Go has [`regexp`](https://pkg.go.dev/regexp).

<details><summary>Solution</summary>

`Search` shouldn't know both kinds. Give it a function that decides about one line, and build this function once in `parseGrep`, before a file is opened:

```go sketch
// matcher returns the function that decides about one line.
func matcher(pattern string, ignoreCase, isRegexp bool) (func(line []byte) bool, error) {
	if isRegexp {
		if ignoreCase {
			pattern = "(?i)" + pattern
		}
		re, err := regexp.Compile(pattern)
		if err != nil {
			return nil, err
		}
		return re.Match, nil
	}
	needle := []byte(pattern)
	if !ignoreCase {
		return func(line []byte) bool { return bytes.Contains(line, needle) }, nil
	}
	needle = bytes.ToLower(needle)
	return func(line []byte) bool { return bytes.Contains(bytes.ToLower(line), needle) }, nil
}
```

`re.Match` without parentheses is a method value, a function with `re` already in it. Go's engine needs time in proportion to the length of the text, whatever the pattern is. So a user can't stop your program with a nasty expression. The price: no back-references and no look-ahead.
</details>

**More ideas:** read standard input if no file is given · `-C N` for lines of context · search folders with `filepath.WalkDir` · stop with Ctrl+C in the middle of a large file.

## Recap

- `main` calls `run` and exits. `run` takes arguments and writers and returns the exit code.
- Logic works on `io.Reader` and `io.Writer`, so tests need neither files nor a terminal.
- An iterator with an error in each pair reads as much as the caller needs, and no more.
- Copy what you keep from a scanner, and test with more data than one buffer.
- `flag` stops at the first ordinary word and doesn't know `-in`. Both can be repaired with a few lines.
- 0 found, 1 not found, 2 error. Results to standard output, errors to standard error.
- A queue of channels keeps the order of parallel work and limits it at the same time.

## Go deeper

- [Package flag](https://pkg.go.dev/flag) — the complete syntax of command-line flags, short enough to read once.
- [bufio.Scanner](https://pkg.go.dev/bufio#Scanner) — what the buffer limit does and when `Bytes` becomes invalid.
- [Command Line Interface Guidelines](https://clig.dev/) — how good tools treat help texts, errors, output and exit codes.
- [Regular Expression Matching Can Be Simple And Fast](https://swtch.com/~rsc/regexp/regexp1.html) — Russ Cox on the algorithm behind Go's `regexp` and why other engines can blow up.
- [ripgrep is faster than {grep, ag, git grep, ucg, pt, sift}](https://burntsushi.net/ripgrep/) — what it takes to make this tool really fast, by the author of ripgrep.
- [Go Concurrency Patterns: Pipelines and cancellation](https://go.dev/blog/pipelines) — the ideas behind the extra milestone, with parallel reading of files.

**Next:** [lesson 02 — Key value store](02_key_value_store.md).
