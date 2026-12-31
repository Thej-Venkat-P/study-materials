// Package a06 holds the reference solutions for "Reflection, code generation and cgo".
package a06

import (
	"bufio"
	"cmp"
	_ "embed" // for go:embed with a string
	"errors"
	"fmt"
	"io"
	"reflect"
	"strconv"
	"strings"
	"time"
)

//go:embed words.txt
var wordList string

// Words returns the words of the file words.txt. The program must also work without the file.
func Words() []string {
	return strings.Fields(wordList)
}

// Describe returns the fields of a struct as text, for a log: "Addr=:8080 Key=[hidden]".
// A field with the tag `log:"hidden"` doesn't show its value. Unexported fields are left out.
// The result for anything but a struct is "".
func Describe(v any) string {
	val := reflect.ValueOf(v)
	if val.Kind() != reflect.Struct {
		return ""
	}
	var parts []string
	for field, value := range val.Fields() {
		if !field.IsExported() {
			continue
		}
		text := "[hidden]"
		if field.Tag.Get("log") != "hidden" {
			text = fmt.Sprint(value.Interface())
		}
		parts = append(parts, field.Name+"="+text)
	}
	return strings.Join(parts, " ")
}

// Keys reads lines such as "color=red" and returns the parts before the "=".
func Keys(r io.Reader) ([]string, error) {
	var keys []string
	lines := bufio.NewScanner(r)
	for lines.Scan() {
		line := lines.Bytes()
		for i, c := range line {
			if c == '=' {
				keys = append(keys, string(line[:i])) // a copy: the scanner uses its buffer again
				break
			}
		}
	}
	return keys, lines.Err()
}

// LoadEnv fills the struct that dst points to. The tags of a field say where its value comes from:
//
//	Port int `env:"PORT" default:"8080"`
//
// Fields may be of type string, int, bool and time.Duration. Fields without env stay as they are.
// All problems are reported together, each with the name of its variable: no value and no default,
// a value of the wrong form, a field of another type or an unexported one.
// If dst isn't a pointer to a struct, that is an error too, and never a panic.
func LoadEnv(dst any, getenv func(string) string) error {
	ptr := reflect.ValueOf(dst)
	if ptr.Kind() != reflect.Pointer || ptr.Elem().Kind() != reflect.Struct {
		return fmt.Errorf("LoadEnv: want a pointer to a struct, got %T", dst)
	}
	var problems []error
	for field, value := range ptr.Elem().Fields() {
		name, ok := field.Tag.Lookup("env")
		if !ok {
			continue
		}
		text := cmp.Or(getenv(name), field.Tag.Get("default"))
		if err := set(value, text); err != nil {
			problems = append(problems, fmt.Errorf("%s: %w", name, err))
		}
	}
	return errors.Join(problems...)
}

func set(value reflect.Value, text string) error {
	if !value.CanSet() {
		return errors.New("the field is unexported")
	}
	if text == "" {
		return errors.New("missing")
	}
	switch value.Interface().(type) {
	case string:
		value.SetString(text)
	case int:
		n, err := strconv.Atoi(text)
		if err != nil {
			return err
		}
		value.SetInt(int64(n))
	case bool:
		b, err := strconv.ParseBool(text)
		if err != nil {
			return err
		}
		value.SetBool(b)
	case time.Duration:
		d, err := time.ParseDuration(text)
		if err != nil {
			return err
		}
		value.SetInt(int64(d))
	default:
		return fmt.Errorf("the type %s isn't supported", value.Type())
	}
	return nil
}
