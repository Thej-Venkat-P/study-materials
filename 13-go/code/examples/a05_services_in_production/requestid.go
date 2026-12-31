package main

import (
	"context"
	"crypto/rand"
	"log/slog"
	"net/http"
	"regexp"
)

type idKey struct{}

var validID = regexp.MustCompile(`^[A-Za-z0-9-]{1,64}$`)

// withRequestID gives every request an ID: the one from the caller, or a new one.
func withRequestID(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		id := r.Header.Get("X-Request-ID")
		if !validID.MatchString(id) { // missing, too long, or somebody writes into our logs
			id = rand.Text()
		}
		w.Header().Set("X-Request-ID", id)
		ctx := context.WithValue(r.Context(), idKey{}, id)
		next.ServeHTTP(w, r.WithContext(ctx))
	})
}

// idHandler adds the request ID from the context to every log line.
type idHandler struct{ inner slog.Handler }

func (h idHandler) Handle(ctx context.Context, rec slog.Record) error {
	if id, ok := ctx.Value(idKey{}).(string); ok {
		rec.AddAttrs(slog.String("request_id", id))
	}
	return h.inner.Handle(ctx, rec)
}

func (h idHandler) Enabled(ctx context.Context, l slog.Level) bool { return h.inner.Enabled(ctx, l) }
func (h idHandler) WithAttrs(as []slog.Attr) slog.Handler          { return idHandler{h.inner.WithAttrs(as)} }
func (h idHandler) WithGroup(name string) slog.Handler             { return idHandler{h.inner.WithGroup(name)} }
