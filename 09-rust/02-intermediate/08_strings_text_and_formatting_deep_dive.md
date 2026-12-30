# Strings, text and formatting deep dive — bytes, characters and how to print them

**09 · Rust › Intermediate · Lesson 08** · ~75 min · Level: Core · Prerequisites: [Lesson 03 — Compound types and strings (intro)](../01-basics/03_compound_types_and_strings_intro.md), [Lesson 10 — Collections](../01-basics/10_collections.md), [Lesson 11 — Error handling](../01-basics/11_error_handling.md), [Lesson 02 — Traits](02_traits.md) · updated: 2026-11-12

> **Run the example:** `cargo run -p examples --bin i08_strings_text_and_formatting_deep_dive` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises strings_text_and_formatting` · solutions in `code/solutions/src/strings_text_and_formatting.rs` (`cargo test -p solutions`)

## What you'll learn

- Explain the difference between **bytes**, **`char`s** (Unicode scalar values) and **grapheme clusters**, and why `len()` is not "number of letters".
- Say why `s[0]` does not compile and what to use instead.
- Slice strings safely on **character boundaries**, and read the panic when you do not.
- Use the most common `String`, `&str` and `char` methods.
- Format text with the **`format!` mini-language**: width, alignment, precision, bases, `{:?}` and `{:#?}`, named and positional arguments.
- Implement **`Display`** for your type and parse text with **`str::parse`** and **`FromStr`**; know what **`Cow<str>`** is for.

## Big picture

A string looks like the simplest data type, and it is one of the trickiest, because "text" is several things at once: the **bytes** stored in memory, the **characters** a programmer cares about, and the **symbols** a human sees on screen. Python hides the difference by giving you a sequence of Unicode characters and doing the encoding for you. Rust makes you choose: strings are **UTF-8 bytes** guaranteed to be valid, and every operation says whether it works on bytes or characters.

Analogy: a printed sentence is a string of letters, but a book is stored as ink dots, a file as bytes, and a reader perceives words. UTF-8 is the *file format* for text: each character takes 1 to 4 bytes. Counting letters means decoding bytes, and decoding costs time, so Rust never does it behind your back.

| Layer | Rust type / view | Example `"é"` (e with accent) | Cost to count |
|---|---|---|---|
| Bytes | `u8`, `s.len()`, `s.bytes()` | 2 bytes | free (stored) |
| Characters | `char`, `s.chars()` | 1 `char` (a code point) | walk the string |
| Grapheme clusters | what a user sees as "one letter" | 1 | needs a Unicode table (external crate) |

This lesson also covers the other half of "strings": turning values into text (`format!`, `Display`) and text into values (`parse`, `FromStr`).

## 1. Bytes, `char`s and graphemes

A Rust `String` owns a growable buffer of bytes that is always **valid UTF-8**; a `&str` is a borrowed view of such bytes ([lesson 03](../01-basics/03_compound_types_and_strings_intro.md)). The method `len()` returns the number of **bytes**; `chars().count()` returns the number of `char`s. A `char` is one Unicode *scalar value* (a code point, up to 4 bytes in UTF-8), written with single quotes.

```rust
for text in ["hello", "héllo", "नमस्ते", "😀"] {
    println!("{text:<8} bytes = {:>2}, chars = {}", text.len(), text.chars().count());
}
println!("bytes of \"hé\": {:?}", "hé".bytes().collect::<Vec<u8>>());
println!("'A' is {} byte, 'é' is {} bytes, '€' is {} bytes, '😀' is {} bytes in UTF-8",
    'A'.len_utf8(), 'é'.len_utf8(), '€'.len_utf8(), '😀'.len_utf8());
```

```text
== 1. bytes, chars and what you see ==
  hello    bytes =  5, chars = 5
  héllo    bytes =  6, chars = 5
  नमस्ते   bytes = 18, chars = 6
  😀        bytes =  4, chars = 1
  bytes of "hé": [104, 195, 169]
  'A' is 1 byte, 'é' is 2 bytes, '€' is 3 bytes, '😀' is 4 bytes in UTF-8
  'A' as u32 = 65, char::from_u32(233) = Some('é')
```

**What just happened:** ASCII letters take one byte each, so `"hello"` has equal counts. `é` needs two bytes (195 and 169), so `"héllo"` has 6 bytes but 5 characters. The Hindi word `नमस्ते` is 6 code points of 3 bytes each: 18 bytes. The emoji is one `char` but four bytes. Use `len()` for "how much memory/how many bytes to send", and `chars().count()` for "how many code points".

Even `chars()` is not "what the user sees". Unicode can build one visible letter from several code points: a plain `e` followed by a **combining accent**:

```rust
let precomposed = "é";          // one code point, U+00E9
let combining = "e\u{301}";     // 'e' followed by U+0301, the combining acute accent
println!("chars = {} vs {}, equal = {}",
    precomposed.chars().count(), combining.chars().count(), precomposed == combining);
```

```text
  precomposed "é" vs combining "e\u{301}": look alike, chars = 1 vs 2, equal = false
```

**What just happened:** two strings that look identical on screen differ in `chars` and in `==`. The unit a human calls "a character" is a **grapheme cluster** (extended grapheme cluster in the Unicode standard); the standard library does **not** segment text into graphemes, because that needs Unicode tables that change between versions. The crate [`unicode-segmentation`](https://docs.rs/unicode-segmentation/latest/unicode_segmentation/) provides `graphemes(true)`. It is an external dependency, so this course only names it and does not run it. Python has the same split: `len("e\u0301")` is 2 there too, and `unicodedata.normalize("NFC", ...)` merges them (the Rust counterpart is the `unicode-normalization` crate).

```mermaid
flowchart TD
    B["Bytes in memory: UTF-8"] --> C["chars: Unicode code points"]
    C --> G["Grapheme clusters: what a reader sees as one letter"]
    B -.->|"s.len() and s.bytes()"| B
    C -.->|"s.chars()"| C
    G -.->|"external crate"| G
```

## 2. Why `s[0]` does not compile, and how slicing works

If `"héllo"[1]` returned a byte, you would get half of `é`; if it returned a character, Rust would have to walk the string to find it (index 1 is not at byte 1). Neither is the O(1) operation `[]` promises, so Rust forbids integer indexing:

```rust
let s = String::from("hello");
let first = s[0];
```

```text
error[E0277]: the type `str` cannot be indexed by `{integer}`
   --> i08_index.rs:3:19
    |
  3 |     let first = s[0];
    |                   ^ string indices are ranges of `usize`
    |
    = help: the trait `SliceIndex<str>` is not implemented for `{integer}`
    = note: you can use `.chars().nth()` or `.bytes().nth()`
            for more information, see chapter 8 in The Book: <https://doc.rust-lang.org/book/ch08-02-strings.html#indexing-into-strings>
```

(The real message continues with a long help about `SliceIndex`; trimmed.) **How to read it:** "string indices are ranges of `usize`" means only `s[a..b]` is allowed, and the `note:` names the escape hatches: `s.chars().nth(i)` for the i-th character (O(n)) or `s.bytes().nth(i)` for the i-th byte.

**Range slices** `&s[a..b]` work on **byte** offsets, and both ends must fall on a character boundary:

```rust
let word = "héllo";
println!("&word[0..1] = {:?}", &word[0..1]);
println!("&word[0..3] = {:?}", &word[0..3]);
println!("word.get(0..2) = {:?}", word.get(0..2));
println!("is_char_boundary(2) = {}", word.is_char_boundary(2));
for (i, c) in word.char_indices() { print!("  [{i}:{c}]"); }
println!("first three chars: {}", word.chars().take(3).collect::<String>());
```

```text
== 2. slicing is by bytes, and must land on a boundary ==
  &word[0..1] = "h"
  &word[0..3] = "hé"
  word.get(0..2) = None (inside 'é': None, no panic)
  is_char_boundary(2) = false
  [0:h]  [1:é]  [3:l]  [4:l]  [5:o]
  first three chars: hél
  nth char: Some('é')
```

**What just happened:** `é` occupies bytes 1 and 2, so a slice ending at 1 or 3 is fine but one ending at 2 would cut it in half. `get(range)` is the **non-panicking** version and returns `None` for a bad cut, `is_char_boundary(i)` tests an offset, and `char_indices()` yields `(byte_offset, char)` pairs, which is the right tool for "find the offset of the n-th character". With `&word[0..2]` the program compiles and then panics:

```rust
let word = "héllo";
println!("{}", &word[0..1]);
println!("{}", &word[0..2]);
```

```text
h

thread 'main' (2888332) panicked at i08_slicepanic.rs:4:25:
end byte index 2 is not a char boundary; it is inside 'é' (bytes 1..3 of string)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

**How to read it:** the message says exactly what happened: byte 2 is inside `é`, which spans bytes 1 to 3 (end exclusive). The first line printed (`h`) before the panic. The number in parentheses after `thread 'main'` is a thread id and varies. The fix is not "pick another number" but to stop thinking in bytes: use `char_indices`, `chars().take(n)`, `get`, or the `split_*` methods, which always cut on boundaries.

## 3. `String`, `&str` and `char` methods

You will use a small toolbox again and again. Most live on `str` (and work on `String` through deref coercion, [lesson 06](06_smart_pointers_and_interior_mutability.md)); the ones that modify need an owned `String`.

```rust
let line = "  Ada Lovelace, 1815  ";
println!("{:?}", line.trim());                       // surrounding whitespace removed
println!("{:?}", line.trim().to_uppercase());
println!("{:?}", line.trim().split(',').collect::<Vec<_>>());
println!("{:?}", line.split_whitespace().collect::<Vec<_>>());
println!("{:?}", line.find("Love"));                 // byte offset
println!("{:?}", line.trim().rsplit_once(' '));
let mut s = String::from("rust");
s.push('!');         // one char
s.push_str(" fun");  // a &str
s.insert(0, '>');
```

```text
== 3. String, &str and char methods ==
  trim            = "Ada Lovelace, 1815"
  to_uppercase    = "ADA LOVELACE, 1815"
  split(',')      = ["Ada Lovelace", " 1815"]
  split_whitespace = ["Ada", "Lovelace,", "1815"]
  find("Love")    = Some(6)
  replace         = "Augusta Lovelace, 1815"
  starts_with     = true
  rsplit_once     = Some(("Ada Lovelace,", "1815"))
  built String    = ">rust! fun", capacity >= len: true
  repeat/join     = ababab / x-y-z
  char tests      = true true Some(7) Some('5')
  reversed chars  = desserts
  lines           = ["one", "two", "three"]
```

**What just happened:** `split(',')` keeps the space in `" 1815"`, while `split_whitespace()` splits on any run of whitespace and drops empty pieces. `find` returns a **byte** offset inside an `Option` (6 is where `Love` starts). `rsplit_once` cuts at the *last* match and gives both halves, a safe alternative to indexing. `to_digit(10)` and `char::from_digit` convert between digit characters and numbers. `lines()` handles both `\n` and `\r\n`. A summary:

| Task | Method |
|---|---|
| Trim | `trim()`, `trim_start()`, `trim_end()`, `trim_matches(c)`, `strip_prefix(p)`, `strip_suffix(p)` |
| Test | `starts_with`, `ends_with`, `contains`, `is_empty`, `is_char_boundary` |
| Search | `find`, `rfind`, `matches`, `char_indices` |
| Split | `split`, `splitn`, `split_once`, `split_whitespace`, `lines`, `chars`, `bytes` |
| Transform (returns a new `String`) | `to_uppercase`, `to_lowercase`, `replace`, `repeat`, `format!` |
| Build / mutate `String` | `push`, `push_str`, `insert`, `pop`, `clear`, `truncate`, `+`, `+=`, `join` |
| Char tests | `is_alphabetic`, `is_numeric`, `is_alphanumeric`, `is_whitespace`, `is_ascii_digit`, `to_digit` |

Concatenation with `+` needs an **owned** `String` on the left (it takes ownership and appends):

```rust
let a = "hello, ";
let b = "world";
let c = a + b;
```

```text
error[E0369]: cannot add `&str` to `&str`
 --> i08_addstr.rs:4:15
  |
4 |     let c = a + b;
  |             - ^ - &str
  |             | |
  |             | `+` cannot be used to concatenate two `&str` strings
  |             &str
  |
  = note: string concatenation requires an owned `String` on the left
help: create an owned `String` from a string reference
  |
4 |     let c = a.to_owned() + b;
  |              +++++++++++
```

**How to read it:** `+` is `String + &str`, because it appends into the left buffer. For anything beyond two pieces, `format!("{a}{b}")` is clearer and does not consume anything.

## 4. The formatting mini-language

`println!`, `format!`, `write!` and friends share one template language: each `{}` is a **placeholder**, optionally followed by `:` and a **format spec**: `{name:fill align width .precision type}`. Everything is optional.

```rust
let (name, qty, price) = ("tea", 3, 4.5);
println!("[{name:>8}] [{name:<8}] [{name:^8}] [{name:*^8}]");
println!("[{qty:>5}] [{qty:<5}] [{qty:05}] [{qty:+}]");
println!("[{price:8.2}] [{price:<8.1}] [{half:.0}] [{price:e}]");
println!("hex {0:x} {0:X} {0:#x} octal {0:o} binary {0:b} {0:#010b}", 255);
println!("[{big:>width$.digits$}] [{:.*}]", 2, 1.23456);
println!("positional: {1} {0} {1}", first, second);
println!("escaped braces: {{ and }}");
```

```text
== 4. the formatting mini-language ==
  [     tea] [tea     ] [  tea   ] [**tea***]
  [    3] [3    ] [00003] [+3]
  [    4.50] [4.5     ] [2] [4.5e0]
  hex ff FF 0xff octal 377 binary 11111111 0b11111111
  [  7.891] [1.23]
  positional: b a b
  escaped braces: { and }
```

**What just happened:** `>`, `<`, `^` right-, left- and centre-align inside the **width**; a character before the alignment (`*^8`) is the **fill**. A leading `0` pads numbers with zeros, `+` always shows the sign. After the dot comes the **precision**: decimals for floats (`8.2`), maximum characters for strings. Note that `{half:.0}` of 2.5 printed `2`: Rust rounds halves to the nearest even digit when formatting floats. The types: `x`/`X` hex, `o` octal, `b` binary, `e` scientific, with `#` adding the `0x`/`0b` prefix. Width and precision can come from variables with `$` (`width$`, `digits$`) or from the arguments with `.*`. `{1} {0} {1}` picks arguments by position, and `{name}` captures the variable called `name` from the surrounding code.

| Spec | Meaning | Example → output |
|---|---|---|
| `{:>8}` | right-align in 8 columns | `"tea"` → `     tea` |
| `{:08.3}` | zero-pad, 3 decimals, width 8 | `3.14159` → `0003.142` |
| `{:+}` | show sign | `3` → `+3` |
| `{:#x}` | hex with prefix | `255` → `0xff` |
| `{:?}` | Debug (programmer view) | `"a"` → `"a"` |
| `{:#?}` | pretty Debug (multi-line) | struct → indented |
| `{:e}` | scientific | `4.5` → `4.5e0` |

**`{}` versus `{:?}`.** `{}` uses the `Display` trait (the "user-facing" text), `{:?}` uses `Debug` (the "programmer-facing" text, usually derived), and `{:#?}` is Debug spread over several lines:

```text
== 5. Debug versus Display ==
  {:?} -> ["one", "two"]
  {:#?} ->
[
    "one",
    "two",
]
  string debug: "say \"hi\"\n" / display: say "hi"

  Some("x") debug: Some("x")
```

**What just happened:** Debug shows strings with quotes and escapes (`\"`, `\n`), so you can see invisible characters; Display prints the raw text (including the real newline, hence the blank line). Vectors and `Option` have only Debug; there is no default way to show a list to an end user.

## 5. Implementing `Display`

Printing your own type with `{}` needs `impl fmt::Display`. Without one the compiler tells you:

```rust
struct Point { x: i32, y: i32 }
let p = Point { x: 1, y: 2 };
println!("{p}");
```

```text
error[E0277]: `Point` doesn't implement `std::fmt::Display`
 --> i08_nodisplay.rs:8:15
  |
8 |     println!("{p}");
  |               ^^^ `Point` cannot be formatted with the default formatter
  |
help: the trait `std::fmt::Display` is not implemented for `Point`
 --> i08_nodisplay.rs:1:1
  |
1 | struct Point {
  | ^^^^^^^^^^^^
  = note: in format strings you may be able to use `{:?}` (or `{:#?}` for pretty-print) instead
```

**How to read it:** "default formatter" means `{}`; the note offers Debug as an alternative (derive it) if you only need developer output. For user-facing text, implement the trait:

```rust
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}
```

```text
== 6. implementing Display ==
  p = (3, -4)
  to_string() length = 7
  plain Display with width:  [(3, -4)]
  using f.pad, width works:  [     (3, -4)]
```

**What just happened:** `write!` writes into the formatter and returns a `fmt::Result` (you propagate it, no `?` needed at the end). Once a type implements `Display`, it gets **`to_string()`** for free (through a blanket implementation of `ToString`), which is why the `.to_string().len()` call worked. A subtle point: `{:>12}` on the plain `Point` did **not** pad, because `write!` ignores the width requested by the caller. Handing a finished string to **`f.pad(&text)`** makes your type obey width, fill and alignment like the built-in ones. Rule: implement `Display` for human-facing text; derive `Debug` for debugging.

## 6. Parsing: `str::parse` and `FromStr`

`parse::<T>()` turns text into a value of type `T` for any `T: FromStr`. It returns a `Result`, because the text may not be valid:

```rust
println!("{:?}", "42".parse::<i32>());
println!("{:?}", " 42".parse::<i32>());
println!("{:?}", "".parse::<i32>());
println!("{:?}", "300".parse::<u8>());
println!("{:?}", "2.5e3".parse::<f64>());
println!("{:?}", "true".parse::<bool>());
```

```text
== 7. parsing ==
  "42".parse::<i32>()    = Ok(42)
  " 42".parse::<i32>()   = Err(ParseIntError { kind: InvalidDigit })
  "4x".parse::<i32>()    = Err(ParseIntError { kind: InvalidDigit })
  "".parse::<i32>()      = Err(ParseIntError { kind: Empty })
  "300".parse::<u8>()    = Err(ParseIntError { kind: PosOverflow })
  "2.5e3".parse::<f64>() = Ok(2500.0)
  "true".parse::<bool>() = Ok(true)
  error message: invalid digit found in string
```

**What just happened:** the *target type* decides what is valid: 300 is a fine number but does not fit `u8` (`PosOverflow`). Surrounding spaces are **not** ignored (call `trim()` first), the empty string is its own error, and the error's `Display` text is a readable sentence (`e` printed in the last line). If you leave the target type out, the compiler cannot guess:

```rust
let n = "42".parse().unwrap();
```

```text
error[E0284]: type annotations needed
    --> i08_parseinfer.rs:2:9
     |
   2 |     let n = "42".parse().unwrap();
     |         ^        ----- type must be known at this point
     |
     = note: cannot satisfy `<_ as FromStr>::Err == _`
     = note: the type must also implement `FromStr`
help: consider giving `n` an explicit type
     |
   2 |     let n: /* Type */ = "42".parse().unwrap();
     |          ++++++++++++
```

**How to read it:** `parse` is generic over its result, so write `parse::<i32>()` ("turbofish") or `let n: i32 = ...`. (Python's `int("42")` names the type in the function; here the type is a parameter.)

To make **your** type parseable, implement `FromStr`, and `"...".parse::<MyType>()` works:

```rust
impl FromStr for Rgb {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let hex = s.strip_prefix('#').ok_or("must start with '#'")?;
        if hex.len() != 6 {
            return Err(format!("expected 6 hex digits, got {}", hex.len()));
        }
        let part = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|e| e.to_string());
        Ok(Rgb(part(0)?, part(2)?, part(4)?))
    }
}
```

```text
  "#ff8800".parse::<Rgb>() = Ok(Rgb(255, 136, 0))
  "ff8800".parse::<Rgb>()  = Err("must start with '#'")
  "#ff88".parse::<Rgb>()   = Err("expected 6 hex digits, got 4")
  "#gg0000".parse::<Rgb>() = Err("invalid digit found in string")
```

**What just happened:** each failure returns a specific `Err` rather than panicking. `strip_prefix` returns an `Option` that `ok_or` turns into a `Result` for `?`; the `&hex[i..i + 2]` slice is safe only because we checked the length *and* the text is ASCII hex (a non-ASCII digit would panic on the slice; real code would check `hex.is_ascii()` first). `Display` and `FromStr` are natural opposites: whatever `to_string()` produces, `parse()` should be able to read back (exercise 4 tests this round trip).

```mermaid
flowchart LR
    T["Text: &str"] -->|"parse or from_str"| V["Value: your type"]
    V -->|"Display, to_string, format!"| T
    T -->|"bad input"| E["Err: ParseIntError or your own error"]
```

## 7. `Cow<str>`: borrow when you can, allocate when you must

A function that *sometimes* needs to change its input and often does not faces a choice: always return `String` (allocate every time) or return `&str` (cannot modify). **`Cow<'a, str>`** ("clone on write") is an enum with two variants: `Borrowed(&'a str)` and `Owned(String)`. It lets a function return the original text untouched when nothing changed, and an owned copy only when it did.

```rust
fn collapse_spaces(text: &str) -> Cow<'_, str> {
    if text.contains("  ") {
        Cow::Owned(text.split_whitespace().collect::<Vec<_>>().join(" "))
    } else {
        Cow::Borrowed(text)
    }
}
```

```text
== 8. Cow<str>: borrow when you can, allocate when you must ==
  "already tidy" -> Borrowed (no allocation)
  "too many spaces" -> Owned (allocated)
```

**What just happened:** the first input was already fine, so the result still points into the original text; the second needed a rewrite, so a new `String` was built. The caller uses the result like a `&str` (a `Cow` derefs to it) and calls `.into_owned()` if it needs a `String`. The standard library uses this pattern, for example in `String::from_utf8_lossy`. Reach for `Cow` when profiling shows the unconditional allocation matters; otherwise a plain `String` is fine.

Last, a few other literal forms: **raw strings** (`r"C:\path"`, `r#"with "quotes""#`) take everything literally, and **byte strings** `b"hi!"` are `&[u8; 3]` arrays, not text. Converting bytes into text can fail:

```text
== 9. raw strings, escapes and bytes ==
  escapes: tab[	] quote["] unicode[😀] backslash[\]
  raw: C:\path\n "quoted"
  byte string: [104, 105, 33]
  from_utf8(valid):   Ok("hi")
  from_utf8(invalid): true
  from_utf8_lossy:    H�I
```

`String::from_utf8(vec)` validates and returns a `Result`; `from_utf8_lossy` replaces invalid bytes with the replacement character `�` and returns a `Cow<str>`.

## From Python

```python
for t in ["hello", "héllo", "नमस्ते", "😀"]:
    print(f"{t:<8} len={len(t)} utf8={len(t.encode())}")
# hello    len=5 utf8=5
# héllo    len=5 utf8=6
# नमस्ते   len=6 utf8=18
# 😀        len=1 utf8=4

print("héllo"[0:2])                       # hé      slicing is by CHARACTER: never fails
print("héllo".encode()[0:2])              # b'h\xc3'   bytes: cut in the middle of é
# .decode() of that raises UnicodeDecodeError: ... unexpected end of data

name, qty, price = "tea", 3, 4.5
print(f"[{name:>8}] [{name:^8}] [{name:*^8}] [{qty:05}] [{price:8.2f}] [{255:#x}] [{255:#010b}]")
# [     tea] [  tea   ] [**tea***] [00003] [    4.50] [0xff] [0b11111111]
print(f"{name!r} {1234567:,}")             # 'tea' 1,234,567
int("4x")   # ValueError: invalid literal for int() with base 10: '4x'
```

```rust
let (name, qty, price) = ("tea", 3, 4.5);
println!("[{name:>8}] [{name:^8}] [{name:*^8}] [{qty:05}] [{price:8.2}] [{:#x}] [{:#010b}]", 255, 255);
// [     tea] [  tea   ] [**tea***] [00003] [    4.50] [0xff] [0b11111111]
println!("{name:?}");                      // "tea"   (Debug uses double quotes)
```

| Idea | Python | Rust |
|---|---|---|
| `str` is | a sequence of code points | UTF-8 **bytes**, validated |
| Length | `len(s)` counts characters | `s.len()` counts **bytes**; `s.chars().count()` counts chars |
| Indexing | `s[0]` is a character | `s[0]` does not compile; `chars().nth(0)` |
| Slicing | by character, never fails | by **byte**, panics off a boundary; `get()` is checked |
| Bytes type | `bytes` (separate type) | `&[u8]` / `Vec<u8>`; `String::from_utf8` validates |
| Format | f-strings `f"{x:>8.2f}"` | `format!("{x:>8.2}")`: same mini-language, no `f` type letter |
| `repr` / `str` | `repr(x)` / `str(x)` | `{:?}` Debug / `{}` Display |
| Parse | `int(s)` raises `ValueError` | `s.parse::<i32>()` returns `Result` |
| Make type printable | `__str__`, `__repr__` | `impl Display`, `#[derive(Debug)]` |
| Concatenate | `a + b` any strs | `String + &str` only; `format!` for the rest |
| Conditional copy | n/a | `Cow<str>` |

The mental-model shift: Python gives you an abstract sequence of characters at the cost of 1 to 4 bytes per character in memory and a hidden encoding step. Rust gives you the real encoded bytes, cheap slicing and borrowing, and expects you to say **"bytes or characters?"** for every operation. The f-string and Rust format languages are close cousins; the differences are small (`{:e}` prints `4.5e0`, not `4.500000e+00`, and `{x:.0}` rounds a tie to even like Python's `round`).

## Visualize it

```mermaid
flowchart TD
    Q["What do you want from a string"] --> A["Bytes: size, transfer, hashing"]
    Q --> B["Characters: iterate, count, transform"]
    Q --> C["Words, lines, fields"]
    Q --> D["What a person sees as letters"]
    A --> A1["len, bytes, as_bytes"]
    B --> B1["chars, char_indices, to_uppercase"]
    C --> C1["split_whitespace, lines, split_once, parse"]
    D --> D1["unicode-segmentation crate, not std"]
```

**Reading the diagram:** start from the question, not the method. Sizes and I/O are byte questions. Per-character work uses `chars`. Anything shaped like words, lines or fields should use the `split_*` family, which cuts on boundaries for you and so avoids the slicing panic entirely. The fourth box is the only one the standard library cannot answer.

## Common mistakes

- **Treating `len()` as the number of characters.** It counts bytes. For `"héllo"` it is 6. Use `chars().count()` when you mean characters, and remember it walks the string.
- **Slicing with arbitrary byte offsets.** `&s[0..2]` panics inside a multi-byte character. Use `get()`, `char_indices()` or `split_once`, and test with non-ASCII input.
- **Trying `s[i]`.** It does not compile. Choose `s.chars().nth(i)` or `s.as_bytes()[i]` (a `u8`, only meaningful for ASCII).
- **Calling `.chars().rev()` on text with combining marks** and expecting a correct reversal. It reverses code points, so accents detach from their letters. Graphemes need a crate.
- **Comparing strings that look equal but are normalised differently** (`é` versus `e` plus an accent). Normalise first (the `unicode-normalization` crate) when comparing user text.
- **Writing `a + b` with two `&str`.** The left side must be a `String`. Use `format!`, or `a.to_owned() + b`.
- **Forgetting `trim()` before `parse()`.** `" 42"` and `"42\n"` are errors. Trim input read from files and stdin.
- **Parsing without saying the target type.** `"42".parse().unwrap()` needs `::<i32>` or a typed `let`.
- **Implementing `Display` with `write!` and expecting `{:>10}` to work.** Use `f.pad(...)` to honour width and alignment.
- **Using `unwrap()` on `parse`** for user input. Return the `Result` or provide a default with `unwrap_or`.

## Interview corner

**Q1. Why can't you index a Rust `String` with `s[i]`?**

<details><summary>Answer</summary>

Strings are UTF-8, where a character takes 1 to 4 bytes. A byte index could land in the middle of a character, and a character index would need an O(n) scan, which is not what `[]` promises. So `s[i]` is rejected at compile time. Use `s.chars().nth(i)` for the i-th character, `s.as_bytes()[i]` for a byte, or a range slice `&s[a..b]` that lands on character boundaries.
</details>

**Q2. What is the difference between `len()` and `chars().count()`?**

<details><summary>Answer</summary>

`len()` is the number of bytes (constant time, it is stored). `chars().count()` is the number of Unicode scalar values (`char`s) and walks the whole string. They agree only for ASCII. Neither equals the number of user-perceived characters (graphemes), which needs the `unicode-segmentation` crate.
</details>

**Q3. What is the difference between `String`, `&str`, `char` and `&[u8]`?**

<details><summary>Answer</summary>

`String` owns a growable UTF-8 buffer on the heap. `&str` borrows a slice of UTF-8 bytes (a literal, part of a `String`, ...). `char` is one Unicode scalar value (4 bytes in memory). `&[u8]` is raw bytes with no encoding guarantee; converting to text requires `str::from_utf8`, which validates. Functions should take `&str` so they accept both `&String` and literals.
</details>

**Q4. What happens if you slice a `&str` in the middle of a multi-byte character?**

<details><summary>Answer</summary>

It panics at run time with a message such as "byte index 2 is not a char boundary; it is inside 'é'". The compiler cannot check it because offsets are values. Use `get(a..b)` (returns `None`), `is_char_boundary`, or `char_indices` to find valid offsets.
</details>

**Q5. How do `Display` and `Debug` differ, and what do you get from implementing `Display`?**

<details><summary>Answer</summary>

`Display` (`{}`) is the user-facing format you write by hand; `Debug` (`{:?}`, `{:#?}` for pretty) is the developer format, usually `#[derive(Debug)]`. Implementing `Display` also gives you `to_string()` through the blanket `ToString` implementation. To honour width and alignment from the caller, write the finished text with `f.pad`.
</details>

**Q6. How do you turn a string into a number, and into your own type?**

<details><summary>Answer</summary>

`s.parse::<T>()` works for any `T: FromStr` and returns `Result<T, T::Err>`; whitespace is not ignored, so trim first. For your own type, implement `FromStr` (`from_str(&str) -> Result<Self, Self::Err>`), and `"...".parse::<MyType>()` works. Pair it with `Display` so the text round-trips.
</details>

**Q7. What is `Cow<str>` and when would you use it?**

<details><summary>Answer</summary>

An enum `Cow::Borrowed(&str) | Cow::Owned(String)` ("clone on write"). A function returns `Borrowed` when it can hand back its input unchanged and allocates an `Owned` string only when it must modify something, which saves allocations in the common no-change path. Typical examples are escaping, normalising or lossy UTF-8 decoding.
</details>

## Exercises

Open `09-rust/code/exercises/src/strings_text_and_formatting.rs`, replace each `todo!()`, then run `cargo test -p exercises strings_text_and_formatting` (from `09-rust/code`) until all eight tests pass.

### Exercise 1 — take the first n characters (easy)

`take_chars(text, n) -> &str` returns the longest prefix of at most `n` **characters**. It must not panic for `"héllo"` or emoji.

<details><summary>Solution</summary>

```rust
pub fn take_chars(text: &str, n: usize) -> &str {
    match text.char_indices().nth(n) {
        Some((byte_index, _)) => &text[..byte_index],
        None => text,
    }
}
```

`char_indices().nth(n)` yields the byte offset where the n-th character starts, which is a valid boundary by construction. If there are fewer than `n + 1` characters, the whole text is the answer.
</details>

### Exercise 2 — title case (easy)

`title_case(text) -> String` capitalises the first letter of each whitespace-separated word, lowercases the rest, and joins the words with single spaces. It must handle `"élan vital"` (a non-ASCII first letter).

<details><summary>Solution</summary>

```rust
pub fn title_case(text: &str) -> String {
    text.split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => {
                    first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase()
                }
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
```

`char::to_uppercase` returns an iterator (some letters uppercase to several characters), so it is collected into a `String`. `chars.as_str()` is the remaining text after the first character.
</details>

### Exercise 3 — format a table row (medium)

`table_row(name, qty, price) -> String`: name left-aligned in 10 columns, quantity right-aligned in 5, price right-aligned in 8 with two decimals, separated by `|`. For example `table_row("apple", 3, 1.5)` is `"apple     |    3|    1.50"`.

<details><summary>Solution</summary>

```rust
pub fn table_row(name: &str, qty: u32, price: f64) -> String {
    format!("{name:<10}|{qty:>5}|{price:>8.2}")
}
```

One `format!` with three specs: `<10`, `>5` and `>8.2`. The test with `10.256` shows that precision rounds (`10.26`).
</details>

### Exercise 4 — a point you can print and parse (medium)

Implement `Display` for `Point` (`(3, -4)`) and `FromStr` (`"(3, -4)"`, spaces around the numbers allowed; anything else is an `Err`). A round-trip test checks that `to_string().parse()` returns the same point.

<details><summary>Solution</summary>

```rust
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl FromStr for Point {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inner = s
            .trim()
            .strip_prefix('(')
            .and_then(|rest| rest.strip_suffix(')'))
            .ok_or("expected a point written as (x, y)")?;
        let (x, y) = inner.split_once(',').ok_or("expected a comma")?;
        let x = x.trim().parse().map_err(|e| format!("bad x: {e}"))?;
        let y = y.trim().parse().map_err(|e| format!("bad y: {e}"))?;
        Ok(Point { x, y })
    }
}
```

`"(1, 2, 3)"` fails because `"2, 3"` does not parse as one `i32`. The types of `x` and `y` are inferred from the struct fields. `ok_or("...")?` works because `&str` converts into the `String` error type.
</details>

### Exercise 5 — normalise whitespace without needless allocation (hard)

`normalize_spaces(text) -> Cow<str>` collapses every run of whitespace into one space and trims the ends. When the text is already in that form it must return `Cow::Borrowed`.

<details><summary>Solution</summary>

```rust
pub fn normalize_spaces(text: &str) -> Cow<'_, str> {
    let normalized = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if normalized == text {
        Cow::Borrowed(text)
    } else {
        Cow::Owned(normalized)
    }
}
```

This version builds the normalised text to compare. It meets the tests, but it allocates in the common case too. A better version checks first (for example with `text.split(' ').any(str::is_empty)` plus a check for other whitespace characters) and builds a `String` only on a mismatch, which is the whole point of `Cow`; treat that as a bonus.
</details>

## Recap

- A `String` is valid UTF-8 bytes. `len()` counts bytes, `chars()` yields code points, and graphemes need a crate.
- `s[i]` does not compile; range slices use byte offsets and panic off a character boundary. Prefer `get`, `char_indices`, `chars().take(n)` and the `split_*` methods.
- `+` needs an owned `String` on the left; `format!` joins anything.
- Format specs follow `{name:fill align width .precision type}`; `{}` is Display, `{:?}` is Debug, `{:#?}` is pretty Debug.
- Implement `Display` for user-facing text (you get `to_string()`); use `f.pad` if width should apply.
- `parse::<T>()` returns a `Result`; state `T`; trim input first; implement `FromStr` for your own types.
- `Cow<str>` returns borrowed text when nothing changed and allocates only when it must.

## Go deeper

- [The Rust Book, chapter 8.2: Storing UTF-8 Encoded Text with Strings](https://doc.rust-lang.org/book/ch08-02-strings.html) — bytes, scalar values and grapheme clusters, explained with the Hindi example.
- [std::fmt module documentation](https://doc.rust-lang.org/std/fmt/index.html) — the complete formatting mini-language: fill, align, sign, width, precision and every trait.
- [The `str` primitive type](https://doc.rust-lang.org/std/primitive.str.html) — all string-slice methods with examples.
- [std::borrow::Cow](https://doc.rust-lang.org/std/borrow/enum.Cow.html) — the clone-on-write enum and its conversion methods.
- [std::str::FromStr](https://doc.rust-lang.org/std/str/trait.FromStr.html) — the parsing trait and a worked example.
- [unicode-segmentation (docs.rs)](https://docs.rs/unicode-segmentation/latest/unicode_segmentation/) — grapheme and word boundaries, the crate this lesson names (not run here).
- [Python's Unicode HOWTO](https://docs.python.org/3/howto/unicode.html) — the Python view of the same ideas, useful for comparing with Rust.

**Next:** [lesson 09 — Idiomatic Rust and patterns](09_idiomatic_rust_and_patterns.md).
