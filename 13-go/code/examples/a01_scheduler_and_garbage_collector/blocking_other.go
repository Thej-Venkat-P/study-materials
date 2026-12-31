//go:build !unix

package main

// blockInSystemCalls does nothing here: the experiment needs Unix pipes.
func blockInSystemCalls(int) (release func()) { return func() {} }
