// Package greet builds greetings in several languages.
package greet

import (
	"fmt"

	"example.com/studygo/examples/b09_packages_modules_and_tooling/greet/internal/words"
)

// DefaultLanguage is used when a language is unknown.
const DefaultLanguage = "en"

// Greeter greets people in one language. Create it with New.
type Greeter struct {
	word  string // small letter: visible only in this package
	Count int    // capital letter: visible everywhere
}

func init() { fmt.Println("init: greet") }

// New returns a Greeter for a language code such as "de".
func New(language string) *Greeter {
	return &Greeter{word: lookup(language)}
}

// Hello returns a greeting for name and counts it.
func (g *Greeter) Hello(name string) string {
	g.Count++
	return g.word + ", " + name + "!"
}

// lookup isn't exported.
func lookup(language string) string {
	if w, ok := words.ByLanguage[language]; ok {
		return w
	}
	return words.ByLanguage[DefaultLanguage]
}
