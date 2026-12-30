// Idiomatic Go and project layout: small examples and one refactoring, before and after.
//
//	go run ./examples/i09...
package main

import (
	"bytes"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"sync"

	"example.com/studygo/examples/i09_idiomatic_go_and_project_layout/reportutils"
	"example.com/studygo/examples/i09_idiomatic_go_and_project_layout/sales"
)

func main() {
	leftEdge()
	zeroValues()
	smallInterface()
	settings()
	if err := refactoring(); err != nil {
		fmt.Fprintln(os.Stderr, "error:", err)
		os.Exit(1)
	}
}

func ticketNested(age int, member bool) (int, error) {
	if age >= 0 {
		if age >= 6 {
			if member {
				return 400, nil
			} else {
				return 800, nil
			}
		} else {
			return 0, nil
		}
	} else {
		return 0, fmt.Errorf("age %d is negative", age)
	}
}

func ticket(age int, member bool) (int, error) {
	if age < 0 {
		return 0, fmt.Errorf("age %d is negative", age)
	}
	if age < 6 {
		return 0, nil
	}
	if member {
		return 400, nil
	}
	return 800, nil
}

func leftEdge() {
	fmt.Println("== 1. the normal path on the left ==")
	same := true
	for age := -1; age < 10; age++ {
		for _, member := range []bool{true, false} {
			a, err1 := ticketNested(age, member)
			b, err2 := ticket(age, member)
			same = same && a == b && (err1 == nil) == (err2 == nil)
		}
	}
	fmt.Println("both functions agree:", same)
}

// Tally counts words. The zero value is ready to use.
type Tally struct {
	mu     sync.Mutex
	counts map[string]int
}

// Add counts one word.
func (t *Tally) Add(word string) {
	t.mu.Lock()
	defer t.mu.Unlock()
	if t.counts == nil {
		t.counts = map[string]int{}
	}
	t.counts[word]++
}

// Count says how often a word was added.
func (t *Tally) Count(word string) int {
	t.mu.Lock()
	defer t.mu.Unlock()
	return t.counts[word] // reading a nil map is fine
}

func zeroValues() {
	fmt.Println("\n== 2. useful zero values ==")
	var t Tally // no constructor
	fmt.Println(t.Count("tea"))
	t.Add("tea")
	fmt.Println(t.Count("tea"))
}

const input = "tea,3,450\nmilk,2,120\ntea,1,450\n"

func refactoring() error {
	fmt.Println("\n== 5. before and after ==")
	dir, err := os.MkdirTemp("", "i09-")
	if err != nil {
		return err
	}
	defer os.RemoveAll(dir)
	path := filepath.Join(dir, "sales.csv")
	if err := os.WriteFile(path, []byte(input), 0o644); err != nil {
		return err
	}
	before, err := reportutils.NewReportManager(path, "Week 53", 0).GenerateReport()
	if err != nil {
		return err
	}

	all, err := sales.Read(strings.NewReader(input))
	if err != nil {
		return err
	}
	var after bytes.Buffer
	if err := (sales.Report{Title: "Week 53"}).Write(&after, all); err != nil {
		return err
	}
	fmt.Print(after.String())
	fmt.Println("same text:", before == after.String())

	broken := "tea,3,450\nmilk;2;120\n" // a wrong separator
	if err := os.WriteFile(path, []byte(broken), 0o644); err != nil {
		return err
	}
	before, err = reportutils.NewReportManager(path, "", 0).GenerateReport()
	fmt.Printf("before: %q %v\n", before, err)
	_, err = sales.Read(strings.NewReader(broken))
	fmt.Println("after: ", err)
	return nil
}
