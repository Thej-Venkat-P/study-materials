package main

import (
	"context"
	"errors"
	"log/slog"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
	"testing/synctest"
	"time"
)

func TestCreate(t *testing.T) {
	tests := []struct {
		name, body string
		status     int
	}{
		{"good", `{"title": "Emma"}`, http.StatusCreated},
		{"no title", `{}`, http.StatusBadRequest},
		{"no JSON", `Emma`, http.StatusBadRequest},
		{"too large", `{"title": "` + strings.Repeat("x", 2000) + `"}`, http.StatusRequestEntityTooLarge},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			h := newHandler(&Shelf{}, slog.New(slog.DiscardHandler))
			rec := httptest.NewRecorder()
			h.ServeHTTP(rec, httptest.NewRequest("POST", "/books", strings.NewReader(tc.body)))
			if rec.Code != tc.status {
				t.Errorf("status %d, want %d, body %s", rec.Code, tc.status, rec.Body)
			}
		})
	}
}

// A client that waits 300 ms for a handler that needs a second: the test itself needs no time.
func TestTimeout(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		srv := httptest.NewTestServer(t, newHandler(&Shelf{}, slog.New(slog.DiscardHandler)))
		client := srv.Client() // sends every address to srv
		ctx, cancel := context.WithTimeout(t.Context(), 300*time.Millisecond)
		defer cancel()
		req, err := http.NewRequestWithContext(ctx, "GET", "http://example.com/slow", nil)
		if err != nil {
			t.Fatal(err)
		}
		start := time.Now()
		_, err = client.Do(req)
		if !errors.Is(err, context.DeadlineExceeded) {
			t.Errorf("got %v, want a timeout", err)
		}
		if took := time.Since(start); took != 300*time.Millisecond {
			t.Errorf("took %v, want 300ms", took)
		}
	})
}
