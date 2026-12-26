# Resilience patterns — staying useful while something is broken

**10 · System design › Fundamentals · Lesson 12** · ~85 min · Level: Core · Prerequisites: [lesson 09 — Message queues and streaming](09_message_queues_and_streaming.md), [lesson 10 — API design](10_api_design.md) (idempotency keys), [lesson 11 — Rate limiting](11_rate_limiting.md) · updated: 2026-12-26

> **Companion lab:** [`12_resilience_patterns_lab.ipynb`](12_resilience_patterns_lab.ipynb) — a thousand clients retrying in step and with jitter, retries that multiply across layers, a retry storm that doesn't end, and a circuit breaker you can follow step by step.
> **Assignment:** [SD-12 · Comparing flight prices with 20 slow partners](../03-assignments/SD-12_resilience_patterns.md).

## What you'll learn

- Explain why a **slow** dependency is more dangerous than a dead one, with numbers.
- Choose **timeouts**, and pass a **deadline** through a chain of services.
- Decide what may be **retried**, and retry with exponential backoff, **jitter** and a **budget**.
- Recognise a **retry storm**, prevent it, and get a system out of it.
- Use **circuit breakers** and **bulkheads**, with sensible settings and their drawbacks.
- Protect a server with **load shedding**, and plan **graceful degradation** for each dependency.

## Big picture

A ship's hull is divided into closed compartments. If one is damaged, it fills with water, and the ship stays afloat. Without the walls, one hole is enough to sink everything.

Software sinks in the same way. In a system with 30 services something is always broken: a server restarts, a network cable fails, a partner has a bad day. The question is not how to prevent that, but **whether the damage stays where it happened**.

Our example is once more *PrintBox*, the invented photo-print service. Its order page is requested 400 times per second at peak, and it asks four other systems:

| Dependency | Needed for | Normal answer time |
|---|---|---|
| price service (own) | the total price | 10 ms |
| courier API (a partner) | "arrives on Thursday" | 50 ms |
| recommendations (own) | "you may also like" | 30 ms |
| payment provider | charging the card, only on "buy" | 300 ms |

Two of these four are decoration. Nevertheless, as we'll see, a hanging courier API takes the whole shop down in two seconds, unless somebody has thought about it beforehand.

| Pattern | Question it answers |
|---|---|
| Timeout, deadline | how long do I wait? |
| Retry, backoff, jitter, budget | do I try again, when, how often? |
| Circuit breaker | should I still call at all? |
| Bulkhead | how much of me may one dependency use up? |
| Load shedding | what do I refuse when I'm full myself? |
| Graceful degradation | what do I show instead? |

## 1. Slow is worse than dead

If the courier API is **dead**, the call fails within a millisecond, and the page can go on without a date. If it is **slow**, each request waits, and while it waits it occupies something: a thread, a connection, memory.

How much? **Little's law** tells us: *requests in progress = arrival rate × duration*.

- Normally: 400 per second × 0.05 s = **20** threads wait for the courier.
- The courier now takes 10 s: 400 × 10 = **4,000** threads would be needed.

PrintBox has 4 servers with 200 threads each, 800 in total. New requests occupy 400 per second, so after about **two seconds** every thread is waiting for the courier. From then on nobody gets an answer, not even for pages that have nothing to do with couriers. For the callers of PrintBox, PrintBox is now the slow dependency, and the problem moves one level up. This is a **cascading failure**.

With asynchronous code there are no threads to run out of, but connections, memory and the patience of the user are limited in the same way.

## 2. Timeouts and deadlines

**Every call over a network needs a timeout.** Many libraries wait forever by default, so check yours. How long should it be? Too long protects nothing. Too short turns healthy but slow answers into errors, and into retries that add load.

A good rule from [Amazon's practice](https://aws.amazon.com/builders-library/timeouts-retries-and-backoff-with-jitter/): decide how many false alarms you accept, and read the timeout from the measured distribution. If 0.1 % is acceptable, take the 99.9th percentile. For the courier API, suppose 50 ms is the median and 400 ms the 99.9th percentile. The timeout is **400 ms**, not "30 seconds, to be safe". Add a separate, shorter limit for *establishing* the connection, so that a dead machine is noticed quickly.

### One deadline for the whole request

Timeouts per call are not enough when calls are chained. The user waits 2 seconds, then leaves. If the third service in the chain begins a 5-second calculation after 1.9 s, it works for nobody.

So don't pass on "you have 2 seconds" but the **time that is left**:

```mermaid
sequenceDiagram
    participant U as Browser
    participant G as Gateway
    participant O as Order service
    participant P as Price service
    U->>G: GET /checkout
    Note over G: deadline is 2000 ms from now
    G->>O: 1950 ms left
    Note over O: works for 700 ms
    O->>P: 1150 ms left
    Note over P: needs 1500 ms, stops at the deadline
    P->>O: deadline exceeded
    O->>G: page with the last known price
    G->>U: 200 before the 2 s are over
```

*Reading the diagram:* every service subtracts what it has used and tells the next one. A service that sees "0 ms left" doesn't even start. The order service has 1,250 ms left, passes on 1,150 and keeps 100 ms for its own reaction (here: a fallback). [gRPC](https://grpc.io/docs/guides/deadlines/) has deadlines built in; with plain HTTP, send a header of your own, such as `X-Request-Deadline-Ms`. The outer limit must always be longer than the inner ones including their retries, or the caller gives up while the work goes on.

**A timeout does not mean "failed".** It means "I don't know". The request may never have arrived, or it may have been carried out while the answer got lost. For reading that is irrelevant. For "charge the card" it is everything, and it leads to the next question.

## 3. Retries: when, how often, with what pause

Many failures are brief: a lost packet, a server that is just restarting. If failures are independent, a second attempt helps a lot: with 1 % failures, two attempts both fail in only 0.01 × 0.01 = 0.0001 = 0.01 % of cases.

Before you retry, three conditions must hold.

**1. The failure can go away.**

| Retry | Don't retry |
|---|---|
| connection refused or reset | `400`, `422`: the request is wrong and stays wrong |
| timeout (if 2 holds) | `401`, `403`, `404` |
| `503`, `502`, `504` | `409`: read the state first |
| `429`, but only after `Retry-After` | "deadline exceeded": there is no time left |

**2. The operation is idempotent.** Repeating it must not add a second effect. Reading, setting and deleting are fine. "Create an order" and "charge the card" need an idempotency key ([lesson 10](10_api_design.md)). This is the precondition for everything in this section: **without idempotency there are no safe retries**.

**3. There is time and budget left.** The retry must fit into the deadline. For the courier: 400 ms + a short pause + 400 ms fits into 2 s, so one retry is possible.

### Backoff and jitter

If all clients retry at once, they hit a server that is just getting up. So each waits longer after every failure (**exponential backoff**), up to a limit:

```text
longest pause = min(cap, base × 2^attempt)
pause         = random value between 0 and the longest pause      ("full jitter")
```

The second line is not decoration. If a restart throws out 1,000 clients at the same moment, all of them calculate the *same* pauses without randomness: they come back together after 1, 3, 7 and 15 seconds, and each time most are refused. In the [lab](12_resilience_patterns_lab.ipynb), against a server that can take 200 requests per second:

| Strategy | Requests sent | 99 % of the clients served after |
|---|---|---|
| fixed pause of 1 s | 21,146 | 43 s |
| exponential backoff, no jitter | 5,640 | more than 60 s |
| exponential backoff, full jitter | 2,481 | 10 s |

Backoff alone moves the wave. **Randomness dissolves it.** Use the same trick wherever many machines do something at the same time: scheduled jobs, cache expiry, reconnecting WebSockets.

```python
# a sketch: `budget` is the token bucket of section 4
def call_with_retry(call, deadline, attempts=3, base=0.1, cap=2.0):
    for attempt in range(attempts):
        try:
            return call(timeout=min(0.4, deadline - time.monotonic()))
        except TemporaryError:                       # only errors that can go away
            pause = random.uniform(0, min(cap, base * 2 ** attempt))
            last = attempt == attempts - 1
            if last or time.monotonic() + pause >= deadline or not budget.may_retry():
                raise
            time.sleep(pause)
```

In real projects use a tested library instead of your own loop. The cloud providers' SDKs have backoff, jitter and a limit on retries built in, so check first that you don't put your own loop on top of theirs.

## 4. Retry storms

Retries help one client and hurt everybody together. They multiply the load at the moment when the system is weakest.

**They multiply across layers.** If the browser, the gateway, the order service and the price service each make up to 3 attempts, one click can cause 3⁴ = **81** calls to a database that is down. The first rule follows: **retry in one layer only**. Normally that is the layer directly above the failing call, because it knows whether a retry makes sense. All others pass the error on, marked as "don't retry".

**A budget limits the total.** Allow retries only while they are below, say, 10 % of the normal requests. Technically that is a token bucket: each normal request adds 0.1 token, each retry costs one. When single calls fail, everything is retried. When *everything* fails, the additional load stays at 10 % instead of 200 %. The [Google SRE book](https://sre.google/sre-book/handling-overload/) recommends both together: at most three attempts per request and 10 % retries per client. The AWS SDKs contain a similar [retry quota](https://docs.aws.amazon.com/sdkref/latest/guide/feature-retry-behavior.html).

### When the system stays down on its own

The most dangerous case needs three ingredients: a queue in front of the server, clients that give up after a timeout, and retries.

```mermaid
flowchart TD
    A["Short outage, requests pile up"] --> B["Waiting time grows<br/>above the clients' timeout"]
    B --> C["Clients give up and retry"]
    C --> D["Even more requests in the queue"]
    D --> B
    B --> E["Server works on requests<br/>nobody is waiting for"]
    E --> F["Full load, no useful answers"]
```

*Reading the diagram:* the loop between the middle boxes feeds itself. The original cause can be long gone. In the lab, a service with a capacity of 1,000 requests per second and a load of 800 stands still for 10 seconds. With 3 attempts per client it is still down **two minutes later**. With a budget of 10 % it recovers after 66 s, and at once if the server also throws away expired requests. Researchers call this a [metastable failure](https://www.usenix.org/conference/osdi22/presentation/huang-lexiang).

It happens to the best. During the [AWS outage of 20 October 2025](https://aws.amazon.com/message/101925/), an internal system of EC2 had lost contact with DynamoDB. When DynamoDB was back, there was so much work waiting that it timed out before it was finished and was queued again. AWS writes that the system had entered "a state of congestive collapse". Engineers had to throttle the incoming work and restart hosts to clear the queues.

**How to get out:** reduce the load drastically (block or limit traffic, switch off retries), empty the queues, then let traffic in step by step. "Add more servers" rarely helps in time, because new servers are flooded at once.

## 5. Circuit breakers

If the courier API has failed 50 times in a row, call number 51 will most likely fail too, after 400 ms of waiting. A **circuit breaker** remembers the recent results and stops calling for a while, like the fuse in a house.

```mermaid
stateDiagram-v2
    [*] --> Closed
    Closed --> Open: 50 % of the last 100 calls failed
    Open --> HalfOpen: 10 s have passed
    HalfOpen --> Closed: 5 test calls succeed
    HalfOpen --> Open: one test call fails
```

*Reading the diagram:* **closed** is the normal state: current flows, calls go through (many people get this the wrong way round). **Open** means that calls fail immediately, without touching the network. **Half-open** lets a few test calls through, to find out whether the dependency is back.

What it brings: the caller gets its answer in microseconds instead of 400 ms, and the dependency gets a rest. In the lab only 12 of 150 calls reached the broken service during a 30-second failure.

**Settings that matter**

- **One breaker per dependency**, and per instance or partition if these fail separately. If one of ten database shards is down and there is one breaker for all, 10 % failures either don't open it (no protection) or open it for all ten (nine healthy shards are gone as well).
- **A minimum number of calls** before it may open. Two failures in three calls at night are not a pattern.
- **Count slow calls as failures.** Otherwise a dependency that answers after 390 ms goes unnoticed.
- **What to do when it is open?** Without an answer to this question (section 7), a breaker only produces errors faster.

**Criticism you should know.** Amazon's engineers [point out](https://aws.amazon.com/builders-library/timeouts-retries-and-backoff-with-jitter/) that breakers give a system a second mode of operation that is hard to test, and that they can prolong the recovery. They prefer a retry budget. Both views fit together: use a **budget** everywhere, and a **breaker** where calls are slow when they fail, and where you have a good fallback.

## 6. Bulkheads: compartments for resources

The timeout limits how long a call holds a thread. The **bulkhead**, named after the walls in the ship, limits **how many** threads or connections one dependency may hold at all.

For the courier: 20 calls are normally open. We allow **40**. If the courier hangs with a timeout of 400 ms, 400 × 0.4 = 160 calls would be open at the same time. The bulkhead admits 40, and the others get the fallback at once. 760 of the 800 threads keep working for everything else.

The idea works at every level:

| Compartment | Protects against |
|---|---|
| a maximum number of open calls per dependency | one slow partner blocks all threads |
| separate connection pools for page views and nightly reports | a report uses all database connections |
| separate queues and workers per importance ([lesson 09](09_message_queues_and_streaming.md)) | newsletters block password resets |
| **cells**: complete copies of the system, each for a part of the customers | one bad deployment or one extreme customer hits everybody |

The price: reserved resources lie idle while another compartment is full. Therefore only build walls where the damage would be great.

## 7. Load shedding and graceful degradation

So far we protected ourselves from **dependencies**. Now the other direction: what if we ourselves are overloaded, in spite of rate limits and autoscaling?

### Load shedding

A server that accepts everything becomes slower for all, until every answer comes after the client's timeout. It works at full speed, and its **goodput**, the number of *useful* answers, is zero. It is better to refuse some requests early and cheaply (`503`) and to answer the rest in time.

- **Measure the right thing.** Requests in progress, or waiting time in the queue, are better signals than CPU load, because they also react when the server is waiting for something else.
- **Keep queues short.** A server with 1,000 requests per second and 5,000 in the queue answers after 5 seconds. If clients wait 2 seconds, anything above 2,000 is pointless. Throw away requests whose deadline has passed before working on them.
- **Refuse by importance.** First crawlers and prefetching, then recommendations, then browsing, and last of all the payment. This requires that requests carry their importance.
- **Never shed the health check.** Otherwise the load balancer takes the full server out, and its load falls on the others, which then fail one after the other.

### Graceful degradation

For each dependency decide **before** the failure what the user sees instead:

| Dependency fails | Fallback for the order page | Why this is acceptable |
|---|---|---|
| recommendations | leave the box out | nobody misses it |
| courier API | "3 to 5 working days" instead of "Thursday" | less precise, still true |
| price service | the last known price, at most 10 minutes old, with a second check when buying | prices change rarely |
| payment provider | **no** faked success: keep the order as "payment pending", or ask the customer to try again | money needs certainty |

Three rules for fallbacks. A fallback must be **simpler** than the normal path: if the cache fails and the fallback is "read everything from the database", the fallback is the next outage ([lesson 04](04_caching.md)). It must be **exercised**, because code that runs once a year is broken when you need it. And it must be **visible** in monitoring, or you will run on fallbacks for weeks without noticing.

## 8. Putting it together

In which order are the patterns wrapped around a call? From the outside to the inside:

```mermaid
flowchart TD
    A["Order page needs a delivery date"] --> B{"Time left before<br/>the deadline?"}
    B -->|"no"| F["Fallback: 3 to 5 working days"]
    B -->|"yes"| C{"Circuit breaker<br/>closed?"}
    C -->|"no"| F
    C -->|"yes"| D{"Fewer than 40<br/>open calls?"}
    D -->|"no"| F
    D -->|"yes"| E["Call with 400 ms timeout"]
    E -->|"answer"| G["Show the date"]
    E -->|"temporary error"| H{"Attempts and<br/>budget left?"}
    H -->|"yes, after a random pause"| B
    H -->|"no"| F
```

*Reading the diagram:* every way out ends either in the answer or in the fallback, and both happen before the deadline. The retry goes back to the very **top**, so the second attempt also asks the breaker. Libraries such as Resilience4j (Java) and Polly (.NET) offer these parts to plug together, and a **service mesh** can apply timeouts, retries and breakers outside your code ([lesson 18](18_microservices_and_architecture_patterns.md) — microservices). But the mesh doesn't know which calls are idempotent, and it can't invent a fallback.

You don't need everything everywhere. A sensible order for a new system: **timeouts** for all calls → **retries with jitter and a budget** for idempotent calls → **fallbacks** for everything that is not essential → **bulkheads and breakers** for slow external partners → **load shedding** at the entrance.

Then **test it**. Make the courier hang on purpose in a test environment, later under supervision in production (**chaos engineering**). The first test nearly always finds a call without a timeout.

## Visualize it

The same failure, without and with protection. The courier API begins to hang at 12:00:00:

| Time | Without protection | With the patterns of this lesson |
|---|---|---|
| 12:00:00 | 400 new calls per second wait | the calls wait, at most 40 at a time |
| 12:00:00.4 | 160 threads are blocked | first timeouts; pages show "3 to 5 working days" |
| 12:00:01 | 400 threads are blocked | the breaker has seen enough failures and opens |
| 12:00:02 | all 800 threads are blocked, the shop is down | the page is as fast as ever |
| 12:00:12 | users reload the page, which doubles the load | first test call, it fails, open again |
| 12:20:00 | the courier is back, the shop isn't: the queue is full of old requests | within 10 s a test succeeds, the breaker closes |

*Reading the table:* on the left a decoration ("arrives on Thursday") has stopped the sale, and the outage lasts longer than its cause. On the right most users notice nothing. The [lab](12_resilience_patterns_lab.ipynb) shows the curves for the retry storm and for the breaker.

## Common mistakes

- **No timeout,** or the library's default. Look it up for the HTTP client, the database driver and the connection pool.
- **An inner timeout that is longer than the outer one.** The caller is long gone, and the work continues.
- **Retrying without idempotency.** The timeout hit the answer, not the payment: charged twice.
- **Retries in every layer.** Browser, gateway, service and SDK multiply. Count your real attempts once.
- **Backoff without jitter.** The wave comes later, but it comes as a wave.
- **A breaker without a fallback,** or one breaker for all partitions.
- **A fallback that is more expensive than the normal path.** It turns a small failure into a big one.
- **Unlimited queues "so that nothing is lost".** Under overload they turn all answers into late answers.
- **Never tested.** Resilience that has never been switched on is a hope.

## Interview corner

**Q1. A dependency becomes slow instead of failing. Why is that worse, and what do you do?**

<details><summary>Answer</summary>

By Little's law, the requests in progress are rate × duration, so 400 per second at 10 s instead of 50 ms means 4,000 instead of 20. They use up threads and connections, and then unrelated requests fail as well: a cascading failure. I set a timeout from the measured 99.9th percentile, limit the open calls for this dependency (bulkhead), open a circuit breaker that also counts slow calls, and show a fallback.
</details>

**Q2. How do you retry correctly?**

<details><summary>Answer</summary>

Only temporary errors, only idempotent operations (or with an idempotency key), few attempts, exponential backoff with full jitter, inside the overall deadline, honouring `Retry-After`. Only in one layer, because attempts multiply, and with a budget of about 10 % of the normal traffic, so that a complete outage doesn't triple the load.
</details>

**Q3. Explain the circuit breaker. When would you not use one?**

<details><summary>Answer</summary>

Closed: calls pass and results are counted. When the failure rate is too high it opens, and calls fail at once. After a pause it is half-open and lets a few test calls through, which decide between closed and open. I wouldn't use one if there is no meaningful fallback and failures are fast anyway, or as a single breaker over many partitions, because it would cut off the healthy ones. For pure protection against retry load, a retry budget is simpler and has no second mode.
</details>

**Q4. The original fault is repaired, but the system doesn't recover. What's going on?**

<details><summary>Answer</summary>

Probably a metastable failure: queues are full of requests whose clients have given up, the clients retry, and the server does work nobody needs. I reduce the load at the entrance drastically, switch off retries, clear the queues or drop expired requests, and then raise the traffic step by step. Afterwards: retry budgets, short queues, deadlines that the server checks, load shedding.
</details>

**Q5. What does your checkout do when the payment provider is down?**

<details><summary>Answer</summary>

It never pretends success. Options: a second provider for *new* payments; or accept the order as "payment pending", keep it, and charge later with the same idempotency key, if the business accepts that some cards will be declined. For payments whose result is unknown after a timeout, I first ask the provider for the status or repeat with the same key. Switching to the second provider in that case could charge twice.
</details>

## Exercises

### Exercise 1 — how long until the standstill? (easy)

A service receives 150 requests per second. It has 3 servers with 100 threads each. Every request calls a rating service, which normally takes 40 ms. (a) How many threads are normally waiting for it? (b) The rating service begins to take 20 s, and there is no timeout. After how long is every thread blocked? (c) You introduce a timeout of 300 ms. How many threads are now blocked at most? (d) What does a bulkhead of 15 calls change?

<details><summary>Solution</summary>

- (a) 150 × 0.04 = **6 threads**.
- (b) 300 threads ÷ 150 per second = **2 seconds**.
- (c) 150 × 0.3 = **45 threads**, 15 % of all. The service survives, but every page is 300 ms slower.
- (d) At most 15 threads wait (5 % of all). The other calls immediately get the fallback, so most pages stay fast. A circuit breaker would remove even the 300 ms for the remaining ones.
</details>

### Exercise 2 — review the settings (medium)

A team shows you its configuration: the app waits 5 s and makes 3 attempts; the gateway waits 10 s and makes 3 attempts; the order service waits 8 s for the database and makes 4 attempts with a fixed pause of 1 s. All requests are repeated, including `POST /orders`. What is wrong, and what do you propose?

<details><summary>Solution</summary>

**Problems:**
1. The timeouts grow inwards. The app gives up after 5 s, while the gateway waits up to 10 s and the order service up to 4 × 8 + 3 = 35 s. Most work is done for nobody.
2. The attempts multiply: 3 × 3 × 4 = **36** database calls per tap in the worst case.
3. The fixed pause without jitter creates waves every second.
4. `POST /orders` without an idempotency key creates double orders.
5. There is no budget and no fallback.

**Proposal:** a deadline of 4 s, set by the gateway and passed on. Database timeout from the measured 99.9th percentile, for example 300 ms. The order service makes 2 attempts with full jitter and a 10 % budget. The gateway doesn't retry. The app retries once, on the user's tap or automatically for connection errors, with an idempotency key that stays the same. The app waits 5 s, a little longer than the deadline inside.
</details>

### Exercise 3 — plan the degradation (medium)

A news site's article page consists of: the article text, the comments, the weather box, the "most read" list, the login state with the subscription check, and advertising. For each part: how long do you wait, and what is shown when the source fails?

<details><summary>Solution</summary>

| Part | Timeout | Fallback |
|---|---|---|
| article text | 1 s | an older version from the cache or CDN; without the text there is no page, so invest here |
| comments | load separately, 2 s | "Comments are currently unavailable"; never delays the article |
| weather | 200 ms | leave the box out |
| most read | 200 ms | the last stored list, even if it is an hour old |
| subscription check | 300 ms | the interesting case: **fail open** and show the article. Some people read for free for ten minutes, which is better than locking out all paying readers |
| advertising | load separately | an empty space |

The subscription decision is a business decision. Prepare it, name the cost of both options, and let the business decide *before* the outage. For online banking the answer to the same question would be "fail closed".
</details>

### Exercise 4 — the incident (hard)

A ticket service handles 2,000 requests per second and normally receives 1,200. After a 30-second database failover, the database is healthy again, but five minutes later 95 % of the requests still time out. The servers run at 100 % CPU, the queue holds 120,000 requests, clients have a timeout of 3 s and make up to 4 attempts immediately one after the other. Explain with numbers why it doesn't recover. What do you do in the next ten minutes, and what in the next month?

<details><summary>Solution</summary>

**Why:** a new request waits 120,000 ÷ 2,000 = **60 s**, but the client gives up after 3 s. So nearly all work goes into requests that nobody is waiting for. Every failed request comes up to 4 times: 1,200 × 4 = **4,800 per second** against a capacity of 2,000. The queue grows, and the database failover no longer plays any role.

**Next ten minutes:**
1. Limit the traffic at the load balancer to about 1,000 per second (below capacity), refuse the rest with `503` and `Retry-After`.
2. Clear the queue by restarting the servers one group after the other, or drop everything older than 3 s. These requests are lost anyway.
3. If possible, switch off the retries in the clients by configuration.
4. When the answer times are normal, raise the limit in steps: 1,000, 1,500, unlimited.

More servers help only if they are ready within minutes and raise the capacity above 4,800 per second, and the database must be able to take that too.

**Next month:**
- a limit for the queue: at most 2 s of work = 4,000 requests, then `503`;
- a deadline in every request, and the server drops expired ones;
- clients: backoff with full jitter, at most 2 attempts, a budget of 10 %. The worst case is then 1,320 per second, below the capacity;
- importance: buying before browsing;
- a load test *beyond* the breaking point, with a failover in the middle, and the ten-minute plan above as a written runbook.
</details>

## Recap

- Slow dependencies are worse than dead ones: open requests = rate × duration, and they take everything else down with them.
- Every call needs a timeout from measured values, every request a deadline that is passed on. A timeout means "unknown", not "failed".
- Retry only temporary errors of idempotent operations, with backoff, **jitter** and a **budget**, in one layer.
- A retry storm can keep a system down after the cause is gone. Less load and empty queues get it out.
- Breakers stop hopeless calls; bulkheads limit the damage; both need a fallback.
- Under overload, refuse early, cheaply and by importance. Decide on the fallback for each dependency before the failure, and test it.

## Go deeper

- [Timeouts, retries, and backoff with jitter (Amazon Builders' Library)](https://aws.amazon.com/builders-library/timeouts-retries-and-backoff-with-jitter/) — the best short text on sections 2 to 4, from practice.
- [Using load shedding to avoid overload (Amazon Builders' Library)](https://aws.amazon.com/builders-library/using-load-shedding-to-avoid-overload/) — goodput, short queues, priorities and how to test beyond the limit.
- [Addressing Cascading Failures (Google SRE book, chapter 22)](https://sre.google/sre-book/addressing-cascading-failures/) — how failures spread, deadline propagation, and what to do in the middle of one.
- [Metastable Failures in the Wild (OSDI '22)](https://www.usenix.org/conference/osdi22/presentation/huang-lexiang) — a study of public incidents that kept themselves alive.
- [CircuitBreaker (Martin Fowler)](https://martinfowler.com/bliki/CircuitBreaker.html) — the classic description of the pattern.
- [Resilience4j — CircuitBreaker](https://resilience4j.readme.io/docs/circuitbreaker) — all settings of a real implementation, including slow calls and the minimum number of calls.

**Next:** [lesson 13 — Observability](13_observability.md).
