package b07

import (
	"errors"
	"fmt"
	"io"
	"strings"
	"testing"
)

func TestMoney(t *testing.T) {
	tests := []struct {
		m    Money
		want string
	}{
		{1250, "€12.50"},
		{7, "€0.07"},
		{0, "€0.00"},
		{-5, "-€0.05"},
		{-1999, "-€19.99"},
	}
	for _, tc := range tests {
		if got := fmt.Sprint(tc.m); got != tc.want {
			t.Errorf("fmt.Sprint(Money(%d)) = %q, want %q", int(tc.m), got, tc.want)
		}
	}
}

type door struct{ closed bool }

func (d *door) Close() error {
	d.closed = true
	return nil
}

func TestCloseAll(t *testing.T) {
	a, b := &door{}, &door{}
	if got := CloseAll([]any{a, "text", nil, 3, b}); got != 2 {
		t.Errorf("CloseAll closed %d values, want 2", got)
	}
	if !a.closed || !b.closed {
		t.Errorf("closed: first door %t, second door %t, want true and true", a.closed, b.closed)
	}
}

func TestDescribe(t *testing.T) {
	tests := []struct {
		v    any
		want string
	}{
		{nil, "nothing"},
		{true, "yes"},
		{false, "no"},
		{42, "number 42"},
		{2.5, "number 2.5"},
		{"tea", "text of 3 bytes"},
		{[]string{"a", "b"}, "list of 2"},
		{errors.New("no milk"), "error: no milk"},
		{struct{}{}, "unknown type struct {}"},
	}
	for _, tc := range tests {
		if got := Describe(tc.v); got != tc.want {
			t.Errorf("Describe(%#v) = %q, want %q", tc.v, got, tc.want)
		}
	}
}

type brokenWriter struct{}

func (brokenWriter) Write([]byte) (int, error) { return 0, errors.New("disk full") }

func TestUpperWriter(t *testing.T) {
	var out strings.Builder
	w := NewUpperWriter(&out)
	n, err := fmt.Fprintf(w, "tea: %d ", 3)
	if n != 7 || err != nil {
		t.Errorf("Fprintf returned (%d, %v), want (7, nil)", n, err)
	}
	if _, err := io.WriteString(w, "milk"); err != nil {
		t.Errorf("WriteString: %v", err)
	}
	if got, want := out.String(), "TEA: 3 MILK"; got != want {
		t.Errorf("the inner writer got %q, want %q", got, want)
	}
	data := []byte("cup")
	if _, err := w.Write(data); err != nil || string(data) != "cup" {
		t.Errorf("Write must not change its argument: %q, error %v", data, err)
	}
	if _, err := NewUpperWriter(brokenWriter{}).Write([]byte("x")); err == nil {
		t.Error("the error of the inner writer got lost")
	}
}

func TestCheckPassword(t *testing.T) {
	if err := CheckPassword("long enough"); err != nil {
		t.Errorf("a good password gives a non-nil error of type %T", err)
	}
	err := CheckPassword("short")
	if e, ok := err.(*LengthError); !ok || e == nil || e.Got != 5 {
		t.Errorf("CheckPassword(short) = %#v, want a *LengthError with Got 5", err)
	}
}

// fakeLoader stands for a slow database and writes down every question.
type fakeLoader struct {
	data  map[string]string
	asked []string
}

func (f *fakeLoader) Load(key string) (string, bool) {
	f.asked = append(f.asked, key)
	text, ok := f.data[key]
	return text, ok
}

func TestCached(t *testing.T) {
	db := &fakeLoader{data: map[string]string{"a": "apple", "empty": ""}}
	c := NewCached(db)
	for range 3 {
		if got, ok := c.Load("a"); got != "apple" || !ok {
			t.Errorf(`Load("a") = (%q, %t), want ("apple", true)`, got, ok)
		}
		if got, ok := c.Load("empty"); got != "" || !ok {
			t.Errorf(`Load("empty") = (%q, %t), want ("", true)`, got, ok)
		}
		if got, ok := c.Load("missing"); got != "" || ok {
			t.Errorf(`Load("missing") = (%q, %t), want ("", false)`, got, ok)
		}
	}
	if len(db.asked) != 3 {
		t.Errorf("the inner loader was asked %d times: %v, want 3 times", len(db.asked), db.asked)
	}
}
