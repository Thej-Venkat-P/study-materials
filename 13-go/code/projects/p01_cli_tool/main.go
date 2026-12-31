// Command grep_lite finds lines that contain a text, and counts lines, words and bytes.
//
//	go run ./projects/p01_cli_tool grep -i -n rust ./projects/p01_cli_tool/testdata/poem.txt
//	go run ./projects/p01_cli_tool wc ./projects/p01_cli_tool/testdata/poem.txt
//
// It has the options and the output of the Rust project grep_lite, plus -workers.
package main

import (
	"bufio"
	"errors"
	"flag"
	"fmt"
	"io"
	"os"
)

const usage = `A tiny grep and word counter

Usage:
  grep_lite grep [OPTIONS] PATTERN FILE...   print the lines that contain PATTERN
  grep_lite wc FILE...                       count lines, words and bytes

Options of grep:
  -i, --ignore-case    ignore upper/lower case
  -n, --line-numbers   print the line number before each line
  -c, --count          print only the number of selected lines per file
  -v, --invert         select the lines that do NOT contain PATTERN
  -w, --workers N      search up to N files at the same time (default 1)

Exit code: 0 found (or wc ran), 1 nothing found, 2 error.
`

func main() {
	os.Exit(run(os.Args[1:], os.Stdout, os.Stderr))
}

// run is the whole program without its surroundings. It returns the exit code.
func run(args []string, stdout, stderr io.Writer) int {
	out := bufio.NewWriter(stdout)
	code, err := dispatch(args, out)
	// Flush also after an error: the results of the files before it are still good.
	if flushErr := out.Flush(); err == nil && flushErr != nil {
		err = fmt.Errorf("cannot write output: %w", flushErr)
	}
	if err != nil {
		fmt.Fprintln(stderr, "error:", err)
		if _, ok := errors.AsType[usageError](err); ok {
			fmt.Fprint(stderr, "\n", usage)
		}
		return 2
	}
	return code
}

// usageError is a mistake in the command line, so the help text follows it.
type usageError string

func (e usageError) Error() string { return string(e) }

func dispatch(args []string, out io.Writer) (code int, err error) {
	if len(args) == 0 {
		return 0, usageError("a command is missing")
	}
	switch command, rest := args[0], args[1:]; command {
	case "grep":
		opts, err := parseGrep(rest)
		if errors.Is(err, flag.ErrHelp) {
			return 0, printUsage(out)
		}
		if err != nil {
			return 0, err
		}
		found, err := grep(out, opts)
		if err != nil || found {
			return 0, err
		}
		return 1, nil
	case "wc":
		if len(rest) == 0 {
			return 0, usageError("wc needs at least one FILE")
		}
		return 0, wc(out, rest)
	case "help", "-h", "-help", "--help":
		return 0, printUsage(out)
	default:
		return 0, usageError(fmt.Sprintf("unknown command %q", command))
	}
}

func printUsage(out io.Writer) error {
	_, err := io.WriteString(out, usage)
	return err
}

// parseGrep turns the words after "grep" into options.
func parseGrep(args []string) (GrepOptions, error) {
	var o GrepOptions
	fs := flag.NewFlagSet("grep", flag.ContinueOnError)
	fs.SetOutput(io.Discard) // run prints the error and the help text
	for _, name := range []string{"i", "ignore-case"} {
		fs.BoolVar(&o.IgnoreCase, name, false, "")
	}
	for _, name := range []string{"n", "line-numbers"} {
		fs.BoolVar(&o.LineNumbers, name, false, "")
	}
	for _, name := range []string{"c", "count"} {
		fs.BoolVar(&o.Count, name, false, "")
	}
	for _, name := range []string{"v", "invert"} {
		fs.BoolVar(&o.Invert, name, false, "")
	}
	for _, name := range []string{"w", "workers"} {
		fs.IntVar(&o.Workers, name, 1, "")
	}

	words, err := parseMixed(fs, args)
	switch {
	case errors.Is(err, flag.ErrHelp):
		return o, err
	case err != nil:
		return o, usageError(err.Error())
	case len(words) < 2:
		return o, usageError("grep needs a PATTERN and at least one FILE")
	case words[0] == "":
		return o, errEmptyPattern
	case o.Workers < 1:
		return o, usageError("--workers must be at least 1")
	}
	o.Pattern, o.Files = words[0], words[1:]
	return o, nil
}

// parseMixed parses flags that may also stand between or after the other words.
// On its own, the package flag stops at the first word that isn't a flag.
func parseMixed(fs *flag.FlagSet, args []string) (words []string, err error) {
	for {
		if err := fs.Parse(args); err != nil {
			return nil, err
		}
		rest := fs.Args()
		if used := len(args) - len(rest); used > 0 && args[used-1] == "--" {
			return append(words, rest...), nil // after "--" nothing is a flag
		}
		if len(rest) == 0 {
			return words, nil
		}
		words = append(words, rest[0])
		args = rest[1:]
	}
}
