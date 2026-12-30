package price

import (
	"fmt"
	"os"
	"strings"
)

// Item is one line of a receipt.
type Item struct {
	Name  string
	Cents int
}

// Receipt returns a text with one line per item and the total.
func Receipt(items []Item) string {
	var b strings.Builder
	total := 0
	for _, it := range items {
		fmt.Fprintf(&b, "%-10s%8s\n", it.Name, Format(it.Cents))
		total += it.Cents
	}
	fmt.Fprintf(&b, "%s\n%-10s%8s\n", strings.Repeat("-", 18), "total", Format(total))
	return b.String()
}

// SaveReceipt writes the receipt to a file.
func SaveReceipt(path string, items []Item) error {
	return os.WriteFile(path, []byte(Receipt(items)), 0o644)
}
