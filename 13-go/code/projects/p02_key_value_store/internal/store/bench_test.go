package store

import (
	"fmt"
	"path/filepath"
	"testing"
)

// go test ./projects/p02.../internal/store -run '^$' -bench .
//
// If /tmp is in memory, Sync costs nothing there. Then choose a folder on the
// real disk: TMPDIR=$HOME go test ...
func BenchmarkSet(b *testing.B) {
	for name, opts := range map[string]Options{"sync": {}, "nosync": {NoSync: true}} {
		b.Run(name, func(b *testing.B) {
			s, err := Open(filepath.Join(b.TempDir(), "kv.log"), opts)
			if err != nil {
				b.Fatal(err)
			}
			defer s.Close()
			for b.Loop() {
				if err := s.Set("city", "Pune"); err != nil {
					b.Fatal(err)
				}
			}
		})
	}
}

func BenchmarkGet(b *testing.B) {
	s := open(b, filepath.Join(b.TempDir(), "kv.log"))
	set(b, s, "city", "Pune")
	for b.Loop() {
		s.Get("city")
	}
}

func BenchmarkOpen(b *testing.B) {
	path := filepath.Join(b.TempDir(), "kv.log")
	s := open(b, path)
	for i := range 100_000 {
		set(b, s, fmt.Sprintf("user:%d", i), "a value with some more characters")
	}
	b.SetBytes(s.Stats().Bytes)
	s.Close()
	for b.Loop() {
		s, err := Open(path, Options{})
		if err != nil {
			b.Fatal(err)
		}
		s.Close()
	}
}
