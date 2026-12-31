//go:build !cgo

package main

func throughC(query, words string) string { return "cgo is off" }
