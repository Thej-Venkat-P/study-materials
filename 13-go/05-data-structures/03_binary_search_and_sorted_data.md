# Binary search and sorted data — find a border, not only a value

**13 · Go › Data structures · Lesson 03** · ~75 min · Level: Core · Prerequisites: [Slices and sorting for DSA](02_slices_and_sorting_for_dsa.md), [Binary search](../../08-dsa/06_binary_search.ipynb), [Python bisect](../../01-python/04-data-structures/06_bisect_and_sorted_lists.ipynb) · updated: 2026-12-31

> **Run the example** (from `13-go/code`): `go run ./examples/d03...`
> **Check your exercises:** `go test ./exercises/d03...`, one exercise only: `go test ./exercises/d03... -run TestSearchRange` · solutions in `code/solutions/d03_binary_search_and_sorted_data/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Use `slices.BinarySearch` and read both of its results.
- Find the first and the last position of a value, count values in a range, and get floor and ceiling.
- Search records and descending data with `slices.BinarySearchFunc`.
- Write a binary search by hand that's right at the first try.
- Decide what to use in place of the sorted map that Go doesn't have.
- Solve "find the smallest value that works" problems with a binary search on the answer.

## Big picture

Think of a long row of doors. Behind the first ones the answer to some question is "no", behind all the others it's "yes". You want the first "yes". You open the door in the middle. If it says "yes", the first "yes" is there or on the left. If it says "no", it's on the right. After 20 doors, you've found the border in a row of a million.

This picture covers more than searching a value in a sorted list. The question may be "is this value at least 20?", but also "is this speed enough?". Go has a function for each view:

| Function | You give it | You get | Python | Rust |
|---|---|---|---|---|
| `slices.BinarySearch(s, x)` | a sorted slice and a value | first position, and whether `x` is there | `bisect_left` plus a check | `binary_search` |
| `slices.BinarySearchFunc(s, x, cmp)` | the same with your own comparison | the same | `bisect_left(…, key=…)` | `binary_search_by` |
| `sort.Search(n, f)` | a number and a yes/no question about an index | the first index with "yes" | by hand | `partition_point` |

`sort.Search` is the most general of the three. It needs no slice at all.

## 1. `slices.BinarySearch`

```go
s := []int{10, 20, 20, 20, 30}
for _, target := range []int{20, 25, 5, 99} {
	i, found := slices.BinarySearch(s, target)
	fmt.Println(target, i, found)
}
```

```text
20 1 true
25 4 false
5 0 false
99 5 false
```

**What just happened:** the first result is a position, the second says whether the value is really there. 20 occurs three times, and you get the **first** one, index 1. [The documentation](https://pkg.go.dev/slices#BinarySearch) promises this. (Rust's `binary_search` may return any of the three.) If the value is missing, the position says where it would belong. For 99 that's 5, one behind the end, so `s[i]` would panic.

You have to take both results:

```console
assignment mismatch: 1 variable but slices.BinarySearch returns 2 values
```

Write `i, _ := …` if only the position matters.

## 2. Lower bound, upper bound

The first position with a value `>= x` is called the **lower bound**, the first with a value `> x` the **upper bound**. Python calls them `bisect_left` and `bisect_right`.

```go
func lower(s []int, x int) int {
	i, _ := slices.BinarySearch(s, x)
	return i
}
// ...
func upper(s []int, x int) int {
	return sort.Search(len(s), func(i int) bool { return s[i] > x })
}
```

```go
s := []int{10, 20, 20, 20, 30}
fmt.Println(lower(s, 20), upper(s, 20), upper(s, 20)-lower(s, 20))
fmt.Println(upper(s, 29) - lower(s, 11)) // how many values from 11 to 29?

x := 25
if i := upper(s, x) - 1; i >= 0 {
	fmt.Println("floor:", s[i]) // the largest value <= x
}
if i := lower(s, x); i < len(s) {
	fmt.Println("ceiling:", s[i]) // the smallest value >= x
}
```

```text
1 4 3
3
floor: 20
ceiling: 30
```

**What just happened:** `sort.Search(n, f)` tries indexes from 0 to `n-1` and returns the first one for which `f` is true, or `n` if there is none. Its function gets an **index**, not a value. The two bounds enclose all copies of a value, so their difference counts them. The same subtraction counts the values between any two limits.

| You want | Index | Check first |
|---|---|---|
| first `x` | `lower(s, x)` | `i < len(s) && s[i] == x` |
| last `x` | `upper(s, x) - 1` | `i >= 0 && s[i] == x` |
| ceiling: smallest value `>= x` | `lower(s, x)` | `i < len(s)` |
| next larger value `> x` | `upper(s, x)` | `i < len(s)` |
| floor: largest value `<= x` | `upper(s, x) - 1` | `i >= 0` |
| next smaller value `< x` | `lower(s, x) - 1` | `i >= 0` |
| how many are `<= x` | `upper(s, x)` | |

For whole numbers, `upper(s, x)` is also `lower(s, x+1)`.

## 3. Records and other orders

```go
log := []event{{5, "boot"}, {9, "login"}, {12, "click"}, {20, "logout"}}
i, found := slices.BinarySearchFunc(log, 12, func(e event, t int) int {
	return cmp.Compare(e.time, t)
})
fmt.Println(i, found, log[i].name)

falling := []int{50, 40, 30, 10}
i, found = slices.BinarySearchFunc(falling, 30, func(v, t int) int { return cmp.Compare(t, v) })
fmt.Println(i, found)
i, found = slices.BinarySearch(falling, 30) // the wrong order: no error, a wrong answer
fmt.Println(i, found)
```

```text
2 true click
2 true
0 false
```

**What just happened:** the comparison gets an element and the target. They may have different types, here an `event` and an `int`. For descending data, swap the two in `cmp.Compare`, as you did for sorting. The last search ran over the falling numbers with the ordinary order. There was no error, only a wrong answer. Binary search trusts you that the data is sorted, and that it's sorted **by the same rule** that you search with.

## 4. By hand

Interviewers want to see the loop, and some problems need it. Learn one version and always use it:

```go
func first(n int, ok func(i int) bool) int {
	lo, hi := 0, n // the answer is always in [lo, hi]
	for lo < hi {
		mid := lo + (hi-lo)/2
		if ok(mid) {
			hi = mid // mid may be the answer
		} else {
			lo = mid + 1 // mid isn't the answer
		}
	}
	return lo
}
```

The example searches the first value `>= 4` in `[1 3 4 4 4 7 9]`:

```text
s[3] = 4 >= 4? true
s[1] = 3 >= 4? false
s[2] = 4 >= 4? true
answer: 2
7 0
```

**What just happened:** three questions were enough for seven values. After the first "yes", the search went on to the left, because an earlier "yes" was possible. The last line shows the edges: nothing is `>= 100`, so the answer is 7, the length. And with `n = 0` the loop doesn't start.

Three rules keep this loop correct:

1. **One sentence stays true:** everything in front of `lo` is "no", everything from `hi` on is "yes".
2. **`hi = mid`, but `lo = mid + 1`.** A "yes" may be the answer, a "no" can't be. With `lo = mid`, the loop never ends if two values are left.
3. **`hi` starts at `n`, not at `n-1`.** The answer may be "none", and that needs a number of its own.

`first` does exactly what `sort.Search` does. In real code use the library, and write the loop when you need to stop early or when an interviewer asks.

The other common form uses `lo <= hi` and `hi = mid - 1`. In Rust it can fail with `usize`, because `mid - 1` may go below zero. Go's `int` has no such problem, so both forms are safe. The closed form fits "find exactly this value" (exercise 6), the half-open one fits "find the border".

## 5. There's no sorted map

Python has `sortedcontainers`, Rust has `BTreeMap`. Go's standard library has neither. You have four options:

| Option | Insert | Find, floor, ceiling | Good for |
|---|---|---|---|
| sort once, then search | O(n log n) once | O(log n) | data that doesn't change; the best choice when it's possible |
| sorted slice with `slices.Insert` | O(n) | O(log n) | up to some ten thousand values, few inserts |
| `map` plus sorting at the end | O(1) | only after sorting | counting first, sorted output later |
| heap | O(log n) | only the smallest value, O(1) | "always take the smallest" ([lesson 07](07_heaps_and_priority_queues.md)) |

```go
var s []int
for _, x := range []int{30, 10, 20, 10} {
	i, _ := slices.BinarySearch(s, x)
	s = slices.Insert(s, i, x)
}
fmt.Println(s)
i, found := slices.BinarySearch(s, 20)
if found {
	s = slices.Delete(s, i, i+1)
}
```

```text
[10 10 20 30]
[10 10 30] smallest: 10 largest: 30
```

**What just happened:** the slice was sorted after every single insert. Finding the place is fast, and moving the rest is the expensive part. How expensive? I measured it on 30 December 2026, on the author's machine (`go test -bench Build ./examples/d03...`):

| Random values | Insert each one in place | Copy all, sort once |
|---|---|---|
| 1,000 | 0.05 ms | 0.01 ms |
| 10,000 | 2.4 ms | 0.45 ms |
| 100,000 | 309 ms | 5.8 ms |

For 10,000 values the simple way is no problem. For 100,000 it's still possible, and at a million it isn't any more.

If you need inserts **and** ordered searches on large data, you need a balanced tree. LeetCode offers the package `gods` for this ([lesson 01](01_complexity_and_dsa_in_go.md#3-a-solution-in-leetcodes-format)). Its `treemap` has what `BTreeMap` has. This sketch isn't run here, because the course doesn't install the package:

```go sketch
import "github.com/emirpasic/gods/v2/maps/treemap"

m := treemap.New[int, string]()
m.Put(10, "ten")
key, value, ok := m.Floor(15) // 10, "ten", true
```

In an interview, say it openly: "Go has no sorted map in the standard library. I'd use a tree package here, or a sorted slice if the data is small."

## 6. Binary search on the answer

[Koko Eating Bananas](https://leetcode.com/problems/koko-eating-bananas/) (Medium): there are piles of bananas and `h` hours. Koko picks a speed, eats from one pile per hour, and wants the slowest speed that still finishes in time. No slice is sorted here. But the speeds form a row of doors: 1, 2, 3 are too slow, 4 works, and every faster speed works, too.

```go
func minEatingSpeed(piles []int, h int) int {
	fits := func(speed int) bool {
		hours := 0
		for _, p := range piles {
			hours += (p + speed - 1) / speed // rounded up
		}
		return hours <= h
	}
	return 1 + sort.Search(slices.Max(piles), func(i int) bool { return fits(i + 1) })
}
```

```text
4
30
```

**What just happened:** `fits` answers yes or no for one speed. `sort.Search` counts from 0 and speeds start at 1, so there's a shift by one inside and outside. The slowest speed that works for the piles 3, 6, 7, 11 in 8 hours is 4. With 5 piles and 5 hours, Koko must finish each pile in one hour, so it's the largest pile, 30.

The search tries about log₂(max) speeds, and each try walks through all piles: O(n · log max). For a largest pile of 10⁹ that's 30 rounds, not a billion.

You recognise these problems by their wording: "the smallest capacity that …", "the largest distance such that …", "minimize the maximum …". Then check three things:

1. Can I test **one** candidate quickly?
2. If a candidate works, do all larger ones work, too?
3. What are the smallest and the largest possible answers?

## From Python and Rust

| Task | Python | Rust | Go |
|---|---|---|---|
| lower bound | `bisect_left(a, x)` | `a.partition_point(\|&v\| v < x)` | `i, _ := slices.BinarySearch(a, x)` |
| upper bound | `bisect_right(a, x)` | `a.partition_point(\|&v\| v <= x)` | `sort.Search(len(a), func(i int) bool { return a[i] > x })` |
| is it there? | `i < len(a) and a[i] == x` | `a.binary_search(&x).is_ok()` | `_, ok := slices.BinarySearch(a, x)` |
| insert in order | `insort(a, x)` | `a.insert(i, x)` | `a = slices.Insert(a, i, x)` |
| records | `bisect_left(a, x, key=f)` | `binary_search_by_key` | `slices.BinarySearchFunc(a, x, cmp)` |
| on the answer | `bisect_left(range(n), True, key=ok)` | loop by hand | `sort.Search(n, ok)` |
| sorted map | `SortedDict` (package) | `BTreeMap` | none; `gods/v2/maps/treemap` (package) |
| floats | works | needs `total_cmp` | works; NaN counts as smaller than all others |

**The shift from Python.** `bisect_left` leaves the check "is it really there?" to you. Go returns the answer together with the position. For the right border there's no ready-made function, so remember the `sort.Search` line. Watch the direction of its question: it must be false first and then true.

**The shift from Rust.** `partition_point` takes a closure that is **true first**, `sort.Search` one that is **false first**. When you translate, turn the condition round: `v < x` becomes `a[i] >= x`. The closure gets an index, so it works without a slice. And you no longer worry about `usize`: `upper(s, x) - 1` is simply -1 if there's nothing.

## Visualize it

One search, step by step. `?` is unknown, and the border lies between "no" and "yes":

| Step | `lo` | `hi` | `mid` | 1 | 3 | 4 | 4 | 4 | 7 | 9 | Answer at `mid` |
|---|---|---|---|---|---|---|---|---|---|---|---|
| start | 0 | 7 | 3 | ? | ? | ? | ? | ? | ? | ? | 4 >= 4: yes |
| 2 | 0 | 3 | 1 | ? | ? | ? | yes | yes | yes | yes | 3 >= 4: no |
| 3 | 2 | 3 | 2 | no | no | ? | yes | yes | yes | yes | 4 >= 4: yes |
| end | 2 | 2 | | no | no | yes | yes | yes | yes | yes | border at 2 |

**Reading the table:** each question settles several places at once, because the data is sorted. The question marks shrink from both sides until none is left.

Which function do you need?

```mermaid
flowchart TD
    A{"What do you<br/>search?"} -- "a value in a<br/>sorted slice" --> B{"plain numbers or<br/>strings, ascending?"}
    B -- "yes" --> C["slices.BinarySearch"]
    B -- "records or<br/>another order" --> D["slices.BinarySearchFunc"]
    A -- "the first place where<br/>something becomes true" --> E["sort.Search"]
    A -- "the smallest number<br/>that works" --> F["sort.Search over<br/>the candidates"]
    A -- "with many inserts<br/>in between" --> G["tree package, or a heap<br/>if only the smallest counts"]
```

## Common mistakes

- **Using `s[i]` without a check.** `i` may be `len(s)`. → `if i < len(s) && s[i] == x`, or use `found`.
- **Searching data that isn't sorted.** You get a wrong answer and no error. → Sort first, and use `slices.IsSorted` in tests.
- **Sorting by one rule and searching by another.** → Use the same comparison for `SortFunc` and `BinarySearchFunc`.
- **Turning the question round in `sort.Search`.** It must be false first, true later. → Ask "is `s[i]` large enough?".
- **Writing `lo = mid`.** With `lo = 3` and `hi = 4`, `mid` is 3 again, and the loop never ends. → `lo = mid + 1`.
- **Starting with `hi = len(s) - 1` in the border version.** Then "behind the end" can't be an answer. → `hi = len(s)`.
- **Setting the range too small when searching the answer.** → Take a lower limit that may fail and an upper limit that surely works.
- **Building a large sorted slice with `slices.Insert`.** O(n²). → Append everything, sort once.
- **Calling a search on every step although the data only moves forward.** Two pointers are then O(n) in total. → Look at [lesson 02](02_slices_and_sorting_for_dsa.md) first.

## Interview corner

**Q1. What does `slices.BinarySearch` return if the value occurs several times?**

<details><summary>Answer</summary>

The earliest position of the value, and `true`. This is documented, so you can rely on it. Together with the upper bound from `sort.Search`, you get the number of copies as a difference. If the value is missing, you get the position where it would be inserted, and `false`.
</details>

**Q2. How do you find the last position of a value?**

<details><summary>Answer</summary>

Find the upper bound, the first index with a larger value, and subtract one: `sort.Search(len(s), func(i int) bool { return s[i] > x }) - 1`. Then check that the index is not negative and that `s[i] == x`. Walking to the right from the first position is O(n) if all values are equal.
</details>

**Q3. Why `mid := lo + (hi-lo)/2`?**

<details><summary>Answer</summary>

`lo + hi` can overflow if both are close to the largest integer. With a 32-bit type, that happened in real libraries. With Go's 64-bit `int` and slice indexes it can't happen, but it can if you search over candidates near `math.MaxInt`. The safe form costs nothing.
</details>

**Q4. Which condition must hold for a binary search on the answer?**

<details><summary>Answer</summary>

The test must be monotone: if a candidate works, all larger ones work as well (or all smaller ones, when you search the maximum). Then there's exactly one border. You also need a test that is fast enough, because it runs about log₂(range) times.
</details>

**Q5. Go has no sorted map. What do you do if you need one?**

<details><summary>Answer</summary>

First ask whether you really need it. If all inserts come before all searches, append and sort once. If only the smallest element matters, use a heap. For small data, a sorted slice with `slices.Insert` is fine and very fast to read. For many inserts mixed with ordered searches, use a package with a red-black tree or B-tree.
</details>

**Q6. A sorted array was rotated. How do you still search it in O(log n)?**

<details><summary>Answer</summary>

Look at the middle. At least one half is sorted, and you can tell which one by comparing `nums[lo]` with `nums[mid]`. If the target lies within the limits of the sorted half, go on there, otherwise in the other half. With equal values in the array the test can fail, and the worst case becomes O(n).
</details>

## Exercises

Open `code/exercises/d03_binary_search_and_sorted_data/exercises.go`. The functions have LeetCode's names and types. All tests fail at the start.

### Exercise 1 — where does it belong? (easy)

`searchInsert(nums, target)` returns the index of `target`, or the index where it should be inserted ([LeetCode 35](https://leetcode.com/problems/search-insert-position/), Easy). Write it once with the library and once with the loop of section 4.

<details><summary>Solution</summary>

```go
func searchInsert(nums []int, target int) int {
	i, _ := slices.BinarySearch(nums, target)
	return i
}
```
The first result means exactly what the problem asks for, in both cases.
</details>

### Exercise 2 — integer square root (easy)

`mySqrt(x)` returns the square root of `x`, rounded down, without `math.Sqrt` ([LeetCode 69](https://leetcode.com/problems/sqrtx/), Easy). Which question is "no" at first and then "yes"?

<details><summary>Solution</summary>

```go
func mySqrt(x int) int {
	// the first i whose square is too large, minus one
	return sort.Search(x+1, func(i int) bool { return i*i > x }) - 1
}
```
"The last number that works" is the same as "the first number that doesn't, minus one". If no `i` up to `x` is too large (for 0 and 1), the search returns `x+1`, and the subtraction fits again. `i*i` stays below 2⁶² for a 32-bit `x`.
</details>

### Exercise 3 — first and last (medium)

`searchRange(nums, target)` returns the first and the last index of `target`, or `[-1 -1]` ([LeetCode 34](https://leetcode.com/problems/find-first-and-last-position-of-element-in-sorted-array/), Medium).

<details><summary>Solution</summary>

```go
func searchRange(nums []int, target int) []int {
	first, found := slices.BinarySearch(nums, target)
	if !found {
		return []int{-1, -1}
	}
	end := sort.Search(len(nums), func(i int) bool { return nums[i] > target })
	return []int{first, end - 1}
}
```
Lower bound and upper bound, straight from section 2. Two searches are still O(log n).
</details>

### Exercise 4 — the smallest ship (medium)

Packages must be shipped in the given order within `days` days. `shipWithinDays(weights, days)` returns the smallest capacity that is enough ([LeetCode 1011](https://leetcode.com/problems/capacity-to-ship-packages-within-d-days/), Medium). Begin with the smallest and the largest possible answer.

<details><summary>Solution</summary>

```go
func shipWithinDays(weights []int, days int) int {
	lo, hi := 0, 0
	for _, w := range weights {
		lo = max(lo, w) // the heaviest package must fit
		hi += w         // everything on one day
	}
	fits := func(capacity int) bool {
		needed, load := 1, 0
		for _, w := range weights {
			if load+w > capacity {
				needed++
				load = 0
			}
			load += w
		}
		return needed <= days
	}
	for lo < hi {
		mid := lo + (hi-lo)/2
		if fits(mid) {
			hi = mid
		} else {
			lo = mid + 1
		}
	}
	return lo
}
```
`lo` may fail and `hi` surely works. If `lo` started at 0, a package heavier than the capacity would be loaded all the same, and `fits` would say yes too early. With a lower limit other than 0, the loop is easier to read than `sort.Search` with a shift.
</details>

### Exercise 5 — values with a time (medium)

Design a store that remembers old values ([LeetCode 981](https://leetcode.com/problems/time-based-key-value-store/), Medium). `Set` adds a value with a timestamp, and for each key the timestamps only grow. `Get(key, t)` returns the value that was valid at time `t`, or `""`.

<details><summary>Solution</summary>

```go
type entry struct {
	time  int
	value string
}

// TimeMap is LeetCode 981, Time Based Key-Value Store.
type TimeMap struct {
	log map[string][]entry // sorted by time, because timestamps only grow
}

func Constructor() TimeMap {
	return TimeMap{log: map[string][]entry{}}
}

func (m *TimeMap) Set(key string, value string, timestamp int) {
	m.log[key] = append(m.log[key], entry{timestamp, value})
}

func (m *TimeMap) Get(key string, timestamp int) string {
	entries := m.log[key]
	i := sort.Search(len(entries), func(i int) bool { return entries[i].time > timestamp })
	if i == 0 {
		return ""
	}
	return entries[i-1].value
}
```
This is the floor from section 2: the last entry that isn't later than `t`. An unknown key gives a nil slice, `sort.Search(0, …)` returns 0, and no extra case is needed. Without the map in `Constructor`, the first `Set` would panic.
</details>

### Exercise 6 — the rotated array (hard)

`nums` was sorted, and then a part of the front was moved to the end, for example `[4 5 6 7 0 1 2]`. `search(nums, target)` returns the index of `target` or -1, in O(log n) ([LeetCode 33](https://leetcode.com/problems/search-in-rotated-sorted-array/), Medium).

<details><summary>Solution</summary>

```go
func search(nums []int, target int) int {
	lo, hi := 0, len(nums)-1
	for lo <= hi {
		mid := lo + (hi-lo)/2
		if nums[mid] == target {
			return mid
		}
		if nums[lo] <= nums[mid] { // the left half is sorted
			if nums[lo] <= target && target < nums[mid] {
				hi = mid - 1
			} else {
				lo = mid + 1
			}
		} else { // the right half is sorted
			if nums[mid] < target && target <= nums[hi] {
				lo = mid + 1
			} else {
				hi = mid - 1
			}
		}
	}
	return -1
}
```
You search one exact value, so the closed form with `lo <= hi` fits. The `<=` in `nums[lo] <= nums[mid]` matters when `lo` and `mid` are the same place: `[3 1]` fails without it.
</details>

## Recap

- `slices.BinarySearch` returns the first position of the value, or the place where it belongs, and a `bool`.
- `sort.Search(n, f)` returns the first index where `f` is true. It's your upper bound and your tool for everything unusual.
- Count with two bounds. Floor and ceiling are one step away from them. Check the index before you use it.
- `BinarySearchFunc` needs the same rule that the data was sorted by.
- By hand: `lo, hi := 0, n`, `for lo < hi`, `hi = mid` or `lo = mid + 1`.
- Go has no sorted map. Sort once, keep a small sorted slice, use a heap, or take a package.
- If "works" stays true for all larger candidates, search the answer itself.

## Go deeper

- [08-dsa, lesson 06 — Binary search](../../08-dsa/06_binary_search.ipynb) — boundaries, rotated arrays and the search on the answer, with pictures and an off-by-one checklist.
- [Package sort: Search](https://pkg.go.dev/sort#Search) — the documentation contains a number-guessing game in five lines.
- [Nearly All Binary Searches and Mergesorts are Broken](https://research.google/blog/extra-extra-read-all-about-it-nearly-all-binary-searches-and-mergesorts-are-broken/) — how `(lo + hi) / 2` failed in a real library.
- [Sorted vectors in Rust](../../09-rust/05-data-structures/03_binary_search_and_sorted_vecs.md) and [BTreeMap](../../09-rust/05-data-structures/06_btreemap_and_btreeset_sorted_containers.md) — what a sorted map offers when you have one.
- [gods, package treemap](https://pkg.go.dev/github.com/emirpasic/gods/v2/maps/treemap) — the sorted map that you can import on LeetCode.
- LeetCode, in this order: [Binary Search](https://leetcode.com/problems/binary-search/) (Easy) · [First Bad Version](https://leetcode.com/problems/first-bad-version/) (Easy) · [Search a 2D Matrix](https://leetcode.com/problems/search-a-2d-matrix/) (Medium) · [Find Minimum in Rotated Sorted Array](https://leetcode.com/problems/find-minimum-in-rotated-sorted-array/) (Medium) · [Koko Eating Bananas](https://leetcode.com/problems/koko-eating-bananas/) (Medium) · [Find Peak Element](https://leetcode.com/problems/find-peak-element/) (Medium) · [Split Array Largest Sum](https://leetcode.com/problems/split-array-largest-sum/) (Hard) · [Median of Two Sorted Arrays](https://leetcode.com/problems/median-of-two-sorted-arrays/) (Hard).

**Next:** [lesson 04 — Strings and bytes for DSA](04_strings_and_bytes_for_dsa.md).
