// Command gateway is a small proxy in front of a language model. The model is a fake
// that runs in the same program, so nothing leaves your computer.
//
//	export GATEWAY_KEYS="demo:YOUR_GATEWAY_KEY" MODEL_API_KEY="YOUR_MODEL_KEY"
//	go run ./projects/p03_model_gateway -fail 3
package main

import (
	"context"
	"errors"
	"flag"
	"fmt"
	"io"
	"log/slog"
	"net"
	"net/http"
	"os"
	"os/signal"
	"strings"
	"syscall"
	"time"
)

func main() {
	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	defer stop()
	port := flag.Int("port", 8080, "port of the gateway on 127.0.0.1")
	fail := flag.Int("fail", 0, "let every n-th call to the model fail")
	flag.Parse()
	if err := run(ctx, os.Getenv, *port, *fail, os.Stderr); err != nil {
		fmt.Fprintln(os.Stderr, "error:", err)
		os.Exit(1)
	}
}

// run starts the fake model and the gateway, and stops both when ctx is cancelled.
func run(ctx context.Context, getenv func(string) string, port, fail int, stderr io.Writer) error {
	clients, err := parseClients(getenv("GATEWAY_KEYS"))
	if err != nil {
		return fmt.Errorf("GATEWAY_KEYS: %w", err)
	}
	log := slog.New(slog.NewTextHandler(stderr, nil))
	model := &FakeModel{Key: getenv("MODEL_API_KEY"), Pause: 200 * time.Millisecond}
	if fail > 0 {
		model.Fail = func(call int) bool { return call%fail == 0 }
	}
	modelAt, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		return err
	}
	defer modelAt.Close()
	g, err := New(Config{
		Clients:   clients,
		ModelURL:  "http://" + modelAt.Addr().String(),
		ModelKey:  model.Key,
		Rate:      1,
		Burst:     5,
		Attempts:  3,
		Backoff:   200 * time.Millisecond,
		Timeout:   10 * time.Second,
		CacheTTL:  10 * time.Minute,
		CacheSize: 1000,
	}, &http.Client{}, log)
	if err != nil {
		return err
	}
	gatewayAt, err := net.Listen("tcp", fmt.Sprintf("127.0.0.1:%d", port))
	if err != nil {
		return err
	}

	go http.Serve(modelAt, model) // ends when modelAt is closed
	srv := &http.Server{
		Handler:           g.Handler(),
		ReadHeaderTimeout: 5 * time.Second,
		ReadTimeout:       10 * time.Second,
		WriteTimeout:      30 * time.Second, // streams move this limit forward
	}
	log.Info("listening", "url", "http://"+gatewayAt.Addr().String())
	failed := make(chan error, 1)
	go func() { failed <- srv.Serve(gatewayAt) }()
	select {
	case err := <-failed:
		return err
	case <-ctx.Done():
	}
	limit, cancel := context.WithTimeout(context.Background(), 10*time.Second)
	defer cancel()
	return srv.Shutdown(limit)
}

// parseClients reads "name:key,name:key". The errors never contain a key.
func parseClients(text string) (map[string]string, error) {
	if text == "" {
		return nil, errors.New("is empty, want name:key,name:key")
	}
	clients := map[string]string{}
	for i, pair := range strings.Split(text, ",") {
		name, key, ok := strings.Cut(strings.TrimSpace(pair), ":")
		if !ok || name == "" || key == "" {
			return nil, fmt.Errorf("entry %d isn't of the form name:key", i+1)
		}
		if clients[name] != "" {
			return nil, fmt.Errorf("the client %q appears twice", name)
		}
		clients[name] = key
	}
	return clients, nil
}
