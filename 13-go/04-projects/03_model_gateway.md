# Model gateway — one door in front of an expensive service

**13 · Go › Projects · Lesson 03** · ~150 min · Level: Stretch · Prerequisites: [Select, context and concurrency patterns](../02-intermediate/04_select_context_and_concurrency_patterns.md), [Testing, benchmarks and fuzzing](../02-intermediate/06_testing_benchmarks_and_fuzzing.md), [HTTP services](../02-intermediate/08_http_services.md), [resilience patterns](../../10-system-design/01-fundamentals/12_resilience_patterns.md) · updated: 2026-12-31

> **This is a project.** Build it yourself, one milestone per evening. The finished version is in [`code/projects/p03_model_gateway`](../code/projects/p03_model_gateway/): one package, five files, about 600 lines.
> **Everything stays on your computer.** The "model" is a fake that runs in the same program. No real service is called, and the keys are placeholders.
> **Its tests** (from `13-go/code`): `go test -race ./projects/p03...` · **Go version used for all output:** go1.27.5, December 2026. Two packages come from the Go team but not from the standard library: `golang.org/x/time/rate` and `golang.org/x/sync/singleflight`.

## What you'll learn

- Let in only known clients, and refuse to start if nobody has configured the keys.
- Limit each client, and tell it when to come back.
- Retry with random pauses and a budget, so that retries don't make an overload worse.
- Answer the same question once, even if it arrives ten times at the same moment.
- Pass a stream on word by word, and stop the model when the client leaves.
- Test timeouts, limits and streams with a clock that jumps.

## Big picture

A company has ten programs that call a language model. Each has a copy of the secret key, each retries in its own way, and at the end of the month nobody knows who caused the bill. A **gateway** puts one door in front of the model. The case study [LLM application platform](../../10-system-design/02-case-studies/14_llm_application_platform.md) explains the idea in section 6.3. Here you build a small one.

Think of the reception of a doctor's practice. It checks who you are and doesn't let one patient take all appointments. It answers the common questions itself, and calls again if the doctor's line is busy.

```mermaid
flowchart LR
    C["client"] --> K{"key known?"}
    K -- "no" --> E1["401"]
    K -- "yes" --> L{"within the limit?"}
    L -- "no" --> E2["429"]
    L -- "yes" --> H{"in the cache?"}
    H -- "yes" --> A["answer"]
    H -- "no" --> R["call the model,<br/>retry if it's busy"]
    R --> A
```

The order matters: the cheap checks come first, and the call that costs money comes last.

## 1. Try the finished version

```console
$ go run ./projects/p03_model_gateway
error: GATEWAY_KEYS: is empty, want name:key,name:key
exit status 1
$ export GATEWAY_KEYS="demo:YOUR_GATEWAY_KEY" MODEL_API_KEY="YOUR_MODEL_KEY"
$ go run ./projects/p03_model_gateway -fail 3
```

`-fail 3` lets every third call to the model fail. In a second window:

```console
$ U=http://127.0.0.1:8080/generate; K="Authorization: Bearer YOUR_GATEWAY_KEY"
$ curl $U -d '{"prompt": "Why is Go popular?"}'
unknown key
$ curl -i -H "$K" $U -d '{"prompt": "Why is Go popular?"}'
HTTP/1.1 200 OK
Content-Type: application/json
X-Cache: miss
Date: Thu, 31 Dec 2026 14:13:59 GMT
Content-Length: 40

{"text":"You asked: Why is Go popular?"}
$ curl -N -H "$K" $U -d '{"prompt": "Tell me more", "stream": true}'
data: {"text":"You"}

data: {"text":"asked:"}
```

The second call takes 1.2 seconds, because the fake needs 0.2 seconds per word. Ask again, and the answer comes at once with `X-Cache: hit`. The stream prints one word after the other and ends with `data: [DONE]`. (Real keys come from a secret store. What you type into a shell stays in its history.)

## 2. Milestone 1: known clients only

Start with the fake model (`model.go`, 70 lines) and a gateway that only passes requests on. Then add the door:

```go
func (g *Gateway) only(f func(http.ResponseWriter, *http.Request, *client)) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		start := time.Now()
		rec := &recorder{ResponseWriter: w, status: http.StatusOK}
		key, _ := strings.CutPrefix(r.Header.Get("Authorization"), "Bearer ")
		c, ok := g.clients[sha256.Sum256([]byte(key))]
		if ok {
			f(rec, r, c)
		} else {
			c = &client{name: "unknown"}
			rec.Header().Set("WWW-Authenticate", "Bearer")
			http.Error(rec, "unknown key", http.StatusUnauthorized)
		}
		// ...
	}
}
```

**What just happened:** four decisions are in these lines.

- **Fail closed.** `New` returns an error if there are no clients or no key for the model. The typical mistake is a check like `if key != "" && …`, which lets everybody in when the setting is missing.
- **The compiler helps.** Every handler needs a `*client`, and `only` is the function that supplies it. A new route without the check doesn't compile.
- **The map holds hashes.** Comparing keys byte by byte can reveal through its timing how many characters were right. With SHA-256, an attacker doesn't control what is compared.
- **Two different keys.** The client's key ends here. The gateway calls the model with its own key, which no client ever sees.

The log gets the name of the client, the route, the status and the time. It never gets keys or prompts, because prompts contain what people wouldn't tell their colleagues:

```console
level=INFO msg=request client=unknown route="POST /generate" status=401 took=10.476µs
level=INFO msg=request client=demo route="POST /generate" status=200 took=1.202796226s
```

**Acceptance tests:** no key, a wrong key and the key of the model all give 401, and the model isn't called. `TestTheLogKeepsSecrets` searches the whole log for keys and prompts.

## 3. Milestone 2: a limit for each client

`rate.Limiter` is a token bucket: it holds up to `Burst` tokens, gets `Rate` new ones per second, and each request takes one. The [rate limiter case](../../10-system-design/02-case-studies/02_rate_limiter_service.md) covers the theory.

```go
turn := c.limit.Reserve()
if wait := turn.Delay(); wait > 0 {
	turn.Cancel() // we don't wait, so give the turn back
	w.Header().Set("Retry-After", strconv.Itoa(int(math.Ceil(wait.Seconds()))))
	http.Error(w, "too many requests", http.StatusTooManyRequests)
	return
}
```

**What just happened:** `Allow()` would only say yes or no. `Reserve` also says how long the client has to wait, and that goes into the header `Retry-After`. Without `Cancel`, every refused request would still use up a token, and the waiting time would grow with each attempt.

All limiters are created at the start, one per configured client. So the map never changes while requests are running, and it needs no lock.

**Acceptance tests:** with a burst of 2, the third request gets 429, and another client isn't affected. After the promised time, the next request works.

## 4. Milestone 3: retries with a budget

```go
for attempt := 1; ; attempt++ {
	res, err := g.post(ctx, req)
	if err == nil {
		return res, nil
	}
	if attempt == g.cfg.Attempts || ctx.Err() != nil || !worthRetrying(err) || !g.budget.spend() {
		return nil, err
	}
	g.metrics.add("gateway_retries_total")
	longest := g.cfg.Backoff << (attempt - 1) // 1, 2, 4, … times the first pause
	select {
	case <-time.After(rand.N(longest)): // a random part of it ("full jitter")
	case <-ctx.Done():
		return nil, context.Cause(ctx)
	}
}
```

**What just happened:** the loop has four reasons to give up. The attempts are used up, the time is over, the error won't go away (a wrong key stays wrong), or the **budget** is empty.

The budget is the part that most programs lack. If the model is overloaded and every request is tried three times, the model gets three times the load at the worst moment. The budget is a counter: each request adds 0.1, each retry costs 1, and at most 10 can be saved up. In a real outage, retries add only about 10 % to the load.

`send` returns as soon as the status 200 is there. That's why the same function serves streams: until then the client has received nothing, and another attempt is invisible.

**Acceptance tests:** two failures and then success give 200 after 3 calls. A 401 from the model is never repeated. With a model that always fails, 200 requests cause about 230 calls and not 600.

## 5. Milestone 4: the same question once

A cache is a map with a time limit and a maximum size. Two details deserve attention.

**The key contains the client's name.** Otherwise a client could get an answer that was made for somebody else, or learn from the speed of an answer that another client had asked the same thing.

**Ten equal questions at the same moment** all miss the cache, because the first answer isn't ready yet. [`singleflight`](../03-advanced/03_advanced_concurrency.md) lets one of them work while the others wait:

```go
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
	// ...
case <-ctx.Done(): // this caller has left
	return Answer{}, false, ctx.Err()
}
```

```mermaid
sequenceDiagram
    participant A as caller 1
    participant B as caller 2
    participant F as singleflight
    participant M as model
    A->>F: tea?
    F->>M: one call
    B->>F: tea?
    Note over F: same key, so caller 2 waits too
    A--xF: closes the connection
    Note over F: the work goes on
    M->>F: answer
    F->>B: answer
```

**What just happened:** the trap is the context. With the context of the first caller, everybody would get an error when that one person closes the window. `context.WithoutCancel` (since Go 1.21) cuts this connection, and the new timeout makes sure that the work ends some day. Each caller waits with its **own** context.

Only complete answers go through the cache, streams don't. And ask yourself whether you want a cache at all: a real model answers the same question differently each time, and some products need that.

**Acceptance tests:** ten equal questions cause one call. `TestFirstCallerLeaves` plays the diagram. An answer that is too old is asked for again.

## 6. Milestone 5: streaming

An answer that takes ten seconds feels faster if the words appear one by one. The usual format is **server-sent events**, for example [with Claude](https://platform.claude.com/docs/en/build-with-claude/streaming): an HTTP answer that stays open, with lines like `data: …` and an empty line after each event. The gateway doesn't need to understand them. It passes on what arrives:

```go
for {
	n, err := res.Body.Read(buf)
	silence.Reset(g.cfg.Timeout)
	rc.SetWriteDeadline(time.Now().Add(g.cfg.Timeout)) // a new limit for every part
	w.Write(buf[:n])                                   // Flush reports an error
	if err == io.EOF {
		return
	}
	if err != nil {
		g.log.Warn("stream ended early", "err", err)
		fmt.Fprint(w, "event: error\ndata: the answer is incomplete\n\n")
		return
	}
	if err := rc.Flush(); err != nil {
		return
	}
}
```

| Problem | Solution in the code |
|---|---|
| The server collects small writes, and the client sees nothing for seconds | `Flush` after each part |
| `Flush` fails, because our middleware has wrapped the writer | `recorder` has a method `Unwrap`, and `http.ResponseController` (Go 1.20) finds the real writer |
| The server's `WriteTimeout` cuts off long answers | `SetWriteDeadline` moves the limit with every part |
| The model stops in the middle | the timer `silence` cancels after 10 seconds without news |
| The status 200 is sent already, so a later error can't change it | an event of the type `error` |
| The client closes the window | the call to the model uses the context of the request, so the model stops too |

The last line saves money. In an experiment without it, the model wrote one more word, and only then did `Flush` fail. A model that thinks for a minute before its next word would do so for nobody.

**Acceptance tests:** each word arrives in the second in which the model writes it. If the client leaves after 6.5 seconds, the model has written 6 of 1,002 words.

## 7. Milestone 6: numbers

`GET /metrics` prints counters in the text format of Prometheus, as in [Services in production](../03-advanced/05_services_in_production.md). After some more requests:

```console
$ curl -H "$K" http://127.0.0.1:8080/metrics
gateway_cache_hits_total 4
gateway_requests_total{client="demo",status="200"} 7
gateway_requests_total{client="demo",status="429"} 1
gateway_requests_total{client="unknown",status="401"} 1
gateway_retries_total 1
```

These few lines answer the questions from the beginning: who uses the model, how often is it busy, is the cache worth it? This route needs a key too, because the names of your clients are nobody's business.

## 8. Tests without waiting

Retries, limits and timeouts are all about time. With a real clock, the cache test alone would take an hour. All tests that send requests run in a `synctest` bubble, with `httptest.NewTestServer` (Go 1.27) as a network in memory:

```go
buf := make([]byte, 1000)
for i, want := range []string{`data: {"text":"You"}`, `data: {"text":"asked:"}`, `data: {"text":"tea?"}`} {
	n, err := res.Body.Read(buf)
	// ...
	if took, want := time.Since(begin), time.Duration(i+1)*time.Second; took != want {
		t.Errorf("part %d came after %v, want %v", i+1, took, want)
	}
}
```

**What just happened:** the test demands **exactly** one, two and three seconds, and it takes some milliseconds. Remove `Flush` or `Unwrap`, and it fails, because then all words arrive together. A test that only compares the final text would pass and hide the bug.

## Acceptance checklist

| Test | Milestone |
|---|---|
| `TestAnswer`, `TestNoKeysNoGateway`, `TestParseClients`, `TestTheLogKeepsSecrets` | 1: keys |
| `TestLimit` | 2: limit |
| `TestRetry`, `TestNoRetryForOurMistake`, `TestRetryBudget`, `TestTimeout` | 3: retries |
| `TestCache`, `TestCacheSize`, `TestSameQuestionAtTheSameTime`, `TestFirstCallerLeaves` | 4: cache |
| `TestStream`, `TestStreamStopsWithTheClient`, `TestBrokenStream` | 5: streaming |
| `TestMetrics` | 6: numbers |

## From Python and Rust

| | Python | Rust | Go |
|---|---|---|---|
| server and client | FastAPI, `httpx` | axum, `reqwest` | `net/http` for both |
| pass a stream on | `StreamingResponse` with an async generator | a `Stream` as body | a loop with `Read`, `Write`, `Flush` |
| the client has left | the generator is cancelled | the future is dropped | the context of the request is cancelled |
| rate limit | a package, or Redis | `governor`, `tower` | `x/time/rate` |
| one call for many | a dict of futures | a map of shared futures | `singleflight` |
| time in tests | patch the clock | `tokio::time::pause` | `synctest` |

**The shift from Python.** One Go process uses all cores, so limits and cache can live in memory. A Python service usually runs as several processes, and each would have its own limit. As soon as you start a second gateway, Go has the same problem, and you need a shared store such as Redis.

**The shift from Rust.** In Rust, a dropped future stops its work without further code. In Go, somebody has to pass the context on at every step. Forget it once, and the model works for nobody. The compiler doesn't notice, so there's a test for it.

## Visualize it

What a client sees when something goes wrong:

```mermaid
flowchart TD
    E["the call to the model failed"] --> T{"why?"}
    T -- "no answer in time" --> A["504"]
    T -- "429, 502, 503, 504<br/>or no connection" --> B{"attempts and<br/>budget left?"}
    B -- "yes" --> C["random pause,<br/>try again"]
    B -- "no" --> D["503 with Retry-After"]
    T -- "400, 401, …" --> F["502, details in our log"]
```

**Reading the diagram:** a 401 from the model doesn't become a 401 for the client. It would look for the mistake in its own key, but it's **our** key that has expired. 502 says that the problem lies behind the gateway. The exact reason is in the log, where our own people can find it.

## Common mistakes

- **Starting without keys "for testing".** The setting is forgotten, and the door stays open. → No keys, no start.
- **Prompts or headers in the log.** → Log names, status and duration, and test it.
- **Retrying every error, at once, in every layer.** Three layers with three attempts each make 27 calls. → Retry in one place, with jitter and a budget.
- **A cache key without the client.** → Everything that may change the answer, or who may see it, belongs in the key.
- **The context of the first caller inside `singleflight`.** → `WithoutCancel` plus a timeout.
- **A wrapper around `ResponseWriter` without `Unwrap`.** Streaming stops working without an error message. → `Unwrap`, and a test with times.
- **`http.Client{Timeout: …}` for streams.** It limits the whole answer, also a healthy one. → A timer that starts anew with each part.

## Interview corner

**Q1. What does "fail closed" mean, and where do you use it?**

<details><summary>Answer</summary>

If a check can't be made, the answer is no. For access control this is the rule: a missing key, an empty list or an unreachable login service must not let anybody in. For a rate limiter you may decide the other way (fail open), because a short time without limits can be better than a complete outage. It's a decision per check, and it should be written down and tested.
</details>

**Q2. Why isn't exponential backoff enough?**

<details><summary>Answer</summary>

All clients that failed at the same moment come back at the same moment, so the pauses need a random part (jitter). And backoff only moves the extra load, it doesn't reduce it: with three attempts per request, a complete outage still means three times the calls. A retry budget limits retries to a share of the normal traffic, for example 10 %. A circuit breaker goes further and stops the calls for a while.
</details>

**Q3. What is the danger of `singleflight`?**

<details><summary>Answer</summary>

All callers share one fate. If the one call hangs or fails, all of them get the error. If it uses the first caller's context, that caller can cancel it for everybody. So give the shared work its own time limit, let each caller wait with its own context, and never share results between people with different permissions. It also works only inside one process.
</details>

**Q4. The gateway should run on three machines. What breaks?**

<details><summary>Answer</summary>

Each machine has its own limiter, so a client gets up to three times its limit. The cache has fewer hits, and up to three equal questions can reach the model at once. The metrics have to be added up, which Prometheus does. For the limit, use a shared counter in Redis or give each machine a third. The cache can stay local or move to Redis. The keys belong in a secret store and not in three copies of a file.
</details>

## Exercises

### Exercise 1 — two models (easy)

Requests get a field `model` with values like `small` and `large`. The field is quickly added. Which second place must change, and which test shows it?

<details><summary>Solution</summary>

The key of the cache. Otherwise the client asks the large model and gets the answer of the small one:

```go sketch
sum := sha256.Sum256([]byte(client + "\x00" + req.Model + "\x00" + req.Prompt))
```

The test asks the same question to both models and wants `X-Cache: miss` twice and 2 calls. The same is true for every later field that changes the answer, such as a temperature or a system prompt.
</details>

### Exercise 2 — limit by size (medium)

One prompt with 60 KB costs much more than one with 60 bytes, but both count as one request. Charge about one token per four characters. What happens to a prompt that is larger than the burst?

<details><summary>Solution</summary>

The check moves behind the reading of the body, and `ReserveN` takes several tokens at once:

```go sketch
turn := c.limit.ReserveN(time.Now(), 1+len(req.Prompt)/4)
if !turn.OK() { // more than the burst: waiting would never help
	http.Error(w, "the prompt is too long", http.StatusRequestEntityTooLarge)
	return
}
```

The rest stays the same. `rate.Limiter` never gives out more than `Burst` tokens at once, so `OK` is false for a larger prompt, and 429 would send the client into an endless loop. `Rate` and `Burst` now count tokens and need larger values. A real gateway also charges for the answer, whose length it knows only at the end.
</details>

### Exercise 3 — a circuit breaker (hard)

After five failures in a row, stop calling the model for ten seconds and answer 503 at once. With a model that always fails, 100 requests should cause 5 calls.

<details><summary>Solution</summary>

```go sketch
type breaker struct {
	mu       sync.Mutex
	failures int
	until    time.Time // no calls before this moment
}

func (b *breaker) allow() bool {
	b.mu.Lock()
	defer b.mu.Unlock()
	return !time.Now().Before(b.until)
}

func (b *breaker) report(ok bool) {
	b.mu.Lock()
	defer b.mu.Unlock()
	if ok {
		b.failures = 0
		return
	}
	b.failures++
	if b.failures >= 5 {
		b.until = time.Now().Add(10 * time.Second)
	}
}
```

In `send`, around the call:

```go sketch
if !g.breaker.allow() {
	return nil, errOpen
}
res, err := g.post(ctx, req)
g.breaker.report(err == nil || !worthRetrying(err))
```

A 400 counts as a success, because the model is alive. After ten seconds the calls are allowed again. The counter still stands at five, so a single failure closes the door for another ten seconds. `TestRetryBudget` now sees only 5 calls, so give it a gateway without the breaker or change what it expects.
</details>

**More ideas:** a second model as fallback · a monthly budget per client · time to the first word as a metric.

## Recap

- Cheap checks first: key, limit, cache, and only then the expensive call.
- No keys, no access. Neither keys nor prompts belong in the log.
- 429 comes with `Retry-After`. Retries come with jitter, a limit and a budget.
- `singleflight` needs its own context, and the cache key needs the name of the client.
- Streams need `Flush`, `Unwrap`, limits per part, and a context that reaches the model.
- With `synctest`, a test can demand exact times without waiting for them.

## Go deeper

- [Timeouts, retries, and backoff with jitter](https://aws.amazon.com/builders-library/timeouts-retries-and-backoff-with-jitter/) — how Amazon retries, and why it limits retries with a token bucket.
- [Handling Overload](https://sre.google/sre-book/handling-overload/) — a chapter of Google's SRE book, with retry budgets per request and per client.
- [Package singleflight](https://pkg.go.dev/golang.org/x/sync/singleflight) — the documentation fits on one page.
- [Server-sent events](https://html.spec.whatwg.org/multipage/server-sent-events.html) — the specification of the format, with event types and reconnecting.
- [httputil.ReverseProxy](https://pkg.go.dev/net/http/httputil#ReverseProxy) — the ready-made proxy of the standard library. Compare how it treats streams.

**Next:** [05-data-structures · lesson 01 — Complexity and DSA in Go](../05-data-structures/01_complexity_and_dsa_in_go.md).
