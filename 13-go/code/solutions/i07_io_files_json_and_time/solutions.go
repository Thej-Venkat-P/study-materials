// Package i07 holds the solutions for "I/O, files, JSON and time".
package i07

import (
	"bytes"
	"encoding/json/v2"
	"errors"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"time"
)

// Product should look like this as JSON:
//
//	{"name":"tea","price_cents":450,"tags":["hot"],"note":"new","added":"2026-12-30T00:00:00Z"}
//
// An empty note and a zero date are left out. The cost never appears.
type Product struct {
	Name       string    `json:"name"`
	PriceCents int       `json:"price_cents"`
	Tags       []string  `json:"tags"`
	Note       string    `json:"note,omitempty"`
	Added      time.Time `json:"added,omitzero"`
	Cost       int       `json:"-"`
}

// CountLines returns the number of lines in r. A last line without a line break counts too.
// Lines may have any length.
func CountLines(r io.Reader) (int, error) {
	buf := make([]byte, 32*1024)
	lines, last := 0, byte('\n')
	for {
		n, err := r.Read(buf)
		if n > 0 { // look at the bytes before the error
			lines += bytes.Count(buf[:n], []byte{'\n'})
			last = buf[n-1]
		}
		if err == io.EOF {
			if last != '\n' {
				lines++
			}
			return lines, nil
		}
		if err != nil {
			return lines, err
		}
	}
}

type repeat struct {
	text string
	left int // how many times text is still to come
	pos  int // position in the current one
}

func (r *repeat) Read(p []byte) (int, error) {
	if r.left <= 0 || r.text == "" {
		return 0, io.EOF
	}
	written := 0
	for written < len(p) && r.left > 0 {
		n := copy(p[written:], r.text[r.pos:])
		written += n
		r.pos += n
		if r.pos == len(r.text) {
			r.pos = 0
			r.left--
		}
	}
	return written, nil
}

// NewRepeat returns a reader that delivers text n times, without building the whole text in memory.
func NewRepeat(text string, n int) io.Reader {
	return &repeat{text: text, left: n}
}

// Config is the configuration of a service.
type Config struct {
	Name    string   `json:"name"`
	Port    int      `json:"port"`    // 1 to 65535, default 8080
	Timeout Duration `json:"timeout"` // default 30s
}

// Duration is a time.Duration that is written as text in JSON, for example "1m30s".
type Duration struct{ time.Duration }

// UnmarshalText lets the JSON packages read a Duration from a string.
func (d *Duration) UnmarshalText(text []byte) (err error) {
	d.Duration, err = time.ParseDuration(string(text))
	return err
}

// LoadConfig reads one JSON object. Missing fields get their defaults.
// Unknown fields, wrong values and anything after the object are errors.
func LoadConfig(r io.Reader) (Config, error) {
	c := Config{Port: 8080, Timeout: Duration{30 * time.Second}}
	if err := json.UnmarshalRead(r, &c, json.RejectUnknownMembers(true)); err != nil {
		return Config{}, fmt.Errorf("load config: %w", err)
	}
	if c.Port < 1 || c.Port > 65535 {
		return Config{}, fmt.Errorf("load config: port %d is out of range", c.Port)
	}
	return c, nil
}

// SaveAtomic replaces the content of a file in one step: other programs see
// the old content or the new content, never a part. If it fails, the old file stays.
func SaveAtomic(path string, data []byte) error {
	tmp, err := os.CreateTemp(filepath.Dir(path), ".save-*") // same folder, so the same disk
	if err != nil {
		return err
	}
	_, err = tmp.Write(data)
	if err == nil {
		err = tmp.Sync() // ask the system to write to the disk now
	}
	err = errors.Join(err, tmp.Close())
	if err == nil {
		err = os.Rename(tmp.Name(), path)
	}
	if err != nil {
		os.Remove(tmp.Name())
	}
	return err
}

// NextRun returns the next moment after now at which a clock in the zone of now shows
// hour:00 on a working day (Monday to Friday).
func NextRun(now time.Time, hour int) time.Time {
	year, month, day := now.Date()
	for {
		next := time.Date(year, month, day, hour, 0, 0, 0, now.Location())
		weekend := next.Weekday() == time.Saturday || next.Weekday() == time.Sunday
		if next.After(now) && !weekend {
			return next
		}
		day++ // time.Date turns 32 December into 1 January
	}
}
