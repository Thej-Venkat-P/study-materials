//go:build cgo

package main

/*
#cgo CFLAGS: -O3
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

static int64_t sum(const int32_t *v, size_t n) {
	int64_t total = 0;
	for (size_t i = 0; i < n; i++) total += v[i];
	return total;
}

static int add(int a, int b) { return a + b; }
*/
import "C"

import "unsafe"

const sumVersion = "C"

// Sum adds the numbers in C.
func Sum(v []int32) int64 {
	// C gets a pointer to our memory, and only for the time of this call.
	return int64(C.sum((*C.int32_t)(unsafe.SliceData(v)), C.size_t(len(v))))
}

// Length asks the C library for the length of a text.
func Length(s string) int {
	c := C.CString(s) // malloc and copy; the garbage collector knows nothing about it
	defer C.free(unsafe.Pointer(c))
	return int(C.strlen(c))
}

func addInC(a, b int) int { return int(C.add(C.int(a), C.int(b))) }
