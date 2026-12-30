// Structs, methods and pointers: a runnable tour of the lesson.
//
//	go run ./examples/b06...
package main

import (
	"encoding/json"
	"fmt"
	"maps"
	"slices"
)

func main() {
	structs()
	pointers()
	leaving()
	methods()
	receivers()
	constructors()
	embedding()
	optional()
}

// Book is a struct with three fields.
type Book struct {
	Title string
	Pages int
	Tags  []string
}

// Point can be compared with ==, because all its fields can.
type Point struct{ X, Y int }

func structs() {
	fmt.Println("== 1. structs are values ==")
	a := Book{Title: "Dune", Pages: 412} // Tags isn't named: zero value
	b := a                               // copies all fields
	b.Pages = 100
	fmt.Printf("%+v\n%+v\n", a, b)

	a.Tags = []string{"classic"}
	c := a // copies the header of Tags, not the strings
	c.Tags[0] = "changed"
	fmt.Println(a.Tags)

	fmt.Println(Point{1, 2} == Point{X: 1, Y: 2})
}

func pointers() {
	fmt.Println("\n== 2. pointers ==")
	a := Point{1, 2}
	p := &a  // the address of a
	p.X = 10 // short for (*p).X = 10
	b := *p  // a copy of what p points to
	b.Y = 99
	fmt.Println(a, b, p == &a)

	var none *Point // the zero value of a pointer is nil
	fmt.Println(none == nil)
	defer func() { fmt.Println("panic:", recover()) }()
	//lint:ignore SA5011 the panic is what we want to see
	fmt.Println(none.X)
}

func origin() *Point {
	p := Point{0, 0}
	return &p // fine: p lives as long as somebody points to it
}

func leaving() {
	fmt.Println("\n== 3. a pointer may leave its function ==")
	p, q := origin(), origin()
	p.X = 5
	fmt.Println(*p, *q, p == q)
}

// Account is a bank account. The balance is in cents.
type Account struct {
	Owner string
	cents int
}

// Balance only reads, so a copy is good enough.
func (a Account) Balance() string {
	return fmt.Sprintf("%d.%02d", a.cents/100, a.cents%100)
}

func (a Account) depositWrong(cents int) {
	//lint:ignore SA4005 the lost change is what we want to see
	a.cents += cents // changes a copy that is thrown away
}

// Deposit changes the account that the caller has.
func (a *Account) Deposit(cents int) {
	a.cents += cents
}

// Celsius shows that any type of your own can have methods, not only structs.
type Celsius float64

// Fahrenheit converts the temperature.
func (c Celsius) Fahrenheit() float64 { return float64(c)*9/5 + 32 }

func methods() {
	fmt.Println("\n== 4. methods ==")
	acc := Account{Owner: "Ada"}
	acc.depositWrong(500)
	fmt.Println("after depositWrong:", acc.Balance())
	acc.Deposit(500) // short for (&acc).Deposit(500)
	fmt.Println("after Deposit:     ", acc.Balance())
	fmt.Println(Celsius(100).Fahrenheit())
}

func receivers() {
	fmt.Println("\n== 5. loops and maps hold copies ==")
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
}

// Tally counts words. Create it with NewTally.
type Tally struct {
	counts map[string]int
}

// NewTally returns an empty Tally that is ready to use.
func NewTally() *Tally {
	return &Tally{counts: map[string]int{}}
}

// Add counts one more word.
func (t *Tally) Add(word string) { t.counts[word]++ }

// Words returns the known words in alphabetical order.
func (t *Tally) Words() []string { return slices.Sorted(maps.Keys(t.counts)) }

func constructors() {
	fmt.Println("\n== 6. constructor functions ==")
	t := NewTally()
	t.Add("tea")
	t.Add("milk")
	t.Add("tea")
	fmt.Println(t.Words(), t.counts["tea"])

	var broken Tally // the map inside is nil
	defer func() { fmt.Println("panic:", recover()) }()
	broken.Add("tea")
}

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

func embedding() {
	fmt.Println("\n== 7. embedding ==")
	d := Dog{Animal: Animal{Name: "Rex"}, Breed: "terrier"}
	fmt.Println(d.Name, d.Animal.Name) // the same field
	fmt.Println(d.Sound(), d.Animal.Sound())
	fmt.Println(d.Introduce())

	e := Dog{Name: "Fido", Breed: "beagle"} // since Go 1.27
	fmt.Printf("%+v\n", e)
}

// Settings has a volume that may be missing.
type Settings struct {
	Theme  string `json:"theme"`
	Volume *int   `json:"volume"` // nil means "not set"
}

func optional() {
	fmt.Println("\n== 8. optional values and new(value) ==")
	for _, text := range []string{`{"theme":"dark","volume":0}`, `{"theme":"dark"}`} {
		var s Settings
		if err := json.Unmarshal([]byte(text), &s); err != nil {
			fmt.Println(err)
			return
		}
		if s.Volume == nil {
			fmt.Println("volume not set")
		} else {
			fmt.Println("volume", *s.Volume)
		}
	}
	quiet := Settings{Theme: "light", Volume: new(0)} // since Go 1.26
	out, _ := json.Marshal(quiet)
	fmt.Println(string(out))
}
