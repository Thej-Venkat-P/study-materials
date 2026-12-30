package main

import (
	"container/list"
	"fmt"
	"testing"
)

// One value in, one value out, while size values wait in the queue.
//
//	go test -bench Queue -benchmem ./examples/d06...
func BenchmarkQueue(b *testing.B) {
	for _, size := range []int{4, 10_000} {
		b.Run(fmt.Sprintf("slice q[1:]/size=%d", size), func(b *testing.B) {
			q := make([]int, size)
			for b.Loop() {
				q = append(q, 1)
				q = q[1:]
			}
		})
		b.Run(fmt.Sprintf("ring buffer/size=%d", size), func(b *testing.B) {
			var q Deque[int]
			for range size {
				q.PushBack(1)
			}
			for b.Loop() {
				q.PushBack(1)
				q.PopFront()
			}
		})
		b.Run(fmt.Sprintf("container list/size=%d", size), func(b *testing.B) {
			q := list.New()
			for range size {
				q.PushBack(1)
			}
			for b.Loop() {
				q.PushBack(1)
				q.Remove(q.Front())
			}
		})
		b.Run(fmt.Sprintf("copy down/size=%d", size), func(b *testing.B) {
			q := make([]int, size)
			for b.Loop() {
				q = append(q, 1)
				copy(q, q[1:]) // like pop(0) in Python
				q = q[:len(q)-1]
			}
		})
	}
}

func TestDeque(t *testing.T) {
	var d Deque[int]
	var want []int // a plain slice does the same, slowly
	for i := range 1000 {
		switch {
		case i%7 == 3 && len(want) > 0:
			if got := d.PopFront(); got != want[0] {
				t.Fatalf("step %d: PopFront() = %d, want %d", i, got, want[0])
			}
			want = want[1:]
		case i%5 == 2 && len(want) > 0:
			last := len(want) - 1
			if got := d.PopBack(); got != want[last] {
				t.Fatalf("step %d: PopBack() = %d, want %d", i, got, want[last])
			}
			want = want[:last]
		case i%2 == 0:
			d.PushFront(i)
			want = append([]int{i}, want...)
		default:
			d.PushBack(i)
			want = append(want, i)
		}
		if d.Len() != len(want) {
			t.Fatalf("step %d: Len() = %d, want %d", i, d.Len(), len(want))
		}
	}
}
