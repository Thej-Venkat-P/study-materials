package main

import (
	"bytes"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
)

// TestMain lets the test program play two roles: normally it runs the tests, and
// with GREP_LITE_CHILD=1 it is grep_lite itself. So TestRealProgram needs no build step.
func TestMain(m *testing.M) {
	if os.Getenv("GREP_LITE_CHILD") == "1" {
		main() // ends with os.Exit
	}
	os.Exit(m.Run())
}

func TestRun(t *testing.T) {
	t.Chdir("testdata") // so that the output has short file names
	tests := []struct {
		args string // separated by spaces
		out  string
		err  string // the beginning of stderr
		code int
	}{
		{args: "grep is poem.txt", out: "Rust is fast\npython is friendly\n"},
		{args: "grep -i -n rust poem.txt", out: "1:Rust is fast\n3:RUST and Python\n"},
		{args: "grep --ignore-case --line-numbers ap fruit.txt", out: "1:Apple\n3:APRICOT\n"},
		{args: "grep -c -v an fruit.txt", out: "2\n"},
		{args: "grep an poem.txt fruit.txt", out: "poem.txt:RUST and Python\nfruit.txt:banana\n"},
		{args: "grep an -c poem.txt fruit.txt umlauts.txt", out: "poem.txt:1\nfruit.txt:1\numlauts.txt:0\n"},
		{args: "grep an fruit.txt -n", out: "2:banana\n"},
		{args: "grep -- -n fruit.txt", code: 1}, // after -- the word -n is a pattern
		{args: "grep zzz poem.txt", code: 1},
		{args: "grep -c zzz poem.txt", out: "0\n", code: 1},
		{args: "wc poem.txt", out: "      3       9      48 poem.txt\n"},
		{args: "wc poem.txt short.txt", out: "      3       9      48 poem.txt\n      2       3      13 short.txt\n      5      12      61 total\n"},
		{args: "help", out: usage},
		{args: "grep --help", out: usage},

		{args: "grep x missing.txt", err: "error: cannot read missing.txt: ", code: 2},
		{args: "grep an fruit.txt missing.txt", out: "fruit.txt:banana\n", err: "error: cannot read missing.txt: ", code: 2},
		{args: "wc missing.txt", err: "error: cannot read missing.txt: ", code: 2},
		{args: "", err: "error: a command is missing\n\nA tiny grep", code: 2},
		{args: "fly", err: "error: unknown command \"fly\"\n\n", code: 2},
		{args: "grep poem.txt", err: "error: grep needs a PATTERN and at least one FILE\n\n", code: 2},
		{args: "grep -z an poem.txt", err: "error: flag provided but not defined: -z\n\n", code: 2},
		{args: "grep -w 0 an poem.txt", err: "error: --workers must be at least 1\n\n", code: 2},
		{args: "wc", err: "error: wc needs at least one FILE\n\n", code: 2},
	}
	for _, tc := range tests {
		t.Run(tc.args, func(t *testing.T) {
			var out, errOut bytes.Buffer
			code := run(strings.Fields(tc.args), &out, &errOut)
			if code != tc.code {
				t.Errorf("exit code %d, want %d", code, tc.code)
			}
			if out.String() != tc.out {
				t.Errorf("stdout\n got %q\nwant %q", out.String(), tc.out)
			}
			if !strings.HasPrefix(errOut.String(), tc.err) || (tc.err == "") != (errOut.Len() == 0) {
				t.Errorf("stderr\n got %q\nwant %q...", errOut.String(), tc.err)
			}
		})
	}
}

func TestEmptyPattern(t *testing.T) {
	var out, errOut bytes.Buffer
	code := run([]string{"grep", "", "testdata/poem.txt"}, &out, &errOut)
	if want := "error: the search pattern must not be empty\n"; code != 2 || errOut.String() != want {
		t.Errorf("exit code %d, stderr %q, want 2 and %q", code, errOut.String(), want)
	}
}

// The reason comes from the operating system, but the path stands in the message only once.
func TestErrorNamesThePathOnce(t *testing.T) {
	var out, errOut bytes.Buffer
	run([]string{"wc", "missing.txt"}, &out, &errOut)
	if n := strings.Count(errOut.String(), "missing.txt"); n != 1 {
		t.Errorf("the path stands %d times in %q, want once", n, errOut.String())
	}
}

// brokenWriter fails like a full disk.
type brokenWriter struct{}

func (brokenWriter) Write([]byte) (int, error) { return 0, errors.New("no space left") }

func TestWriteError(t *testing.T) {
	var errOut bytes.Buffer
	code := run([]string{"grep", "is", "testdata/poem.txt"}, brokenWriter{}, &errOut)
	if want := "error: cannot write output: no space left\n"; code != 2 || errOut.String() != want {
		t.Errorf("exit code %d, stderr %q, want 2 and %q", code, errOut.String(), want)
	}
}

// makeFiles writes n files with a few hundred lines each and returns their paths.
func makeFiles(t testing.TB, n, lines int) []string {
	t.Helper()
	dir := t.TempDir()
	var files []string
	for i := range n {
		var text strings.Builder
		for j := range lines * (i%3 + 1) {
			fmt.Fprintf(&text, "file %d line %d: the quick brown fox number %d\n", i, j, i*j%97)
		}
		path := filepath.Join(dir, fmt.Sprintf("f%02d.txt", i))
		if err := os.WriteFile(path, []byte(text.String()), 0o644); err != nil {
			t.Fatal(err)
		}
		files = append(files, path)
	}
	return files
}

func TestWorkersGiveTheSameOutput(t *testing.T) {
	files := makeFiles(t, 20, 100)
	args := append([]string{"grep", "-n", "number 1"}, files...)
	var want, errOut bytes.Buffer
	if code := run(args, &want, &errOut); code != 0 || want.Len() == 0 {
		t.Fatalf("exit code %d with %d bytes, stderr %q", code, want.Len(), errOut.String())
	}
	for _, workers := range []string{"2", "3", "8", "50"} {
		var got bytes.Buffer
		if code := run(append(args, "-w", workers), &got, &errOut); code != 0 {
			t.Errorf("-w %s: exit code %d, stderr %q", workers, code, errOut.String())
		}
		if !bytes.Equal(got.Bytes(), want.Bytes()) {
			t.Errorf("-w %s: %d bytes that differ from the %d bytes of one worker", workers, got.Len(), want.Len())
		}
	}
}

func TestWorkersStopAtTheFirstError(t *testing.T) {
	files := makeFiles(t, 3, 1)
	missing := filepath.Join(t.TempDir(), "missing.txt")
	list := []string{files[0], missing, files[1], files[2]}
	var out, errOut bytes.Buffer
	code := run(append([]string{"grep", "-c", "-w", "4", "line"}, list...), &out, &errOut)
	if want := files[0] + ":1\n"; code != 2 || out.String() != want {
		t.Errorf("exit code %d, stdout %q, want 2 and only the first file: %q", code, out.String(), want)
	}
}

// TestRealProgram starts a second process, because only that shows the real exit code.
func TestRealProgram(t *testing.T) {
	program, err := os.Executable()
	if err != nil {
		t.Fatal(err)
	}
	tests := []struct {
		pattern, file, out string
		code               int
	}{
		{"is", "testdata/poem.txt", "Rust is fast\npython is friendly\n", 0},
		{"zzz", "testdata/poem.txt", "", 1},
		{"is", "missing.txt", "", 2},
	}
	for _, tc := range tests {
		cmd := exec.CommandContext(t.Context(), program, "grep", tc.pattern, tc.file)
		cmd.Env = append(os.Environ(), "GREP_LITE_CHILD=1")
		out, err := cmd.Output()
		if _, ok := errors.AsType[*exec.ExitError](err); err != nil && !ok {
			t.Fatal(err)
		}
		if code := cmd.ProcessState.ExitCode(); code != tc.code || string(out) != tc.out {
			t.Errorf("grep %s %s: exit code %d, stdout %q, want %d and %q", tc.pattern, tc.file, code, out, tc.code, tc.out)
		}
	}
}
