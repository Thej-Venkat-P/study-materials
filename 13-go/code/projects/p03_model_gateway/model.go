package main

import (
	"encoding/json/v2"
	"fmt"
	"net/http"
	"strings"
	"sync/atomic"
	"time"
)

// Request is what the client sends to the gateway, and the gateway to the model.
type Request struct {
	Prompt string `json:"prompt"`
	Stream bool   `json:"stream,omitzero"`
}

// Answer is a complete answer. Streams send one Answer per word.
type Answer struct {
	Text string `json:"text"`
}

// FakeModel stands for the service of a model provider. It repeats the prompt,
// slowly and word by word, and it fails when you tell it to.
type FakeModel struct {
	Key   string              // the key that callers must send
	Pause time.Duration       // time for one word
	Fail  func(call int) bool // whether call number 1, 2, 3, … gets a 503; nil: none

	calls, words atomic.Int64 // for the tests: what would be on the bill
}

func (m *FakeModel) ServeHTTP(w http.ResponseWriter, r *http.Request) {
	call := int(m.calls.Add(1))
	if r.Header.Get("Authorization") != "Bearer "+m.Key {
		http.Error(w, "wrong key", http.StatusUnauthorized)
		return
	}
	if m.Fail != nil && m.Fail(call) {
		http.Error(w, "overloaded", http.StatusServiceUnavailable)
		return
	}
	var req Request
	if err := json.UnmarshalRead(r.Body, &req); err != nil {
		http.Error(w, "bad request", http.StatusBadRequest)
		return
	}

	words := strings.Fields("You asked: " + req.Prompt)
	if req.Stream {
		w.Header().Set("Content-Type", "text/event-stream")
	}
	for _, word := range words {
		select {
		case <-time.After(m.Pause):
		case <-r.Context().Done(): // nobody is listening any more
			return
		}
		m.words.Add(1)
		if req.Stream {
			event, _ := json.Marshal(Answer{word})
			fmt.Fprintf(w, "data: %s\n\n", event)
			http.NewResponseController(w).Flush()
		}
	}
	if req.Stream {
		fmt.Fprint(w, "data: [DONE]\n\n")
		return
	}
	json.MarshalWrite(w, Answer{strings.Join(words, " ")})
}
