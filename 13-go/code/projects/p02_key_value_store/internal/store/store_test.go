package store

import (
	"bytes"
	"errors"
	"fmt"
	"maps"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"sync"
	"testing"
	"time"
)

func open(t testing.TB, path string) *Store {
	t.Helper()
	s, err := Open(path, Options{NoSync: true}) // no test cuts the power
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { s.Close() })
	return s
}

func set(t testing.TB, s *Store, key, value string) {
	t.Helper()
	if err := s.Set(key, value); err != nil {
		t.Fatalf("Set(%q, %q): %v", key, value, err)
	}
}

func TestSetGetDelete(t *testing.T) {
	s := open(t, filepath.Join(t.TempDir(), "kv.log"))
	set(t, s, "a", "1")
	set(t, s, "a", "2")
	if got, ok := s.Get("a"); got != "2" || !ok {
		t.Errorf("Get(a) = %q, %t, want 2, true", got, ok)
	}
	for _, want := range []bool{true, false} { // the second time it is gone
		if found, err := s.Delete("a"); found != want || err != nil {
			t.Errorf("Delete(a) = %t, %v, want %t, nil", found, err, want)
		}
	}
	if got, ok := s.Get("a"); ok {
		t.Errorf("Get(a) = %q after Delete, want nothing", got)
	}
	if err := s.Set("", "x"); err != ErrEmptyKey {
		t.Errorf("Set with an empty key: %v, want %v", err, ErrEmptyKey)
	}
	if got, want := s.Stats(), (Stats{Keys: 0, Records: 3, Bytes: s.size}); got != want {
		t.Errorf("Stats() = %+v, want %+v", got, want)
	}
}

func TestReopen(t *testing.T) {
	path := filepath.Join(t.TempDir(), "kv.log")
	s := open(t, path)
	set(t, s, "user:2", "Ada")
	set(t, s, "user:1", "two\nlines\tand a tab")
	set(t, s, "tmp", "\xff\x00")
	set(t, s, "post:1", "")
	s.Delete("tmp")
	before := s.Stats()
	if err := s.Close(); err != nil {
		t.Fatal(err)
	}
	if err := s.Set("late", "x"); err != ErrClosed {
		t.Errorf("Set after Close: %v, want %v", err, ErrClosed)
	}

	s = open(t, path)
	if got, _ := s.Get("user:1"); got != "two\nlines\tand a tab" {
		t.Errorf("Get(user:1) = %q", got)
	}
	if got, want := s.Keys("user:"), []string{"user:1", "user:2"}; !slices.Equal(got, want) {
		t.Errorf("Keys(user:) = %q, want %q", got, want)
	}
	if got := s.Stats(); got != before {
		t.Errorf("Stats() = %+v after reopening, want %+v", got, before)
	}
}

// history makes a log and returns its bytes and the data after each number of records.
func history(t *testing.T) (log []byte, states []map[string]string) {
	t.Helper()
	path := filepath.Join(t.TempDir(), "kv.log")
	s := open(t, path)
	remember := func() { states = append(states, maps.Clone(s.data)) }
	remember()
	for _, change := range [][2]string{{"a", "1"}, {"b", "two\nlines"}, {"a", ""}, {"c", "3"}, {"b", "4"}} {
		if change[1] == "" {
			s.Delete(change[0])
		} else {
			set(t, s, change[0], change[1])
		}
		remember()
	}
	log, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	return log, states
}

// A crash can cut the file after any byte. Every complete record must survive,
// and the store must accept new ones.
func TestCutAtEveryByte(t *testing.T) {
	log, states := history(t)
	path := filepath.Join(t.TempDir(), "kv.log")
	for cut := range len(log) + 1 {
		if err := os.WriteFile(path, log[:cut], 0o600); err != nil {
			t.Fatal(err)
		}
		s, err := Open(path, Options{NoSync: true})
		if err != nil {
			t.Fatalf("log cut after %d bytes: %v", cut, err)
		}
		complete := bytes.Count(log[:cut], []byte("\n"))
		if !maps.Equal(s.data, states[complete]) {
			t.Errorf("log cut after %d bytes: got %q, want %q", cut, s.data, states[complete])
		}
		set(t, s, "new", "x")
		s.Close()

		s = open(t, path)
		if got, _ := s.Get("new"); got != "x" || s.Stats().Records != complete+1 {
			t.Errorf("log cut after %d bytes: the next record is lost", cut)
		}
		s.Close()
	}
}

// Whatever happens to a single byte: Open reports an error, or it finds a state
// that really existed. It never makes up data.
func TestDamageEveryByte(t *testing.T) {
	log, states := history(t)
	path := filepath.Join(t.TempDir(), "kv.log")
	reported := 0
	for i := range log {
		for _, flip := range []byte{0x01, 0x20, 0x80, 0xff} {
			damaged := bytes.Clone(log)
			damaged[i] ^= flip
			if err := os.WriteFile(path, damaged, 0o600); err != nil {
				t.Fatal(err)
			}
			s, err := Open(path, Options{NoSync: true})
			if _, ok := errors.AsType[*CorruptError](err); ok {
				reported++
				continue
			}
			if err != nil {
				t.Fatalf("byte %d changed by %#x: %v, want a CorruptError", i, flip, err)
			}
			if s.dropped == 0 || !slices.ContainsFunc(states, func(m map[string]string) bool { return maps.Equal(m, s.data) }) {
				t.Errorf("byte %d changed by %#x: got %q and no error", i, flip, s.data)
			}
			s.Close()
		}
	}
	if reported == 0 {
		t.Error("no damage in the middle of the log was reported")
	}
}

func TestCorruptLineNumber(t *testing.T) {
	log, _ := history(t)
	lines := strings.SplitAfter(string(log), "\n")
	lines[1] = "set b by hand\n"
	path := filepath.Join(t.TempDir(), "kv.log")
	if err := os.WriteFile(path, []byte(strings.Join(lines, "")), 0o600); err != nil {
		t.Fatal(err)
	}
	_, err := Open(path, Options{})
	if e, ok := errors.AsType[*CorruptError](err); !ok || e.Line != 2 {
		t.Errorf("Open: %v, want a CorruptError for line 2", err)
	}
}

func TestCompact(t *testing.T) {
	path := filepath.Join(t.TempDir(), "kv.log")
	s := open(t, path)
	for i := range 50 {
		set(t, s, "counter", fmt.Sprint(i))
	}
	set(t, s, "other", "x")
	s.Delete("other")
	if err := s.Compact(); err != nil {
		t.Fatal(err)
	}
	if got := s.Stats(); got.Records != 1 || got.Keys != 1 {
		t.Errorf("after Compact: %+v, want 1 record and 1 key", got)
	}
	set(t, s, "after", "ok") // must go to the new file
	want := s.Stats()
	s.Close()

	s = open(t, path)
	if counter, _ := s.Get("counter"); counter != "49" || s.Stats() != want {
		t.Errorf("after reopening: counter %q and %+v, want 49 and %+v", counter, s.Stats(), want)
	}
}

func TestFailedCompactKeepsTheLog(t *testing.T) {
	path := filepath.Join(t.TempDir(), "kv.log")
	s := open(t, path)
	set(t, s, "a", "1")
	if err := os.Mkdir(path+".tmp", 0o700); err != nil { // in the way of the new file
		t.Fatal(err)
	}
	if err := s.Compact(); err == nil {
		t.Error("Compact returned nil, want an error")
	}
	set(t, s, "b", "2")
	s.Close()
	if got := open(t, path).Keys(""); !slices.Equal(got, []string{"a", "b"}) {
		t.Errorf("keys %q, want a and b", got)
	}
}

// brokenDisk is a log file on a disk with problems.
type brokenDisk struct {
	*os.File
	writeErr, syncErr error
}

func (d *brokenDisk) Write(p []byte) (int, error) {
	if d.writeErr != nil {
		n, _ := d.File.Write(p[:len(p)/2]) // only half of it fits
		return n, d.writeErr
	}
	return d.File.Write(p)
}

func (d *brokenDisk) Sync() error { return d.syncErr }

func TestFullDisk(t *testing.T) {
	path := filepath.Join(t.TempDir(), "kv.log")
	s := open(t, path)
	set(t, s, "a", "1")

	disk := &brokenDisk{File: s.log.(*os.File), writeErr: errors.New("no space left")}
	s.log = disk
	if err := s.Set("b", "2"); err != disk.writeErr {
		t.Errorf("Set on a full disk: %v, want %v", err, disk.writeErr)
	}
	if got, ok := s.Get("b"); ok {
		t.Errorf("Get(b) = %q, but it was never saved", got)
	}

	disk.writeErr = nil // somebody has deleted a few films
	set(t, s, "c", "3")
	s.Close()
	if got := open(t, path).Keys(""); !slices.Equal(got, []string{"a", "c"}) {
		t.Errorf("keys %q, want a and c", got)
	}
}

func TestFailedSyncStopsChanges(t *testing.T) {
	s := open(t, filepath.Join(t.TempDir(), "kv.log"))
	set(t, s, "a", "1")
	s.opts.NoSync = false
	disk := &brokenDisk{File: s.log.(*os.File), syncErr: errors.New("input/output error")}
	s.log = disk
	if err := s.Set("a", "2"); !errors.Is(err, disk.syncErr) {
		t.Errorf("Set: %v, want %v", err, disk.syncErr)
	}
	disk.syncErr = nil // the next Sync would succeed, but the data may be gone
	if err := s.Set("a", "3"); err == nil {
		t.Error("Set worked after a failed Sync, want an error")
	}
	if got, _ := s.Get("a"); got != "1" {
		t.Errorf("Get(a) = %q, want the last value that was saved, 1", got)
	}
}

// slowDisk needs until the test says so.
type slowDisk struct {
	*os.File
	started, finish chan struct{}
}

func (d *slowDisk) Sync() error {
	d.started <- struct{}{}
	<-d.finish
	return nil
}

func TestReadersDontWaitForTheDisk(t *testing.T) {
	s := open(t, filepath.Join(t.TempDir(), "kv.log"))
	set(t, s, "a", "old")
	s.opts.NoSync = false
	disk := &slowDisk{s.log.(*os.File), make(chan struct{}), make(chan struct{})}
	s.log = disk

	written := make(chan error)
	go func() { written <- s.Set("a", "new") }()
	<-disk.started // the disk is working now

	read := make(chan string, 1)
	go func() {
		value, _ := s.Get("a")
		read <- value
	}()
	select {
	case got := <-read:
		if got != "old" {
			t.Errorf("Get(a) = %q before the change was safe, want old", got)
		}
	case <-time.After(5 * time.Second):
		t.Error("Get waits for the disk")
	}
	close(disk.finish)
	if err := <-written; err != nil {
		t.Error(err)
	}
	if got, _ := s.Get("a"); got != "new" {
		t.Errorf("Get(a) = %q, want new", got)
	}
}

func TestManyGoroutines(t *testing.T) {
	path := filepath.Join(t.TempDir(), "kv.log")
	s := open(t, path)
	var wg sync.WaitGroup
	for g := range 8 {
		wg.Go(func() {
			for i := range 100 {
				key := fmt.Sprintf("g%d-%d", g, i)
				if err := s.Set(key, key); err != nil {
					t.Error(err)
				}
				if got, _ := s.Get(key); got != key {
					t.Errorf("Get(%s) = %q", key, got)
				}
				if i%10 == 0 {
					s.Delete(key)
					s.Keys("g1")
					s.Stats()
				}
				if i%40 == 0 {
					if err := s.Compact(); err != nil {
						t.Error(err)
					}
				}
			}
		})
	}
	wg.Wait()
	want := s.Stats()
	s.Close()
	if got := open(t, path).Stats(); got != want || got.Keys != 720 {
		t.Errorf("after reopening %+v, want %+v with 720 keys", got, want)
	}
}

func TestOnlyOneProgram(t *testing.T) {
	path := filepath.Join(t.TempDir(), "kv.log")
	first := open(t, path)
	if _, err := Open(path, Options{}); !errors.Is(err, ErrLocked) {
		t.Errorf("second Open: %v, want %v", err, ErrLocked)
	}
	first.Close()
	open(t, path) // now it works
}
