package main

import (
	"bytes"
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"math/rand/v2"
	"net/http"
	"sync"
	"time"
)

// statusError is an answer of the model with a status other than 200.
type statusError int

func (e statusError) Error() string { return fmt.Sprintf("the model answered %d", int(e)) }

// send passes the request on to the model and returns its answer as soon as the
// status 200 is there. If the model is overloaded, it tries again. The caller
// closes the body.
func (g *Gateway) send(ctx context.Context, req Request) (*http.Response, error) {
	g.budget.earn()
	for attempt := 1; ; attempt++ {
		res, err := g.post(ctx, req)
		if err == nil {
			return res, nil
		}
		if attempt == g.cfg.Attempts || ctx.Err() != nil || !worthRetrying(err) || !g.budget.spend() {
			return nil, err
		}
		g.metrics.add("gateway_retries_total")
		longest := g.cfg.Backoff << (attempt - 1) // 1, 2, 4, … times the first pause
		select {
		case <-time.After(rand.N(longest)): // a random part of it ("full jitter")
		case <-ctx.Done():
			return nil, context.Cause(ctx)
		}
	}
}

// post makes one attempt.
func (g *Gateway) post(ctx context.Context, req Request) (*http.Response, error) {
	body, err := json.Marshal(req)
	if err != nil {
		return nil, err
	}
	r, err := http.NewRequestWithContext(ctx, "POST", g.cfg.ModelURL, bytes.NewReader(body))
	if err != nil {
		return nil, err
	}
	r.Header.Set("Authorization", "Bearer "+g.cfg.ModelKey) // ours, not the client's
	r.Header.Set("Content-Type", "application/json")
	res, err := g.model.Do(r)
	if err != nil {
		return nil, err
	}
	if res.StatusCode != http.StatusOK {
		res.Body.Close()
		return nil, statusError(res.StatusCode)
	}
	return res, nil
}

// worthRetrying says whether the same request may succeed a moment later.
func worthRetrying(err error) bool {
	status, ok := errors.AsType[statusError](err)
	if !ok {
		return true // no answer at all, for example a broken connection
	}
	switch status {
	case http.StatusTooManyRequests, http.StatusBadGateway, http.StatusServiceUnavailable, http.StatusGatewayTimeout:
		return true
	}
	return false // a wrong request stays wrong
}

// budget allows retries for about a tenth of the requests. Without it, three
// attempts would triple the load on a model that is overloaded already.
type budget struct {
	mu     sync.Mutex
	tokens float64
}

const maxTokens = 10

func (b *budget) earn() {
	b.mu.Lock()
	defer b.mu.Unlock()
	b.tokens = min(b.tokens+0.1, maxTokens)
}

func (b *budget) spend() bool {
	b.mu.Lock()
	defer b.mu.Unlock()
	if b.tokens < 1 {
		return false
	}
	b.tokens--
	return true
}
