package main

// Deque is a queue with two ends. It stores its values in a ring: behind the
// last place of the buffer comes the first one. The zero value is ready to use.
type Deque[T any] struct {
	buf  []T
	head int // place of the front value
	size int
}

func (d *Deque[T]) Len() int { return d.size }

// at turns "the i-th value from the front" into a place in the buffer.
func (d *Deque[T]) at(i int) int { return (d.head + i) % len(d.buf) }

func (d *Deque[T]) Front() T { return d.buf[d.at(0)] }
func (d *Deque[T]) Back() T  { return d.buf[d.at(d.size-1)] }

func (d *Deque[T]) grow() {
	if d.size < len(d.buf) {
		return
	}
	bigger := make([]T, max(4, 2*len(d.buf)))
	n := copy(bigger, d.buf[d.head:]) // from the front to the end of the buffer
	copy(bigger[n:], d.buf[:d.head])  // and the part that had wrapped around
	d.buf, d.head = bigger, 0
}

func (d *Deque[T]) PushBack(v T) {
	d.grow()
	d.buf[d.at(d.size)] = v
	d.size++
}

func (d *Deque[T]) PushFront(v T) {
	d.grow()
	d.head = (d.head - 1 + len(d.buf)) % len(d.buf)
	d.buf[d.head] = v
	d.size++
}

func (d *Deque[T]) PopFront() T {
	v := d.Front()
	var zero T
	d.buf[d.head] = zero // don't keep an old pointer alive
	d.head = (d.head + 1) % len(d.buf)
	d.size--
	return v
}

func (d *Deque[T]) PopBack() T {
	i := d.at(d.size - 1)
	v := d.buf[i]
	var zero T
	d.buf[i] = zero
	d.size--
	return v
}
