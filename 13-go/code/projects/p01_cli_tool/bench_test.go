package main

import (
	"fmt"
	"io"
	"os"
	"testing"
)

// go test ./projects/p01... -run ^$ -bench Workers
func BenchmarkWorkers(b *testing.B) {
	files := makeFiles(b, 12, 50_000)
	var size int64
	for _, path := range files {
		info, err := os.Stat(path)
		if err != nil {
			b.Fatal(err)
		}
		size += info.Size()
	}
	for _, workers := range []int{1, 2, 4, 8} {
		b.Run(fmt.Sprint(workers), func(b *testing.B) {
			b.SetBytes(size)
			o := GrepOptions{Pattern: "number 96", Files: files, Workers: workers}
			for b.Loop() {
				if _, err := grep(io.Discard, o); err != nil {
					b.Fatal(err)
				}
			}
		})
	}
}
