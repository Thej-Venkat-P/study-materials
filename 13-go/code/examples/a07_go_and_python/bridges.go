package main

import (
	"bufio"
	"bytes"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net"
	"net/http"
	"os"
	"time"
)

// serve is bridge 1. It prints its address, because port 0 means "any free port",
// and stops when its input is closed. So it can't outlive the program that started it.
func serve(in io.Reader, out io.Writer) error {
	ln, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		return err
	}
	fmt.Fprintln(out, ln.Addr())
	srv := &http.Server{Handler: handler(), ReadHeaderTimeout: 5 * time.Second}
	go func() {
		io.Copy(io.Discard, in)
		srv.Close()
	}()
	if err := srv.Serve(ln); !errors.Is(err, http.ErrServerClosed) {
		return err
	}
	return nil
}

func handler() http.Handler {
	mux := http.NewServeMux()
	mux.HandleFunc("POST /closest", func(w http.ResponseWriter, r *http.Request) {
		var req Request
		if err := json.NewDecoder(http.MaxBytesReader(w, r.Body, 10<<20)).Decode(&req); err != nil {
			http.Error(w, "bad request", http.StatusBadRequest)
			return
		}
		w.Header().Set("Content-Type", "application/json")
		json.NewEncoder(w).Encode(Closest(req))
	})
	return mux
}

// work is bridge 2: one JSON request per line comes in, one JSON answer per line goes out.
func work(in io.Reader, out io.Writer) error {
	lines := bufio.NewReader(in)
	for {
		line, err := lines.ReadBytes('\n') // no limit, unlike bufio.Scanner
		if len(bytes.TrimSpace(line)) > 0 {
			if err := json.NewEncoder(out).Encode(answer(line)); err != nil {
				return err
			}
		}
		if err == io.EOF { // Python has closed the pipe
			return nil
		}
		if err != nil {
			return err
		}
	}
}

func answer(line []byte) any {
	var req Request
	if err := json.Unmarshal(line, &req); err != nil {
		fmt.Fprintln(os.Stderr, "worker:", err) // the log goes to stderr, stdout belongs to the answers
		return map[string]string{"error": "not a valid request"}
	}
	return Closest(req)
}
