// Services in production: configuration, health, logs, metrics, retries and a clean end.
// Everything runs on 127.0.0.1.
//
//	go run ./examples/a05...
package main

import (
	"context"
	"encoding/json"
	"errors"
	"expvar"
	"fmt"
	"io"
	"log/slog"
	"net"
	"net/http"
	"net/http/httptest"
	"os"
	"strings"
	"sync/atomic"
	"time"
)

func main() {
	if err := tour(); err != nil {
		fmt.Fprintln(os.Stderr, "error:", err)
		os.Exit(1)
	}
}

func tour() error {
	cfg, err := configuration()
	if err != nil {
		return err
	}

	// The log goes to a buffer first, and without times, so that the output is always the same.
	var logText strings.Builder
	log := slog.New(idHandler{slog.NewJSONHandler(&logText, &slog.HandlerOptions{
		Level: cfg.LogLevel,
		ReplaceAttr: func(groups []string, a slog.Attr) slog.Attr {
			if a.Key == slog.TimeKey {
				return slog.Attr{}
			}
			return a
		},
	})})

	store := &fakeStore{}
	s := &service{cfg: cfg, log: log, store: store, met: newMetrics(), reports: make(chan string)}
	public, err := net.Listen("tcp", cfg.Addr)
	if err != nil {
		return err
	}
	internal, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		return err
	}
	ctx, stop := context.WithCancelCause(context.Background())
	defer stop(nil)
	finished := make(chan error, 1)
	go func() { finished <- s.run(ctx, public, internal) }()
	pub, adm := "http://"+public.Addr().String(), "http://"+internal.Addr().String()

	fmt.Println("\n== 2. alive or ready? ==")
	fmt.Println("healthz:", get(adm+"/healthz", ""), "| readyz:", get(adm+"/readyz", ""))
	store.down.Store(true)
	fmt.Println("healthz:", get(adm+"/healthz", ""), "| readyz:", get(adm+"/readyz", ""))
	store.down.Store(false)

	fmt.Println("\n== 3. one ID for all lines of a request ==")
	logText.Reset()
	fmt.Println(get(pub+"/orders/7", "shop-41"))
	store.down.Store(true)
	fmt.Println(get(pub+"/orders/8", "shop-42"))
	store.down.Store(false)
	fmt.Print(logText.String())

	fmt.Println("\n== 4. metrics ==")
	get(pub+"/orders/9", "")
	get(pub+"/wp-login.php", "")
	fmt.Println(strings.TrimPrefix(get(adm+"/metrics", ""), "200 "))

	fmt.Println("\n== 5. a second port ==")
	expvar.NewInt("orders_sold").Add(3)
	var vars map[string]any
	if err := json.Unmarshal([]byte(strings.TrimPrefix(get(adm+"/debug/vars", ""), "200 ")), &vars); err != nil {
		return err
	}
	fmt.Println("orders_sold:", vars["orders_sold"], "| cmdline is public too:", vars["cmdline"] != nil)
	fmt.Println("pprof, internal port:", get(adm+"/debug/pprof/goroutine?debug=1", "")[:3])
	fmt.Println("pprof, public port:  ", get(pub+"/debug/pprof/goroutine?debug=1", "")[:3])

	retries()

	fmt.Println("\n== 7. stopping in the right order ==")
	logText.Reset()
	report := make(chan string)
	go func() { report <- get(pub+"/report", "") }()
	for s.met.running.Load() == 0 {
		time.Sleep(time.Millisecond) // until the slow request is running
	}
	stop(errors.New("terminated signal received")) // in a real program: signal.NotifyContext
	for get(adm+"/readyz", "") == "200 ready" {
		time.Sleep(time.Millisecond)
	}
	fmt.Println("readyz:", get(adm+"/readyz", ""))
	fmt.Println("a new request while draining:", get(pub+"/orders/10", ""))
	for get(pub+"/orders/11", "") != "no connection" {
		time.Sleep(10 * time.Millisecond)
	}
	fmt.Println("the public port is closed, healthz:", get(adm+"/healthz", ""))
	s.reports <- "report finished"
	fmt.Println("the slow request:", <-report)
	fmt.Println("run returned:", <-finished)
	for line := range strings.Lines(logText.String()) {
		if strings.Contains(line, "stop") {
			fmt.Print(line)
		}
	}

	fmt.Println("\n== 9. what gRPC sends ==")
	asJSON, _ := json.Marshal(struct {
		ID   int    `json:"id"`
		Item string `json:"item"`
	}{150, "tea"})
	fmt.Printf("protobuf: % x (%d bytes)\n", encodeOrder(150, "tea"), len(encodeOrder(150, "tea")))
	fmt.Printf("JSON:     %s (%d bytes)\n", asJSON, len(asJSON))
	return nil
}

func configuration() (Config, error) {
	fmt.Println("== 1. configuration ==")
	bad := map[string]string{"LOG_LEVEL": "loud", "DRAIN": "5"}
	_, err := loadConfig(func(name string) string { return bad[name] })
	fmt.Println(err)

	good := map[string]string{
		"ADDR": "127.0.0.1:0", "DRAIN": "500ms", "DATABASE_URL": "postgres://shop:YOUR_PASSWORD@db/shop",
	}
	cfg, err := loadConfig(func(name string) string { return good[name] })
	fmt.Printf("%+v\n", cfg)
	return cfg, err
}

func retries() {
	fmt.Println("\n== 6. retries ==")
	fmt.Print("longest pauses:")
	for n := range 7 {
		fmt.Print(" ", longest(n))
	}
	fmt.Println()

	var calls atomic.Int64
	flaky := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if n := calls.Add(1); r.URL.Path == "/flaky" && n < 3 {
			http.Error(w, "try later", http.StatusServiceUnavailable)
		} else if r.URL.Path == "/wrong" {
			http.Error(w, "no such thing", http.StatusNotFound)
		} else if r.URL.Path == "/down" {
			http.Error(w, "try later", http.StatusServiceUnavailable)
		} else {
			fmt.Fprint(w, "price: 4")
		}
	}))
	defer flaky.Close()
	client := &http.Client{Timeout: 2 * time.Second} // the limit for one attempt
	for _, path := range []string{"/flaky", "/wrong", "/down"} {
		calls.Store(0)
		ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second) // for all attempts
		text, err := fetch(ctx, client, flaky.URL+path)
		cancel()
		fmt.Printf("%-7s %d calls  %q  %v\n", path, calls.Load(), text, err)
	}
}

var client = &http.Client{Timeout: 5 * time.Second}

// get returns status and body as one text.
func get(url, requestID string) string {
	req, err := http.NewRequest("GET", url, nil)
	if err != nil {
		return err.Error()
	}
	if requestID != "" {
		req.Header.Set("X-Request-ID", requestID)
	}
	res, err := client.Do(req)
	if err != nil {
		return "no connection"
	}
	defer res.Body.Close()
	text, _ := io.ReadAll(res.Body)
	return fmt.Sprint(res.StatusCode, " ", strings.TrimSuffix(string(text), "\n"))
}
