# Services in production — configure it, watch it, stop it, ship it

**13 · Go › Advanced · Lesson 05** · ~90 min · Level: Core · Prerequisites: [HTTP services](../02-intermediate/08_http_services.md), [Select, context and concurrency patterns](../02-intermediate/04_select_context_and_concurrency_patterns.md), [Testing, benchmarks and fuzzing](../02-intermediate/06_testing_benchmarks_and_fuzzing.md) · updated: 2026-12-31

> **Run the example** (from `13-go/code`): `go run ./examples/a05...`. It starts a service with two ports on `127.0.0.1`, sends requests to it and stops it.
> **Check your exercises:** `go test ./exercises/a05...`, one exercise only: `go test ./exercises/a05... -run TestReadSecret` · solutions in `code/solutions/a05_services_in_production/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Read the configuration from the environment, and report all mistakes at once.
- Tell "alive" from "ready", and know what each answer triggers.
- Find all log lines of one request with a request ID.
- Export metrics in the format of Prometheus, and look into a running process with `pprof`.
- Repeat failed calls without making the failure worse.
- Stop a service without losing a request.
- Pack a Go program into an image of a few megabytes, and explain what gRPC does.

## Big picture

[HTTP services](../02-intermediate/08_http_services.md) built a server with time limits, middleware, logs and `Shutdown`. That's enough while you sit next to it. In production, nobody sits next to it. Other programs start it, ask it how it feels, read its numbers and stop it, several times a day.

Think of a food truck. Cooking is the business logic. But the truck also needs a list of today's settings, a sign that says "open" or "back in five minutes", a cash book, a door at the back for the mechanic, and a rule for the evening: turn the sign first, serve the people in the queue, then switch off the stove.

```mermaid
flowchart LR
    U["users"] --> LB["load balancer"]
    LB --> P
    K["Kubernetes"] --> I
    M["Prometheus"] --> I
    Y["you"] --> I
    subgraph S["your service, one process"]
        P["public port<br/>/orders/7"]
        I["internal port<br/>/healthz, /readyz<br/>/metrics<br/>/debug/pprof/"]
    end
```

| Who asks? | What for? | Section |
|---|---|---|
| the platform, before the start | settings | 1 |
| the platform, every few seconds | are you alive, are you ready? | 2, 7 |
| you, after a complaint | which lines belong to this request? | 3 |
| the monitoring system | how many, how slow, how many errors? | 4 |
| you, when it's slow | where does the time go? | 5 |

## 1. Configuration comes from outside

The same binary runs on your laptop, in the test system and in production. Only the settings differ, and the usual place for them is environment variables:

```go
func loadConfig(getenv func(string) string) (Config, error) {
	cfg := Config{Addr: "127.0.0.1:8080", Drain: 5 * time.Second} // the defaults
	var problems []error
	// ...
	if v := getenv("DRAIN"); v != "" {
		d, err := time.ParseDuration(v)
		if err != nil || d < 0 {
			problems = append(problems, fmt.Errorf("DRAIN: %q is not a duration such as 5s", v))
		}
		cfg.Drain = d
	}
	cfg.DatabaseURL = Secret(getenv("DATABASE_URL"))
	if cfg.DatabaseURL == "" {
		problems = append(problems, errors.New("DATABASE_URL: missing"))
	}
	return cfg, errors.Join(problems...)
}
```

First with three mistakes, then with good values:

```text
LOG_LEVEL: slog: level string "loud": unknown name
DRAIN: "5" is not a duration such as 5s
DATABASE_URL: missing
{Addr:127.0.0.1:0 LogLevel:INFO Drain:500ms DatabaseURL:[hidden]}
```

**What just happened:** `errors.Join` collected the problems, so you repair all three before the next start and not one per start. In `main` you call `loadConfig(os.Getenv)`. Because the function takes `getenv` as an argument, a test passes a map and changes no global state.

Three rules make this work. **Read the environment once, at the start**, and pass values on. **Stop at once if something is wrong**, because a service that starts with a wrong setting fails later, at night. And **don't let secrets print themselves.** `DatabaseURL` has a type of its own:

```go
type Secret string

// String hides the value from fmt. Exercise 2 closes the other holes.
func (Secret) String() string { return "[hidden]" }
```

Where secrets come from, and why not from the image, is part of [Cloud and container security](../../12-cybersecurity/04-systems-and-network-security/05_cloud_and_container_security.md).

## 2. Alive or ready?

The platform asks two different questions, and [Kubernetes](https://kubernetes.io/docs/concepts/workloads/pods/pod-lifecycle/) reacts to them in different ways:

| Probe | Question | If the answer is no |
|---|---|---|
| liveness, here `/healthz` | does this process still work? | the container is **restarted** |
| readiness, here `/readyz` | may I send you requests? | it gets **no new requests** until the answer is yes again |

```go
func (s *service) ready(w http.ResponseWriter, r *http.Request) {
	if s.stopping.Load() {
		http.Error(w, "stopping", http.StatusServiceUnavailable)
		return
	}
	ctx, cancel := context.WithTimeout(r.Context(), time.Second)
	defer cancel()
	if err := s.store.Ping(ctx); err != nil {
		s.log.WarnContext(ctx, "not ready", "err", err)
		http.Error(w, "database unreachable", http.StatusServiceUnavailable)
		return
	}
	fmt.Fprint(w, "ready")
}
```

The example asks once with a good database and once without:

```text
healthz: 200 ok | readyz: 200 ready
healthz: 200 ok | readyz: 503 database unreachable
```

**What just happened:** `/healthz` only writes "ok". `/readyz` asked the database, with a limit of one second, because a check that hangs is worse than one that fails.

Never ask the database in the **liveness** check. When the database is down for a minute, all your containers would be restarted, again and again, and a restart doesn't repair a database. Be careful in the readiness check too: if all copies depend on one database, all of them become "not ready" together, and users get an error of the load balancer instead of your own. Check only what this copy needs for nearly every request.

## 3. One ID for all lines of a request

A thousand requests write into the same log. To find the lines of one, each request gets an ID. If the caller sent one, we keep it, so that the ID follows the request through several services:

```go
func withRequestID(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		id := r.Header.Get("X-Request-ID")
		if !validID.MatchString(id) { // missing, too long, or somebody writes into our logs
			id = rand.Text()
		}
		w.Header().Set("X-Request-ID", id)
		ctx := context.WithValue(r.Context(), idKey{}, id)
		next.ServeHTTP(w, r.WithContext(ctx))
	})
}
```

(`rand.Text` from `crypto/rand` returns a random text, since Go 1.24.) Now every log call would need `"request_id", id`, and somebody would forget it. A `slog.Handler` of our own adds it:

```go
func (h idHandler) Handle(ctx context.Context, rec slog.Record) error {
	if id, ok := ctx.Value(idKey{}).(string); ok {
		rec.AddAttrs(slog.String("request_id", id))
	}
	return h.inner.Handle(ctx, rec)
}
```

```text
{"level":"INFO","msg":"looking up an order","order":"7","request_id":"shop-41"}
{"level":"INFO","msg":"looking up an order","order":"8","request_id":"shop-42"}
{"level":"ERROR","msg":"store failed","err":"connection refused","request_id":"shop-42"}
```

**What just happened:** the handler functions called `s.log.InfoContext(r.Context(), …)` and never mentioned an ID. With `Info` instead of `InfoContext`, the handler gets an empty context and the ID is missing.

There is one trap. If you embed `slog.Handler` in your struct and write only `Handle`, the program compiles, and the IDs are gone after the first `log.With(…)`. `With` calls `WithAttrs` of the **inner** handler and gets that one back, without your wrapper. So `idHandler` also has its own `WithAttrs` and `WithGroup`.

With several services, tracing goes one step further and records who called whom and how long it took. The usual library is [OpenTelemetry](https://opentelemetry.io/docs/languages/go/), and its trace ID then plays the part of our request ID.

## 4. Metrics

A log line tells the story of one request. A metric is a number over time: requests per second, errors, seconds per answer. **Prometheus** fetches these numbers from your service every few seconds, in a simple text format:

```text
# HELP http_requests_total Answered requests.
# TYPE http_requests_total counter
http_requests_total{route="GET /orders/{id}",status="200"} 2
http_requests_total{route="GET /orders/{id}",status="500"} 1
http_requests_total{route="none",status="404"} 1
# HELP http_requests_running Requests in progress.
# TYPE http_requests_running gauge
http_requests_running 0
```

```go
func (m *metrics) measure(mux http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		m.running.Add(1)
		defer m.running.Add(-1)
		rec := &statusRecorder{ResponseWriter: w, status: http.StatusOK}
		mux.ServeHTTP(rec, r)

		route := cmp.Or(r.Pattern, "none") // "GET /orders/{id}", never the real path
		m.mu.Lock()
		defer m.mu.Unlock()
		m.requests[series{route, rec.status}]++
	})
}
```

**What just happened:** a **counter** only goes up, and Prometheus computes "per second" from two readings. A **gauge** goes up and down. The names in braces are **labels**, and each combination of values is a series of its own.

The label is `r.Pattern`, the pattern that the mux chose (Go 1.23). The real path would be a mistake: `/orders/1`, `/orders/2` and so on make a new series per order, until the memory is full. The third series shows a stranger who looked for `/wp-login.php`. They couldn't create a series of their own either.

The mux writes the pattern into **the request that it gets**. `r.WithContext` makes a copy, so `measure` has to stand between `withRequestID` and the mux. In the other order, `r.Pattern` stays empty.

We wrote the format by hand to show that there's no magic in it. In a real project, take [`client_golang`](https://pkg.go.dev/github.com/prometheus/client_golang/prometheus), which also brings numbers about goroutines and the garbage collector. The standard library has `expvar`: variables that appear as JSON under `/debug/vars`. What you should measure is the topic of [Observability](../../10-system-design/01-fundamentals/13_observability.md).

## 5. A second port, for you

`net/http/pprof` serves profiles of the **running** process: where the CPU time goes, who allocates, what all goroutines are doing. You can take a profile in production while the problem is there:

```console
go tool pprof "http://127.0.0.1:6060/debug/pprof/profile?seconds=30"
go tool pprof http://127.0.0.1:6060/debug/pprof/heap
curl "http://127.0.0.1:6060/debug/pprof/goroutine?debug=1"
```

Since Go 1.27 there's also `/debug/pprof/goroutineleak`, which shows goroutines that can never go on. How to read a profile is the topic of [Memory layout and performance](02_memory_layout_and_performance.md).

None of this is for strangers, so it gets a port of its own:

```go
func (s *service) internalHandler() http.Handler {
	mux := http.NewServeMux()
	mux.HandleFunc("GET /healthz", s.alive)
	mux.HandleFunc("GET /readyz", s.ready)
	mux.Handle("GET /metrics", s.met)
	mux.Handle("GET /debug/vars", expvar.Handler())
	mux.HandleFunc("GET /debug/pprof/", pprof.Index)
	mux.HandleFunc("GET /debug/pprof/profile", pprof.Profile)
	return mux
}
```

```text
orders_sold: 3 | cmdline is public too: true
pprof, internal port: 200
pprof, public port:   404
```

**What just happened:** the public port doesn't know the path. The first line shows that `expvar` publishes the command line of the process, one more reason to keep passwords out of flags.

Many tutorials write `import _ "net/http/pprof"`. This import registers the routes in `http.DefaultServeMux`. If your **public** server uses that mux (`http.HandleFunc`, or a server without a `Handler`), everybody can download your profiles. Importing `expvar` does the same. With your own mux, as above, nothing leaks. The internal port must not be reachable from the internet. On Kubernetes, leave it out of the ingress and use `kubectl port-forward`.

## 6. Calling others: limits and retries

Your service calls others, and they fail sometimes. A second attempt often helps. A thousand clients that all try again at the same moment keep the other side down. So the pause grows with each attempt, and it's random:

```go
// longest returns the upper limit for the pause after attempt n (0, 1, 2, …).
func longest(n int) time.Duration {
	return min(100*time.Millisecond<<n, 2*time.Second)
}

// pause returns a random duration below the limit, so that clients don't come back in step.
func pause(n int) time.Duration {
	return rand.N(longest(n))
}
```

```text
longest pauses: 100ms 200ms 400ms 800ms 1.6s 2s 2s
/flaky  3 calls  "price: 4"  <nil>
/wrong  1 calls  ""  giving up: status 404
/down   4 calls  ""  giving up: status 503
```

**What just happened:** `/flaky` failed twice and then worked. `/wrong` got one call only: a 404 says that **our** request is wrong, and it will be wrong again. `/down` got four calls, and then the caller heard about it.

Two limits work together. The client has a `Timeout` of 2 seconds for **one** attempt, and the context allows 5 seconds for **all** of them, pauses included.

Before you repeat anything, ask whether it's safe to do it twice. Reading is. "Create an order" isn't, because the first attempt may have worked and only the answer got lost. [Resilience patterns](../../10-system-design/01-fundamentals/12_resilience_patterns.md) has the whole story: idempotency keys, retry budgets and circuit breakers.

## 7. Stopping in the right order

`Shutdown` closes the port and waits for running requests. Behind a load balancer that isn't enough. The platform sends SIGTERM and tells the load balancer **at about the same time** ([Kubernetes: Termination of Pods](https://kubernetes.io/docs/concepts/workloads/pods/pod-termination/)), and for a second or so new requests still arrive. If the port is closed already, they fail. So `run` turns the sign first:

```go
	s.log.Info("stopping", "cause", context.Cause(ctx))
	s.stopping.Store(true)  // 1. /readyz answers 503 from now on
	time.Sleep(s.cfg.Drain) // 2. the load balancer needs a moment to notice

	limit, cancel := context.WithTimeout(context.Background(), 10*time.Second)
	defer cancel()
	if err := pub.Shutdown(limit); err != nil { // 3. close the port, finish what is running
		return fmt.Errorf("requests were cut off: %w", err)
	}
```

The example starts a slow request, stops the service and looks at every phase:

```text
readyz: 503 stopping
a new request while draining: 200 order 10: tea
the public port is closed, healthz: 200 ok
the slow request: 200 report finished
run returned: <nil>
{"level":"INFO","msg":"stopping","cause":"terminated signal received"}
{"level":"INFO","msg":"stopped"}
```

```mermaid
sequenceDiagram
    participant K as platform
    participant S as service
    participant L as load balancer
    K->>S: SIGTERM
    S->>S: readyz says 503
    L->>S: a late request
    S->>L: 200, we still answer
    K->>L: no more requests for this copy
    Note over S: after the drain time
    S->>S: Shutdown closes the port
    Note over S: running requests finish
    S->>K: the process ends
```

**What just happened:** the late request got its answer, the slow one too, and the internal port stayed open until the end, so that you can watch the stop. In `main`, the context comes from `signal.NotifyContext`. Since Go 1.26, `context.Cause` then names the signal, as in the log line above.

Count the seconds: drain plus `Shutdown` limit must stay below the time that the platform gives you. Kubernetes allows 30 seconds by default, and then it kills the process.

## 8. A small image

A Go binary contains everything, so the image needs hardly anything else. This Dockerfile is **not built in this course**, because it would download images:

```dockerfile
FROM golang:1.27 AS build
WORKDIR /src
COPY go.mod go.sum ./
RUN go mod download                  # cached until one of the two files changes
COPY . .
RUN CGO_ENABLED=0 go build -trimpath -ldflags="-s -w" -o /service ./cmd/service

FROM gcr.io/distroless/static-debian13:nonroot
COPY --from=build /service /service
ENTRYPOINT ["/service"]
```

The first stage has the compiler. The second one has your program and nearly nothing else: no shell, no package manager, a user without rights.

`CGO_ENABLED=0` matters. With a C compiler on the machine, the package `net` uses the C library for looking up names, and the binary needs that library when it starts. Here is the example program of this lesson, built both ways (`ldd` lists the libraries that a program loads):

```console
$ CGO_ENABLED=1 go build -o service ./examples/a05... && ldd service
	linux-vdso.so.1
	libc.so.6 => /usr/lib/x86_64-linux-gnu/libc.so.6
	/lib64/ld-linux-x86-64.so.2
$ CGO_ENABLED=0 go build -o service ./examples/a05... && ldd service
	not a dynamic executable
```

The first one doesn't start in an empty image, and the error message is a misleading "no such file or directory". The static one has 12.1 MB, and 8.2 MB with `-ldflags="-s -w"`, which leaves out the symbol table and the debugger data. Stack traces of a panic still have names and line numbers.

| Base image | What's in it |
|---|---|
| `scratch` | nothing. HTTPS calls fail without certificates, and `time.LoadLocation` without time zones |
| [distroless `static`](https://github.com/GoogleContainerTools/distroless) | certificates, time zones, `/tmp`, users; about 2 MB |
| `alpine` | a small Linux with a shell and a package manager |

Three more details:

- Write `ENTRYPOINT` with brackets. Without them a shell starts your program, and it may never see the SIGTERM. In distroless there is no shell at all.
- Since Go 1.25 the runtime respects the CPU limit of the container. The memory limit it doesn't know: set `GOMEMLIMIT` a little below it ([Scheduler and garbage collector](01_scheduler_and_garbage_collector.md)).
- `go version -m service` shows the modules inside a binary, and the commit it was built from. [`govulncheck`](https://go.dev/doc/tutorial/govulncheck) uses such lists to find known holes.

## 9. gRPC in ten minutes

Between your own services you'll often meet **gRPC** instead of JSON over HTTP. You describe the interface in a file, and a tool generates the code for client and server, in Go, Python, Rust and others. (Shown only: `protoc`, the tool that generates the code, and the gRPC packages aren't part of this course.)

```proto
syntax = "proto3";

service Orders {
  rpc Get(GetOrderRequest) returns (Order);
  rpc Watch(WatchRequest) returns (stream Order);
}

message Order {
  int64 id = 1;
  string item = 2;
}
```

The generated Go code gives the server an interface to implement, and the client a normal method:

```go sketch
func (s *server) Get(ctx context.Context, req *pb.GetOrderRequest) (*pb.Order, error)

order, err := client.Get(ctx, &pb.GetOrderRequest{Id: 7}) // the deadline of ctx travels along
```

The numbers behind the fields are the core of the format, **Protocol Buffers**. They stand in the message instead of names. A few lines of standard library can write our `Order`:

```go
b := binary.AppendUvarint(nil, tag(1, 0)) // kind 0: a number
b = binary.AppendUvarint(b, id)
b = binary.AppendUvarint(b, tag(2, 2)) // kind 2: a length, then the bytes
b = binary.AppendUvarint(b, uint64(len(item)))
return append(b, item...)
```

```text
protobuf: 08 96 01 12 03 74 65 61 (8 bytes)
JSON:     {"id":150,"item":"tea"} (23 bytes)
```

**What just happened:** `08` says "field 1, a number", `96 01` is 150 in seven-bit pieces. `12` says "field 2, bytes", `03` is the length, and the rest is `tea`. Without the `.proto` file you can't tell what field 2 means. An old program skips fields it doesn't know, so you may add fields. But **never give an old number a new meaning**.

| | JSON over HTTP | gRPC |
|---|---|---|
| contract | documentation, maybe OpenAPI | the `.proto` file, checked by the compiler |
| try it out | `curl`, any browser | needs a tool such as `grpcurl` |
| streams | server-sent events, WebSockets | four kinds of methods, streaming in both directions |
| deadlines | build it yourself | part of the protocol |
| good for | public interfaces | many calls between your own services |

The networking track [compares both](../../02-core-cs/03-networking/07_apis_rest_grpc_graphql_websockets.md). Start with JSON, and change when you have many services or need streams.

## From Python and Rust

| Task | Python | Rust | Go |
|---|---|---|---|
| settings | `os.environ`, `pydantic-settings` | `std::env::var`, `figment` | `os.Getenv` and a small function |
| data for all log lines of a request | `contextvars`, `structlog` | a span of `tracing` | `context` and a `slog.Handler` |
| metrics | `prometheus_client` | `prometheus`, `metrics` | `client_golang`, `expvar` |
| look into a running process | `py-spy` from outside | `perf`, `tokio-console` | `net/http/pprof`, built in |
| retries | `tenacity` | `tower`, `backon` | 20 lines, or a package |
| who handles SIGTERM? | gunicorn or uvicorn | your code: `with_graceful_shutdown` in axum | your code: `signal.NotifyContext`, `Shutdown` |
| the image contains | a small Linux, the interpreter, packages | one binary (fully static with musl) | one binary (static with `CGO_ENABLED=0`) |
| gRPC | `grpcio` | `tonic` | `google.golang.org/grpc` |

**The shift from Python.** There is no gunicorn around your program that restarts workers and handles signals. One process uses all cores, and `main` is responsible for start and stop. In return you see the whole life of the service in one function of 30 lines.

**The shift from Rust.** The parts are the same, and most of them are in the standard library. What you lose is the check at compile time: nobody forces you to use `InfoContext`, to close a body or to share a counter safely. Tests with `-race` have to do that.

## Visualize it

A call has failed. Should you repeat it?

```mermaid
flowchart TD
    A["a call failed"] --> B{"is it safe<br/>to do it twice?"}
    B -- "no" --> X["report the error"]
    B -- "yes" --> C{"can the reason<br/>go away?"}
    C -- "no: 400, 401, 404" --> X
    C -- "yes: no answer, 429, 503" --> D{"attempts and<br/>time left?"}
    D -- "no" --> X
    D -- "yes" --> E["wait: Retry-After,<br/>or a random pause"]
    E --> F["try again"]
```

**Reading the diagram:** there are three ways to "report the error" and only one to "try again". The order matters too. The first question is about **your** request and has nothing to do with the error. In exercise 6 you build this diagram as a `RoundTripper`, so that no caller has to think about it.

## Common mistakes

- **Asking the database in the liveness check.** An outage of the database becomes a wave of restarts. → Liveness checks only the process itself.
- **`import _ "net/http/pprof"` and a public server on the default mux.** → Your own mux, and a second port for internal routes.
- **The real path, a user ID or an e-mail address as a metric label.** Each value is a new series. → `r.Pattern`, status, and other short lists.
- **`log.Info` where a context is at hand.** The request ID is missing. → `log.InfoContext(ctx, …)`.
- **Repeating every error at once, without a limit.** You help to keep the other side down. → Random, growing pauses, few attempts, one deadline for all.
- **Repeating a POST.** Two orders. → Only with an idempotency key.
- **`Shutdown` directly after SIGTERM.** Late requests hit a closed port. → First "not ready", then wait, then `Shutdown`.
- **`os.Exit` or `log.Fatal` deep in the code.** No `defer` runs and no request finishes. → Return errors up to `main`.
- **An image from `scratch` without certificates.** `x509: certificate signed by unknown authority` at the first HTTPS call. → distroless `static`, or copy the certificates.

## Interview corner

**Q1. What is the difference between liveness and readiness?**

<details><summary>Answer</summary>

Liveness asks whether the process works at all. If it doesn't, the platform restarts it. Readiness asks whether it should get requests now. If it shouldn't, the platform takes it out of the load balancing and leaves it running. A lost database connection or a cache that is still loading is a matter of readiness. A deadlock is a matter of liveness. If dependencies are part of the liveness check, an outage elsewhere restarts all your services.
</details>

**Q2. Describe a graceful shutdown behind a load balancer.**

<details><summary>Answer</summary>

On SIGTERM: report "not ready", and keep answering for a few seconds, because the load balancer learns about it with a delay. Then `Shutdown`: close the port, let running requests finish, with a limit. Then close database connections and send the last metrics and traces. All of it must fit into the time before the platform sends SIGKILL (30 seconds by default in Kubernetes).
</details>

**Q3. Why do retries need jitter?**

<details><summary>Answer</summary>

If a server fails, all its clients notice at about the same time. With fixed or purely exponential pauses they all come back at the same moments, and each wave can bring the server down again. A random pause between 0 and the growing limit spreads them out. Retries also need a small number of attempts and an overall deadline, and the operation has to be safe to repeat.
</details>

**Q4. Why `CGO_ENABLED=0` for container images?**

<details><summary>Answer</summary>

With cgo, packages such as `net` link against the C library, and the binary needs exactly that library at run time. In `scratch` or distroless `static` it's missing, and in `alpine` it's a different one (musl). Without cgo you get a static binary that runs in an empty image, and cross-compiling works without a C toolchain. The price: packages that wrap C code, such as `mattn/go-sqlite3`, don't work.
</details>

**Q5. When would you choose gRPC over JSON and HTTP?**

<details><summary>Answer</summary>

Between services that I control, when there are many calls, several languages, or streams. I get a contract that the compiler checks, generated clients, small messages, and deadlines that travel along. For public interfaces I stay with JSON. gRPC also needs a load balancer that understands HTTP/2: one connection carries many requests, so balancing by connection sends them all to one server.
</details>

## Exercises

Open `code/exercises/a05_services_in_production/exercises.go`. The tests are in the file next to it. They need no network, and pauses run on a fake clock.

### Exercise 1 — a secret from a variable or a file (easy)

Docker and Kubernetes can hand over secrets as files. Many images therefore accept both `API_KEY` and `API_KEY_FILE`. `ReadSecret(getenv, name)` does that. The error messages name the variable, but never the secret.

<details><summary>Solution</summary>

```go
func ReadSecret(getenv func(string) string, name string) (string, error) {
	value, path := getenv(name), getenv(name+"_FILE")
	switch {
	case value != "" && path != "":
		return "", fmt.Errorf("%s and %s_FILE are both set", name, name)
	case value != "":
		return value, nil
	case path == "":
		return "", fmt.Errorf("%s: missing", name)
	}
	data, err := os.ReadFile(path)
	if err != nil {
		return "", fmt.Errorf("%s_FILE: %w", name, err)
	}
	return strings.TrimRight(string(data), "\r\n"), nil
}
```
The line break at the end of the file is the classic problem: the key looks right in every editor, and the other side answers 401.
</details>

### Exercise 2 — plug the leaks (easy)

`Secret` has a `String` method and still shows its value in two places. Run the test, read which ones, and add the methods.

<details><summary>Solution</summary>

```go
// GoString is what %#v prints.
func (Secret) GoString() string { return hidden }

// MarshalText is what encoding/json and slog use.
func (Secret) MarshalText() ([]byte, error) { return []byte(hidden), nil }
```
`slog` has an interface of its own for this, `LogValuer`. It works for a value that you log directly, but not for a field deep inside a struct. `MarshalText` covers both. If you really need the value, you write `string(cfg.Key)`, and that's easy to find in a review.
</details>

### Exercise 3 — pass the ID on (medium)

`ForwardID(next)` wraps the transport of an HTTP client and adds the request ID of the context to every outgoing request. The [documentation of `RoundTripper`](https://pkg.go.dev/net/http#RoundTripper) forbids changing the caller's request.

<details><summary>Solution</summary>

```go
func ForwardID(next http.RoundTripper) http.RoundTripper {
	return RoundTripFunc(func(r *http.Request) (*http.Response, error) {
		if id := ID(r.Context()); id != "" && r.Header.Get("X-Request-ID") == "" {
			r = r.Clone(r.Context())
			r.Header.Set("X-Request-ID", id)
		}
		return next.RoundTrip(r)
	})
}
```
`Clone` also copies the headers. `r.WithContext` wouldn't be enough here: its copy shares the header map with the original. A `RoundTripper` is middleware for the client side.
</details>

### Exercise 4 — all checks at once (medium)

`CheckAll(ctx, limit, checks)` runs several health checks at the same time and returns the failed ones. A check that hangs must not hold up the answer, and no goroutine may stay behind for ever.

<details><summary>Solution</summary>

```go
	results := make(chan result, len(checks)) // room for all: nobody blocks after we have left
	for name, check := range checks {
		go func() { results <- result{name, check(ctx)} }()
	}

	failed := map[string]error{}
	for name := range checks {
		failed[name] = context.DeadlineExceeded // until we know better
	}
	for range checks {
		select {
		case r := <-results:
			delete(failed, r.name)
			if r.err != nil {
				failed[r.name] = r.err
			}
		case <-ctx.Done():
			return failed
		}
	}
	return failed
```
The buffer is the point. Without it, a check that answers too late would block at its send, because nobody receives any more. `wg.Wait()` would be the wrong tool: it waits for the check that hangs.
</details>

### Exercise 5 — a histogram (medium)

An average hides slow requests. A histogram counts how many values were **at most** 0.1, at most 0.5 and so on. Write `NewHistogram`, `Observe` and `Text`. The comment above `Text` shows the format.

<details><summary>Solution</summary>

```go
func (h *Histogram) Observe(v float64) {
	i, _ := slices.BinarySearch(h.bounds, v)
	h.mu.Lock()
	defer h.mu.Unlock()
	h.counts[i]++
	h.sum += v
}
```

```go
	total := 0
	for i, bound := range h.bounds {
		total += h.counts[i]
		fmt.Fprintf(&b, "%s_bucket{le=\"%v\"} %d\n", name, bound, total)
	}
	total += h.counts[len(h.bounds)]
	fmt.Fprintf(&b, "%s_bucket{le=\"+Inf\"} %d\n", name, total)
	fmt.Fprintf(&b, "%s_sum %v\n%s_count %d\n", name, h.sum, name, total)
```
`BinarySearch` returns the first bound that is not smaller than `v`, which is exactly "at most". `Observe` counts each value once, and `Text` adds them up. The complete code is in the solutions folder.
</details>

### Exercise 6 — a client that tries again (hard)

`Retry` is a `RoundTripper` that repeats failed requests. Its comment lists six rules, and the test checks each of them, including the moments at which the requests are sent.

<details><summary>Solution</summary>

```go
func (t *Retry) RoundTrip(r *http.Request) (*http.Response, error) {
	for n := 0; ; n++ {
		res, err := t.Next.RoundTrip(r)
		if n+1 >= t.Attempts || !repeatable(r, res, err) {
			return res, err
		}
		pause := t.Pause(n)
		if res != nil {
			if s, err := strconv.Atoi(res.Header.Get("Retry-After")); err == nil && s >= 0 {
				pause = time.Duration(s) * time.Second
			}
			res.Body.Close()
		}
		select {
		case <-time.After(pause):
		case <-r.Context().Done():
			return nil, r.Context().Err()
		}
	}
}
```

```go
func repeatable(r *http.Request, res *http.Response, err error) bool {
	if r.Method != http.MethodGet && r.Method != http.MethodHead {
		return false
	}
	if err != nil {
		return !errors.Is(err, context.Canceled)
	}
	return slices.Contains([]int{429, 502, 503, 504}, res.StatusCode)
}
```
The usual mistakes: forgetting to close the body of a thrown-away answer, `time.Sleep` instead of `select`, and repeating a POST. Note that `http.Client.Timeout` covers the whole `RoundTrip`, so here it limits all attempts together.
</details>

## Recap

- Read the configuration once at the start, report all problems together, and give secrets a type that hides them.
- Liveness restarts a process, readiness only takes it out of the traffic. Dependencies belong to readiness at most.
- A request ID in the context plus a `slog.Handler` marks every line, if you use the `…Context` methods.
- Metrics are counters, gauges and histograms with **few** label values. `r.Pattern` is a good label.
- Health, metrics and `pprof` live on an internal port with a mux of their own.
- Retry only what is safe and may recover: random growing pauses, few attempts, one deadline.
- Stop in this order: not ready, wait, `Shutdown`, end.
- `CGO_ENABLED=0` and distroless `static` give a small image without a shell.

## Go deeper

- [Kubernetes: Pod lifecycle](https://kubernetes.io/docs/concepts/workloads/pods/pod-lifecycle/) — probes and the end of a pod, from the source.
- [Prometheus: exposition formats](https://prometheus.io/docs/instrumenting/exposition_formats/) — the complete text format, including escaping.
- [Timeouts, retries, and backoff with jitter](https://aws.amazon.com/builders-library/timeouts-retries-and-backoff-with-jitter/) — how Amazon chooses the numbers.
- [Package net/http/pprof](https://pkg.go.dev/net/http/pprof) — all endpoints and the commands for them.
- [Container-aware GOMAXPROCS](https://go.dev/blog/container-aware-gomaxprocs) — what changed in Go 1.25, and why it mattered.
- [Core concepts of gRPC](https://grpc.io/docs/what-is-grpc/core-concepts/) and [Protocol Buffers: encoding](https://protobuf.dev/programming-guides/encoding/) — the four kinds of methods, and every byte explained.
- [The Twelve-Factor App: Config](https://12factor.net/config) — where the habit of environment variables comes from.

**Next:** [lesson 06 — Reflection, code generation and cgo](06_reflection_code_generation_and_cgo.md).
