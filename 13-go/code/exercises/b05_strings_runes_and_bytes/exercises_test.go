package b05

import (
	"strings"
	"testing"
)

func TestReverse(t *testing.T) {
	tests := []struct{ s, want string }{
		{"abc", "cba"},
		{"", ""},
		{"Grüße", "eßürG"},
		{"世界!", "!界世"},
	}
	for _, tc := range tests {
		if got := Reverse(tc.s); got != tc.want {
			t.Errorf("Reverse(%q) = %q, want %q", tc.s, got, tc.want)
		}
	}
}

func TestInitials(t *testing.T) {
	tests := []struct{ name, want string }{
		{"Ada Lovelace", "AL"},
		{"  Ödön   von Horváth ", "ÖvH"},
		{"Go", "G"},
		{"", ""},
	}
	for _, tc := range tests {
		if got := Initials(tc.name); got != tc.want {
			t.Errorf("Initials(%q) = %q, want %q", tc.name, got, tc.want)
		}
	}
}

func TestSumList(t *testing.T) {
	tests := []struct {
		text    string
		want    int
		wantErr bool
	}{
		{"3, 4,5", 12, false},
		{" -7 ", -7, false},
		{"3, four, 5", 0, true},
		{"3,,5", 0, true},
		{"", 0, true},
	}
	for _, tc := range tests {
		got, err := SumList(tc.text)
		if got != tc.want || (err != nil) != tc.wantErr {
			t.Errorf("SumList(%q) = %d, error %v, want %d, an error: %t", tc.text, got, err, tc.want, tc.wantErr)
		}
	}
}

func TestShorten(t *testing.T) {
	tests := []struct {
		s    string
		n    int
		want string
	}{
		{"Grüße aus Köln", 5, "Grüße…"},
		{"Grüße", 5, "Grüße"},
		{"Grüße", 10, "Grüße"},
		{"日本語", 2, "日本…"},
		{"tea", 0, "…"},
		{"", 0, ""},
	}
	for _, tc := range tests {
		if got := Shorten(tc.s, tc.n); got != tc.want {
			t.Errorf("Shorten(%q, %d) = %q, want %q", tc.s, tc.n, got, tc.want)
		}
	}
}

func TestEncode(t *testing.T) {
	tests := []struct{ s, want string }{
		{"aaab", "a3b1"},
		{"abc", "a1b1c1"},
		{"ßßü", "ß2ü1"},
		{strings.Repeat("x", 12), "x12"},
		{"aabaa", "a2b1a2"},
		{"", ""},
	}
	for _, tc := range tests {
		if got := Encode(tc.s); got != tc.want {
			t.Errorf("Encode(%q) = %q, want %q", tc.s, got, tc.want)
		}
	}
}

func TestIsPalindrome(t *testing.T) {
	tests := []struct {
		s    string
		want bool
	}{
		{"Never odd or even", true},
		{"A man, a plan, a canal: Panama!", true},
		{"été", true},
		{"Été 2 été", true},
		{"tea", false},
		{"12 3 21", true},
		{"?!", true},
		{"", true},
	}
	for _, tc := range tests {
		if got := IsPalindrome(tc.s); got != tc.want {
			t.Errorf("IsPalindrome(%q) = %t, want %t", tc.s, got, tc.want)
		}
	}
	long := strings.Repeat("Été, ", 1000)
	if n := testing.AllocsPerRun(10, func() { IsPalindrome(long) }); n != 0 {
		t.Errorf("IsPalindrome allocates %v times, want 0", n)
	}
}
