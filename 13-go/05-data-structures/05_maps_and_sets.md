# Maps and sets — remember what you've seen, in O(1)

**13 · Go › Data structures · Lesson 05** · ~75 min · Level: Core · Prerequisites: [Complexity and DSA in Go](01_complexity_and_dsa_in_go.md), [Arrays, slices and maps](../01-basics/04_arrays_slices_and_maps.md), [Hashing](../../08-dsa/03_hashing.ipynb) · updated: 2026-12-31

> **Run the example** (from `13-go/code`): `go run ./examples/d05...`
> **Check your exercises:** `go test ./exercises/d05...`, one exercise only: `go test ./exercises/d05... -run TestLongestConsecutive` · solutions in `code/solutions/d05_maps_and_sets/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Explain in plain words what happens inside a map when you look up a key.
- Say what a map costs, and when a slice of `bool` is the better set.
- Use structs, arrays and pairs as keys, and know what can't be one.
- Write sets: seen before, both, either, equal.
- Decide what a map should remember: a count, the first index, the last index, a group, a sum.
- Count parts with a given sum by combining prefix sums and a map.
- Get a fixed order, empty a map, and give its memory back.

## Big picture

Many slow solutions contain a loop that searches: "is there an earlier number that fits to this one?" A map replaces that loop with one lookup. The price is memory. This trade turns O(n²) into O(n), and it's the first idea to try in any problem with "pair", "duplicate", "how often" or "seen before".

Imagine the cloakroom of a theatre. The attendant calculates the number of a hook from your name and hangs your coat there. When you come back, they calculate the same number and go straight to that hook. It doesn't matter whether there are 100 or 100,000 coats. But you can't ask for "the next coat in alphabetical order".

You know the basics of maps from [basics lesson 04](../01-basics/04_arrays_slices_and_maps.md): the comma-ok form, nil maps, counting and grouping. This lesson adds what you need for algorithms.

| Question in the problem | The map remembers |
|---|---|
| Have I seen this before? | value → `true` (a set) |
| How often? | value → count |
| Where was it first, or last? | value → index |
| Which ones belong together? | common key → slice of members |
| Is there a part with sum k? | prefix sum → count or first index |

## 1. What happens inside

Since Go 1.24, maps are built as [Swiss tables](https://go.dev/blog/swisstable), a design from Google that Rust's `HashMap` uses as well. The slots lie in groups of eight. Each group has a small label for each of its slots: empty, deleted, or seven bits of the hash.

```mermaid
flowchart TD
    A["key"] --> B["hash: 64 bits"]
    B -- "upper 57 bits" --> C["choose a group<br/>of 8 slots"]
    B -- "lower 7 bits" --> D["compare with the<br/>8 labels at once"]
    C --> D
    D --> E{"a label fits?"}
    E -- "yes" --> F["compare the real key"]
    F -- "equal" --> G["found"]
    F -- "not equal" --> H{"an empty slot<br/>in this group?"}
    E -- "no" --> H
    H -- "yes" --> I["the key isn't there"]
    H -- "no" --> J["go to the next group"]
    J --> D
```

**Reading the diagram:** the trick is the middle step. The CPU compares all eight labels in one operation, and seven bits are enough to rule out nearly all wrong slots. By chance, a wrong label fits in only 1 of 128 cases. So a lookup usually needs one real comparison of keys.

A table grows when on average [seven of eight slots](https://go.dev/src/internal/runtime/maps/group.go) are used. A large map consists of many tables with at most 1,024 slots each, and only one of them grows at a time. That's why a single insert never has to move a million entries.

What follows for you:

- A lookup is O(1) **on average**. The worst case is O(n), and you won't see it with ordinary data, because Go uses a random start value for the hash of every map.
- Entries move when a table grows. That's why you can't take the address of a map value.
- The hash reads the entire key. A key with 1,000 letters costs 1,000 steps.

## 2. What it costs

My medians of five runs from 31 December 2026, on the author's machine (`go test -bench . -count 5 ./examples/d05...`):

| One lookup of a random `int` key | n = 100 | n = 10,000 | n = 1,000,000 |
|---|---|---|---|
| `map[int]bool` | 7 ns | 7 ns | 29 ns |
| `[]bool`, the number is the index | 1 ns | 1 ns | 1 ns |

**What just happened:** the number of steps in the map stays the same. It still gets slower at a million entries, because the table no longer fits into the fast caches of the CPU. The slice needs no hash at all.

So if the keys are small whole numbers from 0 to n, use a slice as the set. For a grid of 300 × 300 cells, marking every cell took 6.8 ms in a `map[cell]bool` and 0.06 ms in a flat `[]bool`. For most problems, both are fast enough.

If you know the number of entries, give it to `make`. Filling 100,000 entries took 4.7 ms with an empty map and 2.1 ms with `make(map[int]int, n)`, and it allocated half as much memory. The number is only a hint.

## 3. What can be a key

Everything that `==` can compare. Structs and arrays are the interesting ones:

```go
visited := map[cell]bool{}
visited[cell{2, 3}] = true
fmt.Println(visited[cell{2, 3}], visited[cell{3, 2}])

lines := map[[3]int]int{} // equal rows are equal keys
for _, row := range [][]int{{1, 2, 3}, {4, 5, 6}, {1, 2, 3}} {
	lines[[3]int(row)]++
}
fmt.Println(lines[[3]int{1, 2, 3}])
```

```text
true false
2
```

**What just happened:** `type cell struct{ row, col int }` is the Go way to write Python's `(row, col)` as a key. All fields are compared. The second map counts equal rows. A slice can't be a key, but `[3]int(row)` copies it into an array (since Go 1.20). The length must be a constant, and the conversion panics if the slice is shorter.

| Key | Works? | Remember |
|---|---|---|
| numbers, `string`, `bool` | yes | |
| struct, array | yes, if all parts can be compared | the whole key is copied and hashed |
| pointer | yes | compares **addresses**: right for "have I visited this node?", wrong for "equal contents" |
| slice, map, function | no, compile error | use an array, a string, or `fmt.Sprint(s)` in an emergency |
| `any` | yes, but | panics when the program runs, if the value inside can't be compared |
| `float64` | yes, but | `NaN` is never equal to itself, so you can store it and never find it again |

The compile error and the panic look like this:

```console
invalid map key type point
panic: runtime error: hash of unhashable type []int
```

## 4. Sets

Go has no set type. `map[T]bool` reads best in algorithms, because a missing key gives `false`:

```go
seen := map[int]bool{}
for _, v := range []int{3, 1, 3, 2, 1} {
	if seen[v] {
		fmt.Print(v, " again, ")
	}
	seen[v] = true
}
fmt.Println(len(seen), "different values")
```

```text
3 again, 1 again, 3 different values
both: [2 3]
either: [1 2 3 4]
true
```

**What just happened:** `if seen[v]` needs no comma-ok. The other form, `map[T]struct{}`, makes "present, but false" impossible, and that's a good reason to use it in a library. It's often recommended because it saves memory. With one million `int` keys I found no real difference, about 38 MB in both cases (`go test -run SetSize -v ./examples/d05...`). The place for key and value is rounded up to 16 bytes anyway.

There are no operators such as `&` and `|`. The lines "both", "either" and the last `true` come from short pieces of code:

```go
func intersect(a, b map[int]bool) []int {
	var out []int
	for v := range a {
		if b[v] {
			out = append(out, v)
		}
	}
	slices.Sort(out)
	return out
}
// ...
either := maps.Clone(a)
maps.Copy(either, b)
fmt.Println("either:", slices.Sorted(maps.Keys(either)))
fmt.Println(maps.Equal(a, map[int]bool{3: true, 2: true, 1: true}))
```

Loop over the smaller set if the sizes differ a lot. `maps.Equal` compares two maps, `==` doesn't work for them. If you use sets often, write a small generic type `Set[T]`; the lesson on [generics](../02-intermediate/01_generics.md) shows how.

## 5. What should the map remember?

The choice of the value decides whether the solution is right:

```go
s := "abcab"
first, last := map[rune]int{}, map[rune]int{}
for i, c := range s {
	if _, ok := first[c]; !ok {
		first[c] = i
	}
	last[c] = i
}
fmt.Println(first['a'], last['a'], first['c'], last['c'])
```

```text
0 3 2 2
```

**What just happened:** `last[c] = i` overwrites and keeps the latest index. For the first index you write only if the key is missing. Here you need comma-ok: `first['a']` is 0, and a missing key also reads as 0.

- **First index:** the **longest** part that begins at an equal state.
- **Last index:** the **closest** earlier one, as in exercise 3 of [lesson 01](01_complexity_and_dsa_in_go.md).
- **Count:** the **number** of pairs or parts.
- **Group:** `m[key] = append(m[key], v)`.

When you look for a partner, look first and store afterwards. Otherwise a value may become its own partner.

## 6. Prefix sums with a map

How many parts of `nums` have the sum `k`? ([LeetCode 560](https://leetcode.com/problems/subarray-sum-equals-k/), Medium.) A sliding window doesn't work, because the numbers may be negative. But a part is the difference of two sums that start at the beginning:

```go
func subarraySum(nums []int, k int) int {
	count := map[int]int{0: 1} // sum so far -> how often; the empty start counts
	sum, total := 0, 0
	for _, v := range nums {
		sum += v
		total += count[sum-k] // every earlier sum that is k smaller begins a hit
		count[sum]++
	}
	return total
}
```

```text
5
3
```

**What just happened:** for `[1 2 3 -3 3]` and `k = 3`, there are five such parts. Look at one row at a time:

| `v` | `sum` | asks for `sum - 3` | found so far | `count` afterwards |
|---|---|---|---|---|
| | 0 | | | 0:1 |
| 1 | 1 | -2 | 0 | 0:1 1:1 |
| 2 | 3 | 0 | 1 | 0:1 1:1 3:1 |
| 3 | 6 | 3 | 2 | 0:1 1:1 3:1 6:1 |
| -3 | 3 | 0 | 3 | 0:1 1:1 3:2 6:1 |
| 3 | 6 | 3 | 5 | 0:1 1:1 3:2 6:2 |

In the last row, the sum 3 had occurred twice, so two parts end here. The entry `{0: 1}` stands for "nothing taken yet". Without it, you'd miss every part that begins at index 0. The second output is for `[0 0]` and `k = 0`: each zero alone, and both together.

The same frame solves many problems. Change what you add (a 0 counts as -1 for "equally many zeros and ones"), or what you store (the first index for "the longest part"). Exercise 4 uses the remainder of the sum.

## 7. Order

The order of a `range` over a map is random on purpose. The example starts a loop over five keys 1,000 times and notes which key came first:

```text
more than one first key: true
bread=7 milk=2 rice=9 salt=1 tea=4 
map[bread:7 rice:9 tea:4]
```

```go
for _, k := range slices.Sorted(maps.Keys(stock)) {
	fmt.Print(k, "=", stock[k], " ")
}
fmt.Println()
for k, n := range stock {
	if n < 4 {
		delete(stock, k) // allowed while looping
	}
}
```

**What just happened:** for a fixed order, sort the keys. That's O(n log n). Python's `dict` keeps the order of insertion. If you need that, keep a slice of the keys next to the map.

Deleting inside the loop is allowed, also for keys that haven't come up yet. They're then left out. Python would raise a `RuntimeError`. Adding keys inside the loop is allowed too, but [the specification](https://go.dev/ref/spec#For_range) leaves open whether the loop visits them. Avoid it.

The random order hits you in two places: tests that compare a result built from a map, and ties. If your solution returns a different "most frequent" value from run to run, you need a second rule.

## 8. Emptying a map

```go
m := map[int]int{1: 1, 2: 2}
alias := m
clear(m)
m[5] = 5
fmt.Println(alias)
m = map[int]int{} // a new map; alias keeps the old one
fmt.Println(len(m), len(alias))
```

```text
map[5:5]
0 1
```

**What just happened:** `clear` (since Go 1.21) empties the table, and every variable that refers to it sees that. Assigning a new map only changes one variable.

`clear` keeps the memory for the next round. So does `delete`. I filled a map with a million entries (`go test -run Memory -v ./examples/d05...`):

```text sample
full: 38 MB, all deleted: 38 MB, cleared: 38 MB, new map: 0 MB
```

If you use a map again and again in a loop, `clear(m)` saves allocations. If a long-running program had a map that was large once and is small now, make a new one and copy the rest.

## 9. Maps in maps

```go
graph := map[string]map[string]int{}
add := func(from, to string, cost int) {
	if graph[from] == nil {
		graph[from] = map[string]int{}
	}
	graph[from][to] = cost
}
add("A", "B", 4)
add("A", "C", 1)
fmt.Println(graph["A"]["C"], graph["Z"]["C"], len(graph["Z"]))

flat := map[[2]string]int{} // one map with a pair as key
flat[[2]string{"A", "B"}] = 4
```

```text
1 0 0
4
```

**What just happened:** the inner map doesn't exist until you create it. Reading `graph["Z"]["C"]` works, because a nil map reads as empty. Writing without the `if` would panic with `assignment to entry in nil map`. For a map of **slices** you need no such check, because `append` accepts nil.

If you only ask for pairs, one map with a pair as the key is simpler. Use the nested form if you also need "all neighbours of A".

## From Python and Rust

| Task | Python | Rust | Go |
|---|---|---|---|
| set | `set()` | `HashSet` | `map[T]bool` |
| add, and was it new? | `x in s`, then `s.add(x)` | `s.insert(x)` returns a `bool` | `if !s[x] { s[x] = true … }` |
| both, either | `a & b`, `a \| b` | `a.intersection(&b)`, `a.union(&b)` | a loop, `maps.Copy` |
| pair as key | `d[(r, c)]` | `m.get(&(r, c))` | `m[cell{r, c}]` |
| list as key | `tuple(a)` | `Vec` works | array: `[3]int(a)` |
| group | `defaultdict(list)` | `.entry(k).or_default().push(v)` | `m[k] = append(m[k], v)` |
| nested | `defaultdict(dict)` | `.entry(k).or_default()` | check for nil, then create |
| set a value only once | `d.setdefault(k, v)` | `.entry(k).or_insert(v)` | `if _, ok := m[k]; !ok { m[k] = v }` |
| order | insertion | random | random |
| k most frequent | `Counter(a).most_common(k)` | sort or heap | sort or heap |
| delete while looping | error | `retain` | allowed |

**The shift from Python.** `Counter` and `defaultdict(list)` are nearly free, thanks to zero values. Sets are more typing. The order is the real difference: code that relies on the insertion order of `dict` may give another answer in Go on every run.

**The shift from Rust.** There's no entry API, and usually no need for one: `m[k]++` and `m[k] = append(m[k], v)` do the common cases. `Hash` and `Eq` don't have to be derived; a struct is a key if its fields are. A `Vec` as a key has no counterpart. And you may delete while you loop.

## Visualize it

Map, slice or something else?

```mermaid
flowchart TD
    A{"What are the keys?"} -- "whole numbers<br/>from 0 to n" --> B["slice: []bool or []int"]
    A -- "letters" --> C["array: [26]int"]
    A -- "large or negative numbers,<br/>strings, pairs" --> D{"Do you need<br/>an order?"}
    D -- "no" --> E["map"]
    D -- "only at the end" --> F["map, then sort the keys"]
    D -- "smallest or largest<br/>again and again" --> G["heap"]
    D -- "neighbours of any key" --> H["sorted slice or tree package"]
```

**Reading the diagram:** a map is the general tool, and the two boxes on top are its cheaper special cases. The boxes at the bottom right show what a map can't do: it doesn't know "next" or "smallest". [Lesson 07](07_heaps_and_priority_queues.md) covers heaps, [lesson 03](03_binary_search_and_sorted_data.md) sorted slices.

## Common mistakes

- **Storing before looking.** A value finds itself. → First the lookup, then `m[v] = i`.
- **Forgetting `{0: 1}` with prefix sums.** All parts that begin at index 0 are missing. → Store the empty sum first.
- **Using index 0 as "not there".** → Use comma-ok, or store the index plus one.
- **Writing into an inner map that doesn't exist.** → Create it first, or use a pair as the key.
- **Using a negative remainder as a key.** `-1` and `4` are different keys modulo 5. → `((x % k) + k) % k`.
- **Looping over the slice instead of the set.** With many equal values, some "O(n)" solutions become slow. → Loop over the set, as in exercise 3.
- **Comparing results in map order.** The test passes sometimes. → Sort both sides first.
- **Using a pointer as key for equal contents.** Two different nodes with the same values are different keys. → Use the struct itself.
- **Expecting `delete` to give memory back.** → A new map.

## Interview corner

**Q1. How does a Go map work inside?**

<details><summary>Answer</summary>

It's a hash table. Since Go 1.24 it follows the Swiss-table design: groups of eight slots with one label byte per slot. The upper bits of the hash choose the group, the lower seven bits are compared with all eight labels at once, and only slots with a matching label are compared by key. If the group has no empty slot, the search goes on in the next one. Large maps are split into tables of at most 1,024 slots, which grow independently of each other.
</details>

**Q2. What is the worst case of a map lookup, and why is it unlikely?**

<details><summary>Answer</summary>

O(n), if all keys fall into the same groups. The hash function uses a random seed for each map, so nobody can prepare keys that collide. The average is O(1), plus the time for hashing the key, which depends on its length.
</details>

**Q3. You need to find two equal rows in a matrix. What is the key?**

<details><summary>Answer</summary>

The row itself, in a form that can be compared. If the length is a constant, convert the slice to an array, for example `[200]int`. Otherwise build a string, such as `fmt.Sprint(row)`, or with separators by hand. The separators matter: without them, `[1 11]` and `[11 1]` give the same text.
</details>

**Q4. Find the number of parts with sum k. Why not a sliding window?**

<details><summary>Answer</summary>

A window needs a rule that only gets worse when it grows. With negative numbers, the sum may go down when a value is added, so you don't know when to shrink. Prefix sums don't need such a rule: count how many earlier sums are equal to `sum - k`. O(n) time and O(n) memory.
</details>

**Q5. How would you design a set with insert, delete and a random element, all in O(1)?**

<details><summary>Answer</summary>

A slice with the values and a map from the value to its index. Insert appends. Delete moves the last value into the gap, updates its index in the map and cuts the slice. The random element is `values[rand.IntN(len(values))]`. A map alone isn't enough: the start of a `range` is random, but not evenly distributed, and nothing guarantees that it is.
</details>

**Q6. May two goroutines use the same map?**

<details><summary>Answer</summary>

Only if both read. As soon as one writes, you need a mutex, or the program may stop with `fatal error: concurrent map writes`. There's `sync.Map` for special cases. The [race detector](https://go.dev/doc/articles/race_detector) finds such mistakes in tests.
</details>

## Exercises

Open `code/exercises/d05_maps_and_sets/exercises.go`. The functions have LeetCode's names and types. All tests fail at the start.

### Exercise 1 — in both slices (easy)

`intersection(nums1, nums2)` returns the values that occur in both slices, each one once, in any order ([LeetCode 349](https://leetcode.com/problems/intersection-of-two-arrays/), Easy).

<details><summary>Solution</summary>

```go
func intersection(nums1 []int, nums2 []int) []int {
	first := map[int]bool{}
	for _, v := range nums1 {
		first[v] = true
	}
	var out []int
	for _, v := range nums2 {
		if first[v] {
			out = append(out, v)
			delete(first, v) // report each value once
		}
	}
	return out
}
```
One set is enough. After a hit, the value is deleted from it, so a second occurrence in `nums2` finds nothing.
</details>

### Exercise 2 — replace the letters (easy)

`isIsomorphic(s, t)` says whether you can turn `s` into `t` by replacing each character with another one. Equal characters get the same replacement, different characters get different ones ([LeetCode 205](https://leetcode.com/problems/isomorphic-strings/), Easy).

<details><summary>Solution</summary>

```go
func isIsomorphic(s string, t string) bool {
	if len(s) != len(t) {
		return false
	}
	there, back := map[byte]byte{}, map[byte]byte{}
	for i := range len(s) {
		a, b := s[i], t[i]
		if x, ok := there[a]; ok && x != b {
			return false
		}
		if y, ok := back[b]; ok && y != a {
			return false
		}
		there[a], back[b] = b, a
	}
	return true
}
```
One map isn't enough. "badc" and "baba" agree in the direction from `s` to `t`, but `b` and `d` would both become `b`. The second map notices that.
</details>

### Exercise 3 — the longest run (medium)

`longestConsecutive(nums)` returns the length of the longest run of numbers such as 4, 5, 6, 7. They may lie anywhere in the slice. O(n) is required, so don't sort ([LeetCode 128](https://leetcode.com/problems/longest-consecutive-sequence/), Medium).

<details><summary>Solution</summary>

```go
func longestConsecutive(nums []int) int {
	set := make(map[int]bool, len(nums))
	for _, v := range nums {
		set[v] = true
	}
	best := 0
	for v := range set { // over the set, so equal numbers count once
		if set[v-1] {
			continue // not the start of a run
		}
		end := v
		for set[end+1] {
			end++
		}
		best = max(best, end-v+1)
	}
	return best
}
```
Count only from the **start** of a run, a number without a predecessor. Then the inner loop touches each number once in total, and the solution is O(n). If you loop over `nums` instead of `set`, an input like `[1 1 1 … 2 3 4 …]` walks the same run again for every 1.
</details>

### Exercise 4 — sums that k divides (medium)

`subarraysDivByK(nums, k)` counts the parts of neighbours whose sum is divisible by `k` ([LeetCode 974](https://leetcode.com/problems/subarray-sums-divisible-by-k/), Medium). The numbers may be negative, and Go's `%` has an opinion about that.

<details><summary>Solution</summary>

```go
func subarraysDivByK(nums []int, k int) int {
	count := map[int]int{0: 1} // remainder -> how often
	rest, total := 0, 0
	for _, v := range nums {
		rest = ((rest+v)%k + k) % k // never negative
		total += count[rest]
		count[rest]++
	}
	return total
}
```
Two prefix sums with the same remainder have a difference that `k` divides. Without the second `% k`, the remainders -1 and `k-1` would be two different keys, although they mean the same. A slice `make([]int, k)` instead of the map works too, and is faster.
</details>

### Exercise 5 — check a sudoku (medium)

`isValidSudoku(board)` checks that no digit occurs twice in a row, a column or a 3 × 3 box. Empty cells contain `'.'`. The sudoku doesn't have to be solvable ([LeetCode 36](https://leetcode.com/problems/valid-sudoku/), Medium). Can one map check all three rules?

<details><summary>Solution</summary>

```go
func isValidSudoku(board [][]byte) bool {
	type mark struct {
		kind  byte // 'r' row, 'c' column, 'b' box
		index int
		digit byte
	}
	seen := map[mark]bool{}
	for r, row := range board {
		for c, digit := range row {
			if digit == '.' {
				continue
			}
			for _, m := range []mark{{'r', r, digit}, {'c', c, digit}, {'b', r/3*3 + c/3, digit}} {
				if seen[m] {
					return false
				}
				seen[m] = true
			}
		}
	}
	return true
}
```
The struct key says "row 2 has a 7" or "box 4 has a 7". The type is declared inside the function, because nobody else needs it. `r/3*3 + c/3` numbers the boxes from 0 to 8. Three arrays `[9][9]bool` do the same job faster.
</details>

### Exercise 6 — a set with a random choice (hard)

Design `RandomizedSet` with `Insert`, `Remove` and `GetRandom`, all in O(1) on average ([LeetCode 380](https://leetcode.com/problems/insert-delete-getrandom-o1/), Medium). Each value must have the same probability. You need two structures that work together.

<details><summary>Solution</summary>

```go
type RandomizedSet struct {
	values []int       // for the random choice
	index  map[int]int // value -> its place in values
}

func Constructor() RandomizedSet {
	return RandomizedSet{index: map[int]int{}}
}

func (s *RandomizedSet) Insert(val int) bool {
	if _, ok := s.index[val]; ok {
		return false
	}
	s.index[val] = len(s.values)
	s.values = append(s.values, val)
	return true
}

func (s *RandomizedSet) Remove(val int) bool {
	i, ok := s.index[val]
	if !ok {
		return false
	}
	last := s.values[len(s.values)-1]
	s.values[i] = last // the last value fills the gap
	s.index[last] = i
	s.values = s.values[:len(s.values)-1]
	delete(s.index, val)
	return true
}

func (s *RandomizedSet) GetRandom() int {
	return s.values[rand.IntN(len(s.values))]
}
```
Removing uses "the last one fills the gap" from [lesson 02](02_slices_and_sorting_for_dsa.md#2-removing-values), and the map tells you where the gap is. If `val` itself is the last value, its index is written once more and then deleted. So `delete` must come at the end. `rand` is the package `math/rand/v2`.
</details>

## Recap

- A lookup hashes the key, picks a group of eight slots and compares eight labels at once. O(1) on average.
- Small whole numbers as keys: a slice is faster and smaller. Letters: an array.
- Structs, arrays and pairs are fine keys. Slices aren't. Pointers compare addresses.
- `map[T]bool` is the everyday set.
- Decide what to store: count, first index, last index or group. Look first, store afterwards.
- Prefix sums plus a map count parts with a given sum, also with negative numbers. Don't forget `{0: 1}`.
- The order is random. Sort the keys if it matters.
- `delete` and `clear` keep the memory. A new map gives it back.

## Go deeper

- [08-dsa, lesson 03 — Hashing](../../08-dsa/03_hashing.ipynb) and [lesson 02 — Arrays and prefix sums](../../08-dsa/02_arrays_and_prefix_sums.ipynb) — the patterns, with pictures and many more problems.
- [Faster Go maps with Swiss Tables](https://go.dev/blog/swisstable) — the design of section 1, explained by the Go team.
- [HashMap and HashSet in Rust](../../09-rust/05-data-structures/05_hashmap_and_hashset_internals.md) and [dict internals in Python](../../01-python/04-data-structures/03_dict_and_set_internals.ipynb) — two other hash tables from the inside.
- [Package maps](https://pkg.go.dev/maps) — a short list: `Keys`, `Values`, `Clone`, `Copy`, `Equal`, `DeleteFunc`.
- [Map types in the specification](https://go.dev/ref/spec#Map_types) — half a page.
- [Go maps in action](https://go.dev/blog/maps) — the classic introduction; its struct keys are still the best trick in it.
- LeetCode, in this order: [Contains Duplicate](https://leetcode.com/problems/contains-duplicate/) (Easy) · [Majority Element](https://leetcode.com/problems/majority-element/) (Easy) · [Word Pattern](https://leetcode.com/problems/word-pattern/) (Easy) · [Contiguous Array](https://leetcode.com/problems/contiguous-array/) (Medium) · [Equal Row and Column Pairs](https://leetcode.com/problems/equal-row-and-column-pairs/) (Medium) · [Continuous Subarray Sum](https://leetcode.com/problems/continuous-subarray-sum/) (Medium) · [Top K Frequent Elements](https://leetcode.com/problems/top-k-frequent-elements/) (Medium) · [First Missing Positive](https://leetcode.com/problems/first-missing-positive/) (Hard).

**Next:** [lesson 06 — Stacks, queues and deques](06_stacks_queues_and_deques.md).
