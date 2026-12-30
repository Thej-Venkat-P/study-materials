# Strings, runes and bytes — why `len("Grüße")` is 7

**13 · Go › Basics · Lesson 05** · ~70 min · Level: Core · Prerequisites: [Arrays, slices and maps](04_arrays_slices_and_maps.md), [Python strings](../../01-python/01-basics/04_strings.ipynb), [Rust strings, a first look](../../09-rust/01-basics/03_compound_types_and_strings_intro.md) · updated: 2026-12-30

> **Run the example** (from `13-go/code`): `go run ./examples/b05...`
> **Check your exercises:** `go test ./exercises/b05...`, one exercise only: `go test ./exercises/b05... -run TestReverse` · solutions in `code/solutions/b05_strings_runes_and_bytes/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Say what a Go string is made of, and what `len(s)` and `s[i]` really give you.
- Loop over characters with `range`, and count them correctly.
- Choose between `string`, `[]byte` and `[]rune`, and know what each conversion costs.
- Build long strings with `strings.Builder`.
- Cut, search and clean text with the package `strings`, and turn text into numbers with `strconv`.
- Format output with the `fmt` verbs, without looking them up each time.

## Big picture

Computers store bytes, people read characters. Every language has to decide what a string is. Python hides the bytes and gives you characters. Rust shows you both and makes you say which one you mean. Go gives you **bytes**, assumes that they're UTF-8 text, and helps you with the characters in a few places.

Imagine a train. The passengers are characters, the seats are bytes. An English letter takes one seat, an `ü` takes two, a Chinese character three, an emoji four. Python counts passengers. Go counts seats, and it lets you cut the train between any two seats, even through a passenger.

| `"Grüße"` | Python | Rust | Go |
|---|---|---|---|
| length | 5 characters | 7 bytes | 7 bytes |
| index 2 | `'ü'` | doesn't compile | 195, the first byte of `ü` |
| the first 3 | `'Grü'` | the program panics | a broken string |

As long as your text is plain English, all three look the same. That's why these bugs show up only when the first customer called Müller signs up.

## 1. A string is a row of bytes

```go
s := "Grüße"
fmt.Println(len(s), utf8.RuneCountInString(s))
fmt.Println(s[0], s[2], s[3])
fmt.Printf("% x\n", s)
fmt.Println("header:", unsafe.Sizeof(s), "bytes")
```

```text
7 5
71 195 188
47 72 c3 bc c3 9f 65
header: 16 bytes
```

**What just happened:** `len` counted bytes, `utf8.RuneCountInString` counted characters. `s[0]` isn't `"G"`. It's the byte 71, the number of `G`. `ü` consists of the two bytes 195 and 188, in hexadecimal `c3 bc`.

| Index | 0 | 1 | 2 | 3 | 4 | 5 | 6 |
|---|---|---|---|---|---|---|---|
| Byte | 47 | 72 | c3 | bc | c3 | 9f | 65 |
| Character | G | r | ü | ü | ß | ß | e |

This encoding is **UTF-8**. The first 128 characters (English letters, digits, common signs) take one byte each, and all others two to four. Two of the inventors of Go, Ken Thompson and Rob Pike, also [designed UTF-8](https://www.cl.cam.ac.uk/~mgk25/ucs/utf-8-history.txt), in 1992.

The string itself is a small header, as with a slice: a pointer and a length, 16 bytes. There's no capacity, because nobody may append in place. Passing a string to a function copies only this header.

Strings can't be changed:

```console
cannot assign to s[0] (neither addressable nor a map index expression)
```

They're also never `nil`. The zero value is `""`. You compare them with `==` and `<`, byte by byte.

## 2. `range` gives characters

```go
for i, r := range "Grüße" {
	fmt.Printf("%d:%c ", i, r)
}
fmt.Println()
r := 'ü'
fmt.Printf("%T %d %c %U, %d bytes\n", r, r, r, r, utf8.RuneLen(r))
fmt.Println(unicode.IsLetter(r), unicode.IsDigit(r), string(unicode.ToUpper(r)))
```

```text
0:G 1:r 2:ü 4:ß 6:e 
int32 252 ü U+00FC, 2 bytes
true false Ü
```

**What just happened:** a `range` over a string reads the UTF-8 bytes and gives you whole characters. The index is the position of the **first byte**, so it jumps from 2 to 4. It isn't a running number.

Go calls a character a **rune**. A rune is an `int32` that holds the number of the character in Unicode, its *code point*. You write one with single quotes: `'ü'`. That's the same thing as Rust's `char`. Double quotes always make a string, even for one letter. Python programmers mix this up, and the compiler answers:

```console
invalid operation: s[0] == "t" (mismatched types byte and untyped string)
```

Write `s[0] == 't'`. A rune is a number, so you can calculate with it: `c - '0'` turns the digit `'7'` into 7, and `c - 'a'` gives the position in the alphabet.

## 3. Slicing cuts bytes

```go
s := "Grüße"
fmt.Printf("%q %q\n", s[:4], s[:3])
fmt.Println(utf8.ValidString(s[:4]), utf8.ValidString(s[:3]))
for i, r := range s[:3] {
	fmt.Printf("%d:%U ", i, r)
}
```

```text
"Grü" "Gr\xc3"
true false
0:U+0047 1:U+0072 2:U+FFFD 
```

**What just happened:** `s[:3]` ended in the middle of the `ü`. Go didn't complain. The result is a string with half a character at the end, and `%q` shows the orphan as `\xc3`. `range` replaces broken bytes with the character U+FFFD, which you know as `�`.

`s[a:b]` copies nothing. Both strings share the bytes, and since nobody can change them, that's safe. Rust does the same with `&s[a..b]`, but it checks the position:

```console
end byte index 3 is not a char boundary; it is inside 'ü' (bytes 2..4 of string)
```

So how do you cut safely? Cut at positions that come from `range`, from `strings.Index` or from similar functions. These always lie between two characters.

A string can hold any bytes, for example an image. UTF-8 is a convention that most functions rely on, and not a guarantee. Check text that comes from outside with `utf8.ValidString`.

## 4. `[]byte` and `[]rune`

To change text, convert it:

```go
s := "Grüße"
b := []byte(s) // a copy of the bytes
b[0] = 'g'
fmt.Println(string(b), s, len(b))
r := []rune(s) // one int32 per character
r[2] = 'u'
fmt.Println(string(r), string(r[:3]), len(r))
```

```text
grüße Grüße 7
Gruße Gru 5
```

```mermaid
flowchart LR
    S["string Grüße<br/>7 bytes, read-only"]
    S -- "[]byte(s)<br/>copies 7 bytes" --> B["7 values of 1 byte<br/>47 72 c3 bc c3 9f 65"]
    S -- "[]rune(s)<br/>decodes and copies" --> R["5 values of 4 bytes<br/>G r ü ß e"]
    B -- "string(b)<br/>copies again" --> T["a new string"]
    R -- "string(r)<br/>encodes again" --> T
```

**What just happened:** both conversions made a copy, and `s` stayed as it was. In a `[]rune`, an index is a character, so `r[2]` and `r[:3]` do what a Python programmer expects.

| Type | One element is | Memory for `Grüße` | Use it for |
|---|---|---|---|
| `string` | a byte, read-only | 7 bytes | storing, comparing, map keys |
| `[]byte` | a byte you can change | 7 bytes | files, network, plain English text, DSA |
| `[]rune` | a character | 20 bytes | access to the n-th character, reversing |

A conversion reads the entire text, so it costs O(n) time and usually new memory. Convert once in front of a loop, not inside it. If you only read, you often need no conversion at all: `range` works on the string directly.

## 5. Building a string

Because strings can't change, `s += x` creates a new string and copies everything so far. In a loop that's O(n²). `strings.Builder` collects the pieces in one growing buffer:

```go
var b strings.Builder // the zero value is ready to use
for i := range 5 {
	if i > 0 {
		b.WriteString(", ")
	}
	fmt.Fprintf(&b, "%d", i*i)
}
b.WriteByte('.')
b.WriteRune('✓')
fmt.Println(b.String(), b.Len())
fmt.Println(strings.Join([]string{"tea", "milk", "bread"}, ", "))
```

```text
0, 1, 4, 9, 16.✓ 18
tea, milk, bread
```

**What just happened:** the builder needed no set-up. `WriteString`, `WriteByte` and `WriteRune` add to it, and `Fprintf` prints into it (the `&` hands over the builder itself and not a copy, see [lesson 06](06_structs_methods_and_pointers.md)). `String()` returns the result without copying the bytes. If you already have all parts in a slice, `strings.Join` is shorter.

I added 10,000 single characters in three ways, on 30 December 2026 on the author's machine:

| Method | Time | Allocations | Memory allocated |
|---|---|---|---|
| `s += "x"` | 7.0 ms | 10,000 | 53 MB |
| `strings.Builder` | 0.018 ms | 16 | 47 KB |
| `strings.Builder` after `b.Grow(10_000)` | 0.009 ms | 1 | 10 KB |

For three or four pieces, `+` is fine and easier to read.

## 6. The package `strings`

What Python has as methods of `str`, Go has as functions in the package `strings`:

```go
line := "  name = Ada = admin  "
key, value, found := strings.Cut(line, "=")
fmt.Printf("%q %q %t\n", strings.TrimSpace(key), strings.TrimSpace(value), found)
fmt.Printf("%q\n", strings.Split("a,b,,c", ","))
fmt.Printf("%q\n", strings.Fields("  two   words "))
fmt.Println(strings.Contains("seafood", "foo"), strings.Index("seafood", "foo"), strings.Count("cheese", "e"))
fmt.Println(strings.HasPrefix("b05.md", "b0"), strings.TrimSuffix("b05.md", ".md"))
fmt.Println(strings.ReplaceAll("a-b-c", "-", "+"), strings.Repeat("=", 5), strings.ToUpper("grüße"))
fmt.Println(strings.EqualFold("Go", "GO"), "Zebra" < "apple")
```

```text
"name" "Ada = admin" true
["a" "b" "" "c"]
["two" "words"]
true 3 3
true b05
a+b+c ===== GRÜßE
true true
```

**What just happened:**

- `Cut` splits at the **first** separator, and `found` says whether there was one. It's the best tool for `key=value`. Its partner `CutLast` arrived in Go 1.27.
- `Split` keeps empty parts. `Fields` splits at any amount of white space and has no empty parts. Together they cover Python's `split(",")` and `split()`.
- `Index` returns a position in **bytes**, or -1.
- `ToUpper` works character by character, so `ß` stays `ß`. Python gives `GRÜSSE`.
- `EqualFold` compares without regard to upper and lower case. `<` compares bytes, and all capital letters come before all small ones.

The package `bytes` has nearly the same functions for `[]byte`.

## 7. Text to numbers and back

```go
n, err := strconv.Atoi("42")
fmt.Println(n+1, err)
_, err = strconv.Atoi("12a")
fmt.Println(err)
_, err = strconv.Atoi("99999999999999999999")
fmt.Println(err)
f, _ := strconv.ParseFloat("2.5", 64)
x, _ := strconv.ParseInt("ff", 16, 64)
ok, _ := strconv.ParseBool("true")
fmt.Println(f*2, x, ok)
fmt.Println(strconv.Itoa(65)+"!", string(rune(65))+"!", strconv.Quote("tab\t"))
```

```text
43 <nil>
strconv.Atoi: parsing "12a": invalid syntax
strconv.Atoi: parsing "99999999999999999999": value out of range
5 255 true
65! A! "tab\t"
```

**What just happened:** `Atoi` ("ASCII to integer") and `Itoa` are the everyday pair for `int`. Parsing can fail, so it returns an error, and the message says what was wrong. `ParseInt` takes the base and the number of bits. The example drops some errors with `_` because the input is fixed. With real input, check them.

`Atoi(" 42")` is an error as well. Unlike Python's `int(" 42 ")`, Go doesn't accept spaces, so use `strings.TrimSpace` first.

Joining text and a number with `+` doesn't compile: `invalid operation: s + n (mismatched types string and int)`. Use `strconv.Itoa(n)` or `fmt.Sprintf`. And never `string(n)`: that gives the character with this number, as `string(rune(65))` shows.

## 8. The `fmt` verbs

```go
u := user{"Ada", 36}
fmt.Printf("%v | %+v | %#v\n", u, u, u)
fmt.Printf("[%5d] [%-5d] [%05d]\n", 42, 42, 42)
fmt.Printf("[%8.2f] [%-8s] [%8s] [%q]\n", 3.14159, "tea", "tea", "tea")
fmt.Printf("%x %b %c %U %t %T %%\n", 255, 5, 'ß', 'ß', true, u)
```

```text
{Ada 36} | {Name:Ada Age:36} | main.user{Name:"Ada", Age:36}
[   42] [42   ] [00042]
[    3.14] [tea     ] [     tea] ["tea"]
ff 101 ß U+00DF true main.user %
```

| Verb | Prints | Remember |
|---|---|---|
| `%v` | any value, readable | the default choice |
| `%+v` | a struct with field names | for logs |
| `%#v` | the value as Go code | for debugging, like `repr` |
| `%T` | the type | when you aren't sure what you have |
| `%d` | a whole number | `%5d` width 5, `%-5d` to the left, `%05d` with zeros |
| `%f` | a decimal number | `%.2f` two places, `%8.2f` width 8 |
| `%s` | text | `%-10s` for columns |
| `%q` | text in quotes, with escapes | shows spaces and broken bytes, ideal in tests |
| `%x`, `%b` | hexadecimal, binary | `% x` puts spaces between bytes |
| `%c`, `%U` | a rune as character, as code point | `%d` shows its number |
| `%t` | `true` or `false` | |
| `%%` | a percent sign | |

A wrong verb isn't an error when the program runs. It shows up in the output, for example `%!d(string=x)`. `go vet` finds it earlier. The verb `%w` wraps errors and belongs to [lesson 08](08_errors_defer_and_panic.md).

## 9. Two kinds of quotes for text

```go
path := `C:\new\table` // raw: a backslash is a backslash
fmt.Println(path, len("\n"), len(`\n`))
query := `SELECT name
FROM users`
fmt.Println(query)
```

```text
C:\new\table 1 2
SELECT name
FROM users
```

**What just happened:** text in backquotes is **raw**. Backslashes have no special meaning, and the text may run over several lines. It's Python's `r"…"` and `"""…"""` in one, and Rust's `r"…"`. Use it for patterns, paths, SQL and JSON. The only thing it can't contain is a backquote. In double quotes, `\n`, `\t`, `\"` and `\u00fc` work as you'd expect. Go has no `f"…"`.

## 10. One character, several runes

```go
one, two := "é", "e\u0301" // the second one is e plus an accent
fmt.Println(one, two, one == two)
fmt.Println(utf8.RuneCountInString(one), utf8.RuneCountInString(two))
```

```text
é é false
1 2
```

**What just happened:** both look the same on the screen. Unicode has two ways to write `é`: as one code point, or as an `e` followed by an accent. For Go, Rust and Python these are different strings. Many emoji are also several code points. The family 👩‍👩‍👧 counts as 5 runes and 18 bytes.

So a rune is nearly always what people call a character, but not quite always. The standard library stops here. For comparing such texts, there's the package [`golang.org/x/text/unicode/norm`](https://pkg.go.dev/golang.org/x/text/unicode/norm), which brings them into the same form.

## From Python and Rust

| Task | Python | Rust | Go |
|---|---|---|---|
| type | `str` | `String` (owned), `&str` (borrowed) | `string` |
| length in bytes | `len(s.encode())` | `s.len()` | `len(s)` |
| length in characters | `len(s)` | `s.chars().count()` | `utf8.RuneCountInString(s)` |
| loop over characters | `for c in s:` | `for c in s.chars()` | `for _, r := range s` |
| one character | a `str` of length 1 | `char` | `rune`, a number |
| n-th character | `s[n]` | `s.chars().nth(n)` | `[]rune(s)[n]` |
| join | `", ".join(parts)` | `parts.join(", ")` | `strings.Join(parts, ", ")` |
| split at spaces | `s.split()` | `s.split_whitespace()` | `strings.Fields(s)` |
| split at the first `=` | `s.partition("=")` | `s.split_once('=')` | `strings.Cut(s, "=")` |
| build in a loop | list, then `join` | `String` with `push_str` | `strings.Builder` |
| text to number | `int(s)`, an exception | `s.parse::<i64>()`, a `Result` | `strconv.Atoi(s)`, value and error |
| insert values | `f"{n:5d}"` | `format!("{n:5}")` | `fmt.Sprintf("%5d", n)` |
| raw text | `r"\d+"` | `r"\d+"` | `` `\d+` `` |

**The shift from Python.** `len`, `s[i]` and `s[a:b]` count bytes and not characters. For plain English text nothing changes. For everything else, loop with `range` or convert to `[]rune`. The string functions live in a package and not on the string: `strings.ToUpper(s)`, not `s.upper()`.

**The shift from Rust.** One type does the work of `String` and `&str`. A Go `string` is a pointer and a length, like `&str`, and the garbage collector takes care of the owner. You never write `.to_string()` or `.as_str()` or a lifetime. What you give up is the guarantee: Rust strings are always valid UTF-8, and Rust stops you at a wrong cut. Go strings are valid only if everybody was careful.

## Visualize it

What do you want to do with the text? This decides which form you need:

```mermaid
flowchart TD
    A["I have a string"] --> B{"What do I<br/>want to do?"}
    B -- "compare, search, split" --> C["stay with string<br/>package strings"]
    B -- "read each character" --> D["for _, r := range s"]
    B -- "reach the n-th<br/>character, reverse" --> E["r := []rune(s)"]
    B -- "change bytes,<br/>read a file" --> F["b := []byte(s)"]
    B -- "add many pieces" --> G["strings.Builder"]
    B -- "get a number" --> H["strconv, check err"]
```

**Reading the diagram:** only two of the six paths need a conversion with a copy. If your code converts back and forth all the time, one of the other four probably fits better.

## Common mistakes

- **Using `len(s)` for "how many characters".** A limit of 20 then cuts off names with accents too early. → `utf8.RuneCountInString(s)`.
- **Cutting with `s[:n]` where `n` is a number of characters.** You may get half a character. → Convert to `[]rune`, or find the position with `range` (exercise 4).
- **Looping with `for i := 0; i < len(s); i++` over text that isn't plain English.** `s[i]` is a byte. → `for _, r := range s`.
- **Treating the index of `range` as a running number.** It jumps. → Count yourself if you need a number.
- **Writing `string(n)` to convert a number.** You get a character. → `strconv.Itoa(n)`.
- **Adding to a string with `+=` in a long loop.** It copies everything each time. → `strings.Builder` or `strings.Join`.
- **Comparing with double quotes:** `s[0] == "t"` doesn't compile. → Single quotes for bytes and runes.
- **Using `strings.TrimLeft(s, "abc")` to remove a prefix.** It removes any of these letters, as often as they occur. → `strings.TrimPrefix`.
- **Expecting `strings.Split("", ",")` to be empty.** It has one element, the empty string. → Check for `""` first.

## Interview corner

**Q1. What is a string in Go?**

<details><summary>Answer</summary>

A read-only sequence of bytes, represented by a pointer and a length (16 bytes on a 64-bit machine). By convention it contains UTF-8, and string literals in the source always do, unless they contain escapes such as `\xff`. `len` returns bytes. Copying or slicing a string copies only the header, which is safe because nobody can change the bytes.
</details>

**Q2. What is the difference between a byte and a rune?**

<details><summary>Answer</summary>

`byte` is another name for `uint8` and holds one byte. `rune` is another name for `int32` and holds a Unicode code point, which needs one to four bytes in UTF-8. Indexing a string gives bytes, `range` gives runes.
</details>

**Q3. How do you reverse a string in Go?**

<details><summary>Answer</summary>

Convert it to `[]rune`, reverse the slice, convert it back. Reversing bytes breaks every character of more than one byte. If interviewers dig deeper: runes still separate combined characters such as `e` plus accent, so a complete solution has to work with whole groups (grapheme clusters), which the standard library doesn't offer.
</details>

**Q4. Why is `s += x` in a loop slow, and what do you use instead?**

<details><summary>Answer</summary>

Strings are immutable, so each `+=` allocates a new string and copies all previous bytes. That makes n steps cost O(n²). `strings.Builder` appends to a buffer that grows by a factor, so the total is O(n). `Grow` reserves the memory in advance if you know the size.
</details>

**Q5. What does `for i, c := range "añb"` print for `i`?**

<details><summary>Answer</summary>

0, 1, 3. `i` is the position of the first byte of each character, and `ñ` takes two bytes. `c` has the type `rune`.
</details>

**Q6. What does it cost to convert between `string` and `[]byte`?**

<details><summary>Answer</summary>

Normally a new allocation and a copy, O(n), because a string must stay unchanged while a slice can be modified. The compiler avoids the copy in some cases where nobody can notice, for example when you look up `m[string(b)]` in a map. In code that handles much data, stay with `[]byte` and use the package `bytes`.
</details>

**Q7. A user name is stored with "at most 10 characters", and the check is `len(name) <= 10`. What's wrong?**

<details><summary>Answer</summary>

The check counts bytes. Ten Chinese characters are 30 bytes and would be refused. `utf8.RuneCountInString(name) <= 10` counts code points. If the limit comes from a database column, find out whether it means bytes or characters there.
</details>

## Exercises

Open `code/exercises/b05_strings_runes_and_bytes/exercises.go`. All tests fail at the start.

### Exercise 1 — repair the mirror (easy)

`Reverse("abc")` works, `Reverse("Grüße")` returns rubbish. Read the message of the test: what does `\xc3` tell you?

<details><summary>Solution</summary>

```go
func Reverse(s string) string {
	r := []rune(s) // whole characters, not bytes
	slices.Reverse(r)
	return string(r)
}
```
The old code swapped bytes, and so it also turned the two bytes of `ü` around. Changing only `[]byte` to `[]rune` is enough. `slices.Reverse` replaces the loop.
</details>

### Exercise 2 — initials (easy)

`Initials("Ada Lovelace")` is `"AL"`. There may be several spaces between the words, and a name may start with `Ö`.

<details><summary>Solution</summary>

```go
func Initials(name string) string {
	var b strings.Builder
	for _, word := range strings.Fields(name) {
		first, _ := utf8.DecodeRuneInString(word)
		b.WriteRune(first)
	}
	return b.String()
}
```
`word[0]` would be a byte, and `Ö` would break. `DecodeRuneInString` reads the first character and also returns its size in bytes. `[]rune(word)[0]` works as well, but converts the entire word for one letter.
</details>

### Exercise 3 — add up a list (medium)

`SumList("3, 4,5")` returns 12. If a part isn't a whole number, return 0 and the error that you got.

<details><summary>Solution</summary>

```go
func SumList(text string) (int, error) {
	sum := 0
	for _, part := range strings.Split(text, ",") {
		n, err := strconv.Atoi(strings.TrimSpace(part))
		if err != nil {
			return 0, err
		}
		sum += n
	}
	return sum, nil
}
```
`Split` keeps the empty part in `"3,,5"`, and `Atoi("")` is an error, as the test wants. `return 0, err` hands the error on to the caller. This is the most common pattern in Go, and [lesson 08](08_errors_defer_and_panic.md) improves it by adding a message.
</details>

### Exercise 4 — shorten without damage (medium)

`Shorten("Grüße aus Köln", 5)` returns `"Grüße…"`. If the text is short enough, it stays as it is. Try it without converting to `[]rune`.

<details><summary>Solution</summary>

```go
func Shorten(s string, n int) string {
	count := 0
	for i := range s { // i is the byte position where a character starts
		if count == n {
			return s[:i] + "…"
		}
		count++
	}
	return s
}
```
When `n` characters have passed, `i` is the start of the next one, and that's a safe place to cut. The loop stops there, so even a very long text costs only `n` steps. If the loop ends by itself, there were at most `n` characters.
</details>

### Exercise 5 — count the repeats (medium)

`Encode("aaab")` is `"a3b1"`. A run can be longer than nine characters. Build the result with a `strings.Builder`.

<details><summary>Solution</summary>

```go
func Encode(s string) string {
	var b strings.Builder
	var last rune
	count := 0
	flush := func() {
		if count > 0 {
			b.WriteRune(last)
			b.WriteString(strconv.Itoa(count))
		}
	}
	for _, r := range s {
		if count > 0 && r == last {
			count++
			continue
		}
		flush()
		last, count = r, 1
	}
	flush()
	return b.String()
}
```
The small function `flush` writes the run that has just ended. The call after the loop is easy to forget, and without it the last run is missing. `count > 0` protects the start, when there's no `last` yet.
</details>

### Exercise 6 — a palindrome without extra memory (hard)

`IsPalindrome("A man, a plan, a canal: Panama!")` is true. Only letters and digits count, upper and lower case are equal. The last test requires that you allocate nothing, so `[]rune(s)` isn't allowed. Look at `utf8.DecodeRuneInString` and `utf8.DecodeLastRuneInString`.

<details><summary>Solution</summary>

```go
func IsPalindrome(s string) bool {
	for len(s) > 0 {
		first, size := utf8.DecodeRuneInString(s)
		if !unicode.IsLetter(first) && !unicode.IsDigit(first) {
			s = s[size:]
			continue
		}
		last, size := utf8.DecodeLastRuneInString(s)
		if !unicode.IsLetter(last) && !unicode.IsDigit(last) {
			s = s[:len(s)-size]
			continue
		}
		if unicode.ToLower(first) != unicode.ToLower(last) {
			return false
		}
		s = s[:len(s)-size]
		if len(s) > 0 { // otherwise first and last were the same character
			_, size = utf8.DecodeRuneInString(s)
			s = s[size:]
		}
	}
	return true
}
```
The string gets shorter from both ends. `s = s[size:]` moves only the header, so nothing is copied. This is the two-pointer technique with slices of a string. In the second `:=`, `last` is new and `size` is reused, as you saw in [lesson 02](02_variables_types_and_zero_values.md).
</details>

## Recap

- A string is a read-only row of bytes, usually UTF-8. `len(s)` and `s[i]` work with bytes.
- `range` gives runes, and the index is a byte position that can jump.
- A `rune` is a number, written with single quotes. Text has double quotes, or backquotes for raw text.
- Slicing copies nothing and may cut a character in half.
- `[]byte` and `[]rune` are copies. Convert once and not in a loop.
- Use `strings.Builder` or `strings.Join` in place of `+=` in loops.
- `strconv.Atoi` and its relatives return an error. Check it.
- `%v` for any value, `%+v` for structs, `%q` for text in tests, `%T` for the type.

## Go deeper

- [Strings, bytes, runes and characters in Go](https://go.dev/blog/strings) — the official explanation, with more broken strings.
- [Text normalization in Go](https://go.dev/blog/normalization) — what to do about the two forms of `é`.
- [Package strings](https://pkg.go.dev/strings) — skim the list of functions once.
- [Package strconv](https://pkg.go.dev/strconv) — all the conversions, with their errors.
- [Package fmt](https://pkg.go.dev/fmt) — the complete table of verbs.
- [Go by Example: string formatting](https://gobyexample.com/string-formatting) — every verb in one program.
- LeetCode, in this order: [Length of Last Word](https://leetcode.com/problems/length-of-last-word/) (Easy) · [Valid Palindrome](https://leetcode.com/problems/valid-palindrome/) (Easy) · [String Compression](https://leetcode.com/problems/string-compression/) (Medium).

**Next:** [lesson 06 — Structs, methods and pointers](06_structs_methods_and_pointers.md).
