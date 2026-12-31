// Go and Python: one small service, reachable over three bridges.
//
//	go run ./examples/a07...           # a tour in Go
//	go run ./examples/a07... -serve    # bridge 1: HTTP, until its input ends (Ctrl+D)
//	go run ./examples/a07... -work     # bridge 2: JSON lines on stdin and stdout
//
// The lab notebook of the lesson builds the program and the library, and calls them from Python.
package main

import (
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"os"
	"os/exec"
	"strings"
)

func main() {
	var err error
	switch strings.Join(os.Args[1:], " ") {
	case "-serve":
		err = serve(os.Stdin, os.Stdout)
	case "-work":
		err = work(os.Stdin, os.Stdout)
	default:
		err = tour()
	}
	if err != nil {
		fmt.Fprintln(os.Stderr, "error:", err)
		os.Exit(1)
	}
}

func tour() error {
	fmt.Println("== 1. the job ==")
	words := []string{"tea", "toffee", "coffee", "milk"}
	fmt.Println(Distance("cofee", "coffee"), Distance("cofee", "toffee"), Distance("Käse", "Vase"))
	fmt.Printf("%+v\n", Closest(Request{Query: "cofee", Words: words, Workers: 2}))

	fmt.Println("\n== 2. bridge 1: HTTP ==")
	srv := httptest.NewServer(handler())
	defer srv.Close()
	res, err := http.Post(srv.URL+"/closest", "application/json",
		strings.NewReader(`{"query": "cofee", "words": ["tea", "toffee", "coffee"]}`))
	if err != nil {
		return err
	}
	defer res.Body.Close()
	body, err := io.ReadAll(res.Body)
	fmt.Print(res.StatusCode, " ", string(body))
	if err != nil {
		return err
	}

	fmt.Println("\n== 3. bridge 2: a child process ==")
	self, err := os.Executable()
	if err != nil {
		return err
	}
	child := exec.Command(self, "-work")
	child.Stdin = strings.NewReader(`{"query": "cofee", "words": ["tea", "coffee"]}
this isn't JSON
{"query": "mlik", "words": ["tea", "milk"]}
`)
	out, err := child.Output() // starts it, waits for the end, returns its stdout
	fmt.Print(string(out))
	if err != nil {
		return err
	}

	fmt.Println("\n== 4. bridge 3: the shared library, seen from C ==")
	fmt.Println(throughC("cofee", "tea\ncoffee\nmilk"))
	return nil
}
