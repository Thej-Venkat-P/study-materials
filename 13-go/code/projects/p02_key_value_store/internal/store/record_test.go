package store

import (
	"strings"
	"testing"
)

func FuzzRecord(f *testing.F) {
	for _, s := range []string{"plain", "", "a\tb", "two\nlines", `back\slash`, `"quoted"`, "é\r\n", "\xff\x00", "日本"} {
		f.Add(s, s)
	}
	f.Fuzz(func(t *testing.T, key, value string) {
		for _, want := range []record{{opSet, key, value}, {op: opDel, key: key}} {
			line, ok := strings.CutSuffix(string(want.encode()), "\n")
			if !ok || strings.Contains(line, "\n") {
				t.Fatalf("%q: want exactly one line break, at the end", line)
			}
			if got, err := decode(line); err != nil || got != want {
				t.Errorf("decode(%q) = %+v, %v, want %+v", line, got, err, want)
			}
		}
	})
}

func TestDecodeRejects(t *testing.T) {
	for _, body := range []string{
		``, `set`, `set "a"`, `set "a""b"`, `set "a" "b" `, `set "a" "b" "c"`, `set a b`, `del`, `del "a" "b"`, `get "a"`,
	} {
		line := checksum(body) + " " + body // the checksum is right, only the content isn't
		if got, err := decode(line); err != errFormat {
			t.Errorf("decode(%q) = %+v, %v, want the error %v", line, got, err, errFormat)
		}
	}
	for _, line := range []string{"", "set", `00000000 set "a" "b"`, `2D931498 set "city" "Pune"`} {
		if got, err := decode(line); err != errChecksum {
			t.Errorf("decode(%q) = %+v, %v, want the error %v", line, got, err, errChecksum)
		}
	}
}
