// I/O, files, JSON and time: a runnable tour of the lesson.
//
//	go run ./examples/i07...
package main

import (
	"fmt"
	"os"
)

func main() {
	steps := []func() error{
		readByHand, pipeline, lines, buffered, files, root,
		encode, decode, streams, versionTwo, durations, layouts, zones,
	}
	for _, step := range steps {
		if err := step(); err != nil {
			fmt.Fprintln(os.Stderr, "error:", err)
			os.Exit(1)
		}
	}
}
