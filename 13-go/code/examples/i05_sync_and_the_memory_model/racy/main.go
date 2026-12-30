//go:build racy

// A program with a data race, on purpose. The build tag keeps it out of all
// normal builds and checks. Run it like this:
//
//	go run -tags racy ./examples/i05_sync_and_the_memory_model/racy
//	go run -tags racy -race ./examples/i05_sync_and_the_memory_model/racy
package main

import (
	"fmt"
	"sync"
)

func main() {
	count := 0
	var wg sync.WaitGroup
	for range 2 {
		wg.Go(func() {
			for range 100_000 {
				count++ // read, add 1, write back
			}
		})
	}
	wg.Wait()
	fmt.Println(count)
}
