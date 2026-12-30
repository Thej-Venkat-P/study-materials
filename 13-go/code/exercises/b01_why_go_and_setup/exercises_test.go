package b01

import (
	"runtime"
	"testing"
)

func TestGreeting(t *testing.T) {
	got := Greeting("Ada")
	want := "Hello, Ada!"
	if got != want {
		t.Errorf("Greeting(%q) = %q, want %q", "Ada", got, want)
	}
}

func TestArea(t *testing.T) {
	got := Area(3, 4)
	want := 12
	if got != want {
		t.Errorf("Area(3, 4) = %d, want %d", got, want)
	}
}

func TestReceipt(t *testing.T) {
	if got, want := Receipt("tea", 3, 2.5), "3 x tea = 7.50"; got != want {
		t.Errorf("Receipt(%q, 3, 2.5) = %q, want %q", "tea", got, want)
	}
	if got, want := Receipt("cake", 1, 3.999), "1 x cake = 4.00"; got != want {
		t.Errorf("Receipt(%q, 1, 3.999) = %q, want %q", "cake", got, want)
	}
}

func TestPlatform(t *testing.T) {
	got := Platform()
	want := runtime.GOOS + "/" + runtime.GOARCH
	if got != want {
		t.Errorf("Platform() = %q, want %q", got, want)
	}
}

func TestBinaryName(t *testing.T) {
	if got, want := BinaryName("tool", "windows"), "tool.exe"; got != want {
		t.Errorf("BinaryName(%q, %q) = %q, want %q", "tool", "windows", got, want)
	}
	if got, want := BinaryName("tool", "linux"), "tool"; got != want {
		t.Errorf("BinaryName(%q, %q) = %q, want %q", "tool", "linux", got, want)
	}
}
