// Command kv stores texts under keys, in one file that survives crashes.
//
//	go run ./projects/p02_key_value_store shop.log set tea 4.50
//	go run ./projects/p02_key_value_store shop.log get tea
//	go run ./projects/p02_key_value_store shop.log serve
package main

import (
	"context"
	"errors"
	"fmt"
	"io"
	"log/slog"
	"net"
	"net/http"
	"os"
	"os/signal"
	"syscall"
	"time"

	"example.com/studygo/projects/p02_key_value_store/internal/store"
	"example.com/studygo/projects/p02_key_value_store/internal/web"
)

var errUsage = errors.New("usage: kv FILE set KEY VALUE | get KEY | del KEY | list | compact | stats | serve [ADDRESS]")

// commands says how many words must follow each command.
var commands = map[string]struct{ min, max int }{
	"set": {2, 2}, "get": {1, 1}, "del": {1, 1},
	"list": {}, "compact": {}, "stats": {}, "serve": {0, 1},
}

func main() {
	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	code := run(ctx, os.Args[1:], os.Stdout, os.Stderr)
	stop()
	os.Exit(code)
}

// run returns the exit code: 0 done, 1 no such key, 2 error.
func run(ctx context.Context, args []string, stdout, stderr io.Writer) int {
	found, err := execute(ctx, args, stdout, stderr)
	switch {
	case err != nil:
		fmt.Fprintln(stderr, "error:", err)
		return 2
	case !found:
		return 1
	}
	return 0
}

func execute(ctx context.Context, args []string, stdout, stderr io.Writer) (found bool, err error) {
	if len(args) < 2 {
		return false, errUsage
	}
	path, command, words := args[0], args[1], args[2:]
	if c, ok := commands[command]; !ok || len(words) < c.min || len(words) > c.max {
		return false, errUsage
	}

	s, err := store.Open(path, store.Options{})
	if err != nil {
		return false, err
	}
	defer func() { err = errors.Join(err, s.Close()) }()
	if n := s.Stats().Dropped; n > 0 {
		fmt.Fprintf(stderr, "warning: the last record was unfinished, %d bytes removed\n", n)
	}

	switch command {
	case "set":
		return true, s.Set(words[0], words[1])
	case "get":
		value, ok := s.Get(words[0])
		if !ok {
			return false, nil
		}
		_, err := fmt.Fprintln(stdout, value)
		return true, err
	case "del":
		return s.Delete(words[0])
	case "list":
		for _, key := range s.Keys("") {
			if _, err := fmt.Fprintln(stdout, key); err != nil {
				return true, err
			}
		}
		return true, nil
	case "compact":
		return true, s.Compact()
	case "stats":
		st := s.Stats()
		_, err := fmt.Fprintf(stdout, "keys: %d, log lines: %d\n", st.Keys, st.Records)
		return true, err
	default: // serve
		address := "127.0.0.1:8080"
		if len(words) == 1 {
			address = words[0]
		}
		return true, serve(ctx, s, address, stdout, stderr)
	}
}

// serve answers requests until ctx is cancelled, and lets running requests finish.
func serve(ctx context.Context, s *store.Store, address string, stdout, stderr io.Writer) error {
	addr, err := net.ResolveTCPAddr("tcp", address)
	if err != nil {
		return err
	}
	if !addr.IP.IsLoopback() {
		return fmt.Errorf("%s: this server has no login, use an address like 127.0.0.1:8080", address)
	}
	ln, err := net.ListenTCP("tcp", addr)
	if err != nil {
		return err
	}
	srv := &http.Server{
		Handler:           web.New(s, slog.New(slog.NewTextHandler(stderr, nil))),
		ReadHeaderTimeout: 5 * time.Second,
		ReadTimeout:       10 * time.Second,
		WriteTimeout:      20 * time.Second,
		IdleTimeout:       time.Minute,
	}
	fmt.Fprintf(stdout, "listening on http://%s\n", ln.Addr())

	failed := make(chan error, 1)
	go func() { failed <- srv.Serve(ln) }()
	select {
	case err := <-failed:
		return err
	case <-ctx.Done():
	}
	limit, cancel := context.WithTimeout(context.Background(), 10*time.Second)
	defer cancel()
	return srv.Shutdown(limit)
}
