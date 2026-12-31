package main

import (
	"context"
	"fmt"
	"io"
	"math/rand/v2"
	"net/http"
	"time"
)

// longest returns the upper limit for the pause after attempt n (0, 1, 2, …).
func longest(n int) time.Duration {
	return min(100*time.Millisecond<<n, 2*time.Second)
}

// pause returns a random duration below the limit, so that clients don't come back in step.
func pause(n int) time.Duration {
	return rand.N(longest(n))
}

// fetch gets a page, with up to four attempts. The context limits all of them together.
func fetch(ctx context.Context, client *http.Client, url string) (string, error) {
	var last error
	for n := range 4 {
		if n > 0 {
			select {
			case <-time.After(pause(n - 1)):
			case <-ctx.Done():
				return "", fmt.Errorf("%w, last problem: %w", ctx.Err(), last)
			}
		}
		text, again, err := once(ctx, client, url)
		if err == nil {
			return text, nil
		}
		last = err
		if !again {
			break
		}
	}
	return "", fmt.Errorf("giving up: %w", last)
}

// once makes one attempt. again says whether another one makes sense.
func once(ctx context.Context, client *http.Client, url string) (text string, again bool, err error) {
	req, err := http.NewRequestWithContext(ctx, "GET", url, nil)
	if err != nil {
		return "", false, err
	}
	res, err := client.Do(req)
	if err != nil {
		return "", true, err // no answer: the network, or a restart
	}
	defer res.Body.Close()
	switch {
	case res.StatusCode == http.StatusTooManyRequests, res.StatusCode >= 500:
		return "", true, fmt.Errorf("status %d", res.StatusCode)
	case res.StatusCode >= 400: // our request is wrong, and it will be wrong again
		return "", false, fmt.Errorf("status %d", res.StatusCode)
	}
	body, err := io.ReadAll(res.Body)
	return string(body), true, err
}
