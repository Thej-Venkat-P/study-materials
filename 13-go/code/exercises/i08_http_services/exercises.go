// Package i08 holds the exercises for "HTTP services".
// Solve the places marked with TODO, then run
//
//	go test ./exercises/i08...
package i08

import (
	"context"
	"encoding/json"
	"log/slog"
	"net/http"
)

// Hello returns a handler with one route:
//
//	GET /hello/Ada          → 200 "Hello, Ada!"
//	GET /hello/Ada?lang=de  → 200 "Hallo, Ada!"
//
// Other methods get 405 and other paths 404.
func Hello() http.Handler {
	return http.NewServeMux() // TODO: exercise 1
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
	return "", 0 // TODO: exercise 2
}

// RequireToken lets only requests with the header "Authorization: Bearer <token>" pass.
// All others get 401 and the header "WWW-Authenticate: Bearer".
func RequireToken(token string, next http.Handler) http.Handler {
	return next // TODO: exercise 3
}

// LogRequests writes one line per request to log, after the answer:
// message "request" with the attributes method, path and status.
func LogRequests(log *slog.Logger, next http.Handler) http.Handler {
	return next // TODO: exercise 4
}

// FetchNote gets a note from another service. This code works on a good day.
func FetchNote(ctx context.Context, client *http.Client, url string) (Note, error) { // TODO: exercise 5, repair it
	res, err := client.Get(url)
	if err != nil {
		return Note{}, err
	}
	var n Note
	err = json.NewDecoder(res.Body).Decode(&n)
	return n, err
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
	return http.NewServeMux() // TODO: exercise 6
}
