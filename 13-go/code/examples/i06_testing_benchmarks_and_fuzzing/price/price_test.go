package price

import (
	"errors"
	"strconv"
	"testing"
	"time"
)

func TestParse(t *testing.T) {
	tests := []struct {
		name string
		text string
		want int
		err  error // nil: no error expected
	}{
		{"normal", "12.50", 1250, nil},
		{"only cents", "0.07", 7, nil},
		{"negative", "-3.20", -320, nil},
		{"below zero, less than one", "-0.05", -5, nil}, // found by the fuzzer
		{"no point", "12", 0, ErrFormat},
		{"one digit", "12.5", 0, ErrFormat},
		{"letters", "ab.cd", 0, strconv.ErrSyntax},
		{"too large", "99999999999.00", 0, strconv.ErrRange},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			got, err := Parse(tc.text)
			if !errors.Is(err, tc.err) {
				t.Fatalf("Parse(%q): error %v, want %v", tc.text, err, tc.err)
			}
			if got != tc.want {
				t.Errorf("Parse(%q) = %d, want %d", tc.text, got, tc.want)
			}
		})
	}
}

// mustParse is a helper: it stops the test if the text isn't a price.
func mustParse(t *testing.T, text string) int {
	t.Helper()
	cents, err := Parse(text)
	if err != nil {
		t.Fatal(err)
	}
	return cents
}

func TestSum(t *testing.T) {
	sum := mustParse(t, "12.50") + mustParse(t, "0.50")
	if sum != 1300 {
		t.Errorf("sum = %d, want 1300", sum)
	}
}

func TestSlowThings(t *testing.T) {
	if testing.Short() {
		t.Skip("slow, left out with -short")
	}
	for _, name := range []string{"a", "b", "c"} {
		t.Run(name, func(t *testing.T) {
			t.Parallel()
			time.Sleep(200 * time.Millisecond) // stands for real work
		})
	}
}
