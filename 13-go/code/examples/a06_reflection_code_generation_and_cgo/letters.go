package main

import (
	"embed"
	"strings"
)

//go:embed letters/*.txt
var letters embed.FS // a small read-only file system inside the binary

func letter(s Status, name string) (string, error) {
	text, err := letters.ReadFile("letters/" + s.String() + ".txt")
	return strings.ReplaceAll(string(text), "{name}", name), err
}
