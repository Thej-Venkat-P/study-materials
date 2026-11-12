# Macros — code that writes code, with `macro_rules!`

**09 · Rust › Advanced · Lesson 05** · ~45 min · Level: Stretch · Prerequisites: [Lesson 02 — Traits](../02-intermediate/02_traits.md), [Lesson 05 — Iterators](../02-intermediate/05_iterators.md), [Lesson 03 — Advanced traits](03_advanced_traits.md) · updated: 2026-11-13

> **Run the example:** `cargo run -p examples --bin a05_macros` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises macros` · solutions in `code/solutions/src/macros.rs` (`cargo test -p solutions`)

## What you'll learn

- Explain what a macro is and why `println!`, `vec!` and `assert_eq!` need to be macros.
- Write a declarative macro with `macro_rules!`: matchers, fragment types and **repetition** (`$( ... ),*`).
- Write a **recursive** macro and one that **generates items** (`impl` blocks, functions).
- Explain **hygiene** and read the "no rules expected" and "not accessible due to macro hygiene" errors.
- Decide when a function or generic is the better tool.
- Describe, without writing one, the three kinds of **procedural macros** (derive, attribute, function-like).

## Big picture

You have used macros from the first lesson: every name ending in `!` (`println!`, `vec!`, `format!`, `assert_eq!`, `todo!`) is one. A **macro** is code that is expanded into other code **before** the compiler checks types. A function cannot do what `println!` does: it takes any number of arguments of any types and checks the format string at compile time. Macros fill gaps that functions cannot: a variable number of arguments, generating repetitive items, and new syntax.

Analogy: a function is a machine in the factory; a macro is a **stencil**. You show the stencil a pattern of input, and it stamps out source code that the compiler then treats as if you had typed it yourself.

| | Function / generic | Declarative macro (`macro_rules!`) | Procedural macro |
|---|---|---|---|
| Runs | at run time | at compile time, pattern matching on tokens | at compile time, ordinary Rust code on tokens |
| Variable arguments | no | **yes** | yes |
| Generates items | no | yes | yes |
| Type checked | yes, at the definition | only after expansion | only after expansion |
| Typical use | almost everything | small syntax helpers, repetitive impls | `#[derive(...)]`, attributes |

## 1. A first macro

```rust
macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}
```

A `macro_rules!` is a list of **rules**. Each rule is `(matcher) => { expansion }`. The matcher is a pattern over tokens; `$x:expr` means "match any expression and call it `$x`". The text `expr` is a **fragment specifier**; the common ones are `expr` (an expression), `ident` (a name), `ty` (a type), `tt` (one token tree: a single token or a bracketed group) and `literal`.

```text
== 1. a first macro ==
  square!(7) = 49
  square!(1 + 2) = 9  (an expr fragment keeps its grouping)
```

**What just happened:** `square!(7)` expanded to `7 * 7`. For `square!(1 + 2)` the result is 9, not `1 + 2 * 1 + 2 = 5`, because an `expr` fragment is inserted as **one whole expression**, as if parenthesised. (C macros do plain text substitution and give 5: a classic bug that Rust's token-based macros avoid.) If no rule matches, the compiler says so:

```text
error: no rules expected `,`
 --> a05_nomatch.rs:8:29
  |
1 | macro_rules! square {
  | ------------------- when calling this macro
...
8 |     println!("{}", square!(3, 4));
  |                             ^ no rules expected this token in macro call
  |
note: while trying to match meta-variable `$x:expr`
 --> a05_nomatch.rs:2:6
  |
2 |     ($x:expr) => {
  |      ^^^^^^^

error: aborting due to 1 previous error
```

**How to read it:** "no rules expected `,`": the matcher wanted exactly one expression, and the call supplied a comma and a second one. The note says which meta-variable it was matching when it failed. Reading that note is usually enough to find a macro mismatch.

## 2. Repetition

`$( ... ) sep rep` repeats a pattern: the separator (`,`) is optional, and the operator is `*` (zero or more), `+` (one or more) or `?` (zero or one). The same syntax in the expansion repeats the code once per match.

```rust
macro_rules! my_vec {
    ($($item:expr),* $(,)?) => {{
        let mut v = Vec::new();
        $( v.push($item); )*
        v
    }};
}
```

```text
== 2. repetition ==
  my_vec![1, 2, 3,] = [1, 2, 3], my_vec![] = []
  count!(a b c d) = 4
  btree! = {"x": 1, "y": 2}
```

**What just happened:** `$($item:expr),*` matched the comma-separated items, and `$(,)?` allowed one optional trailing comma. In the expansion, `$( v.push($item); )*` produced one `push` per item. The double braces `{{ ... }}` are deliberate: the outer pair is the macro's delimiter, the inner pair makes the expansion one **block expression**, so that `let mut v` stays local and the whole thing has a value. This is close to the real `vec!`. The other two lines used the same tools: `btree!` takes `key => value` pairs, and `count!` is **recursive**, with two rules tried in order:

```rust
macro_rules! count {
    () => { 0usize };
    ($head:tt $($tail:tt)*) => { 1usize + count!($($tail)*) };
}
```

**What just happened (again):** `count!(a b c d)` becomes `1 + count!(b c d)`, then `1 + 1 + count!(c d)`, and so on until the empty rule gives `0`. The compiler has a recursion limit (128 expansions by default), so recursion is for short inputs.

## 3. Hygiene

Rust macros are **hygienic**: variables created inside a macro are in a separate namespace from the caller's. Your names cannot be captured by accident, and the macro's names do not leak out.

```rust
macro_rules! swap_via_tmp {
    ($a:expr, $b:expr) => {{
        let tmp = $a;
        $a = $b;
        $b = tmp;
    }};
}
let mut tmp = 1;
let mut other = 2;
swap_via_tmp!(tmp, other);
```

```text
== 3. hygiene ==
  after swap: tmp = 2, other = 1
```

**What just happened:** the macro's `tmp` and the caller's `tmp` are different variables, so the swap worked even though the caller passed a variable called `tmp`. In an unhygienic macro system (C) this would break. The other direction: a macro cannot declare a variable for the caller to use.

```text
error[E0425]: cannot find value `x` in this scope
 --> a05_hygiene.rs:9:20
  |
9 |     println!("{}", x);
  |                    ^ not found in this scope
  |
help: an identifier with the same name is defined here, but is not accessible due to macro hygiene
 --> a05_hygiene.rs:3:13
  |
3 |         let x = 10;
  |             ^
...
8 |     make_x!();
  |     --------- in this macro invocation
  = note: this error originates in the macro `make_x` (in Nightly builds, run with -Z macro-backtrace for more info)

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0425`.
```

**How to read it:** `E0425`, "cannot find value `x`", plus a helpful `help:`: the identifier is defined, "but is not accessible due to macro hygiene". To let a macro create a name the caller can use, the caller passes the name in (`make_x!(x)` with a `$name:ident` fragment). Items such as functions, structs and `impl` blocks are not hygienic in this way, which is why a macro can generate a function:

```rust
macro_rules! make_getters {
    ($($name:ident => $value:expr),* $(,)?) => {
        $( fn $name() -> i32 { $value } )*
    };
}
make_getters!(ten => 10, answer => 42);
```

```text
== 4. generating items ==
  ten() = 10, answer() = 42
```

**What just happened:** the macro was called at the top level of the file and produced two complete functions. This is the biggest practical use of `macro_rules!`: stamping out the same `impl` for many types (the standard library does this for `u8`, `u16`, `u32`, ...), which exercise 3 practises.

A last handy tool is `stringify!`, which turns code into a string without evaluating it:

```text
== 5. stringify! shows the code ==
  1 + 2 * 3 = 7
  vec![10, 20].len() = 2
  "macro".to_uppercase() = "MACRO"
```

**What just happened:** a small `show!` macro printed the *source text* of its argument next to its value, which is how `assert_eq!` and `dbg!` produce readable messages. To see what any macro expands to, install `cargo expand` (an external tool, not run here) or use the compiler flag `-Zunpretty=expanded` on nightly.

## 4. Procedural macros: an overview

`macro_rules!` matches patterns. **Procedural macros** are ordinary Rust functions that receive the program's tokens, run arbitrary code, and return new tokens. They must live in their own crate (`proc-macro = true`) and are normally written with the `syn` (parse) and `quote` (generate) crates, which this course does not add to the workspace, so the following is explained rather than run. There are three kinds:

| Kind | Looks like | Example you have already used |
|---|---|---|
| **Derive** | `#[derive(Debug, Clone)]` | `Debug`, `Clone`, `PartialEq`; `serde`'s `Serialize` |
| **Attribute** | `#[tokio::main]`, `#[test]` | `#[tokio::main]` rewrites `async fn main` |
| **Function-like** | `sql!(...)` | `println!`-style macros with arbitrary syntax |

```rust,ignore
// Not run here: needs a separate proc-macro crate with the syn and quote dependencies.
#[proc_macro_derive(Describe)]
pub fn derive_describe(input: TokenStream) -> TokenStream {
    // parse `input` into a struct description with syn, then use quote! to
    // generate `impl Describe for TheStruct { ... }`
}
```

When you write `#[derive(Debug)]` on a struct, a procedural macro reads the struct's fields and writes the `impl Debug for ...` block that you would otherwise type by hand. Procedural macros are powerful and slower to compile than plain code, and their error messages are only as good as their authors made them. The proc-macro workshop in Go deeper is the best way to learn them.

## From Python

| Python | Rust |
|---|---|
| decorators (`@dataclass`) rewrite a class at import time | `#[derive(...)]` / attribute macros rewrite code at compile time |
| `*args`, `**kwargs` | repetition in `macro_rules!` (and `format_args!` machinery) |
| `exec`, `eval`, metaprogramming with `ast` | macros: structured, checked, no run-time cost |
| `dataclasses.dataclass` generates `__init__`, `__repr__` | `#[derive(Debug, Clone, PartialEq)]` |
| `f"{x = }"` (self-documenting f-strings) | `dbg!(x)` and `stringify!` |

**The mental shift:** Python's metaprogramming happens while the program runs, so errors show up late and everything has a cost. Rust's happens at compile time: the expanded code is ordinary Rust that is type-checked and optimised, so a macro has no run-time overhead, and an error in it is a compile error, even if the message is sometimes harder to read than one from plain code.

## Visualize it

```mermaid
flowchart LR
    S["Source text"] --> T["Tokens"]
    T --> M["Macro expansion: macro_rules and proc macros"]
    M --> A["Expanded code"]
    A --> C["Type checking and borrow checking"]
    C --> B["Machine code"]
```

**Reading the diagram:** macros run **before** type and borrow checking. That is why a macro can accept `my_vec![1, "a"]` syntactically and only fail after expansion, with an error that mentions the generated code, and why a macro is not "type safe" by itself. A plain function is checked at its definition; a macro is checked at each use.

## Common mistakes

- **Writing a macro where a function would do.** Macros are harder to read, debug and document. Use a function or a generic first; reach for a macro only for variable arguments, repetitive items, or new syntax.
- **Forgetting the inner braces `{{ ... }}`.** Without them the expansion is a list of statements, and `let` bindings leak into the caller (hygiene hides them, but the result is not an expression).
- **Forgetting the trailing comma `$(,)?`.** Callers write `my_vec![1, 2, 3,]` constantly; support it.
- **Using `ident` or `tt` when you want `expr`.** `$x:ident` rejects `2 + 3`. Choose the fragment type that matches the input.
- **Expecting a macro to declare a variable for the caller.** Hygiene forbids it; pass the name in as an `ident`.
- **Relying on macro order.** `macro_rules!` is textual: a macro must be defined **above** its first use in the file (or exported with `#[macro_export]` and imported).
- **Unbounded recursion.** Every recursive call counts towards the recursion limit; for long inputs prefer repetition.
- **Evaluating an argument twice.** `$x * $x` evaluates `$x` twice, which repeats side effects (`square!(next())`). Bind it once (`let v = $x;`).

## Interview corner

**Q1. What is the difference between a macro and a function in Rust?**

<details><summary>Answer</summary>

A function runs at run time on values and is type-checked at its definition. A macro is expanded at compile time on tokens, before type checking, so it can take a variable number of arguments, generate items, and define new syntax. The price is harder debugging and checks that happen only at each use.
</details>

**Q2. What does hygiene mean in `macro_rules!`?**

<details><summary>Answer</summary>

Local variables introduced by a macro live in their own scope and cannot clash with, or be seen by, the caller's variables of the same name. Items (functions, types, impls) are not scoped this way. To give the caller a name, the caller must pass it in as an `ident`.
</details>

**Q3. Name the three kinds of procedural macro and give an example of each.**

<details><summary>Answer</summary>

Derive macros (`#[derive(Debug)]`, serde's `Serialize`), attribute macros (`#[tokio::main]`, `#[test]`) and function-like macros (`sql!(...)`-style). They are Rust functions from `TokenStream` to `TokenStream`, compiled in a separate crate with `proc-macro = true`.
</details>

**Q4. Why can `println!` not be a function?**

<details><summary>Answer</summary>

It takes any number of arguments of different types and checks the format string against them at compile time. Rust functions have a fixed number of parameters and no run-time type introspection; the macro parses the format string and generates the right formatting code for each argument.
</details>

**Q5. What does `$( ... ),*` mean, and how is `*` different from `+` and `?`?**

<details><summary>Answer</summary>

It repeats the enclosed pattern, separated by commas. `*` allows zero or more repetitions, `+` one or more, `?` zero or one (and takes no separator). The same repetition syntax in the expansion repeats the generated code once per matched item.
</details>

## Exercises

Open `09-rust/code/exercises/src/macros.rs`, fill in the body of each macro (their `todo!()` is inside the macro), then run `cargo test -p exercises macros` (from `09-rust/code`). The macros are used by ordinary functions in the same file, and the four tests exercise those.

### Exercise 1 — `btree!` (medium)

`btree!("one" => 1, "two" => 2,)` builds a `BTreeMap`; a trailing comma and the empty call `btree!()` must work.

<details><summary>Solution</summary>

```rust
macro_rules! btree {
    ($($key:expr => $value:expr),* $(,)?) => {{
        #[allow(unused_mut)] // btree!() inserts nothing
        let mut map = BTreeMap::new();
        $( map.insert($key, $value); )*
        map
    }};
}
```

One repetition for the pairs, one optional trailing comma. The `allow` is needed only because the empty call never mutates `map`.
</details>

### Exercise 2 — `max_of!` (hard)

`max_of!(a, b, c, ...)` returns the largest argument; with one argument it returns that argument. Write it recursively.

<details><summary>Solution</summary>

```rust
macro_rules! max_of {
    ($x:expr) => { $x };
    ($x:expr, $($rest:expr),+) => {{
        let first = $x;
        let others = max_of!($($rest),+);
        if first > others { first } else { others }
    }};
}
```

The first rule ends the recursion. Binding `$x` to `first` evaluates each argument exactly once. Floats work too, as the test shows, because `>` is all it needs.
</details>

### Exercise 3 — generate impls (medium)

`impl_describe!(i32, bool, String)` expands to one `impl Describe for T` per type. The repetition is written for you; fill in the body of `describe` so that `5.describe()` is `"i32 = 5"` (type name from `stringify!`, value with `{:?}`).

<details><summary>Solution</summary>

```rust
macro_rules! impl_describe {
    ($($t:ty),* $(,)?) => {
        $(
            impl Describe for $t {
                fn describe(&self) -> String {
                    format!("{} = {:?}", stringify!($t), self)
                }
            }
        )*
    };
}
```

`$t:ty` matches a type; `stringify!($t)` turns it into the text `i32`. One macro call replaced three hand-written impls.
</details>

### Exercise 4 — `strings!` (easy)

`strings!["ada", "grace"]` builds a `Vec<String>` from string literals.

<details><summary>Solution</summary>

```rust
macro_rules! strings {
    ($($s:expr),* $(,)?) => {
        vec![$($s.to_string()),*]
    };
}
```

The repetition inside `vec![...]` calls `to_string()` on each item, separated by commas.
</details>

## Recap

- A macro is expanded to code **before** type checking; names ending in `!` are macros.
- `macro_rules!` is a list of `(matcher) => { expansion }` rules, tried in order; fragments are `expr`, `ident`, `ty`, `tt`, `literal` and others.
- `$( ... ),*` repeats (`*` zero or more, `+` one or more, `?` at most one); add `$(,)?` to accept a trailing comma.
- Hygiene keeps a macro's local variables apart from the caller's; pass an `ident` in to give the caller a name. Items are not hygienic.
- Prefer a function or generic; use a macro for variable arguments, repetitive item generation or new syntax.
- Procedural macros (derive, attribute, function-like) are Rust code over tokens, in their own crate, usually with `syn` and `quote`.

## Go deeper

- [The Rust Book, chapter 20.5: Macros](https://doc.rust-lang.org/book/ch20-05-macros.html) — declarative and procedural macros, with the `vec!` example.
- [The Little Book of Rust Macros](https://veykril.github.io/tlborm/) — the thorough guide to `macro_rules!` patterns and pitfalls.
- [The Rust Reference: Macros by example](https://doc.rust-lang.org/reference/macros-by-example.html) — the exact grammar of matchers, fragments and repetition.
- [The Rust Reference: Procedural macros](https://doc.rust-lang.org/reference/procedural-macros.html) — derive, attribute and function-like macros defined precisely.
- [Rust by Example: macro_rules!](https://doc.rust-lang.org/rust-by-example/macros.html) — short runnable examples of repetition and DRY macros.
- [proc-macro-workshop](https://github.com/dtolnay/proc-macro-workshop) — five projects that teach procedural macros step by step.

**Next:** [lesson 06 — Unsafe Rust and FFI](06_unsafe_rust_and_ffi.md).
