package main

import (
	"encoding/json"
	jsonv2 "encoding/json/v2"
	"fmt"
	"io"
	"strings"
	"time"
)

// Order shows the usual struct tags.
type Order struct {
	ID       int       `json:"id"`
	Customer string    `json:"customer"`
	Note     string    `json:"note,omitempty"` // left out if empty
	Items    []string  `json:"items"`
	Paid     time.Time `json:"paid,omitzero"` // left out if IsZero, since Go 1.24
	Password string    `json:"-"`             // never
	draft    bool      // small letter: invisible for JSON
}

func encode() error {
	fmt.Println("\n== 7. Go to JSON ==")
	o := Order{ID: 7, Customer: "Ada", Items: []string{"tea", "milk"}, Password: "x", draft: true}
	data, err := json.Marshal(o)
	if err != nil {
		return err
	}
	fmt.Println(string(data))

	o.Note, o.Paid = "ring twice", time.Date(2026, 12, 30, 9, 5, 0, 0, time.UTC)
	data, err = json.MarshalIndent(o, "", "  ")
	fmt.Println(string(data))
	return err
}

func decode() error {
	fmt.Println("\n== 8. JSON to Go ==")
	var o Order
	err := json.Unmarshal([]byte(`{"id": 8, "customer": "Bob", "colour": "red"}`), &o)
	fmt.Println(o.ID, o.Customer, o.Items == nil, err)

	err = json.Unmarshal([]byte(`{"id": "eight"}`), &o)
	fmt.Println("wrong type:", err)

	dec := json.NewDecoder(strings.NewReader(`{"id": 8, "colour": "red"}`))
	dec.DisallowUnknownFields()
	fmt.Println("strict:", dec.Decode(&o))

	var v map[string]any // a shape that you don't know
	if err := json.Unmarshal([]byte(`{"id": 9007199254740993, "tags": ["a", null]}`), &v); err != nil {
		return err
	}
	fmt.Printf("%T %.0f %v\n", v["id"], v["id"], v["tags"])
	return nil
}

func streams() error {
	fmt.Println("\n== 9. many JSON values in one stream ==")
	input := strings.NewReader(`{"id": 1, "customer": "Ada"}
{"id": 2, "customer": "Bob"}
`)
	dec := json.NewDecoder(input)
	for {
		var o Order
		err := dec.Decode(&o)
		if err == io.EOF {
			return nil
		}
		if err != nil {
			return err
		}
		fmt.Println(o.ID, o.Customer)
	}
}

func versionTwo() error {
	fmt.Println("\n== 10. encoding/json and encoding/json/v2 ==")
	type page struct {
		Title string   `json:"title"`
		Tags  []string `json:"tags"`
	}
	p := page{Title: "<Tea & Milk>"}
	one, _ := json.Marshal(p)
	two, _ := jsonv2.Marshal(p)
	fmt.Println("v1:", string(one))
	fmt.Println("v2:", string(two))

	for _, text := range []string{`{"TITLE": "tea"}`, `{"title": "a", "title": "b"}`} {
		var a, b page
		err1 := json.Unmarshal([]byte(text), &a)
		err2 := jsonv2.Unmarshal([]byte(text), &b)
		fmt.Printf("%s\n  v1: %q %v\n  v2: %q %v\n", text, a.Title, err1, b.Title, err2)
	}

	var a, b page
	text := `{"title": "tea"} and more`
	err1 := json.NewDecoder(strings.NewReader(text)).Decode(&a)
	err2 := jsonv2.UnmarshalRead(strings.NewReader(text), &b, jsonv2.RejectUnknownMembers(true))
	fmt.Printf("%s\n  v1 decoder: %v\n  v2: %v\n", text, err1, err2)
	return nil
}
