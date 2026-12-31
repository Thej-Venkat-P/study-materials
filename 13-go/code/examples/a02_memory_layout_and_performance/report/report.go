// Package report adds up the times in the log of a web server, in three versions.
package report

import (
	"fmt"
	"regexp"
	"strconv"
	"strings"
)

// V1 is the first version. It is correct.
func V1(lines []string) (map[string]int, error) {
	totals := map[string]int{}
	for _, line := range lines {
		pattern := regexp.MustCompile(`^(\w+) (\S+) (\d+) (\d+)ms$`)
		m := pattern.FindStringSubmatch(line)
		if m == nil {
			return nil, fmt.Errorf("bad line %q", line)
		}
		ms, err := strconv.Atoi(m[4])
		if err != nil {
			return nil, fmt.Errorf("bad line %q: %w", line, err)
		}
		totals[m[2]] += ms
	}
	return totals, nil
}

var pattern = regexp.MustCompile(`^(\w+) (\S+) (\d+) (\d+)ms$`)

// V2 compiles the pattern only once.
func V2(lines []string) (map[string]int, error) {
	totals := map[string]int{}
	for _, line := range lines {
		m := pattern.FindStringSubmatch(line)
		if m == nil {
			return nil, fmt.Errorf("bad line %q", line)
		}
		ms, err := strconv.Atoi(m[4])
		if err != nil {
			return nil, fmt.Errorf("bad line %q: %w", line, err)
		}
		totals[m[2]] += ms
	}
	return totals, nil
}

// V3 cuts the line at the spaces and needs no pattern.
func V3(lines []string) (map[string]int, error) {
	totals := map[string]int{}
	for _, line := range lines {
		_, rest, _ := strings.Cut(line, " ") // the method
		path, rest, _ := strings.Cut(rest, " ")
		_, last, _ := strings.Cut(rest, " ") // the status
		digits, ok := strings.CutSuffix(last, "ms")
		ms, err := strconv.Atoi(digits)
		if !ok || err != nil {
			return nil, fmt.Errorf("bad line %q", line)
		}
		totals[path] += ms
	}
	return totals, nil
}

// Lines makes n lines of a log.
func Lines(n int) []string {
	paths := []string{"/", "/shop", "/shop/cart", "/login", "/static/app.js"}
	lines := make([]string, n)
	for i := range lines {
		lines[i] = fmt.Sprintf("GET %s 200 %dms", paths[i%len(paths)], i%97)
	}
	return lines
}
