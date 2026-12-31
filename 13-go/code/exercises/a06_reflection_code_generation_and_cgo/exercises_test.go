package a06

import (
	"fmt"
	"slices"
	"strings"
	"testing"
	"time"
)

func TestWords(t *testing.T) {
	t.Chdir(t.TempDir()) // the file isn't here
	if got, want := Words(), []string{"tea", "coffee", "milk"}; !slices.Equal(got, want) {
		t.Errorf("Words() = %v, want %v", got, want)
	}
}

func TestDescribe(t *testing.T) {
	type config struct {
		Addr    string
		Key     string `log:"hidden"`
		Workers int    `log:"yes"`
		cache   map[string]int
	}
	tests := []struct {
		in   any
		want string
	}{
		{config{":8080", "hunter2", 4, nil}, "Addr=:8080 Key=[hidden] Workers=4"},
		{struct{ Limit time.Duration }{90 * time.Second}, "Limit=1m30s"},
		{struct{}{}, ""},
		{42, ""},
		{nil, ""},
	}
	for _, tc := range tests {
		if got := Describe(tc.in); got != tc.want {
			t.Errorf("Describe(%#v) = %q, want %q", tc.in, got, tc.want)
		}
	}
}

func TestKeys(t *testing.T) {
	for _, n := range []int{3, 5000} {
		var text strings.Builder
		var want []string
		for i := range n {
			key := fmt.Sprintf("key%04d", i)
			want = append(want, key)
			fmt.Fprintf(&text, "%s=value %d\n", key, i)
		}
		got, err := Keys(strings.NewReader(text.String()))
		if err != nil || len(got) != n {
			t.Fatalf("%d lines: got %d keys and error %v", n, len(got), err)
		}
		for i := range got {
			if got[i] != want[i] {
				t.Errorf("%d lines: key number %d is %q, want %q", n, i, got[i], want[i])
				break
			}
		}
	}
}

func TestLoadEnv(t *testing.T) {
	type config struct {
		Host    string        `env:"HOST"`
		Port    int           `env:"PORT" default:"8080"`
		Debug   bool          `env:"DEBUG" default:"false"`
		Timeout time.Duration `env:"TIMEOUT" default:"5s"`
		Version string
	}
	load := func(dst any, env map[string]string) error {
		return LoadEnv(dst, func(name string) string { return env[name] })
	}

	cfg := config{Version: "1.4"}
	if err := load(&cfg, map[string]string{"HOST": "db", "DEBUG": "true", "TIMEOUT": "1m30s"}); err != nil {
		t.Errorf("a good environment gives the error %v", err)
	}
	if want := (config{"db", 8080, true, 90 * time.Second, "1.4"}); cfg != want {
		t.Errorf("got  %+v\nwant %+v", cfg, want)
	}

	err := load(&config{}, map[string]string{"PORT": "http", "TIMEOUT": "5"})
	if err == nil {
		t.Fatal("no error for a missing HOST, PORT=http and TIMEOUT=5")
	}
	for _, name := range []string{"HOST", "PORT", "TIMEOUT"} {
		if !strings.Contains(err.Error(), name) {
			t.Errorf("the error doesn't mention %s: %v", name, err)
		}
	}

	for _, bad := range []any{
		config{}, // not a pointer
		new(int),
		(*config)(nil),
		nil,
		&struct {
			Rate float64 `env:"RATE" default:"0.5"`
		}{},
		&struct {
			port int `env:"PORT" default:"8080"`
		}{},
	} {
		if err := load(bad, map[string]string{"HOST": "db"}); err == nil {
			t.Errorf("no error for %T", bad)
		}
	}
}
