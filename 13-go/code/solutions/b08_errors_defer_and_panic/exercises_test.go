package b08

import (
	"errors"
	"fmt"
	"io/fs"
	"slices"
	"strconv"
	"strings"
	"testing"
)

func TestParsePort(t *testing.T) {
	if got, err := ParsePort("8080"); got != 8080 || err != nil {
		t.Errorf(`ParsePort("8080") = (%d, %v), want (8080, nil)`, got, err)
	}
	tests := []struct {
		text string
		want error
	}{
		{"0", ErrPortRange},
		{"65536", ErrPortRange},
		{"-1", ErrPortRange},
		{"http", strconv.ErrSyntax},
		{"99999999999999999999", strconv.ErrRange},
	}
	for _, tc := range tests {
		_, err := ParsePort(tc.text)
		if !errors.Is(err, tc.want) {
			t.Errorf("ParsePort(%q): errors.Is(%v, %q) is false", tc.text, err, tc.want)
			continue
		}
		if !strings.Contains(err.Error(), tc.text) {
			t.Errorf("ParsePort(%q): the text %q doesn't show the input", tc.text, err)
		}
	}
}

func TestParsePorts(t *testing.T) {
	got, err := ParsePorts([]string{"80", "x", "443", "0"})
	if !slices.Equal(got, []int{80, 443}) {
		t.Errorf("ports = %v, want [80 443]", got)
	}
	if !errors.Is(err, strconv.ErrSyntax) || !errors.Is(err, ErrPortRange) {
		t.Errorf("err = %v, want both problems in it", err)
	}
	if got, err := ParsePorts([]string{"22"}); err != nil || !slices.Equal(got, []int{22}) {
		t.Errorf("ParsePorts([22]) = (%v, %v), want ([22], nil)", got, err)
	}
}

func TestFieldError(t *testing.T) {
	inner := errors.New("too short")
	err := fmt.Errorf("sign up: %w", &FieldError{Field: "password", Err: inner})
	if want := "sign up: password: too short"; err.Error() != want {
		t.Errorf("text = %q, want %q", err, want)
	}
	if !errors.Is(err, inner) {
		t.Error("errors.Is doesn't find the error inside the FieldError")
	}
	if got := WrongField(err); got != "password" {
		t.Errorf("WrongField = %q, want %q", got, "password")
	}
	for _, other := range []error{nil, inner} {
		if got := WrongField(other); got != "" {
			t.Errorf("WrongField(%v) = %q, want an empty string", other, got)
		}
	}
}

var (
	errDisk  = errors.New("disk full")
	errClose = errors.New("close failed")
)

// fakeFile stands for a file whose Write or Close can fail.
type fakeFile struct {
	writeErr, closeErr error
	text               string
	closed             int
}

func (f *fakeFile) Write(p []byte) (int, error) {
	if f.writeErr != nil {
		return 0, f.writeErr
	}
	f.text += string(p)
	return len(p), nil
}

func (f *fakeFile) Close() error {
	f.closed++
	return f.closeErr
}

func TestSave(t *testing.T) {
	tests := []struct {
		name string
		file fakeFile
		want []error
	}{
		{"all is well", fakeFile{}, nil},
		{"write fails", fakeFile{writeErr: errDisk}, []error{errDisk}},
		{"close fails", fakeFile{closeErr: errClose}, []error{errClose}},
		{"both fail", fakeFile{writeErr: errDisk, closeErr: errClose}, []error{errDisk, errClose}},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			f := tc.file
			err := Save(&f, "milk")
			if len(tc.want) == 0 && err != nil {
				t.Errorf("err = %v, want nil", err)
			}
			for _, want := range tc.want {
				if !errors.Is(err, want) {
					t.Errorf("err = %v, want %q in it", err, want)
				}
			}
			if f.closed != 1 {
				t.Errorf("Close was called %d times, want once", f.closed)
			}
		})
	}
}

func TestSafely(t *testing.T) {
	if err := Safely(func() {}); err != nil {
		t.Errorf("without a panic: err = %v, want nil", err)
	}
	if err := Safely(func() { panic("no milk") }); err == nil || !strings.Contains(err.Error(), "no milk") {
		t.Errorf(`panic("no milk"): err = %v, want its text in the error`, err)
	}
	if err := Safely(func() { panic(fs.ErrNotExist) }); !errors.Is(err, fs.ErrNotExist) {
		t.Errorf("panic(fs.ErrNotExist): errors.Is doesn't find it in %v", err)
	}
	var m map[string]int
	if err := Safely(func() { m["a"] = 1 }); err == nil {
		t.Error("writing to a nil map: err = nil, want an error")
	}
}

func TestRetry(t *testing.T) {
	errNetwork := errors.New("network down")
	tests := []struct {
		name    string
		results []error // what f returns, one after another
		n       int
		calls   int
		want    error
	}{
		{"works at once", []error{nil}, 3, 1, nil},
		{"works the third time", []error{errNetwork, errNetwork, nil}, 3, 3, nil},
		{"never works", []error{errNetwork, errNetwork, errNetwork}, 3, 3, errNetwork},
		{"permanent", []error{errNetwork, fmt.Errorf("wrong password: %w", ErrPermanent), nil}, 3, 2, ErrPermanent},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			calls := 0
			err := Retry(tc.n, func() error {
				calls++
				if calls > len(tc.results) {
					return nil
				}
				return tc.results[calls-1]
			})
			if calls != tc.calls {
				t.Errorf("f was called %d times, want %d", calls, tc.calls)
			}
			if !errors.Is(err, tc.want) {
				t.Errorf("err = %v, want %v in it", err, tc.want)
			}
			if tc.want != nil && err != nil && !strings.Contains(err.Error(), strconv.Itoa(tc.calls)) {
				t.Errorf("the text %q doesn't say that there were %d attempts", err, tc.calls)
			}
		})
	}
}
