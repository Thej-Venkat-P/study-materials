# Observability — seeing what a running system does, and being woken up only when it matters

**10 · System design › Fundamentals · Lesson 13** · ~80 min · Level: Core · Prerequisites: [lesson 04 — Caching](04_caching.md), [HTTP](../../02-core-cs/03-networking/05_http.md), [lesson 02 — Scalability, availability and reliability](02_scalability_availability_reliability.md) (SLI, SLO and SLA are recalled here) · updated: 2026-12-26

> **Companion lab:** [`13_observability_lab.ipynb`](13_observability_lab.ipynb) — a latency distribution with its percentiles, the tail under fan-out, why percentiles can't be averaged, and a burn-rate alert on a simulated week.
> **Assignment:** [SD-13 · Watching the login path of an online bank](../03-assignments/SD-13_observability.md).

## What you'll learn

- Decide when a question needs a **metric**, a **log** or a **trace**, and how to jump from one to the other.
- Choose what to measure with **RED** (services) and **USE** (resources).
- Read **percentiles**, and explain why averages mislead and why percentiles must not be averaged.
- Show in numbers how **fan-out amplifies the tail**, and name four ways to reduce it.
- Turn an availability target into an **error budget**, and write **burn-rate alerts** that page rarely and in time.
- Estimate what telemetry costs, and avoid the **cardinality** trap.
- Design a dashboard and an on-call routine that people can live with.

## Big picture

A patient comes to a hospital. The nurse first takes temperature, pulse and blood pressure: a few numbers, cheap to measure, comparable with yesterday. They say *that* something is wrong. Then the doctor follows a contrast liquid through the body with an X-ray to see *where* it gets stuck. Finally the doctor reads the patient's diary: "Tuesday, 14:10, took two pills, felt dizzy." That explains *why*.

A running system needs the same three things:

| | Hospital | System | Answers |
|---|---|---|---|
| **Metric** | temperature | a number over time: requests per second, error rate | *Is* something wrong? Since when? How bad? |
| **Trace** | contrast liquid | the path of one request through all services, with times | *Where* is it slow or broken? |
| **Log** | diary | a record of one event, with details | *Why* did it happen? |

**Monitoring** means watching for problems you thought of in advance ("alert me when the disk is full"). **Observability** means that you can also answer questions you did *not* think of ("why are only readers in Lisbon with an old app slow since nine o'clock?") from the data the system already sends, without shipping new code. The data is called **telemetry**.

**Running example.** *Folio* lends e-books for public libraries.

| Assumption | Value |
|---|---|
| Traffic | 200 requests per second on average, 600 at peak (3 × average) |
| System | 5 services with 4 copies (instances) each, one database, one partner that issues reading licences |
| Promise for success | 99.9 % of the requests succeed, measured over 30 days |
| Promise for speed | 99 % of the pages are ready within 1 second |

```mermaid
flowchart LR
    R["Reader's app"] --> G["Gateway"]
    G --> L["Loans service"]
    G --> C["Catalogue service"]
    L --> P["Licence partner"]
    L --> D[("Database")]
    G -.-> O["Telemetry collector"]
    L -.-> O
    C -.-> O
    O --> S[("Metrics, trace<br/>and log stores")]
```

Solid arrows are requests, dotted arrows are telemetry. The services send it in the background. If the collector is down, readers must not notice: telemetry may be lost, a loan may not.

## 1. Metrics, logs and traces: which one answers the question?

A **metric** is a number with a name, a few labels and a time. Example: "at 09:15 the loans service had answered 48,210 requests with status 200". Its size doesn't grow with traffic: a million requests still increase one counter. Three types cover almost everything:
- a **counter** only goes up (requests, errors); you look at how fast it grows;
- a **gauge** goes up and down (memory in use, queue length);
- a **histogram** counts how many values fell into each range, for example how many requests took 50 to 100 ms. Section 3 needs it.

A **log** is a record of one event. Write it as structured data (JSON), not as a sentence, so that a machine can search it:

```json
{
  "time": "2026-12-26T09:15:02.318Z",
  "level": "error",
  "service": "loans",
  "message": "licence request failed",
  "partner_status": 503,
  "attempt": 3,
  "duration_ms": 912,
  "trace_id": "4bf92f3577b34da6a3ce929d0e0e4736"
}
```

A **trace** follows one request. It consists of **spans**. A span is one piece of work with a start, an end and a parent ("loans service, borrow book, 940 ms, called by the gateway"). The first service creates a **trace ID**, and every service passes it on with its calls, usually in the HTTP header `traceparent`, which is a [W3C standard](https://www.w3.org/TR/trace-context/). So all spans, and all log lines, of one request carry the same ID.

| | Metric | Log | Trace |
|---|---|---|---|
| Best question | how many, how fast, since when? | what exactly happened here? | which step took the time? |
| Cost grows with | number of label combinations | number of events × size | number of requests × spans kept |
| Good for alerts | **yes**: cheap, fast, complete | rarely | no |
| Weak point | no detail about one request | slow and expensive to search | usually only a sample is kept |

The three are strongest together. A typical search goes from cheap to detailed:

```mermaid
sequenceDiagram
    participant E as Engineer
    participant M as Metrics
    participant T as Traces
    participant L as Logs
    M->>E: page, loans fail with burn rate 20
    E->>M: split by endpoint and version
    M-->>E: only "borrow", since 09:02
    E->>T: failed "borrow" traces after 09:02
    T-->>E: 900 ms spent in the licence call
    E->>L: log lines with this trace ID
    L-->>E: partner answers 503, three attempts
```

**What to use in practice.** [OpenTelemetry](https://opentelemetry.io/docs/concepts/signals/) is the vendor-neutral standard for producing all three. You instrument the code once and can change the store behind it. As of December 2026 its traces, metrics and logs are in wide use, and a fourth signal, **profiles** (which line of code burns the CPU), is still marked *alpha*.

## 2. What to measure: RED and USE

Two short checklists tell you which of the thousands of possible numbers matter.

**RED — for every service** (from [Tom Wilkie](https://grafana.com/blog/2018/08/02/the-red-method-how-to-instrument-your-services/)). It describes what the *caller* feels:
- **Rate:** requests per second;
- **Errors:** how many of them fail;
- **Duration:** how long they take, as a distribution.

**USE — for every resource** (from [Brendan Gregg](https://www.brendangregg.com/usemethod.html)). A resource is something that can be full: CPU, memory, disk, a connection pool. USE describes what the *machine* feels:
- **Utilisation:** how busy is it, in percent?
- **Saturation:** how much work is *waiting* for it?
- **Errors:** how often does it fail?

| Folio | RED tells you | USE tells you |
|---|---|---|
| Loans service | 80 requests/s, 0.02 % errors, p99 = 400 ms | — |
| Its database connection pool | — | 100 % utilised, 35 requests waiting, 0 errors |

RED finds the symptom ("loans got slow"), USE finds the cause ("everybody waits for a database connection"). Saturation is the most useful and most forgotten of the three: a pool at 100 % with nobody waiting is well used; a pool at 100 % with a queue is a problem.

Google's **four golden signals** (latency, traffic, errors, saturation) are RED plus saturation.

**Measure the business too.** "Books borrowed per minute" finds failures that no server reports, such as a button that vanished in the new app version.

## 3. Percentiles, and why averages mislead

**Latency** is the time one request takes. Its average hides exactly what you are looking for. The [lab](13_observability_lab.ipynb) simulates 200,000 requests: 97 % take about 40 ms, and 3 % hit something slow. Then a storage node gets worse, for those 3 % only:

| | Average | p50 | p95 | p99 |
|---|---|---|---|---|
| Before | 55 ms | 41 ms | 82 ms | **497 ms** |
| After | 92 ms | 41 ms | 82 ms | **1,863 ms** |

A **percentile** is a position in the sorted list. **p99 = 497 ms** means: 99 % of the requests took at most 497 ms, 1 % took longer. **p50** is the median, the normal case. The high percentiles are called the **tail**.

The average still says "under 100 ms, fine". The p99 says that one request in a hundred now takes almost two seconds. At 200 requests per second these are two unhappy requests *every second*. Look at p50 for the normal case, at p99 for the bad case, and at p99.9 for backends that many others call (section 4 shows why).

**Percentiles cannot be averaged.** Folio has several instances. If each one reports its own p99, the mean of these numbers has no meaning. In the lab, nine healthy servers have a p99 of about 90 ms and one broken server has 2,546 ms. The average of the ten is **336 ms**; the true p99 of all requests is **1,520 ms**. The same holds over time: the mean of 60 one-minute p99s is not the p99 of the hour.

The solution is the **histogram**. Each instance counts requests per range ("bucket"). Counts can be added across instances and minutes, and the percentile is computed at the very end. The price is accuracy: the answer is only as precise as the buckets are narrow. So put a bucket edge exactly at your target (here 1 second). Then "share of requests under 1 second" is an exact count and not an estimate.

## 4. Fan-out amplifies the tail

Folio's home page asks many backends at the same time and waits for all of them. This is called **fan-out**. The page is as slow as its *slowest* call. If each call is slow with probability p, and the page makes n independent calls:

```text
share of slow pages = 1 − (1 − p)ⁿ
```

| Parallel calls | each slow 1 % of the time | each slow 0.1 % of the time |
|---|---|---|
| 1 | 1 % | 0.1 % |
| 10 | 9.6 % | 1.0 % |
| 30 | 26 % | 3.0 % |
| 100 | **63 %** | 9.5 % |

The rare case of the backend is the normal case of the page. In a real Google service, reported in [The Tail at Scale](https://research.google/pubs/the-tail-at-scale/) (Dean and Barroso, 2013), one random leaf server answered within 10 ms at p99; waiting for *all* leaf servers took 140 ms at p99.

What can you do?

| Remedy | How | Cost |
|---|---|---|
| **Fewer calls** | batch them, cache them, store the page's data together | less flexible services |
| **Don't wait for everybody** | after a deadline, show the page without the recommendations | an incomplete page |
| **Hedged request** | no answer after the p95 time? Ask a second replica; the first answer wins | a few percent more load |
| **Fix the causes** | shorter queues, separate pools for slow and fast work, no heavy background jobs at peak | engineering time |

The same paper reports a hedging test: 1,000 keys were read from 100 servers, and a second request was sent after 10 ms. The p99.9 fell from **1,800 ms to 74 ms**, with only **2 %** more requests. Two conditions apply. The operation must be safe to repeat, and the slowness must be bad luck of one replica. If the whole system is overloaded, hedging pours oil on the fire. Timeouts and retries are the topic of [lesson 12](12_resilience_patterns.md) — resilience patterns.

## 5. SLOs and error budgets

Is an error rate of 0.05 % a problem? Without a promise nobody can say. Three terms make it precise:
- an **SLI** (service level *indicator*) is the measurement: good requests ÷ valid requests;
- an **SLO** (service level *objective*) is your internal target for it: 99.9 % over 30 days;
- an **SLA** (service level *agreement*) is a contract with a customer, usually looser than the SLO, with a penalty.

**100 % is the wrong target.** The reader's own Wi-Fi fails more often than that, and every further nine makes the system more expensive and slower to change. What remains below 100 % is the **error budget**, and it is there to be spent:

| SLO | Error budget | Complete outage allowed in 30 days |
|---|---|---|
| 99 % | 1 % | 7.2 hours |
| 99.9 % | 0.1 % | **43.2 minutes** |
| 99.95 % | 0.05 % | 21.6 minutes |
| 99.99 % | 0.01 % | 4.3 minutes |

Folio serves 200 × 86,400 × 30 = 518.4 million requests in 30 days, so its budget is **518,400 failed requests**. (This once we use the exact 86,400 seconds, because the minutes matter.)

The budget settles the old quarrel between "release faster" and "keep it stable" with a rule written down in advance. Budget left: release, experiment, migrate. Budget gone: only fixes and reliability work until the number is good again ([an example policy from Google](https://sre.google/workbook/error-budget-policy/)). At 99.99 % a human is too slow: 4.3 minutes are over before somebody has opened the laptop. So that target demands automatic failover: an SLO shapes the architecture.

**Measure the SLI near the user.** If the gateway is down, the loans service reports zero errors, because no request arrives. Measure at the load balancer or in the app, and count timeouts as failures.

## 6. Alerting on burn rates

An alert that wakes a person is called a **page**. A good page is *urgent*, *important* and *actionable*.

**Page on symptoms, not on causes.** "Readers get errors" is a symptom. "CPU at 90 %" is a possible cause: perhaps nobody suffers. Causes belong on the dashboard, or in a ticket for tomorrow. The exception is something that will *certainly* hurt soon, like a disk that will be full in four hours.

**Page on the speed at which the budget burns.**

```text
burn rate = observed error rate ÷ error budget
```

Burn rate 1 uses up the budget in exactly 30 days. For 99.9 %, an error rate of 1 % is burn rate 10: the budget is gone in 3 days. The naive rule "page if the error rate is above 0.1 % for 5 minutes" is burn rate 1 over 5 minutes, and it wakes people for nothing: these 5 minutes cost about 0.01 % of the budget.

The rules recommended in the [Google SRE workbook](https://sre.google/workbook/alerting-on-slos/) combine two windows each. The **long window** asks "is this significant?", the **short window** asks "is it still going on?". Both must be above the threshold.

| Action | Long window | Short window | Burn rate | Error rate at 99.9 % | Budget spent |
|---|---|---|---|---|---|
| Page | 1 hour | 5 minutes | 14.4 | 1.44 % | 2 % |
| Page | 6 hours | 30 minutes | 6 | 0.6 % | 5 % |
| Ticket | 3 days | 6 hours | 1 | 0.1 % | 10 % |

Where does 14.4 come from? Spending 2 % of a 30-day budget in one hour: 0.02 × 720 hours ÷ 1 hour = 14.4.

How fast do the rules react? The time is window × threshold ÷ burn rate:

| Problem | Burn rate | First page after | Budget would last |
|---|---|---|---|
| Everything fails | 1,000 | 52 seconds | 43 minutes |
| 10 % of the requests fail | 100 | 8.6 minutes | 7.2 hours |
| 1 % fail | 10 | 3.6 hours (the 6-hour rule) | 3 days |

Big fires page fast, small fires page late, and both page in time. In the lab's simulated week the naive rule pages 12 times and the burn-rate rules twice: for exactly the two real incidents.

```mermaid
flowchart TD
    A["New error-rate value"] --> B{"Burn rate above 14.4<br/>in 1 h and in 5 min?"}
    B -- yes --> P["Page somebody now"]
    B -- no --> C{"Burn rate above 6<br/>in 6 h and in 30 min?"}
    C -- yes --> P
    C -- no --> D{"Burn rate above 1<br/>in 3 d and in 6 h?"}
    D -- yes --> T["Open a ticket"]
    D -- no --> N["Do nothing"]
```

**When this is the wrong choice.** With 10 requests per hour, one failure is an error rate of 10 %, a burn rate of 100, and a page. For quiet services use longer windows, group several small services into one SLO, or send artificial test requests.

## 7. Cardinality and cost

Telemetry can cost as much as the system it watches. Let's estimate Folio's, with 1 day ≈ 10⁵ seconds and decimal units.

**Metrics.** Every combination of label values is one **time series**, stored separately. The number of combinations is the **cardinality**.
- Request counter: 5 services × 4 instances × 20 endpoints × 5 status classes = 2,000 series.
- Latency histogram: 5 × 4 × 20 × 14 (12 buckets, a sum and a count) = 5,600 series.
- Together 7,600 series. One value every 15 seconds at about 2 bytes ([Prometheus](https://prometheus.io/docs/prometheus/latest/storage/) reports 1–2 bytes per sample) is about **0.1 GB per day**.

Now somebody adds the label `user_id` "to help support". With 300,000 active readers who each touch 5 endpoints, the counter alone grows from 2,000 to at least **1.5 million** series, and the metrics store runs out of memory. This is the **cardinality explosion**. The rule: a label may only have a small, known set of values. User IDs, order IDs, e-mail addresses and full URLs belong in logs and traces.

**Logs.** 20 million requests per day × 5 services × one line of 500 bytes = **50 GB per day**, 1.5 TB in 30 days. That is 500 times the metrics.

**Traces.** 20 million × 10 spans × 500 bytes = **100 GB per day**, if you keep all. So you sample:

| Sampling | Decision | Good | Bad |
|---|---|---|---|
| **Head** | at the start: keep 1 % at random | simple and cheap, 1 GB per day | drops 99 % of the errors too |
| **Tail** | after the request is finished: keep all failed and slow ones, plus 1 % of the rest | you keep what you will look for | the collector must hold all spans of a request in memory until it is over |

Saving money, in the order in which it hurts least: remove debug logs in production, keep detailed data for days and summaries for months, move old logs to object storage ([lesson 15](15_storage_and_data_platforms.md)), sample successful requests, never sample errors. And never log passwords, tokens or card numbers. A log is copied to many places and read by many people.

## 8. Dashboards and on-call

**A dashboard answers questions from top to bottom.** One per service, the same layout everywhere:
1. Are readers happy? SLO, budget left, burn rate.
2. RED for the service: rate, errors, p50 and p99.
3. RED for everything it calls: database, licence partner.
4. USE for its resources: CPU, memory, pools, queues.
5. Vertical lines for every deployment and configuration change. The first question in most incidents is "what changed?".

A wall of 60 graphs is not observability.

**On-call** means that one person is reachable and responsible for a week or so. Design it like a system:
- **Limit the load.** Google's SRE book calculates about 6 hours of work per incident, root cause and follow-up included, and therefore at most [two incidents per 12-hour shift](https://sre.google/sre-book/being-on-call/).
- **Every page links to a runbook:** what this alert means, how to check it, how to make it stop.
- **First stop the damage, then search for the cause.** Roll back, switch the feature off, move traffic away.
- **Write a blameless postmortem.** What happened, why did the system allow it, which changes prevent it? Naming a guilty person teaches people to hide mistakes.
- **Review the pages every week.** A page that needed no action gets fixed, turned into a ticket or deleted.

## Visualize it

One slow "borrow" request, drawn as a trace. Each bar is a span. Time runs from left to right, in milliseconds.

```mermaid
gantt
    title One borrow request, 980 ms in total
    dateFormat x
    axisFormat %L
    section Gateway
    borrow request (980 ms)         :active, 0, 980
    section Loans
    check reader account (30 ms)    :10, 40
    reserve copy in database (25 ms) :40, 65
    licence attempt 1, 503 (300 ms) :crit, 65, 365
    licence attempt 2, 503 (300 ms) :crit, 385, 685
    licence attempt 3, ok (270 ms)  :685, 955
    section Catalogue
    load book details (40 ms)       :10, 50
```

**Reading the plot:** the database, the first suspect in every meeting, needs 25 ms. Of the 980 ms, 870 are spent in three calls to the licence partner, one after the other. Now the discussion is about the right things: a shorter timeout, a second partner, or "borrow now, fetch the licence in the background". The [companion lab](13_observability_lab.ipynb) adds the plots for sections 3, 4 and 6.

## Common mistakes

- **Showing only averages.** The average hides the tail. Show p50 and p99 next to each other.
- **Averaging percentiles** across servers or minutes. The result means nothing. Add histogram counts, then compute the percentile.
- **Paging on causes.** "CPU high" wakes people while users are happy, and stays silent when users suffer for another reason. Page on the SLO.
- **Putting IDs into metric labels.** One label with a million values creates a million series.
- **Logging sentences instead of fields.** "User 17 failed after 3 tries" is hard to search. Write JSON with fixed field names and a trace ID.
- **Measuring only the successful requests' latency, or mixing them.** Errors are often very fast (rejected at once) and make the p99 look *better* during an outage. Record latency separately for successes and failures.
- **Letting a load test wait politely.** If the test sends the next request only after the last answer, a 10-second freeze is counted as one slow request instead of thousands. Send at a fixed rate. (This error is called *coordinated omission*.)
- **No telemetry about the telemetry.** If the metrics pipeline dies, all graphs are quiet. Alert when expected data is missing.

## Interview corner

**Q1. Your p50 is flat, but p99 doubled. What do you look at?**

<details><summary>Answer</summary>

A minority of the requests is affected, so I look for what they have in common. I split the p99 by endpoint, instance, region, customer size and version. One bad instance or one shard is a frequent answer. Typical causes: garbage-collection pauses, lock waits, a cache with more misses, retries to a slow dependency, a full connection pool. Then I open a few slow traces and compare them with fast ones.
</details>

**Q2. Why can't you average p99 values, and what do you do instead?**

<details><summary>Answer</summary>

A percentile is a position in a sorted list, and the separate lists are gone once only their p99 is kept. The average also ignores how many requests each server had. Instead every server exports a histogram with the same buckets. I add the counts and compute the percentile from the sum. The error is limited by the width of the bucket, so I put bucket edges at the SLO threshold.
</details>

**Q3. Explain error budgets to a product manager.**

<details><summary>Answer</summary>

We promise that 99.9 % of the requests work. So 0.1 % may fail, about 43 minutes of complete outage per month. That is our budget. As long as we have budget left, we release fast and take risks. When it is used up, we stop releasing features and make the system stable first.
</details>

**Q4. Design the alerting for a service with a 99.9 % SLO.**

<details><summary>Answer</summary>

I alert on the burn rate of the error budget. A page when the burn rate is above 14.4 over one hour *and* over 5 minutes (2 % of the monthly budget in an hour), a page above 6 over 6 hours and 30 minutes, and a ticket above 1 over 3 days and 6 hours. The long window filters short blips, the short window ends the alert soon after the repair. A complete outage pages in about a minute. A second SLO covers latency in the same way: a request slower than 1 second counts as bad. For low traffic I lengthen the windows or add synthetic requests.
</details>

**Q5. One page calls 50 services in parallel, each with a p99 of 100 ms. What is the page's latency?**

<details><summary>Answer</summary>

If the calls are independent, 1 − 0.99⁵⁰ ≈ 40 % of the pages wait longer than 100 ms, so 100 ms is roughly the page's 60th percentile, not its 99th. To give the *page* a p99 of 100 ms, each service must reach 100 ms at about p99.98 (0.99^(1/50) = 0.9998). Realistic answers: fewer calls, a deadline with partial results, hedged requests, or data prepared in advance.
</details>

## Exercises

### Exercise 1 — which signal first? (easy)

For each question, name the best first signal (metric, log or trace): (a) Did the error rate go up after yesterday's release? (b) Why was loan 88231 rejected? (c) Which of the six services makes the checkout slow? (d) Will the disk be full before Monday? (e) How many people used the "extend loan" button last month?

<details><summary>Solution</summary>

- (a) **Metric**: a rate over time, with the version as a label.
- (b) **Log**: one event with its details. Search by the loan ID, a field that must *not* be a metric label.
- (c) **Trace**: compare the spans of slow checkouts.
- (d) **Metric**: a gauge and its trend.
- (e) A **metric** (counter) is enough for "how many clicks". "How many different *people*" needs events with a user ID, that is logs or, better, the analytics data of [lesson 15](15_storage_and_data_platforms.md).
</details>

### Exercise 2 — spend the budget (easy)

A service has an SLO of 99.5 % over 30 days. (a) How many minutes of complete outage are allowed? (b) On day 3 it was completely down for 54 minutes. Which share of the budget is gone? (c) Since then 1 % of all requests fail. What is the burn rate, and how many days will the *rest* of the budget last?

<details><summary>Solution</summary>

- (a) 0.5 % of 43,200 minutes = **216 minutes**.
- (b) 54 ÷ 216 = **25 %**.
- (c) Burn rate = 1 % ÷ 0.5 % = **2**. A full budget would last 30 ÷ 2 = 15 days, so 75 % of it lasts **11.25 days**. This must be repaired this week, but nobody has to get up at night.
</details>

### Exercise 3 — the label that looks harmless (medium)

A team wants a latency histogram with 14 series per label combination and these labels: 12 instances, 30 endpoints, 5 status classes, 200 countries, 40 app versions. How many series is that at most? Which labels do you keep, and where does the rest of the information go?

<details><summary>Solution</summary>

12 × 30 × 5 × 200 × 40 × 14 = **201.6 million** series at most. Even if only 1 % of the combinations occur, 2 million remain: far too many for one histogram.

Keep instance, endpoint and status class: 12 × 30 × 5 × 14 = 25,200 series. Put country and app version on a **counter** without instance and endpoint (200 × 40 × 5 = 40,000 series at most, and in practice perhaps the 10 newest versions, the rest as "other"). Everything finer goes into the traces, where a field with many values costs nothing extra.
</details>

### Exercise 4 — observability for a new feature (hard)

Folio adds "read aloud": the app asks for an audio version of a page, a GPU service creates it in about 2 seconds, and the result is cached. Design the observability: two SLIs with targets, the most important metrics, what a trace contains, one page and one ticket.

<details><summary>Solution</summary>

- **SLIs.** Success: share of requests that deliver playable audio, target 99.5 % (new feature, no money involved). Speed: share of requests where playback starts within 4 seconds, target 95 %. Measured **in the app**, because "the server sent a file" doesn't mean "the reader hears something". Cache hits and misses are recorded separately: with a 90 % hit ratio a mixed p50 would hide a dead GPU service.
- **Metrics.** RED for the audio API, split by hit or miss. USE for the GPU service: utilisation, **length and age of the queue** (saturation, the earliest warning), out-of-memory errors. Cache hit ratio. Business: minutes listened per day.
- **Trace.** App → gateway → cache lookup → queue wait → generation → upload → first audio byte. Queue wait must be its own span; otherwise "generation is slow" and "too few GPUs" look the same.
- **Page.** Burn rate of the success SLO above 14.4 over 1 hour and 5 minutes: 7.2 % failed requests at 99.5 %.
- **Ticket.** Queue age above 2 seconds for 30 minutes during the day: add capacity, nobody has to wake up.
- **Privacy.** Log the page ID and the length, not the text and not who reads which book.
</details>

## Recap

- Metrics say *that*, traces say *where*, logs say *why*. A shared trace ID connects them.
- RED for services, USE for resources, plus one business number.
- Look at p50 and p99. Averages hide the tail, and percentiles can't be averaged: add histograms.
- Fan-out turns the backend's rare case into the page's normal case: 1 − (1 − p)ⁿ.
- An SLO creates an error budget. The budget decides between speed and stability, and its burn rate decides who is woken up.
- Page on symptoms with a long and a short window. Causes go on the dashboard.
- Labels need few values. Logs and traces are the big costs, so sample successes and keep errors.

## Go deeper

- [Google SRE workbook — Alerting on SLOs](https://sre.google/workbook/alerting-on-slos/) — how the burn-rate rules are derived, step by step, with precision and detection time.
- [Google SRE book — Monitoring distributed systems](https://sre.google/sre-book/monitoring-distributed-systems/) — the four golden signals, symptoms versus causes, and the philosophy of paging.
- [The Tail at Scale (Dean and Barroso, 2013)](https://research.google/pubs/the-tail-at-scale/) — why large systems have a tail and how hedged and tied requests cut it.
- [OpenTelemetry — Observability primer](https://opentelemetry.io/docs/concepts/observability-primer/) — spans, traces, logs and metrics in the words of the standard you will use.
- [Prometheus — Histograms and summaries](https://prometheus.io/docs/practices/histograms/) — choosing buckets, computing quantiles, and why averaging them is wrong.
- [Brendan Gregg — The USE method](https://www.brendangregg.com/usemethod.html) — the checklist for resources, with examples for many kinds of hardware and software limits.

**Next:** [lesson 14 — Security fundamentals](14_security_fundamentals.md).
