# Arrays, slices and maps — know when two slices share memory

**13 · Go › Basics · Lesson 04** · ~75 min · Level: Core · Prerequisites: [Variables, types and zero values](02_variables_types_and_zero_values.md), [Control flow and functions](03_control_flow_and_functions.md), [Python list internals](../../01-python/04-data-structures/02_list_internals.ipynb), [Rust collections](../../09-rust/01-basics/10_collections.md) · updated: 2026-12-30

> **Run the example** (from `13-go/code`): `go run ./examples/b04...`
> **Check your exercises:** `go test ./exercises/b04...`, one exercise only: `go test ./exercises/b04... -run TestChunk` · solutions in `code/solutions/b04_arrays_slices_and_maps/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Tell an array from a slice, and say what gets copied when you assign or pass each of them.
- Draw a slice as pointer, length and capacity, and work out `len` and `cap` of any `s[i:j]`.
- Predict whether `append` writes into shared memory or moves to a new array.
- Stop sharing with `slices.Clone`, `copy` or a third index.
- Use maps safely: "comma ok", nil maps, random order, sorted keys.
- Count, group and build sets, and use structs as map keys.

## Big picture

Slices and maps are Go's `list` and `dict`. Nearly every Go program uses them, and both look familiar. Maps hold few surprises. Slices hold one big surprise, and this lesson spends most of its time there: **a slice of a slice is a window onto the same memory, and `append` may write through that window.**

Think of a long whiteboard in a corridor. A slice is a note that says "start at metre 1, use 2 metres, 4 metres are free up to the end". Copying the note doesn't copy the whiteboard. Two people with overlapping notes write on the same surface. When one of them needs more room than the note allows, they get a new, larger whiteboard and copy their part. From then on nobody sees the other's changes.

| `b = a[1:3]`, then change `b[0]` | What happens to `a`? |
|---|---|
| Python list | nothing, the slice is a copy |
| Rust `&mut a[1..3]` | `a` changes, but the compiler locks `a` as long as `b` is in use |
| Go slice | `a` changes, and nobody warns you |

## 1. Arrays are values

An array has a fixed length, and the length is part of the type: `[3]int` and `[4]int` are different types.

```go
a := [3]int{10, 20, 30}
b := a // copies all three numbers
b[0] = 99
fmt.Println(a, b, a == b)
```

```text
[10 20 30] [99 20 30] false
[3]int has 24 bytes, [4]int has 32 bytes
```

**What just happened:** `b := a` copied the whole array, so `a` kept its 10. `==` compares arrays value by value. An array is nothing but its values: three `int` of 8 bytes make 24 bytes.

Passing a `[4]int` to a function that wants a `[3]int` doesn't compile:

```console
cannot use [4]int{…} (value of type [4]int) as [3]int value in argument to sum
```

You'll rarely declare arrays yourself. They're useful for small fixed sizes, such as `[26]int` for letter counts, and as map keys. What you normally want is a slice.

## 2. A slice is a small header

A slice doesn't hold any values. It is a header of three words: a **pointer** into an array, a **length** and a **capacity** (how many values fit from the pointer to the end of the array).

```go
s := []int{10, 20, 30, 40, 50}
mid := s[1:3]
```

```text
s    len=5 cap=5 [10 20 30 40 50]
mid  len=2 cap=4 [20 30]
header: 24 bytes
mid[:4] = [20 30 40 50]
```

```mermaid
flowchart LR
    S["s<br/>len 5, cap 5"] --> A0
    M["mid<br/>len 2, cap 4"] --> A1
    subgraph A["one array in memory"]
        A0["index 0: 10"]
        A1["index 1: 20"]
        A2["index 2: 30"]
        A3["index 3: 40"]
        A4["index 4: 50"]
    end
```

**What just happened:** no number was copied. `mid` points at the 20. Its length is 2, but its capacity is 4, because the array goes on for two more places behind `mid`. That's why `mid[:4]` works and shows values that `mid` itself didn't contain.

The rule for `s[low:high]`: the length is `high - low`, and the capacity is `cap(s) - low`.

The square brackets decide which one you get: `[3]int{…}` is an array, `[]int{…}` is a slice.

Go has no negative index. For the last value write `s[len(s)-1]`:

```console
invalid argument: index -1 (constant of type int) must not be negative
```

An index beyond the length stops the program when it runs: `panic: runtime error: index out of range [5] with length 3`. There is no silent read of foreign memory.

## 3. Two slices, one array

Here is the surprise, in four steps:

```go
s := []int{10, 20, 30, 40, 50}
mid := s[1:3]
mid[0] = 99
// ...
mid = append(mid, 77) // room is left, so this writes into s[3]
// ...
mid = append(mid, 78, 79) // no room: append moves mid to a new array
mid[0] = 0
```

```text
after mid[0] = 99:      [10 99 30 40 50]
after append(mid, 77):  [10 99 30 77 50]
after two more appends: [10 99 30 77 50]
mid  len=5 cap=8 [0 30 77 78 79]
```

**What just happened:**

1. `mid[0] = 99` changed `s[1]`. Both slices look at the same place.
2. `append(mid, 77)` found free capacity behind `mid` and used it. But that "free" place was `s[3]`, and the 40 is gone.
3. The next `append` needed 5 places and `mid` had only 4. So `append` allocated a new array, copied `mid` into it and returned a header for the new array.
4. From then on `mid` is independent. `mid[0] = 0` didn't touch `s`.

Whether `append` writes into the old array depends only on the capacity. You can't see that in the line of code, and this makes the bug hard to find: it may appear only with some input sizes.

`append` returns the new header, so you always write `s = append(s, …)`. Leaving out the assignment is a compile error:

```console
append(s, 3) (value of type []int) is not used
```

## 4. How the capacity grows

The example appends 2,000 numbers one by one and prints every new capacity:

```text
local: [4 8 16 32 64 128 256 512 848 1280 1792 2560]
kept:  [1 2 4 8 16 32 64 128 256 512 848 1280 1792 2560]
make:  0 2000
```

**What just happened:** a full slice first doubles its capacity. After 256 it grows more slowly, and for large slices the factor comes close to 1.25. Because the growth is a factor and not a fixed step, 2,000 appends caused only 11 to 14 allocations. The average cost of one `append` is constant (amortized O(1)), as in Python and Rust.

`local` starts at 4 and `kept` at 1. The compiler saw that `local` never leaves its function and gave it a first buffer of 32 bytes on the stack, room for four `int`. `kept` is a package variable and lives on the heap. All these numbers are details of the current Go version, so never write code that relies on them.

If you know the size, say so. `make([]int, 0, n)` creates length 0 with room for `n` values, and no `append` has to move anything:

```go
t := make([]int, 0, 2000) // length 0, room for 2000
```

Be careful with `make([]int, 2000)`: that slice already **contains** 2,000 zeros, and an `append` puts your first value at position 2,000.

## 5. Three ways to stop sharing

```go
c := slices.Clone(s[1:3]) // a new array
c[0] = 99

d := make([]int, 2)
n := copy(d, s[1:3]) // copies min(len(d), len(src)) values
d[0] = 88

limited := s[1:3:3] // the third number limits the capacity
limited = append(limited, 77)
```

```text
s       [10 20 30 40 50]
clone   [99 30]
copy    [88 30] copied 2
limited [20 30 77]
```

**What just happened:** `s` survived all three.

| Tool | What it does | Use it when |
|---|---|---|
| `slices.Clone(x)` | copies now | you store or return a part, or want to change it |
| `copy(dst, src)` | copies into memory that you already have | you reuse a buffer |
| `s[low:high:max]` | copies nothing, sets the capacity to `max - low` | others may append to the part, and must not write into `s` |

The third form only protects against `append`. Writing `limited[0] = 5` **before** the append would still change `s`.

A copy also helps the garbage collector. A slice of 10 bytes keeps the entire array behind it alive, even if that array is a file of 100 MB. If you keep only the small part, clone it.

## 6. nil and empty slices

The zero value of a slice is `nil`: no array, length 0.

```go
var none []int
empty := []int{}
fmt.Println(none == nil, empty == nil, len(none), len(empty))
none = append(none, 1) // works on a nil slice
```

```text
true false 0 0
[1]
as JSON: null []
```

**What just happened:** `len`, `range` and `append` treat both in the same way. So start with `var out []int`, and test with `len(s) == 0`, not with `s == nil`. The difference shows up in JSON: a nil slice becomes `null`, an empty one `[]`. If a client expects a list, start with `[]int{}`.

You can compare a slice only with `nil`. For the contents use `slices.Equal(a, b)`:

```console
invalid operation: a == b (slice can only be compared to nil)
```

## 7. Slices and functions

Go passes everything by value. For a slice, the value is the header, not the array.

```go
func double(s []int) {
	for i := range s {
		s[i] *= 2 // changes the array that the caller sees
	}
}

func addWrong(s []int) {
	s = append(s, 100) // changes only the local copy of the header
	_ = s
}

func add(s []int) []int {
	return append(s, 100)
}
```

```text
[2 4 6]
[2 4 6 100]
```

**What just happened:** `double` worked through its copy of the pointer, so the caller sees the new numbers. `addWrong` changed the length in its own copy, and the caller's header still says 3. That's why functions that may change the length **return** the slice, as `append` does.

In a loop, `for i, v := range s` gives you a **copy** of each value in `v`. To change the slice, write `s[i]`.

## 8. The `slices` package

The package `slices` has what Python has as list methods and built-in functions:

```go
s := []int{5, 2, 8, 2, 9}
slices.Sort(s)
fmt.Println(s, slices.Contains(s, 8), slices.Index(s, 9), slices.Max(s))
s = slices.Compact(s) // removes equal neighbours
s = slices.Insert(s, 1, 3, 4)
fmt.Println(s)
s = slices.Delete(s, 0, 2) // removes s[0] and s[1]
fmt.Println(s)
i, found := slices.BinarySearch(s, 7)
```

```text
[2 2 5 8 9] true 4 9
[2 3 4 5 8 9]
[4 5 8 9]
2 false
```

**What just happened:** `Sort` works in place. `Compact`, `Insert` and `Delete` may change the length, so they return a slice that you must assign. `BinarySearch` didn't find 7 and answered where it would belong: at index 2.

`Insert` and `Delete` move everything behind the position, so they're O(n), like `list.insert` and `del a[i]`.

## 9. Maps

`map[K]V` is a hash table. Reading a missing key gives the zero value of `V` and no error:

```go
stock := map[string]int{"tea": 4, "coffee": 0}
fmt.Println(stock["tea"], stock["coffee"], stock["milk"])
n, ok := stock["milk"]
fmt.Println(n, ok)
stock["milk"] = 7
delete(stock, "tea")
delete(stock, "tea") // deleting a missing key is fine
fmt.Println(len(stock), stock)
```

```text
4 0 0
0 false
2 map[coffee:0 milk:7]
```

**What just happened:** coffee is known and sold out. Milk isn't known at all. The plain read gives 0 for both. The second result, usually called `ok`, tells them apart. This is the "comma ok" form.

A map variable is a pointer to the table inside. If you assign a map or pass it to a function, both names refer to the same map, as with a Python `dict`. And its zero value is a trap:

```go
var broken map[string]int
fmt.Println(broken["x"], len(broken)) // reading a nil map works
defer func() { fmt.Println("panic:", recover()) }()
// ...
broken["x"] = 1
```

```text
0 0
panic: assignment to entry in nil map
```

**What just happened:** a nil map reads like an empty one, but there's no table to write to. `append` can solve this for slices because it returns a new header. An assignment to a map returns nothing. So create a map with `map[string]int{}` or `make(map[string]int)`. (`defer` and `recover` caught the panic here, so that the example can go on. [Lesson 08](08_errors_defer_and_panic.md) explains both.)

**The order is random on purpose.** Two loops over the same map may give different orders, so that nobody relies on one. `fmt.Println` sorts the keys, which is why the output above is stable.

Map values can't be changed in place, because the table may move them:

```console
cannot assign to struct field shop["tea"].price in map
```

Read the struct, change it, write it back: `it := shop["tea"]; it.price = 4; shop["tea"] = it`.

## 10. Three patterns you'll use every week

```go
counts := map[string]int{}
for _, w := range words {
	counts[w]++
}
for _, w := range slices.Sorted(maps.Keys(counts)) {
	fmt.Print(w, "=", counts[w], " ")
}
// ...
byLength := map[int][]string{}
for _, w := range words {
	byLength[len(w)] = append(byLength[len(w)], w)
}
// ...
seen := map[point]struct{}{}
for _, p := range []point{{1, 2}, {3, 4}, {1, 2}} {
	seen[p] = struct{}{}
}
```

```text
and=2 bird=1 cat=1 dog=1 the=3 
map[3:[the cat and the dog and the] 4:[bird]]
2 true
```

**What just happened:**

- **Counting:** a missing word reads as 0, so `counts[w]++` needs no `Counter`.
- **Sorted output:** `maps.Keys` gives the keys one after another, and `slices.Sorted` collects and sorts them.
- **Grouping:** a missing group reads as a nil slice, and `append` accepts that. This is `defaultdict(list)` without the import.
- **Set:** Go has no set type. A map with empty structs as values does the job. An empty struct has size 0 and says "only the key matters". `map[point]bool` is easier to read and takes just as much memory in Go 1.27 (measured in [Maps and sets](../05-data-structures/05_maps_and_sets.md#4-sets)).

A key can be any type that `==` can compare: numbers, strings, arrays, structs made of those. A slice can't be a key (`invalid map key type []int`). Use an array or a string instead.

## From Python and Rust

| Task | Python | Rust | Go |
|---|---|---|---|
| growable list | `a = []` | `let mut a = Vec::new();` | `var a []int` |
| add one value | `a.append(x)` | `a.push(x);` | `a = append(a, x)` |
| add many | `a.extend(b)` | `a.extend(b);` | `a = append(a, b...)` |
| remove the last | `a.pop()` | `a.pop()` gives an `Option` | `x := a[len(a)-1]; a = a[:len(a)-1]` |
| part of a list | `a[1:3]`, a copy | `&a[1..3]`, a borrowed view | `a[1:3]`, a view |
| real copy | `a[:]`, `a.copy()` | `a.clone()` | `slices.Clone(a)` |
| compare contents | `a == b` | `a == b` | `slices.Equal(a, b)` |
| lookup with default | `d.get(k, 0)` | `d.get(&k).copied().unwrap_or(0)` | `d[k]` |
| is the key there? | `k in d` | `d.contains_key(&k)` | `_, ok := d[k]` |
| count | `Counter(words)` | `*d.entry(w).or_insert(0) += 1` | `d[w]++` |
| order of the keys | order of insertion | random | random |
| set | `set()` | `HashSet` | `map[T]struct{}` |

**The shift from Python.** In Python, slicing is a safe copy, and you pay O(k) for it. In Go, slicing is O(1), and the price is shared memory. Whenever you keep a part and either side is changed later, ask yourself: who else can see this array?

**The shift from Rust.** A Go slice has the three words of a `Vec` but the sharing of a `&mut [T]`, without a borrow checker. This Rust code has the shape of section 3:

```rust
let mut s = vec![10, 20, 30, 40, 50];
let mid = &mut s[1..3];
s.push(60);
mid[0] = 99;
```

```console
error[E0499]: cannot borrow `s` as mutable more than once at a time
```

Rust refuses, because `push` might move the array while `mid` points into it. Go accepts the same steps. Nothing crashes, because the garbage collector keeps the old array alive as long as someone points to it. But you may be left with two arrays that you believed to be one. Rust turns this into a compile error, Go leaves it to you and your tests.

## Visualize it

Every question about shared slices comes down to one decision inside `append`:

```mermaid
flowchart TD
    A["s = append(s, x)"] --> B{"len(s) < cap(s) ?"}
    B -- "yes, room is left" --> C["write x into the same array"]
    C --> D["return a header with len + 1"]
    D --> E["other slices of this array<br/>may see x"]
    B -- "no, it is full" --> F["allocate a larger array"]
    F --> G["copy the old values, write x"]
    G --> H["return a header for the new array"]
    H --> I["sharing ends here"]
```

**Reading the diagram:** the left path is fast and may overwrite a neighbour's value. The right path costs a copy and ends the sharing. The third index in `s[1:3:3]` sets `cap` equal to `len`, and so it forces the right path at the first `append`.

## Common mistakes

- **Appending to a part of a slice.** `append(s[:i], …)` writes into `s`. → Use `s[:i:i]`, or clone first.
- **Storing a slice that keeps changing.** In backtracking, `out = append(out, path)` stores a header, and later steps overwrite the values. → Store `slices.Clone(path)`. Exercise 6 is about this.
- **Using `make([]int, n)` and then `append`.** You get `n` zeros in front of your data. → `make([]int, 0, n)` with `append`, or `make([]int, n)` with `s[i] = …`.
- **Changing `v` in `for _, v := range s`.** `v` is a copy. → Change `s[i]`.
- **Expecting a function to lengthen the caller's slice.** It has its own header. → Return the slice.
- **Writing to a nil map**, often a field in a struct that nobody filled. → Create the map where you create the struct.
- **Relying on the order of a map.** A test may pass ten times and fail once. → Sort the keys first.
- **Reading 0 and concluding "the key is there".** → Use the comma-ok form.
- **Using one map from several goroutines while one of them writes.** The program stops with `fatal error: concurrent map writes`, or worse, it goes on. → Protect it with a mutex (lesson 05 of the intermediate section).

## Interview corner

**Q1. What is the difference between an array and a slice?**

<details><summary>Answer</summary>

An array has a fixed length that belongs to its type, and it is a value: assigning or passing it copies all elements. A slice is a header with pointer, length and capacity that describes a part of an array. Copying a slice copies only the header (24 bytes on a 64-bit machine), and both copies see the same elements.
</details>

**Q2. What does `append` do when the capacity is used up, and what does that mean for other slices?**

<details><summary>Answer</summary>

It allocates a larger array (about double for small slices, closer to 1.25 times for large ones), copies the elements, adds the new one and returns a new header. Other slices still point to the old array, so later changes are no longer shared. If capacity is left, `append` writes into the existing array, and other slices over that memory can see the change.
</details>

**Q3. What does this print, and why? `a := []int{1, 2, 3}; b := a[:2]; b = append(b, 9); fmt.Println(a)`**

<details><summary>Answer</summary>

`[1 2 9]`. `b` has length 2 and capacity 3, so `append` writes into the third place of the shared array. With `b := a[:2:2]` the append would allocate, and `a` would stay `[1 2 3]`.
</details>

**Q4. What is the difference between a nil slice and an empty slice?**

<details><summary>Answer</summary>

Both have length 0 and work with `len`, `range` and `append`. The nil slice has no array and equals `nil`. The difference matters for encoders: `encoding/json` writes `null` for a nil slice and `[]` for an empty one. Test for "nothing in it" with `len(s) == 0`.
</details>

**Q5. Why is the iteration order of a map random?**

<details><summary>Answer</summary>

The language doesn't define an order, and the runtime starts each loop at a random place. Otherwise programs would come to depend on an accidental order and break when the implementation changes, as it did in Go 1.24 with the new table design (Swiss tables). For a fixed order, sort the keys: `slices.Sorted(maps.Keys(m))`.
</details>

**Q6. Which types can be map keys?**

<details><summary>Answer</summary>

All types that `==` can compare: booleans, numbers, strings, pointers, channels, interfaces, and arrays and structs made of such types. Slices, maps and functions can't. An interface key compiles, but the program panics if the value inside can't be compared. In DSA code, `[26]int` is a handy key for grouping anagrams.
</details>

**Q7. A function returns `data[:16]` of a 50 MB buffer, and memory use keeps rising. Why?**

<details><summary>Answer</summary>

The small slice points into the large array, and the garbage collector frees an array only as a whole. Every returned header keeps 50 MB alive. Return `slices.Clone(data[:16])` instead.
</details>

## Exercises

Open `code/exercises/b04_arrays_slices_and_maps/exercises.go` and fill in the functions. The tests are in the file next to it. All of them fail at the start.

### Exercise 1 — remove without damage (easy)

`Without(s, i)` returns a new slice without `s[i]`. The input must stay as it was. The usual one-liner `append(s[:i], s[i+1:]...)` doesn't pass the test. Find out why.

<details><summary>Solution</summary>

```go
func Without(s []int, i int) []int {
	out := make([]int, 0, len(s)-1)
	out = append(out, s[:i]...)
	return append(out, s[i+1:]...)
}
```
The one-liner appends to `s[:i]`, which has free capacity, namely the rest of `s`. So it moves the later values of the input to the left. Here everything goes into a new array of exactly the right size.
</details>

### Exercise 2 — count words (easy)

`WordCount(text)` counts words, and "The" is the same word as "the". `strings.Fields` splits at spaces and line breaks.

<details><summary>Solution</summary>

```go
func WordCount(text string) map[string]int {
	counts := map[string]int{}
	for _, w := range strings.Fields(strings.ToLower(text)) {
		counts[w]++
	}
	return counts
}
```
The zero value does the work: the first `counts[w]++` reads 0 and stores 1.
</details>

### Exercise 3 — chunks that can't hurt each other (medium)

`Chunk(s, n)` cuts `s` into pieces of `n` values without copying them. If somebody appends to one piece, the next piece must not change.

<details><summary>Solution</summary>

```go
func Chunk(s []int, n int) [][]int {
	out := make([][]int, 0, (len(s)+n-1)/n)
	for len(s) > n {
		out = append(out, s[:n:n])
		s = s[n:]
	}
	if len(s) > 0 {
		out = append(out, s[:len(s):len(s)])
	}
	return out
}
```
`s[:n:n]` has no free capacity, so an `append` has to move the piece to a new array. The package has the same function as an iterator: `slices.Chunk` limits the capacity in the same way.
</details>

### Exercise 4 — filter in place (medium)

`DropZeros(s)` removes all zeros, keeps the order and returns a slice over **the same** array.

<details><summary>Solution</summary>

```go
func DropZeros(s []int) []int {
	kept := s[:0]
	for _, v := range s {
		if v != 0 {
			kept = append(kept, v)
		}
	}
	return kept
}
```
`s[:0]` has length 0 and the full capacity. Here the sharing helps: `kept` writes into places that the loop has already read, because it can never be longer than the part behind the loop. Afterwards the caller must use only the returned slice. The library version is `slices.DeleteFunc`.
</details>

### Exercise 5 — the k most frequent words (medium)

`TopK(counts, k)` returns the `k` words with the highest counts. Words with equal counts come in alphabetical order. If `k` is too large, return all words. `slices.SortedFunc`, `cmp.Compare` and `cmp.Or` (the first result that isn't 0) are a good team.

<details><summary>Solution</summary>

```go
func TopK(counts map[string]int, k int) []string {
	words := slices.SortedFunc(maps.Keys(counts), func(a, b string) int {
		return cmp.Or(cmp.Compare(counts[b], counts[a]), cmp.Compare(a, b))
	})
	return words[:min(k, len(words))]
}
```
`counts[b]` before `counts[a]` sorts downwards. `cmp.Or` uses the second comparison only if the counts are equal. It plays the role of Python's `key=lambda w: (-counts[w], w)`.
</details>

### Exercise 6 — repair the subsets (hard)

`Subsets(nums)` should return all subsets, but it returns `[1 2]` three times and never `[1 3]`. The code is complete and has one bug. Before you change it, work out on paper which header points where.

<details><summary>Solution</summary>

```go
if i == len(nums) {
	out = append(out, slices.Clone(path)) // path keeps changing: store a copy
	return
}
```
All stored subsets were windows onto the few arrays that `path` used on its way. Later steps shortened `path` and appended again, into the same places. In Python you'd write `out.append(path[:])` for the same reason. Rust doesn't let you store the shared version: you need `path.clone()`.
</details>

## Recap

- An array is a value with a fixed length. A slice is a header: pointer, length, capacity.
- `s[low:high]` copies nothing. Its capacity reaches to the end of the array.
- `append` writes into the shared array if there's room, and moves to a new one if there isn't. Always assign its result.
- Stop sharing with `slices.Clone`, `copy` or `s[low:high:high]`.
- A nil slice works like an empty one. A nil map can be read but not written.
- Functions get a copy of the header: they can change the values, but not the caller's length.
- Reading a missing key gives the zero value, and `v, ok := m[k]` tells you more. The order of a map is random.
- If you know the size, use `make([]T, 0, n)`.

## Go deeper

- [Go Slices: usage and internals](https://go.dev/blog/slices-intro) — the official introduction with drawings of the header.
- [Arrays, slices (and strings): The mechanics of 'append'](https://go.dev/blog/slices) — builds `append` step by step.
- [Allocating on the Stack](https://go.dev/blog/allocation-optimizations) — why a local slice starts with a buffer of 32 bytes (2026).
- [Faster Go maps with Swiss Tables](https://go.dev/blog/swisstable) — what is inside a map since Go 1.24.
- [Package slices](https://pkg.go.dev/slices) and [package maps](https://pkg.go.dev/maps) — skim the function lists once, you'll come back to them.
- [Robust generic functions on slices](https://go.dev/blog/generic-slice-functions) — why `slices.Delete` sets the freed places to zero.
- LeetCode, in this order: [Remove Element](https://leetcode.com/problems/remove-element/) (Easy) · [Group Anagrams](https://leetcode.com/problems/group-anagrams/) (Medium) · [Top K Frequent Words](https://leetcode.com/problems/top-k-frequent-words/) (Medium) · [Subsets](https://leetcode.com/problems/subsets/) (Medium).

**Next:** [lesson 05 — Strings, runes and bytes](05_strings_runes_and_bytes.md).
