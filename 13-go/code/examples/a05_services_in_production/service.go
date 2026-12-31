package main

import (
	"context"
	"errors"
	"expvar"
	"fmt"
	"log/slog"
	"net"
	"net/http"
	"net/http/pprof"
	"sync/atomic"
	"time"
)

// Store is the part of the database that this service needs.
type Store interface {
	Ping(ctx context.Context) error
	Order(ctx context.Context, id string) (string, error)
}

type service struct {
	cfg      Config
	log      *slog.Logger
	store    Store
	met      *metrics
	stopping atomic.Bool
	reports  chan string // the slow route waits for this channel
}

func (s *service) publicHandler() http.Handler {
	mux := http.NewServeMux()
	mux.HandleFunc("GET /orders/{id}", s.order)
	mux.HandleFunc("GET /report", func(w http.ResponseWriter, r *http.Request) {
		fmt.Fprint(w, <-s.reports)
	})
	return withRequestID(s.met.measure(mux))
}

func (s *service) internalHandler() http.Handler {
	mux := http.NewServeMux()
	mux.HandleFunc("GET /healthz", s.alive)
	mux.HandleFunc("GET /readyz", s.ready)
	mux.Handle("GET /metrics", s.met)
	mux.Handle("GET /debug/vars", expvar.Handler())
	mux.HandleFunc("GET /debug/pprof/", pprof.Index)
	mux.HandleFunc("GET /debug/pprof/profile", pprof.Profile)
	return mux
}

func (s *service) order(w http.ResponseWriter, r *http.Request) {
	id := r.PathValue("id")
	s.log.InfoContext(r.Context(), "looking up an order", "order", id)
	item, err := s.store.Order(r.Context(), id)
	if err != nil {
		s.log.ErrorContext(r.Context(), "store failed", "err", err)
		http.Error(w, "internal error", http.StatusInternalServerError)
		return
	}
	fmt.Fprintf(w, "order %s: %s", id, item)
}

// alive says: this process works. It asks nobody else.
func (s *service) alive(w http.ResponseWriter, r *http.Request) {
	fmt.Fprint(w, "ok")
}

// ready says: send me requests.
func (s *service) ready(w http.ResponseWriter, r *http.Request) {
	if s.stopping.Load() {
		http.Error(w, "stopping", http.StatusServiceUnavailable)
		return
	}
	ctx, cancel := context.WithTimeout(r.Context(), time.Second)
	defer cancel()
	if err := s.store.Ping(ctx); err != nil {
		s.log.WarnContext(ctx, "not ready", "err", err)
		http.Error(w, "database unreachable", http.StatusServiceUnavailable)
		return
	}
	fmt.Fprint(w, "ready")
}

func newServer(h http.Handler) *http.Server {
	return &http.Server{
		Handler:           h,
		ReadHeaderTimeout: 5 * time.Second,
		ReadTimeout:       10 * time.Second,
		WriteTimeout:      20 * time.Second,
		IdleTimeout:       time.Minute,
	}
}

// run serves on both ports until ctx is done, and stops without losing a request.
func (s *service) run(ctx context.Context, public, internal net.Listener) error {
	pub, adm := newServer(s.publicHandler()), newServer(s.internalHandler())
	defer pub.Close()
	defer adm.Close() // the internal port closes last, on every way out
	failed := make(chan error, 2)
	go func() { failed <- pub.Serve(public) }()
	go func() { failed <- adm.Serve(internal) }()

	select {
	case err := <-failed: // one port is gone: stop the whole program
		return err
	case <-ctx.Done():
	}
	s.log.Info("stopping", "cause", context.Cause(ctx))
	s.stopping.Store(true)  // 1. /readyz answers 503 from now on
	time.Sleep(s.cfg.Drain) // 2. the load balancer needs a moment to notice

	limit, cancel := context.WithTimeout(context.Background(), 10*time.Second)
	defer cancel()
	if err := pub.Shutdown(limit); err != nil { // 3. close the port, finish what is running
		return fmt.Errorf("requests were cut off: %w", err)
	}
	s.log.Info("stopped")
	return nil
}

// fakeStore plays the database.
type fakeStore struct{ down atomic.Bool }

func (f *fakeStore) Ping(ctx context.Context) error {
	if f.down.Load() {
		return errors.New("connection refused")
	}
	return nil
}

func (f *fakeStore) Order(ctx context.Context, id string) (string, error) {
	return "tea", f.Ping(ctx)
}
