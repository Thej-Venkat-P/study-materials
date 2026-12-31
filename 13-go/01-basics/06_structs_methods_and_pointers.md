# Structs, methods and pointers — know when you hold a copy

**13 · Go › Basics · Lesson 06** · ~75 min · Level: Core · Prerequisites: [Control flow and functions](03_control_flow_and_functions.md), [Strings, runes and bytes](05_strings_runes_and_bytes.md), [Arrays, slices and maps](04_arrays_slices_and_maps.md), [Python classes and objects](../../01-python/02-intermediate/04_oop_classes_and_objects.ipynb), [Rust structs and methods](../../09-rust/01-basics/08_structs_and_methods.md), [Rust references and borrowing](../../09-rust/01-basics/07_references_and_borrowing.md) · updated: 2026-12-30

> **Run the example** (from `13-go/code`): `go run ./examples/b06...`
> **Check your exercises:** `go test ./exercises/b06...`, one exercise only: `go test ./exercises/b06... -run TestApply` · solutions in `code/solutions/b06_structs_methods_and_pointers/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Create, copy and compare structs, and say which fields a copy still shares.
- Use pointers with `&` and `*`, and explain how they differ from Rust references and Python names.
- Choose between a value receiver and a pointer receiver.
- Explain why `acc.Deposit(5)` compiles for a variable and doesn't for a map element.
- Write a constructor function `NewX`, and decide whether a type needs one.
- Reuse a type by embedding it, and predict where this differs from a base class.
- Mark a value as "not set" with a pointer, and fill it with `new(value)`.

## Big picture

Go has no classes. It has three separate parts: a **struct** holds data, a **method** is a function that belongs to a type, and **embedding** puts one struct into another. There's no `__init__`, no `self` keyword and no inheritance.

The question behind most bugs in this lesson is: **do I hold the thing itself, or a copy of it?** Think of a form on paper. If you hand somebody a photocopy, they can write on it as much as they like, and your form stays clean. If you tell them which drawer your form is in, their changes are in your form. In Go, plain assignment makes the photocopy. A pointer is the number of the drawer.

| After `b = a`, then a change to a field of `b` | What happens to `a`? |
|---|---|
| Python object | `a` changes too, both names mean one object |
| Rust struct | `a` was moved and can't be used any more (or was copied, if the type is `Copy`) |
| Go struct | nothing, `b` is a copy |
| Go pointer to a struct | `a` changes too |

## 1. Structs are values

```go
type Book struct {
	Title string
	Pages int
	Tags  []string
}
```

```go
a := Book{Title: "Dune", Pages: 412} // Tags isn't named: zero value
b := a                               // copies all fields
b.Pages = 100
fmt.Printf("%+v\n%+v\n", a, b)

a.Tags = []string{"classic"}
c := a // copies the header of Tags, not the strings
c.Tags[0] = "changed"
fmt.Println(a.Tags)

fmt.Println(Point{1, 2} == Point{X: 1, Y: 2})
```

```text
{Title:Dune Pages:412 Tags:[]}
{Title:Dune Pages:100 Tags:[]}
[changed]
true
```

**What just happened:**

- A field that you leave out gets its zero value. Rust would refuse the literal, Go doesn't warn you.
- `b := a` copied every field, so `a` kept its 412 pages.
- The copy is **shallow**. `Tags` is a slice, and copying it copies only the header. `a` and `c` share the strings behind it, exactly as in [lesson 04](04_arrays_slices_and_maps.md). The same goes for maps and pointers inside a struct.
- `==` compares field by field. `Point` has two `int` fields, so it works.

If one field can't be compared, the struct can't either:

```console
invalid operation: a == b (struct containing []string cannot be compared)
```

`Point{1, 2}` without field names is legal, but every field must be there and in order. Use it for tiny types only. With names, the code still compiles when somebody adds a field.

`%+v` prints the field names, `%v` only the values.

## 2. Pointers

`&a` gives the address of `a`. `*p` is the value that `p` points to. The type is written `*Point`.

```go
a := Point{1, 2}
p := &a  // the address of a
p.X = 10 // short for (*p).X = 10
b := *p  // a copy of what p points to
b.Y = 99
fmt.Println(a, b, p == &a)
```

```text
{10 2} {10 99} true
```

```mermaid
flowchart LR
    P["p<br/>type *Point"] -->|"points to"| A["a<br/>X = 10, Y = 2"]
    A -. "b := *p copies" .-> B["b<br/>X = 10, Y = 99"]
```

**What just happened:** `p.X = 10` changed `a`, because `p` holds the address of `a`. For fields you don't need to write the star. `b := *p` made a copy, so the 99 stayed in `b`. `==` on two pointers asks whether they point to the same variable, like `is` in Python.

The zero value of a pointer is `nil`. Using it stops the program:

```go
var none *Point // the zero value of a pointer is nil
fmt.Println(none == nil)
```

```text
true
panic: runtime error: invalid memory address or nil pointer dereference
```

The second line comes from reading `none.X`. This is Go's version of Python's `AttributeError: 'NoneType' object has no attribute 'X'`. (The example catches the panic so that it can go on. [Lesson 08](08_errors_defer_and_panic.md) shows how.)

There's no pointer arithmetic as in C. `p++` doesn't compile:

```console
invalid operation: p++ (non-numeric type *Point)
```

## 3. A pointer may leave its function

```go
func origin() *Point {
	p := Point{0, 0}
	return &p // fine: p lives as long as somebody points to it
}
```

```go
p, q := origin(), origin()
p.X = 5
fmt.Println(*p, *q, p == q)
```

```text
{5 0} {0 0} false
```

**What just happened:** each call created its own `p`, and both live on after the function has returned. In C this would be a serious bug. In Rust it doesn't compile:

```console
error[E0515]: cannot return reference to local variable `p`
 --> r2.rs:4:5
  |
4 |     &p
  |     ^^ returns a reference to data owned by the current function
```

The Go compiler sees that the address leaves the function and puts `p` on the heap instead of the stack. The garbage collector frees it when nobody points to it any more. This decision is called **escape analysis**, and [Memory layout and performance](../03-advanced/02_memory_layout_and_performance.md) measures what it costs.

`&Point{0, 0}` creates the struct and takes its address in one step. You'll see this form most often.

## 4. Methods

A method is a function with a **receiver** in front of its name. The receiver is Go's `self`, but you choose its name (one or two letters) and its type.

```go
// Balance only reads, so a copy is good enough.
func (a Account) Balance() string {
	return fmt.Sprintf("%d.%02d", a.cents/100, a.cents%100)
}

func (a Account) depositWrong(cents int) {
	// ...
	a.cents += cents // changes a copy that is thrown away
}

// Deposit changes the account that the caller has.
func (a *Account) Deposit(cents int) {
	a.cents += cents
}
```

```go
acc := Account{Owner: "Ada"}
acc.depositWrong(500)
fmt.Println("after depositWrong:", acc.Balance())
acc.Deposit(500) // short for (&acc).Deposit(500)
fmt.Println("after Deposit:     ", acc.Balance())
```

```text
after depositWrong: 0.00
after Deposit:      5.00
```

**What just happened:** the receiver is an ordinary parameter, and Go passes parameters by value. `depositWrong` got a copy of the account and changed that. `Deposit` got the address. The two differ by one star, and the compiler accepts both. `go vet` says nothing either, but `staticcheck` finds the lost change:

```console
main.go:6:2: ineffective assignment to field Account.cents (SA4005)
```

Methods aren't only for structs. Any type that you define in your package can have them:

```go
type Celsius float64

// Fahrenheit converts the temperature.
func (c Celsius) Fahrenheit() float64 { return float64(c)*9/5 + 32 }
```

You can't add methods to a type of another package or to `int` itself: `cannot define new methods on non-local type int`.

## 5. Which receiver?

| Use a pointer receiver `(a *Account)` if … | Use a value receiver `(p Point)` if … |
|---|---|
| the method changes the receiver | the type is small and works like a number: a point, a time, an amount |
| the struct is large, and copies would cost time | the type is a map or a function, or a slice that the method doesn't lengthen |
| the struct contains a `sync.Mutex` or something else that must not be copied | nothing ever changes it after creation |
| any other method of the type needs a pointer | |

**Don't mix.** If one method needs a pointer receiver, give all methods of the type a pointer receiver. `Account` mixes both here only to show you the difference. If you're in doubt, take the pointer.

`acc.Deposit(500)` worked although `acc` isn't a pointer, because Go wrote `&acc` for you. It can do that only if there's a variable whose address it can take. A value that was just created or that lies in a map has no address:

```console
cannot call pointer method Deposit on Account
```

You get this message for `Account{}.Deposit(5)` and for `bank["ada"].Deposit(5)` with a `map[string]Account`. Store pointers in the map instead. The other place to be careful is a loop:

```go
team := []Account{{Owner: "Ada"}, {Owner: "Bob"}}
for _, acc := range team {
	acc.Deposit(100) // acc is a copy
}
fmt.Println(team)
for i := range team {
	team[i].Deposit(100) // the account in the slice
}
fmt.Println(team)

bank := map[string]*Account{"ada": {Owner: "Ada"}}
bank["ada"].Deposit(100) // the map holds a pointer
fmt.Println(bank["ada"].Balance())
```

```text
[{Ada 0} {Bob 0}]
[{Ada 100} {Bob 100}]
1.00
```

**What just happened:** in the first loop, `acc` is a variable of its own. The deposit reached the copy, and the compiler had no reason to complain. `team[i]` is the place in the slice, and it has an address.

The language has a name for "the methods that belong to a type": the **method set**.

| Type | Methods in its method set |
|---|---|
| `Account` | only those with receiver `Account` |
| `*Account` | those with receiver `Account` and those with `*Account` |

For calls, the automatic `&` hides the difference most of the time. For interfaces it doesn't, and [lesson 07](07_interfaces.md) comes back to this table.

## 6. Constructor functions

Go has no constructors. By convention, a function `NewX` does the job:

```go
// Tally counts words. Create it with NewTally.
type Tally struct {
	counts map[string]int
}

// NewTally returns an empty Tally that is ready to use.
func NewTally() *Tally {
	return &Tally{counts: map[string]int{}}
}
```

```go
var broken Tally // the map inside is nil
defer func() { fmt.Println("panic:", recover()) }()
broken.Add("tea")
```

```text
[milk tea] 2
panic: assignment to entry in nil map
```

**What just happened:** the `Tally` from `NewTally` counted without trouble. `var broken Tally` skipped the function, and nobody can forbid that. Its map is nil, and writing to a nil map panics.

A type is nicer to use if its **zero value works**, because then nobody can forget the constructor. `strings.Builder`, `bytes.Buffer` and `sync.Mutex` are built like this: declare a variable and start. Write a `NewX` if the type needs a map, a channel, a file or a check of its arguments. If something can go wrong, return `(*X, error)`.

Fields that start with a small letter, like `counts`, are visible only inside their package. [Lesson 09](09_packages_modules_and_tooling.md) explains this rule.

## 7. Embedding instead of inheritance

Write a type into a struct without a field name, and its fields and methods can be used directly on the outer struct. They're called **promoted**.

```go
// Animal is a type that others embed.
type Animal struct{ Name string }

// Sound is what the animal says.
func (a Animal) Sound() string { return "..." }

// Introduce calls Sound.
func (a Animal) Introduce() string { return a.Name + " says " + a.Sound() }

// Dog has an Animal inside. It isn't an Animal.
type Dog struct {
	Animal // embedded: a type without a field name
	Breed  string
}

// Sound hides the Sound of the Animal inside.
func (d Dog) Sound() string { return "woof" }
```

```go
d := Dog{Animal: Animal{Name: "Rex"}, Breed: "terrier"}
fmt.Println(d.Name, d.Animal.Name) // the same field
fmt.Println(d.Sound(), d.Animal.Sound())
fmt.Println(d.Introduce())
```

```text
Rex Rex
woof ...
Rex says ...
```

**What just happened:** the last line is the important one. The same program with Python classes prints `Rex says woof`. In Go, `d.Introduce()` is short for `d.Animal.Introduce()`. That method receives an `Animal`, and an `Animal` doesn't know that it sits inside a dog. So `a.Sound()` is always the animal's own method. In other words: you can hide a method of the inner type, but you can't **override** it.

A `Dog` isn't an `Animal` for the type checker either:

```console
cannot use d (variable of struct type Dog) as Animal value in argument to feed
```

If a function should accept dogs and cats, let it ask for an **interface** ([lesson 07](07_interfaces.md)). Use embedding to save yourself from writing `func (d Dog) Name() …` for every method that you only want to pass on.

Since Go 1.27 you can set a promoted field directly in the literal:

```go
e := Dog{Name: "Fido", Breed: "beagle"} // since Go 1.27
fmt.Printf("%+v\n", e)
```

```text
{Animal:{Name:Fido} Breed:beagle}
```

With an older `go` line in `go.mod`, the compiler refuses: `use of promoted field A.Name in struct literal of type B requires go1.27 or later`.

## 8. Optional values and `new(value)`

An `int` can't say "nobody told me". Its zero value is 0, and 0 may be a real answer. A pointer has one more state, `nil`:

```go
type Settings struct {
	Theme  string `json:"theme"`
	Volume *int   `json:"volume"` // nil means "not set"
}
```

The example decodes `{"theme":"dark","volume":0}` and then `{"theme":"dark"}`:

```text
volume 0
volume not set
{"theme":"light","volume":0}
```

The third line comes from a struct built in Go:

```go
quiet := Settings{Theme: "light", Volume: new(0)} // since Go 1.26
```

**What just happened:** with the field missing in the JSON text, `Volume` stayed `nil`. With `0` in the text, it points to a zero. This is the job that `None` does in Python and `Option<i32>` in Rust. The difference to Rust: nothing forces you to check. If you write `*s.Volume` without the test for nil, the program panics.

`&0` isn't allowed, because a constant has no address. Before Go 1.26 you needed a helper variable (`v := 0`, then `&v`). **Since Go 1.26, `new` accepts a value**: `new(0)` creates an `int` variable, sets it to 0 and returns its address. With a type, as in `new(int)`, it does what it always did and starts at the zero value. For structs, write `&T{…}`.

## From Python and Rust

| Question | Python | Rust | Go |
|---|---|---|---|
| Define data | `class` or `@dataclass` | `struct` | `type T struct {…}` |
| Methods live | inside the class | in an `impl` block | anywhere in the package, with a receiver |
| Method that reads | `def f(self)` | `fn f(&self)` | `func (t T) f()` or `func (t *T) f()` |
| Method that changes | `def f(self)` | `fn f(&mut self)` | `func (t *T) f()` |
| Constructor | `__init__` | `T::new(…)`, a convention | `NewT(…)`, a convention |
| Assignment `b = a` | second name for one object | move, or copy for `Copy` types | copy |
| Missing field in a literal | `TypeError` | compile error | zero value |
| Compare contents | `__eq__` | `#[derive(PartialEq)]` | `==`, if all fields allow it |
| No value | `None` | `Option<T>` | nil pointer, or a second result `ok` |
| Reuse a type | inheritance | a field, plus traits | embedding |

Go's pointer lies between the other two:

| | Python name | Rust reference | Go pointer |
|---|---|---|---|
| Can it be "nothing"? | yes, `None` | no | yes, `nil` |
| Can two of them change the same value? | yes | no, only one `&mut` at a time | yes |
| May it outlive the function? | yes | only with a fitting lifetime | yes |
| Arithmetic? | no | no | no |
| Is it written in the code? | no | `&x`, `&mut x`, `*r` | `&x`, `*p` |

**The shift from Python.** In Python every name is a reference, and you make a copy on purpose. In Go every assignment is a copy, and you make a reference on purpose. When a change gets lost, look for a missing `*` in the receiver or for a loop variable. And think of an embedded type as a field with shortcuts. It isn't a parent class.

**The shift from Rust.** `&self` and `&mut self` tell you whether a method changes something. `*T` says only "I get the address", and the method may read or write. No borrow checker looks at who else holds the same pointer. In return you never fight with lifetimes: return pointers, store them in maps, build a doubly linked list. The price is nil pointers and unplanned sharing, and only your tests will find them.

## Visualize it

The table from section 5 as a path of questions:

```mermaid
flowchart TD
    A["new method on type T"] --> B{"does it change<br/>the receiver?"}
    B -- "yes" --> P["pointer receiver<br/>func (t *T)"]
    B -- "no" --> C{"does another method of T<br/>have a pointer receiver?"}
    C -- "yes" --> P
    C -- "no" --> D{"is T large, or does it<br/>contain a mutex?"}
    D -- "yes" --> P
    D -- "no" --> V["value receiver<br/>func (t T)"]
```

**Reading the diagram:** three of the four ways end at the pointer. That fits real Go code: most structs with methods use pointer receivers throughout. Value receivers are for small types that behave like numbers. `time.Time` is the best known example in the standard library.

## Common mistakes

- **Changing a value receiver.** The change is lost without a message. → Use `(t *T)`, and let `staticcheck` look at your code.
- **Changing the loop variable.** `for _, acc := range team` gives you copies. → Write `team[i]`, or store pointers.
- **Believing that a copied struct is independent.** Slices, maps and pointers inside are still shared. → Write a `Clone` method that copies them with `slices.Clone` and `maps.Clone`.
- **Copying a struct with a mutex.** Each copy has its own lock, and nothing is protected. `go vet` reports it: `Add passes lock by value: example.com/e06/lock.Hits contains sync.Mutex`. → Pointer receivers for the whole type.
- **Using a pointer without thinking of nil.** A `map[string]*Account` returns nil for an unknown key, and the next line panics. → Check with comma ok.
- **Treating embedding as inheritance.** The inner methods never call the outer ones. → Use an interface, or pass a function in.
- **Using pointers everywhere "because they're faster".** Copying a few words is cheap, and pointers can force values onto the heap. → Start with what the method needs.
- **Forgetting that the zero value exists.** Users can always write `var t Tally`. → Make the zero value work, or say in the comment that `NewTally` is required.

## Interview corner

**Q1. When do you use a pointer receiver, and when a value receiver?**

<details><summary>Answer</summary>

A pointer receiver if the method changes the receiver, if the struct is large, or if it contains something that must not be copied, such as a mutex. A value receiver for small types that behave like plain values, such as `time.Time`. Keep it the same for all methods of a type: if one needs a pointer, all get one. In doubt, use the pointer.
</details>

**Q2. Is Go "pass by reference" for pointers, slices and maps?**

<details><summary>Answer</summary>

No, Go always passes by value. For a pointer, the value is an address. For a slice it is the header, for a map a pointer to the table. The function gets a copy of that small value and can reach the same data through it. That's why it can change elements, but can't make the caller's variable point to something else.
</details>

**Q3. Is it safe to return the address of a local variable?**

<details><summary>Answer</summary>

Yes. The compiler notices that the address leaves the function and allocates the variable on the heap (escape analysis). The garbage collector frees it when no pointer to it is left. The cost is a heap allocation, which matters only in hot code.
</details>

**Q4. How does embedding differ from inheritance?**

<details><summary>Answer</summary>

Embedding is a field whose fields and methods can be called without naming it. The outer type isn't a subtype of the inner one, so you can't pass a `Dog` where an `Animal` is expected. And there's no overriding: a method of the inner type always calls the inner type's methods, even if the outer type has one with the same name. For "accept different types" Go uses interfaces.
</details>

**Q5. Why doesn't `m["x"].Count++` compile for a `map[string]Item`?**

<details><summary>Answer</summary>

A map element has no address, because the table may move its elements when it grows. So you can't assign to one of its fields and can't call a pointer method on it. Either read the struct, change it and store it again, or use a `map[string]*Item`.
</details>

**Q6. When can you compare two structs with `==`?**

<details><summary>Answer</summary>

If all fields can be compared. Slices, maps and functions can't, so a struct with such a field gives a compile error. Pointers inside are compared by address, not by content. Comparable structs can also be map keys, which is handy for grid coordinates.
</details>

**Q7. What does `new` do, and what changed in Go 1.26?**

<details><summary>Answer</summary>

`new(T)` creates a variable of type `T` with its zero value and returns its address. Since Go 1.26 the argument may also be an expression: `new(42)` returns an `*int` that points to 42. This is useful for optional fields, for example in JSON structs. For structs, `&T{…}` is usual.
</details>

## Exercises

Open `code/exercises/b06_structs_methods_and_pointers/exercises.go`. All tests fail at the start.

### Exercise 1 — a rectangle (easy)

Write `Area` and `Scale` for `Rect`. `Scale(2)` doubles both sides of the rectangle that the caller has. One receiver in the file is wrong. (`TestRect`)

<details><summary>Solution</summary>

```go
func (r *Rect) Area() float64 {
	return r.W * r.H
}

// Scale multiplies both sides by f.
func (r *Rect) Scale(f float64) {
	r.W *= f
	r.H *= f
}
```
`Scale` changes the receiver, so it needs a pointer. `Area` would work with a value, but the methods of one type should all have the same kind of receiver.
</details>

### Exercise 2 — repair the raise (easy)

`Raise(team, amount)` should add `amount` to every salary. The code compiles, and nobody gets any money. (`TestRaise`)

<details><summary>Solution</summary>

```go
func Raise(team []Employee, amount int) {
	for i := range team {
		team[i].Salary += amount
	}
}
```
The loop variable `e` was a copy of each employee. The function doesn't have to return the slice: it changes values behind the header, not the length.
</details>

### Exercise 3 — apply a patch (medium)

A web client sends only the fields that should change. In `Patch`, nil means "leave it as it is". So a new age of 0 is a change, and a missing age isn't. Return the changed copy. (`TestApply`)

<details><summary>Solution</summary>

```go
func Apply(p Profile, patch Patch) Profile {
	if patch.Name != nil {
		p.Name = *patch.Name
	}
	if patch.Age != nil {
		p.Age = *patch.Age
	}
	return p
}
```
`p` is already a copy, so you can change it freely. The tests build their patches with `new("Grace")` and `new(0)`.
</details>

### Exercise 4 — an inventory with a real copy (medium)

Write `NewInventory`, `Add`, `Count` and `Clone`. A change to the clone must not reach the original. (`TestInventory`)

<details><summary>Solution</summary>

```go
func NewInventory() *Inventory {
	return &Inventory{stock: map[string]int{}}
}
// ...
func (inv *Inventory) Add(item string, n int) {
	inv.stock[item] += n
}
// ...
func (inv *Inventory) Count(item string) int {
	return inv.stock[item]
}
// ...
func (inv *Inventory) Clone() *Inventory {
	return &Inventory{stock: maps.Clone(inv.stock)}
}
```
`c := *inv; return &c` isn't enough. It creates a new struct, but both structs then hold the same map.
</details>

### Exercise 5 — a linked list (medium)

`Len` counts the nodes and must work for an empty list, which is `nil`. `Reverse` turns the arrows around without creating nodes. (`TestList`, `TestReverseReusesNodes`)

<details><summary>Solution</summary>

```go
func (n *Node) Len() int {
	count := 0
	for ; n != nil; n = n.Next {
		count++
	}
	return count
}

// Reverse turns the list around without creating new nodes and returns the new first node.
func Reverse(head *Node) *Node {
	var done *Node // the part that is already reversed
	for head != nil {
		next := head.Next
		head.Next = done
		done = head
		head = next
	}
	return done
}
```
You may call a method on a nil pointer: the receiver is a parameter, and nil is a legal value for it. Only reading `n.Next` or `n.Val` would panic. In Rust the same loop needs `Option<Box<Node>>` and `take()`.
</details>

### Exercise 6 — the store that counts too little (hard)

`CountingStore` embeds `Store` and counts writes in its own `Put`. After `PutAll` with two values the counter hasn't moved. Explain why, then repair it without changing `Store`. What would the same classes do in Python? (`TestCountingStore`)

<details><summary>Solution</summary>

```go
// PutAll saves several values and counts each of them.
func (c *CountingStore) PutAll(values map[string]string) {
	for k, v := range values {
		c.Put(k, v)
	}
}
```
`c.PutAll` was the promoted method of `Store`. Inside it, `s` is a `*Store`, so `s.Put` is always the `Put` of the store. In Python, `self.put` would find the method of the subclass, and the original code would count correctly. The price there is that a base class can break its subclasses by changing which of its own methods it calls.
</details>

## Recap

- Assigning or passing a struct copies all its fields. Slices, maps and pointers inside are still shared.
- `&x` takes an address, `*p` follows it, and `p.Field` needs no star. The zero value is `nil`, and using it panics.
- You may return the address of a local variable. The compiler moves it to the heap.
- Methods that change something need a pointer receiver. Use one kind of receiver for the whole type.
- `T` has the methods with receiver `T`. `*T` has those of `T` and of `*T`.
- `NewX` is a convention. A zero value that works is better.
- Embedding promotes fields and methods. It creates no subtype and no overriding.
- A pointer field can say "not set". Since Go 1.26, `new(0)` fills it in one step.

## Go deeper

- [A Tour of Go: Methods and interfaces](https://go.dev/tour/methods/1) — short interactive pages on receivers.
- [Go FAQ: Should I define methods on values or pointers?](https://go.dev/doc/faq#methods_on_values_or_pointers) — the reasons from the Go team.
- [Go Code Review Comments: Receiver Type](https://go.dev/wiki/CodeReviewComments#receiver-type) — the list of rules that reviewers use.
- [Effective Go: Embedding](https://go.dev/doc/effective_go#embedding) — with examples from the standard library.
- [Specification: Method sets](https://go.dev/ref/spec#Method_sets) and [struct types](https://go.dev/ref/spec#Struct_types) — the exact rules, also for embedded pointers.
- [Go 1.26 release notes](https://go.dev/doc/go1.26#language) — `new` with a value.
- LeetCode, in this order: [Reverse Linked List](https://leetcode.com/problems/reverse-linked-list/) (Easy) · [Design Parking System](https://leetcode.com/problems/design-parking-system/) (Easy) · [Min Stack](https://leetcode.com/problems/min-stack/) (Medium) · [Design Linked List](https://leetcode.com/problems/design-linked-list/) (Medium).

**Next:** [lesson 07 — Interfaces](07_interfaces.md).
