package main

import (
	"bytes"
	"context"
	"errors"
	"fmt"
	"io"
	"io/fs"
	"os"
	"sync"
)

var errEmptyPattern = errors.New("the search pattern must not be empty")

// GrepOptions is the parsed command line of grep.
type GrepOptions struct {
	Pattern     string
	Files       []string
	IgnoreCase  bool
	Invert      bool
	LineNumbers bool
	Count       bool
	Workers     int
}

// grep searches all files and reports whether it selected at least one line.
func grep(out io.Writer, o GrepOptions) (found bool, err error) {
	if o.Workers > 1 && len(o.Files) > 1 {
		return grepParallel(out, o)
	}
	for _, path := range o.Files {
		n, err := grepFile(out, path, o)
		if err != nil {
			return found, err
		}
		found = found || n > 0
	}
	return found, nil
}

// grepFile writes the result for one file and returns the number of selected lines.
func grepFile(out io.Writer, path string, o GrepOptions) (selected int, err error) {
	f, err := os.Open(path)
	if err != nil {
		return 0, readError(path, err)
	}
	defer f.Close()

	prefix := ""
	if len(o.Files) > 1 {
		prefix = path + ":"
	}
	for m, err := range Search(f, o.Pattern, SearchOptions{o.IgnoreCase, o.Invert}) {
		if err != nil {
			return selected, readError(path, err)
		}
		selected++
		switch {
		case o.Count:
			// the number follows after the loop
		case o.LineNumbers:
			_, err = fmt.Fprintf(out, "%s%d:%s\n", prefix, m.LineNo, m.Text)
		default:
			_, err = fmt.Fprintf(out, "%s%s\n", prefix, m.Text)
		}
		if err != nil {
			return selected, writeError(err)
		}
	}
	if o.Count {
		if _, err := fmt.Fprintf(out, "%s%d\n", prefix, selected); err != nil {
			return selected, writeError(err)
		}
	}
	return selected, nil
}

// grepParallel gives the same output as the loop in grep, but searches up to
// o.Workers files at the same time.
func grepParallel(out io.Writer, o GrepOptions) (found bool, err error) {
	type result struct {
		text     bytes.Buffer
		selected int
		err      error
	}
	ctx, cancel := context.WithCancel(context.Background())
	var wg sync.WaitGroup
	defer wg.Wait()
	defer cancel() // runs before Wait: no new file is started

	// The queue holds one channel per file, in the order of the files.
	queue := make(chan chan *result, o.Workers-1)
	wg.Go(func() {
		defer close(queue)
		for _, path := range o.Files {
			answer := make(chan *result, 1) // room for the result, so no goroutine gets stuck
			select {
			case queue <- answer: // waits while o.Workers results are open
			case <-ctx.Done():
				return
			}
			wg.Go(func() {
				var r result
				r.selected, r.err = grepFile(&r.text, path, o)
				answer <- &r
			})
		}
	})

	for answer := range queue {
		r := <-answer // the next file in order, even if a later one is ready
		if _, err := r.text.WriteTo(out); err != nil {
			return found, writeError(err)
		}
		if r.err != nil {
			return found, r.err
		}
		found = found || r.selected > 0
	}
	return found, nil
}

// wc writes the counts of every file, and the sum if there are several.
func wc(out io.Writer, files []string) error {
	var total Counts
	for _, path := range files {
		c, err := countFile(path)
		if err != nil {
			return readError(path, err)
		}
		total.Lines += c.Lines
		total.Words += c.Words
		total.Bytes += c.Bytes
		if err := writeCounts(out, c, path); err != nil {
			return err
		}
	}
	if len(files) > 1 {
		return writeCounts(out, total, "total")
	}
	return nil
}

func countFile(path string) (Counts, error) {
	f, err := os.Open(path)
	if err != nil {
		return Counts{}, err
	}
	defer f.Close()
	return Count(f)
}

func writeCounts(out io.Writer, c Counts, name string) error {
	if _, err := fmt.Fprintf(out, "%7d %7d %7d %s\n", c.Lines, c.Words, c.Bytes, name); err != nil {
		return writeError(err)
	}
	return nil
}

// readError names the file once. The errors of package os already contain
// the operation and the path, so only their inner reason is wrapped.
func readError(path string, err error) error {
	if e, ok := errors.AsType[*fs.PathError](err); ok {
		err = e.Err
	}
	return fmt.Errorf("cannot read %s: %w", path, err)
}

func writeError(err error) error {
	return fmt.Errorf("cannot write output: %w", err)
}
