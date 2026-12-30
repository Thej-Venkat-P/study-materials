package i07

import (
	"encoding/json"
	"errors"
	"io"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"testing/iotest"
	"time"
	_ "time/tzdata"
)

func TestProduct(t *testing.T) {
	added := time.Date(2026, 12, 30, 0, 0, 0, 0, time.UTC)
	tests := []struct {
		name string
		p    Product
		want string
	}{
		{"complete", Product{"tea", 450, []string{"hot"}, "new", added, 200},
			`{"name":"tea","price_cents":450,"tags":["hot"],"note":"new","added":"2026-12-30T00:00:00Z"}`},
		{"small", Product{Name: "milk", Tags: []string{}, Cost: 90},
			`{"name":"milk","price_cents":0,"tags":[]}`},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			data, err := json.Marshal(tc.p)
			if err != nil || string(data) != tc.want {
				t.Errorf("got  %s, %v\nwant %s", data, err, tc.want)
			}
		})
	}
}

func TestCountLines(t *testing.T) {
	long := strings.Repeat("x", 300_000)
	tests := []struct {
		name, text string
		want       int
	}{
		{"empty", "", 0},
		{"one", "tea\n", 1},
		{"no break at the end", "tea\nmilk", 2},
		{"empty lines", "\n\n\n", 3},
		{"long line", "tea\n" + long + "\nend\n", 3},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			readers := map[string]io.Reader{
				"a normal reader":                 strings.NewReader(tc.text),
				"one byte at a time":              iotest.OneByteReader(strings.NewReader(tc.text)),
				"EOF together with the last data": iotest.DataErrReader(strings.NewReader(tc.text)),
			}
			for name, r := range readers {
				if got, err := CountLines(r); got != tc.want || err != nil {
					t.Errorf("%s: got %d, %v, want %d, <nil>", name, got, err, tc.want)
				}
			}
		})
	}
	broken := errors.New("disk on fire")
	r := io.MultiReader(strings.NewReader("tea\n"), iotest.ErrReader(broken))
	if _, err := CountLines(r); !errors.Is(err, broken) {
		t.Errorf("the reader failed with %q, but CountLines returned %v", broken, err)
	}
}

func TestRepeat(t *testing.T) {
	tests := []struct {
		text string
		n    int
	}{
		{"tea", 1}, {"tea ", 5}, {"x", 1000}, {"tea", 0}, {"", 3},
	}
	for _, tc := range tests {
		want := strings.Repeat(tc.text, tc.n)
		// TestReader reads in pieces of different sizes and checks the rules of io.Reader.
		if err := iotest.TestReader(NewRepeat(tc.text, tc.n), []byte(want)); err != nil {
			t.Errorf("NewRepeat(%q, %d): %v", tc.text, tc.n, err)
		}
	}
	n, err := io.Copy(io.Discard, NewRepeat("0123456789", 10_000_000))
	if n != 100_000_000 || err != nil {
		t.Errorf("a stream of 100 MB: got %d bytes, %v", n, err)
	}
}

func TestLoadConfig(t *testing.T) {
	good := []struct {
		text    string
		name    string
		port    int
		timeout time.Duration
	}{
		{`{"name": "shop", "port": 9000, "timeout": "1m30s"}`, "shop", 9000, 90 * time.Second},
		{`{"name": "shop"}`, "shop", 8080, 30 * time.Second},
	}
	for _, tc := range good {
		c, err := LoadConfig(strings.NewReader(tc.text))
		if err != nil || c.Name != tc.name || c.Port != tc.port || c.Timeout.Duration != tc.timeout {
			t.Errorf("%s\ngot  %+v, %v\nwant {%s %d %v}", tc.text, c, err, tc.name, tc.port, tc.timeout)
		}
	}
	bad := map[string]string{
		"unknown field":    `{"name": "shop", "prot": 9000}`,
		"port too large":   `{"port": 70000}`,
		"port is zero":     `{"port": 0}`,
		"timeout is wrong": `{"timeout": "soon"}`,
		"second object":    `{"name": "a"} {"name": "b"}`,
		"no JSON":          `name = shop`,
	}
	for name, text := range bad {
		if c, err := LoadConfig(strings.NewReader(text)); err == nil {
			t.Errorf("%s: %s gives %+v and no error", name, text, c)
		}
	}
}

func TestSaveAtomic(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, "data.txt")
	if err := SaveAtomic(path, []byte("one")); err != nil {
		t.Fatal(err)
	}
	before, err := os.Stat(path)
	if err != nil {
		t.Fatal(err)
	}
	if err := SaveAtomic(path, []byte("two")); err != nil {
		t.Fatal(err)
	}
	after, err := os.Stat(path)
	if err != nil {
		t.Fatal(err)
	}
	if data, _ := os.ReadFile(path); string(data) != "two" {
		t.Errorf("the file contains %q, want %q", data, "two")
	}
	if os.SameFile(before, after) {
		t.Error("the old file was overwritten in place: a reader could see half of the data")
	}

	folder := filepath.Join(dir, "folder") // a folder can't be replaced by a file
	if err := os.Mkdir(folder, 0o755); err != nil {
		t.Fatal(err)
	}
	if err := SaveAtomic(folder, []byte("x")); err == nil {
		t.Error("replacing a folder gives no error")
	}
	entries, err := os.ReadDir(dir)
	if err != nil {
		t.Fatal(err)
	}
	if len(entries) != 2 {
		t.Errorf("files left behind: %v, want only data.txt and folder", entries)
	}
}

func TestNextRun(t *testing.T) {
	berlin, err := time.LoadLocation("Europe/Berlin")
	if err != nil {
		t.Fatal(err)
	}
	const layout = "Mon 2006-01-02 15:04 MST"
	tests := []struct{ name, now, want string }{
		{"later today", "2026-12-30 07:15", "Wed 2026-12-30 09:00 CET"},
		{"tomorrow", "2026-12-30 10:00", "Thu 2026-12-31 09:00 CET"},
		{"exactly now", "2026-12-30 09:00", "Thu 2026-12-31 09:00 CET"},
		{"into the new year", "2026-12-31 12:00", "Fri 2027-01-01 09:00 CET"},
		{"over the weekend", "2027-01-01 12:00", "Mon 2027-01-04 09:00 CET"},
		{"the clocks change", "2027-03-26 12:00", "Mon 2027-03-29 09:00 CEST"},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			now, err := time.ParseInLocation("2006-01-02 15:04", tc.now, berlin)
			if err != nil {
				t.Fatal(err)
			}
			if got := NextRun(now, 9).Format(layout); got != tc.want {
				t.Errorf("NextRun(%s, 9) = %s, want %s", tc.now, got, tc.want)
			}
		})
	}
}
