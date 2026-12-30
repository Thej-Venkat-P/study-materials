package price

import "testing"

func BenchmarkParse(b *testing.B) {
	b.Run("impl=old", func(b *testing.B) {
		b.ReportAllocs()
		for b.Loop() {
			ParseOld("12.50")
		}
	})
	b.Run("impl=new", func(b *testing.B) {
		b.ReportAllocs()
		for b.Loop() {
			Parse("12.50")
		}
	})
}

func add(a, b int) int { return a + b }

// BenchmarkAddOldStyle measures nothing: the compiler may remove a call whose result nobody uses.
func BenchmarkAddOldStyle(b *testing.B) {
	for range b.N {
		add(1, 2)
	}
}

// BenchmarkAdd keeps the call.
func BenchmarkAdd(b *testing.B) {
	for b.Loop() {
		add(1, 2)
	}
}
