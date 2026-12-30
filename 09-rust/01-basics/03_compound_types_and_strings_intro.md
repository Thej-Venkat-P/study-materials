# Compound types and strings — tuples, arrays, slices, `String`, `&str` and a first `Vec`

**09 · Rust › Basics · Lesson 03** · ~75 min · Level: Core · Prerequisites: [Lesson 02 — Variables, types and mutability](02_variables_types_and_mutability.md) · updated: 2026-11-11

> **Run the example:** `cargo run -p examples --bin 03_compound_types_and_strings_intro` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises compound_types_and_strings_intro` · solutions in `code/solutions/src/compound_types_and_strings_intro.rs` (`cargo test -p solutions`)

## What you'll learn

- Group values with **tuples**, read their fields (`t.0`) and **destructure** them.
- Store same-typed values in **arrays** (fixed length) and explain what happens on an out-of-bounds index.
- Take a **slice** (`&a[1..3]`) and write a function that accepts one.
- Explain, at an introductory level, the difference between **`String`** and **`&str`**.
- Use the everyday string operations, and explain why `len()` counts bytes and why `s[0]` is refused.
- Create and grow a **`Vec`**, and format output with `{}`, `{:?}` and the width/precision options of `println!`.

## Big picture

[Lesson 02](02_variables_types_and_mutability.md) gave you single values: numbers, `bool`, `char`. Real programs need *groups*: a point with an x and a y, the twelve month lengths, a person's name. Python gives you `tuple`, `list` and `str` for this, and they all quietly manage their own memory. Rust splits the job more carefully, because the *size* of a value matters to the compiler:

| Need | Python | Rust | Size known at compile time? |
|---|---|---|---|
| A few values, mixed types | `("Ada", 36)` | tuple `("Ada", 36)` | yes |
| N values of one type, N fixed | (no direct equivalent) | array `[i32; 4]` | yes |
| N values of one type, N can change | `list` | `Vec<T>` | no (lives on the heap) |
| A read-only view into part of a sequence | `lst[1:3]` (makes a copy!) | slice `&a[1..3]` (no copy) | view, not data |
| Text you can grow | `str` is immutable; you build new ones | `String` | no (heap) |
| Text you only read | `str` | `&str` | view, not data |

A physical analogy: an **array** is an egg carton with exactly twelve slots; a **`Vec`** is a shelf you can keep adding boxes to; a **slice** is a sticky note saying "look at slots 3 to 5 of that carton" — it does not copy the eggs.

This lesson is deliberately a *first look*. The question "who owns the memory behind a `String` or a `Vec`, and who frees it?" belongs to [lesson 06](06_ownership.md) (ownership); here you only learn to *use* them.

## 1. Tuples

A **tuple** groups a fixed number of values, and the values may have different types. The type is written like the value:

```rust
let person = ("Ada", 36, 1.72);          // type: (&str, i32, f64)
println!("person = {person:?}");
println!("name = {}, age = {}, height = {}", person.0, person.1, person.2);
let (name, age, _height) = person;       // destructuring
println!("destructured: {name} is {age}");
let nothing = ();
println!("the empty tuple, called unit: {nothing:?}");
```

```text
  person = ("Ada", 36, 1.72)
  name = Ada, age = 36, height = 1.72
  destructured: Ada is 36
  the empty tuple, called unit: ()
```

**What just happened:** fields are read with a **dot and a position** (`person.0`, counting from 0), not with square brackets as in Python. The line `let (name, age, _height) = person;` is **destructuring**: it takes the tuple apart into three variables at once, like Python's `name, age, height = person`. A name starting with `_` tells the compiler "I know this is unused". The **empty tuple `()`** is called **unit**; it is the value of "nothing to return", and you will see it again in [lesson 04](04_functions_and_expressions.md). Tuples have a fixed length and positional fields, so they suit small, short-lived groups such as a function returning two values; when fields need names, [lesson 08](08_structs_and_methods.md) introduces structs.

Printing a tuple needs the *debug* placeholder `{:?}`. With `{}` the compiler refuses:

```rust
fn main() {
    let point = (3, 4);
    println!("point = {}", point);
}
```

```text
error[E0277]: `({integer}, {integer})` doesn't implement `std::fmt::Display`
 --> src/main.rs:3:28
  |
3 |     println!("point = {}", point);
  |                       --   ^^^^^ `({integer}, {integer})` cannot be formatted with the default formatter
  |                       |
  |                       required by this formatting parameter
  |
  = help: the trait `std::fmt::Display` is not implemented for `({integer}, {integer})`
  = note: in format strings you may be able to use `{:?}` (or `{:#?}` for pretty-print) instead
```

**How to read it:** `{}` means "show this for a human" (the `Display` trait), and a tuple has no single obvious human format; `{:?}` ("debug") exists for programmers and is available for most built-in types. The `help` line even tells you the fix.

## 2. Arrays

An **array** holds a **fixed number** of values of **one** type. Its type is `[T; N]`: the element type and the length, which is part of the type.

```rust
let days = [31, 28, 31, 30];
let zeros = [0; 6];                           // six zeros
let words: [&str; 3] = ["a", "b", "c"];
println!("days = {days:?} (length {})", days.len());
println!("zeros = {zeros:?}, words = {words:?}");
println!("days[1] = {}, days.get(10) = {:?}", days[1], days.get(10));
println!("array of i32 x 4 takes {} bytes", size_of::<[i32; 4]>());
```

```text
  days = [31, 28, 31, 30] (length 4)
  zeros = [0, 0, 0, 0, 0, 0], words = ["a", "b", "c"]
  days[1] = 28, days.get(10) = None
  array of i32 x 4 takes 16 bytes
```

**What just happened:** `[0; 6]` is the repeat form (like Python's `[0] * 6`, but the 6 must be known when compiling). The array of four `i32` takes exactly 4 × 4 = 16 bytes — the elements sit side by side with no extra header, unlike a Python list of pointers to objects. `days[1]` indexes from 0 like Python. `.get(10)` returns `None` instead of failing, because it returns an `Option` ([lesson 09](09_enums_and_pattern_matching.md)).

**Out-of-bounds indexing.** In Python you get `IndexError`. In Rust, indexing with `[]` past the end **panics** — the program stops with an exact message — and it never reads memory outside the array, which is what C would do. When the compiler can see the mistake, it refuses to build at all:

```rust
fn main() {
    let days = [31, 28, 31];
    println!("{}", days[10]);
}
```

```text
error: this operation will panic at runtime
 --> src/main.rs:3:20
  |
3 |     println!("{}", days[10]);
  |                    ^^^^^^^^ index out of bounds: the length is 3 but the index is 10
  |
  = note: `#[deny(unconditional_panic)]` on by default
```

If the index is only known when the program runs (here it is computed as `days.len() + 7`), the program compiles and the panic happens at run time:

```text
thread 'main' panicked at src/main.rs:4:20:
index out of bounds: the len is 3 but the index is 10
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

**How to read it:** a panic names the file, line and column, and says what the length was and what index you asked for. Use `.get(i)` when the index might be wrong and you want to handle that case instead of crashing.

## 3. Slices: a view into a sequence

A **slice** is a *borrowed view* of a contiguous part of an array (or, later, a vector). Its type is `&[T]`, with no length in the type. You make one by borrowing a range:

```rust
let days = [31, 28, 31, 30];
let part = &days[1..3];                       // elements 1 and 2
println!("&days[1..3] = {part:?}, length {}", part.len());
println!("&days[..2] = {:?}, &days[2..] = {:?}", &days[..2], &days[2..]);

fn total(numbers: &[i32]) -> i32 {
    numbers.iter().sum()
}
println!("total of whole array = {}, of the slice = {}", total(&days), total(part));
```

```text
  &days[1..3] = [28, 31], length 2
  &days[..2] = [31, 28], &days[2..] = [31, 30]
  total of whole array = 120, of the slice = 59
```

**What just happened:** the range `1..3` includes the start and excludes the end (as in Python's `1:3`); `..2` means "from the start", `2..` "to the end". The leading `&` means "borrow" — look, don't take; [lesson 07](07_references_and_borrowing.md) explains borrowing properly. The big difference from Python: `lst[1:3]` **copies** the elements into a new list; `&days[1..3]` copies nothing, it just remembers where the part starts and how long it is. The function `total` takes `&[i32]`, so one function serves a whole array, a part of it, or (soon) a `Vec`. `numbers.iter().sum()` adds the elements; iterators are the topic of the intermediate section — read it as "add them all up".

```mermaid
flowchart LR
    subgraph arr["array days: [i32; 4], stored in a row"]
        a0["31<br/>idx 0"]
        a1["28<br/>idx 1"]
        a2["31<br/>idx 2"]
        a3["30<br/>idx 3"]
    end
    sl["slice part = ref to days[1..3]<br/>start: idx 1, length: 2"]
    sl -.-> a1
    sl -.-> a2
```

The slice is a pointer to the first element plus a length — two numbers, no copied data.

## 4. `String` and `&str` — a first look

Rust has two main text types, and mixing them up is the most common beginner stumble.

| | `&str` ("string slice") | `String` |
|---|---|---|
| What it is | a read-only *view* of UTF-8 text stored somewhere else | an owned, growable buffer of UTF-8 text |
| Where the text lives | for a literal: inside the compiled program | on the heap |
| Can you append? | no | yes (`push_str`, `push`) |
| Example | `"hello"` | `String::from("hello")` |
| Python analogy | a read-only `str` | `str` you build up (a `list` of chunks, or a `StringIO`) |

```rust
fn describe(text: &str) -> String {
    format!("{text:?} has {} bytes and {} chars", text.len(), text.chars().count())
}

let literal: &str = "hello";                    // text baked into the program
let mut owned: String = String::from("hello");  // growable, owns its text
owned.push_str(", world");
owned.push('!');
println!("literal = {literal}, owned = {owned}");
println!("describe(literal) -> {}", describe(literal));
println!("describe(&owned)  -> {}", describe(&owned));
let made = 42.to_string();
let formatted = format!("{literal}-{made}");
println!("to_string -> {made:?}, format! -> {formatted:?}");
```

```text
  literal = hello, owned = hello, world!
  describe(literal) -> "hello" has 5 bytes and 5 chars
  describe(&owned)  -> "hello, world!" has 13 bytes and 13 chars
  to_string -> "42", format! -> "hello-42"
```

**What just happened:**
- A literal in double quotes has type `&str`. A `String` is created with `String::from("…")` (or `"…".to_string()`), and you need `let mut` to change it, exactly as with other values.
- `push_str` appends a `&str`; `push` appends one `char`.
- `describe` takes `&str`. We call it with a literal directly and with `&owned` — borrowing a `String` as `&str`. **Rule of thumb for now: write function parameters that only read text as `&str`; they accept both.** Return a `String` when the function creates new text.
- `format!` is `println!` that *returns* a `String` instead of printing; `.to_string()` converts a number (or anything printable) into a `String`.
- `{text:?}` printed the text *in quotes* — that is the debug form, handy for spotting stray spaces.

*Why* the two types differ — who owns the heap memory behind a `String`, and why `let b = a;` behaves differently for them — is the subject of [lesson 06 — ownership](06_ownership.md). For now: `String` owns and can grow, `&str` borrows and reads.

```mermaid
flowchart LR
    subgraph stack["stack"]
        s["String owned:<br/>ptr, len = 13, capacity"]
        r["str view (&str):<br/>ptr, len = 5"]
    end
    subgraph heap["heap"]
        h["h e l l o ,   w o r l d !"]
    end
    subgraph prog["inside the program"]
        lit["h e l l o"]
    end
    s --> h
    r --> lit
```

## 5. Everyday string operations

```rust
let line = "  Rust is fun  ";
println!("trim              = {:?}", line.trim());
println!("to_uppercase      = {:?}", line.trim().to_uppercase());
println!("contains(\"is\")    = {}", line.contains("is"));
println!("starts_with(\"Ru\") = {}", line.trim().starts_with("Ru"));
println!("replace           = {:?}", line.trim().replace("fun", "great"));
let parts: Vec<&str> = "a,b,c".split(',').collect();
println!("split(',')        = {parts:?}");
println!("words             = {:?}", line.split_whitespace().collect::<Vec<_>>());
```

```text
  trim            = "Rust is fun"
  to_uppercase    = "RUST IS FUN"
  contains("is")  = true
  starts_with("Ru") = true
  replace         = "Rust is great"
  split(',')      = ["a", "b", "c"]
  words           = ["Rust", "is", "fun"]
```

**What just happened:** these methods match Python's `strip`, `upper`, `in`, `startswith`, `replace`, `split` and `split()`. Methods like `to_uppercase` and `replace` return a **new** `String`; the original text is untouched. `split(',')` produces a lazy sequence of pieces, and `.collect()` gathers them into a `Vec` (the `Vec<&str>` annotation, or the `::<Vec<_>>` turbofish with `_` meaning "work it out", says what to collect into). The pieces are `&str` views into the original text, not copies.

## 6. Bytes versus characters

Rust text is always **UTF-8**: each character takes 1 to 4 **bytes**. `len()` counts *bytes*, not characters.

```rust
let accented = "héllo";
println!("{}", describe(accented));
println!("&accented[0..1] = {:?}", &accented[0..1]);
println!("chars: {:?}", accented.chars().collect::<Vec<_>>());
println!("nth char: {:?}", accented.chars().nth(1));
```

```text
  "héllo" has 6 bytes and 5 chars
  &accented[0..1] = "h"
  chars: ['h', 'é', 'l', 'l', 'o']
  nth char: Some('é')
```

```mermaid
flowchart LR
    subgraph bytes["bytes of the text héllo"]
        b0["h<br/>byte 0"]
        b1["é<br/>byte 1"]
        b2["é<br/>byte 2"]
        b3["l<br/>byte 3"]
        b4["l<br/>byte 4"]
        b5["o<br/>byte 5"]
    end
    note["'é' needs two bytes, so 5 characters occupy 6 bytes"]
    b1 --- note
    b2 --- note
```

**What just happened:** `é` takes two bytes, so `"héllo"` has 6 bytes but 5 characters (`chars().count()`). Slicing with `&text[a..b]` uses **byte** positions, and it must start and end on character boundaries. Cutting through the middle of `é` panics (verified by compiling it):

```text
thread 'main' panicked at src/main.rs:3:20:
end byte index 2 is not a char boundary; it is inside 'é' (bytes 1..3 of string)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

And for the same reason, you **cannot index a string with a single number**:

```rust
fn main() {
    let word = String::from("hello");
    let first = word[0];
    println!("{first}");
}
```

```text
error[E0277]: the type `str` cannot be indexed by `{integer}`
   --> src/main.rs:3:22
    |
  3 |     let first = word[0];
    |                      ^ string indices are ranges of `usize`
    |
    = help: the trait `SliceIndex<str>` is not implemented for `{integer}`
    = note: you can use `.chars().nth()` or `.bytes().nth()`
            for more information, see chapter 8 in The Book: <https://doc.rust-lang.org/book/ch08-02-strings.html#indexing-into-strings>
    ...
```

(The compiler adds more detail about index types; it is cut here.) **How to read it:** "string indices are ranges of `usize`" — `word[0..1]` is allowed, `word[0]` is not, because what "item 0" means is ambiguous: a byte or a character? And finding the *n*-th character would need scanning from the start, so Rust will not hide that cost behind `[]`. The note gives the explicit alternatives: `.chars().nth(0)` for a character, `.bytes().nth(0)` for a byte. A deeper treatment of text comes in the intermediate section.

## 7. A first look at `Vec`

`Vec<T>` ("vector") is a growable list of `T`s, the closest thing to a Python `list`. All its elements share one type.

```rust
let mut scores = Vec::new();
scores.push(90);
scores.push(75);
scores.push(82);
println!("scores = {scores:?}, length {}", scores.len());
println!("scores[0] = {}, scores.get(5) = {:?}", scores[0], scores.get(5));
println!("pop -> {:?}, now {scores:?}", scores.pop());
let squares = vec![1, 4, 9, 16];
println!("vec! macro: {squares:?}, contains 9? {}", squares.contains(&9));
```

```text
  scores = [90, 75, 82], length 3
  scores[0] = 90, scores.get(5) = None
  pop -> Some(82), now [90, 75]
  vec! macro: [1, 4, 9, 16], contains 9? true
```

**What just happened:** `Vec::new()` makes an empty vector; its element type is inferred from the first `push` (here `i32`). `push` and `pop` work at the end, like Python's `append` and `pop()`; `pop` returns `Some(value)`, or `None` when the vector is empty, instead of raising an error. `vec![…]` is a macro that builds a vector from a list. `contains(&9)` takes a *reference* to the value ([lesson 07](07_references_and_borrowing.md) explains the `&`).

A vector that you want to change must be `mut`. If you forget:

```rust
fn main() {
    let scores = Vec::new();
    scores.push(90);
    println!("{scores:?}");
}
```

```text
error[E0596]: cannot borrow `scores` as mutable, as it is not declared as mutable
 --> src/main.rs:3:5
  |
3 |     scores.push(90);
  |     ^^^^^^ cannot borrow as mutable
  |
help: consider changing this to be mutable
  |
2 |     let mut scores = Vec::new();
  |         +++
```

**How to read it:** "cannot borrow as mutable, as it is not declared as mutable" is [lesson 02](02_variables_types_and_mutability.md)'s immutability rule applied to a collection. The fix is in the `help` section: `let mut`. A `Vec` has a whole lesson later in this section (collections), including the other collection types.

## 8. Formatting with `println!`

`println!`, `format!` and friends share a mini-language inside `{}`: `{}` for display, `{:?}` for debug, `{:#?}` for multi-line pretty debug, and after the colon a *width*, *alignment*, *precision* or *radix*.

```rust
let value = 12.34567;
println!("[{:>8}] right-aligned", "abc");
println!("[{:<8}] left-aligned", "abc");
println!("[{:^8}] centred", "abc");
println!("[{:08.3}] zero-padded, 3 decimals", value);
println!("[{:+}] with sign, [{:x}] hex, [{:b}] binary", 5, 255, 5);
println!("[{value:.2}] two decimals, [{:>w$}] width from a variable", 7, w = 4);
println!("pretty debug: {:#?}", (1, "two"));
```

```text
  [     abc] right-aligned
  [abc     ] left-aligned
  [  abc   ] centred
  [0012.346] zero-padded, 3 decimals
  [+5] with sign, [ff] hex, [101] binary
  [12.35] two decimals, [   7] width from a variable
  pretty debug: (
    1,
    "two",
)
```

| Spec | Meaning | Python f-string |
|---|---|---|
| `{:>8}` / `{:<8}` / `{:^8}` | right / left / centre in width 8 | `f"{x:>8}"`, `f"{x:<8}"`, `f"{x:^8}"` |
| `{:.2}` | 2 decimal places | `f"{x:.2f}"` |
| `{:08.3}` | zero-padded, width 8, 3 decimals | `f"{x:08.3f}"` |
| `{:x}`, `{:b}` | hex, binary | `f"{x:x}"`, `f"{x:b}"` |
| `{:?}`, `{:#?}` | debug, pretty debug | `repr(x)` / `pprint` |
| `{name}` | a variable captured by name | `f"{name}"` |

## From Python

```python
# Python
person = ("Ada", 36)
name, age = person
days = [31, 28, 31, 30]          # a list
part = days[1:3]                 # a COPY of two items
s = "hello"
s2 = s + ", world"               # strings are immutable; this builds a new one
print(len("héllo"))              # 5 characters
print("héllo"[1])                # 'é'
scores = []
scores.append(90)
```

```rust
// Rust
let person = ("Ada", 36);
let (name, age) = person;
let days = [31, 28, 31, 30];     // an array (fixed length); use Vec for a growable list
let part = &days[1..3];          // a VIEW of two items: nothing copied
let mut s = String::from("hello");
s.push_str(", world");           // a String can grow in place
println!("{}", "héllo".len());   // 6 BYTES; use .chars().count() for characters
println!("{:?}", "héllo".chars().nth(1)); // Some('é'); no "héllo"[1]
let mut scores = Vec::new();
scores.push(90);
```

| Python | Rust | Difference |
|---|---|---|
| `t = (1, "a")`, `t[0]` | `t = (1, "a")`, `t.0` | fields by position with a dot; types may differ and are fixed |
| `list` | `Vec<T>` | all items one type; must be `mut` to change |
| fixed-size sequence (tuple of one type) | `[T; N]` array | length is part of the type |
| `lst[1:3]` | `&a[1..3]` | a view, no copy |
| `str` | `&str` (read) / `String` (own and grow) | two types for two jobs |
| `len("é")` → characters | `"é".len()` → bytes | use `.chars().count()` for characters |
| `s[0]` | not allowed; `s.chars().nth(0)` | UTF-8 is variable width |
| `IndexError` | panic with exact position (`[]`), or `None` (`.get`) | never reads outside the array |
| `pop()` on empty list → error | `pop()` → `None` | returns an `Option` |
| `f"{x:>8.2f}"` | `format!("{x:>8.2}")` | similar mini-language |

**The mental-model shift.** Python has *one* string type and *one* list type, and the runtime handles size, copying and memory for you. Rust has several types because it wants you to see **whether a thing owns its data, how big it is, and whether you can change it**: array vs `Vec` (fixed vs growable), `&str` vs `String` (view vs owner), slice vs copy. Each choice is a small decision Python makes silently — and each one removes a hidden cost or a hidden bug.

## Visualize it

Pictures to keep in mind:
- The **array and slice** diagram (section 3): the slice is just "start and length" over data that stays where it is.
- The **`String` / `&str`** diagram (section 4): a `String` owns a heap buffer; a `&str` looks at text owned elsewhere.
- The **bytes of `héllo`** diagram (section 6): characters and bytes are not the same thing.

Reading the diagrams: whenever you see a slice or `&str`, think "pointer plus length, nothing owned". Whenever you see `String` or `Vec`, think "an owner of a growable heap buffer".

## Common mistakes

- **Using `{}` on a tuple, array or `Vec` (E0277).** They have no default human format. → Use `{:?}` (or `{:#?}`).
- **Out-of-bounds index.** `days[10]` panics (or fails to compile when the compiler can see it). → Check `len()` or use `.get(i)` and handle `None`.
- **Forgetting `mut` before `push`/`push_str` (E0596).** Collections and strings are immutable by default, like every variable. → `let mut`.
- **Writing `s[0]` on a string (E0277).** UTF-8 characters vary in width. → `s.chars().nth(0)`, or a byte range such as `&s[0..1]` if you are sure of the boundary.
- **Counting characters with `len()`.** It counts bytes: `"héllo".len()` is 6. → `s.chars().count()`.
- **Slicing through a multi-byte character.** `&"héllo"[0..2]` panics. → Slice only at boundaries, or work with `chars()`.
- **Declaring a function parameter as `String` when you only read it.** Callers must then give up their text ([lesson 06](06_ownership.md)). → Take `&str` for read-only text.
- **Mixing element types in a `Vec` or array.** `vec![1, "two"]` is a compile error. → Use a tuple for mixed types (or an enum, [lesson 09](09_enums_and_pattern_matching.md)).
- **Expecting `a + b` to glue two `&str`s.** It is not defined for them. → Use `format!("{a}{b}")` or build a `String` with `push_str`.

## Interview corner

**Q1. What is the difference between `String` and `&str`?**

<details><summary>Answer</summary>

`String` is an owned, growable, heap-allocated UTF-8 buffer; the variable that holds it is responsible for freeing it. `&str` is a borrowed *view* (pointer and length) into UTF-8 text owned by something else — a `String`, or the program's read-only data for a literal. Functions that only read text should take `&str`, since it accepts both.
</details>

**Q2. Array vs `Vec` vs slice?**

<details><summary>Answer</summary>

An array `[T; N]` has a length fixed at compile time and is stored inline. A `Vec<T>` can grow and shrink, and stores its elements on the heap. A slice `&[T]` is a borrowed view of any contiguous run of elements, whether from an array or a `Vec`; it is made of a pointer and a length, so one function taking a slice serves both.
</details>

**Q3. Why can't you index a Rust string with `s[0]`?**

<details><summary>Answer</summary>

Because strings are UTF-8, where a character may take 1–4 bytes. A byte index might fall inside a character, and "the *n*-th character" requires scanning from the start. Rust refuses to hide that ambiguity and cost: use `s.chars().nth(n)` for characters, `s.as_bytes()[n]` for bytes, or a range slice on valid boundaries.
</details>

**Q4. What does `"héllo".len()` return, and why?**

<details><summary>Answer</summary>

6. `len()` returns the length in bytes, and `é` is two bytes in UTF-8. `"héllo".chars().count()` returns 5.
</details>

**Q5. What happens when you index an array out of bounds in Rust, and how does it compare with C?**

<details><summary>Answer</summary>

Rust checks the bound: the program panics with a message giving the length and the index (or the build fails if the compiler can prove it). C reads or writes whatever memory is at that address — undefined behaviour and a classic source of security bugs. `.get(i)` returns an `Option` for a non-panicking access.
</details>

**Q6. What is a tuple, and what is `()`?**

<details><summary>Answer</summary>

A tuple is a fixed-size group of values that may have different types, accessed by position (`t.0`) or destructured (`let (a, b) = t;`). `()` is the empty tuple, called *unit*: the type and the only value of "nothing meaningful", returned by functions that return nothing.
</details>

**Q7. What do `{}` and `{:?}` mean in a format string?**

<details><summary>Answer</summary>

`{}` uses the `Display` trait (user-facing text); `{:?}` uses `Debug` (programmer-facing, automatically available for many types; `{:#?}` pretty-prints over several lines). Types such as tuples and `Vec` have only `Debug`, so printing them with `{}` is a compile error.
</details>

## Exercises

Open `09-rust/code/exercises/src/compound_types_and_strings_intro.rs`, replace each `todo!()` and run `cargo test -p exercises compound_types_and_strings_intro` (from `09-rust/code`) until all five tests pass. An unsolved exercise fails with "not yet implemented" — by design. Reference solutions: `09-rust/code/solutions/src/compound_types_and_strings_intro.rs` and below.

### Exercise 1 — sum and product (easy)

`sum_and_product(a: i32, b: i32) -> (i32, i32)`: return `(a + b, a * b)`.

<details><summary>Solution</summary>

```rust
pub fn sum_and_product(a: i32, b: i32) -> (i32, i32) {
    (a + b, a * b)
}
```
A tuple expression is a value like any other, so it can be a function's return value — the Rust way to "return two things".
</details>

### Exercise 2 — first and last (easy)

`first_and_last(items: &[i32]) -> (i32, i32)`: the first and last item of a non-empty slice. Hint: the last index is `items.len() - 1`.

<details><summary>Solution</summary>

```rust
pub fn first_and_last(items: &[i32]) -> (i32, i32) {
    (items[0], items[items.len() - 1])
}
```
Python's `items[-1]` does not exist in Rust; you compute the index. For an empty slice this would panic — the exercise promises non-empty input.
</details>

### Exercise 3 — chars and bytes (medium)

`chars_and_bytes(text: &str) -> (usize, usize)`: the number of characters and the number of bytes. `"héllo"` gives `(5, 6)`.

<details><summary>Solution</summary>

```rust
pub fn chars_and_bytes(text: &str) -> (usize, usize) {
    (text.chars().count(), text.len())
}
```
`len()` is bytes; `chars().count()` walks the text and counts characters.
</details>

### Exercise 4 — clean username (medium)

`clean_username(raw: &str) -> String`: trim, lowercase, and replace each inner space with `_`; `"  Ada Lovelace "` gives `"ada_lovelace"`.

<details><summary>Solution</summary>

```rust
pub fn clean_username(raw: &str) -> String {
    raw.trim().to_lowercase().replace(' ', "_")
}
```
Each method returns a new value, so the calls chain. `replace` accepts a `char` or a `&str` as the pattern.
</details>

### Exercise 5 — append and count (medium)

`append_and_count(mut items: Vec<i32>, extra: i32) -> (Vec<i32>, usize)`: push `extra` and return the vector with its new length. The parameter is declared `mut` so you can change it.

<details><summary>Solution</summary>

```rust
pub fn append_and_count(mut items: Vec<i32>, extra: i32) -> (Vec<i32>, usize) {
    items.push(extra);
    let count = items.len();
    (items, count)
}
```
Take the length *before* building the tuple: once `items` is placed in the tuple, it has moved there (the subject of [lesson 06](06_ownership.md)). Writing `(items, items.len())` is a compile error for that reason.
</details>

## Recap

- A **tuple** groups values of different types: read with `t.0`, destructure with `let (a, b) = t;`; `()` is unit.
- An **array** `[T; N]` has a fixed length; `[]` out of bounds panics, `.get(i)` returns `None`.
- A **slice** `&a[1..3]` is a borrowed view (pointer + length): no copy, and `&[T]` parameters accept arrays and vectors.
- `&str` is a read-only view of text; `String` owns and can grow; read-only parameters should take `&str`.
- Strings are UTF-8: `len()` counts bytes, `chars().count()` counts characters, and `s[0]` is refused.
- `Vec<T>` is the growable list: `push`, `pop`, `len`, `get`, `vec![…]`; it must be `mut` to change.
- `{}` is display, `{:?}` is debug; width, alignment and precision follow the colon.

## Go deeper

- [The Rust Book — 3.2 Data Types (compound types)](https://doc.rust-lang.org/book/ch03-02-data-types.html#compound-types) — tuples and arrays, including the out-of-bounds example.
- [The Rust Book — 4.3 The Slice Type](https://doc.rust-lang.org/book/ch04-03-slices.html) — string slices and array slices explained.
- [The Rust Book — 8.2 Storing UTF-8 Encoded Text with Strings](https://doc.rust-lang.org/book/ch08-02-strings.html) — why indexing is refused, and bytes vs scalar values vs graphemes.
- [Rust by Example — Arrays and Slices](https://doc.rust-lang.org/rust-by-example/primitives/array.html) — runnable arrays, slices and `.len()`.
- [std docs — `str`](https://doc.rust-lang.org/std/primitive.str.html) — every string method with examples; search it whenever you need an operation.
- [Rustlings — strings exercises](https://github.com/rust-lang/rustlings/tree/main/exercises/09_strings) — drills on `String` versus `&str`.
- [Rust error index — E0596](https://doc.rust-lang.org/error_codes/E0596.html) — the "borrowing as mutable from an immutable binding" error.

**Next:** [lesson 04 — Functions and expressions](04_functions_and_expressions.md).
