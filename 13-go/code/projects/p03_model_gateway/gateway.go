package main

import (
	"context"
	"crypto/sha256"
	"encoding/json/v2"
	"errors"
	"fmt"
	"io"
	"log/slog"
	"maps"
	"math"
	"net/http"
	"slices"
	"strconv"
	"strings"
	"sync"
	"time"

	"golang.org/x/sync/singleflight"
	"golang.org/x/time/rate"
)

// Config holds all settings. The keys come from the environment, see main.go.
type Config struct {
	Clients  map[string]string // name of the client → its key
	ModelURL string
	ModelKey string

	Rate      rate.Limit    // requests per second for each client
	Burst     int           // how many may come at once
	Attempts  int           // for one request, the first one included
	Backoff   time.Duration // longest pause before the second attempt
	Timeout   time.Duration // for a whole answer, or between two parts of a stream
	CacheTTL  time.Duration
	CacheSize int
}

// Gateway stands between the clients and the model.
type Gateway struct {
	cfg     Config
	model   *http.Client
	log     *slog.Logger
	clients map[[sha256.Size]byte]*client // by the hash of the key
	budget  budget
	cache   cache
	flights singleflight.Group
	metrics metrics
}

type client struct {
	name  string
	limit *rate.Limiter
}

// New checks the settings. Without keys there is no gateway: an open door is
// never the right answer to a forgotten setting.
func New(cfg Config, model *http.Client, log *slog.Logger) (*Gateway, error) {
	if len(cfg.Clients) == 0 {
		return nil, errors.New("no clients are configured")
	}
	if cfg.ModelKey == "" {
		return nil, errors.New("the key for the model is missing")
	}
	g := &Gateway{
		cfg:     cfg,
		model:   model,
		log:     log,
		clients: map[[sha256.Size]byte]*client{},
		budget:  budget{tokens: maxTokens},
		cache:   cache{ttl: cfg.CacheTTL, size: cfg.CacheSize, entries: map[string]entry{}},
		metrics: metrics{counts: map[string]int{}},
	}
	for name, key := range cfg.Clients {
		hash := sha256.Sum256([]byte(key))
		if name == "" || key == "" || g.clients[hash] != nil {
			return nil, fmt.Errorf("client %q: the name or key is empty, or the key is used twice", name)
		}
		g.clients[hash] = &client{name, rate.NewLimiter(cfg.Rate, cfg.Burst)}
	}
	return g, nil
}

// Handler returns the routes.
func (g *Gateway) Handler() http.Handler {
	mux := http.NewServeMux()
	mux.HandleFunc("POST /generate", g.only(g.generate))
	mux.HandleFunc("GET /metrics", g.only(g.showMetrics))
	return mux
}

// only calls f for known clients and answers everybody else with 401. Because f
// needs a *client, a route without this check doesn't compile.
func (g *Gateway) only(f func(http.ResponseWriter, *http.Request, *client)) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		start := time.Now()
		rec := &recorder{ResponseWriter: w, status: http.StatusOK}
		key, _ := strings.CutPrefix(r.Header.Get("Authorization"), "Bearer ")
		c, ok := g.clients[sha256.Sum256([]byte(key))]
		if ok {
			f(rec, r, c)
		} else {
			c = &client{name: "unknown"}
			rec.Header().Set("WWW-Authenticate", "Bearer")
			http.Error(rec, "unknown key", http.StatusUnauthorized)
		}
		g.metrics.add(fmt.Sprintf("gateway_requests_total{client=%q,status=\"%d\"}", c.name, rec.status))
		// Neither the key nor the prompt belongs in the log.
		g.log.Info("request", "client", c.name, "route", r.Pattern, "status", rec.status, "took", time.Since(start))
	}
}

// recorder remembers the status for the log.
type recorder struct {
	http.ResponseWriter
	status int
}

func (r *recorder) WriteHeader(status int) {
	r.status = status
	r.ResponseWriter.WriteHeader(status)
}

// Unwrap lets http.ResponseController find the real writer, and with it Flush.
func (r *recorder) Unwrap() http.ResponseWriter { return r.ResponseWriter }

const maxBody = 64 << 10 // 64 KB

func (g *Gateway) generate(w http.ResponseWriter, r *http.Request, c *client) {
	turn := c.limit.Reserve()
	if wait := turn.Delay(); wait > 0 {
		turn.Cancel() // we don't wait, so give the turn back
		w.Header().Set("Retry-After", strconv.Itoa(int(math.Ceil(wait.Seconds()))))
		http.Error(w, "too many requests", http.StatusTooManyRequests)
		return
	}

	var req Request
	body := http.MaxBytesReader(w, r.Body, maxBody)
	if err := json.UnmarshalRead(body, &req, json.RejectUnknownMembers(true)); err != nil || req.Prompt == "" {
		http.Error(w, `want a body like {"prompt": "Hello"}`, http.StatusBadRequest)
		return
	}
	if req.Stream {
		g.stream(w, r, req)
		return
	}

	a, cached, err := g.answer(r.Context(), c.name, req)
	if err != nil {
		g.fail(w, err)
		return
	}
	w.Header().Set("Content-Type", "application/json")
	w.Header().Set("X-Cache", map[bool]string{true: "hit", false: "miss"}[cached])
	json.MarshalWrite(w, a)
}

// fail tells the client what it needs to know. The details go to the log.
func (g *Gateway) fail(w http.ResponseWriter, err error) {
	g.log.Warn("no answer", "err", err)
	status, ok := errors.AsType[statusError](err)
	switch {
	case errors.Is(err, context.DeadlineExceeded):
		http.Error(w, "the model takes too long", http.StatusGatewayTimeout)
	case ok && !worthRetrying(status):
		http.Error(w, "the model refused the request", http.StatusBadGateway)
	default:
		w.Header().Set("Retry-After", "5")
		http.Error(w, "the model is busy", http.StatusServiceUnavailable)
	}
}

// stream passes every part of the answer on as soon as it arrives.
func (g *Gateway) stream(w http.ResponseWriter, r *http.Request, req Request) {
	ctx, cancel := context.WithCancelCause(r.Context()) // the client leaves: the model stops too
	defer cancel(nil)
	silence := time.AfterFunc(g.cfg.Timeout, func() { cancel(context.DeadlineExceeded) })
	defer silence.Stop()

	res, err := g.send(ctx, req)
	if err != nil {
		g.fail(w, err)
		return
	}
	defer res.Body.Close()
	w.Header().Set("Content-Type", "text/event-stream")
	w.Header().Set("Cache-Control", "no-store")
	rc := http.NewResponseController(w)
	buf := make([]byte, 4096)
	for {
		n, err := res.Body.Read(buf)
		silence.Reset(g.cfg.Timeout)
		rc.SetWriteDeadline(time.Now().Add(g.cfg.Timeout)) // a new limit for every part
		w.Write(buf[:n])                                   // Flush reports an error
		if err == io.EOF {
			return
		}
		if err != nil {
			g.log.Warn("stream ended early", "err", err)
			fmt.Fprint(w, "event: error\ndata: the answer is incomplete\n\n")
			return
		}
		if err := rc.Flush(); err != nil {
			return
		}
	}
}

// metrics counts events by name.
type metrics struct {
	mu     sync.Mutex
	counts map[string]int
}

func (m *metrics) add(name string) {
	m.mu.Lock()
	defer m.mu.Unlock()
	m.counts[name]++
}

// showMetrics writes one line per counter, in the text format of Prometheus.
func (g *Gateway) showMetrics(w http.ResponseWriter, _ *http.Request, _ *client) {
	g.metrics.mu.Lock()
	defer g.metrics.mu.Unlock()
	for _, name := range slices.Sorted(maps.Keys(g.metrics.counts)) {
		fmt.Fprintln(w, name, g.metrics.counts[name])
	}
}
