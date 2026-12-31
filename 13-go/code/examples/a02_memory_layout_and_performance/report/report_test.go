package report

import (
	"maps"
	"testing"
)

var versions = []struct {
	name string
	f    func([]string) (map[string]int, error)
}{{"1", V1}, {"2", V2}, {"3", V3}}

func TestVersions(t *testing.T) {
	lines := Lines(500)
	want, err := V1(lines)
	if err != nil {
		t.Fatal(err)
	}
	for _, v := range versions {
		got, err := v.f(lines)
		if err != nil || !maps.Equal(got, want) {
			t.Errorf("V%s: %v, %v, want %v", v.name, got, err, want)
		}
		if _, err := v.f([]string{"GET / 200 fast"}); err == nil {
			t.Errorf("V%s accepts a bad line", v.name)
		}
	}
}

// BenchmarkReport analyses 1,000 lines per round.
func BenchmarkReport(b *testing.B) {
	lines := Lines(1000)
	for _, v := range versions {
		b.Run("v="+v.name, func(b *testing.B) {
			b.ReportAllocs()
			for b.Loop() {
				if _, err := v.f(lines); err != nil {
					b.Fatal(err)
				}
			}
		})
	}
}
