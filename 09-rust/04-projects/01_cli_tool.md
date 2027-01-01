# Project 01 — A grep and word-count command-line tool: clap, files, typed errors and tests

**09 · Rust › Projects · Project 01** · ~120 min · Level: Core · Prerequisites: [Lesson 11 — Error handling](../01-basics/11_error_handling.md), [Lesson 12 — Modules, crates and cargo](../01-basics/12_modules_crates_and_cargo.md), [Lesson 03 — Lifetimes](../02-intermediate/03_lifetimes.md), [Lesson 05 — Iterators](../02-intermediate/05_iterators.md), [Lesson 07 — Testing, docs and tooling](../02-intermediate/07_testing_docs_and_tooling.md) · updated: 2026-11-13

> **This is a project, not a lecture.** You build the tool yourself, milestone by milestone, in a new crate of your own (`cargo new grep_mine`). A finished reference crate is in [`code/projects/grep_lite`](../code/projects/grep_lite/) (`cargo test -p grep_lite`, from `09-rust/code`). Try each milestone first; peek only after your tests are red for a while. It mirrors the Python project [CLI to-do app](../../01-python/05-projects/01_cli_todo_app.ipynb).
> **Crates used** (approved for this course, versions as of November 2026): `clap` 4.6 with the `derive` feature, `thiserror` 2 and `anyhow` 1.

## What you'll learn

- Split a program into a **library** (testable logic) and a thin **binary** (arguments, printing, exit code).
- Describe a command line with `clap`'s derive API and get `--help`, usage errors and sub-commands for free.
- Return **borrowed** results (`Match<'a>`) from a function and explain why that avoids copying.
- Model failures with a `thiserror` enum and report them with `anyhow`, without printing the same cause twice.
- Choose exit codes the way `grep` does (0 found, 1 nothing found, 2 error).
- Test a command-line program at two levels: unit tests on the library, integration tests that run the real binary.

## Big picture

Almost every useful program is a command-line tool at heart: read some input, transform it, print a result, and tell the shell whether it worked. `grep` ("global regular expression print") prints the lines of a file that contain a pattern; `wc` ("word count") counts lines, words and bytes. Both are tiny, famous, and demanding in the right ways: files may be missing, input may not be valid text, output goes to a pipe, and other programs depend on the exit code.

The everyday analogy is a **vending machine**. The front panel (buttons, display) is the command-line layer; the mechanism behind it does the real work. You test the mechanism by calling it directly, and the panel by pressing a few buttons. Keeping them apart is the whole design.

| Layer | File | Knows about | Tested by |
|---|---|---|---|
| Logic | `src/lib.rs` | strings, counts, errors | unit tests (`#[cfg(test)]`) |
| Interface | `src/lib.rs` (`Cli`, `run`) and `src/main.rs` | arguments, a `Write` target, exit codes | integration tests in `tests/` |

```mermaid
flowchart TD
    A["Terminal words"] --> B["clap parses them into Cli"]
    B --> C["run executes the command"]
    C --> D["read_file reads the text"]
    D --> E["search or count work on the text"]
    E --> F["result is written to a Write target"]
    D -->|"Err"| G["main prints error: ... and exits 2"]
    F --> H["exit code 0 or 1"]
```

## 1. The requirements

Your tool is called `grep_lite` and has two sub-commands:

```text
grep_lite grep [-i] [-n] [-c] [-v] PATTERN FILE...
grep_lite wc FILE...
```

| Flag | Meaning |
|---|---|
| `-i`, `--ignore-case` | upper and lower case count as equal |
| `-n`, `--line-numbers` | print `LINE:` before each selected line |
| `-c`, `--count` | print only how many lines were selected, per file |
| `-v`, `--invert` | select the lines that do **not** contain the pattern |

Rules: the pattern is a plain substring (no regular expressions, so no extra crate); with more than one file every output line gets a `FILE:` prefix; an empty pattern is an error; exit code **0** means "something was selected" (or `wc` ran), **1** means "nothing was selected", **2** means "something went wrong" (unreadable file, bad usage).

## 2. Set-up and the library/binary split

```bash
cargo new grep_mine          # in your own folder; cargo creates src/main.rs
cd grep_mine
cargo add clap --features derive
cargo add thiserror anyhow
```

Then create `src/lib.rs` next to `src/main.rs`. Cargo notices both and builds a **library** and a **binary** in one package; `main.rs` reaches the library by the package name (`use grep_mine::run;`). Integration tests in `tests/` can use the library the same way, and can also run the binary through the environment variable `env!("CARGO_BIN_EXE_<name>")`, which Cargo sets for them.

**Why bother?** A function in `main.rs` is awkward to test; a function in `lib.rs` is just a function. The binary shrinks to a dozen lines (see section 8).

## 3. Milestone 1 — search a string

Write the function that decides which lines to keep. Test it first, with a plain `&str` and no files at all.

```rust
#[derive(Debug, Clone, Copy, Default)]
pub struct SearchOptions {
    pub ignore_case: bool,
    pub invert: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match<'a> {
    pub line_no: usize,
    pub text: &'a str,
}

pub fn search<'a>(text: &'a str, pattern: &str, opts: SearchOptions) -> Vec<Match<'a>> {
    // keep the lines where `contains(pattern) != opts.invert`
    todo!()
}
```

**Acceptance tests (write these first):** on the text `"Rust is fast\npython is friendly\nRUST and Python\n"`:

| Call | Expected |
|---|---|
| `search(TEXT, "is", default)` | line numbers `[1, 2]`, first text `"Rust is fast"` |
| `search(TEXT, "rust", ignore_case)` | 2 matches; and `search(TEXT, "Rust", default)` gives 1 |
| `search(TEXT, "is", invert)` | exactly one match, line 3 |

**Hints.** `text.lines()` yields the lines without their newline; `.enumerate()` numbers them from 0 (line numbers start at 1). For `ignore_case` lower-case **both** sides with `to_lowercase()`. `hit != opts.invert` handles inversion in one expression.

**What the lifetime says.** `Match<'a>` holds `&'a str` slices that point *into* `text`; the signature `search<'a>(text: &'a str, ...) -> Vec<Match<'a>>` promises the matches never outlive the text. Nothing is copied. The pattern has no `'a`, because the result does not borrow from it. Try to cheat and the compiler stops you:

```rust
fn first_line_of_file(path: &str) -> &str {
    let text = std::fs::read_to_string(path).unwrap();
    text.lines().next().unwrap_or("")
}
```

```text
error[E0515]: cannot return value referencing local variable `text`
 --> src/main.rs:3:5
  |
3 |     text.lines().next().unwrap_or("")
  |     ----^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |     |
  |     returns a value referencing data owned by the current function
  |     `text` is borrowed here
```

**What just happened:** `text` is a `String` owned by the function; it is freed when the function ends, so a `&str` pointing into it would dangle. The fix is the design above: the **caller** owns the text and lends it to `search`, so `run` reads the file, keeps the `String` alive and passes a reference.

## 4. Milestone 2 — count like `wc`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Counts { pub lines: usize, pub words: usize, pub bytes: usize }

pub fn count(text: &str) -> Counts { todo!() }
```

**Acceptance tests:** `count("one two\nthree\n")` is `{ lines: 2, words: 3, bytes: 14 }`; `count("")` is all zeros; `count("héllo wörld")` has **13 bytes** but 2 words (each of `é` and `ö` takes two bytes in UTF-8; see [Lesson 08](../02-intermediate/08_strings_text_and_formatting_deep_dive.md)).

**Hints.** `str::lines`, `str::split_whitespace` and `str::len` give the three numbers; `len` is bytes, not characters.

## 5. Milestone 3 — files and a typed error

A function that reads a file can fail in ways the caller wants to tell apart from other failures, so give the library its own error type:

```rust
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("cannot read {}", path.display())]
    Read { path: PathBuf, #[source] source: io::Error },
    #[error("the search pattern must not be empty")]
    EmptyPattern,
    #[error("cannot write output")]
    Output(#[from] io::Error),
}

pub fn read_file(path: &Path) -> Result<String, Error> {
    std::fs::read_to_string(path)
        .map_err(|source| Error::Read { path: path.to_path_buf(), source })
}
```

`thiserror` writes `impl Display` and `impl std::error::Error` from the attributes. `#[source]` records the underlying `io::Error` so tools can walk the chain; `#[from]` also generates `From<io::Error>`, which lets `?` convert a failed `writeln!` into `Error::Output` automatically.

**Acceptance test:** `read_file(Path::new("definitely/not/here.txt"))` is an `Err` whose message contains the path.

**A trap worth seeing.** The first version of this crate wrote `#[error("cannot read {}: {source}", ...)]`, and the program then printed:

```text
error: cannot read nofile.txt: No such file or directory (os error 2): No such file or directory (os error 2)
```

**What just happened:** `main` prints the error with `anyhow`'s `{:#}` format, which prints the message and then every `source()` in the chain, joined by `: `. Including `{source}` in the message as well therefore says the cause twice. **Rule:** an error's own message describes *this* level; the cause lives in `#[source]` and is added by whoever reports the chain. The final version prints `error: cannot read nofile.txt: No such file or directory (os error 2)`. `Output` follows the same rule: `#[from]` makes the `io::Error` its source, so a `{0}` in the message would print the reason twice.

## 6. Milestone 4 — the command line with clap

With clap's **derive API** you describe the interface as ordinary types and doc comments; clap generates the parser, `--help` and the error messages.

```rust
#[derive(Debug, Parser)]
#[command(name = "grep_lite", version, about = "A tiny grep and word counter")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Print the lines that contain PATTERN
    Grep(GrepArgs),
    /// Count lines, words and bytes
    Wc(WcArgs),
}

#[derive(Debug, Args)]
pub struct GrepArgs {
    /// Text to look for (plain substring, not a regular expression)
    pub pattern: String,
    /// Files to search
    #[arg(required = true)]
    pub files: Vec<PathBuf>,
    /// Ignore upper/lower case
    #[arg(short, long)]
    pub ignore_case: bool,
    #[arg(short = 'n', long)]
    pub line_numbers: bool,
    // `count` and `invert` follow the same pattern
}
```

Real output of the finished tool:

```text
$ grep_lite --help
A tiny grep and word counter

Usage: grep_lite <COMMAND>

Commands:
  grep  Print the lines that contain PATTERN
  wc    Count lines, words and bytes
  help  Print this message or the help of the given subcommand(s)

Options:
  -h, --help     Print help
  -V, --version  Print version

$ grep_lite grep poem.txt
error: the following required arguments were not provided:
  <FILES>...

Usage: grep_lite grep <PATTERN> <FILES>...

For more information, try '--help'.
```

**What just happened:** every doc comment (`///`) became help text, every field became an argument (a `bool` field is a flag, a `Vec` takes one or more values, field order gives positional order), and `grep poem.txt` was rejected because `poem.txt` was taken as the pattern and no file was left. Since a `Cli` is just a value, tests can build one without a terminal: `Cli::try_parse_from(["grep_lite", "grep", "-i", "-n", "foo", "a.txt"])`.

**Acceptance tests:** the flags `-i -n` set `ignore_case` and `line_numbers` and leave `count` false; `try_parse_from(["grep_lite", "grep", "foo"])` is an `Err`.

## 7. Milestone 5 — `run`: connect the pieces

`run` takes the parsed `Cli` **and a place to write**, and returns the exit code. Making the output a type parameter `W: Write` means tests can pass a `Vec<u8>` and the real program passes standard output.

```rust
pub fn run<W: Write>(cli: &Cli, out: &mut W) -> Result<u8, Error> {
    match &cli.command {
        Command::Grep(args) => run_grep(args, out),
        Command::Wc(args) => run_wc(args, out),
    }
}
```

Inside `run_grep`: reject an empty pattern, loop over the files, read each one (`?` returns early on error), call `search`, and print either the count or each line with the optional `FILE:` and `LINE:` prefixes. Remember whether anything was found; return `0` or `1`. `run_wc` prints `{:>7}` right-aligned columns per file and a `total` row when there is more than one file.

```text
$ grep_lite grep -i -n rust poem.txt
1:Rust is fast
3:RUST and Python
$ grep_lite wc poem.txt poem.txt
      3       9      48 poem.txt
      3       9      48 poem.txt
      6      18      96 total
$ grep_lite grep "" poem.txt ; echo $?
error: the search pattern must not be empty
2
```

**What just happened:** `-i` matched `Rust` and `RUST`, `-n` added the line numbers, and the `total` row sums the two counts. The empty pattern never reaches `search`; `run_grep` returns `Error::EmptyPattern` first.

## 8. Milestone 6 — `main` and the integration tests

```rust
fn real_main() -> anyhow::Result<u8> {
    let cli = Cli::parse();
    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());
    let code = run(&cli, &mut out)?;
    out.flush().context("flushing standard output")?;
    Ok(code)
}

fn main() -> ExitCode {
    match real_main() {
        Ok(code) => ExitCode::from(code),
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::from(2)
        }
    }
}
```

`anyhow::Result` accepts *any* error type, so `?` converts the library's `Error` automatically, and `.context(...)` adds a human sentence. The library uses a typed error (callers can `match` on it); the binary uses `anyhow` (it only prints). `BufWriter` batches small writes so printing a big file is not one system call per line. Clap itself exits with code 2 on bad usage.

Integration tests live in `tests/cli.rs`. Each one makes a folder in `std::env::temp_dir()`, runs the real binary, and checks standard output, standard error and the exit code:

```rust
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_grep_lite")).args(args).output().unwrap()
}

#[test]
fn grep_without_match_exits_one() {
    let s = Scratch::new("nomatch");           // temp folder, deleted on Drop
    let f = s.file("a.txt", "apple\n");
    let o = run(&["grep", "zzz", &f]);
    assert_eq!(o.status.code(), Some(1));
}
```

## Acceptance checklist

Run `cargo test` in your crate; the reference crate passes these 16 tests (`cargo test -p grep_lite` from `09-rust/code`):

| Test | What it proves |
|---|---|
| `finds_plain_substring_with_line_numbers` | M1: matching and 1-based numbers |
| `ignore_case_matches_all_spellings` | M1: `-i` |
| `invert_selects_the_other_lines` | M1: `-v` |
| `count_matches_wc`, `count_handles_missing_final_newline_and_unicode` | M2: counts, bytes vs characters |
| `missing_file_error_names_the_path` | M3: error carries the path |
| `error_report_names_the_cause_once` | M3: the report doesn't repeat the cause |
| `cli_parses_flags`, `cli_rejects_missing_files` | M4: clap wiring |
| `grep_prints_matching_lines_and_exits_zero`, `grep_without_match_exits_one` | M5/6: exit codes 0 and 1 |
| `grep_flags_combine`, `several_files_get_a_filename_prefix` | M5: prefixes and flag combinations |
| `missing_file_reports_on_stderr_and_exits_two` | M6: error on stderr, code 2 |
| `wc_counts_and_totals`, `bad_usage_exits_two_with_usage_text` | M5/6: `wc` and usage errors |

## From Python

| Python (the to-do project) | Rust (this project) |
|---|---|
| `argparse` builds a parser by calling methods | clap derive: the parser **is** a struct/enum; the compiler checks the types |
| `args.pattern` is a dynamic attribute that may not exist | `args.pattern` is a `String` field; a missing sub-command field is a compile error |
| `raise TaskNotFoundError` / `except` | return `Err(Error::Read { .. })`; `?` propagates; nothing is thrown |
| `sys.exit(2)` anywhere in the code | only `main` decides the exit code; the library returns values |
| `pytest` with `capsys` and `tmp_path` | `#[cfg(test)]` unit tests plus `tests/*.rs` running the binary; temp folders by hand with `std::env::temp_dir()` |
| `for line in f` reads lazily | `read_to_string` loads the file; fine here, see stretch goal 1 for streaming |

The mental-model shift: in Python the **interpreter** is the safety net (a missing file is an exception somewhere up the stack); in Rust the **signature** is the contract (`Result<String, Error>` says "this can fail, and how"), so the failure paths are designed up front rather than discovered.

## Visualize it

Think of the exit code as a three-way switch the shell can read after every run, and of the two output streams as two pipes:

```mermaid
flowchart LR
    P["grep_lite grep -n is a.txt"] --> O["stdout: selected lines"]
    P --> E["stderr: error messages only"]
    P --> X{"exit code"}
    X -->|"0"| Y["found"]
    X -->|"1"| Z["nothing found"]
    X -->|"2"| W["error or bad usage"]
```

**Reading the diagram:** a script can pipe `stdout` into another program while `stderr` still reaches the human, and `if grep_lite grep ...; then` works because the code is 0 only on success. That is why the integration tests assert on all three: a tool that prints the right text but the wrong code breaks every script that calls it.

## Stretch goals

1. **Stream the file** with `BufReader` and `lines()` instead of `read_to_string`, so a 10 GB log does not need 10 GB of memory. (What happens to `Match<'a>`? It must become owned text.)
2. **`-C N`**: print N lines of context around each match.
3. **Read standard input** when no file is given, as real `grep` does.
4. Add an `--only-matching` flag, or a `--color` flag that wraps the match in an ANSI escape.
5. Replace the substring search with the `regex` crate. (Not approved for this course; do it in your own copy.)

## Common mistakes

- **Putting all the logic in `main`.** It feels quicker, but you cannot unit-test it. Keep `main` to parse → run → exit code.
- **Calling `std::process::exit` deep inside the library.** It skips destructors and cannot be tested. Return an error and let `main` choose the exit code.
- **Printing the cause twice.** An error message that includes `{source}` plus a reporter that walks the chain gives duplicates (section 5). One level, one message.
- **Using `String` everywhere for matches.** Allocating a copy per line is correct but wasteful; borrow with `&'a str` when the text outlives the results.
- **Mixing up `len()` and characters.** `str::len` counts bytes; use `chars().count()` when you mean characters.
- **Writing test files into the repository.** Use `std::env::temp_dir()` with a name unique to the test (the process id helps) and delete it in a `Drop` implementation.
- **Testing only the happy path.** The exit code 2 branches are where scripts break; test the missing file and the bad usage.
- **Forgetting the pipe case.** If standard output is closed early (`grep_lite ... | head -1`), a write fails; because `Error::Output` exists, that is a clean error, not a panic.

## Interview corner

**Q1. Why split a Rust program into `lib.rs` and `main.rs`?**

<details><summary>Answer</summary>

The library holds logic that unit and integration tests can call directly; the binary is a thin shell (parse arguments, call the library, translate the result into output and an exit code). It also lets other crates reuse the code and keeps `main` too small to hide bugs.
</details>

**Q2. When do you use `thiserror` and when `anyhow`?**

<details><summary>Answer</summary>

`thiserror` is for **libraries**: callers get a concrete enum they can `match` on, and the derive removes the boilerplate of `Display`/`Error`/`From`. `anyhow` is for **applications**: one catch-all `Error` type, `?` works on anything, `.context("...")` adds sentences, and `{:#}` prints the whole chain. They combine well: library returns typed errors, binary wraps them in `anyhow`.
</details>

**Q3. Why does `Match<'a>` need a lifetime parameter?**

<details><summary>Answer</summary>

It stores a `&str` pointing into the searched text. The lifetime ties the match to that text so the compiler can reject code that keeps a match after the text is dropped, and no per-line allocation is needed.
</details>

**Q4. How do you test a binary that prints and exits?**

<details><summary>Answer</summary>

Two levels: unit-test the pure functions; and in `tests/*.rs` run the compiled program with `std::process::Command` using `env!("CARGO_BIN_EXE_<name>")`, then assert on stdout, stderr and `status.code()`. Taking a `W: Write` parameter lets in-process tests capture output in a `Vec<u8>`.
</details>

**Q5. What exit codes would you choose and why?**

<details><summary>Answer</summary>

Follow the tool's convention: `grep` uses 0 for "found", 1 for "not found" and 2 for errors, because scripts branch on them (`if grep -q ...`). Keep "no match" distinct from "failure": the first is an answer, the second is a problem.
</details>

## Exercises

Do these in your own copy of the crate, with tests.

### Exercise 1 — add `--max-count N` (easy)

Stop after N selected lines per file. Which struct gains a field, and which function applies it?

<details><summary>Solution</summary>

Add `#[arg(short = 'm', long)] pub max_count: Option<usize>` to `GrepArgs`, and in `run_grep` take only that many: `matches.into_iter().take(limit)` when it is `Some(limit)`. `Option<usize>` is the Rust way to say "optional argument"; clap makes the flag optional automatically. A test: a file with five matching lines and `-m 2` prints two lines.
</details>

### Exercise 2 — a `--lines`, `--words`, `--bytes` selection for `wc` (medium)

Print only the requested columns (all three when no flag is given).

<details><summary>Solution</summary>

Add three `bool` fields to `WcArgs`. Compute `let all = !(l || w || b);` and push only the wanted numbers into a `Vec<usize>`, then join them with spaces. The total row uses the same selection. Test with `--words` on `"one two\nthree\n"`: the output starts with `3`.
</details>

### Exercise 3 — a custom error for invalid UTF-8 (medium)

`read_to_string` fails on a binary file with `InvalidData`. Report that as its own variant `Error::NotText { path }`.

<details><summary>Solution</summary>

In `read_file`, match on `source.kind()`: `io::ErrorKind::InvalidData => Error::NotText { path }`, otherwise `Error::Read { .. }`. Add `#[error("{} is not valid UTF-8 text", path.display())] NotText { path: PathBuf }`. Test by writing the bytes `[0xff, 0xfe]` to a temp file and asserting the message.
</details>

### Exercise 4 — stream with `BufRead` (hard)

Implement stretch goal 1. What must change in `search` and `Match`?

<details><summary>Solution</summary>

`search` becomes a function over an iterator of owned lines (`impl Iterator<Item = io::Result<String>>`) or is called once per line, and `Match` stores `text: String`. You lose zero-copy but gain constant memory. Keep the old `&str` version for in-memory text if you want both; that is the "keep the previous behaviour" option.
</details>

## Recap

- Put logic in a **library** and keep the binary to parse → run → exit code.
- clap's derive API turns types and doc comments into a parser with help and usage errors.
- Borrowed results (`Match<'a>`) avoid copying, and the lifetime guarantees the text outlives them.
- Libraries return **typed** errors (`thiserror`); applications report them with `anyhow`; one level of the chain, one message.
- Exit codes are an interface: 0 found, 1 nothing found, 2 error.
- Pass `&mut impl Write` instead of printing directly so output can be tested.
- Test twice: unit tests for functions, integration tests that run the binary.

## Go deeper

- [clap derive tutorial](https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html) — every attribute used here, and many more, with examples.
- [Command line applications in Rust](https://rust-cli.github.io/book/) — the official working group's book on arguments, errors, output and testing CLIs.
- [The Book, chapter 12: an I/O project](https://doc.rust-lang.org/book/ch12-00-an-io-project.html) — the same grep idea built step by step.
- [thiserror documentation](https://docs.rs/thiserror) — `#[error]`, `#[source]` and `#[from]` in detail.
- [anyhow documentation](https://docs.rs/anyhow) — `Context`, `{:#}` chains and when not to use it.
- [ripgrep](https://github.com/BurntSushi/ripgrep) — a production Rust grep; read its source layout for how a real tool is split into crates.

**Next:** [Project 02 — A persistent key-value store: a HashMap on top of an append-only log](02_key_value_store.md).
