// Package sales reads the sales of a shop and prints totals.
package sales

import (
	"bufio"
	"errors"
	"fmt"
	"io"
	"maps"
	"slices"
	"strconv"
	"strings"
)

// Sale is one line of the input.
type Sale struct {
	Product string
	Count   int
	Cents   int // price of one piece
}

// Read reads lines of the form "tea,3,450".
func Read(r io.Reader) ([]Sale, error) {
	var sales []Sale
	sc := bufio.NewScanner(r)
	for line := 1; sc.Scan(); line++ {
		s, err := parse(sc.Text())
		if err != nil {
			return nil, fmt.Errorf("line %d: %w", line, err)
		}
		sales = append(sales, s)
	}
	return sales, sc.Err()
}

func parse(line string) (Sale, error) {
	parts := strings.Split(line, ",")
	if len(parts) != 3 {
		return Sale{}, fmt.Errorf("%d fields, want 3", len(parts))
	}
	count, err1 := strconv.Atoi(parts[1])
	cents, err2 := strconv.Atoi(parts[2])
	if err := errors.Join(err1, err2); err != nil {
		return Sale{}, err
	}
	return Sale{Product: parts[0], Count: count, Cents: cents}, nil
}

// Report prints totals. The zero value prints all products without a title.
type Report struct {
	Title   string
	MaxRows int // 0 means all
}

// Write writes one line per product, in alphabetical order.
func (r Report) Write(w io.Writer, sales []Sale) error {
	totals := map[string]int{}
	for _, s := range sales {
		totals[s.Product] += s.Count * s.Cents
	}
	products := slices.Sorted(maps.Keys(totals))
	if r.MaxRows > 0 {
		products = products[:min(r.MaxRows, len(products))]
	}

	out := bufio.NewWriter(w) // remembers the first error until Flush
	if r.Title != "" {
		fmt.Fprintln(out, r.Title)
	}
	for _, p := range products {
		fmt.Fprintf(out, "%-8s%6.2f\n", p, float64(totals[p])/100)
	}
	return out.Flush()
}
