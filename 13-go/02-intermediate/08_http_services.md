# HTTP services — a server that you can put on the internet, with the standard library

**13 · Go › Intermediate · Lesson 08** · ~90 min · Level: Core · Prerequisites: [Interfaces](../01-basics/07_interfaces.md), [Goroutines and channels](03_goroutines_and_channels.md), [Testing, benchmarks and fuzzing](06_testing_benchmarks_and_fuzzing.md), [I/O, files, JSON and time](07_io_files_json_and_time.md), [HTTP](../../02-core-cs/03-networking/05_http.md) · updated: 2026-12-30

> **Run the example** (from `13-go/code`): `go run ./examples/i08...`. It starts a server on `127.0.0.1`, sends requests to it and stops.
> **Check your exercises:** `go test ./exercises/i08...`, one exercise only: `go test ./exercises/i08... -run TestHello` · solutions in `code/solutions/i08_http_services/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Write handlers and route them by method and path, without a framework.
- Read and write JSON with size limits and the right status codes.
- Handle errors in one place, and wrap handlers in middleware.
- Write structured logs with `log/slog`.
- Set the time limits that a server and a client need, and use the context of a request.
- Stop a server without cutting off running requests.
- Test all of it without a port.

## Big picture

In Python you'd take FastAPI or Flask plus a server such as uvicorn. In Rust you'd take axum on top of Tokio. In Go, the package `net/http` contains the router, the server and the client, and all three are made for real use, not only for trying things out.

Think of a restaurant. The **server** opens the door and gives every guest a waiter of their own (a goroutine). The **mux** is the person at the entrance who reads the order and sends it to the right cook. A **handler** is a cook. **Middleware** is everything that happens to all orders: writing them down, checking the reservation. And at closing time a good restaurant locks the door, but lets the guests finish their meals.

The heart of it is one small interface:

```go sketch
type Handler interface {
	ServeHTTP(w ResponseWriter, r *Request)
}
```

`r` is the request. Into `w` you write the answer. It's an `io.Writer`, so everything from [lesson 07](07_io_files_json_and_time.md) works with it.

## 1. The smallest server

```go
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
```

```text
200 "Hello, Ada!\n"
```

**What just happened:** `HandleFunc` turned an ordinary function into a `Handler`. The server listens on port 0, which means "any free port", and only on `127.0.0.1`, so nobody else on the network can reach it. The word `go` starts `Serve` in the background, because it runs until the server is closed. Then the same program sent a request to itself.

In a real service the address comes from the configuration, and `srv.ListenAndServe()` does both steps in one. Be careful with an address like `:8080`. Without a host, the server listens on **all** network interfaces.

**Every request runs in its own goroutine.** So handlers run at the same time, and shared data needs protection. The bookshelf of this lesson holds a `sync.Mutex`, a lock that only one goroutine can have:

```go
func (s *Shelf) Add(title string) Book {
	s.mu.Lock()
	defer s.mu.Unlock()
	b := Book{ID: len(s.books) + 1, Title: title}
	s.books = append(s.books, b)
	return b
}
```

Without the lock, two requests could get the same ID. [Sync and the memory model](05_sync_and_the_memory_model.md) explains mutexes and the race detector.

## 2. Routes

Since Go 1.22, a pattern may contain a method and placeholders:

```go
mux := http.NewServeMux()
mux.Handle("GET /books", a.handler(a.list))
mux.Handle("POST /books", a.handler(a.create))
mux.Handle("GET /books/{id}", a.handler(a.show))
```

```text
GET /books/1 → 200 {"id":1,"title":"Dune"}
GET /books/7 → 404 {"error":"no such book"}
GET /books/x → 400 {"error":"the id must be a number"}
DELETE /books → 405 Method Not Allowed  Allow: GET, HEAD, POST
GET /nothing → 404 404 page not found
```

**What just happened:** `r.PathValue("id")` gave the handler the part of the path. The last two answers came from the mux itself: the path `/books` exists but has no `DELETE`, and `/nothing` doesn't exist. `GET` also covers `HEAD`.

| Pattern | Matches |
|---|---|
| `GET /books/{id}` | exactly one part: `/books/7`, not `/books/7/pages` |
| `GET /files/{path...}` | the whole rest: `/files/a/b.txt` |
| `GET /{$}` | only `/` |
| `/static/` | everything below `/static/` (the slash at the end does it) |

If two patterns fit, the more specific one wins, in whatever order you wrote them: `/books/latest` before `/books/{id}`. If neither is more specific, the program panics at the start and names both lines. The values are always strings, so you convert and check them yourself.

Many older tutorials say that you need a router package such as `gorilla/mux` or `chi`. For methods and path values you don't any more. `chi` and `gin` still offer groups of routes and ready-made middleware.

## 3. JSON out, JSON in

```go
func writeJSON(w http.ResponseWriter, status int, v any) error {
	data, err := json.Marshal(v)
	if err != nil {
		return err // nothing is sent yet, so the caller can still answer 500
	}
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(status)
	_, err = w.Write(data)
	return err
}
```

**The order is fixed:** headers, status, body. The first `Write` sends the status 200 if you haven't chosen another one, and after that neither status nor headers can change. A second status only produces a line in the log:

```console
http: superfluous response.WriteHeader call from main.main.func1 (main.go:14)
```

Reading needs more care, because the body comes from a stranger:

```go
const maxBody = 1000 // bytes, enough for a book

func readJSON(w http.ResponseWriter, r *http.Request, v any) error {
	body := http.MaxBytesReader(w, r.Body, maxBody)
	err := json.UnmarshalRead(body, v, json.RejectUnknownMembers(true))
	if _, ok := errors.AsType[*http.MaxBytesError](err); ok {
		return &apiError{http.StatusRequestEntityTooLarge, "the body is too large"}
	}
	if e, ok := errors.AsType[*json.SemanticError](err); ok {
		return &apiError{http.StatusBadRequest, fmt.Sprintf("unknown field or wrong type: %s", e.JSONPointer)}
	}
	if err != nil {
		return &apiError{http.StatusBadRequest, "the body isn't valid JSON"}
	}
	return nil
}
```

```text
POST /books → 201 {"id":2,"title":"Emma"}  Location: /books/2
GET /books → 200 [{"id":1,"title":"Dune"},{"id":2,"title":"Emma"}]
POST /books → 400 {"error":"unknown field or wrong type: /titel"}
POST /books → 400 {"error":"the body isn't valid JSON"}
POST /books → 413 {"error":"the body is too large"}
```

**What just happened:** `MaxBytesReader` stops after 1,000 bytes and has the connection closed, so nobody can fill your memory. The package here is `encoding/json/v2` (Go 1.27). It refused the misspelt field `titel` and told us where it was. The client gets a short message of our own and not the text of the Go error, which names Go types.

Create a separate struct for the input. If you decode straight into `Book`, a client can also set the `id`.

## 4. Handlers that return an error

`ServeHTTP` returns nothing. The usual consequence is code like this, with a bug that everybody writes once:

```go sketch
if err != nil {
	http.Error(w, "bad", 400)
	// the return is missing: the handler goes on
}
```

The client gets status 400 and then **both** texts in the body. A small adapter avoids that. Our handlers return an error, and one function decides what the client sees:

```go
func (a *api) handler(f func(w http.ResponseWriter, r *http.Request) error) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		err := f(w, r)
		if err == nil {
			return
		}
		e, ok := errors.AsType[*apiError](err)
		if !ok { // our own problem: details go to the log, not to the client
			a.log.Error("request failed", "path", r.URL.Path, "err", err)
			e = &apiError{http.StatusInternalServerError, "internal error"}
		}
		writeJSON(w, e.Status, e)
	})
}
```

```go
func (a *api) show(w http.ResponseWriter, r *http.Request) error {
	id, err := strconv.Atoi(r.PathValue("id"))
	if err != nil {
		return &apiError{http.StatusBadRequest, "the id must be a number"}
	}
	book, ok := a.shelf.Get(id)
	if !ok {
		return &apiError{http.StatusNotFound, "no such book"}
	}
	return writeJSON(w, http.StatusOK, book)
}
```

**What just happened:** `show` reads like any other Go function. An `apiError` is meant for the client. Every other error becomes a plain 500, and its text stays in our log. A database error with a table name in it is useful for attackers, so it shouldn't leave the house. The `api` struct holds what the handlers need (the shelf, the logger). No global variables.

## 5. Middleware

A middleware takes a handler and returns a handler. That's all:

```go
func logRequests(log *slog.Logger, next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		start := time.Now()
		rec := &statusRecorder{ResponseWriter: w, status: http.StatusOK}
		next.ServeHTTP(rec, r)
		log.Info("request", "method", r.Method, "path", r.URL.Path,
			"status", rec.status, "took", time.Since(start))
	})
}
```

What stands before `next.ServeHTTP` happens on the way in, what stands after it on the way out. A `ResponseWriter` can't tell you which status was sent. So we hand over our own writer, which embeds the real one and writes the number down:

```go
type statusRecorder struct {
	http.ResponseWriter
	status int
}

func (s *statusRecorder) WriteHeader(status int) {
	s.status = status
	s.ResponseWriter.WriteHeader(status)
}
```

The second middleware catches panics. The route `/broken` reads `books[0]` of an empty slice:

```go
return logRequests(log, recoverPanics(log, mux))
```

```text
GET /broken → 500 internal error
```

```mermaid
flowchart LR
    C["client"] --> L1["logRequests<br/>note the start time"]
    L1 --> R1["recoverPanics<br/>defer recover"]
    R1 --> M["mux"]
    M --> H["handler"]
    H --> R2["recoverPanics<br/>panic? answer 500"]
    R2 --> L2["logRequests<br/>write the log line"]
    L2 --> D["client gets the answer"]
```

**What just happened:** the chain reads from the outside to the inside. The log is outside, so it also sees the 500 that `recoverPanics` wrote. The other way round, the panic would fly past the logger.

`net/http` recovers from panics too, so the server survives in any case. But then it cuts the connection, and the client sees only `EOF`. Neither helps for goroutines that you start **inside** a handler. A panic there ends the program.

Typical middleware: request IDs, authentication, rate limits, compression, metrics. For forms and cookies in browsers, `http.CrossOriginProtection` (since Go 1.25) rejects requests from foreign pages. [XSS and CSRF](../../12-cybersecurity/03-web-application-security/03_xss_and_csrf.ipynb) explains the attack.

## 6. Structured logs

`fmt.Println` writes text for people. In production, programs read the logs, so each line should be data. That's `log/slog`:

```text
{"level":"INFO","msg":"request","method":"GET","path":"/books/1","status":200}
...
{"level":"ERROR","msg":"panic","path":"/broken","value":"runtime error: index out of range [0] with length 0"}
{"level":"INFO","msg":"request","method":"GET","path":"/broken","status":500}
```

**What just happened:** after the message come pairs of key and value. A `JSONHandler` made JSON of them, and a `TextHandler` would write `key=value`. Normally each line also has `time`, and ours would have `took`. The example leaves both out with the option `ReplaceAttr`, because otherwise its output would change from run to run. The same option is useful for hiding passwords.

- Levels are `Debug`, `Info`, `Warn`, `Error`. The option `Level` sets the lowest one that is written.
- `log.With("request_id", id)` returns a logger that adds this pair to every line.
- An odd number of arguments gives `!BADKEY` in the log. `go vet` finds that mistake.
- In tests, use `slog.New(slog.DiscardHandler)` (Go 1.24).

Keep the message fixed and put the variable parts into attributes. `"request"` with `path=/books/1` can be counted and filtered, `"request for /books/1"` can't.

## 7. Time limits

A client that opens a connection and then sends one byte per minute keeps a goroutine and a connection busy. Ten thousand of them stop your service. **By default, a Go server waits for ever.** So never use `http.ListenAndServe(addr, h)` for something public. Create the server yourself:

```go
return &http.Server{
	Handler:           h,
	ReadHeaderTimeout: 5 * time.Second,
	ReadTimeout:       10 * time.Second,
	WriteTimeout:      20 * time.Second,
	IdleTimeout:       time.Minute,
}
```

| Field | Limits |
|---|---|
| `ReadHeaderTimeout` | the headers of a request; the most important one |
| `ReadTimeout` | the whole request with its body |
| `WriteTimeout` | from the end of the headers to the end of the answer; too short for large downloads or streams |
| `IdleTimeout` | how long an unused connection stays open for the next request |

**The client has no limit either.** `http.Get` and `http.DefaultClient` wait for ever if the other side doesn't answer. Create one client with a limit and use it everywhere, because it reuses connections:

```go
var client = &http.Client{Timeout: 5 * time.Second}
```

A limit for one call comes from a `context`, an object that carries "stop now" through your program:

```go
ctx, cancel := context.WithTimeout(context.Background(), 100*time.Millisecond)
defer cancel()
req, err := http.NewRequestWithContext(ctx, "GET", url, nil)
if err != nil {
	fmt.Println(err)
	return
}
_, err = client.Do(req)
fmt.Println(errors.Is(err, context.DeadlineExceeded))
```

```text
== 5. a client with a time limit ==
true
```

Two more rules for clients. Always close `res.Body`, or the connection isn't reused and the program slowly runs out of them. And check `res.StatusCode`: a 404 or 500 is **not** an error for `client.Do`. An error means that there was no answer.

## 8. The context of a request

What happened on the server when that client gave up after 100 milliseconds?

```go
func (a *api) slow(w http.ResponseWriter, r *http.Request) error {
	select {
	case <-time.After(time.Second):
		return writeJSON(w, http.StatusOK, "done")
	case <-r.Context().Done():
		a.log.Info("stopped early", "reason", r.Context().Err())
		return nil // nobody is listening any more
	}
}
```

```text
{"level":"INFO","msg":"stopped early","reason":"context canceled"}
```

**What just happened:** `select` waits for whichever comes first: the second is over, or the context of the request is cancelled. The server cancels it as soon as the client closes the connection. So the handler stopped at once. Pass `r.Context()` on to everything that takes time: `db.QueryContext(ctx, …)`, requests to other services. Then the work ends when nobody needs it any more. [Select, context and concurrency patterns](04_select_context_and_concurrency_patterns.md) covers both tools in detail.

## 9. Stopping without damage

A new version goes live, and the system sends your program a signal: please stop. If it ends at once, all running requests fail.

```go
func serve(ctx context.Context, srv *http.Server, ln net.Listener) error {
	failed := make(chan error, 1)
	go func() { failed <- srv.Serve(ln) }()

	select {
	case err := <-failed:
		return err
	case <-ctx.Done(): // somebody asked us to stop
	}
	limit, cancel := context.WithTimeout(context.Background(), 10*time.Second)
	defer cancel()
	return srv.Shutdown(limit)
}
```

In `main`, the context comes from the signals of the operating system:

```go sketch
ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
defer stop()
err := serve(ctx, srv, ln)
```

The example starts the slow request (one second), asks the server to stop after 0.2 seconds, and looks at what happens:

```text
the running request: 200 "done"
serve returned: <nil>
a new request: no connection
```

```mermaid
sequenceDiagram
    participant S as system
    participant P as serve
    participant H as slow handler
    participant C as client
    C->>H: GET /slow
    S->>P: SIGTERM, ctx is done
    P->>P: Shutdown closes the listener
    Note over P: new connections are refused
    H->>C: 200 done
    P->>P: no request left
    P->>S: return nil, the program ends
```

**What just happened:** `Shutdown` closed the door first and then waited for the running request. After ten seconds it would have given up. `Serve` returns at the moment when `Shutdown` **begins**, with `http.ErrServerClosed`. If your `main` ends at that point, the running requests are cut off after all. That's why `serve` waits for `Shutdown` and not for `Serve`.

## 10. Tests

You know `httptest.NewRecorder` from [lesson 06](06_testing_benchmarks_and_fuzzing.md). Because `newHandler` returns the complete chain, one call tests routes, middleware and handler together:

```go
h := newHandler(&Shelf{}, slog.New(slog.DiscardHandler))
rec := httptest.NewRecorder()
h.ServeHTTP(rec, httptest.NewRequest("POST", "/books", strings.NewReader(tc.body)))
if rec.Code != tc.status {
	t.Errorf("status %d, want %d, body %s", rec.Code, tc.status, rec.Body)
}
```

For a client and a server together there's `httptest.NewTestServer` (since Go 1.27). It has a network in memory, so it works in a `synctest` bubble, with the fake clock:

```go
synctest.Test(t, func(t *testing.T) {
	srv := httptest.NewTestServer(t, newHandler(&Shelf{}, slog.New(slog.DiscardHandler)))
	client := srv.Client() // sends every address to srv
	ctx, cancel := context.WithTimeout(t.Context(), 300*time.Millisecond)
	defer cancel()
	req, err := http.NewRequestWithContext(ctx, "GET", "http://example.com/slow", nil)
	// ...
	start := time.Now()
	_, err = client.Do(req)
	if !errors.Is(err, context.DeadlineExceeded) {
		t.Errorf("got %v, want a timeout", err)
	}
	if took := time.Since(start); took != 300*time.Millisecond {
		t.Errorf("took %v, want 300ms", took)
	}
})
```

**What just happened:** the test checks that a timeout comes after **exactly** 300 milliseconds, and it needs none. `t.Context()` (Go 1.24) is a context that's cancelled at the end of the test.

## From Python and Rust

| Task | Python (FastAPI) | Rust (axum) | Go |
|---|---|---|---|
| a route | `@app.get("/books/{id}")` | `.route("/books/{id}", get(show))` | `mux.HandleFunc("GET /books/{id}", show)` |
| path value | parameter `id: int`, checked | `Path(id): Path<u32>`, checked | `r.PathValue("id")`, a string |
| JSON body | parameter with a pydantic model | `Json(book): Json<NewBook>` | decode it yourself |
| JSON answer | `return book` | `Json(book)` | your own `writeJSON` |
| report an error | `raise HTTPException(404)` | return a type with `IntoResponse` | write the status, or an adapter |
| shared things | `Depends(get_db)` | `State(app)` | fields of a struct |
| middleware | `@app.middleware("http")` | tower layers | a function from handler to handler |
| what runs a request | the event loop, or a thread pool | a Tokio task | a goroutine |
| stopping | the server (uvicorn) does it | `with_graceful_shutdown` | `srv.Shutdown(ctx)` |
| API documentation | generated | crate `utoipa` | a tool of your choice |

**The shift from Python.** There's no `async`. You write blocking code, and each request has its own goroutine. You also get less for free: no validation from types, no generated documentation page. In exchange you see every step, and one binary contains the server. A global dictionary that was "safe enough" in Python is a data race in Go.

**The shift from Rust.** axum checks at compile time that a handler's parameters can be extracted, and the borrow checker forces `Arc<Mutex<…>>` on you. Go checks neither. A forgotten mutex compiles, and only `go test -race` finds it. The structure is the same: axum's layers are middleware, and `State` is the struct with the handlers.

## Visualize it

Where can a request end, and with which status?

```mermaid
flowchart TD
    A["request arrives"] --> B{"headers within<br/>ReadHeaderTimeout?"}
    B -- "no" --> X["connection closed"]
    B -- "yes" --> C{"path known?"}
    C -- "no" --> N["404"]
    C -- "yes" --> D{"method known?"}
    D -- "no" --> M["405 with Allow"]
    D -- "yes" --> E{"body within the limit?"}
    E -- "no" --> T["413"]
    E -- "yes" --> F{"input valid?"}
    F -- "no" --> G["400"]
    F -- "yes" --> H{"did our code work?"}
    H -- "no" --> I["500, details in the log"]
    H -- "yes" --> J["200, 201 or 204"]
```

**Reading the diagram:** the server and the mux answer the first three questions for you. The rest is your code, and `readJSON` and `handler` answer it in one place each. A 4xx says "you, the client, should change something". A 5xx says "that's our fault". [API design](../../10-system-design/01-fundamentals/10_api_design.md) goes deeper into status codes.

## Common mistakes

- **`http.ListenAndServe` for a public service.** It has no time limits. → Your own `http.Server` with at least `ReadHeaderTimeout`.
- **`http.Get` in production code.** It can wait for ever. → A shared client with `Timeout`.
- **No `return` after `http.Error`.** The handler goes on. → Handlers that return an error.
- **Setting a header after `WriteHeader` or `Write`.** It's ignored silently. → Headers first.
- **A map or a counter without a mutex.** → Lock it, and run the tests with `-race`.
- **Holding the mutex while writing the answer.** One slow client blocks all others. → Copy the data, unlock, then write.
- **Not closing `res.Body`.** → `defer res.Body.Close()` directly after the error check.
- **Using `r.Context()` for work that should go on after the answer.** It's cancelled when the handler returns. → `context.WithoutCancel(r.Context())`, and a limit of its own.
- **Sending `err.Error()` to the client.** It may contain internals. → A message of your own, details into the log.

## Interview corner

**Q1. How does `net/http` handle many requests at the same time?**

<details><summary>Answer</summary>

It starts a goroutine for each connection, and each request is handled there (for HTTP/2, one goroutine per request). Handlers may block, because goroutines are cheap and the runtime parks them while they wait. The consequence: handlers share memory, so shared data needs a mutex, a channel or a database.
</details>

**Q2. What is middleware, and how do you write it in Go?**

<details><summary>Answer</summary>

A function `func(http.Handler) http.Handler`. The result does something before and after calling the inner handler, or doesn't call it at all, for example when a login is missing. You chain them by nesting. The order matters: the outermost sees the request first and the answer last.
</details>

**Q3. Which timeouts does a Go HTTP server need?**

<details><summary>Answer</summary>

`ReadHeaderTimeout` against slow clients (Slowloris attacks), `ReadTimeout` or a limit per request for the body, `WriteTimeout` for the answer, and `IdleTimeout` for unused connections. The defaults are "no limit". Handlers also need their own limits through `context`, because `WriteTimeout` doesn't stop the handler's code.
</details>

**Q4. How does a graceful shutdown work?**

<details><summary>Answer</summary>

Catch SIGTERM with `signal.NotifyContext`, then call `srv.Shutdown(ctx)`. It closes the listener, closes idle connections and waits until active ones are done or `ctx` expires. `Serve` returns `ErrServerClosed` at once, so `main` must wait for `Shutdown`. WebSockets and your own background goroutines aren't covered, you have to stop them yourself.
</details>

**Q5. When is the context of a request cancelled?**

<details><summary>Answer</summary>

When the client closes the connection, when an HTTP/2 request is cancelled, and when `ServeHTTP` returns. Passing it to database calls and outgoing requests stops useless work. Because of the last case, background work that outlives the request must not use it.
</details>

**Q6. `client.Do` returned no error. Is everything fine?**

<details><summary>Answer</summary>

No. It only means that an answer arrived. You still have to check the status code, close the body and handle errors while reading it. The client's `Timeout` covers reading the body too.
</details>

**Q7. Do you need a web framework in Go?**

<details><summary>Answer</summary>

Often not. Since Go 1.22 the standard mux knows methods and path values, and middleware is a plain function. Routers such as chi stay compatible with `http.Handler` and add groups of routes. Frameworks such as gin or echo bring binding and validation, but have their own handler types, which ties your code to them.
</details>

## Exercises

Open `code/exercises/i08_http_services/exercises.go`. All tests fail at the start. No exercise needs a port.

### Exercise 1 — hello (easy)

`Hello()` returns a handler for `GET /hello/{name}` with an optional `?lang=de`. Other methods get 405, other paths 404. (`TestHello`)

<details><summary>Solution</summary>

```go
func Hello() http.Handler {
	mux := http.NewServeMux()
	mux.HandleFunc("GET /hello/{name}", func(w http.ResponseWriter, r *http.Request) {
		word := "Hello"
		if r.URL.Query().Get("lang") == "de" {
			word = "Hallo"
		}
		fmt.Fprintf(w, "%s, %s!", word, r.PathValue("name"))
	})
	return mux
}
```
The mux answers 404 and 405 for you. Without a `Content-Type`, Go guesses one from the first bytes. Here they're always "Hello" or "Hallo", so it's `text/plain`. If a user could decide how the text starts, `<html>` would turn it into a web page. So set the type yourself in real services.
</details>

### Exercise 2 — read a note (medium)

`ReadNote(w, r)` returns the text and 200, or 415, 413 or 400. Hint: `mime.ParseMediaType` takes `application/json; charset=utf-8` apart. (`TestReadNote`)

<details><summary>Solution</summary>

```go
func ReadNote(w http.ResponseWriter, r *http.Request) (text string, status int) {
	kind, _, err := mime.ParseMediaType(r.Header.Get("Content-Type"))
	if err != nil || kind != "application/json" {
		return "", http.StatusUnsupportedMediaType
	}
	var in struct {
		Text string `json:"text"`
	}
	body := http.MaxBytesReader(w, r.Body, 1000)
	err = json.UnmarshalRead(body, &in, json.RejectUnknownMembers(true))
	if _, ok := errors.AsType[*http.MaxBytesError](err); ok {
		return "", http.StatusRequestEntityTooLarge
	}
	if err != nil || in.Text == "" {
		return "", http.StatusBadRequest
	}
	return in.Text, http.StatusOK
}
```
`json` is `encoding/json/v2` here. The type check has a side effect: a foreign web page can't send `application/json` with a plain form, so the browser asks first. That stops simple CSRF attacks.
</details>

### Exercise 3 — a token at the door (medium)

`RequireToken(token, next)` lets only requests with `Authorization: Bearer <token>` pass. Everyone else gets 401 and the header `WWW-Authenticate: Bearer`. (`TestRequireToken`)

<details><summary>Solution</summary>

```go
func RequireToken(token string, next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		got, ok := strings.CutPrefix(r.Header.Get("Authorization"), "Bearer ")
		if !ok || subtle.ConstantTimeCompare([]byte(got), []byte(token)) != 1 {
			w.Header().Set("WWW-Authenticate", "Bearer")
			http.Error(w, "a valid token is required", http.StatusUnauthorized)
			return
		}
		next.ServeHTTP(w, r)
	})
}
```
`==` stops at the first different byte. From many measurements an attacker could learn how much of the token is right. `subtle.ConstantTimeCompare` always takes the same time for texts of the same length. In a real service the token comes from the environment, never from the code.
</details>

### Exercise 4 — the log line (medium)

`LogRequests(log, next)` writes the message `request` with `method`, `path` and `status` after each answer. Think of handlers that never call `WriteHeader`. (`TestLogRequests`)

<details><summary>Solution</summary>

```go
type statusWriter struct {
	http.ResponseWriter
	status int // 0 until the handler has answered
}

func (s *statusWriter) WriteHeader(status int) {
	s.status = cmp.Or(s.status, status) // the first call counts
	s.ResponseWriter.WriteHeader(status)
}

// LogRequests writes one line per request to log, after the answer:
// message "request" with the attributes method, path and status.
func LogRequests(log *slog.Logger, next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		sw := &statusWriter{ResponseWriter: w}
		next.ServeHTTP(sw, r)
		log.Info("request", "method", r.Method, "path", r.URL.Path,
			"status", cmp.Or(sw.status, http.StatusOK))
	})
}
```
The wrapper hides extra abilities of the original writer, such as `Flush` for streaming. If you add a method `Unwrap() http.ResponseWriter`, handlers can reach them again through `http.NewResponseController(w)`.
</details>

### Exercise 5 — repair the client (medium)

`FetchNote` works on a good day. It ignores the context, never closes the body and takes a 404 for a note. Repair it. (`TestFetchNote`)

<details><summary>Solution</summary>

```go
func FetchNote(ctx context.Context, client *http.Client, url string) (Note, error) {
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, url, nil)
	if err != nil {
		return Note{}, err
	}
	res, err := client.Do(req)
	if err != nil {
		return Note{}, err
	}
	defer res.Body.Close()
	if res.StatusCode != http.StatusOK {
		return Note{}, fmt.Errorf("get %s: status %s", url, res.Status)
	}
	var n Note
	if err := json.UnmarshalRead(io.LimitReader(res.Body, 1<<20), &n); err != nil {
		return Note{}, fmt.Errorf("get %s: %w", url, err)
	}
	return n, nil
}
```
The tricky case is the 404 with a JSON body: `{"error": "no such note"}` decodes into an empty `Note` without any error. The test replaces the network by its own `http.RoundTripper`, an interface with one method.
</details>

### Exercise 6 — the whole service (hard)

`NewNotes()` returns a service with `POST /notes`, `GET /notes`, `GET /notes/{id}` and `DELETE /notes/{id}`. Read the comment in the file for the details. Use `ReadNote`. Run the test with `-race` too. (`TestNotes`, `TestNotesAtTheSameTime`)

<details><summary>Solution</summary>

```go
type notes struct {
	mu   sync.Mutex // protects last and byID
	last int
	byID map[int]Note
}
// ...
func NewNotes() http.Handler {
	s := &notes{byID: map[int]Note{}}
	mux := http.NewServeMux()
	mux.HandleFunc("POST /notes", s.create)
	mux.HandleFunc("GET /notes", s.list)
	mux.HandleFunc("GET /notes/{id}", s.get)
	mux.HandleFunc("DELETE /notes/{id}", s.delete)
	return mux
}

func (s *notes) create(w http.ResponseWriter, r *http.Request) {
	text, status := ReadNote(w, r)
	if status != http.StatusOK {
		http.Error(w, http.StatusText(status), status)
		return
	}
	s.mu.Lock()
	s.last++
	n := Note{ID: s.last, Text: text}
	s.byID[n.ID] = n
	s.mu.Unlock() // before writing: a slow client must not block the others

	w.Header().Set("Location", fmt.Sprintf("/notes/%d", n.ID))
	writeJSON(w, http.StatusCreated, n)
}

func (s *notes) list(w http.ResponseWriter, r *http.Request) {
	s.mu.Lock()
	all := slices.Collect(maps.Values(s.byID))
	s.mu.Unlock()
	slices.SortFunc(all, func(a, b Note) int { return cmp.Compare(a.ID, b.ID) })
	writeJSON(w, http.StatusOK, all) // json/v2 writes a nil slice as []
}
```
The other two handlers and `writeJSON` are in `solutions.go`. Two traps wait in `list`. With `encoding/json` v1, a nil slice becomes `null`, so you'd need `[]Note{}`. And the order of a map is random, so sort. IDs come from a counter and not from `len(byID)+1`, or an ID would be used again after a `DELETE`.
</details>

## Recap

- A handler has one method, `ServeHTTP(w, r)`. The mux routes by method and path since Go 1.22.
- Every request has its own goroutine: protect shared data.
- Headers, then status, then body. Limit every body with `http.MaxBytesReader`.
- Let handlers return errors, and turn them into answers in one place. Internal details go to the log.
- Middleware is a function from handler to handler. The outermost one sees everything.
- Servers and clients have no time limits by default. Set them, and pass `r.Context()` on.
- Stop with `Shutdown`, and wait for it.
- Test with `httptest`, and with `NewTestServer` plus `synctest` when time matters.

## Go deeper

- [Routing Enhancements for Go 1.22](https://go.dev/blog/routing-enhancements) — patterns, precedence and conflicts, from the Go team.
- [The complete guide to Go net/http timeouts](https://blog.cloudflare.com/the-complete-guide-to-golang-net-http-timeouts/) — which timer runs when, with drawings.
- [How I write HTTP services in Go after 13 years](https://grafana.com/blog/2024/02/09/how-i-write-http-services-in-go-after-13-years/) — a structure for larger services, without a framework.
- [Structured Logging with slog](https://go.dev/blog/slog) — the design and the cost of attributes.
- [Package net/http](https://pkg.go.dev/net/http) — read the parts about `ServeMux`, `Server` and `Client`.
- [Package httptest](https://pkg.go.dev/net/http/httptest) — the new in-memory network is described at `Server`.
- LeetCode has no servers, but routing is a tree search: [Design Add and Search Words Data Structure](https://leetcode.com/problems/design-add-and-search-words-data-structure/) (Medium, placeholders in a tree) · [Simplify Path](https://leetcode.com/problems/simplify-path/) (Medium, cleaning a URL path).

**Next:** [lesson 09 — Idiomatic Go and project layout](09_idiomatic_go_and_project_layout.md).
