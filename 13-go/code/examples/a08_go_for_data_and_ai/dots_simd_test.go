//go:build goexperiment.simd && amd64

package main

type namedDot struct {
	name string
	dot  func(a, b []float32) float32
}

var dots = []namedDot{{"plain", Dot}, {"four", Dot4}, {"simd", DotSIMD}}
