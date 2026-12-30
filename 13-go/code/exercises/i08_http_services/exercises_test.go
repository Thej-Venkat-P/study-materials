package i08

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"log/slog"
	"net/http"
	"net/http/httptest"
	"strings"
	"sync"
	"testing"
)

// send passes a request to h without a network.
func send(h http.Handler, method, target, body string) *httptest.ResponseRecorder {
	req := httptest.NewRequest(method, target, strings.NewReader(body))
	if body != "" {
		req.Header.Set("Content-Type", "application/json")
	}
	rec := httptest.NewRecorder()
	h.ServeHTTP(rec, req)
	return rec
}

func TestHello(t *testing.T) {
	tests := []struct {
		method, target string
		status         int
		body           string // "" means: any text
	}{
		{"GET", "/hello/Ada", 200, "Hello, Ada!"},
		{"GET", "/hello/Bob?lang=de", 200, "Hallo, Bob!"},
		{"POST", "/hello/Ada", 405, ""},
		{"GET", "/hello", 404, ""},
		{"GET", "/hello/Ada/Bob", 404, ""},
	}
	for _, tc := range tests {
		rec := send(Hello(), tc.method, tc.target, "")
		got := strings.TrimSpace(rec.Body.String())
		if rec.Code != tc.status || (tc.body != "" && got != tc.body) {
			t.Errorf("%s %s: got %d %q, want %d %q", tc.method, tc.target, rec.Code, got, tc.status, tc.body)
		}
	}
}

func TestReadNote(t *testing.T) {
	const js = "application/json"
	tests := []struct {
		name, contentType, body string
		text                    string
		status                  int
	}{
		{"good", js, `{"text": "buy milk"}`, "buy milk", 200},
		{"with charset", js + "; charset=utf-8", `{"text": "tea"}`, "tea", 200},
		{"a form", "application/x-www-form-urlencoded", `text=tea`, "", 415},
		{"no type", "", `{"text": "tea"}`, "", 415},
		{"no JSON", js, `tea`, "", 400},
		{"unknown field", js, `{"txt": "tea"}`, "", 400},
		{"empty text", js, `{"text": ""}`, "", 400},
		{"too large", js, `{"text": "` + strings.Repeat("x", 1000) + `"}`, "", 413},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			req := httptest.NewRequest("POST", "/notes", strings.NewReader(tc.body))
			req.Header.Set("Content-Type", tc.contentType)
			text, status := ReadNote(httptest.NewRecorder(), req)
			if text != tc.text || status != tc.status {
				t.Errorf("got %q, %d, want %q, %d", text, status, tc.text, tc.status)
			}
		})
	}
}

func TestRequireToken(t *testing.T) {
	h := RequireToken("open-sesame", http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		fmt.Fprint(w, "the secret")
	}))
	tests := []struct {
		header string
		status int
	}{
		{"Bearer open-sesame", 200},
		{"Bearer open-sesam", 401},
		{"Bearer ", 401},
		{"open-sesame", 401},
		{"", 401},
	}
	for _, tc := range tests {
		req := httptest.NewRequest("GET", "/", nil)
		req.Header.Set("Authorization", tc.header)
		rec := httptest.NewRecorder()
		h.ServeHTTP(rec, req)
		if rec.Code != tc.status {
			t.Errorf("Authorization %q: status %d, want %d", tc.header, rec.Code, tc.status)
		}
		if tc.status == 401 {
			if strings.Contains(rec.Body.String(), "secret") {
				t.Errorf("Authorization %q: the handler behind it ran: %q", tc.header, rec.Body)
			}
			if got := rec.Header().Get("WWW-Authenticate"); got != "Bearer" {
				t.Errorf("Authorization %q: header WWW-Authenticate is %q, want Bearer", tc.header, got)
			}
		}
	}
}

func TestLogRequests(t *testing.T) {
	tests := []struct {
		name    string
		handler http.HandlerFunc
		status  int
	}{
		{"explicit status", func(w http.ResponseWriter, r *http.Request) { w.WriteHeader(404) }, 404},
		{"only a body", func(w http.ResponseWriter, r *http.Request) { fmt.Fprint(w, "hi") }, 200},
		{"nothing at all", func(w http.ResponseWriter, r *http.Request) {}, 200},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			var out strings.Builder
			rec := send(LogRequests(slog.New(slog.NewJSONHandler(&out, nil)), tc.handler), "GET", "/tea", "")
			if rec.Code != tc.status {
				t.Errorf("the client got status %d, want %d", rec.Code, tc.status)
			}
			var line struct {
				Msg, Method, Path string
				Status            int
			}
			if err := json.Unmarshal([]byte(out.String()), &line); err != nil {
				t.Fatalf("want one JSON line in the log, got %q", out.String())
			}
			if line.Msg != "request" || line.Method != "GET" || line.Path != "/tea" || line.Status != tc.status {
				t.Errorf("logged %+v, want request GET /tea %d", line, tc.status)
			}
		})
	}
}

// transport answers requests of a client without a network.
type transport func(*http.Request) (*http.Response, error)

func (f transport) RoundTrip(r *http.Request) (*http.Response, error) { return f(r) }

type closeRecorder struct {
	io.Reader
	closed bool
}

func (c *closeRecorder) Close() error { c.closed = true; return nil }

func TestFetchNote(t *testing.T) {
	tests := []struct {
		name    string
		status  int
		body    string
		want    Note
		wantErr bool
	}{
		{"good", 200, `{"id": 7, "text": "tea"}`, Note{7, "tea"}, false},
		{"not found, but the body is JSON", 404, `{"error": "no such note"}`, Note{}, true},
		{"broken server", 500, `oops`, Note{}, true},
		{"no JSON", 200, `<html>`, Note{}, true},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			body := &closeRecorder{Reader: strings.NewReader(tc.body)}
			client := &http.Client{Transport: transport(func(r *http.Request) (*http.Response, error) {
				return &http.Response{StatusCode: tc.status, Status: http.StatusText(tc.status), Body: body, Request: r}, nil
			})}
			got, err := FetchNote(t.Context(), client, "http://notes.example/7")
			if got != tc.want || (err != nil) != tc.wantErr {
				t.Errorf("got %+v, %v, want %+v, error: %t", got, err, tc.want, tc.wantErr)
			}
			if !body.closed {
				t.Error("the body wasn't closed")
			}
		})
	}
	ctx, cancel := context.WithCancel(t.Context())
	cancel()
	client := &http.Client{Transport: transport(func(r *http.Request) (*http.Response, error) {
		return nil, r.Context().Err()
	})}
	if _, err := FetchNote(ctx, client, "http://notes.example/7"); !errors.Is(err, context.Canceled) {
		t.Errorf("cancelled context: got error %v, want %v", err, context.Canceled)
	}
}

func TestNotes(t *testing.T) {
	h := NewNotes()
	steps := []struct {
		method, target, body string
		status               int
		want                 string // "" means: any text
	}{
		{"GET", "/notes", "", 200, `[]`},
		{"POST", "/notes", `{"text": "tea"}`, 201, `{"id":1,"text":"tea"}`},
		{"POST", "/notes", `{"text": "milk"}`, 201, `{"id":2,"text":"milk"}`},
		{"POST", "/notes", `{"text": ""}`, 400, ""},
		{"GET", "/notes/2", "", 200, `{"id":2,"text":"milk"}`},
		{"DELETE", "/notes/2", "", 204, ""},
		{"DELETE", "/notes/2", "", 404, ""},
		{"GET", "/notes/2", "", 404, ""},
		{"GET", "/notes/tea", "", 404, ""},
		{"POST", "/notes", `{"text": "bread"}`, 201, `{"id":3,"text":"bread"}`},
		{"GET", "/notes", "", 200, `[{"id":1,"text":"tea"},{"id":3,"text":"bread"}]`},
	}
	for i, s := range steps {
		rec := send(h, s.method, s.target, s.body)
		got := strings.TrimSpace(rec.Body.String())
		if rec.Code != s.status || (s.want != "" && got != s.want) {
			t.Fatalf("step %d, %s %s %s: got %d %s, want %d %s", i+1, s.method, s.target, s.body, rec.Code, got, s.status, s.want)
		}
	}
	rec := send(h, "POST", "/notes", `{"text": "jam"}`)
	if got := rec.Header().Get("Location"); got != "/notes/4" {
		t.Errorf("header Location is %q, want /notes/4", got)
	}
	if got := rec.Header().Get("Content-Type"); got != "application/json" {
		t.Errorf("header Content-Type is %q, want application/json", got)
	}
}

func TestNotesAtTheSameTime(t *testing.T) {
	h := NewNotes()
	var wg sync.WaitGroup
	for range 50 {
		wg.Go(func() { send(h, "POST", "/notes", `{"text": "tea"}`) })
	}
	wg.Wait()
	var all []Note
	if err := json.Unmarshal(send(h, "GET", "/notes", "").Body.Bytes(), &all); err != nil || len(all) != 50 {
		t.Fatalf("%d notes after 50 requests at the same time, error %v", len(all), err)
	}
	for i, n := range all {
		if n.ID != i+1 {
			t.Fatalf("note %d in the list has ID %d", i+1, n.ID)
		}
	}
}
