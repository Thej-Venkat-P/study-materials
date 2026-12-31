// Package a05 holds the reference solutions for "Services in production".
package a05

import (
	"context"
	"errors"
	"fmt"
	"net/http"
	"os"
	"slices"
	"strconv"
	"strings"
	"sync"
	"time"
)

// ReadSecret returns the secret with this name. It is either in the environment variable
// NAME, or in a file whose path is in NAME_FILE. A line break at the end of the file doesn't
// belong to the secret. Both set, none set or an unreadable file is an error that says the name.
func ReadSecret(getenv func(string) string, name string) (string, error) {
	value, path := getenv(name), getenv(name+"_FILE")
	switch {
	case value != "" && path != "":
		return "", fmt.Errorf("%s and %s_FILE are both set", name, name)
	case value != "":
		return value, nil
	case path == "":
		return "", fmt.Errorf("%s: missing", name)
	}
	data, err := os.ReadFile(path)
	if err != nil {
		return "", fmt.Errorf("%s_FILE: %w", name, err)
	}
	return strings.TrimRight(string(data), "\r\n"), nil
}

// Secret is a text that must not end up in a log.
type Secret string

const hidden = "[hidden]"

func (Secret) String() string { return hidden }

// GoString is what %#v prints.
func (Secret) GoString() string { return hidden }

// MarshalText is what encoding/json and slog use.
func (Secret) MarshalText() ([]byte, error) { return []byte(hidden), nil }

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
	return RoundTripFunc(func(r *http.Request) (*http.Response, error) {
		if id := ID(r.Context()); id != "" && r.Header.Get("X-Request-ID") == "" {
			r = r.Clone(r.Context())
			r.Header.Set("X-Request-ID", id)
		}
		return next.RoundTrip(r)
	})
}

// CheckAll runs all checks at the same time and returns the errors of those that failed, by name.
// A check that hasn't answered after limit has failed with context.DeadlineExceeded, and
// CheckAll doesn't wait for it any longer, even if the check ignores its context.
func CheckAll(ctx context.Context, limit time.Duration, checks map[string]func(context.Context) error) map[string]error {
	ctx, cancel := context.WithTimeout(ctx, limit)
	defer cancel()
	type result struct {
		name string
		err  error
	}
	results := make(chan result, len(checks)) // room for all: nobody blocks after we have left
	for name, check := range checks {
		go func() { results <- result{name, check(ctx)} }()
	}

	failed := map[string]error{}
	for name := range checks {
		failed[name] = context.DeadlineExceeded // until we know better
	}
	for range checks {
		select {
		case r := <-results:
			delete(failed, r.name)
			if r.err != nil {
				failed[r.name] = r.err
			}
		case <-ctx.Done():
			return failed
		}
	}
	return failed
}

// Histogram counts values in ranges. Many goroutines may use it at the same time.
type Histogram struct {
	mu     sync.Mutex
	bounds []float64
	counts []int // counts[i]: values up to bounds[i] and above bounds[i-1]; the last one: all larger
	sum    float64
}

// NewHistogram returns a histogram with these upper bounds, in ascending order.
func NewHistogram(bounds ...float64) *Histogram {
	return &Histogram{bounds: slices.Clone(bounds), counts: make([]int, len(bounds)+1)}
}

// Observe adds a value. A value that equals a bound belongs to that bound.
func (h *Histogram) Observe(v float64) {
	i, _ := slices.BinarySearch(h.bounds, v)
	h.mu.Lock()
	defer h.mu.Unlock()
	h.counts[i]++
	h.sum += v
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
	h.mu.Lock()
	defer h.mu.Unlock()
	var b strings.Builder
	fmt.Fprintf(&b, "# TYPE %s histogram\n", name)
	total := 0
	for i, bound := range h.bounds {
		total += h.counts[i]
		fmt.Fprintf(&b, "%s_bucket{le=\"%v\"} %d\n", name, bound, total)
	}
	total += h.counts[len(h.bounds)]
	fmt.Fprintf(&b, "%s_bucket{le=\"+Inf\"} %d\n", name, total)
	fmt.Fprintf(&b, "%s_sum %v\n%s_count %d\n", name, h.sum, name, total)
	return b.String()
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
	for n := 0; ; n++ {
		res, err := t.Next.RoundTrip(r)
		if n+1 >= t.Attempts || !repeatable(r, res, err) {
			return res, err
		}
		pause := t.Pause(n)
		if res != nil {
			if s, err := strconv.Atoi(res.Header.Get("Retry-After")); err == nil && s >= 0 {
				pause = time.Duration(s) * time.Second
			}
			res.Body.Close()
		}
		select {
		case <-time.After(pause):
		case <-r.Context().Done():
			return nil, r.Context().Err()
		}
	}
}

func repeatable(r *http.Request, res *http.Response, err error) bool {
	if r.Method != http.MethodGet && r.Method != http.MethodHead {
		return false
	}
	if err != nil {
		return !errors.Is(err, context.Canceled)
	}
	return slices.Contains([]int{429, 502, 503, 504}, res.StatusCode)
}
