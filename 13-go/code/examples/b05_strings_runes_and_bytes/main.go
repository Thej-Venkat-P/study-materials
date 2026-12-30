// Strings, runes and bytes: a runnable tour of the lesson.
//
//	go run ./examples/b05...
package main

import (
	"fmt"
	"strconv"
	"strings"
	"unicode"
	"unicode/utf8"
	"unsafe"
)

func main() {
	bytesInside()
	rangeRunes()
	readOnly()
	conversions()
	building()
	stringsPackage()
	numbers()
	verbs()
	literals()
	looksLikeOne()
}

func bytesInside() {
	fmt.Println("== 1. a string is a row of bytes ==")
	s := "Grüße"
	fmt.Println(len(s), utf8.RuneCountInString(s))
	fmt.Println(s[0], s[2], s[3])
	fmt.Printf("% x\n", s)
	fmt.Println("header:", unsafe.Sizeof(s), "bytes")
}

func rangeRunes() {
	fmt.Println("\n== 2. range gives characters ==")
	for i, r := range "Grüße" {
		fmt.Printf("%d:%c ", i, r)
	}
	fmt.Println()
	r := 'ü'
	fmt.Printf("%T %d %c %U, %d bytes\n", r, r, r, r, utf8.RuneLen(r))
	fmt.Println(unicode.IsLetter(r), unicode.IsDigit(r), string(unicode.ToUpper(r)))
}

func readOnly() {
	fmt.Println("\n== 3. slicing cuts bytes ==")
	s := "Grüße"
	fmt.Printf("%q %q\n", s[:4], s[:3])
	fmt.Println(utf8.ValidString(s[:4]), utf8.ValidString(s[:3]))
	for i, r := range s[:3] {
		fmt.Printf("%d:%U ", i, r)
	}
	fmt.Println()
}

func conversions() {
	fmt.Println("\n== 4. []byte and []rune ==")
	s := "Grüße"
	b := []byte(s) // a copy of the bytes
	b[0] = 'g'
	fmt.Println(string(b), s, len(b))
	r := []rune(s) // one int32 per character
	r[2] = 'u'
	fmt.Println(string(r), string(r[:3]), len(r))
}

func building() {
	fmt.Println("\n== 5. building a string ==")
	var b strings.Builder // the zero value is ready to use
	for i := range 5 {
		if i > 0 {
			b.WriteString(", ")
		}
		fmt.Fprintf(&b, "%d", i*i)
	}
	b.WriteByte('.')
	b.WriteRune('✓')
	fmt.Println(b.String(), b.Len())
	fmt.Println(strings.Join([]string{"tea", "milk", "bread"}, ", "))
}

func stringsPackage() {
	fmt.Println("\n== 6. the strings package ==")
	line := "  name = Ada = admin  "
	key, value, found := strings.Cut(line, "=")
	fmt.Printf("%q %q %t\n", strings.TrimSpace(key), strings.TrimSpace(value), found)
	fmt.Printf("%q\n", strings.Split("a,b,,c", ","))
	fmt.Printf("%q\n", strings.Fields("  two   words "))
	fmt.Println(strings.Contains("seafood", "foo"), strings.Index("seafood", "foo"), strings.Count("cheese", "e"))
	fmt.Println(strings.HasPrefix("b05.md", "b0"), strings.TrimSuffix("b05.md", ".md"))
	fmt.Println(strings.ReplaceAll("a-b-c", "-", "+"), strings.Repeat("=", 5), strings.ToUpper("grüße"))
	fmt.Println(strings.EqualFold("Go", "GO"), "Zebra" < "apple")
}

func numbers() {
	fmt.Println("\n== 7. text to numbers and back ==")
	n, err := strconv.Atoi("42")
	fmt.Println(n+1, err)
	_, err = strconv.Atoi("12a")
	fmt.Println(err)
	_, err = strconv.Atoi("99999999999999999999")
	fmt.Println(err)
	f, _ := strconv.ParseFloat("2.5", 64)
	x, _ := strconv.ParseInt("ff", 16, 64)
	ok, _ := strconv.ParseBool("true")
	fmt.Println(f*2, x, ok)
	fmt.Println(strconv.Itoa(65)+"!", string(rune(65))+"!", strconv.Quote("tab\t"))
}

type user struct {
	Name string
	Age  int
}

func verbs() {
	fmt.Println("\n== 8. fmt verbs ==")
	u := user{"Ada", 36}
	fmt.Printf("%v | %+v | %#v\n", u, u, u)
	fmt.Printf("[%5d] [%-5d] [%05d]\n", 42, 42, 42)
	fmt.Printf("[%8.2f] [%-8s] [%8s] [%q]\n", 3.14159, "tea", "tea", "tea")
	fmt.Printf("%x %b %c %U %t %T %%\n", 255, 5, 'ß', 'ß', true, u)
}

func literals() {
	fmt.Println("\n== 9. two kinds of quotes for text ==")
	path := `C:\new\table` // raw: a backslash is a backslash
	fmt.Println(path, len("\n"), len(`\n`))
	query := `SELECT name
FROM users`
	fmt.Println(query)
}

func looksLikeOne() {
	fmt.Println("\n== 10. one character, several runes ==")
	one, two := "é", "e\u0301" // the second one is e plus an accent
	fmt.Println(one, two, one == two)
	fmt.Println(utf8.RuneCountInString(one), utf8.RuneCountInString(two))
}
