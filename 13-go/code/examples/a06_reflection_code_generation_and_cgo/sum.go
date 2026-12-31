package main

func sumInGo(v []int32) int64 {
	var total int64
	for _, n := range v {
		total += int64(n)
	}
	return total
}

//go:noinline
func addInGo(a, b int) int { return a + b }
