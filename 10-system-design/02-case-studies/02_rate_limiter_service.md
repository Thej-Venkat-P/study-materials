# Rate limiter service — one shared "yes or no" in front of every request

**10 · System design › Case studies · Lesson 02** · ~90 min · Level: Core · Prerequisites: [how to approach system design](../01-fundamentals/00_how_to_approach_system_design.md), [caching](../01-fundamentals/04_caching.md), [API design](../01-fundamentals/10_api_design.md), [rate limiting](../01-fundamentals/11_rate_limiting.md) · updated: 2026-12-26

> **Before you read:** set a timer to 45 minutes and design it yourself. The task: *"Our company runs many public APIs. Design one service that all of them use to limit how many requests a customer may send."*

## What you'll learn

- Turn "limit the requests" into rules, counters and measurable targets.
- Decide **where** the check runs: in each service, in the gateway, or in a service of its own.
- Keep one count that is shared by many servers, and choose between an exact answer and a fast one.
- Work with a **latency budget** of a few milliseconds.
- Choose between **fail open**, **fail closed** and a local fallback for each rule.
- Limit customers who use several regions at the same time.
- Change rules safely, because a wrong rule is an outage.

## Big picture

Think of the reception desk of a building with several clubs inside. The staff know the rules ("members: 200 visits, guests: 10"), they count, and they decide within a second. The desk must not become the problem itself: if nobody is there one morning, should the building close, or should everybody walk in?

A **rate limiter** answers one question for each request: *has this customer used up the allowance?* The usual methods of counting (token bucket, sliding window and others) are the topic of [lesson 11](../01-fundamentals/11_rate_limiting.md). Here we take them as given and design the **service** around them.

Why one shared service? Without it, each of 40 teams writes its own limiter, with different rules, different error messages and different bugs. What makes the system special:

| Property | Consequence for the design |
|---|---|
| It sits in front of *every* request | its delay and its downtime are added to every API of the company |
| Each request changes a counter | write-heavy, so ordinary caching does not help |
| The value of a counter is tiny and short-lived | memory is cheap; losing a counter does little harm |
| A slightly wrong answer is usually acceptable | we may trade accuracy for speed |
| Rules are changed by people, often in a hurry | a wrong rule can block all customers at once |

A rate limiter is not a shield against large network attacks. Those are stopped earlier, in the CDN or by the network provider. And it is not **load shedding**, where a service in trouble rejects requests because of *its own* state ([lesson 12](../01-fundamentals/12_resilience_patterns.md)). A limiter looks at the *customer*.

## 1. Requirements

**Questions to ask first:** Who is limited: customers, users, IP addresses? How exact must a limit be? What should happen if the limiter is down? Do limits count worldwide or per region?

**Functional requirements**

1. For each request, answer *allow* or *reject*, according to rules such as "customers of the free plan: 30 searches per minute".
2. A rule can count by API key, user, IP address or a combination, and can treat a request as more expensive than others (a **cost**).
3. Teams create and change rules without a deployment. A change is active everywhere within 30 seconds.
4. A new rule can run in **shadow mode**: it counts and reports, but never rejects.
5. A rejected client learns when it may try again.

**Non-functional requirements**

- **Traffic:** 200,000 requests per second on average, 600,000 at peak (3 ×), in three regions. 2 million customers.
- **Latency:** the check adds about 1 ms in the median and less than 5 ms at p99.
- **Availability:** a failure of the limiter must not take the APIs down (they promise 99.99 %).
- **Accuracy:** in one region, at most 5 % above the limit, measured over a minute. A few rules must be strict.

**Out of scope:** the counting algorithms, invoices, attacks on the network level.

## 2. Estimates

First we look at the worst case, in which all the traffic arrives in one region. A gateway is a proxy without business logic, so we assume 10,000 requests per second for each, ten times our usual number for an app server. A request matches two rules on average (for example "per customer" and "per IP address").

| Quantity | Calculation | Result |
|---|---|---|
| decisions at peak | 200,000 × 3 | **600,000/s** |
| gateways | 600,000 ÷ 10,000, plus 50 % reserve | 60, so we run **90** |
| counter updates at peak | 600,000 × 2 | **1.2 million/s** |
| counter nodes | 1.2 M ÷ 100,000 per Redis node | at least **12**, better 20 |
| memory for counters | 5 M active counters × 100 bytes | **0.5 GB** |
| memory for rules | 2,000 rules × 500 bytes | 1 MB |

**What the numbers decide**

- **Throughput decides, not memory.** All counters fit into a phone, but 1.2 million updates per second need more than ten nodes. So we split the counters by customer, not because of their size.
- **The rules fit into the memory of every server.** Nobody needs to ask a database for a rule during a request.
- **A round trip inside a data centre takes about 0.5 ms.** With a budget of 1 ms, we can afford two, and not a single one to another continent (about 150 ms).

## 3. API

**For the gateways** (internal, gRPC). The shape follows the [rate limit service of the Envoy proxy](https://github.com/envoyproxy/ratelimit): the caller sends *descriptors*, which are facts about the request, and does not need to know the rules.

```text
Check( domain: "public-api",
       descriptors: { api_key: "k-481", plan: "free", ip: "203.0.113.7", path: "/v1/search" },
       cost: 1 )
  → { allowed: false, rule: "search-per-customer", remaining: 0, retry_after_ms: 1400 }
```

**For the teams** (REST): `PUT /v1/rules/{id}`, `GET /v1/rules/{id}/history`, `GET /v1/usage?api_key=…`.

**For the customers:** the answer that they see when they are rejected.

```text
HTTP/1.1 429 Too Many Requests
Retry-After: 2
RateLimit-Policy: "search";q=30;w=60
RateLimit: "search";a=0;w=2
```

`429` and `Retry-After` are established standards. The two `RateLimit` fields (allowed quota `q`, still available `a`, window `w` in seconds) come from an [IETF draft](https://datatracker.ietf.org/doc/draft-ietf-httpapi-ratelimit-headers/) that is not finished as of December 2026; earlier versions used other letters. Many APIs send their own `X-RateLimit-…` headers instead.

## 4. Data model

**Rules** are few, change rarely and need a history. They live in a small relational database:

```yaml
id: search-per-customer
version: 17
owner: team-search
match: { path: "/v1/search" }
count_by: [api_key]
limits:                       # chosen by the plan of the customer
  free: { rate: 30/min, burst: 10 }
  pro:  { rate: 200/s,  burst: 400 }
mode: enforce                 # or: shadow
on_failure: local             # or: allow, reject
```

**Counters** are many, change constantly and are worthless after a minute. They live in memory, in a Redis (or Valkey) cluster:

| | |
|---|---|
| key | `rl:{k-481}:search-per-customer` |
| value | tokens left, time of the last refill |
| expiry | the time an untouched bucket needs to become full again |

**The braces** in the key are a Redis Cluster [hash tag](https://redis.io/docs/latest/operate/oss_and_stack/reference/cluster-spec/#hash-tags): only the part inside them decides about the node, so all counters of one customer are neighbours, and one call can check several rules. **The expiry** deletes the counters of inactive customers for free, because a missing counter means "full bucket". And the limiter gets **its own cluster**, in which nothing is evicted. GitHub [reported in 2021](https://blog.github.com/engineering/infrastructure/how-we-scaled-github-api-sharded-replicated-rate-limiter-redis/) that its old limiter shared a Memcached with the application's caches. When it was full, active counters were thrown out, and customers got a fresh allowance too early.

## 5. High-level design

**Where should the check run?**

| Place | Good | Bad |
|---|---|---|
| a library in each service | no extra hop | every language needs one; updates take months; rejected requests have already used our network |
| a filter in the API gateway that talks to the counters directly | one hop | each gateway needs the complete logic and connections to all counter nodes; internal callers are not covered |
| **a filter in the gateway that asks a limiter service** | one place for rules and logic, usable by everybody | one more hop, about 0.5 ms |

*Decision:* the third one. The filter stays small, and we can later change how we count without touching 90 gateways.

```mermaid
flowchart TD
    C["Customers"] --> G["API gateways<br/>login check, then limiter filter"]
    G -->|"allowed"| S["40 API services"]
    G -->|"Check, max 5 ms"| L["Limiter service<br/>stateless, rules in memory"]
    J["Internal jobs"] --> L
    L -->|"one atomic call"| R[("Counters<br/>Redis cluster")]
    T["Teams"] --> P["Rule service"]
    P --> D[("Rule database<br/>with history")]
    P -. "new version" .-> L
    L -. "decisions" .-> M["Metrics and usage"]
```

*Reading the diagram:* the path from the customers through the gateways and the limiter to the counters is used for each request, this is the **data plane**. The rule service on the right is the **control plane**: it is used a few times per day, and requests never wait for it. If it is down, the limiter keeps working with the last rules it received.

**A request, step by step**

1. The gateway checks the API key. It now knows the customer and the plan. (A rule per IP address is checked *before* this step, to protect the login itself.)
2. The filter calls `Check` with a **timeout** of 5 ms.
3. A limiter server finds the matching rules in its memory and sends one script to the counter node of this customer. The script refills the buckets, checks all of them and takes the tokens, all in one step.
4. *Allowed:* the gateway passes the request on. *Rejected:* it answers `429` at once, and the API service never sees the request.

**Why one atomic step?** Suppose two gateways read "1 token left" at the same moment. Both allow their request and both write "0". One customer got two requests for one token. With many gateways this happens all the time, precisely for the customers who send too much. Redis runs a script without interruption, so reading and writing become one action. The script also uses the clock of the Redis node, because the clocks of many gateways never agree exactly.

**Sizes:** 20 counter nodes, each with a replica, and limiter servers in each zone. If we assume 20,000 decisions per second for one limiter server, 30 carry the peak; we run 45, so that a third may fail.

## 6. Deep dives

### 6.1 The latency budget: exact or fast?

The basic design makes two hops for each request: gateway → limiter → Redis. In the median that is about 1 ms. But every request of the company now waits for it, and at p99 a busy node or a lost packet shows up. There are three ways to ask less often:

- **Remember a rejection.** The answer `retry_after_ms: 1400` tells the gateway that this customer has nothing to expect for 1.4 seconds. The gateway keeps this in memory and rejects by itself. This is exact and free, and it helps most when a broken client sends thousands of requests per second.
- **Lease tokens.** For a very busy customer, a gateway does not ask for one token but for 50, and spends them alone. A customer with 20,000 requests per second sends about 220 to each of the 90 gateways, so a lease lasts a quarter of a second, and 400 calls per second replace 20,000. The limit is never exceeded, because leased tokens have left the shared bucket. But a gateway may hold tokens that another one needs, so the customer can be rejected a little too early.
- **Count locally, report later.** The gateway allows everything by default, adds up the requests, and reports the sums every 100 ms. The service answers with "slow down customer X". No request waits any more, but the customer is stopped too late.

| | Added delay | Calls at 20,000 requests/s | Error |
|---|---|---|---|
| ask for every request | about 1 ms | 20,000/s | none |
| lease 50 tokens | none for 49 of 50 requests | 400/s | slightly too strict |
| report every 100 ms | none | 10/s per gateway, all customers in one message | too generous for a moment |

How generous? A customer with a limit of 1,000 per second suddenly sends 10,000 per second. Until the first report has made its round (0.1 s), 900 requests too many get through. If the loop takes one second, it is 9,000.

**Decision:** ask for every request, remember rejections in the gateway, and lease tokens for the few busiest customers, never more than one gateway needs for about 250 ms (exercise 3 shows why). If half of all requests come from such customers, leases of 50 cut the number of calls from 600,000 to about 306,000 per second.

**When would I switch to reporting later?** At a much larger scale. Databricks [replaced exactly our basic design](https://www.databricks.com/blog/high-performance-ratelimiting-databricks) (gateway → limiter service → Redis) in this way: its clients count locally and report about every 100 ms, the service keeps the counts in its own memory, and about 5 % above the limit is accepted (blog of September 2025). Uber [wrote in February 2026](https://www.uber.com/us/en/blog/ubers-rate-limiting-system/) that its proxies decide locally for about 80 million requests per second, with instructions from a central controller that lag 2 to 3 seconds behind.

### 6.2 When the limiter fails: open, closed or local

The check has not answered after 5 ms. What does the gateway do?

- **Fail open:** let the request through. The APIs stay up, but for some minutes nobody is limited.
- **Fail closed:** reject. The limits hold, but the limiter's outage is now the outage of all APIs.

The arithmetic is clear. If the gateway is available 99.99 % of the time and the limiter 99.9 %, failing closed gives 0.9999 × 0.999 = 99.89 %. The downtime grows from 53 minutes to **9.6 hours per year**.

There is a third way that is better than both. **Fail local:** the gateway counts alone, in its own memory. With 90 gateways, a customer with 1,000 requests per second should get about 11 on each one; we allow twice as much, 22, because the load is never spread evenly. This does not work well for small limits (10 per second would be 0.1 per gateway, so we round up to 1, and the customer may send 90), but it still stops a flood.

Each rule chooses, because the damage differs:

| Rule | On failure | Reason |
|---|---|---|
| search, 30 per minute | local | too many searches for a few minutes are not a disaster |
| login, 5 attempts per minute and account | local | closed would lock out everybody; open would invite password guessing |
| sending text messages, 100 per day | reject | each message costs money, and fraudsters look for such moments |
| internal dashboards | allow | no damage at all |

Two details make this work in practice. **A timeout alone is not enough:** if the limiter is down, each request would still wait 5 ms for nothing. After many failures in a row the gateway stops asking for a few seconds and goes directly to its fallback (a **circuit breaker**, [lesson 12](../01-fundamentals/12_resilience_patterns.md)). And **failing open must be loud:** requests continue, no customer complains, and so nobody notices that all limits have been off since Tuesday. Count each fallback decision and alert on it.

### 6.3 Hot customers

We split the counters by customer, so all requests of one customer go to one node. If a single customer sends 100,000 requests per second, this one counter keeps a complete Redis node busy, and other customers on the same node suffer.

- If the customer is **over** the limit, remembering the rejection in the gateways solves the problem: the node hears almost nothing.
- If the customer is **allowed** to send so much, leases solve it: with 100 tokens per lease, 1,000 calls per second are left.
- If neither is possible, split the counter into parts: `…#1` to `…#10`, each with a tenth of the limit, and choose one at random. Now ten nodes share the work. The price is accuracy, because one part can be empty while another one still has tokens.

**Decision:** the limiter measures the busiest keys and tells the gateways, in its answer, how many tokens to lease next time. Nobody has to maintain a list of large customers.

### 6.4 Several regions

A customer buys "1,000 requests per second", not "1,000 per region". But a worldwide exact count needs a round trip of about 150 ms for each request.

| Option | Result |
|---|---|
| each region enforces the full limit | simple and fast; a customer who uses all three regions can get 3 × the limit |
| each region gets a fixed third | never too much, but a customer who uses one region gets only a third of the paid limit |
| **each region counts, and the regions exchange their sums every second** | fast; correct after a moment |
| one home region decides | exact, and 150 ms slower for the others |

Most customers live in one region. Cloudflare published a measurement in December 2026: [about 99 % of its counters](https://blog.cloudflare.com/global-rate-limiting/) are increased from a single data centre only, in the periods it observed. So the regional count is already the worldwide count for almost everybody, and only a few counters need to be exchanged. (More about data in several regions: [lesson 20](../01-fundamentals/20_multi_region_systems.md).)

```mermaid
flowchart TD
    EU["Region Europe<br/>limiter and counters"] <-. "sums" .-> X["Exchange once per second<br/>only customers seen<br/>in several regions"]
    US["Region America<br/>limiter and counters"] <-. "sums" .-> X
    AS["Region Asia<br/>limiter and counters"] <-. "sums" .-> X
```

*Reading the diagram:* each region decides alone and immediately. The dashed arrows carry sums in both directions, once per second. If the connection between the regions breaks, each region continues with its own count: we prefer availability to consistency here.

**Decision:** regional counting with an exchange every second. The few strict rules use a home region.

**Monthly quotas are a different problem.** "100,000 calls per month" is part of a contract. It must survive a crash of the counter node and must match the invoice. So we do not count it in Redis. The usage log is the truth, a job adds it up every minute, and the limiter only receives a flag: "quota of customer X is used up".

### 6.5 Changing rules safely

The most dangerous part of the system is a text field in which someone types `10` instead of `10000`. Treat a rule like code:

```mermaid
flowchart LR
    E["Edit rule"] --> V["Validate<br/>and review"]
    V --> S["Shadow mode<br/>count, never reject"]
    S --> P["Enforce on 5 %<br/>of the gateways"]
    P --> A["Enforce everywhere"]
    P -. "too many rejections" .-> B["Previous version"]
    A -. "kill switch" .-> B
```

- **Shadow mode** answers the most important question with real traffic: *which customers would this rule have rejected yesterday?* Stripe [recommends the same](https://stripe.com/blog/rate-limiters) ("dark launch"), together with a switch that turns a limiter off at once.
- **Delivery:** limiter servers ask for a new version every 10 seconds. They check it before use, and keep the old one if it is broken. They also store it on disk, so a restart works even if the rule service is down.
- **A safety net:** if a new rule suddenly rejects more than, say, 20 % of all requests, the rollout stops by itself.

## 7. Failure modes and operations

| What breaks | What users see | What we do |
|---|---|---|
| one limiter server | nothing | stateless; the load balancer uses the others |
| one counter node | its customers are limited locally for some seconds | the replica takes over; the last counts may be lost, so some customers get a full bucket again |
| the whole counter cluster | limits are rough | local fallback, alert |
| the counters become slow | up to 5 ms more, then the fallback | timeout, circuit breaker |
| the rule service | nothing | rules cannot be changed; the last version stays active |
| a wrong rule | many customers get `429` | kill switch, previous version |
| a client ignores `429` | nothing | the gateway rejects from memory; block the key if it goes on for hours |

**One more trap: clients that wait together.** If 10,000 clients are rejected and all are told "try again in 2 seconds", they all come back at the same moment. Add a small random time to `Retry-After`, and ask client libraries to do the same.

**What to watch:** decisions by rule and result, the added latency (p50, p99), the number of fallback decisions, rejections in shadow mode, the customers with the most rejections, and the rule version on each server. The [observability lesson](../01-fundamentals/13_observability.md) explains how to build such alerts.

**One answer, one source.** The decision and the headers must come from the same atomic call. GitHub (same article) describes a bug in which customers were rejected while the header said that all 5,000 requests were still available, because the two numbers came from different copies of the counter.

## 8. Trade-offs

| Decision | Alternative | Why | When I would switch |
|---|---|---|---|
| own limiter service | logic in the gateway | one place for rules and logic | when 0.5 ms per request matters more |
| ask for each request, plus leases | count locally, report later | simple and nearly exact | several million requests per second |
| counters in Redis, no durability | a durable database | a lost counter costs little | never for short windows; monthly quotas come from the usage log |
| fail local, chosen per rule | fail open everywhere | protects in an outage too | a small system: fail open is simpler |
| regional counts with exchange | one worldwide counter | no 150 ms per request | rules where one request too many is expensive |
| rules with shadow mode and stages | change takes effect at once | a wrong rule is an outage | emergency blocks: keep a fast path for them |

## Visualize it

The complete decision in the gateway, for one request:

```mermaid
flowchart TD
    A["Request with a valid API key"] --> B{"Rejection remembered?"}
    B -->|"yes"| X["429 at once"]
    B -->|"no"| C{"Leased tokens left?"}
    C -->|"yes"| Y["Forward to the API"]
    C -->|"no"| D{"Circuit to the limiter closed?"}
    D -->|"yes"| E["Check, max 5 ms"]
    E -->|"answer"| Z["Do what it says:<br/>forward or 429"]
    E -->|"timeout or error"| F["Fallback of the rule:<br/>local, allow or reject"]
    D -->|"no, limiter is down"| F
```

*Reading the diagram:* follow it from the top. The two cheapest answers come first and need no network at all. Only then the gateway asks the service. ("Closed" is the normal state of a circuit breaker: like in an electric circuit, the calls can flow.) Whatever happens, every path ends within about 5 ms in *forward*, *429* or a fallback, so no request ever hangs because of the limiter.

## Common mistakes

- **Only explaining the token bucket.** The question asks for a service. → One minute for the algorithm, then rules, counters, latency and failure.
- **Reading and writing the counter in two steps.** Two servers use the same token. → One atomic script.
- **Dividing the limit by the number of gateways as the normal case.** The load is never even, and the number of gateways changes. → Share a count, and keep the division for the fallback.
- **Forgetting the failure case, or choosing "fail closed" for everything.** Then the limiter becomes the weakest part of every API. → Decide per rule.
- **One worldwide counter.** Each request waits for another continent. → Regional counts.
- **Limiting only by IP address.** A whole office or a mobile network can share one address, and an attacker has thousands. → Limit by customer after the login check; use the address only before it.
- **Activating a rule everywhere at once.** → Shadow mode, then stages.

## Interview corner

**Q1. Why not keep the counters only in the memory of the gateways?**

<details><summary>Answer</summary>

Each gateway sees only a part of the requests. With 90 gateways and a limit of 1,000, either each one allows 1,000 (up to 90 × too much), or each one allows 11, and a customer whose connections end at three gateways is stopped at 33. It works only if all requests of a customer go to the same gateway, but then we have an uneven load and lose the counters whenever the number of gateways changes. It is good only as a *fallback*, where a rough answer is better than none.
</details>

**Q2. A customer complains: "I pay for 200 requests per second and get rejected at 120." What could it be?**

<details><summary>Answer</summary>

Often everything is correct: 120 on average over a minute can mean 400 in one second and nothing in the next two. I would look at the per-second numbers and the burst size first. Other causes: a second rule (per IP address, or for one expensive endpoint) rejects; the customer uses the same key in several systems; some requests have a cost above 1; tokens are stuck in leases of other gateways; or the plan in our data is still the old one. The answer of the limiter names the rule that rejected, so support can see most of this without an engineer.
</details>

**Q3. Redis has become slow: 20 ms instead of 0.5 ms. What happens in your design?**

<details><summary>Answer</summary>

The gateways stop waiting after 5 ms and use the fallback of the rule. After many timeouts the circuit breaker opens, and no request waits any more; every few seconds a single test call checks whether the limiter is healthy again. Customers notice almost nothing, and the limits are rough for that time. The on-call engineer gets an alert because of the fallback counter. With a careless timeout of 1 second, up to 600,000 waiting requests would fill the gateways, and the limiter would cause the outage it should prevent.
</details>

**Q4. The traffic grows 100-fold, to 60 million requests per second. What changes?**

<details><summary>Answer</summary>

One call per request is no longer sensible: it would need about 1,200 counter nodes. So the decision moves completely into the gateways. They count locally and send sums every 100 ms to 1 s. A central part adds them up and sends back, for each customer above the limit, which share to reject, for example `(actual − limit) ÷ actual`: with 1,500 requests per second and a limit of 1,000, a third. The work of the central part now grows with the number of gateways and active customers, not with the number of requests. The price: a burst is noticed after one or two seconds. The systems of Uber and Databricks (section 6.1) work in this way.
</details>

**Q5. How do you limit requests that are not equally expensive, such as calls to a language model?**

<details><summary>Answer</summary>

Use the cost: count tokens or computing time instead of requests. The difficulty is that the real cost is known only at the end. So reserve an estimate at the start (the input plus the maximum output length), and correct the counter afterwards. For long-running requests add a second limit on the number of requests **in progress** per customer. It protects the machines better than any rate, because ten slow requests can do more damage than a thousand fast ones.
</details>

## Exercises

### Exercise 1 — what the limiter costs you (easy)

An API is available 99.95 % of the time. A limiter with 99.9 % is added, and it fails closed. (a) What is the new availability, and how many hours of downtime per year does this mean? (b) What changes if it fails local?

<details><summary>Solution</summary>

- **(a)** 0.9995 × 0.999 = 0.9985, so 99.85 %. The downtime grows from 4.4 hours to about **13.1 hours** per year.
- **(b)** The API stays at 99.95 %. In the 8.8 hours per year without the limiter the limits are only rough.
</details>

### Exercise 2 — open, closed or local? (medium)

Choose the behaviour during a limiter outage for: (a) password-reset mails, 3 per hour and account; (b) an image-generation API where each request costs 4 cents of computing time, for prepaid customers; (c) a public status page; (d) the write API of a small service that breaks above 2,000 requests per second in total.

<details><summary>Solution</summary>

- **(a) Local.** With 90 gateways a victim could receive many mails, so also use a small second check that needs no limiter: the mail service itself remembers when it sent the last mail to this account.
- **(b) Reject, or a very small local limit.** Each wrong "yes" costs real money. But the customers have paid, so a short outage is a complaint too. A good compromise: local limits for customers who still have a good balance, rejection for new accounts.
- **(c) Allow.** It is static, cached, and people need it precisely when something is broken.
- **(d) Local, plus protection in the service itself.** The limit protects a machine, not a contract. Such a limit belongs close to the machine: the service should reject work above its capacity (load shedding), whether or not a limiter exists.
</details>

### Exercise 3 — how many tokens per lease? (medium)

A customer has a limit of 2,000 requests per second. The requests arrive evenly at 90 gateways. Compare leases of 10, 100 and 1,000 tokens: how many calls per second reach the service, and how many tokens can be stuck in the gateways in the worst case? Which size do you choose?

<details><summary>Solution</summary>

| Tokens per lease | Calls per second | Stuck, at most | As a share of one second |
|---|---|---|---|
| 10 | 200 | 90 × 10 = 900 | 45 % |
| 100 | 20 | 9,000 | 450 % |
| 1,000 | 2 | 90,000 | 45 seconds of traffic |

One gateway sees only 2,000 ÷ 90 ≈ 22 requests per second. A lease of 100 would last 4.5 seconds there, and other gateways would find the bucket empty. So the lease must fit the traffic of *one gateway*: about 100 to 250 ms of it, here **2 to 5 tokens**. That still removes half to four fifths of the calls. Two improvements: a lease expires after a second and unused tokens are returned; and the load balancer sends one customer to only a few gateways, for example 10, so that larger leases make sense. In general, leases help with *few gateways or very busy customers*.
</details>

### Exercise 4 — limit yourself (hard)

Your company calls a partner's API and may send at most 100 requests per second. If you send more, the partner blocks you for an hour. The calls come from 50 worker machines that take jobs from a queue. A job may wait some minutes, but it must not be lost. Design the limiter. What is different from the case study?

<details><summary>Solution</summary>

**What is different:** the limit is strict, since one request too many costs an hour. And nobody needs to be *rejected*: a job can simply wait. So we want **pacing**, not rejection.

- **Never above:** use leases, because leased tokens never exceed the limit. Set our own limit to about 90 per second, because requests that leave us evenly may arrive at the partner in a small bunch.
- **No bursts:** a bucket with a size of only a few tokens, or a leaky bucket that lets one request pass every 11 ms.
- **Waiting:** a worker first takes a token, *then* a job. If there is no token, the job stays in the queue, and no worker holds it.
- **On failure: closed.** Without the limiter nobody sends. The queue grows for some minutes, which is allowed. For longer outages each worker may use a fixed 1 request per second (50 in total, safely below 100).
- **Retries count too.** A repeated call needs a new token. If the partner answers `429`, all workers stop for the time in `Retry-After`: put a "stop until" value into the shared counter.
- **A simpler design:** one single sender process with a standby. 100 requests per second are easy for one machine, and then no shared counter is necessary. Mention this first in an interview. The leader election is the price.
- **Watch** the age of the oldest job: above 90 jobs per second on average, only a larger contract helps.
</details>

## Recap

- A rate limiter service is small in data and large in responsibility: every request waits for it.
- Rules live in a database and in the memory of every limiter server; counters live in a partitioned in-memory store and may be lost.
- Reading and changing a counter is one atomic step.
- Exact and fast are opposites: ask for each request, lease tokens, or count locally and report later.
- Decide per rule what happens in an outage. A local fallback is usually better than fail open or fail closed.
- Count per region and exchange the sums. Contracts such as monthly quotas come from the usage log.
- A wrong rule is an outage: shadow mode, stages, kill switch.

## Go deeper

- [Stripe — scaling your API with rate limiters](https://stripe.com/blog/rate-limiters) — four kinds of limiters and load shedders in production, and how to introduce them safely.
- [Uber's rate limiting system](https://www.uber.com/us/en/blog/ubers-rate-limiting-system/) — why a Redis-based limiter was replaced by local decisions with global control (2026).
- [High performance ratelimiting at Databricks](https://www.databricks.com/blog/high-performance-ratelimiting-databricks) — the step from our basic design to batch reporting, with the accuracy it costs.
- [How we scaled the GitHub API with a sharded, replicated rate limiter in Redis](https://blog.github.com/engineering/infrastructure/how-we-scaled-github-api-sharded-replicated-rate-limiter-redis/) — two instructive bugs and the final scripts.
- [Cloudflare — global rate limiting](https://blog.cloudflare.com/global-rate-limiting/) — how counts travel between data centres, and why most of them do not have to.
- [envoyproxy/ratelimit](https://github.com/envoyproxy/ratelimit) — an open-source limiter service with descriptors, shadow mode and a local cache; read its README as a reference design.
- [AWS Builders' Library — fairness in multi-tenant systems](https://aws.amazon.com/builders-library/fairness-in-multi-tenant-systems/) — how to share a service fairly between customers, beyond simple limits.

**Next:** [lesson 03 — Distributed key–value store and cache](03_distributed_key_value_store_and_cache.md).
