// Package words holds the greetings. Only packages below greet may import it.
package words

import "fmt"

func init() { fmt.Println("init: words") }

// ByLanguage maps a language code to its greeting.
var ByLanguage = map[string]string{"en": "Hello", "de": "Hallo", "fr": "Bonjour"}
