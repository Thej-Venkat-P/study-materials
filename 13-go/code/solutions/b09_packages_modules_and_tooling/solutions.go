// Package b09 holds the reference solutions for "Packages, modules and tooling".
package b09

import (
	"cmp"
	"errors"
	"maps"
	"slices"
	"strconv"
	"strings"
	"unicode"
	"unicode/utf8"
)

// Exported says whether other packages can use a name.
func Exported(name string) bool {
	first, _ := utf8.DecodeRuneInString(name)
	return unicode.IsUpper(first)
}

// ImportPath returns the path that you import for a module at a version such as "v2.1.0".
func ImportPath(module, version string) string {
	major, _, _ := strings.Cut(version, ".")
	if major == "v0" || major == "v1" {
		return module
	}
	return module + "/" + major
}

// CompareVersions returns -1 if a is older than b, 0 if both are equal, and +1 if a is newer.
// Versions look like "v1.10.0" or "v1.2.0-rc.1". A version with a hyphen is a pre-release and
// older than the same version without it. Two pre-releases of one version are compared as text.
func CompareVersions(a, b string) int {
	numbersA, preA, isPreA := strings.Cut(strings.TrimPrefix(a, "v"), "-")
	numbersB, preB, isPreB := strings.Cut(strings.TrimPrefix(b, "v"), "-")
	if c := slices.Compare(numbers(numbersA), numbers(numbersB)); c != 0 {
		return c
	}
	switch {
	case isPreA && !isPreB:
		return -1
	case !isPreA && isPreB:
		return 1
	}
	return cmp.Compare(preA, preB)
}

// numbers turns "1.10.0" into [1 10 0].
func numbers(version string) []int {
	var out []int
	for part := range strings.SplitSeq(version, ".") {
		n, _ := strconv.Atoi(part)
		out = append(out, n)
	}
	return out
}

// MayImport says whether the package importer may import the package path,
// following the rule for folders called internal.
func MayImport(importer, path string) bool {
	parts := strings.Split(path, "/")
	for i, part := range slices.Backward(parts) {
		if part == "internal" { // the last one decides
			parent := strings.Join(parts[:i], "/")
			return importer == parent || strings.HasPrefix(importer, parent+"/")
		}
	}
	return true
}

// ErrCycle says that packages import each other in a circle.
var ErrCycle = errors.New("import cycle")

// InitOrder returns the order in which Go initialises the packages. The map holds
// the imports of every package. If there is a circle, the error is ErrCycle.
func InitOrder(imports map[string][]string) ([]string, error) {
	waiting := slices.Sorted(maps.Keys(imports))
	var order []string
	for len(waiting) > 0 {
		i := slices.IndexFunc(waiting, func(pkg string) bool {
			return !slices.ContainsFunc(imports[pkg], func(dep string) bool {
				return !slices.Contains(order, dep)
			})
		})
		if i < 0 {
			return nil, ErrCycle // everybody waits for somebody
		}
		order = append(order, waiting[i])
		waiting = slices.Delete(waiting, i, i+1)
	}
	return order, nil
}

// Module is a module at one version.
type Module struct {
	Path, Version string
}

// SelectVersions finds the version of every module in the build with minimal version selection.
// main lists what the main module requires, and requires holds the go.mod of all other modules.
func SelectVersions(main []Module, requires map[Module][]Module) map[string]string {
	selected := map[string]string{}
	seen := map[Module]bool{}
	todo := slices.Clone(main)
	for len(todo) > 0 {
		m := todo[len(todo)-1]
		todo = todo[:len(todo)-1]
		if seen[m] {
			continue
		}
		seen[m] = true
		if old, ok := selected[m.Path]; !ok || CompareVersions(m.Version, old) > 0 {
			selected[m.Path] = m.Version
		}
		todo = append(todo, requires[m]...)
	}
	return selected
}
