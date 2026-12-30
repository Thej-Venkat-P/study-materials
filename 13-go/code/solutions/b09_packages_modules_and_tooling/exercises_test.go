package b09

import (
	"errors"
	"maps"
	"slices"
	"testing"
)

func TestExported(t *testing.T) {
	tests := map[string]bool{
		"Hello": true, "X": true, "Élan": true,
		"hello": false, "_Hello": false, "éLAN": false, "": false,
	}
	for _, name := range slices.Sorted(maps.Keys(tests)) {
		if got := Exported(name); got != tests[name] {
			t.Errorf("Exported(%q) = %t, want %t", name, got, tests[name])
		}
	}
}

func TestImportPath(t *testing.T) {
	tests := []struct{ module, version, want string }{
		{"example.com/greet", "v0.3.0", "example.com/greet"},
		{"example.com/greet", "v1.9.2", "example.com/greet"},
		{"example.com/greet", "v2.0.0", "example.com/greet/v2"},
		{"example.com/greet", "v10.1.0", "example.com/greet/v10"},
	}
	for _, tc := range tests {
		if got := ImportPath(tc.module, tc.version); got != tc.want {
			t.Errorf("ImportPath(%q, %q) = %q, want %q", tc.module, tc.version, got, tc.want)
		}
	}
}

func TestCompareVersions(t *testing.T) {
	tests := []struct {
		a, b string
		want int
	}{
		{"v1.2.3", "v1.2.3", 0},
		{"v1.9.0", "v1.10.0", -1},
		{"v2.0.0", "v1.99.99", 1},
		{"v1.2.10", "v1.2.9", 1},
		{"v1.2.0-rc.1", "v1.2.0", -1},
		{"v1.2.0-beta", "v1.2.0-alpha", 1},
		{"v1.2.0-rc.1", "v1.1.9", 1},
	}
	for _, tc := range tests {
		if got := CompareVersions(tc.a, tc.b); got != tc.want {
			t.Errorf("CompareVersions(%q, %q) = %d, want %d", tc.a, tc.b, got, tc.want)
		}
		if got := CompareVersions(tc.b, tc.a); got != -tc.want {
			t.Errorf("CompareVersions(%q, %q) = %d, want %d", tc.b, tc.a, got, -tc.want)
		}
	}
}

func TestMayImport(t *testing.T) {
	tests := []struct {
		importer, path string
		want           bool
	}{
		{"example.com/shop/cart", "example.com/shop/price", true},
		{"example.com/shop/cart", "example.com/shop/internal/db", true},
		{"example.com/shop", "example.com/shop/internal/db", true},
		{"example.com/shop/internal/log", "example.com/shop/internal", true},
		{"example.com/blog", "example.com/shop/internal/db", false},
		{"example.com/shopping", "example.com/shop/internal/db", false},
		{"example.com/shop", "example.com/shop/cart/internal/tax", false},
		{"example.com/blog", "example.com/shop/internals/db", true},
		{"example.com/a", "example.com/a/internal/b/internal/c", false},
	}
	for _, tc := range tests {
		if got := MayImport(tc.importer, tc.path); got != tc.want {
			t.Errorf("MayImport(%q, %q) = %t, want %t", tc.importer, tc.path, got, tc.want)
		}
	}
}

func TestInitOrder(t *testing.T) {
	tests := []struct {
		name    string
		imports map[string][]string
		want    []string
	}{
		{"chain", map[string][]string{"main": {"greet"}, "greet": {"words"}, "words": nil},
			[]string{"words", "greet", "main"}},
		{"by import path", map[string][]string{"main": {"z", "b"}, "z": nil, "b": nil},
			[]string{"b", "z", "main"}},
		{"first ready package", map[string][]string{"a": {"z"}, "b": nil, "main": {"a", "b"}, "z": nil},
			[]string{"b", "z", "a", "main"}},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			got, err := InitOrder(tc.imports)
			if err != nil || !slices.Equal(got, tc.want) {
				t.Errorf("InitOrder(%v) = (%v, %v), want (%v, nil)", tc.imports, got, err, tc.want)
			}
		})
	}
	circle := map[string][]string{"main": {"a"}, "a": {"b"}, "b": {"a"}}
	if _, err := InitOrder(circle); !errors.Is(err, ErrCycle) {
		t.Errorf("InitOrder(%v): err = %v, want %v", circle, err, ErrCycle)
	}
}

func TestSelectVersions(t *testing.T) {
	m := func(path, version string) Module { return Module{path, version} }
	requires := map[Module][]Module{
		m("a", "v1.2.0"): {m("c", "v1.3.0")},
		m("b", "v1.2.0"): {m("c", "v1.4.0")},
		m("b", "v1.9.0"): {m("c", "v1.9.0")}, // newer, but nobody asks for it
		m("c", "v1.3.0"): {m("d", "v1.2.0")},
		m("c", "v1.4.0"): {m("d", "v1.2.0")},
		m("e", "v1.0.0"): {m("f", "v1.10.0")},
		m("f", "v1.9.0"): {m("e", "v1.0.0")}, // e and f require each other
	}
	tests := []struct {
		name string
		main []Module
		want map[string]string
	}{
		{"nothing", nil, map[string]string{}},
		{"two ways to c", []Module{m("a", "v1.2.0"), m("b", "v1.2.0")},
			map[string]string{"a": "v1.2.0", "b": "v1.2.0", "c": "v1.4.0", "d": "v1.2.0"}},
		{"circle and v1.10", []Module{m("f", "v1.9.0")},
			map[string]string{"e": "v1.0.0", "f": "v1.10.0"}},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			got := SelectVersions(tc.main, requires)
			if got == nil || !maps.Equal(got, tc.want) {
				t.Errorf("SelectVersions(%v) = %v, want %v", tc.main, got, tc.want)
			}
		})
	}
}
