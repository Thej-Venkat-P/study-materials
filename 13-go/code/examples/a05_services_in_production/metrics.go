package main

import (
	"cmp"
	"fmt"
	"maps"
	"net/http"
	"slices"
	"sync"
	"sync/atomic"
)

// metrics counts requests. Prometheus reads the numbers every few seconds.
type metrics struct {
	running  atomic.Int64
	mu       sync.Mutex
	requests map[series]int
}

// series is one line in the output: a combination of label values.
type series struct {
	route  string
	status int
}

func newMetrics() *metrics { return &metrics{requests: map[series]int{}} }

type statusRecorder struct {
	http.ResponseWriter
	status int
}

func (s *statusRecorder) WriteHeader(status int) {
	s.status = status
	s.ResponseWriter.WriteHeader(status)
}

// measure must be the last middleware before the mux, because the mux writes the route into r.
func (m *metrics) measure(mux http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		m.running.Add(1)
		defer m.running.Add(-1)
		rec := &statusRecorder{ResponseWriter: w, status: http.StatusOK}
		mux.ServeHTTP(rec, r)

		route := cmp.Or(r.Pattern, "none") // "GET /orders/{id}", never the real path
		m.mu.Lock()
		defer m.mu.Unlock()
		m.requests[series{route, rec.status}]++
	})
}

// ServeHTTP answers in the text format of Prometheus.
func (m *metrics) ServeHTTP(w http.ResponseWriter, r *http.Request) {
	m.mu.Lock()
	counts := maps.Clone(m.requests)
	m.mu.Unlock()
	keys := slices.SortedFunc(maps.Keys(counts), func(a, b series) int {
		return cmp.Or(cmp.Compare(a.route, b.route), cmp.Compare(a.status, b.status))
	})

	w.Header().Set("Content-Type", "text/plain; version=0.0.4")
	fmt.Fprintln(w, "# HELP http_requests_total Answered requests.")
	fmt.Fprintln(w, "# TYPE http_requests_total counter")
	for _, k := range keys {
		fmt.Fprintf(w, "http_requests_total{route=%q,status=\"%d\"} %d\n", k.route, k.status, counts[k])
	}
	fmt.Fprintln(w, "# HELP http_requests_running Requests in progress.")
	fmt.Fprintln(w, "# TYPE http_requests_running gauge")
	fmt.Fprintln(w, "http_requests_running", m.running.Load())
}
