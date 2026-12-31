package store

import (
	"errors"
	"fmt"
	"hash/crc32"
	"strconv"
	"strings"
)

// A record is one change, and one line in the log:
//
//	2d931498 set "city" "Pune"
//	4d227046 del "lang"
//
// In front stands the checksum of the rest of the line. The quotation marks and
// escapes are those of Go strings, so a record never contains a line break.
type record struct {
	op    string // opSet or opDel
	key   string
	value string // only for opSet
}

const (
	opSet = "set"
	opDel = "del"
)

// encode returns the line with its line break.
func (r record) encode() []byte {
	body := r.op + " " + strconv.Quote(r.key)
	if r.op == opSet {
		body += " " + strconv.Quote(r.value)
	}
	return []byte(checksum(body) + " " + body + "\n")
}

func checksum(body string) string {
	return fmt.Sprintf("%08x", crc32.ChecksumIEEE([]byte(body)))
}

var (
	errChecksum = errors.New("wrong checksum")
	errFormat   = errors.New("not a record")
)

// decode reads a line without its line break.
func decode(line string) (record, error) {
	sum, body, _ := strings.Cut(line, " ")
	if sum != checksum(body) {
		return record{}, errChecksum
	}
	var r record
	var err error
	r.op, body, _ = strings.Cut(body, " ")
	if r.key, body, err = cutQuoted(body); err != nil {
		return record{}, err
	}
	if r.op == opSet {
		var ok bool
		if body, ok = strings.CutPrefix(body, " "); !ok {
			return record{}, errFormat
		}
		if r.value, body, err = cutQuoted(body); err != nil {
			return record{}, err
		}
	}
	if body != "" || (r.op != opSet && r.op != opDel) {
		return record{}, errFormat
	}
	return r, nil
}

// cutQuoted reads the quoted text at the beginning of s and returns the rest too.
func cutQuoted(s string) (text, rest string, err error) {
	quoted, err := strconv.QuotedPrefix(s)
	if err != nil {
		return "", "", errFormat
	}
	text, err = strconv.Unquote(quoted)
	return text, s[len(quoted):], err
}
