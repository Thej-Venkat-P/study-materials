package main

import (
	"bufio"
	"bytes"
	"context"
	"fmt"
	"io"
	"net/http"
	"os"
	"os/exec"
	"path/filepath"
	"strconv"
	"strings"
	"testing"

	"example.com/studygo/projects/p02_key_value_store/internal/store"
)

func TestMain(m *testing.M) {
	if path := os.Getenv("KV_WRITE_FOREVER"); path != "" {
		writeForever(path)
	}
	os.Exit(m.Run())
}

func TestCommands(t *testing.T) {
	path := filepath.Join(t.TempDir(), "kv.log")
	steps := []struct {
		words, out string
		code       int
	}{
		{"set city Chennai", "", 0},
		{"set city Pune", "", 0},
		{"set lang Rust", "", 0},
		{"get city", "Pune\n", 0},
		{"get nope", "", 1},
		{"list", "city\nlang\n", 0},
		{"del lang", "", 0},
		{"del lang", "", 1},
		{"stats", "keys: 1, log lines: 4\n", 0},
		{"compact", "", 0},
		{"stats", "keys: 1, log lines: 1\n", 0},
		{"get city", "Pune\n", 0},
		{"set onlykey", "", 2},
		{"fly", "", 2},
		{"", "", 2},
		{"serve 0.0.0.0:0", "", 2},
	}
	for _, step := range steps { // every step opens the file again, like a new process
		var out, errOut bytes.Buffer
		code := run(t.Context(), append([]string{path}, strings.Fields(step.words)...), &out, &errOut)
		if code != step.code || out.String() != step.out {
			t.Errorf("kv FILE %s: exit code %d, output %q, want %d and %q", step.words, code, out.String(), step.code, step.out)
		}
		if (code == 2) != strings.HasPrefix(errOut.String(), "error: ") {
			t.Errorf("kv FILE %s: exit code %d, stderr %q", step.words, code, errOut.String())
		}
	}
}

func TestWarningAfterTornWrite(t *testing.T) {
	path := filepath.Join(t.TempDir(), "kv.log")
	if err := os.WriteFile(path, []byte("2d931498 set \"city\" \"Pune\"\n2d9314"), 0o600); err != nil {
		t.Fatal(err)
	}
	var out, errOut bytes.Buffer
	code := run(t.Context(), []string{path, "get", "city"}, &out, &errOut)
	want := "warning: the last record was unfinished, 6 bytes removed\n"
	if code != 0 || out.String() != "Pune\n" || errOut.String() != want {
		t.Errorf("exit code %d, stdout %q, stderr %q, want 0, Pune and %q", code, out.String(), errOut.String(), want)
	}
}

func TestServe(t *testing.T) {
	path := filepath.Join(t.TempDir(), "kv.log")
	ctx, stop := context.WithCancel(t.Context())
	defer stop()
	stdout, w := io.Pipe()
	finished := make(chan int)
	var errOut bytes.Buffer
	go func() {
		defer w.Close()
		finished <- run(ctx, []string{path, "serve", "127.0.0.1:0"}, w, &errOut)
	}()
	line, err := bufio.NewReader(stdout).ReadString('\n')
	if err != nil {
		t.Fatal(err)
	}
	url := strings.TrimSpace(strings.TrimPrefix(line, "listening on "))

	req, err := http.NewRequestWithContext(ctx, "PUT", url+"/kv/tea", strings.NewReader("4.50"))
	if err != nil {
		t.Fatal(err)
	}
	res, err := http.DefaultClient.Do(req)
	if err != nil {
		t.Fatal(err)
	}
	res.Body.Close()
	if res.StatusCode != http.StatusNoContent {
		t.Errorf("PUT: status %d, want 204", res.StatusCode)
	}

	var out, second bytes.Buffer
	if code := run(t.Context(), []string{path, "get", "tea"}, &out, &second); code != 2 || !strings.Contains(second.String(), "in use") {
		t.Errorf("a second program: exit code %d, stderr %q, want 2 and a hint", code, second.String())
	}

	stop() // what Ctrl+C does
	if code := <-finished; code != 0 {
		t.Errorf("serve: exit code %d, stderr %q", code, errOut.String())
	}
	if code := run(t.Context(), []string{path, "get", "tea"}, &out, &second); code != 0 || out.String() != "4.50\n" {
		t.Errorf("after the server: exit code %d, output %q, want 0 and 4.50", code, out.String())
	}
}

// writeForever is the victim of TestKill. It prints each number after Set has returned.
func writeForever(path string) {
	s, err := store.Open(path, store.Options{})
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(2)
	}
	for i := 0; ; i++ {
		if err := s.Set("key"+strconv.Itoa(i), strings.Repeat("x", 500)); err != nil {
			fmt.Fprintln(os.Stderr, err)
			os.Exit(2)
		}
		fmt.Println(i)
	}
}

// TestKill kills a process while it writes. All changes that it had confirmed must be there.
func TestKill(t *testing.T) {
	program, err := os.Executable()
	if err != nil {
		t.Fatal(err)
	}
	path := filepath.Join(t.TempDir(), "kv.log")
	cmd := exec.CommandContext(t.Context(), program)
	cmd.Env = append(os.Environ(), "KV_WRITE_FOREVER="+path)
	cmd.Stderr = os.Stderr
	stdout, err := cmd.StdoutPipe()
	if err != nil {
		t.Fatal(err)
	}
	if err := cmd.Start(); err != nil {
		t.Fatal(err)
	}
	confirmed := 0
	for sc := bufio.NewScanner(stdout); sc.Scan(); { // ends when the process is dead
		if confirmed++; confirmed == 200 {
			cmd.Process.Kill() // no signal handler, no defer, no goodbye
		}
	}
	cmd.Wait()
	if confirmed < 200 {
		t.Fatalf("the process ended after %d changes", confirmed)
	}

	s, err := store.Open(path, store.Options{})
	if err != nil {
		t.Fatal(err)
	}
	defer s.Close()
	for i := range confirmed {
		if value, _ := s.Get("key" + strconv.Itoa(i)); len(value) != 500 {
			t.Fatalf("key%d was confirmed, but its value has %d bytes, want 500", i, len(value))
		}
	}
	if n := s.Stats().Keys; n > confirmed+1 {
		t.Errorf("%d keys, but only %d were confirmed", n, confirmed)
	}
}
