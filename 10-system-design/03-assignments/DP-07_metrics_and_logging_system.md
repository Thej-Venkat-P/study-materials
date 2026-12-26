# DP-07 · Metrics and logging system

**Combines:** lessons [01 — estimation](../01-fundamentals/01_estimation_and_latency_numbers.md), [07 — partitioning](../01-fundamentals/07_replication_partitioning_consistent_hashing.md), [09 — queues](../01-fundamentals/09_message_queues_and_streaming.md), [13 — observability](../01-fundamentals/13_observability.md), [15 — storage](../01-fundamentals/15_storage_and_data_platforms.md) and [17 — search](../01-fundamentals/17_search_systems.md) · Full design problem · Difficulty: hard · ~60 min · updated: 2026-12-26 · [how to use the assignments](assignments.md)

**Prompt.** [Lesson 13](../01-fundamentals/13_observability.md) *uses* a monitoring system. Now you build one: the internal platform on which all teams of a company store metrics and logs, look at dashboards and get alerts.

- **20,000 machines** run about 200 services. Each machine reports **1,000 time series** (one series = one metric name with one combination of labels) every **15 seconds**.
- Each machine writes **25 log lines per second** on average, 500 bytes each, with peaks of 3 times that.
- Engineers have 5,000 alert rules, each checked every 30 seconds.

Targets:
- **Alerts:** at most 1 minute from the measurement to the notification, *also while half the company is broken*.
- **Metrics:** visible within 30 s; kept 13 months to compare with last year. A dashboard of the last 24 hours loads in 1 s.
- **Logs:** searchable within 1 minute, for 14 days quickly and for 90 days somehow. A search in one service over one hour takes less than 5 s.
- **Loss:** a few lost log lines are acceptable if they are counted. A lost alert is not.
- **Isolation:** one team can't break the platform for the others.
- **Cost:** it matters. Say what you would *not* store.

Out of scope: traces, the choice of SLOs and thresholds (lesson 13), the drawing of charts.

**Deliver** (the minutes are a suggestion):
- requirements and estimates for metrics and logs separately (10 min);
- API and data model for both (8 min);
- one diagram with the write path, the read path and the alert path (10 min);
- deep dives: (a) storing time series, with cardinality and retention, (b) searching logs at a sensible price, (c) alerts that work during an outage (22 min);
- failure modes and trade-offs (10 min).

## Rubric

**Basics**

- [ ] Computes about 1.3 million points/s and 250 MB/s of logs, and does not multiply the metrics by a peak factor, because machines report on a schedule.
- [ ] Uses different storage for metrics and for logs, and explains why.
- [ ] Puts an agent on each machine that collects, batches and buffers on disk.
- [ ] Defines a retention time per kind of data.

**Solid**

- [ ] Explains why time series compress so well, and keeps recent data in memory with a log on disk against crashes.
- [ ] Downsamples old metrics, and shows with numbers how much it saves.
- [ ] Limits the number of series per team at the entrance, and says what happens above the limit.
- [ ] Buffers logs in an event log, so that a slow indexer or a peak loses nothing.
- [ ] Decides *what is indexed* in the logs, with the storage cost of the alternatives.

**Strong**

- [ ] Knows that averages of averages and averages of percentiles are wrong, and keeps count, sum and histogram buckets.
- [ ] Gives alerts a short path of their own, treats missing data as a signal, and has something outside the platform that watches it.
- [ ] Discusses churn: new series created by every deployment, even if the number of active series stays the same.

## Hints

<details><summary>Hint 1 — a nudge</summary>

Compute bytes per day for metrics and for logs. Which one is the money problem? Which one is the "many tiny things" problem?
</details>

<details><summary>Hint 2 — time series</summary>

A series reports every 15 seconds, and most values are equal or close to the one before. What do you store instead of the full time and the full value? Who asks for 15-second precision from last March?
</details>

<details><summary>Hint 3 — logs</summary>

An index of every word can be as large as the logs themselves, and most lines are never read. If you know the service and the hour, how many gigabytes are left? Could you simply read them all?
</details>

<details><summary>Hint 4 — the key idea for alerts</summary>

List everything that must work between "the error rate rises" and "the phone rings". Remove every component that is not needed. Who notices if this chain itself is dead?
</details>

## Reference outline

<details><summary>Reference outline (open after your attempt)</summary>

**1. Estimates** (1 day ≈ 10⁵ s)

| Metrics | Calculation | Result |
|---|---|---|
| Active series | 20,000 × 1,000 | 20 million |
| Points | 20 M ÷ 15 s | 1.33 M/s, flat |
| Raw size | 16 bytes per point | 2.1 TB per day |
| Compressed | 2 bytes per point | 0.27 TB per day |

| Logs | Calculation | Result |
|---|---|---|
| Lines | 20,000 × 25 | 500,000/s, peak 1.5 M/s |
| Bytes | × 500 | 250 MB/s, peak 750 MB/s |
| Per day, raw | 250 MB/s × 10⁵ s | 25 TB |
| Compressed (assume 10 : 1) | | 2.5 TB per day |

*What the numbers decide:* compressed, logs are about 10 times larger than metrics (2.5 against 0.27 TB per day). So logs are the cost problem. Metrics are millions of tiny appends, so they need memory and batching. Two systems, not one.

**2. API**

- `POST /v1/metrics` and `POST /v1/logs` — compressed batches from the agents
- `GET /v1/metrics/query?expr=…&from=…&to=…&step=60s`
- `GET /v1/logs?labels=service="cart"&contains=timeout&from=…&to=…&cursor=…`
- `PUT /v1/alert-rules/{id}` — rules live in the team's repository and are deployed like code

**3. Data model**

- *Series:* sorted labels → `series_id`, for example `{name="http_requests_total", service="cart", status="500"}`.
- *Index:* label → list of series IDs, the same inverted index as in [lesson 17](../01-fundamentals/17_search_systems.md).
- *Chunk:* `(series_id, start_time)` → a compressed run of points.
- *Logs:* a few labels (service, zone, level) plus time → a compressed block of lines.

**4. High-level design**

```mermaid
flowchart TD
    A["Agents on 20,000 machines<br/>batch, 1 GB disk buffer"] -->|"metrics"| GW["Metrics gateway<br/>limits per team"]
    A -->|"logs"| EL["Event log<br/>keeps 24 h"]
    GW --> ST[("Recent store<br/>20 nodes, 3 copies")]
    ST -->|"every 2 h"| O[("Object storage<br/>blocks, downsampled")]
    EL --> LW["Log writer"]
    LW --> O
    ST --> AE["Alert evaluators<br/>two zones"]
    AE --> AM["Notifier<br/>groups, removes doubles"]
    AM --> P["On-call phone"]
    AM -->|"heartbeat"| X["External watcher"]
    ST --> Q["Query service"]
    O --> Q
    Q --> D["Dashboards, log search"]
```

*Reading the diagram:* the alert path uses only the gateway, the recent store, the evaluators and the notifier. Object storage, the event log and dashboards may be down, and alerts still work. (Not drawn: a background job that downsamples and deletes old blocks.)

**5. Deep dive: storing time series**

**Compression.** Times are regular, so store the *change of the difference*, which is almost always 0. Values are close to the previous one, so store only the bits that differ. Facebook's [Gorilla](https://www.vldb.org/pvldb/vol8/p1816-teller.pdf) (2015) made this popular and cut its storage by a factor of 10; [Prometheus](https://prometheus.io/docs/prometheus/latest/storage/) reports 1–2 bytes per point.

**Write path.** Each point goes to three nodes, chosen by a hash of the series. A node appends it to a log on disk (against crashes) and to a chunk in memory. Every 2 hours the chunks become an unchangeable block in object storage. Sizing: 1.33 M × 3 = 4 M points/s. If one node takes 200,000/s in batches, that is **20 nodes** with 3 million series each; at an assumed 4 KB per series, 12 GB of memory. Series, not points, fill the memory.

**Cardinality.** [Lesson 13](../01-fundamentals/13_observability.md) explains why a user ID must not be a label. The platform must *enforce* it:
- a limit of active series per team. Above it, *new* series are refused with a clear error, and known series continue, so existing alerts still work;
- **churn:** if a label contains the container name, 5 deployments a day create 100 million new series per day, although only 20 million are active. Drop that label at the gateway unless a team needs it.

**Retention and downsampling.** Store fewer, wider points as data gets older:

| Precision | Kept for | Size |
|---|---|---|
| 15 s | 15 days | 4 TB |
| 5 min | 90 days | 4.1 TB |
| 1 h | 400 days | 1.5 TB |
| **Together** | | **about 10 TB** instead of 107 TB |

Each wide point keeps *minimum, maximum, sum and count* (8 bytes compressed). From sum and count you get correct averages; an average of averages is wrong. Percentiles can't be averaged either, so downsample the **histogram buckets** and compute the percentile afterwards. One year at 15 s would be 2 million points per line, and a screen has 2,000 pixels.

**6. Deep dive: log search**

| Option | Storage for 14 days | Search |
|---|---|---|
| Index every word (Elasticsearch style) | assume text + index = raw size, 2 copies: 700 TB on fast disks | any word in milliseconds |
| **Index only labels and time**, read the blocks | 35 TB in object storage | depends on the bytes read |

Decision: index labels only. This is the approach of [Grafana Loki](https://grafana.com/docs/loki/latest/get-started/overview/). Check it against the target: one service produces 900 GB ÷ 200 = 4.5 GB per hour. Twenty workers that each read 500 MB/s need **0.5 s**. One service over 24 hours is 108 GB, 11 s. The whole company over one hour is 900 GB, 90 s: allowed, but at low priority.

For "find this request ID", add a small **Bloom filter** per block (a compact test that says "surely not here" or "maybe"). It lets the search skip most blocks.

Less data is the best compression: drop debug lines at the agent, keep 10 % of the lines for successful requests, all errors, and mask personal data *before* it leaves the machine.

**7. Deep dive: alerts during an outage**

- Evaluators read the recent store directly. 5,000 rules ÷ 30 s = 170 small queries per second. Two evaluators in different zones run all rules, and the notifier removes the double alerts.
- Time: 15 s until the next measurement + 5 s transport + 30 s until the next check = 50 s.
- **Missing data is not "everything is fine".** Every rule states what "no data" means, and one general rule reports machines that went silent.
- **Grouping:** if a zone fails, 3,000 alerts become one message with a list.
- **Who watches the watcher?** One rule always fires. An independent service outside our infrastructure expects its signal every minute and calls somebody when it stops. Grafana Labs [describes such a setup](https://grafana.com/blog/2021/04/08/how-we-use-metamonitoring-prometheus-servers-to-monitor-all-other-prometheus-servers-at-grafana-labs/) (2021).
- The platform must not depend on what it watches: own network path, own login, own DNS entries.

**8. Failure modes**

| What breaks | Users see | Reaction |
|---|---|---|
| One recent-store node | nothing | two other copies; a new node reads the disk log |
| Object storage | no data older than 2 hours | alerts continue; nodes keep blocks until it is back |
| Log writer is slow | logs appear late | the event log holds 24 h; add writers |
| Event log is down | no new logs | agents buffer 1 GB each: 22 h at the average rate, 7 h at peak |
| A team logs in a loop | that team's lines are cut | limit per service, "dropped lines" is itself a metric |

**9. Trade-offs**

- Metrics skip the event log: a shorter alert path, but a complete failure of the recent store leaves a gap. Agents repeat the last minutes.
- Pull (the platform asks the machines) notices dead machines at once; push works better for short jobs and through firewalls. Either is fine with agents.
- Label-only logs are about 20 times smaller, and slow for questions without a service name. Keep a full index only for the few streams that need it, such as security events.
</details>

## Follow-up questions

**1. A dashboard with 100 lines over 24 hours takes 8 seconds. What do you check?**

<details><summary>Answer</summary>

First, how many series the query reads: 100 visible lines may be the sum of 100,000 series. If so, compute the sum in advance with a **recording rule** (a query that runs every minute and stores its result as a new series). Then the precision: 5,760 points per line are more than a screen shows. Then caching: yesterday's part doesn't change.
</details>

**2. Finance asks you to halve the cost. Where do you start?**

<details><summary>Answer</summary>

With the logs: 90 days × 2.5 TB = 225 TB, against about 10 TB of metrics. Measure which services write the most, and which lines no search ever returned. Sample the successful requests, turn "one line per event" into a counter, and move days 15–90 to a cheaper storage class. Halving the metrics would save almost nothing.
</details>

**3. May the audit log ("who read which customer record") use this platform?**

<details><summary>Answer</summary>

No. This platform may cut and lose lines, and many people can read it. An audit log needs the opposite: no loss, no changes, a retention time set by law and few readers. Write it in the same transaction as the action, or through an outbox, into its own append-only store.
</details>

## More practice

- [Gorilla: A Fast, Scalable, In-Memory Time Series Database (VLDB 2015)](https://www.vldb.org/pvldb/vol8/p1816-teller.pdf) — the compression scheme, and why recent data belongs in memory.
- [Monarch: Google's Planet-Scale In-Memory Time Series Database (VLDB 2020)](https://www.vldb.org/pvldb/vol13/p3181-adams.pdf) — regional storage, global queries, and few dependencies on purpose.
- [CLP: Efficient and Scalable Search on Compressed Text Logs (OSDI 2021)](https://www.usenix.org/conference/osdi21/presentation/rodrigues) — a third way between "index everything" and "read everything".
