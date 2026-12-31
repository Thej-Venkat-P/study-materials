//go:build unix

package main

import (
	"sync"
	"syscall"
)

// blockInSystemCalls starts n goroutines that call read(2) directly, behind the back of the
// network poller. The returned function wakes them up and waits for them.
func blockInSystemCalls(n int) (release func()) {
	var wg sync.WaitGroup
	var writers []int
	for range n {
		var fds [2]int
		if err := syscall.Pipe(fds[:]); err != nil {
			panic(err)
		}
		writers = append(writers, fds[1])
		wg.Go(func() {
			defer syscall.Close(fds[0])
			syscall.Read(fds[0], make([]byte, 1)) // blocks the whole thread
		})
	}
	return func() {
		for _, fd := range writers {
			syscall.Close(fd)
		}
		wg.Wait()
	}
}
