# Strings and bytes for DSA — letters as numbers, 26 counters and windows

**13 · Go › Data structures · Lesson 04** · ~75 min · Level: Core · Prerequisites: [Slices and sorting for DSA](02_slices_and_sorting_for_dsa.md), [Strings, runes and bytes](../01-basics/05_strings_runes_and_bytes.md), [Hashing](../../08-dsa/03_hashing.ipynb) · updated: 2026-12-31

> **Run the example** (from `13-go/code`): `go run ./examples/d04...`
> **Check your exercises:** `go test ./exercises/d04...`, one exercise only: `go test ./exercises/d04... -run TestMinWindow` · solutions in `code/solutions/d04_strings_and_bytes_for_dsa/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Calculate with letters and digits, and avoid the wrap-around of `byte`.
- Count letters in a `[26]int`, compare two counts with `==`, and use the array as a map key.
- Build a result with `[]byte`, `strings.Builder` or in place, and choose between them.
- Cut substrings for free, and know when a copy is hiding.
- Decide from the problem's limits whether bytes are enough or runes are needed.
- Write letter windows and palindromes that grow from the centre.

## Big picture

Many string problems on LeetCode end with a line like "`s` consists of lowercase English letters". This one sentence makes life easy in Go. One letter is one byte, `s[i]` is exactly that letter, and `len(s)` is the number of letters. All the trouble with UTF-8 from [basics lesson 05](../01-basics/05_strings_runes_and_bytes.md) disappears.

What remains is a slice of small numbers that you can't change. Think of an old printer's type case: 26 small boxes, one per letter. To compare two words, you don't look at their order. You sort the letters into the boxes and compare the boxes. In Go the case is a `[26]int`. It's an array, so it can be compared and copied, and it can even be a map key.

| Text in the problem | Work with | Count with |
|---|---|---|
| only `a` to `z` | bytes, `s[i]` | `[26]int`, index `s[i]-'a'` |
| letters, digits, signs, spaces (ASCII) | bytes, `s[i]` | `[128]int` or `[256]int`, index `s[i]` |
| any text, Unicode | `[]rune(s)` or `range s` | `map[rune]int` |

## 1. A letter is a small number

```go
s := "go7"
fmt.Println(s[0], s[0]-'a', s[2]-'0')
fmt.Printf("%T %c %q\n", s[0], s[0], string(s[0]))
c := byte('A')
fmt.Println(c-'a', c|0x20 == 'a') // below zero wraps around
```

```text
103 6 7
uint8 g "g"
224 true
```

**What just happened:** `s[0]` is the number 103. `s[0]-'a'` is the position in the alphabet, starting with 0. `s[2]-'0'` turns the digit `'7'` into the number 7. `string(s[0])` makes a string of one letter again.

The third line shows the trap. The result of `byte - byte` is a `byte`, and a byte can't be negative: `'A'-'a'` is -32 and wraps around to 224. As an index for 26 counters, such a value stops the program:

```console
panic: runtime error: index out of range [230] with length 26
```

(This is what an uppercase `G` does.) If capital letters may occur, make them small first with `strings.ToLower`, or use `[128]int`. `c|0x20` turns an ASCII capital into its small letter. That's a trick for letters only.

A byte isn't an `int` either. For sums, convert it:

```console
cannot use t[0] - '0' (value of type byte) as int value in variable declaration
```

`n = n*10 + int(s[i]-'0')` is the line that reads a number digit by digit.

## 2. Counting with an array

```go
func isAnagram(s string, t string) bool {
	return countLetters(s) == countLetters(t)
}

func countLetters(s string) [26]int {
	var counts [26]int
	for i := range len(s) {
		counts[s[i]-'a']++
	}
	return counts
}
```

```text
3 2 0
true false
```

**What just happened:** the first line shows how often `a`, `n` and `z` occur in "banana". Two words are anagrams if their counts are equal ([LeetCode 242](https://leetcode.com/problems/valid-anagram/), Easy). `==` compares all 26 numbers. That's possible because `[26]int` is an array. With a slice, the same line wouldn't compile. The array is a value, so the function returns a copy, and nobody shares anything.

`for i := range len(s)` runs over the bytes. `for i, c := range s` gives runes, and `c-'a'` is then a `rune`. For plain ASCII both work.

I counted 35,000 letters on 30 December 2026, on the author's machine (`-bench Count`): 0.017 ms with the array, 0.22 ms with a `map[rune]int`. The array is about 13 times faster, since there's nothing to hash. So use a map only when the alphabet is large or unknown.

## 3. An array as a map key

To group anagrams you need a key that is equal for all words with the same letters. Go gives you two good ones:

```go
groups := map[[26]int]int{}
for _, w := range []string{"eat", "tea", "tan", "ate", "nat", "bat"} {
	groups[countLetters(w)]++
}
fmt.Println(len(groups), groups[countLetters("aet")])

b := []byte("listen")
slices.Sort(b)
fmt.Println(string(b)) // the other common key
```

```text
3 3
eilnst
```

**What just happened:** the map key is the array itself, all 26 numbers of it. There are three groups, and the group of "eat" has three words. The second way sorts the letters. A string can't be sorted, so you go through `[]byte` and back.

| Key | Cost for a word of length k | Remember |
|---|---|---|
| `[26]int` | O(k + 26) | only for a fixed small alphabet |
| sorted string | O(k log k) | works for any text, two copies per word |

For eight short words I measured 258 ns against 313 ns (`-bench Key`). For short words that's no reason to prefer one. Take the one you can write without thinking. In Python you'd have to write `tuple(counts)`. In Go, the array is a key as it is.

## 4. Building a result

Strings can't be changed. So you collect the result in something else:

```go
func shift(s string, k int) string {
	b := []byte(s) // a copy that we may change
	for i, c := range b {
		b[i] = 'a' + (c-'a'+byte(k%26))%26
	}
	return string(b)
}
// ...
var digits []byte
for n := 2026; n > 0; n /= 10 {
	digits = append(digits, byte('0'+n%10))
}
slices.Reverse(digits) // appended from the back, so turn it round once
fmt.Println(string(digits))
```

```text
abc mno
2026
to be
```

**What just happened:** `shift` moves every letter `k` places on, and after `z` comes `a`. The calculation happens in `byte`, so every step must stay below 256. That's why `k` is reduced to `k%26` **before** the conversion. `byte(k)` alone would cut off the higher bits of 1,000,000,000 and give a wrong letter.

The second part collects digits from the last to the first and turns them round once. That's O(n). Adding each digit at the front would be O(n²).

| You have | Use |
|---|---|
| the same length, single letters change | `b := []byte(s)`, change `b[i]`, `string(b)` |
| letters one after the other | `out = append(out, c)` with `var out []byte` |
| pieces of different length, numbers | `strings.Builder` |
| all pieces in a slice | `strings.Join(parts, "")` |
| result is built from the back | `append`, then `slices.Reverse` |

A `[]byte` is also a stack: you can take back the last letter with `out = out[:len(out)-1]`. `strings.Builder` can't do that.

## 5. Substrings cost nothing

`s[i:j]` is a new header for the same bytes, O(1). Because nobody can change a string, sharing is harmless here. You can even use substrings as map keys without copying:

```go
s := "ACGTACGTAC"
const k = 4
seen := map[string]int{}
for i := 0; i+k <= len(s); i++ {
	seen[s[i:i+k]]++ // no copy: the key points into s
}
fmt.Println(len(seen), seen["ACGT"], seen["GTAC"])
```

```text
4 2 2
```

```mermaid
flowchart LR
    K1["key 1<br/>pointer, length 4"] --> A0
    K2["key 2<br/>pointer, length 4"] --> A1
    K3["key 3<br/>pointer, length 4"] --> A2
    subgraph S["bytes of s"]
        A0["index 0: A"]
        A1["index 1: C"]
        A2["index 2: G"]
        A3["index 3: T"]
        A4["index 4: A …"]
    end
```

**What just happened:** the text has seven parts of length 4 and four different ones. No letter was copied. But **hashing** a key reads all its `k` letters, so the loop is O(n · k), not O(n). For long windows you need a smarter way: update a count, as in section 7, or a [rolling hash](../../08-dsa/24_string_algorithms.ipynb).

The benchmark `-bench Substring` takes all parts of length 100 from 8,000 letters: 3 µs with `s[i:j]`, 259 µs and 7,901 allocations with a copy each.

Where copies hide:

- `[]byte(s)`, `[]rune(s)` and `string(b)` are O(n). Don't write them inside a loop.
- `s1 + s2` is O(length of both), `s1 == s2` up to O(length).
- A short part keeps the entire text alive. That's irrelevant on LeetCode. In a service that keeps ten letters of a 10 MB document, use `strings.Clone`.

## 6. When you need runes

```go
s := "été"
b := []byte(s)
slices.Reverse(b)
fmt.Println(string(b) == s, isPalindrome([]rune(s)))
```

```text
false true
2 1
```

**What just happened:** "été" is a palindrome. Reversed byte by byte, it's broken text, because each `é` has two bytes. On a `[]rune`, the comparison works. The second line comes from a `map[rune]int`: two `é`, one `t`.

Look at the limits of the problem. "English letters", "digits" or "printable ASCII characters" mean bytes. If nothing is said, ask the interviewer. "Can I assume ASCII?" is a good question, and the answer usually is yes.

## 7. A window of letters

[Find All Anagrams in a String](https://leetcode.com/problems/find-all-anagrams-in-a-string/) (Medium): at which places in `s` does a permutation of `p` begin? Slide a window as long as `p` and keep its 26 counts up to date:

```go
want := countLetters(p)
window := countLetters(s[:len(p)])
var out []int
if window == want {
	out = append(out, 0)
}
for i := len(p); i < len(s); i++ {
	window[s[i]-'a']++        // comes in
	window[s[i-len(p)]-'a']-- // goes out
	if window == want {
		out = append(out, i-len(p)+1)
	}
}
return out
```

```text
[0 6]
```

**What just happened:** in "cbaebabacd", permutations of "abc" begin at 0 ("cba") and at 6 ("bac"). Each step changes two counters and compares 26 numbers. That's O(26 · n), and 26 is a constant. In Python you'd track the number of matching letters to avoid the comparison. In Go the comparison of two arrays is so cheap that the short version is good enough.

For windows of variable length (longest, shortest), use the loops of [lesson 02](02_slices_and_sorting_for_dsa.md#8-sliding-windows) with an array of counts in place of the sum. Exercises 4 and 6 do that.

## 8. Palindromes grow from the centre

A palindrome stays one if you add the same letter on both sides. So start at each possible centre and grow while the letters match:

```go
grow := func(left, right int) int {
	n := 0
	for left >= 0 && right < len(s) && s[left] == s[right] {
		n++
		left--
		right++
	}
	return n
}
total := 0
for i := range len(s) {
	total += grow(i, i)   // odd length, the centre is a letter
	total += grow(i, i+1) // even length, the centre is a gap
}
return total
```

```text
3 6
```

**What just happened:** this counts all palindromes in a string ([LeetCode 647](https://leetcode.com/problems/palindromic-substrings/), Medium). "abc" has three, its single letters. "aaa" has six: three single letters, two pairs, and the whole word. There are 2n centres and each may grow over n letters: O(n²) time, no extra memory. The order of the conditions matters. `left >= 0` stands first, so `s[left]` is never read outside.

`grow` is a function inside a function. It uses `s` from outside, so you pass only two numbers. That's a common way to keep helpers short in Go.

## From Python and Rust

| Task | Python | Rust | Go |
|---|---|---|---|
| i-th letter (ASCII) | `s[i]`, a string | `s.as_bytes()[i]`, a `u8` | `s[i]`, a `byte` |
| place in the alphabet | `ord(c) - ord("a")` | `(b - b'a') as usize` | `c - 'a'` |
| place to letter | `chr(ord("a") + n)` | `(b'a' + n) as char` | `byte('a' + n)` |
| digit to number | `int(c)` | `(b - b'0') as i32` | `int(c - '0')` |
| count letters | `Counter(s)` | `[0; 26]` | `[26]int` |
| same letters? | `Counter(a) == Counter(b)` | `counts_a == counts_b` | `countA == countB` |
| key for a group | `tuple(counts)`, `"".join(sorted(s))` | `[u8; 26]` | `[26]int`, or sorted bytes |
| sort the letters | `sorted(s)` | `b.sort_unstable()` | `slices.Sort(b)` |
| reverse | `s[::-1]` | `s.chars().rev().collect()` | `slices.Reverse(b)` |
| substring | `s[i:j]`, a copy | `&s[i..j]`, a view | `s[i:j]`, a view |
| repeat | `"ab" * 3` | `"ab".repeat(3)` | `strings.Repeat("ab", 3)` |
| letter or digit? | `c.isalnum()` | `b.is_ascii_alphanumeric()` | `unicode.IsLetter(r)`, `unicode.IsDigit(r)`, or compare: `'a' <= c && c <= 'z'` |

**The shift from Python.** A single character isn't a string any more. It's a number. `s[i] == "a"` doesn't compile, `s[i] == 'a'` does. You get arithmetic for free and lose `ord` and `chr`. Substrings are free as well, while Python copies them. And there's no `s[::-1]`: work on a `[]byte`.

**The shift from Rust.** It's the same byte thinking without the ceremony: no `as_bytes()`, no `as usize`, since any integer type can be an index. In exchange, `c - 'a'` below zero wraps around in every build. Rust panics there in debug mode. In Go you get a panic only if the value is then used as an index.

## Visualize it

From the wording to the tool:

```mermaid
flowchart TD
    A{"Which characters<br/>may occur?"} -- "a to z" --> B["[26]int, s[i]-'a'"]
    A -- "ASCII" --> C["[128]int, s[i]"]
    A -- "any text" --> D["map[rune]int, []rune(s)"]
    B --> E{"What is asked?"}
    C --> E
    D --> E
    E -- "same letters" --> F["compare counts,<br/>or use them as key"]
    E -- "a part with a rule" --> G["sliding window<br/>with counts"]
    E -- "the same from both sides" --> H["two pointers,<br/>or grow from the centre"]
    E -- "a new text" --> I["[]byte and append"]
```

**Reading the diagram:** the first question decides the data structure, the second one the algorithm. The two decisions are independent. If an interviewer then changes "lowercase letters" to "any Unicode text", you only replace the box on top.

## Common mistakes

- **Subtracting `'a'` from a capital letter, digit or space.** The byte wraps around, and the index is out of range. → Check the limits of the problem, or use `[128]int`.
- **Comparing with double quotes.** `s[0] == "a"` gives `mismatched types byte and untyped string`. → Single quotes.
- **Calculating in `byte` with large numbers.** Everything above 255 is cut off. → `k%26` first, or calculate in `int`.
- **Converting inside a loop,** such as `[]rune(s)[i]`. Each round copies the entire text. → Convert once in front of the loop.
- **Building with `out += string(c)`.** It's O(n²). → `[]byte` and `append`.
- **Writing `string(n)` for a number.** You get one strange character. → `strconv.Itoa(n)`, or `byte('0'+n)` for one digit.
- **Forgetting the even palindromes.** "abba" has no letter in its centre. → Also call `grow(i, i+1)`.
- **Taking `s[:len(p)]` when `p` is longer than `s`.** It panics. → Check the lengths first.
- **Expecting groups from a map in a fixed order.** → LeetCode accepts any order there. Sort in your own tests.

## Interview corner

**Q1. How do you check whether two words are anagrams, and what are the costs?**

<details><summary>Answer</summary>

Count the letters of both words in arrays of 26 integers and compare the arrays with `==`. O(n) time and constant memory. Sorting both words also works, in O(n log n). For Unicode text, use a `map[rune]int`, add for one word, subtract for the other and check that everything is zero.
</details>

**Q2. Why can `[26]int` be a map key, but `[]int` can't?**

<details><summary>Answer</summary>

Map keys need `==`. Arrays are compared value by value, and their length is part of the type. A slice is a view of memory that may change, and Go defines no `==` for slices except with `nil`. If a key could change after it was inserted, the map would look for it in the wrong place.
</details>

**Q3. What does `s[i:j]` cost, and when is that a problem?**

<details><summary>Answer</summary>

O(1), because only pointer and length are created. The risk is memory: as long as the short string lives, the garbage collector keeps the entire original. `strings.Clone` makes an independent copy. Comparing and hashing substrings still costs O(length).
</details>

**Q4. How do you build a long string efficiently?**

<details><summary>Answer</summary>

With a growing buffer: `strings.Builder` for pieces, or a `[]byte` with `append` for single letters, or if letters must be removed again. Both are O(n) in total. `+=` in a loop copies everything so far each time and is O(n²). `string(b)` at the end copies once, and `Builder.String()` doesn't copy.
</details>

**Q5. Explain the longest substring without repeated characters.**

<details><summary>Answer</summary>

A window with two borders. For each letter, remember the index after its last position. When the right border reaches a letter that is already inside the window, the left border jumps behind the earlier one. It must never move back, hence `left = max(left, next[c])`. Each letter is handled once: O(n) time, constant memory for ASCII.
</details>

**Q6. Is there something faster than O(n²) for the longest palindrome?**

<details><summary>Answer</summary>

Yes, Manacher's algorithm finds it in O(n) by reusing what it knows about mirrored centres. In an interview, growing from the centre in O(n²) time and O(1) memory is normally the expected answer. Mention the better one and explain why you chose the simple one.
</details>

## Exercises

Open `code/exercises/d04_strings_and_bytes_for_dsa/exercises.go`. The functions have LeetCode's names and types. All tests fail at the start.

### Exercise 1 — letters from a magazine (easy)

`canConstruct(ransomNote, magazine)` says whether you can cut the letters of the note out of the magazine. Each letter can be used once ([LeetCode 383](https://leetcode.com/problems/ransom-note/), Easy).

<details><summary>Solution</summary>

```go
func canConstruct(ransomNote string, magazine string) bool {
	var stock [26]int
	for i := range len(magazine) {
		stock[magazine[i]-'a']++
	}
	for i := range len(ransomNote) {
		c := ransomNote[i] - 'a'
		if stock[c] == 0 {
			return false
		}
		stock[c]--
	}
	return true
}
```
One array is enough: fill it with the magazine, then take letters out. `c` has the type `byte`, and Go accepts any integer type as an index.
</details>

### Exercise 2 — add long numbers (easy)

`addStrings(num1, num2)` adds two numbers that are given as text ([LeetCode 415](https://leetcode.com/problems/add-strings/), Easy). They may have thousands of digits, so `strconv.Atoi` doesn't help. Do it as on paper.

<details><summary>Solution</summary>

```go
func addStrings(num1 string, num2 string) string {
	var out []byte
	carry := 0
	for i, j := len(num1)-1, len(num2)-1; i >= 0 || j >= 0 || carry > 0; i, j = i-1, j-1 {
		sum := carry
		if i >= 0 {
			sum += int(num1[i] - '0')
		}
		if j >= 0 {
			sum += int(num2[j] - '0')
		}
		out = append(out, byte('0'+sum%10))
		carry = sum / 10
	}
	slices.Reverse(out)
	return string(out)
}
```
The loop goes on as long as there's a digit on either side or a carry. Without `carry > 0`, "1" plus "999" would give "000". The digits come out from right to left, so one `slices.Reverse` at the end is needed.
</details>

### Exercise 3 — group anagrams (medium)

`groupAnagrams(strs)` puts words with the same letters into one group ([LeetCode 49](https://leetcode.com/problems/group-anagrams/), Medium). Any order is fine.

<details><summary>Solution</summary>

```go
func groupAnagrams(strs []string) [][]string {
	groups := map[[26]int][]string{}
	for _, s := range strs {
		var key [26]int
		for i := range len(s) {
			key[s[i]-'a']++
		}
		groups[key] = append(groups[key], s)
	}
	return slices.Collect(maps.Values(groups))
}
```
`var key` creates a fresh array of zeros in each round. `append` works for a group that doesn't exist yet, because a missing key gives a nil slice. `maps.Values` hands out the groups one by one, and `slices.Collect` puts them into a slice (both since Go 1.23).
</details>

### Exercise 4 — no letter twice (medium)

`lengthOfLongestSubstring(s)` returns the length of the longest part of `s` without a repeated character ([LeetCode 3](https://leetcode.com/problems/longest-substring-without-repeating-characters/), Medium). `s` is ASCII, not only letters. Test yourself with "abba".

<details><summary>Solution</summary>

```go
func lengthOfLongestSubstring(s string) int {
	var next [256]int // byte -> the index after its last position; 0 means "never seen"
	left, best := 0, 0
	for right := range len(s) {
		c := s[right]
		left = max(left, next[c]) // never move back
		next[c] = right + 1
		best = max(best, right-left+1)
	}
	return best
}
```
Storing the index **plus one** makes the zero value useful: 0 means "never seen", and no initial loop with -1 is needed. In "abba", the last `a` has `next` 1, but `left` is already 2. Without `max`, the window would grow again and contain two `b`.
</details>

### Exercise 5 — the longest palindrome (medium)

`longestPalindrome(s)` returns the longest part of `s` that reads the same in both directions ([LeetCode 5](https://leetcode.com/problems/longest-palindromic-substring/), Medium). If there are several, any of them is fine.

<details><summary>Solution</summary>

```go
func longestPalindrome(s string) string {
	best := ""
	grow := func(left, right int) {
		for left >= 0 && right < len(s) && s[left] == s[right] {
			left--
			right++
		}
		if right-left-1 > len(best) { // the last step went one too far on both sides
			best = s[left+1 : right]
		}
	}
	for i := range len(s) {
		grow(i, i)
		grow(i, i+1)
	}
	return best
}
```
When the loop ends, `left` and `right` stand just outside the palindrome. So it begins at `left+1` and has `right-left-1` letters. `best = s[left+1:right]` copies nothing, so you may do it at every improvement.
</details>

### Exercise 6 — the shortest window with all letters (hard)

`minWindow(s, t)` returns the shortest part of `s` that contains all letters of `t`, each at least as often as in `t`. If there's none, return `""` ([LeetCode 76](https://leetcode.com/problems/minimum-window-substring/), Hard). Aim for O(length of `s` + length of `t`).

<details><summary>Solution</summary>

```go
func minWindow(s string, t string) string {
	var need [256]int // how many of each byte are still missing; below 0: more than needed
	for i := range len(t) {
		need[t[i]]++
	}
	missing := len(t)
	bestStart, bestLen := 0, len(s)+1
	left := 0
	for right := range len(s) {
		if need[s[right]] > 0 {
			missing--
		}
		need[s[right]]--
		for missing == 0 { // valid: note it, then shrink
			if n := right - left + 1; n < bestLen {
				bestStart, bestLen = left, n
			}
			need[s[left]]++
			if need[s[left]] > 0 {
				missing++
			}
			left++
		}
	}
	if bestLen > len(s) {
		return ""
	}
	return s[bestStart : bestStart+bestLen]
}
```
This is the "shortest" form from [lesson 02](02_slices_and_sorting_for_dsa.md). `missing` is the trick: one number says whether the window is valid, so you never compare whole arrays. A letter counts only as long as it's really needed (`> 0`). When it leaves the window and is needed again, `missing` goes up.
</details>

## Recap

- With ASCII text, `s[i]` is the letter and `s[i]-'a'` its place in the alphabet. The type is `byte`, and it wraps around below 0 and above 255.
- `[26]int` counts letters faster than a map, can be compared with `==`, and can be a map key.
- Build results in a `[]byte` or a `strings.Builder`, and reverse once at the end if you built from the back.
- `s[i:j]` is free. Conversions, comparisons and hashing cost O(length).
- Read the limits: ASCII means bytes, anything else means runes.
- A letter window updates one or two counters per step.
- Palindromes: two pointers to check one, growing from 2n centres to find one.

## Go deeper

- [08-dsa, lesson 03 — Hashing](../../08-dsa/03_hashing.ipynb), [lesson 04 — Two pointers](../../08-dsa/04_two_pointers.ipynb) and [lesson 05 — Sliding window](../../08-dsa/05_sliding_window.ipynb) — the patterns behind this lesson.
- [08-dsa, lesson 24 — String algorithms](../../08-dsa/24_string_algorithms.ipynb) — KMP, Z and rolling hashes, for searching in long texts.
- [Strings and bytes for DSA in Rust](../../09-rust/05-data-structures/04_strings_and_bytes_for_dsa.md) — the same problems with `as_bytes`.
- [Strings, bytes, runes and characters in Go](https://go.dev/blog/strings) — why indexing gives bytes.
- [Package strings](https://pkg.go.dev/strings) and [package bytes](https://pkg.go.dev/bytes) — the same functions for both types.
- [Comparison operators in the specification](https://go.dev/ref/spec#Comparison_operators) — which types can be compared, and so can be map keys.
- LeetCode, in this order: [Valid Palindrome](https://leetcode.com/problems/valid-palindrome/) (Easy) · [First Unique Character in a String](https://leetcode.com/problems/first-unique-character-in-a-string/) (Easy) · [Longest Common Prefix](https://leetcode.com/problems/longest-common-prefix/) (Easy) · [String to Integer (atoi)](https://leetcode.com/problems/string-to-integer-atoi/) (Medium) · [Permutation in String](https://leetcode.com/problems/permutation-in-string/) (Medium) · [Longest Repeating Character Replacement](https://leetcode.com/problems/longest-repeating-character-replacement/) (Medium) · [Repeated DNA Sequences](https://leetcode.com/problems/repeated-dna-sequences/) (Medium).

**Next:** [lesson 05 — Maps and sets](05_maps_and_sets.md).
