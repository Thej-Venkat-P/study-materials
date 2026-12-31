// Package a05 holds the exercises for "Services in production".
// Solve the places marked with TODO, then run
//
//	go test ./exercises/a05...
//
// The tests need no network, and pauses run on a fake clock.
package a05

import (
	"context"
	"net/http"
	"time"
)

// ReadSecret returns the secret with this name. It is either in the environment variable
// NAME, or in a file whose path is in NAME_FILE. A line break at the end of the file doesn't
// belong to the secret. Both set, none set or an unreadable file is an error that says the name.
func ReadSecret(getenv func(string) string, name string) (string, error) {
	return "", nil // TODO: exercise 1
}

// Secret is a text that must not end up in a log.
type Secret string

// TODO: exercise 2, this one method isn't enough. Add what is missing.

func (Secret) String() string { return "[hidden]" }

type idKey struct{}

// WithID returns a context that carries a request ID.
func WithID(ctx context.Context, id string) context.Context {
	return context.WithValue(ctx, idKey{}, id)
}

// ID returns the request ID of the context, or "".
func ID(ctx context.Context) string {
	id, _ := ctx.Value(idKey{}).(string)
	return id
}

// RoundTripFunc is a function that works as an http.RoundTripper, like http.HandlerFunc for handlers.
type RoundTripFunc func(*http.Request) (*http.Response, error)

// RoundTrip calls f.
func (f RoundTripFunc) RoundTrip(r *http.Request) (*http.Response, error) { return f(r) }

// ForwardID puts the request ID of the context into the header X-Request-ID of every outgoing
// request. A header that is already there stays. The rules of http.RoundTripper forbid
// changing the request of the caller.
func ForwardID(next http.RoundTripper) http.RoundTripper {
	return next // TODO: exercise 3
}

// CheckAll runs all checks at the same time and returns the errors of those that failed, by name.
// A check that hasn't answered after limit has failed with context.DeadlineExceeded, and
// CheckAll doesn't wait for it any longer, even if the check ignores its context.
func CheckAll(ctx context.Context, limit time.Duration, checks map[string]func(context.Context) error) map[string]error {
	return nil // TODO: exercise 4
}

// Histogram counts values in ranges. Many goroutines may use it at the same time.
type Histogram struct {
	// TODO: exercise 5
}

// NewHistogram returns a histogram with these upper bounds, in ascending order.
func NewHistogram(bounds ...float64) *Histogram {
	return &Histogram{} // TODO: exercise 5
}

// Observe adds a value. A value that equals a bound belongs to that bound.
func (h *Histogram) Observe(v float64) {
	// TODO: exercise 5
}

// Text returns the histogram in the text format of Prometheus, without HELP:
//
//	# TYPE wait_seconds histogram
//	wait_seconds_bucket{le="0.1"} 2
//	wait_seconds_bucket{le="1"} 5
//	wait_seconds_bucket{le="+Inf"} 6
//	wait_seconds_sum 4.25
//	wait_seconds_count 6
//
// Each bucket also counts everything in the buckets before it.
func (h *Histogram) Text(name string) string {
	return "" // TODO: exercise 5
}

// Retry repeats requests that failed for a reason that may go away.
type Retry struct {
	Next     http.RoundTripper
	Attempts int                       // how many attempts in all, at least 1
	Pause    func(n int) time.Duration // the pause after attempt n (0, 1, …)
}

// RoundTrip sends the request, up to t.Attempts times:
//   - Only GET and HEAD are repeated.
//   - Worth another attempt: an error of t.Next, and the status codes 429, 502, 503 and 504.
//   - If the answer has the header Retry-After with a number of seconds, that is the pause.
//   - The body of an answer that is thrown away gets closed.
//   - After the last attempt the caller gets what it brought, an answer or an error.
//   - If the context ends during a pause, RoundTrip returns the error of the context at once.
func (t *Retry) RoundTrip(r *http.Request) (*http.Response, error) {
	return t.Next.RoundTrip(r) // TODO: exercise 6
}
