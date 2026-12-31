package main

import (
	"errors"
	"fmt"
	"io"
	"slices"
	"strings"
	"testing"
	"testing/iotest"
)

const poem = "Rust is fast\npython is friendly\nRUST and Python\n"

// collect returns all matches as "number:text".
func collect(t *testing.T, r io.Reader, pattern string, opts SearchOptions) []string {
	t.Helper()
	var got []string
	for m, err := range Search(r, pattern, opts) {
		if err != nil {
			t.Fatal(err)
		}
		got = append(got, fmt.Sprintf("%d:%s", m.LineNo, m.Text))
	}
	return got
}

func TestSearch(t *testing.T) {
	tests := []struct {
		name, text, pattern string
		opts                SearchOptions
		want                []string
	}{
		{"plain", poem, "is", SearchOptions{}, []string{"1:Rust is fast", "2:python is friendly"}},
		{"case counts", poem, "Rust", SearchOptions{}, []string{"1:Rust is fast"}},
		{"ignore case", poem, "rust", SearchOptions{IgnoreCase: true}, []string{"1:Rust is fast", "3:RUST and Python"}},
		{"ignore case, pattern in capitals", poem, "PYTHON", SearchOptions{IgnoreCase: true}, []string{"2:python is friendly", "3:RUST and Python"}},
		{"invert", poem, "is", SearchOptions{Invert: true}, []string{"3:RUST and Python"}},
		{"umlaut", "ÄRGER\nfroh\n", "ärger", SearchOptions{IgnoreCase: true}, []string{"1:ÄRGER"}},
		{"no newline at the end", "a\nb", "b", SearchOptions{}, []string{"2:b"}},
		{"Windows line ends", "a\r\nb\r\n", "b", SearchOptions{}, []string{"2:b"}},
		{"empty lines count", "\n\nx\n", "x", SearchOptions{}, []string{"3:x"}},
		{"empty text", "", "x", SearchOptions{Invert: true}, nil},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			got := collect(t, strings.NewReader(tc.text), tc.pattern, tc.opts)
			if !slices.Equal(got, tc.want) {
				t.Errorf("Search(%q, %q, %+v)\n got %q\nwant %q", tc.text, tc.pattern, tc.opts, got, tc.want)
			}
		})
	}
}

// A match must stay correct after the search has moved on. The text is larger
// than the buffer of the scanner, otherwise the mistake would go unnoticed.
func TestSearchMatchesStayValid(t *testing.T) {
	var text strings.Builder
	for i := range 5000 {
		fmt.Fprintf(&text, "line number %d\n", i+1)
	}
	for i, got := range collect(t, strings.NewReader(text.String()), "line", SearchOptions{}) {
		if want := fmt.Sprintf("%d:line number %d", i+1, i+1); got != want {
			t.Fatalf("match %d = %q, want %q", i, got, want)
		}
	}
}

func TestSearchLongLine(t *testing.T) {
	long := strings.Repeat("x", 1<<20) + "needle"
	got := collect(t, strings.NewReader("short\n"+long+"\nend\n"), "needle", SearchOptions{})
	if len(got) != 1 || got[0] != "2:"+long {
		t.Errorf("got %d matches, want the line with 1 MB", len(got))
	}
}

// countingReader counts how many bytes were read from it.
type countingReader struct {
	r io.Reader
	n int
}

func (c *countingReader) Read(p []byte) (int, error) {
	n, err := c.r.Read(p)
	c.n += n
	return n, err
}

func TestSearchStopsReading(t *testing.T) {
	r := &countingReader{r: strings.NewReader(strings.Repeat("a line\n", 1_000_000))}
	for range Search(r, "line", SearchOptions{}) {
		break // the first match is enough
	}
	if r.n > 10_000 {
		t.Errorf("read %d bytes for the first match, want less than 10000", r.n)
	}
}

func TestSearchReadError(t *testing.T) {
	broken := errors.New("the disk is gone")
	r := io.MultiReader(strings.NewReader("one x\n"), iotest.ErrReader(broken))
	var found int
	var last error
	for _, err := range Search(r, "x", SearchOptions{}) {
		if err != nil {
			last = err
			continue
		}
		found++
	}
	if found != 1 || last != broken {
		t.Errorf("got %d matches and error %v, want 1 match and %v", found, last, broken)
	}
}

func TestCount(t *testing.T) {
	tests := []struct {
		text string
		want Counts
	}{
		{"one two\nthree\n", Counts{Lines: 2, Words: 3, Bytes: 14}},
		{"", Counts{}},
		{"héllo wörld", Counts{Lines: 1, Words: 2, Bytes: 13}},
		{"  \t \n", Counts{Lines: 1, Words: 0, Bytes: 5}},
		{"a\u00a0b", Counts{Lines: 1, Words: 2, Bytes: 4}}, // a space that forbids a line break
		{"\xff\xfe", Counts{Lines: 1, Words: 1, Bytes: 2}}, // not UTF-8
	}
	for _, tc := range tests {
		// OneByteReader splits every character, to make sure that this doesn't matter.
		got, err := Count(iotest.OneByteReader(strings.NewReader(tc.text)))
		if err != nil || got != tc.want {
			t.Errorf("Count(%q) = %+v, %v, want %+v", tc.text, got, err, tc.want)
		}
	}
}
