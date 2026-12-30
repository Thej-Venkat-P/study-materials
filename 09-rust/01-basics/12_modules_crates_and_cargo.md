# Modules, crates and Cargo — organising code and projects

**09 · Rust › Basics · Lesson 12** · ~75 min · Level: Core · Prerequisites: [Lesson 01 — Why Rust and setup](01_why_rust_and_setup.md), [Lesson 08 — Structs and methods](08_structs_and_methods.md), [Lesson 11 — Error handling](11_error_handling.md) · updated: 2026-11-12

> **Run the example:** `cargo run -p examples --bin 12_modules_crates_and_cargo` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises modules_crates_and_cargo` · solutions in `code/solutions/src/modules_crates_and_cargo.rs` (`cargo test -p solutions`)

## What you'll learn

- Explain the vocabulary: **package**, **crate**, **module**, **workspace**.
- Split code into modules with `mod`, control visibility with `pub`, and refer to items with **paths** and `use`.
- Map modules to **files and folders**.
- Tell a **library crate** from a **binary crate**.
- Read a `Cargo.toml`, including **dependencies and semantic versions** (shown as text; nothing is downloaded here).
- Run the everyday Cargo commands: `build`, `run`, `test`, `doc`, `fmt`, `clippy`.
- Read the privacy errors **E0603**, **E0616** and the unresolved-name error **E0425**.

## Big picture

Small programs fit in one file; real ones don't. You need a way to **group** code, **hide** the parts that callers shouldn't touch, and **pull in** other people's code. Rust has two levels:

- **Modules** organise code *inside* one crate and decide what is public.
- **Crates** and **packages** are the units of compilation and sharing; **Cargo** builds them and fetches their dependencies.

An analogy: a **company**. A *crate* is a whole building (one compiled unit); *modules* are its departments with doors; `pub` is who gets a key. A *package* is the building's blueprint plus instructions (`Cargo.toml`), and a *workspace* is a campus of several buildings with one shared parking lot (one `target/` folder).

| Term | What it is | Python comparison |
|---|---|---|
| **Module** | a named namespace inside a crate (`mod geometry { … }` or a file) | a module (`geometry.py`), but also nestable inline |
| **Crate** | one compilation unit: a library **or** a binary | an importable package / a script |
| **Package** | what `Cargo.toml` describes: one or more crates | a project with `pyproject.toml` |
| **Workspace** | several packages sharing one lock file and build folder | a monorepo |
| **crates.io** | the public registry of crates | PyPI |

## 1. Modules and `pub`

Everything in Rust is **private by default**: an item is visible inside its own module (and the modules nested in it), but not outside. Add `pub` to make it visible to the parent and beyond.

```rust
mod geometry {
    pub mod shapes {
        #[derive(Debug)]
        pub struct Square {
            side: f64,               // no `pub`: private to `shapes`
        }

        impl Square {
            pub fn new(side: f64) -> Square { Square { side } }
            pub fn side(&self) -> f64 { self.side }          // a getter
            pub fn area(&self) -> f64 { self.side * self.side }
        }

        pub fn unit() -> Square {
            Square::new(super::UNIT)     // `super::` = the parent module
        }
    }

    pub const UNIT: f64 = 1.0;
    fn secret_scale() -> f64 { 2.0 }                         // private
    pub(crate) fn scaled(s: &shapes::Square) -> shapes::Square {
        shapes::Square::new(s.side() * secret_scale())
    }
}
```

`pub` on a struct does **not** make its fields public — each field needs its own `pub`. That is how Rust gives you **encapsulation**: `Square` can promise that `side` is only ever set through `new`.

Visibility levels you will use:

| Written | Visible to |
|---|---|
| (nothing) | the current module and its children |
| `pub(super)` | the parent module |
| `pub(crate)` | the whole crate, not other crates |
| `pub` | everyone who can reach the module |

Break the rules and the compiler explains precisely which door was closed:

```rust
mod bank {
    pub struct Account {
        pub owner: String,
        balance: i64,
    }
    impl Account {
        pub fn new(owner: &str) -> Account { Account { owner: owner.to_string(), balance: 0 } }
    }
    fn audit() {}
}

fn main() {
    let a = bank::Account::new("Asha");
    println!("{}", a.balance);
    bank::audit();
}
```

```text
error[E0603]: function `audit` is private
  --> l12_private.rs:19:11
   |
19 |     bank::audit();
   |           ^^^^^ private function
   |
note: the function `audit` is defined here
  --> l12_private.rs:13:5
   |
13 |     fn audit() {}
   |     ^^^^^^^^^^

error[E0616]: field `balance` of struct `Account` is private
  --> l12_private.rs:18:22
   |
18 |     println!("{}", a.balance);
   |                      ^^^^^^^ private field
```

**How to read it:** `E0603` is about an *item* (function, struct, module) and `E0616` about a *field*. Each message names the thing and the `note:` shows where it is defined — that is where you decide to add `pub` (or, better, to provide a method instead).

## 2. Paths and `use`

A **path** names an item: segments separated by `::`.

- **Absolute:** starts at the crate root with `crate::` — `crate::geometry::shapes::Square`.
- **Relative:** starts at the current module — `geometry::shapes::Square` — or with `self::` (this module) or `super::` (the parent).

Writing long paths everywhere is tedious, so **`use`** brings a name into scope:

```rust
use geometry::shapes::{self, Square};      // two names at once; `self` means `shapes` itself
use greetings::formal::hello as formal_hello;   // rename with `as` to avoid a clash
pub use geometry::shapes::unit as unit_square;  // `pub use` re-exports under a new path

let a = geometry::shapes::Square::new(3.0);
let b = crate::geometry::shapes::Square::new(4.0);
let s = Square::new(2.0);
```

```text
== 1. paths: absolute, relative, super ==
  a = Square { side: 3.0 }, area 9
  b.side() = 4, area 16
  unit via super::UNIT: Square { side: 1.0 }
== 2. use brings names into scope ==
  Square::new(2.0).area() = 4
  re-exported unit_square() = Square { side: 1.0 }
== 3. the same name in two modules ==
  hello, Asha
  hello, Asha (formally: good day, Asha)
== 4. privacy ==
  scaled square: side 4
  (the two commented-out lines above do not compile)
== 5. what the standard library looks like ==
  {"answer": 42} {1, 2, 3} max = 9
```

**What just happened:** `a` and `b` are the same kind of value created through a relative and an absolute path. After `use … Square`, the short name works. `greetings::hello` and `greetings::formal::hello` coexist because modules are separate namespaces; inside `formal`, `super::hello` reaches the parent's function. Areas print as `9` and `16`, not `9.0`, because `{}` on a whole-number `f64` omits the `.0` (Debug `{:?}` shows `3.0`). `HashMap` and `BTreeSet` came from `use std::collections::{…}`: the standard library is just another crate, called `std`, whose modules you import the same way. A few things (`Option`, `Vec`, `String`, `Some`, …) are in the **prelude**, a list of names imported automatically — which is why you never wrote `use` for them.

Forgetting a `use` gives:

```rust
mod shapes {
    pub fn area(w: u32, h: u32) -> u32 { w * h }
}

fn main() {
    println!("{}", area(2, 3));
}
```

```text
error[E0425]: cannot find function `area` in this scope
 --> l12_unresolved.rs:8:20
  |
8 |     println!("{}", area(2, 3));
  |                    ^^^^ not found in this scope
  |
help: consider importing this function
  |
1 + use crate::shapes::area;
  |
```

**How to read it:** the compiler found an `area` elsewhere in the crate and prints the exact `use` line to add. Prefer importing the **parent module** for functions (`use crate::shapes;` then `shapes::area(…)`), and the **item itself** for types (`use std::collections::HashMap;`) — a convention that keeps it clear where a function comes from.

## 3. Modules, files and folders

`mod geometry { … }` written inline is only for small things. For real code, write `mod geometry;` (semicolon, no body) and put the contents in a file; Rust finds it by name:

```text
src/
├── main.rs            // crate root of a binary: declares `mod geometry;`
├── geometry.rs        // the contents of `mod geometry`
└── geometry/
    └── shapes.rs      // `mod shapes;` declared inside geometry.rs
```

(The older style `geometry/mod.rs` also works.) Two facts to remember: **the file system mirrors the module tree**, and a module only exists once a parent declares it with `mod` — dropping a file in `src/` does nothing by itself, unlike Python where any `.py` file is importable.

```mermaid
flowchart TD
    root["crate root: main.rs or lib.rs"]
    root --> g["mod geometry"]
    root --> gr["mod greetings"]
    g --> s["pub mod shapes"]
    s --> sq["pub struct Square"]
    g --> u["pub const UNIT"]
    gr --> f["pub mod formal"]
    f --> h["pub fn hello"]
```

## 4. Crates: binary vs library

A **crate** is one compilation unit. There are two kinds, told apart by the root file:

| | Root file | Produces | Used by |
|---|---|---|---|
| **Binary crate** | `src/main.rs` (has `fn main`) | an executable | you run it (`cargo run`) |
| **Library crate** | `src/lib.rs` | a reusable library | other crates, through `use` |

A package may hold one library and any number of binaries (the extra ones in `src/bin/`). This course's `examples` package is a set of binaries (`src/bin/01_….rs`, `02_….rs`, …), one per lesson, and `exercises` and `solutions` are libraries with a module per lesson (`pub mod ownership;` in their `lib.rs`).

Make a new project (a real run in a scratch folder):

```text
$ cargo new demo
    Creating binary (application) `demo` package
$ cat demo/Cargo.toml
[package]
name = "demo"
version = "0.1.0"
edition = "2024"

[dependencies]
$ cd demo && cargo run
   Compiling demo v0.1.0 (...)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s
     Running `target/debug/demo`
Hello, world!
```

`cargo new --lib name` makes a library with a starter `lib.rs` containing a function and a `#[cfg(test)] mod tests`. (Paths in the real output are replaced by `...`.)

## 5. `Cargo.toml`, dependencies and versions

`Cargo.toml` is the package's manifest (in TOML format):

- `[package]` — name, version, **edition** (the language edition; this course uses 2024 — editions let Rust make breaking changes without breaking old code).
- `[dependencies]` — crates this package uses, with versions.
- `[dev-dependencies]` — only for tests and examples.
- `[features]` — optional compile-time switches.

**Dependencies and semantic versions.** The following is a *labelled example, not run here* — adding crates needs a network, and this course's lessons use only the standard library:

```toml
# not run here — would download from crates.io
[dependencies]
serde = "1.0"                                    # means ^1.0: any 1.x release from 1.0 up
rand = "0.8.5"                                   # ^0.8.5: >=0.8.5 and <0.9.0
regex = { version = "1", default-features = false }
```

A version has the form **MAJOR.MINOR.PATCH** (*semantic versioning*): a patch is a bug fix, a minor adds features compatibly, a major may break things. A plain requirement `"1.2.3"` means *"compatible with 1.2.3"*, i.e. at least 1.2.3 and below 2.0.0; for `0.x` versions the *minor* number is the breaking one, so `"0.8.5"` allows `0.8.x` only. The command `cargo add rand` would append such a line for you. **`Cargo.lock`** then records the exact versions that were resolved, so builds are repeatable — commit it for applications (older advice said libraries should leave it out, but the Cargo Book now recommends committing it for every project).

**Workspaces.** This course's `09-rust/code/Cargo.toml` is a workspace manifest (real contents):

```toml
[workspace]
members = ["examples", "exercises", "solutions"]
resolver = "3"

[workspace.package]
version = "0.1.0"
edition = "2024"
publish = false
```

and each member inherits from it (real contents of `examples/Cargo.toml`, without its description line):

```toml
[package]
name = "examples"
version.workspace = true
edition.workspace = true
publish.workspace = true
```

All three packages share one `Cargo.lock` and one `target/` folder, and `-p <name>` picks which package a command applies to — the reason the lessons say `cargo run -p examples --bin 06_ownership`. `publish = false` means "never upload this to crates.io".

## 6. The Cargo toolbox

| Command | What it does |
|---|---|
| `cargo new name` / `cargo init` | create a package |
| `cargo check` | type-check without producing a binary: fastest feedback |
| `cargo build` / `--release` | compile (debug by default; `--release` optimises) |
| `cargo run` | build and run a binary (`--bin name`, `-p package` select which) |
| `cargo test` | run unit tests (`#[cfg(test)]`), integration tests (`tests/`) and doc tests |
| `cargo doc --open` | build HTML documentation from `///` comments and open it |
| `cargo fmt` | format code with rustfmt |
| `cargo clippy` | the linter: hundreds of checks for common mistakes and non-idiomatic code |
| `cargo tree` | print the dependency tree |
| `cargo add` / `cargo remove` | edit dependencies in `Cargo.toml` |

Documentation comments start with `///` (for the next item) or `//!` (for the enclosing module or crate) and may contain Markdown and code examples; `cargo test` compiles and runs those examples as **doc tests**, so documentation can't silently go stale. Running `cargo doc --no-deps -p solutions` in this workspace ends with `Generated …/target/doc/solutions/index.html`, a browsable page of every function in the solutions crate.

```mermaid
flowchart LR
    src["your source"] --> check["cargo check: types ok?"]
    check --> build["cargo build: executable"]
    build --> run["cargo run"]
    src --> test["cargo test"]
    src --> lint["cargo clippy"]
    src --> fmt["cargo fmt"]
    src --> doc["cargo doc"]
```

## From Python

```python
# geometry/shapes.py
class Square:
    def __init__(self, side):
        self._side = side           # "private" only by convention

# main.py
from geometry.shapes import Square
import greetings.formal as formal
print(Square(2)._side)              # works anyway
```

```rust
// geometry.rs, with `pub mod shapes;` inside, and in main.rs: `mod geometry;`
use geometry::shapes::Square;
use greetings::formal as formal;
// Square::new(2.0).side           // error[E0616]: field `side` is private
```

| Python | Rust |
|---|---|
| a file is a module, importable at once | a file is a module only after `mod name;` declares it |
| `import x`, `from x import y` | `use x;`, `use x::y;` |
| `import x as y` | `use x as y;` |
| `from x import *` | `use x::*;` (glob; rarely a good idea) |
| `_name` means "private, please" | no `pub` means private, **enforced** by the compiler |
| `__all__` / re-exporting in `__init__.py` | `pub use` |
| `__init__.py` makes a package | a folder with a `mod` declaration (`mod.rs` or `name.rs`) |
| package / distribution (pip) | package / crate (Cargo) |
| `pyproject.toml` + `requirements.txt` | `Cargo.toml` + `Cargo.lock` |
| venv for isolation | not needed: dependencies live per project in `target/` |
| `pip install requests` | `cargo add reqwest` (edits `Cargo.toml` and fetches) |
| `pytest`, `black`, `ruff`, `pdoc` | `cargo test`, `cargo fmt`, `cargo clippy`, `cargo doc` |
| `pip install -e .` for a monorepo | a Cargo workspace |

The mental-model shift: Python modules are **implicit and open** — anything importable is reachable. Rust modules are **explicit and closed** — you declare the tree, and everything is private until you say `pub`. And where Python needs `pip`, `venv`, `pytest`, `black`, `ruff` and `pdoc` as separate tools, Rust ships all of that in one tool, Cargo.

## Visualize it

```mermaid
flowchart TD
    ws["workspace: Cargo.toml with members"]
    ws --> ex["package examples (binaries)"]
    ws --> exe["package exercises (library)"]
    ws --> sol["package solutions (library)"]
    exe --> m1["pub mod ownership"]
    exe --> m2["pub mod collections"]
    sol --> m3["pub mod ownership"]
    sol --> m4["pub mod collections"]
    ws --> lock["one Cargo.lock"]
    ws --> tgt["one target/ build folder"]
```

**Reading the diagram:** the three levels nest — a workspace holds packages, each package holds crates, each crate holds a tree of modules. Packages in a workspace are built separately but **share** the lock file and the build output, so a dependency is compiled once. `exercises` and `solutions` are mirror images on purpose: the same module names, so the same test commands work on both, and in a bigger project the binary crate would depend on the library crates through a `[dependencies]` entry with a `path = "../name"`.

## Common mistakes

- **Adding a file but not declaring it with `mod`.** Rust ignores it. Add `mod name;` in the parent module (or `pub mod name;` in `lib.rs`).
- **Making a field `pub` just to get past E0616.** Add a getter or a constructor instead, so the type keeps its invariants.
- **`pub` on a struct and expecting public fields.** Each field needs its own `pub`.
- **E0425 "cannot find function" after moving code into a module.** Add the `use` line the compiler suggests, or write the full path.
- **Wrong path style.** `crate::` starts at the root, `self::` here, `super::` one level up; mixing them up gives unresolved-path errors (E0432/E0433).
- **Importing everything with `use module::*`.** It hides where names come from and can cause clashes; import what you need.
- **Forgetting `-p` in a workspace.** `cargo run` at the workspace root is ambiguous; use `-p examples --bin name`.
- **Committing `target/`.** It is a build output folder; keep it out of version control (it is in this repo's `.gitignore`).
- **Editing `Cargo.lock` by hand.** Let Cargo manage it.

## Interview corner

**Q1. What's the difference between a package, a crate and a module?**

<details><summary>Answer</summary>

A **module** is a namespace inside a crate that groups items and controls privacy. A **crate** is a compilation unit — a library (`lib.rs`) or an executable (`main.rs`). A **package** is what `Cargo.toml` describes: it contains one or more crates (at most one library, any number of binaries).
</details>

**Q2. What does `pub` do, and what's the default visibility?**

<details><summary>Answer</summary>

Items are private by default: visible only inside their own module and its descendants. `pub` makes an item visible to the parent module and everyone who can reach it; `pub(crate)` limits it to the crate and `pub(super)` to the parent. For a struct, `pub` applies to the type only; each field needs its own `pub`.
</details>

**Q3. `use` vs `mod`?**

<details><summary>Answer</summary>

`mod name;` *declares* a module and thereby adds the file or block to the crate's module tree. `use path;` only *brings a name into scope* for convenience; it doesn't add any code. `pub use` additionally re-exports the name to others.
</details>

**Q4. What does `Cargo.lock` do, and should you commit it?**

<details><summary>Answer</summary>

It records the exact resolved version of every dependency so everyone builds identical code. Commit it for applications and workspaces that produce binaries. Older advice told library authors to leave it out (downstream users resolve their own versions anyway), but the current Cargo Book recommends committing it for every project, because it keeps your own CI and tests repeatable.
</details>

**Q5. What does the version `"1.2.3"` in `[dependencies]` allow?**

<details><summary>Answer</summary>

It is a caret requirement: any version compatible with 1.2.3 under semver — at least 1.2.3 and below 2.0.0. For 0.x versions the minor number acts as the breaking one, so `"0.8.5"` allows `>=0.8.5, <0.9.0`. `cargo update` can move the locked version within that range.
</details>

**Q6. `cargo check` vs `cargo build` vs `cargo run`?**

<details><summary>Answer</summary>

`check` type-checks and borrow-checks without generating machine code (fast feedback). `build` compiles and links the artefact into `target/`. `run` builds if needed and then executes the binary. `--release` on build/run enables optimisations.
</details>

**Q7. What is a workspace and why use one?**

<details><summary>Answer</summary>

A set of packages managed together under one root `Cargo.toml` with `[workspace]`. Members share a single `Cargo.lock` and `target/` directory, so shared dependencies compile once and versions stay consistent. It suits monorepos with a library plus several binaries or tools.
</details>

## Exercises

Open `09-rust/code/exercises/src/modules_crates_and_cargo.rs`, replace each `todo!()`, then run `cargo test -p exercises modules_crates_and_cargo` (from `09-rust/code`) until all five tests pass. The module layout is already written for you; fill in the function bodies. Reference solutions: `09-rust/code/solutions/src/modules_crates_and_cargo.rs`.

### Exercise 1 — a private helper (easy)

In `temperature`, implement `c_to_f(celsius: f64) -> f64`: `celsius * 9 / 5 + 32`, rounded to one decimal place by the **private** helper `round1`, which only code inside the module may call.

<details><summary>Solution</summary>

```rust
pub fn c_to_f(celsius: f64) -> f64 {
    round1(celsius * 9.0 / 5.0 + 32.0)
}
```
`round1` has no `pub`, yet `c_to_f` can call it because they are in the same module. Callers outside can't — that is the point.
</details>

### Exercise 2 — the reverse conversion (easy)

`f_to_c(fahrenheit: f64) -> f64`: `(f - 32) * 5 / 9`, rounded with `round1`.

<details><summary>Solution</summary>

```rust
pub fn f_to_c(fahrenheit: f64) -> f64 {
    round1((fahrenheit - 32.0) * 5.0 / 9.0)
}
```
`98.6` gives `37.0` after rounding.
</details>

### Exercise 3 — a stats module (medium)

In `stats`, implement `mean(values: &[f64]) -> Option<f64>` and `range(values: &[f64]) -> Option<f64>` (largest minus smallest). Both return `None` for an empty slice.

<details><summary>Solution</summary>

```rust
pub fn mean(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    Some(values.iter().sum::<f64>() / values.len() as f64)
}

pub fn range(values: &[f64]) -> Option<f64> {
    let first = *values.first()?;
    let mut min = first;
    let mut max = first;
    for &v in values {
        if v < min {
            min = v;
        }
        if v > max {
            max = v;
        }
    }
    Some(max - min)
}
```
`values.first()?` returns `None` from the function for an empty slice ([lesson 11](11_error_handling.md)'s `?` works on `Option`). Dividing by zero would give `NaN`, which is why `mean` checks first.
</details>

### Exercise 4 — encapsulation (medium)

In `counter`, the struct `Counter` has a **private** field. Implement `new(start)`, `increment(&mut self) -> u32` (adds one, returns the new value) and `value(&self) -> u32`. The file re-exports it with `pub use counter::Counter;`, so tests can write `Counter::new(5)`.

<details><summary>Solution</summary>

```rust
pub fn new(start: u32) -> Counter {
    Counter { count: start }
}

pub fn increment(&mut self) -> u32 {
    self.count += 1;
    self.count
}

pub fn value(&self) -> u32 {
    self.count
}
```
Only code inside `counter` can touch `count`; everybody else goes through the three methods.
</details>

### Exercise 5 — using another module (hard)

In `report`, implement `summary(values: &[f64]) -> String`: `"mean=<m> range=<r>"` using plain `{}` formatting, or `"no data"` for an empty slice. `use super::stats;` is already at the top of the module.

<details><summary>Solution</summary>

```rust
pub fn summary(values: &[f64]) -> String {
    let (Some(mean), Some(range)) = (stats::mean(values), stats::range(values)) else {
        return String::from("no data");
    };
    format!("mean={mean} range={range}")
}
```
`super::stats` climbs to the parent module, where `stats` is declared. `let … else` ([lesson 09](09_enums_and_pattern_matching.md)) handles the empty case, and `{}` prints `3.0` as `3`, so `[1, 2, 3, 6]` gives `"mean=3 range=5"`.
</details>

## Recap

- A **crate** is one compilation unit (binary: `main.rs`, library: `lib.rs`); a **package** is described by `Cargo.toml`; a **workspace** groups packages with one lock file and one `target/`.
- **Modules** form a tree inside a crate; the file system mirrors it, and a file counts only after `mod name;` declares it.
- Everything is **private by default**; `pub`, `pub(crate)` and `pub(super)` open it up, and struct fields need their own `pub`.
- Paths start at `crate::`, `self::` or `super::`; `use` brings names into scope (`as` renames, `pub use` re-exports).
- `Cargo.toml` lists dependencies with semver requirements (`"1.2.3"` means compatible with 1.2.3); `Cargo.lock` pins the exact versions.
- One tool covers the workflow: `cargo check`, `build`, `run`, `test`, `doc`, `fmt`, `clippy`.

## Go deeper

- [The Rust Book — 7. Managing Growing Projects with Packages, Crates, and Modules](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html) — the canonical walkthrough of this lesson.
- [The Rust Book — 14. More about Cargo and Crates.io](https://doc.rust-lang.org/book/ch14-00-more-about-cargo.html) — release profiles, publishing, workspaces.
- [Rust by Example — Modules](https://doc.rust-lang.org/rust-by-example/mod.html) — visibility, `use`, `super` and `self`, runnable.
- [The Cargo Book](https://doc.rust-lang.org/cargo/) — the reference for every command and manifest key.
- [The Cargo Book — Specifying Dependencies](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html) — version requirements, paths, features.
- [The Rust Reference — Visibility and privacy](https://doc.rust-lang.org/reference/visibility-and-privacy.html) — the exact rules behind `pub` and `pub(crate)`.
- [Rust error index — E0603](https://doc.rust-lang.org/error_codes/E0603.html) — using a private item.

**Next:** [02-intermediate · lesson 01 — Generics](../02-intermediate/01_generics.md).
