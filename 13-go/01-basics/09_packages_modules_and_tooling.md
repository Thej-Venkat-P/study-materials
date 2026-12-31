# Packages, modules and tooling — from a folder to a versioned module

**13 · Go › Basics · Lesson 09** · ~75 min · Level: Core · Prerequisites: [Why Go, and setting it up](01_why_go_and_setup.md), [Structs, methods and pointers](06_structs_methods_and_pointers.md), [Errors, defer and panic](08_errors_defer_and_panic.md), [Python modules, packages and environments](../../01-python/01-basics/14_modules_packages_and_envs.ipynb), [Rust modules, crates and Cargo](../../09-rust/01-basics/12_modules_crates_and_cargo.md) · updated: 2026-12-30

> **Run the example** (from `13-go/code`): `go run ./examples/b09...`
> **Check your exercises:** `go test ./exercises/b09...`, one exercise only: `go test ./exercises/b09... -run TestMayImport` · solutions in `code/solutions/b09_packages_modules_and_tooling/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Split a program into packages, and decide what other packages can see.
- Protect code with a folder called `internal`.
- Say in which order packages are initialised, and why Go forbids import cycles.
- Read `go.mod` and `go.sum`, and explain what each line is for.
- Work out which version of a dependency Go picks, and compare that with pip and Cargo.
- Work on two modules at once with a workspace.
- Use the tools: `go vet`, `staticcheck`, `go fix`, `go doc`, `gopls`, `govulncheck`.

## Big picture

Three words keep coming up:

| Word | What it is | Python | Rust |
|---|---|---|---|
| **package** | one folder of `.go` files that belong together | a module or a package | a module (`mod`) |
| **module** | a tree of packages with one `go.mod`, versioned as a unit | a project with `pyproject.toml` | a crate with `Cargo.toml` |
| **workspace** | several modules on your disk, used together | – | a Cargo workspace |

Think of a book. A package is a chapter, a module is the book with its edition number, and `go.mod` is the list of other books that it cites, each with its edition.

Python needs a virtual environment for each project, because `site-packages` holds one version of each package. Go keeps all versions side by side in one cache, and `go.mod` says which ones your program uses. So there's nothing to activate.

## 1. Packages and exported names

All `.go` files of a folder form one package and see each other's names without an import. The first line of each file, `package greet`, gives the name. For other packages, one rule decides: **a name that starts with a capital letter is exported.** The rule holds for functions, types, constants, variables, fields and methods.

```go
// DefaultLanguage is used when a language is unknown.
const DefaultLanguage = "en"

// Greeter greets people in one language. Create it with New.
type Greeter struct {
	word  string // small letter: visible only in this package
	Count int    // capital letter: visible everywhere
}
```

The example uses this package:

```go
g := greet.New("de")
fmt.Println(g.Hello("Ada"), g.Hello("Bob"), g.Count)
fmt.Println(greet.New("xx").Hello("Cleo"), greet.DefaultLanguage)
```

```text
Hallo, Ada! Hallo, Bob! 2
Hello, Cleo! en
```

**What just happened:** `main` can read `g.Count` but not `g.word`. The compiler refuses names with a small letter:

```console
undefined: shop.open
c.items undefined (cannot refer to unexported field items)
```

In Python, `_name` is a polite request. In Go it's a rule. In Rust, privacy works per module and you write `pub`. In Go the border is the package, so all files in the folder can see everything.

Choose short names for packages, in small letters, and don't repeat them: `greet.New` reads better than `greet.NewGreeter`. An import that you don't use is an error: `"os" imported and not used`.

## 2. Import path and package name

You import a **path** and use a **name**. The path is the module path plus the folder:

```go
import (
	crand "crypto/rand" // a name of our own, because both packages are called rand
	"fmt"
	"go/version"
	"math/rand/v2"
	"runtime/debug"

	"example.com/studygo/examples/b09_packages_modules_and_tooling/greet"
)
```

```go
r := rand.New(rand.NewPCG(1, 2)) // math/rand/v2, always the same numbers
fmt.Println(r.IntN(100), r.IntN(100), r.IntN(100))
fmt.Println(len(crand.Text()), "random letters and digits for a secret")
```

```text
76 61 78
26 random letters and digits for a secret
```

**What just happened:** `math/rand/v2` is imported by its path, but the package is called `rand`. `v2` belongs to the version, not to the name (section 6). `crypto/rand` has the same package name, so it got another one, `crand`, for this file.

Paths are always complete. There's no `from . import x`. A path outside the standard library starts with a domain name, because Go finds the code through it: `golang.org/x/sync`, `github.com/…`. You don't have to upload a module. The `example.com` of this course is a domain reserved for examples.

## 3. `internal`: visible to your module only

An exported name is a promise to everybody. What about a helper package that your own packages share, but nobody else should use? Put it below a folder called `internal`.

```mermaid
flowchart LR
    M["main"] -->|"allowed"| G["greet"]
    G -->|"allowed"| W["greet/internal/words"]
    M -. "not allowed" .-> W
```

The rule: code in `x/internal/…` can be imported only from `x` and the folders below it. The compiler enforces it:

```console
package example.com/site/blog
	blog/main.go:3:8: use of internal package example.com/site/shop/internal/db not allowed
```

**What just happened:** `greet` may use `words`, because `greet` is the parent of `internal`. `main` isn't below `greet`, so it may not.

If in doubt, start with `internal`. You can move a package out later without breaking anyone. The other direction breaks every user. An `internal` folder at the top of the module hides a package from all other modules.

## 4. Initialisation and import cycles

Before `main` starts, Go initialises all packages: first the package-level variables, then the functions called `init`. A package may have several of them, and nobody can call them.

```go
func init() { fmt.Println("init: words") }
```

```text
init: words
init: greet
init: main
```

**What just happened:** `main` imports `greet`, and `greet` imports `words`. A package is ready only when all its imports are, so the order starts at the bottom. Each package is initialised once, even if ten others import it.

Use `init` rarely. It runs in every test and can't return an error. For a table like `words.ByLanguage` a package variable is enough, and for everything else a `New` function is easier to follow. You'll see imports such as `_ "modernc.org/sqlite"`. The `_` means: I need only the `init` of that package, which registers a database driver.

The order works only if there's no circle. That's one reason why Go refuses one:

```console
package example.com/shop/a
	imports example.com/shop/b from a.go
	imports example.com/shop/a from b.go: import cycle not allowed
```

Python would start and perhaps fail later with a half-loaded module. In Go you have to break the circle: move the shared part into a third package, or let one side declare a small interface ([lesson 07](07_interfaces.md)) instead of importing the other. If two packages need each other all the time, they're probably one package.

## 5. `go.mod` and `go.sum`

This is `go.mod` in `13-go/code`, shortened (December 2026):

```console
module example.com/studygo

go 1.27.0

require (
	golang.org/x/sync v0.25.0
	golang.org/x/time v0.16.0
	modernc.org/sqlite v1.64.0
)

require (
	golang.org/x/sys v0.49.0 // indirect
)
```

| Line | Meaning |
|---|---|
| `module` | the path at which the imports of this module start |
| `go` | the oldest Go version that may build the module, and the language version |
| `require` | a dependency and the **lowest** version that you accept |
| `// indirect` | no package of your module imports it directly, another dependency needs it |
| `replace` | use a different version or a folder on disk instead |

(The three packages in the first block are imported by later lessons and projects. `golang.org/x/sys` is there because the SQLite package needs it.)

`go.sum` holds checksums:

```console
golang.org/x/time v0.16.0 h1:vMb6ptszcQMkcwiRTAuNNU50gom6++Q/6gY2hDM6VDE=
golang.org/x/time v0.16.0/go.mod h1:rVKOqvZeKvrDKTQiAHJ7wmwP0RzleSphoEA9RcdLA0s=
```

One line is for the whole module, the other for its `go.mod` alone. If a download doesn't match, the build stops. `go.sum` isn't a lock file: it doesn't decide which version is used, it only proves that you got the same bytes as last time. Commit both files.

The commands around these files (don't run them in the course module, which has its packages already):

```console
$ go mod init example.com/shop            # a new module in this folder
$ go get golang.org/x/time@latest         # add or upgrade a dependency
$ go get golang.org/x/time@v0.15.0        # exactly this version
$ go get -u ./...                         # upgrade everything that the module uses
$ go mod tidy                             # add what is missing, remove what isn't used
$ go install honnef.co/go/tools/cmd/staticcheck@latest   # a program, not a dependency
```

`go build` never changes `go.mod`. If something is missing, it tells you what to type:

```console
main.go:3:8: no required module provides package golang.org/x/text/language; to add it:
	go get golang.org/x/text/language
```

## 6. Versions, and how Go picks one

A version is a Git tag like `v1.4.2`: major, minor, patch. A new **major** version may break callers, a **minor** one adds things, a **patch** repairs. Versions `v0.x` promise nothing.

Go takes the major version seriously. From version 2 on, it's part of the module path: `example.com/greet` and `example.com/greet/v2` are two different modules. Both can be in the same program, for example because two of your dependencies disagree. And an upgrade to `v2` never happens by accident, because you have to change the import.

For everything else, Go uses **minimal version selection**. Suppose your program needs `web` and `db`, and both need `log`:

```mermaid
flowchart LR
    M["your module"] -->|"requires"| W["web v1.2.0"]
    M -->|"requires"| D["db v1.5.0"]
    W -->|"requires"| L3["log v1.3.0"]
    D -->|"requires"| L4["log v1.4.0<br/>SELECTED"]
    N["log v1.9.0<br/>newest, nobody asks for it"]
```

Every arrow means "at least this version". Go follows all arrows and takes the highest version that somebody asked for: `log v1.4.0`. It ignores `v1.9.0`, because nobody requires it. So "minimal" means the lowest version that satisfies everybody.

| | pip | Cargo | Go |
|---|---|---|---|
| You write | a range, `log>=1.3` | `log = "1.3"`, which allows all of 1.x from there | a minimum, `log v1.3.0` |
| It picks | the newest that fits | the newest that fits | the lowest that satisfies everybody |
| Somebody publishes a new version | your next fresh install may differ | it may differ too, unless there's a `Cargo.lock` | nothing changes until you run `go get` |
| You need a lock file | yes, from an extra tool or `pip freeze` | yes, `Cargo.lock` | no, `go.mod` is enough |
| Two major versions in one program | no | yes | yes, with `/v2` in the path |

The price: you don't get bug fixes by themselves. Run `go get -u=patch ./...` now and then, and let `govulncheck` tell you what is urgent.

Compare versions with a function made for it, never as text:

```go
a, b := "go1.9", "go1.27.5"
fmt.Println(a < b, version.Compare(a, b) < 0)
```

```text
false true
```

**What just happened:** as text, "9" comes after "2", so `a < b` is false. `version.Compare` from the package `go/version` knows that 9 is less than 27. Exercise 3 asks you to do this for module versions.

A Go binary remembers what it was made of. The example prints its own data with `debug.ReadBuildInfo`, and `go version -m file` shows it for any Go program:

```text
module:  example.com/studygo
modules used by this program: 0
```

## 7. Workspaces: two modules at once

You're writing `app` and a library `greet`, two modules in two folders. `app` should use your local, unpublished `greet`. Without help, Go knows nothing about the folder next door:

```console
$ cd app
$ go run .
main.go:6:2: no required module provides package example.com/greet; to add it:
	go get example.com/greet
```

A workspace joins the folders:

```console
$ cd ..
$ go work init ./app ./greet
$ cat go.work
go 1.27.5

use (
	./app
	./greet
)
$ go run ./app
Hello, Ada!
```

**What just happened:** with `go.work` in the parent folder, both modules count as "mine", and imports between them use the files on disk. No `go.mod` was changed. Set `GOWORK=off` to build as if the file weren't there.

Usually you **don't commit** `go.work`, because it describes your disk and not the project. The older way is a line `replace example.com/greet => ../greet` in `go.mod`. It's easily committed by mistake.

## 8. The `go` line and the `toolchain` line

Since Go 1.21, the `go` line is a real minimum. If your Go is older, there are two possibilities. Normally (`GOTOOLCHAIN=auto`) the command downloads the newer version and uses it for this module. With `GOTOOLCHAIN=local` it stops:

```console
go: go.mod requires go >= 1.99.0 (running go 1.27.5; GOTOOLCHAIN=local)
```

The line also switches language features on. With `go 1.25.0`, `new(0)` doesn't compile, even with Go 1.27 installed.

A second line, `toolchain go1.27.5`, is a **suggestion** for people who work on this module: "use at least this one". Modules that depend on yours ignore it. A library should keep its `go` line as low as possible, because that line forces all users to upgrade. Since Go 1.25 the `go` command no longer adds a `toolchain` line on its own when it updates the `go` line.

`go mod init` writes the version that you have installed. (Go 1.26.0 wrote an older one. [Go 1.26.1 changed that back](https://github.com/golang/go/issues/77860), but the 1.26 release notes still describe the short-lived rule.)

## 9. The tools

**`go vet`** looks for code that compiles but is probably wrong. `go test` runs a part of these checks by itself. **`staticcheck`** isn't part of Go, but it's widely used and finds more. One file, two answers:

```console
$ go vet .
main.go:9:14: fmt.Printf format %d has arg "tea" of wrong type string
$ staticcheck .
main.go:9:13: Printf format %d has arg #1 of wrong type string (SA5009)
main.go:11:2: TrimSpace doesn't have side effects and its return value is ignored (SA4017)
```

**`go fix`** updates old code to newer forms. It was rewritten in Go 1.26 and works on the same framework as `go vet`. Look first with `-diff`, then run it without. A part of a real answer:

```console
$ go fix -diff ./...
-func show(v interface{}) { fmt.Println(v) }
+func show(v any) { fmt.Println(v) }

-	sort.Slice(names, func(i, j int) bool { return names[i] < names[j] })
-	for i := 0; i < len(names); i++ {
+	slices.Sort(names)
+	for i := range names {

-	var pathErr *fs.PathError
-	if errors.As(err, &pathErr) {
+	if pathErr, ok := errors.AsType[*fs.PathError](err); ok {
```

It respects the `go` line. With `go 1.20` in `go.mod`, the same command proposed only the change to `any`.

**`go doc`** shows documentation in the terminal. The text is the comment directly above each exported name, and that's why such comments start with the name:

```console
$ go doc ./examples/b09_packages_modules_and_tooling/greet Greeter.Hello
package greet // import "example.com/studygo/examples/b09_packages_modules_and_tooling/greet"

func (g *Greeter) Hello(name string) string
    Hello returns a greeting for name and counts it.
```

`go doc -http` (since 1.25) opens the pages in a browser. For published modules, the same text is on [pkg.go.dev](https://pkg.go.dev/).

**`gopls`** is the language server behind VS Code and other editors: completion, renaming, imports added when you save. You rarely start it yourself.

**`govulncheck`** compares your dependencies with the vulnerability database of the Go project. It also checks whether your code really calls the affected functions, so the list is short and worth reading. It's a separate program (`go install golang.org/x/vuln/cmd/govulncheck@latest`) and asks a server for the data. Run it in your CI, because new entries appear even if your code doesn't change.

## From Python and Rust

| Task | Python | Rust | Go |
|---|---|---|---|
| Project file | `pyproject.toml` | `Cargo.toml` | `go.mod` |
| Exact versions | a lock file of your tool | `Cargo.lock` | follow from `go.mod`; `go.sum` checks the bytes |
| Add a package | `pip install x` | `cargo add x` | `go get example.com/x` |
| Where packages come from | PyPI | crates.io | the repository in the path, through a proxy |
| Isolation | a virtual environment | per project | per module, nothing to activate |
| Make a name visible | everything is visible | `pub` | capital letter |
| Visible in the project only | `_name`, a convention | `pub(crate)` | folder `internal` |
| Import cycle | allowed, may fail at run time | allowed inside a crate | compile error |
| Code that runs on import | the whole file | none | variables and `init` |
| Formatter and linter | `ruff`, `black` | `cargo fmt`, `cargo clippy` | `gofmt`, `go vet`, `staticcheck` |
| Documentation | docstrings, `help(x)` | `///`, `cargo doc` | comments, `go doc x` |

**The shift from Python.** A folder is the unit, not a file. You never import "from a file", and splitting a file in two changes nothing for anyone. There's no environment to create. And importing a package runs almost nothing, so there's no `if __name__ == "__main__":`. A program is a package called `main` with a function `main`.

**The shift from Rust.** There's no `mod` tree to write down, because the folders are the tree. Packages are much smaller than crates, so you'll have many of them, and cycles are forbidden at this level. That hurts at first: in Rust, two modules of a crate may use each other. Visibility has only two levels plus `internal`. And without a lock file, "why did this version change?" has one answer: somebody changed `go.mod`.

## Visualize it

What happens to one line in your `import` block:

```mermaid
flowchart TD
    A["import path"] --> B{"standard library?"}
    B -- "yes" --> Z["compile it, or take it<br/>from the build cache"]
    B -- "no" --> C{"in this module or in<br/>a module of go.work?"}
    C -- "yes" --> Z
    C -- "no" --> D{"does go.mod require a<br/>module with this path?"}
    D -- "no" --> E["error: no required module<br/>provides package"]
    D -- "yes" --> F["pick the version<br/>minimal version selection"]
    F --> G{"in the module cache?"}
    G -- "no" --> H["download it and<br/>compare with go.sum"]
    H --> Z
    G -- "yes" --> Z
```

**Reading the diagram:** only one box touches the network, and only once per version. The error box is the one you'll meet most often, and its message already contains the right `go get`. A build with the same `go.mod` always takes the same way and ends at the same versions.

## Common mistakes

- **Editing versions in `go.mod` by hand and forgetting the rest.** → `go get module@version` also raises the versions that the new one needs.
- **Not committing `go.sum`.** Others can't verify their downloads, and their builds stop. → Commit it together with `go.mod`.
- **Committing `go.work` or a `replace` with a local folder.** It builds only on your machine. → Keep `go.work` out of Git, remove the `replace` before you publish.
- **A package called `utils` or `common`.** The name says nothing, everybody imports it, and cycles follow. → Name packages after what they provide.
- **Hiding work in `init`.** Tests get slow, and errors have no way out. → Write a function and call it in `main`.
- **Releasing `v2.0.0` without changing the module path.** Users can't get it. → Add `/v2` to the `module` line and to the imports.
- **Upgrading Go and leaving the `go` line alone, then wondering why a new feature doesn't compile.** → The `go` line decides about the language.

## Interview corner

**Q1. What is the difference between a package and a module?**

<details><summary>Answer</summary>

A package is a folder of `.go` files that are compiled together. It's the unit of imports and of visibility. A module is a tree of packages with a `go.mod` at the top. It's the unit of versions and downloads. A repository usually holds one module.
</details>

**Q2. How does Go control visibility?**

<details><summary>Answer</summary>

Names with a capital first letter are exported, all others are visible only inside their package. This includes struct fields and methods. For packages there's the folder `internal`: only code below its parent folder may import what's inside.
</details>

**Q3. Explain minimal version selection.**

<details><summary>Answer</summary>

Each `go.mod` names minimum versions. Go collects all requirements, direct and indirect, and picks for each module the highest version that somebody requires. It doesn't look for newer releases. So builds are repeatable without a lock file, and an upgrade happens only when somebody asks for it with `go get`. pip and Cargo take the newest version that fits and need a lock file to stay stable.
</details>

**Q4. What is `go.sum` for? Is it a lock file?**

<details><summary>Answer</summary>

No. It holds checksums of module contents and of `go.mod` files. When a module is downloaded, Go compares the checksum and stops if it differs. That protects you against a changed or manipulated release. The selected versions follow from the `go.mod` files.
</details>

**Q5. Why does version 2 of a module need `/v2` in its path?**

<details><summary>Answer</summary>

The rule is: if two packages have the same import path, the newer one must be compatible with the older one. Version 2 isn't, so it needs a new path. This lets both versions exist in one program, and nobody is moved to version 2 by an automatic upgrade. Versions 0 and 1 have no suffix.
</details>

**Q6. Two packages import each other and the compiler complains. What do you do?**

<details><summary>Answer</summary>

Three ways: move the types that both need into a third package; let one side define a small interface and get the other passed in at start-up; or merge the packages, if they can't be understood alone. An import cycle is usually a sign that the border between the two is in the wrong place.
</details>

**Q7. What is the difference between the `go` line and the `toolchain` line?**

<details><summary>Answer</summary>

The `go` line is the minimum version for everybody who builds or imports the module, and it sets the language version. The `toolchain` line suggests a version for work in this module only, and dependents ignore it. With the default setting, an older `go` command downloads the needed toolchain.
</details>

## Exercises

You'll build small versions of the rules that the `go` command follows. Open `code/exercises/b09_packages_modules_and_tooling/exercises.go`. All tests fail at the start.

### Exercise 1 — is it exported? (easy)

`Exported(name)` says whether other packages can use the name. "Élan" is exported, "_Hello" isn't. [Lesson 05](05_strings_runes_and_bytes.md) showed how to get the first rune of a string. (`TestExported`)

<details><summary>Solution</summary>

```go
func Exported(name string) bool {
	first, _ := utf8.DecodeRuneInString(name)
	return unicode.IsUpper(first)
}
```
`name[0]` would be a byte, and "É" has two. For an empty string, `DecodeRuneInString` returns the replacement character, which isn't a capital letter. The standard library has this function as `token.IsExported`.
</details>

### Exercise 2 — the import path of a version (easy)

`ImportPath("example.com/greet", "v2.1.0")` is `example.com/greet/v2`. For `v0` and `v1` the path stays as it is. (`TestImportPath`)

<details><summary>Solution</summary>

```go
func ImportPath(module, version string) string {
	major, _, _ := strings.Cut(version, ".")
	if major == "v0" || major == "v1" {
		return module
	}
	return module + "/" + major
}
```
`strings.Cut` splits at the first dot. Checking only the second character would go wrong for `v10.1.0`.
</details>

### Exercise 3 — compare versions (medium)

`CompareVersions(a, b)` returns -1, 0 or +1. `v1.10.0` is newer than `v1.9.0`, and `v1.2.0-rc.1` is older than `v1.2.0`. Compare two pre-releases of the same version as text (the real rule has more steps). (`TestCompareVersions`)

<details><summary>Solution</summary>

```go
func CompareVersions(a, b string) int {
	numbersA, preA, isPreA := strings.Cut(strings.TrimPrefix(a, "v"), "-")
	numbersB, preB, isPreB := strings.Cut(strings.TrimPrefix(b, "v"), "-")
	if c := slices.Compare(numbers(numbersA), numbers(numbersB)); c != 0 {
		return c
	}
	switch {
	case isPreA && !isPreB:
		return -1
	case !isPreA && isPreB:
		return 1
	}
	return cmp.Compare(preA, preB)
}

// numbers turns "1.10.0" into [1 10 0].
func numbers(version string) []int {
	var out []int
	for part := range strings.SplitSeq(version, ".") {
		n, _ := strconv.Atoi(part)
		out = append(out, n)
	}
	return out
}
```
`slices.Compare` compares element by element, like tuples in Python. `strings.SplitSeq` (since Go 1.24) gives the parts one by one without building a slice; `strings.Split` works as well. In real code use the package `golang.org/x/mod/semver`.
</details>

### Exercise 4 — the rule for internal (medium)

`MayImport(importer, path)` says whether `importer` may import `path`. Careful: `example.com/shopping` isn't below `example.com/shop`, and `internals` is an ordinary name. If the path contains `internal` twice, the last one decides. (`TestMayImport`)

<details><summary>Solution</summary>

```go
func MayImport(importer, path string) bool {
	parts := strings.Split(path, "/")
	for i, part := range slices.Backward(parts) {
		if part == "internal" { // the last one decides
			parent := strings.Join(parts[:i], "/")
			return importer == parent || strings.HasPrefix(importer, parent+"/")
		}
	}
	return true
}
```
The slash in `parent+"/"` is the important character. Without it, `example.com/shopping` would pass.
</details>

### Exercise 5 — the order of initialisation (medium)

The specification says: sort all packages by import path. In each step, take the first one that isn't initialised yet and whose imports all are. Return the order, or `ErrCycle` if you get stuck. (`TestInitOrder`)

<details><summary>Solution</summary>

```go
func InitOrder(imports map[string][]string) ([]string, error) {
	waiting := slices.Sorted(maps.Keys(imports))
	var order []string
	for len(waiting) > 0 {
		i := slices.IndexFunc(waiting, func(pkg string) bool {
			return !slices.ContainsFunc(imports[pkg], func(dep string) bool {
				return !slices.Contains(order, dep)
			})
		})
		if i < 0 {
			return nil, ErrCycle // everybody waits for somebody
		}
		order = append(order, waiting[i])
		waiting = slices.Delete(waiting, i, i+1)
	}
	return order, nil
}
```
"All imports are done" is written as "no import is missing", because the package `slices` has `ContainsFunc` but no "all". This is a topological sort in its simplest form. For large graphs, count the open imports of each package instead of searching again (Kahn's algorithm, lesson 10 of the data-structures section).
</details>

### Exercise 6 — minimal version selection (hard)

`SelectVersions(main, requires)` gets the requirements of your module and the `go.mod` of all other modules. Return the selected version of each module. Follow only versions that somebody requires, and don't run in circles. (`TestSelectVersions`)

<details><summary>Solution</summary>

```go
func SelectVersions(main []Module, requires map[Module][]Module) map[string]string {
	selected := map[string]string{}
	seen := map[Module]bool{}
	todo := slices.Clone(main)
	for len(todo) > 0 {
		m := todo[len(todo)-1]
		todo = todo[:len(todo)-1]
		if seen[m] {
			continue
		}
		seen[m] = true
		if old, ok := selected[m.Path]; !ok || CompareVersions(m.Version, old) > 0 {
			selected[m.Path] = m.Version
		}
		todo = append(todo, requires[m]...)
	}
	return selected
}
```
It's a depth-first search that keeps a maximum per module. No version is ever taken back, so there's no backtracking. Finding versions for pip or Cargo is much harder, because ranges can contradict each other.
</details>

## Recap

- A package is a folder, a module is a versioned tree of packages with a `go.mod`.
- A capital first letter exports a name. The folder `internal` limits who may import a package.
- Packages are initialised from the bottom up, each one once. Import cycles don't compile.
- `go.mod` holds minimum versions, `go.sum` holds checksums. Commit both.
- Go picks the lowest version that satisfies everybody, so new releases don't change your build. From version 2 on, the major version is part of the path.
- `go.work` joins modules on your disk. Don't commit it.
- The `go` line is a minimum and decides about language features. The `toolchain` line is a suggestion.
- Run `go vet` and `staticcheck` all the time, `go fix -diff` after an upgrade, `govulncheck` in CI.

## Go deeper

- [Go Modules Reference](https://go.dev/ref/mod) — the complete rules for `go.mod`, versions and workspaces.
- [Minimal Version Selection](https://research.swtch.com/vgo-mvs) — Russ Cox explains the algorithm with pictures.
- [Organizing a Go module](https://go.dev/doc/modules/layout) — which folders you need, and which you don't.
- [Package names](https://go.dev/blog/package-names) — short advice on good and bad names.
- [Getting started with multi-module workspaces](https://go.dev/doc/tutorial/workspaces) — a tutorial that you can follow in ten minutes.
- [Using go fix to modernize Go code](https://go.dev/blog/gofix) — what the rewritten command can do (2026).
- [Go Vulnerability Management](https://go.dev/doc/security/vuln/) — how `govulncheck` and its database work.
- [Dependency Resolution in Cargo](https://doc.rust-lang.org/cargo/reference/resolver.html) — the other approach, for comparison.
- LeetCode, in this order: [Compare Version Numbers](https://leetcode.com/problems/compare-version-numbers/) (Medium) · [Course Schedule](https://leetcode.com/problems/course-schedule/) (Medium) · [Course Schedule II](https://leetcode.com/problems/course-schedule-ii/) (Medium).

**Next:** [02-intermediate · lesson 01 — Generics](../02-intermediate/01_generics.md).
