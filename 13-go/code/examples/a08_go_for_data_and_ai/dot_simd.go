//go:build goexperiment.simd && amd64

package main

import (
	"simd"
	"simd/archsimd"
)

// DotSIMD uses the experimental package simd. Build it with GOEXPERIMENT=simd.
func DotSIMD(a, b []float32) float32 {
	b = b[:len(a)]
	var s0, s1, s2, s3 simd.Float32s // each one holds several numbers
	n := s0.Len()                    // 4, 8 or 16: it depends on the processor
	for len(a) >= 4*n && len(b) >= 4*n {
		s0 = simd.LoadFloat32s(a).MulAdd(simd.LoadFloat32s(b), s0) // a*b + s0
		s1 = simd.LoadFloat32s(a[n:]).MulAdd(simd.LoadFloat32s(b[n:]), s1)
		s2 = simd.LoadFloat32s(a[2*n:]).MulAdd(simd.LoadFloat32s(b[2*n:]), s2)
		s3 = simd.LoadFloat32s(a[3*n:]).MulAdd(simd.LoadFloat32s(b[3*n:]), s3)
		a, b = a[4*n:], b[4*n:]
	}
	var parts [16]float32
	s0.Add(s1).Add(s2.Add(s3)).Store(parts[:])
	if archsimd.X86.AVX() {
		archsimd.ClearAVXUpperBits() // without this line, every call costs about 100 ns more
	}
	sum := Dot(a, b) // the rest
	for _, p := range parts[:n] {
		sum += p
	}
	return sum
}
