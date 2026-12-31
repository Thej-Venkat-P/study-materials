package main

import (
	"context"
	"crypto/sha256"
	"encoding/json/v2"
	"sync"
	"time"
)

// answer returns the answer from the cache or from the model. If the same client asks
// the same question again while the model is working, both wait for one answer.
func (g *Gateway) answer(ctx context.Context, client string, req Request) (a Answer, cached bool, err error) {
	// The name is part of the key, so nobody gets an answer that was made for somebody else.
	sum := sha256.Sum256([]byte(client + "\x00" + req.Prompt))
	key := string(sum[:])
	if a, ok := g.cache.get(key); ok {
		g.metrics.add("gateway_cache_hits_total")
		return a, true, nil
	}

	result := g.flights.DoChan(key, func() (any, error) {
		// The work belongs to everybody who waits for it. So it must go on
		// if the caller that started it leaves, but not for ever.
		ctx, cancel := context.WithTimeout(context.WithoutCancel(ctx), g.cfg.Timeout)
		defer cancel()
		a, err := g.ask(ctx, req)
		if err == nil {
			g.cache.put(key, a)
		}
		return a, err
	})
	select {
	case r := <-result:
		if r.Err != nil {
			return Answer{}, false, r.Err
		}
		return r.Val.(Answer), false, nil
	case <-ctx.Done(): // this caller has left
		return Answer{}, false, ctx.Err()
	}
}

// ask gets a complete answer from the model.
func (g *Gateway) ask(ctx context.Context, req Request) (a Answer, err error) {
	res, err := g.send(ctx, req)
	if err != nil {
		return Answer{}, err
	}
	defer res.Body.Close()
	err = json.UnmarshalRead(res.Body, &a)
	return a, err
}

// cache keeps answers for a limited time.
type cache struct {
	ttl  time.Duration
	size int // maximum number of answers

	mu      sync.Mutex
	entries map[string]entry
}

type entry struct {
	answer Answer
	until  time.Time
}

func (c *cache) get(key string) (Answer, bool) {
	c.mu.Lock()
	defer c.mu.Unlock()
	e, ok := c.entries[key]
	if !ok || time.Now().After(e.until) {
		return Answer{}, false
	}
	return e.answer, true
}

func (c *cache) put(key string, a Answer) {
	c.mu.Lock()
	defer c.mu.Unlock()
	if len(c.entries) >= c.size {
		for old := range c.entries { // full: any entry has to go, the order is random
			delete(c.entries, old)
			break
		}
	}
	c.entries[key] = entry{a, time.Now().Add(c.ttl)}
}
