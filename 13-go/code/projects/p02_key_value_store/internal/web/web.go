// Package web offers a store over HTTP. It has no login, so it belongs on 127.0.0.1.
package web

import (
	"encoding/json"
	"errors"
	"io"
	"log/slog"
	"net/http"

	"example.com/studygo/projects/p02_key_value_store/internal/store"
)

const maxValue = 1 << 20 // 1 MB

type api struct {
	store *store.Store
	log   *slog.Logger
}

// New returns the handler for all routes.
func New(s *store.Store, log *slog.Logger) http.Handler {
	a := &api{s, log}
	mux := http.NewServeMux()
	mux.HandleFunc("GET /kv/{key}", a.get)
	mux.HandleFunc("PUT /kv/{key}", a.set)
	mux.HandleFunc("DELETE /kv/{key}", a.delete)
	mux.HandleFunc("GET /kv", a.list)
	mux.HandleFunc("GET /stats", a.stats)
	mux.HandleFunc("POST /compact", a.compact)
	// Without this, any web page in your browser could send a PUT to this server.
	return http.NewCrossOriginProtection().Handler(mux)
}

func (a *api) get(w http.ResponseWriter, r *http.Request) {
	value, ok := a.store.Get(r.PathValue("key"))
	if !ok {
		http.Error(w, "no such key", http.StatusNotFound)
		return
	}
	// The value comes from somebody else. No browser should take it for a web page.
	w.Header().Set("Content-Type", "application/octet-stream")
	w.Header().Set("X-Content-Type-Options", "nosniff")
	io.WriteString(w, value)
}

func (a *api) set(w http.ResponseWriter, r *http.Request) {
	value, err := io.ReadAll(http.MaxBytesReader(w, r.Body, maxValue))
	if _, ok := errors.AsType[*http.MaxBytesError](err); ok {
		http.Error(w, "the value is too large", http.StatusRequestEntityTooLarge)
		return
	}
	if err != nil {
		http.Error(w, "the body is incomplete", http.StatusBadRequest)
		return
	}
	a.done(w, r, a.store.Set(r.PathValue("key"), string(value)))
}

func (a *api) delete(w http.ResponseWriter, r *http.Request) {
	found, err := a.store.Delete(r.PathValue("key"))
	if err == nil && !found {
		http.Error(w, "no such key", http.StatusNotFound)
		return
	}
	a.done(w, r, err)
}

func (a *api) compact(w http.ResponseWriter, r *http.Request) {
	a.done(w, r, a.store.Compact())
}

// done answers a request that changed something and has no content to send back.
func (a *api) done(w http.ResponseWriter, r *http.Request, err error) {
	if err != nil {
		a.log.Error("change failed", "method", r.Method, "route", r.Pattern, "err", err)
		http.Error(w, "internal error", http.StatusInternalServerError)
		return
	}
	w.WriteHeader(http.StatusNoContent)
}

func (a *api) list(w http.ResponseWriter, r *http.Request) {
	writeJSON(w, a.store.Keys(r.URL.Query().Get("prefix")))
}

func (a *api) stats(w http.ResponseWriter, _ *http.Request) {
	writeJSON(w, a.store.Stats())
}

func writeJSON(w http.ResponseWriter, v any) {
	w.Header().Set("Content-Type", "application/json")
	json.NewEncoder(w).Encode(v) // an error here means that the client has left
}
