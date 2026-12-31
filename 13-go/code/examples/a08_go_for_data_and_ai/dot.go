package main

// Dot multiplies the numbers in pairs and adds up the products.
func Dot(a, b []float32) float32 {
	b = b[:len(a)] // one check here instead of one in every round
	var sum float32
	for i, x := range a {
		sum += x * b[i]
	}
	return sum
}

// Dot4 does the same with four sums, so that the processor can work on four additions at once.
func Dot4(a, b []float32) float32 {
	b = b[:len(a)]
	var s0, s1, s2, s3 float32
	for len(a) >= 4 && len(b) >= 4 {
		s0 += a[0] * b[0]
		s1 += a[1] * b[1]
		s2 += a[2] * b[2]
		s3 += a[3] * b[3]
		a, b = a[4:], b[4:]
	}
	return s0 + s1 + s2 + s3 + Dot(a, b)
}
