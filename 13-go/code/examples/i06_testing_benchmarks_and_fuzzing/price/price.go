// Package price turns text such as "12.50" into cents and back.
package price

import (
	"errors"
	"fmt"
	"strconv"
	"strings"
)

// ErrFormat says that a text doesn't look like 12.50.
var ErrFormat = errors.New("want a form like 12.50")

// Parse turns "12.50" into 1250 cents.
func Parse(text string) (int, error) {
	digits, negative := strings.CutPrefix(text, "-")
	whole, part, ok := strings.Cut(digits, ".")
	if !ok || len(part) != 2 {
		return 0, fmt.Errorf("price %q: %w", text, ErrFormat)
	}
	euros, err1 := strconv.ParseUint(whole, 10, 32)
	cents, err2 := strconv.ParseUint(part, 10, 32)
	if err := errors.Join(err1, err2); err != nil {
		return 0, fmt.Errorf("price %q: %w", text, err)
	}
	total := int(euros*100 + cents)
	if negative {
		total = -total
	}
	return total, nil
}

// ParseOld is the first version of Parse. It has a bug that the table test didn't find.
func ParseOld(text string) (int, error) {
	parts := strings.Split(text, ".")
	if len(parts) != 2 || len(parts[1]) != 2 {
		return 0, fmt.Errorf("price %q: %w", text, ErrFormat)
	}
	euros, err1 := strconv.Atoi(parts[0])
	cents, err2 := strconv.Atoi(parts[1])
	if err := errors.Join(err1, err2); err != nil {
		return 0, fmt.Errorf("price %q: %w", text, err)
	}
	if euros < 0 {
		cents = -cents
	}
	return euros*100 + cents, nil
}

// Format turns 1250 cents into "12.50".
func Format(cents int) string {
	sign := ""
	if cents < 0 {
		sign, cents = "-", -cents
	}
	return fmt.Sprintf("%s%d.%02d", sign, cents/100, cents%100)
}
