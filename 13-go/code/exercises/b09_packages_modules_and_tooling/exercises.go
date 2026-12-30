// Package b09 holds the exercises for "Packages, modules and tooling".
// Fill in the functions, then run
//
//	go test ./exercises/b09...
package b09

import "errors"

// Exported says whether other packages can use a name.
func Exported(name string) bool {
	return false // TODO: exercise 1
}

// ImportPath returns the path that you import for a module at a version such as "v2.1.0".
func ImportPath(module, version string) string {
	return "" // TODO: exercise 2
}

// CompareVersions returns -1 if a is older than b, 0 if both are equal, and +1 if a is newer.
// Versions look like "v1.10.0" or "v1.2.0-rc.1". A version with a hyphen is a pre-release and
// older than the same version without it. Two pre-releases of one version are compared as text.
func CompareVersions(a, b string) int {
	return 99 // TODO: exercise 3
}

// MayImport says whether the package importer may import the package path,
// following the rule for folders called internal.
func MayImport(importer, path string) bool {
	return importer == path // TODO: exercise 4
}

// ErrCycle says that packages import each other in a circle.
var ErrCycle = errors.New("import cycle")

// InitOrder returns the order in which Go initialises the packages. The map holds
// the imports of every package. If there is a circle, the error is ErrCycle.
func InitOrder(imports map[string][]string) ([]string, error) {
	return nil, nil // TODO: exercise 5
}

// Module is a module at one version.
type Module struct {
	Path, Version string
}

// SelectVersions finds the version of every module in the build with minimal version selection.
// main lists what the main module requires, and requires holds the go.mod of all other modules.
func SelectVersions(main []Module, requires map[Module][]Module) map[string]string {
	return nil // TODO: exercise 6
}
