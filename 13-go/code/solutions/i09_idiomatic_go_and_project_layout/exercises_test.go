package i09

import (
	"errors"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
	"testing"
	"testing/iotest"
)

// noPanic runs f and reports a panic as a normal test error, so that the other tests can go on.
func noPanic(t *testing.T, f func()) {
	defer func() {
		if p := recover(); p != nil {
			t.Errorf("your code panicked: %v", p)
		}
	}()
	f()
}

func TestPrice(t *testing.T) {
	tests := []struct {
		age             int
		member, weekend bool
		want            int
	}{
		{5, false, false, 0},
		{5, true, true, 0},
		{6, false, false, 800},
		{6, true, false, 400},
		{30, false, true, 1000},
		{30, true, true, 600},
	}
	for _, tc := range tests {
		got, err := Price(tc.age, tc.member, tc.weekend)
		if got != tc.want || err != nil {
			t.Errorf("Price(%d, member %t, weekend %t) = %d, %v, want %d", tc.age, tc.member, tc.weekend, got, err, tc.want)
		}
	}
	if _, err := Price(-1, true, true); err == nil {
		t.Error("Price(-1, ...) gives no error")
	}
}

func TestTags(t *testing.T) {
	noPanic(t, func() {
		var tags Tags
		if tags.Has("go") {
			t.Error("an empty set has go")
		}
		tags.Add("go")
		if !tags.Has("go") || tags.Has("rust") {
			t.Errorf("after Add(go): Has(go) = %t, Has(rust) = %t, want true, false", tags.Has("go"), tags.Has("rust"))
		}
	})
}

func TestSum(t *testing.T) {
	for text, want := range map[string]int{"": 0, "5": 5, "1\n2\n\n-4\n": -1} {
		if got, err := Sum(strings.NewReader(text)); got != want || err != nil {
			t.Errorf("Sum(%q) = %d, %v, want %d", text, got, err, want)
		}
	}
	_, err := Sum(strings.NewReader("1\n2\nthree\n"))
	if !errors.Is(err, strconv.ErrSyntax) || !strings.Contains(fmt.Sprint(err), "3") {
		t.Errorf(`the third line is "three": got error %v, want one with the line number that wraps strconv.ErrSyntax`, err)
	}
	broken := errors.New("disk on fire")
	if _, err := Sum(iotest.ErrReader(broken)); !errors.Is(err, broken) {
		t.Errorf("the reader failed with %q, but Sum returned %v", broken, err)
	}

	path := filepath.Join(t.TempDir(), "numbers.txt")
	if err := os.WriteFile(path, []byte("1\nx\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	if _, err := SumFile(path); err == nil {
		t.Error("SumFile ignores a wrong line")
	}
}

func TestNewPool(t *testing.T) {
	tests := []struct {
		name string
		opts []PoolOption
		want Pool
	}{
		{"defaults", nil, Pool{"pool", 4}},
		{"a name", []PoolOption{WithName("mail")}, Pool{"mail", 4}},
		{"both", []PoolOption{WithSize(9), WithName("mail")}, Pool{"mail", 9}},
		{"the last one wins", []PoolOption{WithSize(9), WithSize(2)}, Pool{"pool", 2}},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			noPanic(t, func() {
				got, err := NewPool(tc.opts...)
				if err != nil || got == nil || *got != tc.want {
					t.Errorf("got %v, %v, want %v", got, err, tc.want)
				}
			})
		})
	}
	noPanic(t, func() {
		if got, err := NewPool(WithSize(0)); err == nil || got != nil {
			t.Errorf("WithSize(0): got %v, %v, want nil and an error", got, err)
		}
	})
}

var errNoUser = errors.New("no such user")

// book is a tiny user database. It has only the one method that Invite needs.
type book map[int]string

func (b book) Email(id int) (string, error) {
	if email, ok := b[id]; ok {
		return email, nil
	}
	return "", errNoUser
}

func TestInvite(t *testing.T) {
	users := book{1: "ada@example.com", 3: "cleo@example.com"}
	var out strings.Builder
	if err := Invite(&out, users, 1, 3); err != nil {
		t.Errorf("both users exist, but the error is %v", err)
	}
	if want := "invite ada@example.com\ninvite cleo@example.com\n"; out.String() != want {
		t.Errorf("wrote %q, want %q", out.String(), want)
	}

	out.Reset()
	err := Invite(&out, users, 7, 3)
	if !errors.Is(err, errNoUser) || !strings.Contains(fmt.Sprint(err), "7") {
		t.Errorf("user 7 doesn't exist: got error %v, want one with the number that wraps %q", err, errNoUser)
	}
	if want := "invite cleo@example.com\n"; out.String() != want {
		t.Errorf("after a missing user: wrote %q, want %q", out.String(), want)
	}
	if err := Invite(io.Discard, users); err != nil {
		t.Errorf("no users at all: got error %v", err)
	}
}

func TestCart(t *testing.T) {
	tea, milk, jam := Item{"tea", 450}, Item{"milk", 120}, Item{"jam", 300}

	t.Run("NewCart copies the items", func(t *testing.T) {
		items := []Item{tea, milk}
		c := NewCart("home", items)
		items[0] = jam
		if got := c.Without(1); !slices.Equal(got, []Item{tea}) {
			t.Errorf("the caller changed their own slice, and now the cart has %v, want %v", got, []Item{tea})
		}
	})
	t.Run("SetNote", func(t *testing.T) {
		noPanic(t, func() {
			c := NewCart("home", nil)
			c.SetNote("tea", "green")
			if got := c.Note("tea"); got != "green" {
				t.Errorf("Note(tea) = %q, want green", got)
			}
		})
	})
	t.Run("Rename", func(t *testing.T) {
		c := NewCart("home", nil)
		c.Rename("office")
		if got := c.Name(); got != "office" {
			t.Errorf("Name() = %q after Rename(office)", got)
		}
	})
	t.Run("Without leaves the cart alone", func(t *testing.T) {
		c := NewCart("home", []Item{tea, milk, jam})
		for range 2 { // the second call must give the same result
			if got := c.Without(0); !slices.Equal(got, []Item{milk, jam}) {
				t.Errorf("Without(0) = %v, want %v", got, []Item{milk, jam})
			}
		}
	})
	t.Run("Check", func(t *testing.T) {
		if err := NewCart("home", []Item{tea}).Check(); err != nil {
			t.Errorf("a cart with tea: got an error of type %T that prints as nil, want no error", err)
		}
		err := NewCart("home", nil).Check()
		if e, ok := errors.AsType[*EmptyError](err); !ok || e.Cart != "home" {
			t.Errorf("an empty cart: got %v, want an *EmptyError", err)
		}
	})
}
