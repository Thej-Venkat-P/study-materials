//go:build cgo

package main

/*
#include <stdlib.h>
*/
import "C"

import (
	"encoding/json"
	"strings"
	"unsafe"
)

// Bridge 3: these functions can be called from C, and so from Python.
//
//	go build -buildmode=c-shared -o libmatch.so ./examples/a07...

//export GoDistance
func GoDistance(a, b *C.char) C.int {
	return C.int(Distance(C.GoString(a), C.GoString(b))) // GoString copies
}

// GoClosest takes the words as one text with a word per line. The answer is JSON in memory
// from C's malloc, and the caller must give it back with GoFree.
//
//export GoClosest
func GoClosest(query, words *C.char, workers C.int) *C.char {
	m := Closest(Request{C.GoString(query), strings.Fields(C.GoString(words)), int(workers)})
	text, err := json.Marshal(m)
	if err != nil {
		return nil
	}
	return C.CString(string(text))
}

//export GoFree
func GoFree(p *C.char) { C.free(unsafe.Pointer(p)) }

// GoSumSquares reads n numbers directly from the caller's memory, for example a NumPy array.
//
//export GoSumSquares
func GoSumSquares(p *C.double, n C.size_t) C.double {
	var sum float64
	for _, v := range unsafe.Slice((*float64)(p), int(n)) {
		sum += v * v
	}
	return C.double(sum)
}

// GoFirstLetter has a bug: it panics for an empty text.
//
//export GoFirstLetter
func GoFirstLetter(s *C.char) C.int { return C.int(C.GoString(s)[0]) }

// throughC makes the same calls that Python makes.
func throughC(query, words string) string {
	q, w := C.CString(query), C.CString(words)
	defer C.free(unsafe.Pointer(q))
	defer C.free(unsafe.Pointer(w))
	p := GoClosest(q, w, 1)
	defer GoFree(p)
	return C.GoString(p)
}
