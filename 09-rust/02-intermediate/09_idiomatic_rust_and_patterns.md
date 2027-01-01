# Idiomatic Rust and patterns — writing code the way Rust programmers do

**09 · Rust › Intermediate · Lesson 09** · ~75 min · Level: Core · Prerequisites: [Lesson 02 — Traits](02_traits.md), [Lesson 05 — Iterators](05_iterators.md), [Lesson 06 — Smart pointers](06_smart_pointers_and_interior_mutability.md), [Lesson 07 — Testing, docs and tooling](07_testing_docs_and_tooling.md), [Lesson 11 — Error handling](../01-basics/11_error_handling.md) · updated: 2026-11-12

> **Run the example:** `cargo run -p examples --bin i09_idiomatic_rust_and_patterns` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises idiomatic_rust_and_patterns` · solutions in `code/solutions/src/idiomatic_rust_and_patterns.rs` (`cargo test -p solutions`)

## What you'll learn

- Use the **newtype** pattern to make wrong code fail to compile.
- Build objects with **`Default`**, struct update syntax and the **builder** pattern.
- Convert with **`From`/`Into`**, **`TryFrom`/`TryInto`** and **`AsRef`**, and see how `?` uses `From`.
- Replace `match` and manual loops with **`Option`/`Result` combinators** and iterator chains.
- Design function signatures that **borrow** the most general type (`&str`, `&[T]`).
- Use **RAII** (`Drop` guards) and **typestate** to make cleanup and valid sequences automatic.
- Read common **clippy** suggestions as small lessons in idiom.

## Big picture

Code can be correct and still not "feel like Rust". **Idiomatic** code uses the language's own habits: types that carry meaning, constructors that cannot be misused, and iterators instead of index juggling. These habits are not decoration. Each one moves a mistake from "found in production" to "found by the compiler", which is the whole bargain of Rust.

Analogy: a woodworker's jig. The jig is not part of the table; it is a small guide that makes the wrong cut impossible. Newtypes, builders, guards and typestate are jigs for your API.

| Pattern | Problem it solves | Core feature used |
|---|---|---|
| Newtype | mixing up values of the same raw type (user id versus order id) | a one-field tuple struct |
| `Default` and builder | structs with many optional settings | `Default`, methods that take and return `self` |
| `From` / `TryFrom` | conversions that may or may not fail | conversion traits |
| Combinators | nested `match` on `Option` and `Result` | methods like `map`, `and_then`, `ok_or` |
| Borrowed parameters | functions that accept only one owner type | `&str`, `&[T]`, `AsRef` |
| RAII guard | forgotten cleanup on early return | `Drop` |
| Typestate | calling operations in the wrong order | generic marker types |

## 1. The newtype pattern

A **newtype** is a tuple struct with one field that wraps an existing type: `struct UserId(u32);`. At run time it costs nothing (it has the same layout as the `u32`). At compile time it is a **different type**, so the compiler stops you from confusing them:

```rust
struct UserId(u32);
struct OrderId(u32);

fn load_user(id: UserId) -> String { format!("user #{}", id.0) }

let order = OrderId(42);
println!("{}", load_user(order));
```

```text
error[E0308]: mismatched types
  --> i09_newtype_mix.rs:10:30
   |
10 |     println!("{}", load_user(order));
   |                    --------- ^^^^^ expected `UserId`, found `OrderId`
   |                    |
   |                    arguments to this function are incorrect
   |
note: function defined here
  --> i09_newtype_mix.rs:4:4
   |
 4 | fn load_user(id: UserId) -> String {
   |    ^^^^^^^^^ ----------
```

**How to read it:** both wrap a `u32`, yet `OrderId` is not accepted where `UserId` is expected. In Python, `user_id` and `order_id` are both `int`, and a swap passes silently (`typing.NewType` exists but only a type checker such as mypy notices; the interpreter does not).

Newtypes also let you attach behaviour and units to a bare number: `Meters(f64)` and `Feet(f64)` cannot be added by accident, and you implement exactly the operations that make sense. A newtype is also the standard workaround for the **orphan rule** (you may implement a foreign trait only for your own type; the advanced traits lesson returns to this).

```rust
struct Meters(f64);
struct Feet(f64);

impl From<Feet> for Meters {
    fn from(f: Feet) -> Meters { Meters(f.0 * 0.3048) }
}

let feet = Feet(10.0);
let meters: Meters = feet.into();
```

```text
== 1. newtype: same data, different meaning ==
  10 ft = Meters(3.048)
  total = Meters(2.4144)
  UserId(7) is a distinct type from a plain u32: 7
```

**What just happened:** the conversion between the two unit types is explicit code (`From<Feet> for Meters`), written once. `f.0` reads the first (only) field of a tuple struct. `total_length(&[Meters(1.5), Meters::from(Feet(3.0))])` gave 1.5 + 0.9144 = 2.4144.

## 2. `Default`, struct update syntax and the builder

When a struct has many fields with sensible defaults, implement (or `#[derive]`) **`Default`**. Then `..Default::default()` — **struct update syntax** — fills the remaining fields:

```rust
#[derive(Debug, Clone, PartialEq)]
struct Server { host: String, port: u16, workers: usize, tls: bool }

impl Default for Server {
    fn default() -> Self {
        Server { host: "localhost".to_string(), port: 8080, workers: 4, tls: false }
    }
}

let custom = Server { port: 9000, tls: true, ..Default::default() };
```

```text
== 2. Default, struct update and the builder ==
  struct update: Server { host: "localhost", port: 9000, workers: 4, tls: true }
```

**What just happened:** we named the two fields we care about and took the other two from `Default`. Python's equivalent is keyword arguments with default values, or `dataclass` fields with defaults.

Rust has no keyword arguments and no overloaded constructors, so for configuration with validation, the idiom is the **builder pattern**: a separate builder struct whose setter methods **take `self` by value and return `Self`**, so calls chain, and a final `build()` that validates and returns a `Result`.

```rust
#[derive(Default)]
struct ServerBuilder { host: Option<String>, port: Option<u16>, workers: Option<usize>, tls: bool }

impl ServerBuilder {
    fn host(mut self, host: &str) -> Self { self.host = Some(host.to_string()); self }
    fn port(mut self, port: u16) -> Self { self.port = Some(port); self }
    fn build(self) -> Result<Server, String> {
        let defaults = Server::default();
        let port = self.port.unwrap_or(defaults.port);
        if port == 0 { return Err("port must not be 0".to_string()); }
        Ok(Server { host: self.host.unwrap_or(defaults.host), port, /* ... */ })
    }
}

let built = ServerBuilder::default().host("example.org").port(443).tls(true).build();
```

```text
  builder:       Ok(Server { host: "example.org", port: 443, workers: 4, tls: true })
  bad builder:   Err("port must not be 0")
```

**What just happened:** each setter consumed the builder and handed it back, so the chain reads like named arguments. `build()` is the single place where validation happens, so an invalid `Server` can never exist. (The example file has the full code.) Because the setters take `self`, a builder cannot be reused after a call unless it is stored back, and the compiler says so:

```rust
let b = Builder { name: String::new() };
let _configured = b.name("x");
let _again = b.name("y");
```

```text
error[E0382]: use of moved value: `b`
  --> i09_builder_moved.rs:15:18
   |
13 |     let b = Builder { name: String::new() };
   |         - move occurs because `b` has type `Builder`, which does not implement the `Copy` trait
14 |     let _configured = b.name("x");
   |                         --------- `b` moved due to this method call
15 |     let _again = b.name("y");
   |                  ^ value used here after move
   |
note: `Builder::name` takes ownership of the receiver `self`, which moves `b`
  --> i09_builder_moved.rs:6:17
   |
 6 |     fn name(mut self, name: &str) -> Self {
   |                 ^^^^
```

**How to read it:** the `note:` names the cause: a method with `self` (not `&self`) takes ownership. Chain the calls, or use `&mut self` setters returning `&mut Self` if you want a reusable builder (the standard library's `std::process::Command` does that).

## 3. Conversions: `From`, `TryFrom`, `AsRef`

Rust spells conversion with traits, and the naming tells you the cost and the failure mode:

| Trait | Method | Can fail? | Use |
|---|---|---|---|
| `From<T>` / `Into<U>` | `U::from(t)` / `t.into()` | no | lossless conversion |
| `TryFrom<T>` / `TryInto<U>` | `U::try_from(t)` / `t.try_into()` | yes: `Result` | checked or narrowing conversion |
| `AsRef<T>` | `x.as_ref()` | no | cheap reference-to-reference view |
| `FromStr` | `s.parse()` | yes | text to value ([lesson 08](08_strings_text_and_formatting_deep_dive.md)) |

Implement **`From`** and you get **`Into`** for free. Implement `TryFrom` when the conversion can fail. Trying `.into()` where only a checked conversion makes sense does not compile:

```rust
let big: i32 = 300;
let small: u8 = big.into();
```

```text
error[E0277]: the trait bound `u8: From<i32>` is not satisfied
    --> i09_intofail.rs:3:25
     |
   3 |     let small: u8 = big.into();
     |                         ^^^^ the trait `From<i32>` is not implemented for `u8`
     |
     = note: required for `i32` to implement `Into<u8>`
```

(The real message also lists other `From` implementations; trimmed.) **How to read it:** the standard library deliberately has **no** `From<i32> for u8`, because 300 does not fit. The honest API is `u8::try_from(big)`, which returns a `Result`. Here is our own checked conversion:

```rust
struct Percent(u8);

impl TryFrom<i32> for Percent {
    type Error = String;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        if (0..=100).contains(&value) {
            Ok(Percent(value as u8))
        } else {
            Err(format!("{value} is not between 0 and 100"))
        }
    }
}
```

```text
== 3. From, TryFrom, AsRef and ? ==
  Percent::try_from(42)  = Ok(Percent(42))
  Percent::try_from(142) = Err("142 is not between 0 and 100")
  7.try_into()           = Ok(Percent(7))
```

**What just happened:** implementing `TryFrom` also gave us `.try_into()`, whose target type we named with the annotation `Result<Percent, _>`. Hiding the field (`Percent(u8)` is private outside its module) plus a checked constructor means **every `Percent` in the program is valid**: you "parse, don't validate".

**`AsRef`** lets a function accept anything that can be viewed as a given type: `fn shout(text: impl AsRef<str>)` accepts `&str`, `String`, `&String`, `Box<str>` and more, with `text.as_ref()` giving the `&str`. And **`?` uses `From`** to convert errors: in `let n: i64 = text.trim().parse()?;` inside a function returning `Result<_, AppError>`, a `ParseIntError` is turned into `AppError` by the `impl From<ParseIntError> for AppError` we wrote ([lesson 11](../01-basics/11_error_handling.md) introduced this; here is the output):

```text
  shout("abc") = ABC, shout(String::from("xyz")) = XYZ
  parse_positive("12")  = Ok(12)
  parse_positive("x")   = Err(Parse(ParseIntError { kind: InvalidDigit }))
  parse_positive("-3")  = Err(Negative(-3))
```

## 4. `Option` and `Result` combinators

A `match` on every `Option` buries the logic in braces. **Combinators** are methods that transform the value *inside* and pass `None`/`Err` through untouched, so a chain reads as a pipeline:

| Method | On | Does |
|---|---|---|
| `map(f)` | `Option`, `Result` | transforms the `Some`/`Ok` value |
| `and_then(f)` | both | `f` itself returns an `Option`/`Result` (flat-map) |
| `filter(p)` | `Option` | keeps `Some` only if `p` holds |
| `ok_or(e)` / `ok_or_else(f)` | `Option` | `Option` to `Result` |
| `ok()` | `Result` | `Result` to `Option`, dropping the error |
| `map_err(f)` | `Result` | transforms the error |
| `unwrap_or(v)` / `unwrap_or_else(f)` / `unwrap_or_default()` | both | value or a fallback |
| `?` | both | return early on `None`/`Err` |

```rust
for name in ["ada", "bob", "cy"] {
    let next = ages
        .get(name)                                  // Option<&String>
        .and_then(|s| s.parse::<u32>().ok())        // Option<u32>
        .map(|age| age + 1);
    println!("{name}: next year = {next:?}");
}
```

```text
== 4. Option and Result combinators ==
  ada: next year = Some(37)
  bob: next year = None
  cy: next year = None
  filter/map/unwrap_or: 1
  ok_or:  Err("missing")
  map_err: Err("invalid digit found in string")
  unwrap_or_default: 0
  collect into Result: Ok([1, 2, 3]) / Err(ParseIntError { kind: InvalidDigit })
```

**What just happened:** `ada` has the text `"36"`, which parses, so the chain gives `Some(37)`. `bob`'s value is `"n/a"`: `parse().ok()` turned the failure into `None`, and `map` was skipped. `cy` is not in the map: `get` returned `None` at the first step. No `match`, no `unwrap`, and the three outcomes are handled by one expression. The last line is a favourite trick: an iterator of `Result`s can be `collect`ed into **one** `Result<Vec<_>, _>`, which is `Ok` only if every item was, and otherwise holds the first error.

Prefer `unwrap_or_else(|| expensive())` over `unwrap_or(expensive())` when the fallback costs something, since the closure runs only when needed ([lesson 04](04_closures.md)). When a `match` is clearer (several arms with real logic), use the `match`; combinators are a tool, not a rule.

## 5. Iterator style versus index loops

Counting with `for i in 0..v.len()` and writing `v[i]` works, but it carries bounds checks and a loop variable that exists only to index. The iterator version states *what* you want:

```rust
let data = [3, 8, 1, 9, 4];
let mut total_loop = 0;
for i in 0..data.len() {
    if data[i] % 2 == 0 { total_loop += data[i] * data[i]; }
}
let total_iter: i32 = data.iter().filter(|&&x| x % 2 == 0).map(|&x| x * x).sum();
let rising = data.windows(2).filter(|w| w[1] > w[0]).count();
```

```text
== 5. iterator style versus index loops ==
  sum of even squares: loop = 80, iterator = 80
  rising steps (windows): 2
  [3]=9  [4]=4
```

**What just happened:** both forms give 80 (8² + 4²). `windows(2)` hands out overlapping pairs, which is how you compare neighbours without any indexing; `enumerate().skip(3)` printed index/value pairs for the last two items. Iterator chains are not slower: the compiler fuses them into one loop, and they cannot go out of bounds. Use an explicit loop when the body has several statements or needs `break`/`continue` with side effects; use `for x in &v` (not `for i in 0..v.len()`) whenever you only need the element.

## 6. Borrowing in APIs: ask for the most general type

A function parameter is a promise about what callers may pass. The rule of thumb is: take the **borrowed, most general** form.

| Instead of | Take | Because |
|---|---|---|
| `&String` | `&str` | accepts `String`, literals and slices |
| `&Vec<T>` | `&[T]` | accepts `Vec`, arrays and sub-slices |
| `String` (when you only read) | `&str` | the caller keeps its value |
| `Option<String>` (when you only read) | `Option<&str>` via `.as_deref()` | no clone |

```rust
fn count_words(text: &String) -> usize {
    text.split_whitespace().count()
}

println!("{}", count_words("take what you need"));
```

```text
error[E0308]: mismatched types
 --> i09_refstring.rs:6:32
  |
6 |     println!("{}", count_words("take what you need"));
  |                    ----------- ^^^^^^^^^^^^^^^^^^^^ expected `&String`, found `&str`
  |                    |
  |                    arguments to this function are incorrect
  |
  = note: expected reference `&String`
             found reference `&'static str`
note: function defined here
 --> i09_refstring.rs:1:4
  |
1 | fn count_words(text: &String) -> usize {
  |    ^^^^^^^^^^^ -------------
```

**How to read it:** a string literal is a `&str`, not a `&String`. With the parameter written as `&str`, the literal works, and `&owned_string` also works because `&String` converts to `&str` by deref coercion ([lesson 06](06_smart_pointers_and_interior_mutability.md)). The same reasoning applies to `&[f64]` and `&Vec<f64>`:

```text
== 6. borrow in APIs: &str and &[T] ==
  count_words(&owned) = 4, count_words("a b") = 2
  average(&v) = Some(3.0), average(&[]) = None
```

Take **ownership** (`String`, `Vec<T>`) only when the function stores the value or must consume it; take `impl AsRef<str>` or `impl Into<String>` when you want to accept several string-like types. For the *return* side, return owned values (`String`) unless the result is a slice of an argument ([lesson 03](03_lifetimes.md), lifetimes). Clippy's `ptr_arg` lint, which we saw in the previous lesson, flags `&Vec<T>` and `&String` parameters automatically.

## 7. RAII and `Drop` guards

**RAII** ("resource acquisition is initialisation") ties a resource's lifetime to a variable: acquire when you create the value, release when it is dropped. You met it with `Drop` in [lesson 06](06_smart_pointers_and_interior_mutability.md). The idiom is a small **guard** struct whose `Drop` does the cleanup, so it happens on *every* exit path: normal return, early return, `?`, even a panic. `MutexGuard`, `File` and `RefCell`'s `Ref`/`RefMut` are all guards.

```rust
struct Transaction { name: &'static str, committed: bool }

impl Transaction {
    fn begin(name: &'static str) -> Self { /* prints "begin" */ Transaction { name, committed: false } }
    fn commit(mut self) { self.committed = true; /* prints "commit" */ }
}

impl Drop for Transaction {
    fn drop(&mut self) {
        if !self.committed { println!("  rollback {}", self.name); }
    }
}

fn risky(fail: bool) -> Result<(), String> {
    let tx = Transaction::begin("order");
    if fail { return Err("payment declined".to_string()); }   // early return
    tx.commit();
    Ok(())
}
```

```text
== 7. RAII: cleanup that cannot be forgotten ==
  begin order
  commit order
  risky(false) -> Ok(())
  begin order
  rollback order
  risky(true)  -> Err("payment declined")
```

**What just happened:** in the success case `commit(self)` consumed the guard and set the flag, so the drop at the end of `commit` did nothing. In the failing case `risky` returned early; `tx` went out of scope without a commit, and its `drop` printed the rollback. There is no `finally` block to forget. The Python counterpart is a context manager (`with db.transaction(): ...`) or `try/finally`, which needs the caller to remember to use it; a Rust guard cannot be used without being dropped. Note that `commit` takes `self` by value, so using the transaction after committing is a compile error.

```mermaid
flowchart TD
    A["Guard created: resource acquired"] --> B{"How does the scope end"}
    B -->|"normal end"| D["drop runs"]
    B -->|"early return or ?"| D
    B -->|"panic: unwinding"| D
    D --> E["Resource released: unlock, close, rollback"]
```

## 8. Typestate, briefly

The **typestate** pattern encodes an object's *state* in its *type*, so an operation that is illegal in a state is not merely checked at run time; it does not exist. A door is `Door<Closed>` or `Door<Open>`; `open` is defined only on the first and returns the second:

```rust
struct Open;
struct Closed;
struct Door<State> { opened_times: u32, _state: PhantomData<State> }

impl Door<Closed> {
    fn open(self) -> Door<Open> { /* ... */ }
}
impl Door<Open> {
    fn close(self) -> Door<Closed> { /* ... */ }
}
```

```text
== 8. typestate: illegal states do not compile ==
  opened 2 times; it is open now
  size of Door<Open> = 4 bytes (the state costs nothing)
```

**What just happened:** `open`, `close`, `open` is a legal sequence. The marker types `Open` and `Closed` have no data, and `PhantomData<State>` lets the struct "mention" the type parameter without storing anything, so `Door<Open>` is just the 4-byte `u32`. Now try an illegal sequence, opening a door twice:

```rust
let door: Door<Closed> = Door { _state: PhantomData };
let door = door.open();
let door = door.open();
```

```text
error[E0599]: no method named `open` found for struct `Door<Open>` in the current scope
  --> i09_typestate.rs:25:21
   |
 6 | struct Door<State> {
   | ------------------ method `open` not found for this struct
...
25 |     let door = door.open();
   |                     ^^^^ method not found in `Door<Open>`
   |
note: there's an earlier shadowed binding `door` of type `Door<Closed>` that has method `open` available
  --> i09_typestate.rs:23:9
   |
23 |     let door: Door<Closed> = Door { _state: PhantomData };
   |         ^^^^ `door` of type `Door<Closed>` that has method `open` defined earlier here
24 |     let door = door.open();
   |         ---- earlier `door` shadowed here with type `Door<Open>`
   = note: the method was found for `Door<Closed>`
```

**How to read it:** the compiler even explains that the earlier `door` was a `Door<Closed>` and could open; the shadowed one cannot. Typestate is used in builders that must be configured before use, network protocols (`Connection<Handshake>` to `Connection<Established>`), and embedded hardware pins. It adds type-level complexity, so use it where a wrong order is a real hazard, not everywhere. A small relative is a parking ticket that can't be used twice, because `leave` takes it by value: [Parking lot](../../10-system-design/04-low-level-design/03_parking_lot.ipynb), section "In Rust".

## 9. What clippy teaches

[Lesson 07](07_testing_docs_and_tooling.md) introduced `cargo clippy`. Most of its warnings are idioms in disguise. A deliberately clumsy program and clippy's real verdict:

```rust
fn double_all(items: &[u32]) -> Vec<u32> {
    let mut out = Vec::new();
    for i in 0..items.len() {
        out.push(items[i] * 2);
    }
    return out;
}

// in main:
let v = vec![1, 2, 3];
if v.len() == 0 { println!("empty"); }
let opt: Option<u32> = Some(3);
match opt {
    Some(x) => println!("{x}"),
    _ => (),
}
```

```text
warning: unneeded `return` statement
  --> src/bin/lints.rs:24:5
   |
24 |     return out;
   |     ^^^^^^^^^^
   = note: `#[warn(clippy::needless_return)]` on by default
help: remove `return`
   |
24 -     return out;
24 +     out

warning: the loop variable `i` is only used to index `items`
  --> src/bin/lints.rs:21:14
   |
21 |     for i in 0..items.len() {
   |              ^^^^^^^^^^^^^^
   = note: `#[warn(clippy::needless_range_loop)]` on by default
help: consider using an iterator

warning: length comparison to zero
  --> src/bin/lints.rs:34:8
   |
34 |     if v.len() == 0 {
   |        ^^^^^^^^^^^^ help: using `is_empty` is clearer and more explicit: `v.is_empty()`

warning: you seem to be trying to use `match` for destructuring a single pattern. Consider using `if let`
  --> src/bin/lints.rs:38:5
   |
38 | /     match opt {
39 | |         Some(x) => println!("{x}"),
40 | |         _ => (),
41 | |     }
   | |_____^ help: try: `if let Some(x) = opt { println!("{x}") }`
   = note: `#[warn(clippy::single_match)]` on by default

warning: useless use of `vec!`
  --> src/bin/lints.rs:33:13
   |
33 |     let v = vec![1, 2, 3];
   |             ^^^^^^^^^^^^^ help: you can use an array directly: `[1, 2, 3]`
   = note: `#[warn(clippy::useless_vec)]` on by default
```

(The output is trimmed: each warning also links to its documentation.) **What just happened:** five different habits in one small file:

| Lint | What it teaches |
|---|---|
| `needless_return` | the last expression of a function is its value ([lesson 04](../01-basics/04_functions_and_expressions.md)) |
| `needless_range_loop` | iterate over the collection, not over its indices |
| `len_zero` | say `is_empty()`; it states the intent |
| `single_match` | one interesting case: `if let` ([lesson 09](../01-basics/09_enums_and_pattern_matching.md), basics) |
| `useless_vec` | a fixed set of values can be an array on the stack |
| `ptr_arg` (lesson 07) | take `&[T]`/`&str`, not `&Vec<T>`/`&String` |
| `new_without_default` | a public `new()` with no arguments should come with a `Default` |
| `clone_on_copy` | do not call `.clone()` on `Copy` types |

Treat a clippy suggestion as a prompt to understand *why* it is better, and when you disagree, silence that one lint on that one item with a comment.

## From Python

"Pythonic" and "idiomatic Rust" share a goal (readable code that uses the language's strengths) but use different tools, because Python optimises for flexibility and Rust for guarantees.

```python
# Pythonic
class Server:
    def __init__(self, host="localhost", port=8080, workers=4, tls=False):   # defaults + keywords
        if port == 0:
            raise ValueError("port must not be 0")
        self.host, self.port, self.workers, self.tls = host, port, workers, tls

server = Server(port=9000, tls=True)

ages = {"ada": "36", "bob": "n/a"}
def next_age(name):
    try:
        return int(ages[name]) + 1                  # EAFP: ask forgiveness
    except (KeyError, ValueError):
        return None

total = sum(x * x for x in data if x % 2 == 0)      # generator expression

with open("f.txt") as f:                             # context manager = RAII
    text = f.read()
```

```rust
// Idiomatic Rust
let server = ServerBuilder::default().port(9000).tls(true).build()?;   // builder + Result

let next_age = ages.get(name).and_then(|s| s.parse::<u32>().ok()).map(|a| a + 1);   // combinators

let total: i32 = data.iter().filter(|&&x| x % 2 == 0).map(|&x| x * x).sum();       // iterator chain

let text = std::fs::read_to_string("f.txt")?;       // the file is closed by Drop, no `with`
```

| Habit | Pythonic | Idiomatic Rust |
|---|---|---|
| Optional settings | default and keyword arguments | `Default`, struct update, builder |
| Validation | raise in `__init__` | private fields + `TryFrom` / `build() -> Result` |
| Distinguish ids and units | convention or `typing.NewType` | newtype structs (checked by the compiler) |
| Missing values | `None`, `try/except KeyError` | `Option` and combinators |
| Errors | exceptions (EAFP) | `Result`, `?`, `From` for error conversion |
| Loops | comprehensions, generators | iterator chains, `for x in &v` |
| Cleanup | `with`, `try/finally` | `Drop` guards (RAII) |
| Duck typing | "if it quacks" | trait bounds: `impl AsRef<str>`, generics |
| Type conversion | `int(x)`, `str(x)` | `From`/`Into`, `TryFrom`, `parse` |
| Ordering of operations | documentation, runtime checks | typestate |

The mental-model shift: in Python you are **flexible first and careful by discipline** (convention, tests, linters). In Rust you push the discipline **into types**: a `Percent` that cannot be out of range, a `Door<Open>` that cannot be opened again, a transaction that cannot leak. The compiler becomes the reviewer who never gets tired, and the price is that you write the types once.

## Visualize it

```mermaid
flowchart TD
    R["Raw u32 or String"] -->|"wrap"| N["Newtype with meaning"]
    N -->|"private field + TryFrom"| V["Value that is always valid"]
    V -->|"builder collects settings"| C["Config struct"]
    C -->|"typestate"| S["Operations allowed only in the right state"]
    S -->|"Drop guard"| D["Cleanup on every exit"]
```

**Reading the diagram:** the patterns stack. Start by giving raw data a type, then make invalid values impossible to build, assemble objects safely, restrict *when* operations are allowed, and finally guarantee cleanup. You rarely need all five; each step is worth taking only where the mistake it prevents is plausible.

## Common mistakes

- **Using bare `u32`, `String` and `f64` for everything.** Ids, units and validated values deserve newtypes; the compiler then catches swapped arguments.
- **Public fields on a type with an invariant.** If `Percent(pub u8)` is public anyone can write 200. Keep the field private and expose `try_from`/`get`.
- **`.unwrap()` to escape `Option`/`Result` in library code.** Return the `Result`, or use `?`, `unwrap_or`, `ok_or`. `unwrap` is for tests and for cases the type system cannot express (with a comment).
- **Writing `match` where a combinator is one line**, and the opposite: forcing a five-step combinator chain where a `match` reads better. Choose the clearer one.
- **`for i in 0..v.len()` to read `v[i]`.** Iterate `for x in &v` (or `.iter().enumerate()` when the index matters).
- **Taking `&Vec<T>` or `&String` parameters.** Use `&[T]` and `&str`.
- **Taking ownership when you only read.** `fn f(s: String)` forces callers to clone or give up their value.
- **A builder whose setters take `&mut self` but return `Self` (or the reverse).** Pick one style, by value or `&mut`, and keep it consistent.
- **Relying on a manual cleanup call.** If the resource must be released, make a guard type with `Drop` so no exit path can skip it.
- **Doing real work in `Drop`.** `drop` cannot return an error and must not panic, especially while unwinding. Keep it to simple, infallible cleanup, or provide an explicit `close() -> Result` too.
- **Over-using typestate or builders for tiny structs.** A struct with two required fields needs a plain constructor, not a pattern.

## Interview corner

**Q1. What is the newtype pattern and why use it?**

<details><summary>Answer</summary>

A tuple struct with one field that wraps another type, such as `struct UserId(u32)`. It has the same run-time representation but is a distinct type, so you cannot pass an `OrderId` where a `UserId` is expected, you can attach units and invariants, and you can implement traits for a type you do not own (working around the orphan rule). It costs nothing at run time.
</details>

**Q2. What is the builder pattern in Rust, and why is it common?**

<details><summary>Answer</summary>

Because Rust has no default or keyword arguments and no constructor overloading, a builder struct collects optional settings through chained setter methods (taking and returning `self`, or `&mut self`), and `build()` validates and returns the finished object, often as a `Result`. It keeps the final type's invariants intact (no half-configured instances) and reads like named arguments.
</details>

**Q3. Explain `From`, `Into`, `TryFrom` and `AsRef`.**

<details><summary>Answer</summary>

`From<T> for U` is an infallible conversion; implementing it automatically provides `T: Into<U>`. `TryFrom`/`TryInto` are the fallible versions returning a `Result` (for narrowing or validated conversions, e.g. `u8::try_from(300)`). `AsRef<T>` is a cheap reference-to-reference conversion, used in signatures like `impl AsRef<str>` to accept `&str`, `String` and others. The `?` operator also uses `From` to convert error types.
</details>

**Q4. Why prefer `&str` over `&String` and `&[T]` over `&Vec<T>` in function parameters?**

<details><summary>Answer</summary>

They are more general: a `&String` or `&Vec<T>` can be deref-coerced into `&str` or `&[T]`, but a string literal or an array slice cannot become a `&String` or `&Vec`. The borrowed-slice forms accept more callers, do not expose how the data is stored, and are what clippy's `ptr_arg` lint recommends.
</details>

**Q5. What is RAII and how does Rust implement it?**

<details><summary>Answer</summary>

Resource acquisition is initialisation: acquire a resource when creating a value, release it when the value is destroyed. Rust implements the release through `Drop`, which the compiler calls at the end of the owner's scope on every exit path (return, `?`, panic unwinding). `File`, `MutexGuard`, `Rc` and `Box` all rely on it; custom guards (rollback on drop, timing, temporary files) follow the same idea. It replaces `finally`/`with` and cannot be forgotten.
</details>

**Q6. What is the typestate pattern?**

<details><summary>Answer</summary>

Encoding an object's state as a type parameter (`Door<Open>` versus `Door<Closed>`), with methods defined only for the states where they are valid and transitions that consume `self` and return the next state. Invalid sequences become compile errors, and the marker types are zero-sized (`PhantomData`), so there is no run-time cost. It suits protocols, builders with required steps and hardware configuration.
</details>

**Q7. When would you use `Option::map`/`and_then` instead of `match`, and what does `collect::<Result<Vec<_>, _>>()` do?**

<details><summary>Answer</summary>

Use combinators when the logic is "transform the value if there is one, otherwise propagate `None`/`Err`", especially when chaining steps; use `match` when the arms contain real, different logic. `collect` on an iterator of `Result<T, E>` into `Result<Vec<T>, E>` stops at the first `Err` and returns it, or returns `Ok` with all values, which is the idiomatic way to "parse everything or fail".
</details>

## Exercises

Open `09-rust/code/exercises/src/idiomatic_rust_and_patterns.rs`, replace each `todo!()` (and the one commented-out body), then run `cargo test -p exercises idiomatic_rust_and_patterns` (from `09-rust/code`) until all nine tests pass.

### Exercise 1 — a conversion between newtypes (easy)

Implement `From<Celsius> for Fahrenheit` (`F = C × 9 / 5 + 32`). The test also calls `.into()`.

<details><summary>Solution</summary>

```rust
impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}
```

Once `From` exists, `Celsius(100.0).into()` works with no extra code. Float literals need the `.0` (`9.0`), since `f64` and integers do not mix.
</details>

### Exercise 2 — a validated type (easy)

Implement `TryFrom<i32> for Percent`: accept 0 to 100, otherwise `Err` with a message. The field of `Percent` is private, so this is the only way to build one from an `i32`.

<details><summary>Solution</summary>

```rust
impl TryFrom<i32> for Percent {
    type Error = String;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        if (0..=100).contains(&value) {
            Ok(Percent(value as u8))
        } else {
            Err(format!("{value} is not between 0 and 100"))
        }
    }
}
```

The cast `value as u8` is safe only because the range was checked first; that is the point of keeping the constructor in one place.
</details>

### Exercise 3 — a builder (medium)

Complete `ServerConfigBuilder`: `host` and `port` store their value and return `self`; `build` returns `Err("host is required")` without a host, uses port 80 when none was set, and returns `Err("port must not be 0")` for port 0.

<details><summary>Solution</summary>

```rust
pub fn host(mut self, host: &str) -> Self {
    self.host = Some(host.to_string());
    self
}

pub fn port(mut self, port: u16) -> Self {
    self.port = Some(port);
    self
}

pub fn build(self) -> Result<ServerConfig, String> {
    let host = self.host.ok_or("host is required")?;
    let port = self.port.unwrap_or(80);
    if port == 0 {
        return Err("port must not be 0".to_string());
    }
    Ok(ServerConfig { host, port })
}
```

`ok_or("host is required")?` turns the missing `Option` into an `Err` and returns early; the `&str` converts to the `String` error type through `From`. (In the exercise file the stubs carry `#[allow(unused_mut)]` only until you write the bodies; leave or remove it, clippy accepts either once `mut` is used.)
</details>

### Exercise 4 — combinators instead of `match` (medium)

(a) `age_next_year(db, name) -> Option<u32>`: look the name up, parse the value, add 1, with no `match` and no `unwrap`. (b) `parse_sum(items) -> Result<i32, ParseIntError>`: parse and add all items, or return the first error.

<details><summary>Solution</summary>

```rust
pub fn age_next_year(db: &HashMap<String, String>, name: &str) -> Option<u32> {
    db.get(name)
        .and_then(|text| text.parse::<u32>().ok())
        .map(|age| age + 1)
}

pub fn parse_sum(items: &[&str]) -> Result<i32, ParseIntError> {
    items.iter().map(|s| s.parse::<i32>()).sum()
}
```

`and_then` is used because the parse step itself may produce `None`; a plain `map` would give `Option<Option<u32>>`. `sum` is implemented for iterators of `Result`: it stops at the first `Err`, so the whole chain is one expression.
</details>

### Exercise 5 — a rollback guard (hard)

Complete `Transaction`: `commit(mut self)` logs `"commit"` and sets the flag; `Drop` logs `"rollback"` when the flag is not set. The log is a shared `Rc<RefCell<Vec<String>>>` ([lesson 06](06_smart_pointers_and_interior_mutability.md)). The tests cover commit, plain drop and an early return.

<details><summary>Solution</summary>

```rust
pub fn commit(mut self) {
    self.log.borrow_mut().push("commit".to_string());
    self.committed = true;
}

impl Drop for Transaction {
    fn drop(&mut self) {
        if !self.committed {
            self.log.borrow_mut().push("rollback".to_string());
        }
    }
}
```

`commit` consumes the transaction, so `drop` runs at the end of `commit` and sees `committed == true`. In the other two tests the transaction is dropped without a commit, so `drop` logs the rollback, even on the early `return Err`. The `borrow_mut()` guards are temporaries that end at each semicolon, so the `RefCell` is never double-borrowed.
</details>

## Recap

- A **newtype** gives a raw type its own identity at no run-time cost; keep the field private when the type has an invariant.
- Use **`Default`** with `..Default::default()` for simple defaults and a **builder** (`self`-taking setters, validating `build()`) for configuration.
- Convert with **`From`/`Into`** (cannot fail), **`TryFrom`/`TryInto`** (can fail) and **`AsRef`** (cheap view); `?` converts errors through `From`.
- Chain **combinators** (`map`, `and_then`, `ok_or`, `unwrap_or*`) instead of nested `match`, and `collect` an iterator of `Result`s into one `Result`.
- Prefer **iterator chains** to index loops, and take `&str` and `&[T]` in signatures.
- Put cleanup in a **`Drop` guard** (RAII) so every exit path runs it; `Drop` must not fail.
- **Typestate** turns "wrong order" into a compile error; use it where the mistake is real.
- Read clippy warnings as lessons in idiom, and allow a lint only narrowly, with a reason.

## Go deeper

- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) — the official checklist for idiomatic public APIs: naming, conversions, newtypes, builders and documentation.
- [Rust Design Patterns](https://rust-unofficial.github.io/patterns/) — a catalogue of idioms, patterns and anti-patterns (newtype, builder, RAII guards, typestate).
- [Effective Rust](https://effective-rust.com/) — 35 items on types, traits, errors and tooling, written for people who already know the basics.
- [The Rust Book, chapter 15.3: Running Code on Cleanup with the Drop Trait](https://doc.rust-lang.org/book/ch15-03-drop.html) — `Drop`, early cleanup with `mem::drop`, and drop order.
- [std::convert module documentation](https://doc.rust-lang.org/std/convert/index.html) — `From`, `Into`, `TryFrom`, `AsRef` and when to implement which.
- [The Embedded Rust Book: Typestate Programming](https://docs.rust-embedded.org/book/static-guarantees/typestate-programming.html) — the typestate pattern with zero-sized types on real hardware.
- [Clippy lint list](https://rust-lang.github.io/rust-clippy/master/index.html) — every lint with a "why is this bad" explanation and an example.

**Next:** [03-advanced · lesson 01 — Concurrency: threads and channels](../03-advanced/01_concurrency_threads_and_channels.md).
