# Rate limiting — keeping one client from spoiling it for all

**10 · System design › Fundamentals · Lesson 11** · ~75 min · Level: Core · Prerequisites: [lesson 10 — API design](10_api_design.md); [lesson 04 — Caching](04_caching.md) (Redis basics) · updated: 2026-12-26

> **Companion lab:** [`11_rate_limiting_lab.ipynb`](11_rate_limiting_lab.ipynb) — four algorithms under the same bursty traffic, the boundary problem made visible, the error of the sliding window counter, and a leaking distributed limiter.
> **Assignment:** [SD-11 · Fair limits for a weather-data API](../03-assignments/SD-11_rate_limiting.md).

## What you'll learn

- Say what a limit protects, and tell **rate limits**, **concurrency limits**, **quotas** and **load shedding** apart.
- Explain token bucket, leaky bucket, fixed window, sliding log and sliding window counter, with their burst behaviour and memory.
- Choose an algorithm and concrete numbers for rate and burst.
- Decide **whom** to count and **where** to check.
- Build a limiter for many servers with Redis, and explain why the check must be **atomic**.
- Answer a refused request so that well-behaved clients recover on their own.

## Big picture

At a buffet, one guest with a very large plate can empty the tray while forty others wait. The kitchen is not too small. It just has no rule. "Two pieces each, then queue again" costs nothing and makes the evening work for everybody.

*PrintBox*, the invented photo-print service of the last two lessons, has 500 partners using its API. Together they send about 800 requests per second at peak, and four servers can handle 4 × 1,000 = 4,000. Then one partner deploys a broken synchronisation job. It asks for the same order list in an endless loop, 5,000 times per second. Within a minute the API is slow for all 500 partners, although 499 of them did nothing wrong.

A **rate limiter** decides for each request whether it may pass *now*, based on how much this client has sent recently. With a limit of 20 requests per second per partner, the broken job gets its 20 per second, everything above is refused in well under a millisecond of work, and the other partners notice nothing.

| Goal | Example |
|---|---|
| **Protection** of capacity | the endless loop above |
| **Fairness** between clients | a big partner must not push out small ones |
| **Security** | 5 login attempts per minute make guessing passwords slow |
| **Cost** | an SMS costs money; an attacker must not send 100,000 |
| **Product** | the free plan has 1,000 calls per day |

A limit has a price too: legitimate requests are refused, usually at your most active customers. A limit that is wrong is an outage that you built yourself.

## 1. Four kinds of limits

| Kind | Question | Example | Protects against |
|---|---|---|---|
| **Rate limit** | how many per time? | 20 per second per partner | loops, scrapers, bursts |
| **Concurrency limit** | how many *at the same time*? | 5 running exports per partner | few but slow requests that hold all connections |
| **Quota** | how many per long period? | 100,000 per month | it is a product rule and is billed, so it must be stored durably |
| **Load shedding** | is the *whole system* too full? | above 90 % load, refuse unimportant requests | overload in which every single client is within its limit |

The last line matters. 500 partners × 20 per second = 10,000 per second, far more than the 4,000 that PrintBox can handle. Such **oversubscription** is normal, because partners are not all at their limit at once. But then limits per client can't prevent a total overload, and you need load shedding as well ([lesson 12 — resilience patterns](12_resilience_patterns.md)). [Stripe's article](https://stripe.com/blog/rate-limiters) describes this combination: two limiters per user, for rate and concurrency, and two load shedders for the whole fleet.

The rest of this lesson is about rate limits.

## 2. Token bucket and leaky bucket

### Token bucket

Imagine a bucket that holds up to 100 tokens. 20 new tokens drop in every second, and what doesn't fit is lost. Each request takes one token. No token, no request.

```mermaid
flowchart TD
    A["Request arrives"] --> B["Add tokens for the time<br/>since the last request<br/>at most up to the capacity"]
    B --> C{"At least 1 token?"}
    C -->|"yes"| D["Take 1 token, let it pass"]
    C -->|"no"| E["429, retry after<br/>missing tokens / rate"]
```

*Reading the diagram:* there is no timer that fills buckets. The refill is **calculated** when a request arrives: `tokens = min(capacity, tokens + elapsed × rate)`. So a client costs two numbers (tokens, time of the last update), and nothing at all while it is idle.

The two parameters have separate jobs:

- the **rate** (20 per second) is the long-term average;
- the **capacity** (100) is the largest **burst**, the number of requests that may come at once after a quiet phase.

In any span of `T` seconds at most `capacity + rate × T` requests pass. For PrintBox: 100 + 20 × 10 = 300 in ten seconds, 1,300 in a minute. If you promise "1,200 per minute" and use this bucket, up to 1,300 are possible in one particular minute. That is harmless, but you should know it.

Real clients are bursty: a web page opens and sends 15 requests at once, a job starts every hour. The token bucket allows that and still holds the average, which makes it the most common choice for APIs. [Stripe](https://stripe.com/blog/rate-limiters) and [Amazon API Gateway](https://docs.aws.amazon.com/apigateway/latest/developerguide/api-gateway-request-throttling.html) use it.

### Leaky bucket

The leaky bucket looks at it the other way round. Requests pour **in** at the top, and the bucket leaks at a constant rate. Two different things go by this name, and mixing them up is a common interview trap:

- **As a queue:** requests wait in the bucket and leave at exactly 20 per second. A full bucket refuses new ones. The output is perfectly **smooth**, and the price is **waiting time**: number 100 in the queue waits 5 seconds. Use it when the system *behind* needs an even flow, for example an old payment system that accepts 20 calls per second. NGINX's [`limit_req`](https://nginx.org/en/docs/http/ngx_http_limit_req_module.html) works this way: excess requests are delayed (unless you set `nodelay`), and beyond the configured burst they are refused.
- **As a meter:** nothing waits. A counter rises with each request and falls at a constant rate; if it would exceed the capacity, the request is refused. This is the token bucket seen from the other side (water in the bucket = missing tokens) and makes the same decisions.

A compact variant called **GCRA** (generic cell rate algorithm) stores a single number per client, the time at which the next request would be "on schedule". It also makes the same decisions as a token bucket.

## 3. Counting in windows

**Fixed window.** Cut time into pieces, say full minutes, and count per client and minute. A new minute starts at zero. One counter, one operation, easy to explain ("1,000 per hour, reset on the hour"). The weakness is the border: 100 requests at 11:59:59 and 100 more at 12:00:01 are both allowed, so **twice the limit** passes within two seconds. The [lab](11_rate_limiting_lab.ipynb) plots this.

**Sliding log.** Store the time of every accepted request, throw away what is older than a minute, and count the rest. Exact at any moment, but the memory grows with the limit: at 1,000 requests per minute and about 70 bytes per entry (an assumption), 100,000 active clients need 7 GB. Good for small limits such as "5 logins per minute".

**Sliding window counter.** A clever compromise. Keep only two counters, for the current and the previous minute, and assume that the previous minute's requests were spread evenly:

```text
estimate = previous × (1 − share of the current window that has passed) + current
```

[Cloudflare's example](https://blog.cloudflare.com/counting-things-a-lot-of-different-things/): a limit of 50 per minute, 42 requests in the previous minute, 18 in the current one, 15 seconds in. The estimate is 42 × 0.75 + 18 = **49.5**, so the next request is refused.

The estimate is wrong when the old requests were bunched at one end of their minute. In the lab, for clients that are constantly at their limit, about one decision in eight differs from the exact count. But the excess is small (typically 106 instead of 100), and most clients are never near the limit. On 400 million real requests, Cloudflare found **0.003 %** wrong decisions (2017).

| Algorithm | State per client | Bursts | Accuracy | Choose it when |
|---|---|---|---|---|
| **Token bucket** | 2 numbers | allowed up to the capacity | exact for its own rule | default for APIs |
| **Leaky bucket as a queue** | a queue | smoothed, with waiting time | exact | the system behind needs an even flow |
| **Fixed window** | 1 counter | up to 2 × limit at the border | rough | quotas per day or month; simple protection |
| **Sliding log** | 1 entry per request | never above the limit | exact | small limits, security |
| **Sliding window counter** | 2 counters | close to the limit | very good approximation | "N per minute" for very many clients |

**In an interview**, name two or three, compare them on bursts and memory, and choose. "Token bucket, because our partners send in bursts, and I can set the average and the burst separately" is a complete answer.

## 4. Choosing the numbers

1. **Measure first.** Look at the real rate per partner. Suppose the busiest normal partner peaks at 8 per second, with bursts of 40 when a page opens.
2. **Leave air.** Set the limit at two to three times the normal peak: 20 per second, capacity 100. A limit should stop accidents, not customers.
3. **Check the damage.** What can a client do *within* the limit? 20 cheap reads per second are nothing. 20 exports per second would kill the database.
4. **Weigh by cost.** Let expensive requests take more tokens: reading an order 1, a search 5, an export 50. Or give exports a concurrency limit of their own.
5. **Shadow mode.** Run the new limit for a week so that it only logs "would have refused". You'll find the partner whose nightly job you forgot.
6. **Make it configurable per client.** The day comes when a big partner needs 100 per second before Christmas, and that must not need a deployment.

## 5. Whom to count, and where to check

**The key** decides who shares a limit.

| Count per | Good | Problem |
|---|---|---|
| API key or account | fair, stable, hard to fake | only known after authentication |
| user | right for apps with login | a user can have several devices, usually fine |
| IP address | works before login | a company or a mobile network with thousands of people behind **one** IPv4 address (NAT) shares one limit; an attacker has many addresses |

For IPv6, count per **/64 network**, not per address, because a single connection usually gets 2⁶⁴ addresses and could use a new one for each request.

Often you combine them. For a login, count per IP address *and* per account: the first slows down one attacker who tries many accounts, the second slows down many machines that try one account. Don't lock the account completely, or anybody can lock out your users on purpose.

**The place.** The earlier a request is refused, the cheaper it is, but the less is known about it:

```mermaid
flowchart TD
    C["Clients"] --> E["Edge or CDN<br/>per IP, against floods"]
    E --> G["API gateway<br/>per partner, 20 per second"]
    G --> S["Order service<br/>per operation, by cost"]
    S --> D[("Database")]
    G -.->|"counters"| R[("Redis")]
```

*Reading the diagram:* the layers don't replace each other. The edge stops floods without knowing the partner. The gateway knows the partner and is the normal place for the limit. The service knows what an operation costs. And **internal** callers need limits too: the broken loop can just as well be a job of your own colleague.

A limiter in the **client** is a courtesy, not protection. You can't trust code that runs on somebody else's machine.

## 6. Many servers, one limit

PrintBox has four gateway servers, and requests are spread over them. If each counts for itself, a partner gets 4 × 20 = 80 per second. The options:

| Option | How | Good | Bad |
|---|---|---|---|
| **Divide** | each server allows 20 ÷ 4 = 5 per second | no shared state, no extra time | a partner whose connection stays on one server gets only 5; numbers change with every scaling step |
| **Route** | the load balancer sends one partner always to the same server | local counters are exact | uneven load, counters are lost when servers change |
| **Share** | all count in one Redis | exact, simple to understand | one round trip (about 0.5 ms) per request; a new dependency |
| **Local with synchronisation** | count locally and exchange sums every second | fast, survives a Redis failure | overshoot between two exchanges |

The usual answer is the **shared store**. The load is small: 4,000 requests per second are 4,000 operations, and a Redis node handles about 100,000 simple ones. For very high rates or several continents you move to the last row.

### Why the check must be atomic

The obvious code reads, decides and writes:

```mermaid
sequenceDiagram
    participant A as Server A
    participant R as Redis
    participant B as Server B
    A->>R: GET counter
    R->>A: 99
    B->>R: GET counter
    R->>B: 99
    Note over A,B: limit 100, both decide to let it pass
    A->>R: SET counter 100
    B->>R: SET counter 100
```

*Reading the diagram:* two requests passed, and the counter rose by one. This is a **race condition**: the decision was made on a value that was already outdated. In the lab, 500 requests in one second with a 2 ms round trip let 206 pass instead of 100. The check and the change must be **one step inside the store**.

**Fixed window with `INCR`.** `INCR` is atomic and returns the new value, so decide *from the result*. Non-run example, needs a Redis server:

```python
def allow(redis, partner_id, limit, now):
    key = f"rl:{partner_id}:{int(now // 60)}"      # a new key for each minute
    with redis.pipeline(transaction=True) as p:    # both commands or none
        p.incr(key)
        p.expire(key, 120)
        count, _ = p.execute()
    return count <= limit
```

Two traps are avoided here. If `INCR` and `EXPIRE` were sent separately, a crash in between would leave a key that never expires. And if the key did not contain the minute, that client would then stay blocked **forever**.

**Token bucket with a Lua script.** Redis runs a script without any other command in between, so "read, calculate, write" becomes one step. Non-run example:

```lua
-- KEYS[1] = bucket, ARGV = rate per second, capacity, cost
local rate, capacity, cost = tonumber(ARGV[1]), tonumber(ARGV[2]), tonumber(ARGV[3])
local time = redis.call('TIME')                          -- one clock for all servers
local now = tonumber(time[1]) + tonumber(time[2]) / 1e6
local bucket = redis.call('HMGET', KEYS[1], 'tokens', 'at')
local tokens = tonumber(bucket[1]) or capacity           -- unknown client: a full bucket
local at = tonumber(bucket[2]) or now
tokens = math.min(capacity, tokens + math.max(0, now - at) * rate)
local allowed = 0
if tokens >= cost then
  tokens, allowed = tokens - cost, 1
end
redis.call('HSET', KEYS[1], 'tokens', tokens, 'at', now)
redis.call('EXPIRE', KEYS[1], math.ceil(capacity / rate) + 1)
return {allowed, math.floor(tokens)}
```

Three details are worth mentioning in an interview. The time comes from Redis, because the clocks of the gateway servers differ. The key expires after the time that a bucket needs to become full, since a full bucket and no bucket mean the same, so memory holds only active clients. And the script uses one key, so it also works in a cluster, where keys are spread over several nodes.

**New in Redis 8.8** (May 2026): the command [`INCREX`](https://redis.io/docs/latest/commands/increx/) combines increment, upper bound and expiry. `INCREX rl:42 UBOUND 100 EX 60 ENX` adds 1 unless the value would exceed 100, sets the expiry only when the window starts, and returns the value and the applied increment; an increment of 0 means "refused". This is a window counter without a script. Here the window begins with the client's first request instead of on the full minute, but the border problem is the same.

### When the store is down

The limiter now sits in the path of every request, so decide in advance. **Fail open** (let everything pass) keeps the service available but unprotected. **Fail closed** (refuse everything) makes the limiter a single point of failure. For a public API, the usual choice is fail open, plus a rough local limit in each server as a safety net, a short timeout for the Redis call (a few milliseconds), and an alert. For login attempts or paid SMS, the local limit should be strict. [Case study 02 — rate limiter service](../02-case-studies/02_rate_limiter_service.md) designs this in full: rules, regions, latency budget.

## 7. Saying no politely

```
HTTP/1.1 429 Too Many Requests
Retry-After: 3
Content-Type: application/problem+json

{"title": "Rate limit exceeded", "status": 429, "code": "rate_limited",
 "detail": "20 requests per second allowed for partner 42"}
```

- **`429`** means "*you* are too fast". **`503`** means "*we* are overloaded". Clients and dashboards need the difference.
- **`Retry-After`** gives the waiting time in whole seconds, rounded **up**. For a token bucket it is (needed − available tokens) ÷ rate.
- **The remaining quota** helps clients to slow down *before* they are refused. Many APIs send their own headers, such as [GitHub's](https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api) `x-ratelimit-remaining`. The IETF is working on common ones, `RateLimit-Policy: "partner";q=100;w=5` and `RateLimit: "partner";a=0;w=3`. As of December 2026 this is [a draft](https://datatracker.ietf.org/doc/draft-ietf-httpapi-ratelimit-headers/), and the parameter names have changed between its versions, so don't build on them yet.

A good **client** does its part: it waits at least `Retry-After`, adds a random extra time so that a thousand clients don't return in the same second, limits the number of attempts, and paces its own loops. A client that repeats refused requests at once makes everything worse ([lesson 12](12_resilience_patterns.md)).

Refusing must be **cheap**. Do it before parsing the body or asking the database. And log refusals as counters per partner, not one line per request, or an attack fills your logs instead of your database.

## Visualize it

The whole life of a burst, with a capacity of 100 and a rate of 20 per second:

```mermaid
sequenceDiagram
    participant P as Partner 42
    participant G as Gateway
    participant R as Redis
    Note over R: bucket full, 100 tokens
    P->>G: 160 requests at once
    G->>R: 160 atomic checks
    R->>G: 100 allowed, 60 refused
    G->>P: 60 x 429, Retry-After 1
    Note over P: waits 3 to 4 s, random
    Note over R: refilled to 60 or more
    P->>G: the 60 requests again
    G->>R: 60 atomic checks
    R->>G: 60 allowed
```

*Reading the diagram:* `Retry-After: 1` is true for *one* request: after one second there are 20 tokens. A client that knows it has 60 requests to repeat should pace itself and send 20 per second. That is why a well-written client library has a limiter of its own.

The [lab](11_rate_limiting_lab.ipynb) shows the quantitative side: which requests pass under each algorithm, the doubled load at a window border, and the tokens in the bucket over time.

## Common mistakes

- **Only one number.** "100 per minute" says nothing about bursts. State the rate *and* the burst.
- **Read, then write.** Without an atomic step the limit leaks, and most under heavy load, exactly when it matters.
- **Counting per IP address for logged-in users.** A whole office behind one address is blocked by one colleague.
- **Treating limits per client as overload protection.** The sum of all limits is usually above your capacity. Add load shedding.
- **Counting all requests as equal.** Ten exports can hurt more than a thousand reads. Use costs or a concurrency limit.
- **No plan for a failed counter store.** Without a timeout on the check, a slow Redis makes the entire API slow.
- **Switching a new limit on without shadow mode.** Your best customer finds the mistake for you.
- **Counting money with the limiter.** Its counters may be lost or approximate. Bill from durable usage events.

## Interview corner

**Q1. Compare token bucket and fixed window.**

<details><summary>Answer</summary>

The fixed window needs one counter and is easy to explain, but it lets up to twice the limit through around a window border, and all clients start again at the same moment. The token bucket needs two numbers and separates the average (rate) from the burst (capacity), so at most capacity + rate × T requests pass in any T seconds. I'd use the bucket to protect an API, and the fixed window for daily or monthly quotas, where the border doesn't matter.
</details>

**Q2. How does the sliding window counter work, and how accurate is it?**

<details><summary>Answer</summary>

It keeps the counts of the current and the previous window and estimates the last full window as previous × remaining share + current. It assumes that the previous requests were evenly spread, so it is too strict when they came early and too generous when they came late. In practice the error is small: Cloudflare reported 0.003 % wrong decisions on 400 million requests. In exchange it needs two numbers per client instead of one entry per request.
</details>

**Q3. Ten gateway servers must enforce one limit per customer. How?**

<details><summary>Answer</summary>

A shared Redis with one atomic operation per request: `INCR` and deciding from its result for windows, or a Lua script for a token bucket. That costs about one round trip in the data centre, 0.5 ms. Reading and writing separately would be a race that lets extra requests pass. Dividing the limit by ten fails when connections are spread unevenly. For extreme rates or several regions I'd count locally and synchronise in the background, and accept some overshoot.
</details>

**Q4. Redis is down. What does your limiter do?**

<details><summary>Answer</summary>

A decision made in advance: usually fail open with a rough in-memory limit per server, because losing the limit for a few minutes is less bad than losing the API. The Redis call has a timeout of a few milliseconds and a circuit breaker, so a slow Redis doesn't slow down every request. For security-relevant actions, such as login or SMS, I keep a strict local limit. And an alert, because we are now unprotected.
</details>

**Q5. How would you limit login attempts?**

<details><summary>Answer</summary>

Two keys at once: per account (for example 5 failures per 15 minutes, then growing delays) against many machines guessing one password, and per IP address or network against one machine trying many accounts. A sliding log is fine, because the limits are small. No permanent lock of the account, since that would let an attacker lock out users. The answer must not reveal whether the account exists, and a second factor does more than any limit.
</details>

## Exercises

### Exercise 1 — what gets through? (easy)

A token bucket has a rate of 5 per second and a capacity of 30. It is full. (a) A client sends 50 requests at once. How many pass? (b) It keeps sending 50 per second. How many pass per second from then on? (c) How many can pass at most in any minute? (d) After a complete stop, how long until the full burst is available again?

<details><summary>Solution</summary>

- (a) **30** pass, 20 are refused.
- (b) **5 per second**, the refill rate.
- (c) 30 + 5 × 60 = **330**.
- (d) 30 ÷ 5 = **6 seconds**.
</details>

### Exercise 2 — pick the algorithm (medium)

Choose an algorithm and a key: (a) password-reset e-mails, at most 3 per hour and user; (b) a stock-price API where customers fetch 50 prices when a page opens; (c) a legacy billing system that breaks above 10 calls per second, called by your own nightly job with 100,000 records; (d) "10,000 API calls per month" on a free plan.

<details><summary>Solution</summary>

- **(a)** Sliding log per account: three timestamps are tiny, and it is exact. In addition a limit per IP address, against someone who triggers e-mails for many accounts.
- **(b)** Token bucket per API key, with a capacity of at least 50, better 100 for two pages opened quickly one after the other.
- **(c)** Leaky bucket as a queue: the job is not to be refused but slowed down to an even 10 per second. 100,000 ÷ 10 = 10,000 s ≈ 2.8 hours, which fits into a night. In practice, a queue and workers with a fixed total rate.
- **(d)** A fixed window per calendar month in a durable database. The border problem is irrelevant here, and customers understand "resets on the 1st".
</details>

### Exercise 3 — size the store (medium)

A chat platform limits 30 million active users to 60 messages per minute. The peak is 200,000 messages per second. Compare the memory of a sliding log (assume an average of 20 entries per user in the window, 70 bytes each) and of a sliding window counter (2 counters, 100 bytes each). How many Redis nodes do you need, and what decides that?

<details><summary>Solution</summary>

- Sliding log: 30,000,000 × 20 × 70 B = **42 GB**.
- Counter: 30,000,000 × 2 × 100 B = **6 GB**.
- Operations: 200,000 per second, with one atomic script each. A node handles about 100,000 *simple* operations per second, and scripts cost more, so calculate with 50,000: **4 nodes**, better 6 to have room for a failure.
- So the **operations** decide, not the memory. The keys (`user_id`) spread evenly, and each check touches one key, so sharding is easy.
- Alternative: each user is connected to one chat server for a long time. That server can count **locally**, and no store is needed at all. Always look for this shortcut.
</details>

### Exercise 4 — the angry customer (hard)

A partner complains: "Your documentation says 1,200 requests per minute. We send 1,000 and still get 429." You use a token bucket with 20 per second and a capacity of 40. The partner's job runs once per minute and sends 1,000 requests over 20 parallel connections as fast as it can, about 200 per second. Explain what happens, calculate how many requests are refused, and name three ways to solve the problem.

<details><summary>Solution</summary>

**What happens.** 1,000 requests at 200 per second take 5 seconds. In this time at most 40 + 20 × 5 = **140** pass, and about **860** are refused, although the *average* of 1,000 per minute is below 1,200. The documentation gives only the average and hides the burst.

**Ways out:**
1. **The partner paces its job:** 20 per second. 40 come from the burst, the other 960 take 48 seconds, so it fits into the minute. The cleanest solution. Offer a client library that does this.
2. **You offer a better endpoint:** one request that reads or creates 100 orders. Then 10 requests are enough. This solves the cause.
3. **You raise the capacity** for this partner, for example to 1,000. The average stays 20 per second, but the servers must be able to take 200 per second from this partner for 5 seconds. With 4,000 available that is acceptable for one partner, not for all 500.

In any case, **correct the documentation**: "20 per second on average, bursts up to 40". Check too whether the job honours `Retry-After`. If it repeats refused requests at once, it produces even more refusals.
</details>

## Recap

- A limiter protects capacity, fairness, security and cost. Rate limits, concurrency limits, quotas and load shedding answer different questions.
- Token bucket: rate = average, capacity = burst, at most `capacity + rate × T` in `T` seconds. The default for APIs.
- Fixed windows can let twice the limit through at the border. The sliding log is exact and expensive, the sliding window counter nearly exact and cheap.
- Count per account where you can, per IP address where you must. Refuse as early as possible.
- With many servers, use a shared store and one atomic step, and decide beforehand what happens when it fails.
- Refuse with `429` and `Retry-After`. Good clients wait, add randomness and pace themselves.

## Go deeper

- [Scaling your API with rate limiters (Stripe)](https://stripe.com/blog/rate-limiters) — four limiters that work together, with advice on introducing them safely.
- [How we built rate limiting capable of scaling to millions of domains (Cloudflare)](https://blog.cloudflare.com/counting-things-a-lot-of-different-things/) — the sliding window counter, its measured error, and counting at the edge.
- [Redis — rate limiter use case](https://redis.io/docs/latest/develop/use-cases/rate-limiter/) — the official overview, with complete token-bucket scripts for ten client libraries.
- [Fairness in multi-tenant systems (Amazon Builders' Library)](https://aws.amazon.com/builders-library/fairness-in-multi-tenant-systems/) — quotas from the provider's view: which numbers, where to check, how to avoid surprises.
- [RFC 6585, section 4](https://www.rfc-editor.org/rfc/rfc6585#section-4) — the short definition of `429 Too Many Requests`.

**Next:** [lesson 12 — Resilience patterns](12_resilience_patterns.md).
