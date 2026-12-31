//go:build !cgo

package main

const sumVersion = "Go"

// Sum adds the numbers. This file replaces sum_cgo.go when there's no C compiler.
func Sum(v []int32) int64 { return sumInGo(v) }

// Length returns the length of a text.
func Length(s string) int { return len(s) }

func addInC(a, b int) int { return addInGo(a, b) }
