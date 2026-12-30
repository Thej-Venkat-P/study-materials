# APIs — REST, gRPC, GraphQL, WebSockets and friends

**02 · Core CS › Networking · Lesson 07** · ~100 min · Level: Core · Prerequisites: [lesson 05 — HTTP](05_http.md), [lesson 06 — TLS and HTTPS](06_tls_and_https.md) · updated: 2026-11-20

## What you'll learn

- Explain what an **API** is and the main styles used to build one: **REST**, **gRPC**, **GraphQL**, **WebSockets**, **Server-Sent Events** and **webhooks**.
- Design a clean **REST** API: resources, URLs, methods, status codes, pagination, versioning and idempotency.
- Explain how **gRPC** and **Protocol Buffers** work, and when they beat JSON over HTTP.
- Explain what **GraphQL** solves (over- and under-fetching), and its costs (the N+1 problem, caching, query cost).
- Describe the **WebSocket** upgrade handshake and compare **polling, long polling, SSE and WebSockets** for pushing data to a client.
- Choose a style for a given problem and defend the choice.

## Big picture

An **API** (application programming interface) is a contract that lets one program use another. On the network it means a set of requests a client may send and the responses it will get. Almost every service you build or use in data and ML work (a model-serving endpoint, a cloud storage call, a payments provider, a feature store) is reached through one.

An analogy: a restaurant. **REST** is a printed menu of dishes (resources) that you order with a few verbs (GET, POST...). **gRPC** is a kitchen intercom with a fixed phrasebook between two staff members who know each other: fast and compact, but you must share the phrasebook. **GraphQL** is a build-your-own-plate counter: you list exactly the items you want and get one plate. **WebSockets** are a standing phone call; **SSE** is a radio broadcast you tune in to; a **webhook** is the restaurant phoning *you* when the order is ready.

| Style | Transport | Message format | Direction | Typical use |
|---|---|---|---|---|
| **REST** | HTTP/1.1, 2 or 3 | usually JSON | client asks, server answers | public APIs, CRUD, most web back ends |
| **gRPC** | HTTP/2 | Protocol Buffers (binary) | request/response and streaming, both ways | internal microservice calls, low latency |
| **GraphQL** | HTTP (usually `POST`) | JSON, query language | client asks, server answers | many different clients with different data needs |
| **WebSocket** | one upgraded TCP connection | text or binary frames | full duplex | chat, games, live collaboration |
| **SSE** | HTTP response that never ends | text events | server to client only | live feeds, progress, LLM token streaming |
| **Webhook** | HTTP `POST` to your URL | usually JSON | provider calls you | "something happened" notifications |

These styles sit on the layers from earlier lessons: all use TCP (or QUIC), nearly all use HTTP ([lesson 05](05_http.md)) and should run over TLS ([lesson 06](06_tls_and_https.md)). None is "best": each fits a shape of problem.

## 1. REST: resources and uniform verbs

**REST** (Representational State Transfer) is an **architectural style** described by Roy Fielding in his 2000 dissertation, not a protocol or a standard. In practice "a REST API" means an HTTP API built around **resources**:

- A **resource** is a noun the API exposes: a user, an order, a trained model. Each has a stable **URL**.
- You act on it with the **standard HTTP methods** ([lesson 05](05_http.md), section 2) instead of inventing verbs.
- Requests are **stateless**: each carries everything needed (including credentials), so any server can answer and the service scales horizontally ([lesson 10](10_networking_in_the_cloud.md)).
- The client works with **representations** (JSON, say) of the resource, and the server states how it can be cached.

A typical resource design for a shop:

| Operation | Request | Success response |
|---|---|---|
| list orders | `GET /orders?status=paid&limit=20` | `200` with a JSON list |
| read one | `GET /orders/812` | `200`, or `404` if missing |
| create | `POST /orders` with a JSON body | `201 Created` plus `Location: /orders/813` |
| replace | `PUT /orders/812` with the full order | `200` or `204` |
| partial update | `PATCH /orders/812` with `{"status": "shipped"}` | `200` |
| delete | `DELETE /orders/812` | `204 No Content` |
| a sub-resource | `GET /orders/812/items` | `200` |

Naming guidelines: use **plural nouns** (`/orders`, not `/getOrders`), express hierarchy by nesting (`/orders/812/items`) but not too deep, use lowercase and hyphens, and keep verbs out of URLs. For actions that are not CRUD, model them as a resource (`POST /orders/812/cancellation`) or a clearly named sub-path (`POST /orders/812:cancel`), consistently.

**Example exchange** (a hand-written illustration):

```
POST /orders HTTP/1.1
Host: api.example.com
Content-Type: application/json
Authorization: Bearer YOUR_API_TOKEN
Idempotency-Key: 6f9c2b1e-7d6a-4c10-b9d4-0c9a2b3f8e11

{"customer_id": 7, "items": [{"sku": "A-100", "qty": 2}]}
```

```
HTTP/1.1 201 Created
Location: /orders/813
Content-Type: application/json

{"id": 813, "status": "pending", "customer_id": 7, "items": [{"sku": "A-100", "qty": 2}]}
```

**What just happened:** the method says *what*, the URL says *which resource*, the status code says *how it went*, the headers say *how to treat it*. A developer who has never seen this API can guess most of it, which is the point of a **uniform interface**.

### Design details that decide whether an API is pleasant

- **Status codes and errors.** Use the right class (lesson 05, section 3). Return a **consistent error body**, for example the standard **problem details** format (RFC 9457): `{"type": "...", "title": "Validation failed", "status": 422, "detail": "qty must be positive"}`. Never answer `200` with an error inside.
- **Pagination.** Never return an unbounded list. **Offset** pagination (`?limit=20&offset=40`) is simple but gets slow on big tables and shows duplicates or gaps when rows are inserted during paging. **Cursor** (keyset) pagination (`?limit=20&after=<opaque-cursor>`) stays fast and consistent: the server encodes "the last item you saw" in the cursor.
- **Filtering, sorting, field selection** through query parameters (`?status=paid&sort=-created_at&fields=id,total`).
- **Versioning.** Clients break when you change a response. Either put the version in the path (`/v1/orders`), or in a header; add fields freely, but **never remove or repurpose** a field within a version.
- **Idempotency.** `PUT` and `DELETE` are idempotent already; make `POST` safe to retry with an **`Idempotency-Key`** header (lesson 05).
- **Rate limiting.** Return `429` with `Retry-After`; some APIs also send headers showing the remaining quota.
- **Authentication.** An API key or an OAuth 2.0 bearer token in `Authorization`, always over TLS. Authorise **each request** on the server.
- **Caching.** `GET` responses can carry `Cache-Control` and `ETag` (lesson 05, section 6); a good REST API gets this for free.
- **Documentation and contracts.** Describe the API in an **OpenAPI** document (a machine-readable specification); tools generate docs, clients and tests from it.

**Maturity and HATEOAS.** The Richardson maturity model grades "REST": level 0 (one endpoint), 1 (resources), 2 (HTTP verbs and status codes), 3 (**hypermedia**: responses contain links to the next possible actions, "HATEOAS"). Most real-world APIs sit at level 2 and are still called REST.

**Weaknesses.** *Over-fetching* (the endpoint returns 30 fields when the screen needs 3), *under-fetching* (one screen needs several round trips: `/orders/812`, then `/customers/7`, then `/items`) and chatty clients on slow mobile networks. GraphQL targets exactly these.

## 2. gRPC and Protocol Buffers

**gRPC** is an open-source **remote procedure call (RPC)** framework, originally from Google. Instead of resources and verbs, you define **services with methods** in a schema, and the framework generates client and server code in many languages so a remote call looks like a local function call.

Three ideas make it work:

1. **Protocol Buffers (protobuf)** define the messages and services in a `.proto` file and serialise them to a **compact binary** format.
2. **HTTP/2** (RFC 9113, [lesson 05](05_http.md), section 7) is the transport: one connection carries many multiplexed streams, with header compression and **bidirectional streaming**.
3. **Generated code** (stubs) gives type-safe clients and servers; the compiler `protoc` produces them from the schema.

A schema, shown as code you would write (not run here, it needs the `protoc` compiler and a gRPC library):

```proto
syntax = "proto3";

service OrderService {
  rpc GetOrder (GetOrderRequest) returns (Order);                 // unary
  rpc WatchOrders (WatchRequest) returns (stream Order);          // server streaming
  rpc UploadItems (stream Item) returns (UploadSummary);          // client streaming
  rpc Chat (stream Message) returns (stream Message);             // bidirectional streaming
}

message GetOrderRequest { int64 id = 1; }
message Order {
  int64 id = 1;
  string status = 2;
  repeated Item items = 3;
}
message Item { string sku = 1; int32 qty = 2; }
```

The numbers (`= 1`, `= 2`) are **field numbers**: they, not the names, identify fields on the wire. That is why protobuf is **forward and backward compatible**: you may add a new field with a new number and old readers skip what they do not know; you must **never reuse or change** a number.

How compact is the binary form? The message `Order{id: 150}` is encoded as three bytes: `08 96 01`. `08` says "field 1, wire type varint"; `96 01` is 150 written as a **varint** (a variable-length integer: 7 bits per byte, the top bit says "more bytes follow"). The same data as JSON, `{"id":150}`, is ten bytes, and JSON repeats every field **name** in every message. Protobuf messages are commonly several times smaller and cheaper to parse.

The four **call types**:

| Type | Shape | Example |
|---|---|---|
| unary | one request, one response | `GetOrder` |
| server streaming | one request, many responses | tail a log, stream model tokens |
| client streaming | many requests, one response | upload in chunks |
| bidirectional streaming | both sides stream independently | chat, live telemetry |

gRPC also standardises **deadlines** (the caller says "give up after 200 ms" and the deadline propagates down the call chain), **status codes** (`OK`, `NOT_FOUND`, `DEADLINE_EXCEEDED`, `UNAVAILABLE`...), **metadata** (like headers) and **interceptors** for logging, auth and tracing.

Trade-offs:

| Strength | Weakness |
|---|---|
| fast and compact; strong typing; code generation | binary: you cannot read it with `curl` (you need tools such as `grpcurl`) |
| streaming built in; deadlines, cancellation | browsers cannot speak native gRPC (they cannot control HTTP/2 framing), so a proxy or the **gRPC-Web** variant is needed |
| schema evolution rules are explicit | needs HTTP/2-aware load balancers ([lesson 10](10_networking_in_the_cloud.md)): a long-lived connection pins a client to one backend unless balanced per request |

Typical home: **internal service-to-service** calls and model serving where latency and throughput matter. Public APIs usually stay REST for ease of use.

## 3. GraphQL

**GraphQL** (a query language for APIs, developed at Facebook, now an open specification) turns the model around: the server publishes a **typed schema**, and the **client describes the exact shape of the data it wants**. Usually there is one endpoint (`POST /graphql`) and one request can fetch several related things.

A query (an example):

```graphql
query {
  order(id: 812) {
    id
    status
    customer { name }
    items { sku qty }
  }
}
```

The response mirrors the query:

```json
{"data": {"order": {"id": 812, "status": "paid", "customer": {"name": "Asha"}, "items": [{"sku": "A-100", "qty": 2}]}}}
```

Concepts: **schema** (types and fields, the contract), **query** (read), **mutation** (write), **subscription** (server pushes updates, usually over WebSockets), and **resolvers** (server functions that fetch each field).

What it solves: **no over-fetching** (you ask for 3 fields, you get 3), **no under-fetching** (orders, customer and items in one round trip, important on mobile), and one **evolving schema** instead of many versioned endpoints (deprecate fields, add new ones).

What it costs:

- **The N+1 problem.** Resolving a list of 50 orders, each with a customer field, can trigger 1 query for the orders and 50 for the customers. The standard fix is **batching** with a **DataLoader** that collects the IDs within one request and loads them in a single query.
- **Caching is harder.** Nearly every request is a `POST` to one URL with a different body, so HTTP caches and CDNs do not help by default; solutions are **persisted queries** (clients send a hash of a pre-registered query, which can be a cacheable `GET`) and client-side normalised caches.
- **Unbounded cost.** A client can send a deeply nested query that is very expensive. Defend with **depth and complexity limits**, timeouts, and query allow-lists.
- **Errors.** A partly failed query still returns HTTP `200` with an `errors` array next to `data`, so monitoring must look inside the body.
- **Operational complexity.** You run a schema layer, resolvers and (in big systems) a federation of schemas.

Typical home: product front ends (web and mobile) that need flexible data from many back-end services; often a **backend-for-frontend** gateway that talks to internal REST or gRPC services.

## 4. Pushing data to clients: polling, long polling, SSE, WebSockets

HTTP's model is that the **client asks**. What if the **server** has news (a new message, a finished job, a price change)? Four techniques, in order of sophistication.

| Technique | How it works | Latency | Cost | Direction |
|---|---|---|---|---|
| **Short polling** | the client repeats `GET /status` every N seconds | up to N seconds | many empty requests; simple | server to client (by asking) |
| **Long polling** | the client asks; the server **holds the request open** until it has data or a timeout, then answers; the client immediately asks again | low | one held request per client; still HTTP, works everywhere | server to client |
| **SSE** (Server-Sent Events) | one long-lived HTTP response with `Content-Type: text/event-stream`; the server writes `data: ...` events as they happen | low | one open connection per client | **server to client only** |
| **WebSocket** | an HTTP request **upgrades** the connection to a two-way message channel | lowest | one open connection per client; custom protocol on top | **both ways** |

### Server-Sent Events

The browser API is `EventSource`. The wire format is plain text:

```
HTTP/1.1 200 OK
Content-Type: text/event-stream
Cache-Control: no-cache

id: 41
event: progress
data: {"percent": 40}

id: 42
data: {"percent": 60}

```

Each event ends with a blank line. Strengths: it is **just HTTP** (works through proxies, benefits from HTTP/2 multiplexing, cookies and TLS), and the browser **reconnects automatically** and sends the last `Last-Event-ID` so the server can resume. Weaknesses: one direction only, text only, and over HTTP/1.1 browsers limit the number of connections per host (about six), so many tabs can exhaust it. SSE is the usual mechanism for **streaming large-language-model responses** token by token, progress bars and live dashboards.

### WebSockets

A **WebSocket** (**RFC 6455**) is a persistent, **full-duplex** channel over a single TCP connection, where either side can send a **message** at any time with very little per-message overhead (a frame header of 2 to 14 bytes, against hundreds of bytes of HTTP headers per request). It starts life as an HTTP request, which is why it works through the web's infrastructure (ports 80 and 443; `ws://` is plain and `wss://` is WebSocket over TLS, which you should always use).

```mermaid
sequenceDiagram
    participant B as Browser
    participant S as Server
    B->>S: GET /chat with Upgrade websocket and Sec-WebSocket-Key
    S->>B: 101 Switching Protocols with Sec-WebSocket-Accept
    Note over B,S: same TCP connection now carries WebSocket frames
    B->>S: text frame hello
    S->>B: text frame welcome
    S->>B: text frame new message from another user
    B->>S: ping frame
    S->>B: pong frame
    B->>S: close frame
    S->>B: close frame
```

*Reading the diagram:* the handshake is an ordinary HTTP/1.1 request with headers `Upgrade: websocket`, `Connection: Upgrade`, a random `Sec-WebSocket-Key` and a version. The server replies `101 Switching Protocols` and a `Sec-WebSocket-Accept` computed from the key (SHA-1 of the key plus a fixed GUID from the RFC, Base64-encoded; for the key `dGhlIHNhbXBsZSBub25jZQ==` the RFC gives `s3pPLMBiTxaQ9kYGzzhZRbK+xOo=`), which proves that the server really understood WebSocket and that a normal cache or proxy did not just replay an answer. From then on the bytes are **frames** (text, binary, ping, pong, close).

Things to design for:

- **Stateful connections.** Each connected client holds a socket on one server. Load balancers must support long-lived connections ([lesson 10](10_networking_in_the_cloud.md)), a message to a user may need to be routed through a **pub/sub** system (such as Redis or Kafka) to reach the server that holds their socket, and deploys must drain connections gracefully.
- **Scaling.** One server can hold tens or hundreds of thousands of idle sockets, but memory and the **file-descriptor limits** of the operating system are the ceiling.
- **Heartbeats.** Idle connections get cut by proxies and NAT devices ([lesson 02](02_ip_addressing_and_routing.md)), so send ping/pong or application keep-alives.
- **Reconnection.** Unlike SSE, nothing is automatic: you write reconnect-with-backoff and **resume** logic (or message IDs) yourself.
- **Security.** Check the `Origin` header on the handshake (browsers do not apply the same-origin policy to WebSocket handshakes, so cross-site hijacking is possible), authenticate with a token during or right after the upgrade, and validate every message.
- **No built-in request/response or status codes:** you define the message protocol (or use a sub-protocol such as the one used by GraphQL subscriptions).

### Choosing

- Server **pushes only** (feeds, progress, token streaming): **SSE**.
- True **two-way, low-latency** interaction (chat, collaborative editing, multiplayer games): **WebSockets**.
- Infrequent updates, or you must work everywhere with minimal infrastructure: **polling or long polling**.

## 5. Webhooks

A **webhook** is an HTTP callback: **you give a provider a URL, and the provider sends an HTTP `POST` to it when an event occurs** (a payment succeeded, a pull request was opened, a model training job finished). It replaces polling the provider's API ("is it done yet?") with "we will call you".

```mermaid
sequenceDiagram
    participant P as Provider
    participant Y as Your endpoint
    Note over P,Y: you registered https://hooks.example.com/payments
    P->>Y: POST event payment.succeeded with signature header
    Y->>Y: verify signature, store the event, return fast
    Y->>P: 200 OK
    Note over P,Y: no 2xx in time means the provider retries with backoff
```

*Reading the diagram:* your server is now the one **receiving** requests from the Internet, which brings obligations:

- **Verify the sender.** Anyone can `POST` to your URL. Providers sign each payload with a shared secret, typically an **HMAC** (a keyed hash) in a header; you recompute the signature over the **raw body** and compare in constant time. Also check a **timestamp** to reject replays.
- **Answer fast** with a `2xx`, then process asynchronously (put the event on a queue). Slow handlers cause timeouts and retries.
- **Expect duplicates and disorder.** Delivery is usually **at-least-once**: the provider retries on failure, so the same event can arrive twice, and events can arrive out of order. Make handlers **idempotent** using the event ID ([lesson 05](05_http.md), section 2).
- **Have a way to recover.** Providers offer a "list events" API or a replay button to fill gaps after your outage.
- **Use HTTPS**, and keep the URL secret as an extra, not the only, defence.

## 6. Choosing between them

| If you need... | Reach for | Because |
|---|---|---|
| a public API that anyone can call from `curl`, a browser or a script | **REST** with OpenAPI | universal, cacheable, easy to debug |
| fast typed calls between your own services, with streaming and deadlines | **gRPC** | compact binary on HTTP/2 and generated code |
| many client types (web, mobile) with different data needs, one round trip | **GraphQL** | the client shapes the response |
| live updates to the browser, server to client | **SSE** | simple, auto-reconnect, plain HTTP |
| two-way real-time messages | **WebSockets** | full duplex, tiny frames |
| notify another system of an event | **Webhook** | no polling |
| a quick and dirty "is it done?" | **polling** | needs nothing special |

Real systems mix them: a REST or GraphQL edge for clients, gRPC between services, a [message queue](../../10-system-design/01-fundamentals/09_message_queues_and_streaming.md) behind them (system design track), WebSockets or SSE for live pieces, and webhooks to and from partners.

## Visualize it

One user action, several API styles, as a system would use them:

```mermaid
flowchart TD
    W["Web and mobile app"] -->|"GraphQL or REST over HTTPS"| G["API gateway"]
    W <-->|"WebSocket or SSE"| N["Notification service"]
    G -->|"gRPC"| O["Order service"]
    G -->|"gRPC"| U["User service"]
    O -->|"gRPC"| P["Payment service"]
    P -->|"REST"| X["External payment provider"]
    X -->|"webhook POST"| H["Webhook receiver"]
    H --> Q["Message queue"]
    Q --> N
    Q --> O
```

*Reading the diagram:* the edge speaks the style that suits clients (GraphQL or REST), the inside speaks gRPC for speed, the third-party provider is called with REST and calls back with a webhook, and the result is pushed to the user's open WebSocket or SSE connection through a queue. Each arrow is a choice you can now justify.

## Common mistakes

- **Putting verbs in URLs and everything in `POST`** (`/api/getUserById`). It throws away HTTP's caching, safety and idempotency semantics. Model resources and use the methods properly.
- **Returning `200 OK` with `{"error": ...}`.** Monitoring, retries and caches rely on status codes.
- **Unbounded list endpoints.** One day the table has 10 million rows. Always paginate, and prefer cursors for large or changing data.
- **Breaking changes inside a version** (renaming or removing a field). Add, deprecate, then remove in a new version, with a notice period.
- **Reusing or renumbering a protobuf field.** Old and new binaries then misread each other's data. Reserve retired numbers.
- **Exposing GraphQL without limits.** Depth, complexity and rate limits, or one nested query takes the service down; also guard against the N+1 resolver pattern.
- **Choosing WebSockets for one-way updates.** SSE is simpler and gets reconnection, caching-free streaming and HTTP/2 for free.
- **Assuming a WebSocket connection stays alive.** Proxies drop idle connections and networks change; send heartbeats and write reconnect logic.
- **Trusting webhooks without checking the signature**, or doing slow work in the handler. Verify, enqueue, return `2xx`, and deduplicate by event ID.
- **Chatty service-to-service REST** (a screen causes 40 internal calls). Batch, aggregate at a gateway or backend-for-frontend, or use a more efficient protocol.
- **Leaking internals in errors.** Stack traces and SQL in responses help attackers; return stable error codes and log the details server-side.

## Interview corner

**Q1. What makes an API "RESTful"? What are the constraints?**

<details><summary>Answer</summary>

REST is an architectural style: resources identified by URLs; a uniform interface using HTTP methods and status codes; **stateless** requests (each carries all the context); representations such as JSON; cacheability declared by the server; a layered system (proxies, gateways, CDNs in between); and, at the top maturity level, hypermedia links. In practice "REST API" means resource-oriented JSON over HTTP with correct methods and status codes.
</details>

**Q2. PUT versus PATCH versus POST: when do you use each?**

<details><summary>Answer</summary>

`POST` creates a resource under a collection (the server picks the ID) or triggers an action; it is not idempotent. `PUT` **replaces** the resource at a known URL with the body; it is idempotent. `PATCH` applies a **partial** update; it is not guaranteed idempotent (an "increment by 1" patch is not). Use idempotency keys to make `POST` safe to retry.
</details>

**Q3. Offset versus cursor pagination?**

<details><summary>Answer</summary>

Offset (`limit` and `offset`) is simple and allows jumping to page N, but the database must skip all earlier rows, so deep pages are slow, and inserts or deletes during paging cause duplicates or gaps. Cursor (keyset) pagination returns a token that encodes the last seen sort key; the next query is `WHERE key > last ORDER BY key LIMIT n`, which uses an index, stays fast at any depth and is stable under concurrent changes, but you cannot jump to an arbitrary page.
</details>

**Q4. When would you choose gRPC over REST, and when not?**

<details><summary>Answer</summary>

Choose gRPC for internal service-to-service calls where latency, throughput, strong typing, streaming and deadlines matter: it uses HTTP/2 and compact protobuf messages with generated clients. Avoid it for public APIs consumed by browsers and third parties: browsers cannot speak it natively (gRPC-Web or a proxy is needed), the binary payloads are harder to debug, and REST tooling and caching are more universal.
</details>

**Q5. What is the N+1 problem in GraphQL, and how do you fix it?**

<details><summary>Answer</summary>

Resolving a list field and then a per-item sub-field runs one query for the list and N more for the items (for example, 50 orders then 50 customer lookups). Fix it by batching: a DataLoader collects all the keys requested during one request and fetches them in one query (`WHERE id IN (...)`), with per-request caching. The same issue exists with ORMs in REST back ends.
</details>

**Q6. How does a WebSocket connection start, and how is it different from HTTP?**

<details><summary>Answer</summary>

The client sends an HTTP/1.1 `GET` with `Upgrade: websocket`, `Connection: Upgrade` and a `Sec-WebSocket-Key`. The server replies `101 Switching Protocols` with a matching `Sec-WebSocket-Accept`. From then on the TCP connection carries WebSocket frames in both directions with a small header and no request/response pairing. Unlike HTTP it is stateful and long-lived, so it needs heartbeats, reconnection logic, an `Origin` check and load balancing that supports long connections.
</details>

**Q7. Polling, long polling, SSE, WebSockets: how do you pick?**

<details><summary>Answer</summary>

Polling: simplest, fine for infrequent updates, wasteful and delayed otherwise. Long polling: near-real-time over plain HTTP where nothing else works. SSE: one-way server push over HTTP with automatic reconnection, ideal for feeds, progress and streaming LLM output. WebSockets: true two-way low-latency messaging (chat, collaboration, games) at the cost of stateful connections and more engineering.
</details>

**Q8. How do you consume a webhook safely?**

<details><summary>Answer</summary>

Verify the signature (HMAC over the raw body with the shared secret, constant-time comparison) and a timestamp to reject replays; return `2xx` quickly and process asynchronously from a queue; make handling idempotent by event ID because delivery is at-least-once and may be out of order; serve over HTTPS; and use the provider's event list or replay to recover missed events.
</details>

## Exercises

Design and reasoning exercises; nothing needs a network.

### Exercise 1 — fix the URLs (easy)

Redesign these calls as REST: `POST /getAllUsers`, `POST /createUser`, `GET /deleteUser?id=5`, `POST /user/5/updateEmail`. Give the method, URL and success status for each.

<details><summary>Solution</summary>

`GET /users` (200); `POST /users` (201 with `Location`); `DELETE /users/5` (204); `PATCH /users/5` with `{"email": "..."}` (200), or `PUT` if the whole user is sent. The old `GET .../deleteUser` was dangerous: prefetchers and crawlers send GETs and would delete users.
</details>

### Exercise 2 — pick the style (easy)

Pick REST, gRPC, GraphQL, SSE, WebSocket or webhook, with one sentence of reasoning, for: (a) a live "export is 60% done" bar; (b) a collaborative whiteboard; (c) two internal services exchanging 20,000 small calls per second; (d) a payment provider telling you a charge succeeded; (e) a public API for weather data.

<details><summary>Solution</summary>

(a) **SSE**: one-way server push, reconnects itself. (b) **WebSocket**: both sides send small messages constantly. (c) **gRPC**: compact binary on a multiplexed HTTP/2 connection. (d) **Webhook**: the provider calls you, no polling. (e) **REST** (JSON over HTTP, cacheable, usable from `curl`), documented with OpenAPI.
</details>

### Exercise 3 — pagination bug (medium)

A client pages through `GET /events?limit=100&offset=N` ordered by `created_at` while new events keep arriving at the front. Users report duplicated rows and, after a delete, missing rows. Explain why and fix it.

<details><summary>Solution</summary>

Offsets count positions, and the positions shift when rows are inserted or removed before the current page: an insert pushes the last row of page 1 onto page 2 (a duplicate), a delete pulls a row back past the offset (a gap). Use **cursor pagination** keyed on a stable, unique ordering such as `(created_at, id)`: return `next_cursor` encoding the last pair and query `WHERE (created_at, id) < (:c, :i) ORDER BY created_at DESC, id DESC LIMIT 100`. Bonus: the query is index-backed and fast at any depth.
</details>

### Exercise 4 — protobuf evolution (medium)

`message User { int64 id = 1; string name = 2; string phone = 3; }`. The team wants to remove `phone` and later add `email`. What do they do, and what must they not do?

<details><summary>Solution</summary>

Stop using `phone`, delete it from the message, and **reserve** its number and name: `reserved 3; reserved "phone";`. Add `string email = 4;` with a **new** number. They must not reuse number 3 for `email` (old clients that still send `phone` would be read as an email) nor change the type of an existing number. Old readers ignore the unknown field 4, new readers see no field 3: both directions stay compatible.
</details>

### Exercise 5 — scale the chat (hard)

A chat service uses WebSockets. With one server it works. You add a second server behind a load balancer and users report that some messages never arrive. Why, and how do you fix it? Name two other operational concerns.

<details><summary>Solution</summary>

Each connection lives on one server, so a message from user A (on server 1) to user B (on server 2) has no path: server 1 does not hold B's socket. Fix: a **shared pub/sub backbone** (Redis pub/sub, Kafka, NATS): each server subscribes to channels for its connected users; to deliver a message, publish it and the server holding the target socket pushes it. Other concerns: the load balancer must allow long-lived connections and idle timeouts longer than your heartbeat interval; deploys must **drain** connections and clients must **reconnect with backoff and jitter** (otherwise a restart causes a thundering herd); also per-server file-descriptor and memory limits, and authenticating each connection.
</details>

### Exercise 6 — design a webhook receiver (hard)

You receive `order.paid` webhooks that fulfil orders. The provider retries for 24 hours if it does not get a `2xx`. Describe the handler so that the customer is never shipped twice and no events are lost, including what happens if your database is down for an hour.

<details><summary>Solution</summary>

(1) Read the **raw body**, verify the HMAC signature and the timestamp; reject with `401` or `400` if invalid. (2) Insert the event into a durable **inbox table or queue** with a **unique constraint on the event ID**; if the insert hits the constraint, it is a duplicate, so return `200` without doing anything. (3) Return `200` immediately. (4) A worker takes events from the inbox and fulfils the order idempotently (check the order's state first, or use the event ID as the idempotency key towards the shipping system). If the database is down, the insert fails and the handler returns `5xx`, so the provider's retry policy redelivers the event later; after recovery, reconcile with the provider's "list events" API for the outage window to catch anything beyond the retry period.
</details>

## Recap

- An **API** is a contract; the style should match the problem: **REST** for public resource APIs, **gRPC** between services, **GraphQL** for flexible client-driven reads, **SSE** and **WebSockets** for push, **webhooks** for event callbacks.
- **REST**: nouns in URLs, HTTP methods for verbs, correct status codes, stateless requests, cursor pagination, versioning that never breaks clients, idempotency keys for `POST`.
- **gRPC**: protobuf schema, field numbers that never change meaning, HTTP/2 streams, four call types, deadlines; not directly usable from browsers.
- **GraphQL**: the client shapes the response; watch out for N+1 (use batching), cost limits, and weak HTTP caching.
- **WebSocket (RFC 6455)** starts as an HTTP `Upgrade` and becomes a two-way frame channel; it is stateful, so plan for heartbeats, reconnection, `Origin` checks and a pub/sub backbone to scale. **SSE** is the simpler option for server-to-client streams.
- **Webhooks** are at-least-once: verify signatures, acknowledge fast, deduplicate, and be able to replay.

## Go deeper

- [Roy Fielding — Architectural Styles and the Design of Network-based Software Architectures](https://ics.uci.edu/~fielding/pubs/dissertation/top.htm) — the dissertation that defined REST; chapter 5 is the relevant part.
- [RFC 6455 — The WebSocket Protocol](https://www.rfc-editor.org/rfc/rfc6455) — the opening handshake, framing and close codes.
- [gRPC — Introduction and core concepts](https://grpc.io/docs/what-is-grpc/core-concepts/) — service definitions, the four call types, deadlines and status codes.
- [Protocol Buffers — Encoding](https://protobuf.dev/programming-guides/encoding/) — exactly how field numbers, varints and wire types become bytes.
- [GraphQL — Learn](https://graphql.org/learn/) — the official introduction: schemas, queries, mutations, resolvers and best practices.
- [MDN Web Docs — Server-sent events](https://developer.mozilla.org/en-US/docs/Web/API/Server-sent_events/Using_server-sent_events) — the `EventSource` API and the event-stream format.
- [RFC 9457 — Problem Details for HTTP APIs](https://www.rfc-editor.org/rfc/rfc9457) — a standard JSON shape for API errors.

**Next:** [lesson 08 — Socket programming lab](08_socket_programming_lab.ipynb).
