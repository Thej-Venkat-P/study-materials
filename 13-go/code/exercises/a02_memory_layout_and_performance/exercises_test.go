package a02

import (
	"runtime"
	"slices"
	"testing"
	"unsafe"
)

func TestOrder(t *testing.T) {
	o := Order{Paid: true, Total: 1 << 40, Country: [2]byte{'I', 'N'}, Items: 1 << 20, Customer: 1 << 40, Gift: true}
	if !o.Paid || !o.Gift || o.Total != o.Customer || o.Items != 1<<20 || o.Country[1] != 'N' {
		t.Errorf("a field has lost its value: %+v", o)
	}
	if size := unsafe.Sizeof(o); size > 24 {
		t.Errorf("an Order has %d bytes, 24 are enough", size)
	}
}

func TestLayout(t *testing.T) {
	b, i32, i64, str := Field{1, 1}, Field{4, 4}, Field{8, 8}, Field{16, 8}
	tests := []struct {
		name    string
		fields  []Field
		offsets []int
		size    int
	}{
		{"one byte", []Field{b}, []int{0}, 1},
		{"byte and int32", []Field{b, i32}, []int{0, 4}, 8},
		{"int32 and byte", []Field{i32, b}, []int{0, 4}, 8},
		{"Loose from the lesson", []Field{b, i64, b, i64, b}, []int{0, 8, 16, 24, 32}, 40},
		{"Tight from the lesson", []Field{i64, i64, b, b, b}, []int{0, 8, 16, 17, 18}, 24},
		{"with a string", []Field{b, b, i32, str, b}, []int{0, 1, 4, 8, 24}, 32},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			offsets, size := Layout(tc.fields)
			if !slices.Equal(offsets, tc.offsets) || size != tc.size {
				t.Errorf("Layout(%v) = %v, %d, want %v, %d", tc.fields, offsets, size, tc.offsets, tc.size)
			}
		})
	}
}

func TestNewGrid(t *testing.T) {
	grid := NewGrid(3, 4)
	if len(grid) != 3 || len(grid[0]) != 4 || len(grid[2]) != 4 {
		t.Fatalf("NewGrid(3, 4) = %v, want 3 rows of 4", grid)
	}
	grid[0][3] = 7
	grid[0] = append(grid[0], 99)
	if grid[1][0] != 0 {
		t.Errorf("an append to row 0 changed row 1 to %v", grid[1])
	}
	var keep [][]float64
	allocs := testing.AllocsPerRun(10, func() { keep = NewGrid(200, 300) })
	if allocs > 2 {
		t.Errorf("NewGrid(200, 300) allocates %v times, want 2 at most", allocs)
	}
	runtime.KeepAlive(keep)
}

func TestParseLine(t *testing.T) {
	line := "GET /shop/cart 200 12ms"
	got, err := ParseLine(line)
	if want := (Entry{"GET", "/shop/cart", 200, 12}); err != nil || got != want {
		t.Errorf("ParseLine(%q) = %+v, %v, want %+v", line, got, err, want)
	}
	for _, bad := range []string{"", "GET", "GET / 200", "GET / 200 12", "GET / ok 12ms", "GET / 200 fastms", "GET / 200 1ms 2ms"} {
		if got, err := ParseLine(bad); err == nil {
			t.Errorf("ParseLine(%q) = %+v, want an error", bad, got)
		}
	}
	if allocs := testing.AllocsPerRun(100, func() { ParseLine(line) }); allocs != 0 {
		t.Errorf("ParseLine allocates %v times per line, want 0", allocs)
	}
}

func TestCountPrimes(t *testing.T) {
	tests := []struct{ n, want int }{
		{0, 0}, {2, 0}, {3, 1}, {10, 4}, {25, 9}, {26, 9}, {100, 25}, {1_000_000, 78_498},
	}
	for _, tc := range tests {
		if got := CountPrimes(tc.n); got != tc.want {
			t.Errorf("CountPrimes(%d) = %d, want %d", tc.n, got, tc.want)
		}
	}
	var before, after runtime.MemStats
	runtime.ReadMemStats(&before)
	count := CountPrimes(10_000_000)
	runtime.ReadMemStats(&after)
	if count != 664_579 {
		t.Errorf("CountPrimes(10000000) = %d, want 664579", count)
	}
	if kb := (after.TotalAlloc - before.TotalAlloc) / 1000; kb > 700 {
		t.Errorf("CountPrimes(10000000) allocated %d KB, 625 KB are enough", kb)
	}
}
