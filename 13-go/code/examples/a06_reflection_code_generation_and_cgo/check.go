package main

import (
	"errors"
	"fmt"
	"reflect"
	"strconv"
	"strings"
	"unicode/utf8"
)

// SignUp is a form. The tags say what is allowed, and only Check reads them.
type SignUp struct {
	Name string `check:"required,max=10"`
	Age  int    `check:"max=130"`
	Note string
}

// Check compares every field of a struct with the rules in its tag `check:"..."`.
func Check(v any) error {
	val := reflect.ValueOf(v)
	if val.Kind() != reflect.Struct {
		return fmt.Errorf("check: want a struct, got %T", v)
	}
	var problems []error
	for field, value := range val.Fields() { // an iterator, since Go 1.26
		for rule := range strings.SplitSeq(field.Tag.Get("check"), ",") {
			if err := apply(rule, value); err != nil {
				problems = append(problems, fmt.Errorf("%s: %w", field.Name, err))
			}
		}
	}
	return errors.Join(problems...)
}

func apply(rule string, value reflect.Value) error {
	name, arg, _ := strings.Cut(rule, "=")
	switch name {
	case "": // no tag
		return nil
	case "required":
		if value.IsZero() {
			return errors.New("missing")
		}
		return nil
	case "max":
		limit, err := strconv.Atoi(arg)
		if err != nil {
			return fmt.Errorf("bad rule %q", rule)
		}
		if n := size(value); n > limit {
			return fmt.Errorf("%d is more than %d", n, limit)
		}
		return nil
	}
	return fmt.Errorf("unknown rule %q", rule)
}

func size(value reflect.Value) int {
	switch value.Kind() {
	case reflect.String:
		return utf8.RuneCountInString(value.String())
	case reflect.Int:
		return int(value.Int())
	}
	return 0
}

// CheckByHand applies the same rules to one type, without reflection.
func (s SignUp) CheckByHand() error {
	var problems []error
	if s.Name == "" {
		problems = append(problems, errors.New("name: missing"))
	}
	if n := utf8.RuneCountInString(s.Name); n > 10 {
		problems = append(problems, fmt.Errorf("name: %d is more than 10", n))
	}
	if s.Age > 130 {
		problems = append(problems, fmt.Errorf("age: %d is more than 130", s.Age))
	}
	return errors.Join(problems...)
}
