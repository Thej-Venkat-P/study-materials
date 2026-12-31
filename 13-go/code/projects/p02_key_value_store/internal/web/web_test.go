package web

import (
	"log/slog"
	"net/http/httptest"
	"path/filepath"
	"strings"
	"testing"

	"example.com/studygo/projects/p02_key_value_store/internal/store"
)

func TestRoutes(t *testing.T) {
	s, err := store.Open(filepath.Join(t.TempDir(), "kv.log"), store.Options{NoSync: true})
	if err != nil {
		t.Fatal(err)
	}
	defer s.Close()
	h := New(s, slog.New(slog.DiscardHandler))

	steps := []struct {
		method, path, body string
		status             int
		answer             string
	}{
		{"GET", "/kv", "", 200, "[]\n"},
		{"PUT", "/kv/city", "Pune", 204, ""},
		{"GET", "/kv/city", "", 200, "Pune"},
		{"PUT", "/kv/city", "two\nlines", 204, ""},
		{"GET", "/kv/city", "", 200, "two\nlines"},
		{"PUT", "/kv/a%2Fb%20c", "", 204, ""}, // the key is "a/b c"
		{"GET", "/kv", "", 200, `["a/b c","city"]` + "\n"},
		{"GET", "/kv?prefix=c", "", 200, `["city"]` + "\n"},
		{"GET", "/kv/nope", "", 404, "no such key\n"},
		{"PUT", "/kv/", "x", 404, "404 page not found\n"},
		{"PUT", "/kv/big", strings.Repeat("x", maxValue+1), 413, "the value is too large\n"},
		{"DELETE", "/kv/city", "", 204, ""},
		{"DELETE", "/kv/city", "", 404, "no such key\n"},
		{"POST", "/compact", "", 204, ""},
		{"GET", "/stats", "", 200, `{"keys":1,"records":1,"bytes":24,"dropped":0}` + "\n"},
		{"POST", "/kv/city", "x", 405, "Method Not Allowed\n"},
	}
	for _, step := range steps { // each one builds on the ones before
		rec := httptest.NewRecorder()
		h.ServeHTTP(rec, httptest.NewRequest(step.method, step.path, strings.NewReader(step.body)))
		if rec.Code != step.status || rec.Body.String() != step.answer {
			t.Errorf("%s %s: got %d %q, want %d %q", step.method, step.path, rec.Code, rec.Body, step.status, step.answer)
		}
	}

	r := httptest.NewRequest("PUT", "/kv/city", strings.NewReader("x"))
	r.Header.Set("Sec-Fetch-Site", "cross-site") // what a browser sends for a foreign page
	rec := httptest.NewRecorder()
	h.ServeHTTP(rec, r)
	if rec.Code != 403 {
		t.Errorf("PUT from a foreign page: status %d, want 403", rec.Code)
	}

	s.Close()
	rec = httptest.NewRecorder()
	h.ServeHTTP(rec, httptest.NewRequest("PUT", "/kv/city", strings.NewReader("x")))
	if rec.Code != 500 || rec.Body.String() != "internal error\n" {
		t.Errorf("PUT on a closed store: got %d %q, want 500 without details", rec.Code, rec.Body)
	}
}
