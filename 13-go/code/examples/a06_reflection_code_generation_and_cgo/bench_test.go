package main

import (
	"fmt"
	"strings"
	"testing"
	"unsafe"
)

func BenchmarkCheck(b *testing.B) {
	form := SignUp{Name: "Ada", Age: 36}
	b.Run("reflect", func(b *testing.B) {
		b.ReportAllocs()
		for b.Loop() {
			Check(form)
		}
	})
	b.Run("by hand", func(b *testing.B) {
		b.ReportAllocs()
		for b.Loop() {
			form.CheckByHand()
		}
	})
}

func BenchmarkString(b *testing.B) {
	data := []byte(strings.Repeat("x", 10_000))
	b.Run("copy", func(b *testing.B) {
		b.ReportAllocs()
		for b.Loop() {
			keep = string(data)
		}
	})
	b.Run("unsafe", func(b *testing.B) {
		b.ReportAllocs()
		for b.Loop() {
			keep = unsafe.String(unsafe.SliceData(data), len(data))
		}
	})
}

var keep string

// go test -bench='Call|Sum' ./examples/a06...
func BenchmarkCall(b *testing.B) {
	b.Run("C", func(b *testing.B) {
		for b.Loop() {
			addInC(1, 2)
		}
	})
	b.Run("Go", func(b *testing.B) {
		for b.Loop() {
			addInGo(1, 2)
		}
	})
}

func BenchmarkSum(b *testing.B) {
	for _, n := range []int{10, 100_000} {
		v := make([]int32, n)
		b.Run(fmt.Sprint("C/", n), func(b *testing.B) {
			for b.Loop() {
				Sum(v)
			}
		})
		b.Run(fmt.Sprint("Go/", n), func(b *testing.B) {
			for b.Loop() {
				sumInGo(v)
			}
		})
	}
}
