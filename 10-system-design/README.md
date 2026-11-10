# 10 · System design

> **Status: being rebuilt.** Lessons marked *planned* aren't written yet. Progress is tracked in the [root README](../README.md), and every lesson follows the [lesson format](../README.md#how-lessons-work).

A repeatable interview method, the building blocks (with simulations that make the numbers tangible), 14 end-to-end case studies, and assignments with rubrics and reference links.

**Prerequisites:** [Databases](../02-core-cs/01-databases/README.md) and [networking](../02-core-cs/03-networking/README.md).
**Format:** Markdown with mermaid diagrams, plus notebook labs for estimation, caching, hashing, rate limiting and latency.

## Curriculum

### 01-fundamentals

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 00 | How to approach system design | Core | markdown | framework; what interviewers assess; time management; communication | planned |
| 01 | Estimation and latency numbers | Core | markdown + lab | powers of two; latency numbers; QPS/storage/bandwidth; peak vs average | planned |
| 02 | Scalability availability reliability | Core | markdown | vertical vs horizontal; statelessness; availability math (series/parallel); SLI/SLO/SLA; redundancy | planned |
| 03 | Load balancing and proxies | Core | markdown | L4 vs L7; algorithms; health checks; sticky sessions; reverse proxies; API gateways; global LB (mermaid) | planned |
| 04 | [Caching](01-fundamentals/04_caching.md) · [lab](01-fundamentals/04_caching_lab.ipynb) | Core | markdown + lab | where to cache; cache-aside, read-through, write-through, write-back; eviction; invalidation; stampedes; hot keys | ready |
| 05 | CDN and edge | Core | markdown | push vs pull; cache keys/TTLs; edge compute; media delivery | planned |
| 06 | Databases in system design | Core | markdown | SQL vs NoSQL decision matrix; access patterns; denormalisation; read replicas; polyglot persistence (→ DB track) | planned |
| 07 | Replication partitioning consistent hashing | Core | markdown + lab | replication lag; range/hash/directory partitioning; hot spots; rebalancing | planned |
| 08 | Consistency CAP and consensus | Core | markdown | consistency models; CAP/PACELC; quorums; leader election; Raft intuition; 2PC vs sagas; Lamport/vector clocks | planned |
| 09 | Message queues and streaming | Core | markdown | queues vs pub/sub vs logs; the Kafka model (diagram); delivery semantics; idempotent consumers; backpressure; DLQs; CDC/outbox | planned |
| 10 | API design | Core | markdown | REST conventions; offset vs cursor pagination; versioning; idempotency keys; gRPC/GraphQL trade-offs; webhooks | planned |
| 11 | Rate limiting | Core | markdown + lab | token/leaky bucket; fixed/sliding window; sliding log; distributed limiting with Redis | planned |
| 12 | Resilience patterns | Core | markdown | timeouts; retries with backoff + jitter (lab plot); circuit breakers (state diagram); bulkheads; load shedding; graceful degradation | planned |
| 13 | Observability | Core | markdown | logs/metrics/traces; RED/USE; tail latency (lab: p50/p95/p99 visual); SLO alerting; error budgets | planned |
| 14 | Security fundamentals | Core | markdown | authN vs authZ; sessions vs JWT; OAuth2/OIDC flows (mermaid); encryption; secrets; OWASP Top 10 briefly; multi-tenancy | planned |
| 15 | Storage and data platforms | Core | markdown | block/file/object storage; blob design; lake vs warehouse vs lakehouse (Delta/Iceberg); OLTP vs OLAP; columnar | planned |
| 16 | Batch and stream processing | Stretch | markdown | MapReduce; Spark DAGs; Flink/Kafka Streams; windows and watermarks; lambda vs kappa | planned |
| 17 | Search systems | Stretch | markdown | inverted index (visual); BM25 link; Elasticsearch shards/replicas; typeahead basics | planned |
| 18 | Microservices and architecture patterns | Core | markdown | monolith vs microservices vs modular monolith; service discovery; BFF; sidecars/mesh; event sourcing/CQRS; sagas; strangler fig | planned |

### 02-case-studies

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | URL shortener | Core | markdown |  | planned |
| 02 | Rate limiter service | Core | markdown |  | planned |
| 03 | Distributed key value store and cache | Core | markdown |  | planned |
| 04 | News feed | Core | markdown | fan-out on write vs read; the celebrity problem | planned |
| 05 | Chat and messaging | Core | markdown | WebSockets; presence; ordering; receipts | planned |
| 06 | Notification system | Core | markdown |  | planned |
| 07 | Video streaming platform | Core | markdown | upload/transcode pipeline; adaptive bitrate; CDN (Netflix/YouTube) | planned |
| 08 | Search autocomplete | Core | markdown |  | planned |
| 09 | Web crawler | Core | markdown |  | planned |
| 10 | Ride sharing and geospatial | Core | markdown | geohash/quadtree; matching | planned |
| 11 | Payment system | Core | markdown | ledgers; idempotency; reconciliation | planned |
| 12 | Distributed job scheduler | Stretch | markdown |  | planned |
| 13 | ML system recommendations | Core | markdown | candidate generation → ranking → re-ranking; feature store; online/offline | planned |
| 14 | LLM application platform | Core | markdown | RAG chatbot at scale; GPU serving; batching and caching; evals; guardrails; cost | planned |

### 03-assignments

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| — | [Assignments](03-assignments/assignments.md) | Core | markdown |  | started (SD-04) |

## Track files

- `interview.md` — interview questions with collapsible answers *(planned)*

## Sources and further study

Links are checked online before the track is marked complete.

- [System Design Primer](https://github.com/donnemartin/system-design-primer)
- [ByteByteGo blog](https://blog.bytebytego.com/)
- [Hello Interview — system design](https://www.hellointerview.com/learn/system-design/in-a-hurry/introduction)
- [Designing Data-Intensive Applications](https://dataintensive.net/)
- [Google SRE books](https://sre.google/books/)
- [AWS Well-Architected](https://aws.amazon.com/architecture/well-architected/)
- [Raft](https://raft.github.io/)
- [Jepsen](https://jepsen.io/)
- [Latency numbers every programmer should know](https://gist.github.com/jboner/2841832)
- [Scaling Memcache at Facebook (NSDI '13)](https://www.usenix.org/conference/nsdi13/technical-sessions/presentation/nishtala)
- [Netflix TechBlog](https://netflixtechblog.com/)
