// Package i08 holds the solutions for "HTTP services".
package i08

import (
	"cmp"
	"context"
	"crypto/subtle"
	"encoding/json/v2"
	"errors"
	"fmt"
	"io"
	"log/slog"
	"maps"
	"mime"
	"net/http"
	"slices"
	"strconv"
	"strings"
	"sync"
)

// Hello returns a handler with one route:
//
//	GET /hello/Ada          → 200 "Hello, Ada!"
//	GET /hello/Ada?lang=de  → 200 "Hallo, Ada!"
//
// Other methods get 405 and other paths 404.
func Hello() http.Handler {
	mux := http.NewServeMux()
	mux.HandleFunc("GET /hello/{name}", func(w http.ResponseWriter, r *http.Request) {
		word := "Hello"
		if r.URL.Query().Get("lang") == "de" {
			word = "Hallo"
		}
		fmt.Fprintf(w, "%s, %s!", word, r.PathValue("name"))
	})
	return mux
}

// Note is a short text with a number.
type Note struct {
	ID   int    `json:"id"`
	Text string `json:"text"`
}

// ReadNote reads {"text": "..."} from the body of a request. It returns the text and 200, or "" and
//
//	415 if the Content-Type isn't application/json (parameters such as charset are fine),
//	413 if the body has more than 1000 bytes,
//	400 if it isn't JSON, has unknown fields, or the text is empty.
func ReadNote(w http.ResponseWriter, r *http.Request) (text string, status int) {
	kind, _, err := mime.ParseMediaType(r.Header.Get("Content-Type"))
	if err != nil || kind != "application/json" {
		return "", http.StatusUnsupportedMediaType
	}
	var in struct {
		Text string `json:"text"`
	}
	body := http.MaxBytesReader(w, r.Body, 1000)
	err = json.UnmarshalRead(body, &in, json.RejectUnknownMembers(true))
	if _, ok := errors.AsType[*http.MaxBytesError](err); ok {
		return "", http.StatusRequestEntityTooLarge
	}
	if err != nil || in.Text == "" {
		return "", http.StatusBadRequest
	}
	return in.Text, http.StatusOK
}

// RequireToken lets only requests with the header "Authorization: Bearer <token>" pass.
// All others get 401 and the header "WWW-Authenticate: Bearer".
func RequireToken(token string, next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		got, ok := strings.CutPrefix(r.Header.Get("Authorization"), "Bearer ")
		if !ok || subtle.ConstantTimeCompare([]byte(got), []byte(token)) != 1 {
			w.Header().Set("WWW-Authenticate", "Bearer")
			http.Error(w, "a valid token is required", http.StatusUnauthorized)
			return
		}
		next.ServeHTTP(w, r)
	})
}

type statusWriter struct {
	http.ResponseWriter
	status int // 0 until the handler has answered
}

func (s *statusWriter) WriteHeader(status int) {
	s.status = cmp.Or(s.status, status) // the first call counts
	s.ResponseWriter.WriteHeader(status)
}

// LogRequests writes one line per request to log, after the answer:
// message "request" with the attributes method, path and status.
func LogRequests(log *slog.Logger, next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		sw := &statusWriter{ResponseWriter: w}
		next.ServeHTTP(sw, r)
		log.Info("request", "method", r.Method, "path", r.URL.Path,
			"status", cmp.Or(sw.status, http.StatusOK))
	})
}

// FetchNote gets a note from another service.
func FetchNote(ctx context.Context, client *http.Client, url string) (Note, error) {
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, url, nil)
	if err != nil {
		return Note{}, err
	}
	res, err := client.Do(req)
	if err != nil {
		return Note{}, err
	}
	defer res.Body.Close()
	if res.StatusCode != http.StatusOK {
		return Note{}, fmt.Errorf("get %s: status %s", url, res.Status)
	}
	var n Note
	if err := json.UnmarshalRead(io.LimitReader(res.Body, 1<<20), &n); err != nil {
		return Note{}, fmt.Errorf("get %s: %w", url, err)
	}
	return n, nil
}

type notes struct {
	mu   sync.Mutex // protects last and byID
	last int
	byID map[int]Note
}

// NewNotes returns a service that keeps notes in memory:
//
//	POST   /notes       {"text": "..."} → 201, the note, and the header Location: /notes/1
//	GET    /notes       → 200, a list sorted by ID, [] if there are none
//	GET    /notes/{id}  → 200 and the note, or 404
//	DELETE /notes/{id}  → 204, or 404
//
// IDs start at 1 and are never used again. Many requests may arrive at the same time.
func NewNotes() http.Handler {
	s := &notes{byID: map[int]Note{}}
	mux := http.NewServeMux()
	mux.HandleFunc("POST /notes", s.create)
	mux.HandleFunc("GET /notes", s.list)
	mux.HandleFunc("GET /notes/{id}", s.get)
	mux.HandleFunc("DELETE /notes/{id}", s.delete)
	return mux
}

func (s *notes) create(w http.ResponseWriter, r *http.Request) {
	text, status := ReadNote(w, r)
	if status != http.StatusOK {
		http.Error(w, http.StatusText(status), status)
		return
	}
	s.mu.Lock()
	s.last++
	n := Note{ID: s.last, Text: text}
	s.byID[n.ID] = n
	s.mu.Unlock() // before writing: a slow client must not block the others

	w.Header().Set("Location", fmt.Sprintf("/notes/%d", n.ID))
	writeJSON(w, http.StatusCreated, n)
}

func (s *notes) list(w http.ResponseWriter, r *http.Request) {
	s.mu.Lock()
	all := slices.Collect(maps.Values(s.byID))
	s.mu.Unlock()
	slices.SortFunc(all, func(a, b Note) int { return cmp.Compare(a.ID, b.ID) })
	writeJSON(w, http.StatusOK, all) // json/v2 writes a nil slice as []
}

func (s *notes) get(w http.ResponseWriter, r *http.Request) {
	id, _ := strconv.Atoi(r.PathValue("id")) // not a number: 0, and there is no note 0
	s.mu.Lock()
	n, ok := s.byID[id]
	s.mu.Unlock()
	if !ok {
		http.NotFound(w, r)
		return
	}
	writeJSON(w, http.StatusOK, n)
}

func (s *notes) delete(w http.ResponseWriter, r *http.Request) {
	id, _ := strconv.Atoi(r.PathValue("id"))
	s.mu.Lock()
	_, ok := s.byID[id]
	delete(s.byID, id)
	s.mu.Unlock()
	if !ok {
		http.NotFound(w, r)
		return
	}
	w.WriteHeader(http.StatusNoContent)
}

func writeJSON(w http.ResponseWriter, status int, v any) {
	data, err := json.Marshal(v)
	if err != nil {
		http.Error(w, "internal error", http.StatusInternalServerError)
		return
	}
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(status)
	w.Write(data)
}
