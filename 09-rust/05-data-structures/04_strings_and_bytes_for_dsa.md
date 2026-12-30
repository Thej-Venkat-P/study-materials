# Strings and bytes for DSA — index with `as_bytes()`, count with `[usize; 26]`, mind the UTF-8

**09 · Rust › Data structures · Lesson 04** · ~75 min · Level: Core · Prerequisites: [Lesson 03 — Binary search and sorted vecs](03_binary_search_and_sorted_vecs.md), [Lesson 02 — Vec and slices internals](02_vec_and_slices_internals.md), [Lesson 10 — Collections](../01-basics/10_collections.md), [Lesson 08 — Strings, text and formatting deep dive](../02-intermediate/08_strings_text_and_formatting_deep_dive.md), [Python arrays, bytes and memoryview](../../01-python/04-data-structures/09_arrays_bytes_and_memoryview.ipynb) · updated: 2026-11-22

> **Run the example:** `cargo run --release -p examples --bin d04_strings_and_bytes_for_dsa` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises ds_strings_and_bytes` · solutions in `code/solutions/src/ds_strings_and_bytes.rs` (`cargo test -p solutions`)
> **Toolchain used for the outputs and errors below:** `rustc 1.99.1 (2026-10-13)`, as of November 2026.

## What you'll learn

- Index a string by position the DSA way: `s.as_bytes()[i]`, and write `b'a'` arithmetic for letter problems.
- Count letters with a fixed array (`[usize; 26]`) and use arrays as `HashMap` keys.
- Explain when bytes are right and when you need `chars()`, and what an invalid byte slice does (a panic).
- Build and convert strings: `String::with_capacity`, `push`, `collect`, `from_utf8`, `from_utf8_lossy`, `join`.
- Solve the classic string patterns: anagram, palindrome with two pointers, sliding window, grouping by signature.
- Read the compiler errors you meet when mixing `u8`, `char` and `usize`.

## Big picture

LeetCode string problems usually say "lowercase English letters" or "ASCII". For those, the fastest and simplest Rust is to forget `char` and treat the string as a **slice of bytes**: `s.as_bytes()` gives a `&[u8]` you can index, compare and count in O(1) per item, exactly like the `Vec<i32>` of the earlier lessons. The price is that you must remember Rust strings are UTF-8, so bytes and characters are not the same thing outside ASCII.

An everyday picture: a book written in a mix of one-line and multi-line symbols. If every symbol is one line (ASCII), "the 5th symbol" is simply line 5. If some symbols take two to four lines (`é`, `世`, emoji), the 5th line may be the middle of a symbol. `as_bytes()` numbers the **lines**; `chars()` walks the **symbols**.

| Python | Rust | Note |
|---|---|---|
| `s[i]` (a one-character `str`) | `s.as_bytes()[i]` (a `u8`) | `s[i]` does not compile in Rust |
| `ord(c)`, `chr(n)` | `c as u32`, `char::from(b)` / `n as char` | `n as char` only for `u8` |
| `bytes`, `bytearray` | `&[u8]`, `Vec<u8>` | a mutable byte buffer is a `Vec<u8>` |
| `memoryview(b)[a:b]` | `&b[a..b]` | every slice in Rust is already a zero-copy view |
| `collections.Counter(s)` | `[usize; 26]` or `HashMap<char, usize>` | the array is faster and needs no hashing |
| `''.join(parts)` | `parts.join("")` or `collect::<String>()` | |

## 1. Bytes and `b'a'` arithmetic

`s.as_bytes()` returns the string's UTF-8 bytes as `&[u8]` with no copying. A **byte literal** `b'a'` is a `u8` holding the ASCII code (97). Subtracting two `u8`s gives a position in the alphabet.

```rust
let b = "hello".as_bytes();
b[1] == b'e';                      // true: 101
b'e' - b'a';                       // 4: 'e' is the fifth letter, so position 4
(b'a' + 3) as char;                // 'd': back from a number to a char
char::from(104u8);                 // 'h'
b'q'.is_ascii_lowercase();         // true
b'7' - b'0';                       // 7: the digit's value
```

```text
== 1. bytes and b'a' arithmetic ==
  "hello".as_bytes() = [104, 101, 108, 108, 111]
  b[1] = 101 = b'e' ? true
  b'e' - b'a' = 4 (position in the alphabet)
  (b'a' + 3) as char = 'd'
  char::from(104u8) = 'h', 'z' as u32 = 122
  is_ascii_lowercase on b'q', b'Q', b'7': true false false
  digit value of b'7': 7
```

**What just happened:** `"hello"` is the five numbers 104, 101, 108, 108, 111. Python's `ord("e") - ord("a")` is `b'e' - b'a'` here. A `u8` is an unsigned byte, so `b - b'a'` is only valid when `b >= b'a'`; on `b'A'` it would underflow ([lesson 01](01_complexity_and_dsa_in_rust.md)) in a debug build. `as char` converts a `u8` to its character; it is **only allowed from `u8`** (a `u32` needs `char::from_u32`, which returns an `Option` because not every number is a character).

Mixing the types is the usual first error. Subtracting a `char` literal (`'a'`, single quotes) from a byte (`b`, a `u8`):

```rust
counts[(b - 'a') as usize] += 1;
```

```text
error[E0277]: cannot subtract `char` from `u8`
   --> s1.rs:5:19
    |
  5 |         counts[(b - 'a') as usize] += 1;
    |                   ^ no implementation for `u8 - char`
    |
    = help: the trait `Sub<char>` is not implemented for `u8`
```

(The compiler then lists the types that `u8` *can* subtract, with pointers into the standard library; that part is cut.) **How to read it:** `'a'` is a `char`, `b'a'` is a `u8`; arithmetic needs both sides to be the same type. Write `b'a'`. And indexing needs a `usize`:

```rust
counts[b - b'a'] += 1;
```

```text
error[E0277]: the type `[i32]` cannot be indexed by `u8`
   --> s2.rs:5:16
    |
  5 |         counts[b - b'a'] += 1;
    |                ^^^^^^^^ slice indices are of type `usize` or ranges of `usize`
    |
    = help: the trait `SliceIndex<[i32]>` is not implemented for `u8`
```

**How to read it:** the message is lesson 01's index rule again, now with a `u8`. The pattern to memorize is `counts[(b - b'a') as usize]`.

## 2. `[usize; 26]` counters

A fixed-size array indexed by the letter's position replaces `Counter` for lowercase letters: no hashing, no allocation, the whole table is 208 bytes that sit in cache.

```rust
let mut counts = [0usize; 26];
for b in "mississippi".bytes() {
    counts[(b - b'a') as usize] += 1;
}
```

```text
== 2. [usize; 26] counters ==
  mississippi -> i=4 m=1 p=2 s=4
  is_anagram("listen", "silent") = true
  is_anagram("rat", "car")       = false
```

**What just happened:** `bytes()` iterates the bytes without a slice; each letter increments its own cell. Mississippi has four `i`, one `m`, two `p`, four `s`. For an **anagram** test, add 1 for each letter of `s` and subtract 1 for each letter of `t` in the same pass; if every cell ends at 0, the two strings use exactly the same letters. The length check comes first, because strings of different lengths cannot be anagrams.

| Alphabet | Counter | Index |
|---|---|---|
| lowercase `a`-`z` | `[usize; 26]` | `(b - b'a') as usize` |
| upper and lower case | `[usize; 52]` or two arrays | `b - b'A'`, `b - b'a'` |
| any ASCII | `[usize; 128]` | `b as usize` |
| any byte | `[usize; 256]` | `b as usize` |
| Unicode text | `HashMap<char, usize>` | the key is the `char` |

## 3. UTF-8: bytes are not characters

Everything above assumes one byte per character. Rust strings are UTF-8 ([lesson 10](../01-basics/10_collections.md) in the basics section): ASCII takes 1 byte, `é` takes 2, `世` takes 3, emoji take 4.

```text
== 3. UTF-8: chars are not bytes ==
  "héllo, 世界!": len() = 15 bytes, chars().count() = 10
  bytes of 'é': [195, 169]
  char_indices: [(0, 'h'), (1, 'é'), (3, 'l'), (4, 'l')]
  is_char_boundary(1) = true, is_char_boundary(2) = false
  &w[0..1] = "h", w.get(0..2) = None
  b'a' arithmetic on non-ASCII would be wrong; guard with is_ascii(): true / false
```

**What just happened:** the string `héllo, 世界!` has 10 characters but 15 bytes: `é` costs 2 and each of the two Chinese characters 3. `char_indices` pairs each character with its **byte offset**: `é` starts at 1, and the next `l` starts at 3 (not 2). Index 2 is *inside* `é`, so `is_char_boundary(2)` is false, and slicing there is refused. `&w[0..1]` is fine (`"h"`); `w.get(0..2)` returns `None` instead of panicking. The last line is the safety check for byte-based code: `is_ascii()` is `true` for plain text and `false` once any non-ASCII byte appears.

Slicing a `&str` at a position that is not a character boundary **panics**:

```rust
let w = String::from("héllo");
let n = w.len() - 4;        // 2
println!("{}", &w[0..n]);
```

```text
thread 'main' panicked at s4.rs:4:22:
end byte index 2 is not a char boundary; it is inside 'é' (bytes 1..3 of string)
```

(Real run; the thread id Rust prints after `'main'` is omitted.) Python's `s[0:2]` never fails because indexing there counts characters. The rules of thumb:

- **LeetCode says "lowercase English letters" or ASCII:** use bytes. Index with `as_bytes()`, count with arrays. Slicing by byte offsets is then always safe.
- **The text may be Unicode:** iterate with `chars()` or `char_indices()`, count with a `HashMap<char, _>`, and slice only at offsets that came from `char_indices` or are checked with `is_char_boundary`.
- **Need "the i-th character"** repeatedly: collect once into a `Vec<char>` (`let cs: Vec<char> = s.chars().collect();`) and index that.

Why not call `s.chars().nth(i)` in a loop? Because `nth` has to walk from the start each time (characters have variable width), so the loop becomes O(n²):

```text
== 4. chars().nth(i) is O(n); bytes()[i] is O(1) (machine-dependent) ==
  20000 == 20000; chars().nth 12.51 ms vs as_bytes()[i] 0.007 ms
```

**What just happened:** both loops counted the 20 000 letters `a` (the first line starts with the counts to prove they agree). The `chars().nth` version took about 1800 times longer. The numbers depend on the machine and the optimizer, but the quadratic growth does not: double the string and the first time quadruples. (The byte loop is so fast partly because the optimizer can turn it into a simple count; the lesson is the O(n) versus O(n²) shape.)

## 4. Building strings

A `String` is a `Vec<u8>` that must stay valid UTF-8 ([lesson 10](../01-basics/10_collections.md) basics), so it has the same growth behaviour as the `Vec` of [lesson 02](02_vec_and_slices_internals.md): `with_capacity` avoids reallocations, `push` adds a `char`, `push_str` or `+=` adds a `&str`.

```rust
let mut out = String::with_capacity(16);
out.push('R'); out.push_str("ust"); out += "!";
let rev: String = "stressed".chars().rev().collect();
let caesar: String = "hello".bytes().map(|b| ((b - b'a' + 3) % 26 + b'a') as char).collect();
String::from_utf8(vec![82, 117, 115, 116]);    // Ok("Rust")
String::from_utf8(vec![0xff]).is_err();         // true: not valid UTF-8
String::from_utf8_lossy(&[72, 0xff, 105]);      // "H\u{fffd}i": bad bytes replaced
```

```text
== 5. building strings ==
  push / push_str / +=  -> "Rust!" (len 5, capacity >= 16: true)
  chars().rev().collect::<String>() = "desserts"
  caesar shift 3 = "khoor"
  String::from_utf8(vec) = Ok("Rust")
  String::from_utf8(vec![0xff]).is_err() = true
  from_utf8_lossy(&[72, 0xff, 105]) = "H�i"
  join: "to be or", concat: "tobeor", repeat: "ababab"
  format!: id-007
```

| Task | Rust | Python |
|---|---|---|
| append a character | `s.push(c)` | `s += c` (copies!) |
| append a string | `s.push_str("ab")` or `s += "ab"` | `s += "ab"` |
| join a list | `parts.join(" ")` | `" ".join(parts)` |
| reverse | `s.chars().rev().collect::<String>()` | `s[::-1]` |
| bytes back to text | `String::from_utf8(v)` → `Result` | `v.decode()` |
| number to text | `n.to_string()`, `format!("{n}")` | `str(n)` |
| repeat | `"ab".repeat(3)` | `"ab" * 3` |

**What just happened:** the caesar shift works on bytes: `b - b'a'` is the position, `+ 3` and `% 26` wrap the alphabet (`h` becomes `k`, `e` becomes `h`, `l` becomes `o`, `o` becomes `r`: `hello` turns into `khoor`), `+ b'a'` goes back to a byte, and `as char` turns it into a character so `collect` can build a `String`. `String::from_utf8` returns `Result<String, FromUtf8Error>` because arbitrary bytes might not be valid UTF-8; `from_utf8_lossy` never fails and shows the replacement character `�` instead. One more error that every beginner meets: `+` takes a `String` on the left and a `&str` on the right.

```rust
let c = a + b;     // a, b: String
```

```text
error[E0308]: mismatched types
 --> s3.rs:4:17
  |
4 |     let c = a + b;
  |                 ^ expected `&str`, found `String`
  |
help: consider borrowing here
  |
4 |     let c = a + &b;
  |                 +
```

**How to read it:** `a + &b` moves `a`'s buffer into the result and appends a borrowed `b`; `a` is consumed. If you want both to stay usable, use `format!("{a}{b}")`. In loops prefer `push_str`; building a long string with repeated `a = a + &x` still works, but `push_str` expresses the in-place growth.

## 5. Patterns

Four patterns cover most string problems. All four are in the example and in the exercises.

**Palindrome with two pointers (half-open).** Keep `i` at the left end and `j` one past the right end; skip non-alphanumeric bytes, compare the rest ignoring case.

```rust
let b = s.as_bytes();
let (mut i, mut j) = (0, b.len());
while i + 1 < j {
    if !b[i].is_ascii_alphanumeric()          { i += 1; }
    else if !b[j - 1].is_ascii_alphanumeric() { j -= 1; }
    else if !b[i].eq_ignore_ascii_case(&b[j - 1]) { return false; }
    else { i += 1; j -= 1; }
}
true
```

**Sliding window with last-seen positions** (longest substring without repeats): keep the window start `start` and an array `last_seen[byte]`; when the current byte was last seen inside the window, move `start` just past that earlier copy.

**Grouping by signature**: two words are anagrams exactly when their letter counts are equal, so the `[u8; 26]` count array is a perfect **hash key**. Arrays of `Hash + Eq` items are themselves `Hash + Eq`, so no sorting or string building is needed:

```rust
let mut groups: HashMap<[u8; 26], Vec<&str>> = HashMap::new();
for w in ["eat", "tea", "tan", "ate", "nat", "bat"] {
    let mut key = [0u8; 26];
    for b in w.bytes() { key[(b - b'a') as usize] += 1; }
    groups.entry(key).or_default().push(w);
}
```

```text
== 6. patterns ==
  is_palindrome("A man, a plan, a canal: Panama") = true
  is_palindrome("race a car") = false
  longest substring without repeats in "abcabcbb" = 3
  longest substring without repeats in "bbbbb" = 1
  longest substring without repeats in "pwwkew" = 3
  longest substring without repeats in "" = 0
  group anagrams (arrays as keys, sorted for display): [["bat"], ["eat", "tea", "ate"], ["tan", "nat"]]
  slices are views: first word "the" borrows from the text, no copy
```

**What just happened:** the palindrome loop reads `amanaplanacanalpanama` ignoring spaces, commas and the colon, and finds it symmetrical; `race a car` fails at `e` against `c`. For `abcabcbb` the window grows to `abc` (3), then each repeat pushes `start` forward but never lengthens it. In the grouping step each word's counts array is the key, so `eat`, `tea` and `ate` land in the same bucket (`entry(key).or_default().push(w)` creates the vector the first time; [lesson 05](05_hashmap_and_hashset_internals.md) covers the entry API). A `HashMap` iterates in arbitrary order, so the example sorts the groups for display; **never rely on map order** (lesson 05).

**The last line is the memoryview idea.** `text.split(' ').next()` returned `"the"`, a `&str` that points *into* `text`. No copy was made, which is what Python needs `memoryview` for; in Rust every slice is a view, and the borrow checker guarantees the original outlives it.

## From Python

```python
def is_anagram(s, t):
    from collections import Counter
    return Counter(s) == Counter(t)

def first_unique(s):
    counts = {}
    for ch in s:
        counts[ch] = counts.get(ch, 0) + 1
    for i, ch in enumerate(s):
        if counts[ch] == 1:
            return i
    return -1

n = ord("e") - ord("a")      # 4
c = chr(ord("a") + 3)        # 'd'
rev = s[::-1]
```

```rust
fn is_anagram(s: &str, t: &str) -> bool {
    if s.len() != t.len() { return false; }
    let mut counts = [0i32; 26];
    for (a, b) in s.bytes().zip(t.bytes()) {
        counts[(a - b'a') as usize] += 1;
        counts[(b - b'a') as usize] -= 1;
    }
    counts.iter().all(|&c| c == 0)
}

let n = b'e' - b'a';                 // 4
let c = (b'a' + 3) as char;          // 'd'
let rev: String = s.chars().rev().collect();
```

| Python habit | Rust | The shift |
|---|---|---|
| `s[i]` on any string | `s.as_bytes()[i]` (ASCII) or `s.chars().nth(i)` (slow) | a string is bytes; the cost of "i-th character" is visible |
| `s[a:b]` copies | `&s[a..b]` borrows; panics off a char boundary | a view, with a boundary rule |
| `Counter(s)` / `dict` | `[usize; 26]`, `HashMap<char, usize>` | an array is the fastest counter |
| `sorted(s)` as an anagram key | `[u8; 26]` as the key | arrays are hashable |
| `"".join(list)` | `.join("")` / `.collect::<String>()` | build once, no quadratic concatenation |
| `str` is immutable | `String` is mutable and owned; `&str` is a borrowed view | which one you hold decides what you can do |
| `ord`/`chr` | `as u32`, `char::from(u8)`, `b'a'` literals | `chr(n)` for any n has no one-line equivalent: use `char::from_u32(n)` |

## Visualize it

How one string looks to the three views you can take of it, for `héllo` (the `é` is 2 bytes):

| Index | 0 | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|---|
| bytes (`as_bytes()`) | `h`=104 | 195 | 169 | `l`=108 | `l`=108 | `o`=111 |
| characters (`chars()`) | `h` | `é` | (part of `é`) | `l` | `l` | `o` |
| char boundary? | yes | yes | **no** | yes | yes | yes |

```mermaid
flowchart TD
    Q{"Can the text contain non-ASCII?"}
    Q -->|"no: LeetCode ASCII or lowercase letters"| B["as_bytes(), b'a' arithmetic,<br/>[usize; 26] counters"]
    Q -->|"yes or unknown"| C{"Need random access by character?"}
    C -->|"yes"| V["collect into Vec of char once"]
    C -->|"no"| I["chars() or char_indices()"]
```

**Reading the table and diagram:** byte index 2 is the *second half* of `é`, so slicing there fails and `b[2]` is a meaningless piece of a character. The flowchart is the whole decision: ASCII input means bytes (fast, simple); anything else means characters, with a `Vec<char>` when you need to index by character.

## Common mistakes

- **`s[i]` on a string.** Does not compile (E0277). Use `s.as_bytes()[i]`, or a `Vec<char>` for non-ASCII.
- **`'a'` where `b'a'` is needed.** `char` and `u8` do not mix (the error above). Use byte literals with `bytes()`.
- **Indexing with a `u8`.** `counts[b - b'a']` needs `as usize`.
- **Subtracting below zero.** `b - b'a'` underflows for a non-lowercase byte. Validate the alphabet, or use `checked_sub`.
- **Slicing off a character boundary.** `&s[0..2]` on `héllo` panics. Use `get(range)`, `is_char_boundary`, or `char_indices`.
- **`chars().nth(i)` in a loop.** Quadratic. Collect to `Vec<char>` first, or use bytes for ASCII.
- **`s.len()` as the character count.** It counts bytes. Use `chars().count()` (O(n)).
- **`String + String`.** E0308: the right side must be `&str`. Write `a + &b`, or `format!`.
- **Relying on `HashMap` order** when printing groups. Sort the output (or the keys) before comparing in tests.
- **Using `as char` on a number above 255.** Only `u8` can be cast; use `char::from_u32(n)` and handle the `None`.

## Interview corner

**Q1. How do you index a string in Rust, and why is `s[i]` not allowed?**

<details><summary>Answer</summary>

A `String` is UTF-8 encoded, so a character can occupy 1 to 4 bytes. `s[i]` would be ambiguous (byte or character?) and a character lookup would cost O(n), so the language refuses to compile it. Use `s.as_bytes()[i]` when the text is ASCII (O(1), returns a `u8`), `s.chars().nth(i)` for the i-th character (O(n)), or collect into `Vec<char>` for repeated random access.
</details>

**Q2. Check whether two strings are anagrams in O(n) time and O(1) space.**

<details><summary>Answer</summary>

Compare lengths; then walk both strings once with a `[i32; 26]` array, adding one for each letter of the first and subtracting one for each letter of the second; they are anagrams if all counts end at zero. The array has a constant size, so the extra space is O(1) (for a larger alphabet, O(alphabet)). For general Unicode use a `HashMap<char, i32>`.
</details>

**Q3. What does `String::from_utf8` return and why?**

<details><summary>Answer</summary>

`Result<String, FromUtf8Error>`. A `String` guarantees valid UTF-8, and arbitrary bytes may not be; the function validates them (O(n)) and returns the original vector inside the error when they are not. `String::from_utf8_lossy` instead replaces invalid sequences with the replacement character and never fails.
</details>

**Q4. Longest substring without repeating characters: approach and complexity?**

<details><summary>Answer</summary>

Sliding window: scan once, keep the window start and, for each byte, the index of its last occurrence. If the last occurrence is inside the window, move the start to just after it; update the best length as `i + 1 - start`. O(n) time, O(alphabet) space (128 for ASCII).
</details>

**Q5. How would you group anagrams, and what would you use as the key?**

<details><summary>Answer</summary>

A `HashMap` from a canonical signature to a list of words. The signature is either the sorted letters (O(k log k) per word of length k) or the 26-element count array (O(k) per word; arrays are `Hash + Eq` in Rust, so `[u8; 26]` works directly as a key). Total O(n·k) time. The output order of a `HashMap` is arbitrary, so sort if a stable order matters.
</details>

**Q6. Why is `chars().rev().collect::<String>()` correct for reversing text but may still surprise you?**

<details><summary>Answer</summary>

It reverses Unicode scalar values (`char`s), which is correct for any valid string in the sense of not breaking UTF-8 sequences. But a "visible character" can be several `char`s (an `e` followed by a combining accent), and reversing those splits the accent from its base letter. For ASCII it is exact; for full text rules you need grapheme clusters, which the standard library does not provide.
</details>

## Exercises

Open `09-rust/code/exercises/src/ds_strings_and_bytes.rs`, replace each `todo!()`, then run `cargo test -p exercises ds_strings_and_bytes` (from `09-rust/code`) until all six tests pass. Reference solutions: `09-rust/code/solutions/src/ds_strings_and_bytes.rs`. Inputs follow LeetCode's constraints: lowercase English letters unless the task says otherwise.

### Exercise 1 — Valid Anagram (easy)

`Solution::is_anagram(s: String, t: String) -> bool` ([LeetCode 242](https://leetcode.com/problems/valid-anagram/), Easy). Use one `[i32; 26]` array.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn is_anagram(s: String, t: String) -> bool {
        if s.len() != t.len() {
            return false;
        }
        let mut counts = [0i32; 26];
        for (a, b) in s.bytes().zip(t.bytes()) {
            counts[(a - b'a') as usize] += 1;
            counts[(b - b'a') as usize] -= 1;
        }
        counts.iter().all(|&c| c == 0)
    }
}
```
The length check keeps the zip honest; the single array is incremented for `s` and decremented for `t`, so an all-zero array means equal letter counts.
</details>

### Exercise 2 — Valid Palindrome (easy)

`Solution::is_palindrome(s: String) -> bool` ([LeetCode 125](https://leetcode.com/problems/valid-palindrome/), Easy): after ignoring every byte that is not a letter or a digit, and ignoring case, does the text read the same both ways? Two pointers on `as_bytes()`, no new string.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn is_palindrome(s: String) -> bool {
        let b = s.as_bytes();
        let (mut i, mut j) = (0, b.len());
        while i + 1 < j {
            if !b[i].is_ascii_alphanumeric() {
                i += 1;
            } else if !b[j - 1].is_ascii_alphanumeric() {
                j -= 1;
            } else if !b[i].eq_ignore_ascii_case(&b[j - 1]) {
                return false;
            } else {
                i += 1;
                j -= 1;
            }
        }
        true
    }
}
```
`j` is one past the right end (half-open), so `b[j - 1]` is the right pointer and nothing underflows, even for the empty string. `eq_ignore_ascii_case` compares two bytes ignoring ASCII case; the test `"0P"` checks that a digit is not confused with a letter.
</details>

### Exercise 3 — First Unique Character (easy)

`Solution::first_uniq_char(s: String) -> i32` ([LeetCode 387](https://leetcode.com/problems/first-unique-character-in-a-string/), Easy): the index of the first letter that occurs exactly once, or `-1`.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn first_uniq_char(s: String) -> i32 {
        let mut counts = [0u32; 26];
        for b in s.bytes() {
            counts[(b - b'a') as usize] += 1;
        }
        for (i, b) in s.bytes().enumerate() {
            if counts[(b - b'a') as usize] == 1 {
                return i as i32;
            }
        }
        -1
    }
}
```
Two passes: count every letter, then walk in order until a letter with count 1 appears. O(n) time, constant space.
</details>

### Exercise 4 — Longest Common Prefix (medium)

`Solution::longest_common_prefix(strs: Vec<String>) -> String` ([LeetCode 14](https://leetcode.com/problems/longest-common-prefix/), Easy): the longest string that starts every input; empty for an empty vector.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn longest_common_prefix(strs: Vec<String>) -> String {
        let Some(first) = strs.first() else {
            return String::new();
        };
        let mut len = first.len();
        for s in &strs[1..] {
            len = len.min(
                first
                    .bytes()
                    .zip(s.bytes())
                    .take_while(|(a, b)| a == b)
                    .count(),
            );
        }
        first[..len].to_string()
    }
}
```
`let Some(first) = … else { return … }` handles the empty vector. For each other string, the matching prefix length is the count of equal leading bytes; the answer is the minimum over all strings. The final slice `first[..len]` is safe here because the inputs are ASCII; with arbitrary Unicode you would have to compare `chars()` or check `is_char_boundary`.
</details>

### Exercise 5 — Longest substring without repeats (medium)

`Solution::length_of_longest_substring(s: String) -> i32` ([LeetCode 3](https://leetcode.com/problems/longest-substring-without-repeating-characters/), Medium): the length of the longest run of distinct bytes. Sliding window with a `[usize; 128]` last-seen table (the input is ASCII).

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn length_of_longest_substring(s: String) -> i32 {
        let mut last_seen = [usize::MAX; 128];
        let (mut start, mut best) = (0usize, 0usize);
        for (i, b) in s.bytes().enumerate() {
            let prev = last_seen[b as usize];
            if prev != usize::MAX && prev >= start {
                start = prev + 1;
            }
            last_seen[b as usize] = i;
            best = best.max(i + 1 - start);
        }
        best as i32
    }
}
```
`usize::MAX` marks "never seen". The condition `prev >= start` matters: in `abba` the second `a` was last seen at index 0, which is already left of the window start, so it must not move `start` backwards (the test case `abba` catches that bug).
</details>

### Exercise 6 — Group Anagrams (hard)

`Solution::group_anagrams(strs: Vec<String>) -> Vec<Vec<String>>` ([LeetCode 49](https://leetcode.com/problems/group-anagrams/), Medium): put words that are anagrams of each other into one group, in any order. Use the `[u8; 26]` count array as the `HashMap` key.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut groups: HashMap<[u8; 26], Vec<String>> = HashMap::new();
        for s in strs {
            let mut key = [0u8; 26];
            for b in s.bytes() {
                key[(b - b'a') as usize] += 1;
            }
            groups.entry(key).or_default().push(s);
        }
        groups.into_values().collect()
    }
}
```
Each word builds its own count array, which is the key; `entry(key).or_default().push(s)` creates the group on first use. The map is consumed with `into_values()`, so every word moves into the result without cloning. The test sorts the groups before comparing because a `HashMap` has no stable order.
</details>

## Recap

- For ASCII problems treat the string as bytes: `s.as_bytes()[i]`, `b'a'` literals and `(b - b'a') as usize` indices.
- `[usize; 26]` (or 128/256) beats `HashMap` as a letter counter; arrays of `Hash + Eq` items are valid map keys.
- Rust strings are UTF-8: `len()` is bytes, `chars().count()` is characters, and slicing off a character boundary panics (`get` returns `None`).
- `chars().nth(i)` is O(n); collect to `Vec<char>` or use bytes for random access.
- Build with `push`, `push_str`, `collect`, `join`, `format!`; `String + &str`, not `String + String`.
- Convert bytes with `String::from_utf8` (a `Result`) or `from_utf8_lossy`; numbers to chars only through `u8 as char` or `char::from_u32`.
- Patterns: two pointers (palindrome), sliding window with last-seen positions, signature keys (anagram groups).

## Go deeper

- [The Rust Book — Storing UTF-8 Encoded Text with Strings](https://doc.rust-lang.org/book/ch08-02-strings.html) — why indexing is refused, and bytes versus scalar values versus grapheme clusters.
- [std docs — str](https://doc.rust-lang.org/std/primitive.str.html) — `as_bytes`, `is_char_boundary`, `char_indices`, `is_ascii`, and every `&str` method.
- [std docs — u8 (ASCII methods)](https://doc.rust-lang.org/std/primitive.u8.html) — `is_ascii_alphanumeric`, `to_ascii_lowercase`, `eq_ignore_ascii_case` on bytes.
- [std docs — String::from_utf8](https://doc.rust-lang.org/std/string/struct.String.html#method.from_utf8) — validation, the error type and `from_utf8_lossy`.
- [Rust Reference — Byte and byte string literals](https://doc.rust-lang.org/reference/tokens.html#byte-literals) — the exact meaning of `b'a'` and `b"abc"`.
- [UTF-8 Everywhere](https://utf8everywhere.org/) — the manifesto for why UTF-8 is the right encoding and what that implies for string APIs.
- LeetCode, practise in this order: [Valid Anagram](https://leetcode.com/problems/valid-anagram/) (Easy) · [Valid Palindrome](https://leetcode.com/problems/valid-palindrome/) (Easy) · [First Unique Character in a String](https://leetcode.com/problems/first-unique-character-in-a-string/) (Easy) · [Longest Common Prefix](https://leetcode.com/problems/longest-common-prefix/) (Easy) · [Longest Substring Without Repeating Characters](https://leetcode.com/problems/longest-substring-without-repeating-characters/) (Medium) · [Group Anagrams](https://leetcode.com/problems/group-anagrams/) (Medium).

**Next:** [lesson 05 — HashMap and HashSet internals](05_hashmap_and_hashset_internals.md).
