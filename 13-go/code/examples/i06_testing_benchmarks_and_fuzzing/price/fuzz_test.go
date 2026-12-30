package price

import "testing"

// Whatever Format writes, ParseOld should read. It doesn't:
//
//	go test -fuzz=FuzzOldRoundTrip ./examples/i06.../price
func FuzzOldRoundTrip(f *testing.F) {
	f.Add(int32(1250)) // seeds: examples to start from
	f.Add(int32(-320))
	f.Fuzz(func(t *testing.T, cents int32) {
		text := Format(int(cents))
		got, err := ParseOld(text)
		if err != nil || got != int(cents) {
			t.Errorf("Format(%d) = %q, ParseOld gives %d, %v", cents, text, got, err)
		}
	})
}

func FuzzRoundTrip(f *testing.F) {
	f.Add(int32(1250))
	f.Add(int32(-5)) // the input that broke the old version
	f.Fuzz(func(t *testing.T, cents int32) {
		text := Format(int(cents))
		got, err := Parse(text)
		if err != nil || got != int(cents) {
			t.Errorf("Format(%d) = %q, Parse gives %d, %v", cents, text, got, err)
		}
	})
}
