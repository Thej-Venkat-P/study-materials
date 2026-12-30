package price

import (
	"flag"
	"os"
	"path/filepath"
	"testing"
)

var update = flag.Bool("update", false, "write the golden files again")

var shopping = []Item{{"tea", 450}, {"bread", 320}, {"voucher", -100}}

func TestReceiptGolden(t *testing.T) {
	golden := filepath.Join("testdata", "receipt.golden")
	got := Receipt(shopping)
	if *update {
		if err := os.WriteFile(golden, []byte(got), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	want, err := os.ReadFile(golden)
	if err != nil {
		t.Fatal(err)
	}
	if got != string(want) {
		t.Errorf("got\n%s\nwant\n%s", got, want)
	}
}

func TestSaveReceipt(t *testing.T) {
	path := filepath.Join(t.TempDir(), "receipt.txt")
	if err := SaveReceipt(path, shopping); err != nil {
		t.Fatal(err)
	}
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != Receipt(shopping) {
		t.Errorf("the file contains %q", data)
	}
	t.Cleanup(func() { t.Log("cleanup runs last") })
	t.Log("end of the test function")
}
