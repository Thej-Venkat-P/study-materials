package main

import (
	"bufio"
	"bytes"
	"io"
	"iter"
	"math"
	"unicode"
)

// SearchOptions decide which lines Search selects.
type SearchOptions struct {
	IgnoreCase bool
	Invert     bool // select the lines without the pattern
}

// Match is one selected line.
type Match struct {
	LineNo int    // starts at 1
	Text   string // without the line end
}

// Search reads r line by line and yields the lines that contain pattern.
// If reading fails, the last pair holds the error.
func Search(r io.Reader, pattern string, opts SearchOptions) iter.Seq2[Match, error] {
	return func(yield func(Match, error) bool) {
		needle := []byte(pattern)
		if opts.IgnoreCase {
			needle = bytes.ToLower(needle)
		}
		sc := bufio.NewScanner(r)
		sc.Buffer(nil, math.MaxInt) // no limit for the length of a line
		for n := 1; sc.Scan(); n++ {
			line := sc.Bytes() // valid only until the next Scan
			hay := line
			if opts.IgnoreCase {
				hay = bytes.ToLower(line)
			}
			if bytes.Contains(hay, needle) == opts.Invert {
				continue
			}
			if !yield(Match{n, string(line)}, nil) { // the conversion copies the line
				return
			}
		}
		if err := sc.Err(); err != nil {
			yield(Match{}, err)
		}
	}
}

// Counts holds the numbers of wc.
type Counts struct {
	Lines, Words, Bytes int
}

// Count reads r to the end and counts. A last line without a line end counts too.
func Count(r io.Reader) (Counts, error) {
	var c Counts
	br := bufio.NewReader(r)
	inWord := false
	last := '\n'
	for {
		char, size, err := br.ReadRune()
		if err == io.EOF {
			if last != '\n' {
				c.Lines++
			}
			return c, nil
		}
		if err != nil {
			return c, err
		}
		c.Bytes += size
		if char == '\n' {
			c.Lines++
		}
		space := unicode.IsSpace(char)
		if !space && !inWord {
			c.Words++
		}
		inWord = !space
		last = char
	}
}
