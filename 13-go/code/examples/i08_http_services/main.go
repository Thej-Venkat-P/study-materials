// HTTP services: a small server and its client, all on 127.0.0.1.
//
//	go run ./examples/i08...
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
	"strings"
	"time"
)

func main() {
	if err := run(); err != nil {
		fmt.Fprintln(os.Stderr, "error:", err)
		os.Exit(1)
	}
}

func run() error {
	if err := smallest(); err != nil {
		return err
	}

	// The log goes to a buffer first, and without times, so that the output is always the same.
	var logText strings.Builder
	log := slog.New(slog.NewJSONHandler(&logText, &slog.HandlerOptions{
		ReplaceAttr: func(groups []string, a slog.Attr) slog.Attr {
			if a.Key == slog.TimeKey || a.Key == "took" {
				return slog.Attr{} // leave it out
			}
			return a
		},
	}))

	shelf := &Shelf{}
	shelf.Add("Dune")
	ln, err := net.Listen("tcp", "127.0.0.1:0") // port 0: any free port
	if err != nil {
		return err
	}
	ctx, stop := context.WithCancel(context.Background())
	defer stop()
	finished := make(chan error, 1)
	go func() { finished <- serve(ctx, newServer(newHandler(shelf, log)), ln) }()
	base := "http://" + ln.Addr().String()

	fmt.Println("\n== 2. routes ==")
	show("GET", base+"/books/1", "")
	show("GET", base+"/books/7", "")
	show("GET", base+"/books/x", "")
	show("DELETE", base+"/books", "")
	show("GET", base+"/nothing", "")

	fmt.Println("\n== 3. JSON in and out ==")
	show("POST", base+"/books", `{"title": "Emma"}`)
	show("GET", base+"/books", "")
	show("POST", base+"/books", `{"titel": "Emma"}`)
	show("POST", base+"/books", `Emma`)
	show("POST", base+"/books", `{"title": "`+strings.Repeat("x", 5000)+`"}`)

	fmt.Println("\n== 4. a bug in a handler ==")
	show("GET", base+"/broken", "")

	fmt.Println("\n== 5. a client with a time limit ==")
	impatient(base + "/slow")

	fmt.Println("\n== 6. graceful shutdown ==")
	answer := make(chan string)
	go func() { answer <- get(base + "/slow") }()
	time.Sleep(200 * time.Millisecond) // the request is running now
	stop()                             // in a real program: Ctrl+C or a signal from the system
	fmt.Println("the running request:", <-answer)
	fmt.Println("serve returned:", <-finished)
	fmt.Println("a new request:", get(base+"/books"))

	fmt.Println("\n== 7. the log ==")
	fmt.Print(logText.String())
	return nil
}

func smallest() error {
	fmt.Println("== 1. the smallest server ==")
	mux := http.NewServeMux()
	mux.HandleFunc("GET /hello/{name}", func(w http.ResponseWriter, r *http.Request) {
		fmt.Fprintf(w, "Hello, %s!\n", r.PathValue("name"))
	})
	ln, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		return err
	}
	srv := &http.Server{Handler: mux, ReadHeaderTimeout: 5 * time.Second}
	go srv.Serve(ln) // runs until Close
	defer srv.Close()

	res, err := http.Get("http://" + ln.Addr().String() + "/hello/Ada")
	if err != nil {
		return err
	}
	defer res.Body.Close()
	body, err := io.ReadAll(res.Body)
	fmt.Printf("%d %q\n", res.StatusCode, body)
	return err
}

var client = &http.Client{Timeout: 5 * time.Second}

// show sends a request and prints the answer.
func show(method, url, body string) {
	req, err := http.NewRequest(method, url, strings.NewReader(body))
	if err != nil {
		fmt.Println(err)
		return
	}
	res, err := client.Do(req)
	if err != nil {
		fmt.Println(err)
		return
	}
	defer res.Body.Close()
	text, _ := io.ReadAll(res.Body)
	fmt.Print(method, " ", req.URL.Path, " → ", res.StatusCode, " ", strings.TrimSpace(string(text)))
	for _, name := range []string{"Location", "Allow"} {
		if v := res.Header.Get(name); v != "" {
			fmt.Print("  ", name, ": ", v)
		}
	}
	fmt.Println()
}

func get(url string) string {
	res, err := client.Get(url)
	if err != nil {
		return "no connection"
	}
	defer res.Body.Close()
	text, _ := io.ReadAll(res.Body)
	return fmt.Sprint(res.StatusCode, " ", string(text))
}

func impatient(url string) {
	ctx, cancel := context.WithTimeout(context.Background(), 100*time.Millisecond)
	defer cancel()
	req, err := http.NewRequestWithContext(ctx, "GET", url, nil)
	if err != nil {
		fmt.Println(err)
		return
	}
	_, err = client.Do(req)
	fmt.Println(errors.Is(err, context.DeadlineExceeded))
}
