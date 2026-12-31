// Package store is a small key-value store. All data is in memory, and every
// change is appended to a log file, from which Open restores the data.
package store

import (
	"bufio"
	"errors"
	"fmt"
	"io"
	"maps"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"sync"
)

// Errors that callers may want to recognize.
var (
	ErrEmptyKey = errors.New("the key must not be empty")
	ErrLocked   = errors.New("the store is in use by another program")
	ErrClosed   = errors.New("the store is closed")
)

// CorruptError reports a damaged line that has good lines after it.
type CorruptError struct {
	Line   int // starts at 1
	Reason error
}

func (e *CorruptError) Error() string {
	return fmt.Sprintf("corrupt log at line %d: %v", e.Line, e.Reason)
}

func (e *CorruptError) Unwrap() error { return e.Reason }

// Options change how a store works. The zero value is the safe choice.
type Options struct {
	// NoSync leaves it to the operating system when the data reaches the disk.
	// That's much faster, but a power cut may lose the last seconds.
	NoSync bool
}

// logFile is what the store needs from *os.File. The tests put a broken disk in its place.
type logFile interface {
	io.WriteCloser
	Sync() error
	Truncate(size int64) error
}

// Store is safe for use by several goroutines.
type Store struct {
	path string
	opts Options
	lock io.Closer

	// writeMu allows one change at a time. It is held while the disk works.
	writeMu sync.Mutex
	log     logFile
	failed  error // if set, every further change is refused with it

	// dataMu protects the fields below. It is held only for a moment, and only
	// by goroutines that also hold writeMu if they want to change something.
	dataMu  sync.RWMutex
	data    map[string]string
	size    int64 // bytes in the log, all of them complete records
	records int
	dropped int64
}

// Open reads the log in the file path, or creates it. If the program was stopped
// in the middle of a write, the unfinished record at the end is cut off.
func Open(path string, opts Options) (*Store, error) {
	lock, err := lockFile(path + ".lock")
	if err != nil {
		return nil, fmt.Errorf("%s: %w", path, err)
	}
	f, err := os.OpenFile(path, os.O_RDWR|os.O_APPEND|os.O_CREATE, 0o600)
	if err != nil {
		return nil, errors.Join(err, lock.Close())
	}
	s := &Store{path: path, opts: opts, lock: lock, log: f, data: map[string]string{}}
	if err := s.replay(f); err != nil {
		return nil, errors.Join(err, s.Close())
	}
	return s, nil
}

// replay applies all records of the log and repairs its end.
func (s *Store) replay(f *os.File) error {
	r := bufio.NewReader(f)
	for {
		line, err := r.ReadString('\n')
		if err == io.EOF && line == "" {
			return syncDir(filepath.Dir(s.path)) // the file itself may be new
		}
		if err != nil && err != io.EOF {
			return err
		}
		text, complete := strings.CutSuffix(line, "\n")
		rec, bad := decode(text)
		if !complete {
			bad = io.ErrUnexpectedEOF
		}
		if bad == nil {
			s.apply(rec, len(line))
			continue
		}
		if _, err := r.Peek(1); err != io.EOF {
			return &CorruptError{Line: s.records + 1, Reason: bad} // it isn't the last line
		}
		s.dropped = int64(len(line))
		return errors.Join(f.Truncate(s.size), f.Sync())
	}
}

// apply changes the data in memory after rec has been written with n bytes.
func (s *Store) apply(rec record, n int) {
	s.dataMu.Lock()
	defer s.dataMu.Unlock()
	if rec.op == opSet {
		s.data[rec.key] = rec.value
	} else {
		delete(s.data, rec.key)
	}
	s.size += int64(n)
	s.records++
}

// Get returns the value of key.
func (s *Store) Get(key string) (value string, ok bool) {
	s.dataMu.RLock()
	defer s.dataMu.RUnlock()
	value, ok = s.data[key]
	return value, ok
}

// Set stores value under key. When it returns nil, the change is in the log.
func (s *Store) Set(key, value string) error {
	if key == "" {
		return ErrEmptyKey
	}
	s.writeMu.Lock()
	defer s.writeMu.Unlock()
	return s.change(record{opSet, key, value})
}

// Delete removes key and reports whether it was there.
func (s *Store) Delete(key string) (bool, error) {
	s.writeMu.Lock()
	defer s.writeMu.Unlock()
	if _, ok := s.Get(key); !ok {
		return false, nil
	}
	return true, s.change(record{op: opDel, key: key})
}

// change writes rec to the log first and then changes the data. The caller holds writeMu.
func (s *Store) change(rec record) error {
	if s.failed != nil {
		return s.failed
	}
	line := rec.encode()
	if _, err := s.log.Write(line); err != nil {
		// Perhaps half of the line is in the file. The next record must not follow it.
		if cutErr := s.log.Truncate(s.size); cutErr != nil {
			s.failed = fmt.Errorf("the end of the log is damaged: %w", cutErr)
		}
		return err
	}
	if !s.opts.NoSync {
		if err := s.log.Sync(); err != nil {
			// Nobody knows what is on the disk now, and a second try may lie.
			s.failed = fmt.Errorf("the log may be incomplete: %w", err)
			return s.failed
		}
	}
	s.apply(rec, len(line))
	return nil
}

// Keys returns all keys that start with prefix, in order.
func (s *Store) Keys(prefix string) []string {
	s.dataMu.RLock()
	defer s.dataMu.RUnlock()
	keys := []string{}
	for key := range s.data {
		if strings.HasPrefix(key, prefix) {
			keys = append(keys, key)
		}
	}
	slices.Sort(keys)
	return keys
}

// Stats describes the store.
type Stats struct {
	Keys    int   `json:"keys"`
	Records int   `json:"records"` // lines in the log
	Bytes   int64 `json:"bytes"`   // size of the log
	Dropped int64 `json:"dropped"` // bytes of an unfinished record that Open cut off
}

// Stats returns the current numbers.
func (s *Store) Stats() Stats {
	s.dataMu.RLock()
	defer s.dataMu.RUnlock()
	return Stats{len(s.data), s.records, s.size, s.dropped}
}

// Compact replaces the log by a new one with a single record per key.
// Reading goes on in the meantime, changes wait.
func (s *Store) Compact() error {
	s.writeMu.Lock()
	defer s.writeMu.Unlock()
	if s.failed != nil {
		return s.failed
	}

	tmp := s.path + ".tmp"
	f, size, err := s.writeAll(tmp)
	if err != nil {
		return err
	}
	if err := os.Rename(tmp, s.path); err != nil {
		return errors.Join(err, f.Close(), os.Remove(tmp))
	}
	// From here on the new file is the log. f stays open, only its name has changed.
	old := s.log
	s.log = f
	s.dataMu.Lock()
	s.size, s.records = size, len(s.data)
	s.dataMu.Unlock()
	if err := syncDir(filepath.Dir(s.path)); err != nil {
		s.failed = fmt.Errorf("after a power cut the old log may be back: %w", err)
	}
	return errors.Join(s.failed, old.Close())
}

// writeAll writes the current data to a new file. The caller holds writeMu, so
// nobody changes the map, and reading it needs no further lock.
func (s *Store) writeAll(path string) (f *os.File, size int64, err error) {
	f, err = os.OpenFile(path, os.O_WRONLY|os.O_APPEND|os.O_CREATE|os.O_TRUNC, 0o600)
	if err != nil {
		return nil, 0, err
	}
	w := bufio.NewWriter(f)
	for _, key := range slices.Sorted(maps.Keys(s.data)) {
		n, _ := w.Write(record{opSet, key, s.data[key]}.encode()) // Flush reports the error
		size += int64(n)
	}
	if err := errors.Join(w.Flush(), f.Sync()); err != nil {
		return nil, 0, errors.Join(err, f.Close(), os.Remove(path))
	}
	return f, size, nil
}

// Close closes the files. After that, changes return ErrClosed.
func (s *Store) Close() error {
	s.writeMu.Lock()
	defer s.writeMu.Unlock()
	if errors.Is(s.failed, ErrClosed) {
		return nil
	}
	s.failed = ErrClosed
	return errors.Join(s.log.Close(), s.lock.Close())
}
