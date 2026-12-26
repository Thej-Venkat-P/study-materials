# API design — contracts that survive retries, growth and change

**10 · System design › Fundamentals · Lesson 10** · ~90 min · Level: Core · Prerequisites: [APIs — REST, gRPC, GraphQL, WebSockets](../../02-core-cs/03-networking/07_apis_rest_grpc_graphql_websockets.md) and [HTTP](../../02-core-cs/03-networking/05_http.md) from the networking track; [lesson 09 — Message queues and streaming](09_message_queues_and_streaming.md) · updated: 2026-12-26

> **Assignment:** [SD-10 · A public booking API for car parks](../03-assignments/SD-10_api_design.md).

## What you'll learn

- Turn requirements into resources, states and endpoints, and choose field formats you won't regret.
- Design errors that a *program* can act on.
- Choose between **offset** and **cursor** pagination, with numbers, and write the query behind a cursor.
- Make a `POST` safe to repeat with an **idempotency key**, including the awkward cases.
- Expose work that takes minutes: **long-running operations** and **webhooks**.
- Change an API without breaking its users, and retire old versions.
- Choose between REST, gRPC and GraphQL, and name the security checks that matter most.

## Big picture

A wall socket is a good interface. Its shape is fixed, thousands of devices rely on it, and nobody needs to know which power station is behind it. The company can replace every cable in the street, but it can't change the distance between the holes.

An **API** (application programming interface) is such a socket between programs. The code behind it can be rewritten every year. The **contract** cannot: which URL, which fields, which errors, what happens on a repetition. The networking lesson explained the protocols. Here the question is: **what must the contract say so that clients stay correct when the network fails, the data grows and the product changes?**

Our example is *PrintBox*, the invented photo-print service of [lesson 09](09_message_queues_and_streaming.md). It opens its service to **500 partners**, web shops that sell prints under their own name. They create 200,000 orders per day, which is about 2 per second on average and 6 at peak. The largest partner already has **5 million orders**.

| What goes wrong | What the partner sees | The part of the contract that prevents it |
|---|---|---|
| the connection breaks after "create order" | is there an order or not? | idempotency keys (section 4) |
| the order list has 5 million rows | page 40,000 takes seconds, orders are missing | cursor pagination (section 3) |
| rendering takes minutes | timeouts | long-running operations, webhooks (sections 5 and 6) |
| we rename a field | the partner's shop stops | compatibility rules (section 7) |
| the partner changes the ID in the URL | sees another partner's customers | authorisation per object (section 9) |

## 1. Resources, states and fields

Start with what the client wants to do, not with your tables. A partner wants to upload photos, order prints, follow the order and cancel it. Draw the **states** of the central thing before you write URLs:

```mermaid
stateDiagram-v2
    [*] --> received
    received --> in_production: files rendered
    received --> failed: file unusable
    received --> cancelled: partner cancels
    in_production --> shipped: parcel handed over
    shipped --> delivered
    failed --> [*]
    cancelled --> [*]
    delivered --> [*]
```

*Reading the diagram:* every arrow is either a request of the partner (`cancels`) or an event inside PrintBox that the partner wants to hear about. There is no arrow from `in_production` to `cancelled`, so cancelling then is a defined error, not a surprise.

| Request | Meaning | Success |
|---|---|---|
| `POST /v1/orders` | create an order | `201` with the order and a `Location` header |
| `GET /v1/orders/{id}` | read one | `200` |
| `GET /v1/orders?status=shipped&limit=100` | list | `200` with a page |
| `PATCH /v1/orders/{id}` | change the address before production | `200` |
| `POST /v1/orders/{id}/cancellation` | an action with rules of its own | `200`, or `409` if it is too late |

The last line is a useful trick. "Cancel" is not a normal update: it checks a state and may trigger a refund. Modelling the action as something you create keeps the URL a noun and gives the action its own answer.

**Field formats** are the decisions that are hardest to change later:

| Field | Choose | Why |
|---|---|---|
| ID | an opaque string, `"ord_7k2mQ"` | you can change how IDs are generated; the prefix helps in support cases; counting numbers would reveal how many orders you have |
| money | an integer in the smallest unit plus a currency, `{"amount": 1299, "currency": "EUR"}` | binary floating point can't store 12.99 exactly, and 1299 of *what*? |
| time | RFC 3339 with a zone, `"2026-12-26T09:30:00Z"` | no guessing about time zones |
| status | a string, documented as "more values may be added" | a client with a default branch survives a new state |
| lists | an object with a list inside, `{"data": [...], "next_cursor": ...}` | a bare list has no place for extra information later |

**Two people edit the same order.** Partner staff A and B both read the order, both change it, and the second write silently wipes out the first. The remedy is **optimistic concurrency**: the server sends a version with the read (`ETag: "v7"`), and the client sends it back with the change (`If-Match: "v7"`). If the order is at version 8 by now, the answer is `412 Precondition Failed`, and the client reads again. For important resources, demand the header and answer `428 Precondition Required` without it.

## 2. Errors that a program can act on

The reader of an error is usually code. It has to decide one thing: **repeat, correct, or give up?** So an error needs a correct status code, a **stable code** for the exact reason, and a text for the human who debugs at night. The standard format is **problem details** ([RFC 9457](https://www.rfc-editor.org/rfc/rfc9457.html)):

```json
{
  "type": "https://developer.example.com/errors/address-incomplete",
  "title": "The delivery address is incomplete",
  "status": 422,
  "code": "address_incomplete",
  "errors": [{"field": "delivery_address.postcode", "message": "is required"}],
  "request_id": "req_51Hc9"
}
```

`type`, `title` and `status` come from the standard; `code`, `errors` and `request_id` are our own additions, which the standard allows. The request ID leads support directly to the right log lines.

| Status | Meaning here | Should the client repeat? |
|---|---|---|
| `400`, `422` | the request is wrong | no, correct it first |
| `401`, `403` | not logged in, not allowed | no (after `401`: get a new token) |
| `404` | doesn't exist, **or belongs to somebody else** | no |
| `409` | conflicts with the current state | only after reading the state again |
| `429` | too many requests | yes, after the `Retry-After` time ([lesson 11 — rate limiting](11_rate_limiting.md)) |
| `500`, `502`, `503`, `504` | our fault, perhaps temporary | yes, with growing pauses, **if repeating is safe** (section 4) |

Report **all** validation errors at once, not one per attempt. Never put stack traces or database messages into the answer. And never return `200` with an error inside: every proxy, log and dashboard would count it as a success.

## 3. Pagination and filtering

A list without a limit works in the demo and falls over in production. There are two ways to cut it into pages.

**Offset pagination** says "skip 4,000,000 rows, give me 100": `?limit=100&offset=4000000`. It is easy to build and can jump to page 7. It has two problems.

1. **Cost.** The database can't jump to row 4,000,000. It walks over the 4,000,000 index entries before it, and throws them away. If it walks a million entries per second (an assumption), this page takes 4 seconds, and the first page less than a millisecond. A partner that downloads all 5 million orders in 50,000 pages makes the database walk over **125 billion** entries, about 35 hours of work. With a cursor it is 5 million entries.
2. **Shifting rows.** The list is sorted newest first. While the client reads page 1, three new orders arrive at the top. Everything moves down by three, and page 2 repeats the last three orders of page 1. If rows are deleted instead, some orders are never shown, and nobody notices.

**Cursor pagination** (also called keyset pagination) says "give me 100 after *this* one". The answer contains a cursor, and the client sends it back unchanged.

```sql
-- the client's cursor contains the last row it saw: ('2026-12-01T10:00:02Z', 'ord_7k2mQ')
SELECT id, created_at, status, total
FROM   orders
WHERE  partner_id = 42
  AND  (created_at, id) < ('2026-12-01T10:00:02Z', 'ord_7k2mQ')
ORDER  BY created_at DESC, id DESC
LIMIT  101;                       -- one more than asked: is there a next page?
-- index: (partner_id, created_at, id)
```

The database jumps through the index to the position and reads 101 entries, on page 1 as on page 40,000. Three details matter:

- **The sort order must be unique.** Two orders can have the same `created_at`. Without `id` as a tie-breaker, orders at the page border get lost.
- **The cursor is opaque.** Encode position and filters as one string (Base64, possibly signed), so that clients don't build their own and you can change the inside later.
- **What it can't do:** jump to page 7, and show an exact total. `COUNT(*)` over 5 million rows is expensive too, so offer `has_more` or an estimate.

| | Offset | Cursor |
|---|---|---|
| Deep pages | slower with every page | constant |
| Rows inserted meanwhile | duplicates or gaps | stable |
| Jump to page N | yes | no |
| Good for | small lists, admin tables | public APIs, feeds, exports |

**Filtering and sorting.** Offer a fixed list of filters, each supported by an index (`status`, `created_after`). "Filter by any field" is a promise to run any query a stranger invents. Cap `limit` on the server, say at 100. If a search needs a large structured body, HTTP now has a method for it: **`QUERY`**, a safe and idempotent request with a body, standardised in June 2026 as [RFC 10008](https://www.rfc-editor.org/rfc/rfc10008). As of December 2026, check that your proxies and libraries support it; `POST /v1/orders/search` is the traditional alternative.

## 4. Idempotency keys: safe repetition

The partner sends `POST /v1/orders`, and the connection breaks before the answer arrives. Did the order get through? The client can't know. If it doesn't repeat, an order may be missing. If it does, the customer may get two photo books and two bills.

The solution: the **client** creates a random key for each *intention*, "this one order", and sends the same key with every attempt. The server remembers what it did for this key.

```mermaid
sequenceDiagram
    participant C as Partner
    participant A as API
    participant DB as Database
    C->>A: POST /orders, key K1
    A->>DB: save order + K1 + response
    A--xC: 201, answer is lost
    Note over C: timeout, repeat
    C->>A: POST /orders, key K1
    A->>DB: K1 already there
    A->>C: 201, the stored response
```

*Reading the diagram:* the second request creates nothing. The partner gets the same answer, with the same order ID, as if the network had never failed.

A complete design answers these questions:

- **What does the key belong to?** To the account: `UNIQUE (partner_id, key)`. Otherwise two partners could collide, or one could read the other's stored response.
- **Same key, different content?** A bug in the client. Store a hash of the request and answer `422` if it differs.
- **The first attempt is still running?** The unique constraint lets only one request insert the key. The second finds it with the state "in progress" and gets `409`, then tries again a little later.
- **What is atomic?** The key, the order and the stored response belong in **one database transaction**. If the key is stored first and the server crashes before the order exists, the key blocks the order. If the order is stored first, a repetition creates a second one.
- **And calls to other systems?** A database transaction can't include the card payment. Pass a key derived from your own on to the payment provider, and save after each external step how far you got, so that a repetition continues there.
- **How long?** Longer than any client keeps trying. Stripe, for example, may remove the keys of its v1 API [after 24 hours](https://docs.stripe.com/api/idempotent_requests). For PrintBox, 30 days × 200,000 orders × 2 KB = 12 GB. Affordable.
- **What about failures?** Don't store a `503` as the final result, or every repetition gets it back. Store results that came from finished work. (Products differ: Stripe's v1 API does replay stored `500` answers. Document your choice.)

The header is called `Idempotency-Key` in many APIs. The [IETF document for it](https://datatracker.ietf.org/doc/draft-ietf-httpapi-idempotency-key-header/) is still a draft as of December 2026; the codes `409` and `422` above follow it.

`GET`, `PUT` and `DELETE` are idempotent by definition and need no key. Alternatively, let the client choose the ID: `PUT /v1/orders/{client_order_id}`. That makes creation idempotent without any extra table, if you can live with IDs that you did not generate.

## 5. Long-running operations

An export of all orders takes ten minutes. No request should stay open that long: proxies cut it off (60 seconds is a common default), and after a break the client would start again from zero. So split it into **start** and **ask**:

```mermaid
sequenceDiagram
    participant C as Partner
    participant A as API
    participant Q as Queue
    participant W as Worker
    C->>A: POST /exports with a key
    A->>Q: job exp_31
    A->>C: 202, Location /exports/exp_31
    Q->>W: job exp_31
    C->>A: GET /exports/exp_31
    A->>C: 200 running, Retry-After 30
    W->>A: result stored
    C->>A: GET /exports/exp_31
    A->>C: 200 succeeded, download link
```

*Reading the diagram:* `202 Accepted` means "I have written this down", not "it is done". The operation is a resource of its own with a state (`running`, `succeeded`, `failed`), an error in the format of section 2, and perhaps progress and a way to cancel it. `Retry-After` tells the client when to ask again, otherwise it will ask every 100 ms.

If the operation **fails**, the `GET` still answers `200`, because *reading the state* succeeded, and the body says `failed`.

## 6. Webhooks: calling the client back

Asking again and again is wasteful when an order takes two days. With a **webhook**, PrintBox sends an HTTP request to the partner when something happens. The networking lesson showed the receiving side. Offering webhooks is more work, because now *you* are the client of 500 servers of very different quality.

```mermaid
flowchart TD
    O["Order changes state"] --> X["Outbox in the same transaction"]
    X --> K["Event stream"]
    K --> D["Dispatcher"]
    D --> Q1["Queue for partner 1"]
    D --> Q2["Queue for partner 2"]
    Q1 --> S1["Send, signed"]
    Q2 --> S2["Send, signed"]
    S1 -->|"2xx"| OK["Done"]
    S2 -->|"error or timeout"| R["Retry later, up to 3 days"]
    R --> Q2
```

The design decisions behind it:

- **One queue per partner**, so that a server that answers after 30 seconds delays only its own events. 5 events per order make 10 events/s on average.
- **At-least-once.** Each event has an ID, and the partner ignores IDs it has already processed. The order isn't guaranteed either, so send a version or a time. (Why: [lesson 09](09_message_queues_and_streaming.md).)
- **Retries** with growing pauses over days, then disable the endpoint and tell the partner by e-mail. [Stripe](https://docs.stripe.com/webhooks) tries for up to three days, as of December 2026.
- **A way to catch up:** `GET /v1/events?after=evt_812` lists the events of the last 30 days. After a long outage the partner uses this list instead of trusting that every webhook arrived.
- **Small or complete content?** The whole order in the event saves a request, but it can be outdated on arrival and spreads personal data. Only the ID means one more `GET`, and it is always current.
- **Protect yourself.** The partner chooses the URL, so an attacker could enter an address *inside your network*. This attack is called server-side request forgery (SSRF). Allow only HTTPS, reject private addresses **after** resolving the name, don't follow redirects, and send from a separate network.

**Signatures.** Anyone can send a `POST` to the partner's URL. With a shared secret, an HMAC (a checksum that only holders of the secret can compute) proves who sent the content and that it is unchanged:

```python
import hashlib, hmac

def sign(secret, event_id, timestamp, body):
    message = f"{event_id}.{timestamp}.".encode() + body
    return hmac.new(secret, message, hashlib.sha256).hexdigest()

def verify(secret, event_id, timestamp, body, signature, now, tolerance=300):
    if abs(now - timestamp) > tolerance:
        return False                                  # older than 5 minutes: maybe a replay
    expected = sign(secret, event_id, timestamp, body)
    return hmac.compare_digest(expected, signature)   # comparison in constant time
```

The **timestamp is part of the signed text**, so an attacker who recorded a request can't send it again tomorrow with a new time. The receiver must check the **raw bytes**: parsing the JSON and writing it again can change spaces, and the signature no longer matches. Allow two valid secrets at the same time, so that a partner can change the secret without a gap. The [Standard Webhooks](https://github.com/standard-webhooks/standard-webhooks/blob/main/spec/standard-webhooks.md) specification defines headers and a signature scheme of this kind; use it instead of inventing your own.

## 7. Changing an API without breaking it

| Safe (compatible) | Breaking |
|---|---|
| add an endpoint | remove or rename a field or endpoint |
| add an **optional** request field | make an optional field required |
| add a response field | change a type (`5521` → `"5521"`) or a unit |
| add an enum value, *if* you announced that this can happen | change the meaning of a value, a default or the sort order |
| relax a validation | tighten a validation |

This only works if clients cooperate: they **ignore unknown fields** and have a default case for unknown status values. Write that rule into the documentation on day one.

Because most changes can be additions, a new version should be rare. The pattern is **expand, migrate, contract**: add the new field next to the old one, move all users, then remove the old one. A price given as `12.99` stays, and `{"amount": 1299, "currency": "EUR"}` appears next to it.

When a break is unavoidable, there are two common ways:

- **A version in the path** (`/v2/orders`). Visible in every log, easy to route and to test in a browser. It suits large, rare changes.
- **A dated version per account.** [Stripe describes](https://stripe.com/blog/api-versioning) how each account is pinned to the version of its first request, and small modules translate the current answer back to older formats. Users get many small steps, and the provider carries the translation layer.

Behind both, run **one** implementation with thin translations at the edge, not two copies of the business logic.

**Retiring a version** is a project, not a deployment. Log version and partner for each request, so you know who still uses it. Announce the date. Send the `Deprecation` header ([RFC 9745](https://www.rfc-editor.org/rfc/rfc9745.html), "don't build on this any more") and the `Sunset` header ([RFC 8594](https://www.rfc-editor.org/rfc/rfc8594.html), "will stop working at this time"). Few people look at headers, so write to the partners too.

## 8. REST, gRPC or GraphQL?

The networking lesson compares the three in detail. In a design, decide by **who the clients are**:

| Clients | Choice | Reason |
|---|---|---|
| strangers: partners, customers | REST with JSON and an OpenAPI description | works from every language and from the command line, caches and gateways understand it |
| your own services | gRPC | generated clients, strict types, deadlines and streaming; you control both sides |
| your own web and mobile apps with many different screens | GraphQL, or one small backend per app | each screen fetches exactly its data; you pay with query-cost limits and harder caching |

A mixture is normal: PrintBox offers REST to partners and uses gRPC inside. But don't expose the internal methods one to one: internal interfaces change weekly, and public ones must not.

## 9. Security in the contract

Authentication, OAuth and encryption belong to [lesson 14](14_security_fundamentals.md) — security fundamentals. Four points belong to the design of every endpoint. They cover several entries of the [OWASP API Security Top 10](https://owasp.org/API-Security/editions/2023/en/0x11-t10/) (edition 2023, the current one as of December 2026):

1. **Check the owner of every object.** This is number one on the list, *broken object level authorization*. A valid API key for partner 42 must not open the order of partner 43. The safest form is a query that can't forget it: `WHERE id = ? AND partner_id = ?`. Answer `404`, not `403`, so that nobody learns which IDs exist.
2. **Accept and return only listed fields.** If the code copies the whole request body into the database row, someone will send `"price": 0` or `"is_admin": true`.
3. **Limit everything:** page size, body size, number of items, requests per key ([lesson 11](11_rate_limiting.md)), time per request.
4. **Keep secrets and personal data out of URLs**, because URLs end up in logs. Give keys few rights (`orders:read`), an expiry date and a way to rotate them.

## Visualize it

What happens to one `POST /v1/orders` on its way in, and where each part of the contract is checked:

```mermaid
flowchart TD
    A["POST /v1/orders"] --> B{"Key valid?"}
    B -->|"no"| E1["401"]
    B -->|"yes"| C{"Below the rate limit?"}
    C -->|"no"| E2["429 + Retry-After"]
    C -->|"yes"| D{"Body valid?"}
    D -->|"no"| E3["422 + all errors"]
    D -->|"yes"| F{"Idempotency key known?"}
    F -->|"finished"| S["stored response"]
    F -->|"in progress"| E4["409"]
    F -->|"new"| G["One transaction:<br/>order, key, response, outbox"]
    G --> H["201 + Location"]
```

*Reading the diagram:* the cheap checks come first, and nothing is written before the last box. That box contains the outbox row from [lesson 09](09_message_queues_and_streaming.md): from it follow the rendering job and, later, the webhook. One request, one transaction, and everything else can be repeated.

## Common mistakes

- **The tables become the API.** Renaming a column then breaks partners. Design the resource, and map it to the tables.
- **Money as a floating-point number, times without a zone, numeric IDs.** Each is a breaking change later.
- **Offset pagination in a public API,** or a cursor without a unique tie-breaker.
- **Treating idempotency as a cache.** "Look into Redis, then create the order" has a gap in which two requests both find nothing. A unique constraint has none.
- **A new idempotency key for every attempt.** Then the key protects nothing. The client creates it once and reuses it.
- **Webhooks without signature, event ID or a way to catch up.** The first outage at a partner becomes days of manual repair.
- **`/v2` as a habit.** Every version needs years of maintenance. Add first, break last.
- **Checking the login but not the ownership.** Number one on OWASP's API list, and no firewall sees it.

## Interview corner

**Q1. A client's `POST /orders` timed out. How do you prevent a double order?**

<details><summary>Answer</summary>

With an idempotency key that the client creates once per order and sends with every attempt. The server stores the key per account under a unique constraint, in the same transaction as the order and the response. A repetition returns the stored response; the same key with other content gets `422`; a request that arrives while the first is running gets `409`. For external steps such as the payment, I pass a derived key on. I keep keys longer than clients retry, at least a day.
</details>

**Q2. Offset or cursor pagination?**

<details><summary>Answer</summary>

Cursor for anything large, changing or public: the cost per page is constant because the database seeks to the position in the index, and inserts don't shift rows between pages. The sort order needs a unique tie-breaker such as the ID, and the cursor should be opaque. Offset is fine for small admin lists, where jumping to a page is useful. I'd mention that cursors give no page numbers and no exact total.
</details>

**Q3. How do you version a public API?**

<details><summary>Answer</summary>

First by avoiding new versions: only additions, clients ignore unknown fields. For real breaks, either a version in the path or a dated version pinned per account. Internally one implementation with translation at the edge. To retire a version I need usage per client, an announced date, `Deprecation` and `Sunset` headers, direct contact, and perhaps short test interruptions.
</details>

**Q4. An operation takes five minutes. What does the API look like?**

<details><summary>Answer</summary>

`POST` returns `202` with the URL of an operation resource. The client polls it, guided by `Retry-After`, or receives a webhook. The operation has a state, a result or a structured error, and an expiry time. The `POST` takes an idempotency key, so a repeated start doesn't run the work twice. The state is stored in a database, not in the memory of one server, because the next poll may reach another one.
</details>

**Q5. How does the receiver know that a webhook is genuine, and what else must it do?**

<details><summary>Answer</summary>

It computes an HMAC over the ID, the timestamp and the raw body with the shared secret, compares in constant time, and rejects old timestamps. Then it stores the event, answers `2xx` at once and works asynchronously, ignores event IDs it has seen, and uses versions instead of the arrival order. For completeness it regularly compares with the provider's API.
</details>

## Exercises

### Exercise 1 — repair the API (easy)

A colleague proposes `GET /api/deletePhoto?id=17` and `POST /api/getAlbums` with the body `{"user": 5}`. An album looks like `{"id": 17, "price": 9.99, "created": "03/04/2026"}`. An error looks like `200 {"ok": false}`. List the problems and write the corrected version.

<details><summary>Solution</summary>

- A `GET` that deletes: crawlers, link previews and retries would delete photos. → `DELETE /v1/photos/{id}` → `204`.
- A read through `POST`: no caching, and it is not marked as safe to repeat. → `GET /v1/albums?limit=50&cursor=…`.
- The user ID in the body: a client could ask for user 6. → The user comes from the token.
- `price` is a decimal number without a currency → `{"amount": 999, "currency": "EUR"}`.
- `03/04/2026` is March or April, depending on the reader, and has no zone → `"2026-04-03T08:15:00Z"`.
- `200` with an error → a correct status code and a problem-details body with a stable `code`.
</details>

### Exercise 2 — how expensive is an offset? (easy)

A log API has 12 million rows and pages of 200. The database walks 1 million index entries per second. How long does the page with offset 10,000,000 take? How many entries does a full download by offset walk over, and how many with a cursor?

<details><summary>Solution</summary>

- One page: 10,000,200 entries ≈ **10 seconds**.
- Full download: 12,000,000 ÷ 200 = 60,000 pages. The offsets are 0, 200, 400, … and on average about 6 million, so 60,000 × 6 million ≈ **360 billion** entries, about 100 hours.
- With a cursor: **12 million** entries, 12 seconds of walking plus the transfer.
- For full downloads even that is 60,000 requests. An export operation that produces one file is kinder to both sides.
</details>

### Exercise 3 — break it or not? (medium)

Which of these changes break existing clients, and what would you do instead? (a) A new response field `gift_wrap`. (b) `phone` becomes required when creating an order. (c) The status `shipped` is split into `handed_over` and `in_transit`. (d) The default page size changes from 50 to 20. (e) An error that was `400` becomes `422`.

<details><summary>Solution</summary>

- **(a)** Safe, if clients ignore unknown fields.
- **(b)** Breaking: requests that worked now fail. Keep it optional; require it only in a new version, or only for the delivery type that needs it.
- **(c)** Breaking: clients that wait for `shipped` wait forever. Keep `status: "shipped"` and add a second field, `shipping_detail: "in_transit"`.
- **(d)** Risky. A correct client follows the cursor and notices nothing. A careless one reads only the first page and now silently misses 30 rows. Treat it as breaking.
- **(e)** Breaking for clients that test for `400`. Clients should look at the class (4xx) and at your `code`, but you can't rely on it. Leave it for the next version.
</details>

### Exercise 4 — idempotency under fire (hard)

PrintBox creates an order in three steps: (1) insert the order, (2) charge the partner's account at an external provider, (3) mark the order as paid. The server can crash after any step. Design the handling of the idempotency key so that a repetition never charges twice and never loses the order.

<details><summary>Solution</summary>

Save the progress together with the key, and make each step repeatable.

1. **Transaction A:** insert the key (`UNIQUE (partner_id, key)`), the hash of the request, the order with the status `pending_payment`, and `step = order_created`. If the insert fails because the key exists, read the row and continue below.
2. **External call:** charge with the provider's own idempotency key, derived from the **order ID**, for example `charge-ord_7k2mQ`. A repetition after a crash gives the provider the same key, so there is only one charge.
3. **Transaction B:** order → `paid`, store the response, `step = finished`, and insert the outbox row.

| Crash after | What the repetition finds | What it does |
|---|---|---|
| nothing committed | no key | starts from the beginning |
| transaction A | `order_created` | repeats step 2 with the same provider key, then B |
| the charge | `order_created` | the same: the provider returns the first charge, then B |
| transaction B | `finished` | returns the stored response |

- **Two attempts at once:** the running attempt holds a lease (`locked_until = now + 60 s`). Others get `409`. After a crash the lease runs out, and the next attempt may take over.
- **The client never comes back:** a background job looks for rows that have been in `order_created` for more than a few minutes and finishes them. Otherwise there are charges without a paid order.
- **The provider's keys expire too.** If they last 24 hours, the background job must be done well before that; afterwards it has to *ask* the provider for the charge before repeating it.
</details>

## Recap

- Design states and resources from the client's view. IDs, money, times and lists need their final format on day one.
- An error tells a program whether to repeat, correct or give up.
- Cursor pagination has constant cost and stable pages; it needs a unique sort order.
- An idempotency key belongs in the same transaction as the effect, and travels on to external systems.
- Long work: `202` plus an operation resource, plus a signed webhook that may arrive twice.
- Add instead of change. Retire old versions with usage data, dates and personal contact.
- On every request, check whether the object belongs to the caller.

## Go deeper

- [Google API Improvement Proposals](https://google.aip.dev/) — short, reasoned rules for resources, pagination, long-running operations and compatibility.
- [Implementing Stripe-like Idempotency Keys in Postgres (Brandur Leach)](https://brandur.org/idempotency-keys) — section 4 and exercise 4 as complete code, with recovery points.
- [Making retries safe with idempotent APIs (Amazon Builders' Library)](https://aws.amazon.com/builders-library/making-retries-safe-with-idempotent-APIs/) — the same idea from the view of a cloud provider, with the hard questions about late retries.
- [APIs as infrastructure: future-proofing Stripe with versioning](https://stripe.com/blog/api-versioning) — how dated versions work inside.
- [Use The Index, Luke — paging through results](https://use-the-index-luke.com/no-offset) — why offsets are slow, with execution plans.
- [OWASP API Security Top 10 (2023)](https://owasp.org/API-Security/editions/2023/en/0x11-t10/) — ten typical API holes, each with an attack example and a remedy.

**Next:** [lesson 11 — Rate limiting](11_rate_limiting.md).
