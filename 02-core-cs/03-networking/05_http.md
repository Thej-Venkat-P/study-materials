# HTTP — requests, responses, caching and three generations of the protocol

**02 · Core CS › Networking · Lesson 05** · ~100 min · Level: Core · Prerequisites: [lesson 03 — TCP and UDP](03_tcp_and_udp.md), [lesson 04 — DNS](04_dns.md) · updated: 2026-11-20

## What you'll learn

- Read and write an **HTTP request and response**: start line, headers, body.
- Choose the right **method** and explain **safe** and **idempotent** methods, and why retries depend on them.
- Use **status codes** by class (2xx, 3xx, 4xx, 5xx) and know the dozen that matter.
- Explain **headers** for content, caching, authentication and redirects, and how **cookies** and **sessions** add state to a stateless protocol.
- Explain **HTTP caching**: `Cache-Control`, validation with `ETag`, and `304 Not Modified`.
- Compare **HTTP/1.1, HTTP/2 and HTTP/3 (QUIC)**, and explain **CORS** and the same-origin policy.

## Big picture

**HTTP** (HyperText Transfer Protocol) is the application-layer protocol of the web, and, increasingly, of almost every API. A **client** sends a **request**; a **server** sends back a **response**. That is the whole model. Everything else in this lesson (methods, headers, cookies, caching, new versions) is a refinement of that one exchange.

An analogy: ordering at a counter by written note. You hand over a slip saying *what you want* (the method and path), *who you are and what you can accept* (headers), and sometimes *an item to deliver* (the body). The clerk returns a slip saying *how it went* (status code), *details* (headers) and *the goods* (the body). The clerk does not remember you between visits; if you want to be recognised you have to show a token each time (a cookie). That forgetfulness is called being **stateless**, and it is what lets HTTP scale: any of a hundred identical servers can answer any request.

| Question | Answered by | Section |
|---|---|---|
| What do you want to do? | method (`GET`, `POST`, ...) and path | 2 |
| Did it work? | status code | 3 |
| What format, language, size? | headers | 4 |
| Who are you? | cookies, `Authorization` header | 5 |
| Do I have to fetch it again? | caching headers | 6 |
| How is it sent on the wire? | HTTP/1.1, HTTP/2, HTTP/3 | 7 |
| May this web page call that server? | CORS | 8 |

The specifications: **RFC 9110** (HTTP semantics, shared by all versions), **RFC 9111** (caching), **RFC 9112** (HTTP/1.1 syntax), **RFC 9113** (HTTP/2), **RFC 9114** (HTTP/3), built on **RFC 9000** (QUIC); cookies are **RFC 6265**. The MDN HTTP documentation is the friendliest reference. HTTPS, HTTP carried inside TLS, is the subject of [lesson 06](06_tls_and_https.md); in this lesson every example works the same with or without it.

## 1. Anatomy of a request and response

The HTTP/1.1 form is plain text, which makes it a good way to learn. Below is an **example exchange** with `example.com` as it would look on the wire (a hand-written illustration of the format, not a captured response; real servers add more headers).

Request:

```
GET /index.html HTTP/1.1
Host: example.com
User-Agent: curl/8.0
Accept: text/html
```

Response:

```
HTTP/1.1 200 OK
Content-Type: text/html; charset=UTF-8
Content-Length: 1256
Cache-Control: max-age=3600

<!doctype html>
<html>...1256 bytes of HTML...</html>
```

The pieces:

- **Start line.** In a request: `METHOD target VERSION`. In a response: `VERSION status-code reason-phrase`. (HTTP/2 and HTTP/3 drop the version and reason phrase from the wire format but keep the same ideas.)
- **Headers:** one `Name: value` per line, names case-insensitive. `Host` is mandatory in HTTP/1.1: one IP address can serve many sites, and `Host` says which one is wanted.
- **A blank line** ends the headers.
- **Body** (optional): the payload. Its length is given by `Content-Length`, or the body is sent in pieces with `Transfer-Encoding: chunked` (HTTP/1.1). A `GET` normally has no body; a response to `HEAD` never has one.

Where does the request go? The browser takes the URL `https://example.com/index.html`, resolves the host with DNS ([lesson 04](04_dns.md)), opens a TCP connection to port 443 (80 for plain HTTP; [lesson 03](03_tcp_and_udp.md)) and, for HTTPS, performs the TLS handshake; then it sends the request over it.

```mermaid
sequenceDiagram
    participant B as Browser
    participant S as example.com server
    B->>B: resolve example.com through DNS
    B->>S: TCP handshake, one round trip
    B->>S: TLS handshake for https
    B->>S: GET /index.html
    S->>B: 200 OK with headers and HTML
    B->>S: GET /style.css, reusing the connection
    S->>B: 200 OK with CSS
```

*Reading the diagram:* before the first request byte, a new HTTPS connection already costs a DNS lookup, a TCP round trip and the TLS handshake. Later requests reuse the connection and skip all that, which is why **persistent connections** (keep-alive, the default in HTTP/1.1) matter.

A **URL** has parts too: `https://user@example.com:8443/path/to/page?x=1&y=2#section`: scheme (`https`), authority (host and optional port), path, **query string** (`?x=1&y=2`, parameters for the server) and **fragment** (`#section`, used only by the browser, never sent to the server).

**What just happened:** you now know how to read any HTTP/1.1 trace: first line says what and where (or how it went), header lines describe the message, and the blank line separates them from the body. The same logical content appears in HTTP/2 and HTTP/3 in a binary encoding.

## 2. Methods, safety and idempotency

The **method** says what the client wants done with the resource named by the path.

| Method | Typical meaning | Has a request body | Safe | Idempotent |
|---|---|---|---|---|
| `GET` | read a resource | no | yes | yes |
| `HEAD` | like GET, but only the headers | no | yes | yes |
| `OPTIONS` | ask what is allowed (and the CORS preflight, section 8) | no | yes | yes |
| `POST` | submit data, create a subordinate resource, trigger a process | yes | no | **no** |
| `PUT` | replace the resource at this path with the body | yes | no | yes |
| `PATCH` | partially modify (RFC 5789) | yes | no | **no** (not guaranteed) |
| `DELETE` | remove the resource | usually no | no | yes |

Two key properties (RFC 9110):

- **Safe**: the request is not meant to change anything on the server. Browsers, crawlers and prefetchers may send safe requests freely, so a `GET` must never delete or charge anything.
- **Idempotent**: sending the same request **N times has the same effect on the server as sending it once**. `PUT /users/7` with the same body twice leaves the same state; `DELETE /users/7` twice leaves the user deleted (the second may answer 404, but the state is the same). `POST /orders` twice may create two orders.

Why it matters: networks fail in the middle of an exchange. If a response is lost, the client cannot know whether the server acted. **Idempotent** requests can be **retried automatically** and safely; non-idempotent ones cannot (unless protected by an **idempotency key**, a unique token the client sends so that the server recognises a repeat and returns the first result: a common feature of payment APIs).

A **query string** versus a **body**: use the query for filters and addressing on `GET` (it is visible in logs and the browser history, so never put secrets in it) and a body for data you submit. Common body formats are `application/json`, `application/x-www-form-urlencoded` and `multipart/form-data` (file uploads), announced by the `Content-Type` header.

**What just happened:** the method is a contract about side effects. If you design an API, pick methods that tell the truth about safety and idempotency, because proxies, caches, browsers and retry libraries all rely on it.

## 3. Status codes

The three-digit **status code** says how the request went. The first digit gives the class:

| Class | Meaning | Examples |
|---|---|---|
| **1xx** informational | the request is being processed | `100 Continue`, `101 Switching Protocols` (WebSocket upgrade) |
| **2xx** success | it worked | `200 OK`, `201 Created` (with a `Location` header), `202 Accepted` (queued), `204 No Content` |
| **3xx** redirection | look somewhere else | `301 Moved Permanently`, `302 Found`, `303 See Other`, `304 Not Modified`, `307 Temporary Redirect`, `308 Permanent Redirect` |
| **4xx** client error | the request is wrong | `400 Bad Request`, `401 Unauthorized`, `403 Forbidden`, `404 Not Found`, `405 Method Not Allowed`, `409 Conflict`, `410 Gone`, `415 Unsupported Media Type`, `422 Unprocessable Content`, `429 Too Many Requests` |
| **5xx** server error | the server failed | `500 Internal Server Error`, `502 Bad Gateway`, `503 Service Unavailable`, `504 Gateway Timeout` |

Distinctions that interviewers like:

- **401 vs 403.** `401` means "you are not authenticated" (despite the name): no or bad credentials; the response carries a `WWW-Authenticate` header. `403` means "I know who you are, and you are not allowed".
- **301/308 vs 302/307.** Permanent versus temporary. `301` and `302` allow clients to change a `POST` into a `GET` on the redirect (for historical reasons); `307` and `308` **keep the method** and body.
- **502 vs 503 vs 504.** `502`: a proxy or gateway got an invalid answer from the server behind it; `503`: the server is temporarily unable (overloaded, in maintenance), often with `Retry-After`; `504`: the gateway timed out waiting for the server behind it.
- **400 vs 422.** `400` for syntactically broken requests; `422` for well-formed requests that fail validation (APIs use it, but conventions vary).
- **429** with a `Retry-After` header is the standard answer to rate limiting.
- **204** (success, nothing to return) is typical for a successful `DELETE` or `PUT`.

Rule of thumb for clients: **4xx** means "do not retry unchanged" (it is your fault, except `429` and sometimes `408`); **5xx** means "may retry later", with back-off, and only if the request is idempotent.

**What just happened:** you can decide a retry policy from the status alone. 5xx plus idempotent method plus exponential back-off is the standard recipe; 4xx means fix the request.

## 4. Headers you will see everywhere

Headers carry metadata. Grouped by job:

| Group | Headers | What they do |
|---|---|---|
| Content | `Content-Type`, `Content-Length`, `Content-Encoding` (`gzip`, `br`), `Content-Language` | describe the body: format, size, compression |
| Negotiation | `Accept`, `Accept-Language`, `Accept-Encoding` | the client says what it can handle; the server chooses |
| Identification | `Host`, `User-Agent`, `Referer` (sic, the historical misspelling), `Origin` | who is asking, from where |
| Auth | `Authorization` (`Basic ...`, `Bearer <token>`), `WWW-Authenticate` | credentials and the challenge for them |
| State | `Cookie`, `Set-Cookie` | section 5 |
| Caching | `Cache-Control`, `ETag`, `Last-Modified`, `If-None-Match`, `If-Modified-Since`, `Vary`, `Age` | section 6 |
| Redirects and creation | `Location` | where the new or moved resource is |
| Security | `Strict-Transport-Security`, `Content-Security-Policy`, `X-Content-Type-Options` | browser-enforced protections (HSTS is covered in [lesson 06](06_tls_and_https.md)) |
| CORS | `Access-Control-Allow-Origin` and friends | section 8 |
| Proxying | `X-Forwarded-For`, `Forwarded`, `Via` | the original client address as seen by a proxy or load balancer; only trust them from proxies you control |

Notes: headers prefixed `X-` were a convention for custom headers and are now discouraged for new headers, but many remain in use. **Content negotiation** lets one URL serve several representations (JSON or HTML, English or French); the server must add `Vary` listing the request headers it used, or caches will serve the wrong variant.

**What just happened:** treat headers as a small vocabulary grouped by purpose. When you debug a web problem, open the browser's network tab (or run `curl -v`) and read the request and response headers first.

## 5. Cookies and sessions

HTTP is stateless, yet websites remember who is logged in and what is in a cart. The standard answer is the **cookie** (RFC 6265): the server sends `Set-Cookie: name=value; attributes`, and the browser sends that value back in the `Cookie` header on later requests to that site.

```mermaid
sequenceDiagram
    participant B as Browser
    participant S as Server
    B->>S: POST /login with username and password
    S->>S: check credentials, create session record
    S->>B: 200 OK, Set-Cookie sid=abc123 HttpOnly Secure SameSite=Lax
    Note over B: stores the cookie
    B->>S: GET /account, Cookie sid=abc123
    S->>S: look up session abc123, user is known
    S->>B: 200 OK with the account page
```

*Reading the diagram:* the cookie holds only an unguessable **session ID**; the real data (who the user is, the cart) stays on the server in a **session store** (memory, a database or Redis). With several servers the store must be shared (or the load balancer must be **sticky**), or each server will know nothing of the others' sessions.

Cookie attributes you should know:

| Attribute | Effect |
|---|---|
| `Expires` / `Max-Age` | lifetime; without them it is a **session cookie** that disappears when the browser closes |
| `Secure` | only sent over HTTPS |
| `HttpOnly` | invisible to JavaScript (`document.cookie`), limiting what a script injected into the page can steal |
| `SameSite=Strict` / `Lax` / `None` | when the browser sends the cookie on **cross-site** requests; it is the main defence against **CSRF** (cross-site request forgery). Modern browsers treat a missing attribute as `Lax`; `None` requires `Secure` |
| `Domain` / `Path` | which hosts and paths receive it |

**Alternative: stateless tokens.** Instead of a server-side session, the server can issue a **signed token** (for example, a JWT) containing the user's identity and expiry, and the client sends it in `Authorization: Bearer <token>`. No lookup is needed, so servers stay stateless, but a token cannot easily be **revoked** before it expires, and a stolen token is a stolen identity. Neither approach is "better": sessions give control, tokens give simplicity across services.

**What just happened:** cookies add a memory to a forgetful protocol: the client carries the identifier, the server keeps the data. Security comes from `Secure`, `HttpOnly`, `SameSite` and unguessable IDs.

## 6. Caching

The fastest request is the one that never leaves the machine. HTTP caching (RFC 9111) lets browsers, proxies and CDNs reuse earlier responses. The server controls it with headers.

**`Cache-Control` directives:**

| Directive | Meaning |
|---|---|
| `max-age=N` | the response is **fresh** for N seconds; reuse it with no contact with the server |
| `no-cache` | may be stored, but **must be revalidated** with the server before each reuse (the name is misleading) |
| `no-store` | do not store at all (sensitive data) |
| `private` / `public` | only the user's own browser may store it / shared caches (CDNs) may also store it |
| `s-maxage=N` | like `max-age` but for shared caches only |
| `immutable` | will never change within its freshness period; skip revalidation (used with fingerprinted file names such as `app.3f9a1c.js`) |
| `stale-while-revalidate=N` | may serve a stale copy for N more seconds while refreshing in the background (RFC 5861) |

**Validation.** When a cached copy is no longer fresh, the cache does not have to download the body again; it asks the server "has it changed?" using a **validator** remembered from the first response: an **`ETag`** (an opaque version identifier, often a hash) or a **`Last-Modified`** date. If nothing changed, the server answers **`304 Not Modified`** with no body.

```mermaid
sequenceDiagram
    participant B as Browser cache
    participant S as Server
    B->>S: GET /logo.png
    S->>B: 200 OK, ETag v7, Cache-Control max-age=60, 20 KB body
    Note over B: fresh for 60 seconds, so no request at all
    Note over B: after 60 seconds the copy is stale
    B->>S: GET /logo.png, If-None-Match v7
    S->>B: 304 Not Modified, no body
    Note over B: copy is fresh again for another 60 seconds
    B->>S: later GET /logo.png, If-None-Match v7
    S->>B: 200 OK, ETag v8, new 22 KB body
```

*Reading the diagram:* during the first 60 seconds the browser does not talk to the server at all. After that it sends a **conditional request**; `304` costs one round trip and a few hundred bytes instead of 20 KB. When the file did change, the server returns the full new body with a new ETag.

Practical patterns:

- **Static assets** (JS, CSS, images) with a hash in the file name: `Cache-Control: public, max-age=31536000, immutable`. To deploy a new version, change the file name.
- **HTML pages and API responses that must be current:** `no-cache` (revalidate every time) plus an `ETag`.
- **Personal or sensitive responses:** `private`, or `no-store` for the most sensitive.
- **Vary:** if the response depends on a request header (`Accept-Encoding`, `Accept-Language`), name it in `Vary`, or a shared cache may return the wrong variant to someone else.
- Caches also exist for **DNS** ([lesson 04](04_dns.md), TTL) and in **CDNs** ([lesson 10](10_networking_in_the_cloud.md)); HTTP caching is the third layer in that stack, and "which cache is serving this stale thing?" is a very common debugging question.

**What just happened:** freshness (`max-age`) decides whether to ask; validation (`ETag`, `304`) makes asking cheap. Together they remove most of the bytes and many of the round trips from repeat visits.

## 7. HTTP/1.1, HTTP/2 and HTTP/3

All versions have the same semantics (methods, status codes, headers: RFC 9110); they differ in **how messages travel**, aiming at fewer round trips and less waiting.

**HTTP/1.1** (RFC 9112): text format, one request at a time per connection. A browser wanting 60 files opens **several parallel connections per host** (about six is typical) and queues the rest: each connection costs handshakes and starts slow ([lesson 03](03_tcp_and_udp.md)). **Pipelining** (sending requests without waiting) exists but is practically unused because responses must come back in order, so one slow response blocks the ones behind it: **head-of-line blocking at the HTTP level**. Work-arounds such as domain sharding and bundling files were the result.

**HTTP/2** (RFC 9113, 2015): a **binary** framing layer on **one TCP connection** per host:

- **Multiplexing:** many request/response pairs (**streams**) interleave on the same connection, so no HTTP-level head-of-line blocking and no need for many connections.
- **Header compression (HPACK):** repeated headers (cookies, user agent) are sent as short references.
- **Prioritisation** hints and flow control per stream.
- **Server push** (the server sending resources before they are requested) was designed but proved hard to use well; major browsers have removed or stopped supporting it.
- It is used with TLS in practice (browsers support HTTP/2 only over HTTPS).
- But everything shares **one TCP connection**: a single lost packet stalls all streams (TCP-level head-of-line blocking, lesson 03).

**HTTP/3** (RFC 9114, 2022): the same HTTP semantics over **QUIC** (RFC 9000), a transport built on **UDP**:

- **Streams are independent inside QUIC**: a lost packet delays only the streams whose data it carried.
- **Faster connection set-up:** QUIC merges the transport and TLS 1.3 handshakes, so a new connection is ready after one round trip, and a **returning** client can send data in the first flight (**0-RTT**, with replay caveats that limit it to safe requests).
- **Connection migration:** a connection is identified by a connection ID, not by the IP and port tuple, so switching from Wi-Fi to mobile data need not restart it.
- Encryption is built in; it always uses TLS 1.3.
- Clients learn that a server supports HTTP/3 from the `Alt-Svc` response header (or DNS HTTPS records) and try QUIC on UDP port 443, falling back to HTTP/2 over TCP if UDP is blocked.

| | HTTP/1.1 | HTTP/2 | HTTP/3 |
|---|---|---|---|
| Format | text | binary frames | binary frames |
| Transport | TCP | TCP | QUIC over UDP |
| Parallel requests | several connections | streams on one connection | independent streams on one connection |
| Head-of-line blocking | per connection (HTTP) | at TCP | none across streams |
| Header compression | none | HPACK | QPACK |
| Handshakes before first request | TCP (+ TLS) | TCP + TLS | one combined QUIC/TLS handshake |

```mermaid
flowchart LR
    subgraph H1["HTTP/1.1"]
        direction TB
        c1["6 parallel TCP connections, one request at a time on each"]
    end
    subgraph H2["HTTP/2"]
        direction TB
        c2["1 TCP connection, many streams, one lost packet stalls all"]
    end
    subgraph H3["HTTP/3"]
        direction TB
        c3["1 QUIC connection over UDP, streams recover separately"]
    end
    H1 --> H2 --> H3
```

*Reading the diagram:* each generation removes the previous one's main bottleneck: HTTP/2 removed the need for many connections; HTTP/3 removed the shared in-order delivery that made one loss hurt everything.

**Adoption (as of November 2026):** HTTP/2 is supported by essentially all browsers and major servers and CDNs and carries most of the web's traffic; HTTP/3 is enabled by default in current major browsers and offered by the big CDNs and cloud providers, and a substantial and growing share of requests to those providers use it. HTTP/1.1 remains common between internal services and for simple clients. For current figures, check the public statistics of a CDN's radar service or the W3Techs usage survey, since the numbers change month to month.

**What just happened:** versions change the wire format and the transport, not what an API developer writes: the same `GET` with the same headers works on all three. The practical impact for you: fewer connections, fewer round trips, and the reason not to bundle everything into one giant file just to save requests.

## 8. CORS and the same-origin policy

Browsers run code from many sites. To keep a malicious page from reading your bank's responses with your logged-in cookies, browsers enforce the **same-origin policy**: a page can freely **read** responses only from its own **origin**: the exact triple **scheme + host + port**. `https://app.example.com` and `https://api.example.com` are different origins (different host); so are `http://` versus `https://`, and `:443` versus `:8443`.

An API on another origin (`api.example.com`) is therefore blocked from being read by a page at `app.example.com`, unless the API says **yes**: **CORS** (Cross-Origin Resource Sharing), defined in the WHATWG Fetch standard and documented in detail on MDN, lets the server opt in with `Access-Control-*` headers.

- **Simple requests** (a `GET`, `HEAD` or basic form `POST` with ordinary headers) are sent directly; the browser checks the `Access-Control-Allow-Origin` header in the response and, if it does not allow this page's origin, **hides the response** from the script.
- **Preflighted requests** (methods such as `PUT` and `DELETE`, a JSON `Content-Type`, custom headers such as `Authorization`) are preceded by an **`OPTIONS` request**, the preflight, asking permission first.

```mermaid
sequenceDiagram
    participant P as Page at app.example.com
    participant B as Browser
    participant A as API at api.example.com
    P->>B: fetch PUT api.example.com/items/7 with JSON
    B->>A: OPTIONS /items/7, Origin app.example.com, Access-Control-Request-Method PUT
    A->>B: 204, Access-Control-Allow-Origin app.example.com, Allow-Methods PUT, Max-Age 600
    Note over B: allowed, so send the real request
    B->>A: PUT /items/7 with JSON, Origin app.example.com
    A->>B: 200 OK, Access-Control-Allow-Origin app.example.com
    B->>P: response is handed to the page
```

*Reading the diagram:* the browser, not the server, enforces the policy: the API only declares whom it trusts. If the preflight fails, the real request is never sent. `Access-Control-Max-Age` lets the browser cache the preflight result, saving an extra round trip on later requests.

Key rules:

- `Access-Control-Allow-Origin` is either one specific origin or `*` (any origin). With **credentials** (cookies, HTTP authentication), `*` is **not** allowed: the server must name the origin and send `Access-Control-Allow-Credentials: true`; and the page's `fetch` must ask for credentials explicitly.
- If the response varies by origin, add `Vary: Origin` so caches do not mix them up.
- **CORS is not server security.** It only controls what **browser JavaScript** may read. `curl`, a server-side program or an attacker's script sends requests regardless. Authentication and authorisation must still be enforced on the server. (And CSRF protection, `SameSite` cookies and tokens, covers the cases where a foreign page can make the browser *send* a request.)
- The classic error "has been blocked by CORS policy" is a **missing or wrong header on the server's response**, not a bug in the front-end code. The fix is on the API side (or by serving both under the same origin through a reverse proxy).

**What just happened:** CORS is a conversation between the browser and the API about which pages may read the API's answers. Remember the shape: origin comparison, `Access-Control-Allow-*` headers, a preflight `OPTIONS` for non-simple requests, and the fact that servers and `curl` are not bound by it.

## Visualize it

Putting the lesson together: the journey of one cacheable GET through the layers you have now met.

```mermaid
flowchart TD
    U["Browser wants /app.js"] --> C1{"In the browser HTTP cache and fresh?"}
    C1 -->|"yes"| Done1["Use it: no network at all"]
    C1 -->|"no or stale"| D["Resolve the host: DNS caches or lookup, lesson 04"]
    D --> K{"Reusable connection open?"}
    K -->|"yes"| Req["Send request, with If-None-Match if stale"]
    K -->|"no"| Conn["Open TCP or QUIC, then TLS, lessons 03 and 06"]
    Conn --> Req
    Req --> CDN{"CDN edge has a fresh copy?"}
    CDN -->|"yes"| R1["Edge answers: 200, or 304 if the validator matched"]
    CDN -->|"no"| Origin["Origin server answers and the edge stores the copy"]
    Origin --> R1
    R1 --> Done2["Browser stores the response per Cache-Control"]
```

*Reading the diagram:* three caches (browser, CDN edge, and DNS beneath) and one connection pool sit between the application and the origin. Each shortcut removes network time: a fresh browser copy removes everything; a reused connection removes the handshakes; the CDN removes the trip to the origin. That is why HTTP performance work is mostly about **cache headers, connection reuse and fewer round trips**.

## Common mistakes

- **Using `GET` for actions with side effects.** Prefetchers, crawlers and link scanners will trigger it. Use `POST`, `PUT` or `DELETE`.
- **Retrying `POST` blindly.** It may duplicate the effect. Retry only idempotent methods, or add idempotency keys.
- **Returning `200 OK` with an error message in the body.** Clients, monitors and caches rely on status codes; use the right 4xx/5xx.
- **Mixing up 401 and 403**, or 404 and 403 (sometimes hiding the existence of a resource is deliberate, but then do it consistently).
- **Thinking `no-cache` means "do not cache".** It means "revalidate before use". `no-store` forbids storing.
- **Forgetting `Vary`.** A shared cache then serves a gzip or French response to a client that cannot use it.
- **Putting secrets in URLs.** Query strings end up in server logs, browser history and the `Referer` header. Use headers or the body.
- **Cookies without `Secure`, `HttpOnly` and `SameSite`.** Easy theft and CSRF; and long-lived session IDs that are never rotated at login.
- **Treating CORS as a security feature of the API**, or "fixing" it by adding `Access-Control-Allow-Origin: *` together with credentials (browsers refuse that combination, and `*` for private data is wrong anyway).
- **Trusting `X-Forwarded-For` from the open Internet.** Anyone can send that header; trust it only when set by your own proxy.
- **Optimising for HTTP/1.1 tricks on HTTP/2 or 3** (sharding across many hostnames, giant sprite bundles): they now cost more than they save.

## Interview corner

**Q1. What happens at the HTTP level when you type a URL and press Enter?**

<details><summary>Answer</summary>

The browser checks its cache; if the resource is missing or stale it resolves the host (DNS), opens a connection (TCP or QUIC, then TLS for HTTPS), and sends a request such as `GET /path` with `Host`, cookies and other headers. The server (often behind a CDN, load balancer or reverse proxy) returns a status line, headers and a body. The browser parses the HTML, finds more resources and requests them (reusing the connection, in parallel with HTTP/2 or 3), caches what the headers allow, and renders. ([Lesson 09](09_what_happens_when_you_type_a_url.md) follows this end to end.)
</details>

**Q2. What does "idempotent" mean? Which HTTP methods are idempotent, and why does it matter?**

<details><summary>Answer</summary>

Doing the same request several times has the same effect on server state as doing it once. `GET`, `HEAD`, `OPTIONS`, `PUT` and `DELETE` are idempotent; `POST` and `PATCH` are not guaranteed to be. It matters because failures leave the client uncertain whether the server acted: idempotent requests can be retried automatically, while non-idempotent ones need an idempotency key or a check before retry.
</details>

**Q3. Explain the difference between 401 and 403, and between 301 and 302 (or 307/308).**

<details><summary>Answer</summary>

`401` means unauthenticated (missing or invalid credentials; the server should send `WWW-Authenticate`); `403` means authenticated or identified but not permitted. `301` is a permanent redirect (caches and search engines update), `302` temporary; both historically let clients turn `POST` into `GET`. `308` and `307` are the permanent and temporary versions that **preserve the method and body**.
</details>

**Q4. How does HTTP caching work? What are `Cache-Control`, `ETag` and `304`?**

<details><summary>Answer</summary>

The server tells caches how long a response stays fresh (`Cache-Control: max-age=N`), whether shared caches may store it (`public`/`private`), and whether it must be revalidated (`no-cache`) or not stored (`no-store`). When a stored copy is stale, the cache sends a conditional request with `If-None-Match: <ETag>` (or `If-Modified-Since`); if unchanged the server answers `304 Not Modified` with no body and the cache reuses its copy. Fingerprinted static files are cached for a year with `immutable`; dynamic data uses short lifetimes or revalidation.
</details>

**Q5. HTTP is stateless. How do logins and shopping carts work?**

<details><summary>Answer</summary>

The server sets a cookie with a session identifier after login; the browser returns it on each request, and the server looks up the session data (user, cart) in a store shared by all servers. Alternatively the client holds a signed token (for example a JWT) in the `Authorization` header and the server verifies it without a lookup. Cookies should carry `Secure`, `HttpOnly` and `SameSite` attributes; tokens cannot be revoked easily before expiry.
</details>

**Q6. What improved from HTTP/1.1 to HTTP/2 to HTTP/3?**

<details><summary>Answer</summary>

HTTP/1.1 sends one request at a time per connection, so browsers open several connections; HTTP/2 multiplexes many streams over one TCP connection with binary framing and header compression, removing HTTP-level head-of-line blocking but still suffering TCP-level blocking when a packet is lost. HTTP/3 runs the same semantics on QUIC over UDP: streams are independent, the transport and TLS handshakes are combined (faster connection set-up, optional 0-RTT), and connections survive network changes.
</details>

**Q7. What is CORS? Why does a request that works in `curl` fail in the browser?**

<details><summary>Answer</summary>

Browsers apply the same-origin policy: script from one origin (scheme, host, port) cannot read responses from another unless the other server opts in with `Access-Control-Allow-Origin` and related headers; non-simple requests are preceded by an `OPTIONS` preflight. `curl` is not a browser and does not enforce it, so the same request works. The fix is on the API server (allow the specific origin, methods and headers, and handle `OPTIONS`) or to serve both from one origin through a proxy. CORS does not replace authentication.
</details>

## Exercises

Reasoning exercises. Every example uses made-up hosts under `example.com`; nothing needs a network.

### Exercise 1 — read an exchange (easy)

For this response head, say what the client learns: `HTTP/1.1 201 Created`, `Location: /orders/812`, `Content-Type: application/json`, `Cache-Control: no-store`. Which method did the client most likely use?

<details><summary>Solution</summary>

The server created a new resource, available at `/orders/812`; the body is JSON and must not be stored by caches. The client most likely used **`POST`** (to a collection such as `/orders`); `201 Created` with `Location` is the standard answer to a creation request.
</details>

### Exercise 2 — pick the status code (easy)

Choose a status code: (a) the user is not logged in and requests `/account`; (b) the user is logged in but requests an admin page; (c) a record with ID 99 does not exist; (d) the client sends invalid JSON; (e) the server's database is down; (f) the client has sent 100 requests in a minute against a limit of 60.

<details><summary>Solution</summary>

(a) `401` (or redirect to a login page for browsers). (b) `403`. (c) `404`. (d) `400` (a well-formed but invalid payload could be `422`). (e) `503` (with `Retry-After` if known). (f) `429` with `Retry-After`.
</details>

### Exercise 3 — safe to retry? (medium)

A mobile app calls (a) `GET /items?page=2`, (b) `PUT /users/5` with a full profile, (c) `POST /payments`, (d) `DELETE /sessions/abc`, (e) `PATCH /users/5` with `{"visits": "+1"}`. The network drops the response of each call. Which can the app retry blindly, and how would you make the others safe?

<details><summary>Solution</summary>

Blind retries are fine for (a) (safe), (b) (idempotent: same full state), and (d) (idempotent: a second attempt may return 404 but leaves the same state). (c) `POST /payments` may charge twice; send an **idempotency key** header the server stores with the result so a repeat returns the first outcome. (e) The increment is not idempotent (retry adds again); use an idempotency key, or change the design to set an absolute value or use a version/conditional header (`If-Match` with an ETag) so a duplicate is rejected.
</details>

### Exercise 4 — cache headers (medium)

Choose `Cache-Control` for: (a) `app.8c1d9f.js`, a build artifact with a content hash in its name; (b) `/api/me`, the logged-in user's profile; (c) `/index.html`, which references the hashed files and changes with each deploy; (d) a one-time download link for an invoice.

<details><summary>Solution</summary>

(a) `public, max-age=31536000, immutable`: the name changes whenever the content does. (b) `private, no-cache` (or `private, max-age=0, must-revalidate`) with an `ETag`: only the browser may store it and it is revalidated every time. (c) `no-cache` with an `ETag` (or a very short `max-age`), so users pick up new hashed file names soon after a deploy. (d) `no-store` (sensitive, single use), and `private` at least.
</details>

### Exercise 5 — CORS diagnosis (medium)

A single-page app at `https://app.example.com` calls `https://api.example.com/v1/items` with `fetch` and an `Authorization` header. The browser console shows a CORS error, but `curl` works. The Network tab shows an `OPTIONS` request that returned 404. What is wrong, and what must the server do?

<details><summary>Solution</summary>

The `Authorization` header makes the request **preflighted**, so the browser sends an `OPTIONS /v1/items` first; the API does not handle `OPTIONS` (404), so the browser blocks the real call. The server must answer `OPTIONS` (204 or 200) with `Access-Control-Allow-Origin: https://app.example.com`, `Access-Control-Allow-Methods` including the method used, and `Access-Control-Allow-Headers` including `Authorization`, and then also return `Access-Control-Allow-Origin` on the real response. (If cookies are used, add `Access-Control-Allow-Credentials: true` and never `*`.) `curl` ignored the policy because only browsers enforce it.
</details>

### Exercise 6 — design a retry and caching policy (hard)

You run `https://shop.example.com` behind a CDN. The product page `/products/42` changes a few times a day, the price API `/api/price/42` must be current within 5 seconds, and orders are created with `POST /api/orders`. Propose cache headers for the first two and a retry policy for the third, including what the client sends and how it handles `5xx`, `429` and a network timeout with no response.

<details><summary>Solution</summary>

Product page: `Cache-Control: public, max-age=60, stale-while-revalidate=300` (or `s-maxage` for the CDN) plus an `ETag`; on a change, purge the CDN entry; users see changes within a minute at worst. Price API: `Cache-Control: public, max-age=5` (or `s-maxage=5` with `private` for personalised prices), `ETag`, and `Vary` on any header that changes the price. Orders: the client generates a unique `Idempotency-Key` per order attempt and sends it with `POST`; the server stores key and result for a period. Retry: `5xx` (502, 503, 504), network timeouts and connection resets are retried with **exponential backoff and jitter** up to a small limit, always with the same key, so a duplicate returns the first result; `429` honours `Retry-After`; other `4xx` (400, 401, 403, 404, 422) are **not** retried: fix the request.
</details>

## Recap

- HTTP is a **stateless request/response** protocol: a start line, headers, a blank line, an optional body. Semantics (RFC 9110) are shared by HTTP/1.1, 2 and 3.
- **Methods** are contracts: **safe** methods do not change state; **idempotent** ones (GET, HEAD, OPTIONS, PUT, DELETE) can be retried; **POST** and **PATCH** cannot, without an idempotency key.
- **Status classes:** 2xx success, 3xx redirect (`304` for cache validation), 4xx client error (do not retry unchanged), 5xx server error (retry idempotent requests with back-off). Know 401 vs 403 and 301/302 vs 307/308.
- **Cookies** carry a session ID (`Secure`, `HttpOnly`, `SameSite`); the server keeps the data, or a signed token carries it.
- **Caching:** `Cache-Control` sets freshness; `ETag` with `304` revalidates cheaply; `no-cache` means revalidate, `no-store` means do not store; use `Vary` for variants.
- **HTTP/2** multiplexes streams on one TCP connection; **HTTP/3** uses QUIC over UDP to remove TCP head-of-line blocking and speed up connection set-up.
- **CORS** lets a server allow browser scripts from other origins to read its responses, using `Access-Control-*` headers and `OPTIONS` preflights; it is enforced by browsers only and is not an authentication mechanism.

## Go deeper

- [RFC 9110 — HTTP Semantics](https://www.rfc-editor.org/rfc/rfc9110) — the authoritative definition of methods, status codes, headers, safety and idempotency.
- [RFC 9111 — HTTP Caching](https://www.rfc-editor.org/rfc/rfc9111) — freshness, validation and the `Cache-Control` directives in full.
- [RFC 9114 — HTTP/3](https://www.rfc-editor.org/rfc/rfc9114) — how HTTP maps onto QUIC streams.
- [MDN Web Docs — HTTP](https://developer.mozilla.org/en-US/docs/Web/HTTP) — the friendliest complete reference: headers, status codes, methods, guides.
- [MDN Web Docs — Cross-Origin Resource Sharing (CORS)](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CORS) — simple versus preflighted requests, credentials and the common errors.
- [MDN Web Docs — HTTP caching](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Caching) — practical caching recipes for assets and APIs.
- [High Performance Browser Networking: HTTP/2](https://hpbn.co/http2/) — binary framing, multiplexing, header compression and the performance reasoning behind them.

**Next:** [lesson 06 — TLS and HTTPS](06_tls_and_https.md).
