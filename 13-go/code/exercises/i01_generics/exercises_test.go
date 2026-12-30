package i01

import (
	"errors"
	"maps"
	"slices"
	"strings"
	"testing"
	"time"
)

func TestLast(t *testing.T) {
	if got, ok := Last([]string{"a", "b"}); got != "b" || !ok {
		t.Errorf(`Last([a b]) = %q, %t, want "b", true`, got, ok)
	}
	if got, ok := Last([]int{7}); got != 7 || !ok {
		t.Errorf("Last([7]) = %d, %t, want 7, true", got, ok)
	}
	if got, ok := Last([]int{}); got != 0 || ok {
		t.Errorf("Last([]) = %d, %t, want 0, false", got, ok)
	}
}

type drink struct {
	name  string
	price int
}

func TestMaxBy(t *testing.T) {
	menu := []drink{{"tea", 3}, {"coffee", 4}, {"juice", 4}, {"water", 1}}
	if got, ok := MaxBy(menu, func(d drink) int { return d.price }); got.name != "coffee" || !ok {
		t.Errorf("largest price: got %v, %t, want {coffee 4}, true", got, ok)
	}
	if got, ok := MaxBy(menu, func(d drink) string { return d.name }); got.name != "water" || !ok {
		t.Errorf("last name: got %v, %t, want {water 1}, true", got, ok)
	}
	if got, ok := MaxBy([]int{-5, -2, -9}, func(n int) int { return n }); got != -2 || !ok {
		t.Errorf("only negative keys: got %d, %t, want -2, true", got, ok)
	}
	if _, ok := MaxBy(nil, func(d drink) int { return d.price }); ok {
		t.Error("an empty slice has no largest value, but ok is true")
	}
}

func TestGroupBy(t *testing.T) {
	words := []string{"tea", "milk", "fig", "rice", "egg"}
	got := GroupBy(words, func(w string) int { return len(w) })
	want := map[int][]string{3: {"tea", "fig", "egg"}, 4: {"milk", "rice"}}
	if !maps.EqualFunc(got, want, slices.Equal[[]string]) {
		t.Errorf("by length: got %v, want %v", got, want)
	}
	odd := GroupBy([]int{1, 2, 3}, func(n int) bool { return n%2 == 1 })
	if !slices.Equal(odd[true], []int{1, 3}) || !slices.Equal(odd[false], []int{2}) {
		t.Errorf("odd numbers: got %v, want map[false:[2] true:[1 3]]", odd)
	}
}

func TestSet(t *testing.T) {
	a := NewSet(1, 2, 3, 2)
	b := NewSet(2, 3, 4)
	if len(a) != 3 {
		t.Fatalf("NewSet(1, 2, 3, 2) has %d values, want 3", len(a))
	}
	if !a.Has(1) || a.Has(4) {
		t.Errorf("a.Has(1) = %t, a.Has(4) = %t, want true, false", a.Has(1), a.Has(4))
	}
	if got, want := a.Intersect(b), NewSet(2, 3); !maps.Equal(got, want) {
		t.Errorf("Intersect = %v, want %v", got, want)
	}
	if len(a) != 3 || len(b) != 3 {
		t.Errorf("Intersect changed its inputs: a = %v, b = %v", a, b)
	}
	var none Set[string]
	if none.Has("x") {
		t.Error(`the zero value of a set has "x"`)
	}
}

type tags []string

func TestUnique(t *testing.T) {
	in := tags{"go", "rust", "go", "python", "rust"}
	got := Unique(in)
	if want := []string{"go", "rust", "python"}; !slices.Equal(got, want) {
		t.Errorf("Unique(%v) = %v, want %v", in, got, want)
	}
	if _, ok := any(got).(tags); !ok {
		t.Errorf("the result has type %T, want %T", got, in)
	}
}

func TestSettings(t *testing.T) {
	var s Settings
	s.Put("port", 8080)
	s.Put("wait", 2*time.Second)
	s.Put("name", "shop")

	if port, err := s.Get[int]("port"); port != 8080 || err != nil {
		t.Errorf(`Get[int]("port") = %d, %v, want 8080, nil`, port, err)
	}
	if wait, err := s.Get[time.Duration]("wait"); wait != 2*time.Second || err != nil {
		t.Errorf(`Get[time.Duration]("wait") = %v, %v, want 2s, nil`, wait, err)
	}
	if _, err := s.Get[string]("color"); !errors.Is(err, ErrMissing) {
		t.Errorf(`Get[string]("color"): the error is %v, want one that wraps %q`, err, ErrMissing)
	}
	n, err := s.Get[int]("name")
	if err == nil || errors.Is(err, ErrMissing) || n != 0 {
		t.Fatalf(`Get[int]("name") = %d, %v, want 0 and an error about the type`, n, err)
	}
	if text := err.Error(); !strings.Contains(text, "string") || !strings.Contains(text, "int") {
		t.Errorf("the error %q doesn't name both types", text)
	}
}
