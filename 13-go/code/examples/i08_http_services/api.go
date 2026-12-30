package main

import (
	"encoding/json/v2"
	"errors"
	"fmt"
	"log/slog"
	"net/http"
	"strconv"
	"time"
)

type api struct {
	shelf *Shelf
	log   *slog.Logger
}

// newHandler connects paths, handlers and middleware.
func newHandler(shelf *Shelf, log *slog.Logger) http.Handler {
	a := &api{shelf, log}
	mux := http.NewServeMux()
	mux.Handle("GET /books", a.handler(a.list))
	mux.Handle("POST /books", a.handler(a.create))
	mux.Handle("GET /books/{id}", a.handler(a.show))
	mux.Handle("GET /slow", a.handler(a.slow))
	mux.Handle("GET /broken", a.handler(a.broken))
	return logRequests(log, recoverPanics(log, mux))
}

// apiError is an error that the client may see.
type apiError struct {
	Status  int    `json:"-"`
	Message string `json:"error"`
}

func (e *apiError) Error() string { return e.Message }

// handler turns a function that may fail into an http.Handler.
func (a *api) handler(f func(w http.ResponseWriter, r *http.Request) error) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		err := f(w, r)
		if err == nil {
			return
		}
		e, ok := errors.AsType[*apiError](err)
		if !ok { // our own problem: details go to the log, not to the client
			a.log.Error("request failed", "path", r.URL.Path, "err", err)
			e = &apiError{http.StatusInternalServerError, "internal error"}
		}
		writeJSON(w, e.Status, e)
	})
}

func (a *api) list(w http.ResponseWriter, r *http.Request) error {
	return writeJSON(w, http.StatusOK, a.shelf.All())
}

func (a *api) show(w http.ResponseWriter, r *http.Request) error {
	id, err := strconv.Atoi(r.PathValue("id"))
	if err != nil {
		return &apiError{http.StatusBadRequest, "the id must be a number"}
	}
	book, ok := a.shelf.Get(id)
	if !ok {
		return &apiError{http.StatusNotFound, "no such book"}
	}
	return writeJSON(w, http.StatusOK, book)
}

func (a *api) create(w http.ResponseWriter, r *http.Request) error {
	var in struct {
		Title string `json:"title"`
	}
	if err := readJSON(w, r, &in); err != nil {
		return err
	}
	if in.Title == "" {
		return &apiError{http.StatusBadRequest, "the title is missing"}
	}
	book := a.shelf.Add(in.Title)
	w.Header().Set("Location", fmt.Sprintf("/books/%d", book.ID))
	return writeJSON(w, http.StatusCreated, book)
}

// slow needs a second, unless the client goes away.
func (a *api) slow(w http.ResponseWriter, r *http.Request) error {
	select {
	case <-time.After(time.Second):
		return writeJSON(w, http.StatusOK, "done")
	case <-r.Context().Done():
		a.log.Info("stopped early", "reason", r.Context().Err())
		return nil // nobody is listening any more
	}
}

func (a *api) broken(w http.ResponseWriter, r *http.Request) error {
	var books []Book
	return writeJSON(w, http.StatusOK, books[0]) // a bug: index out of range
}

const maxBody = 1000 // bytes, enough for a book

func readJSON(w http.ResponseWriter, r *http.Request, v any) error {
	body := http.MaxBytesReader(w, r.Body, maxBody)
	err := json.UnmarshalRead(body, v, json.RejectUnknownMembers(true))
	if _, ok := errors.AsType[*http.MaxBytesError](err); ok {
		return &apiError{http.StatusRequestEntityTooLarge, "the body is too large"}
	}
	if e, ok := errors.AsType[*json.SemanticError](err); ok {
		return &apiError{http.StatusBadRequest, fmt.Sprintf("unknown field or wrong type: %s", e.JSONPointer)}
	}
	if err != nil {
		return &apiError{http.StatusBadRequest, "the body isn't valid JSON"}
	}
	return nil
}

func writeJSON(w http.ResponseWriter, status int, v any) error {
	data, err := json.Marshal(v)
	if err != nil {
		return err // nothing is sent yet, so the caller can still answer 500
	}
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(status)
	_, err = w.Write(data)
	return err
}
