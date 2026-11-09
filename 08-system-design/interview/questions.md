<!-- kb_id: cs-sd-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — System Design

**Style:** beginner-detailed · **Count:** 10

Scalable systems building blocks.

### Q1. Functional vs non-functional requirements?
**Level:** Basic  
**Tags:** reqs

**Terms to know:**
- **NFR:** How well: latency, availability, consistency, cost.

**Answer:**
Functional = what features; NFR = quality constraints that drive architecture.

**Example:**
payments: <200ms p99, 99.99% availability

**Self-check:** List 4 NFRs.

### Q2. Why stateless app servers?
**Level:** Basic  
**Tags:** scale

**Terms to know:**
- **Stateless:** Server doesn't keep must-have session only in local memory.

**Answer:**
Any instance can handle any request → easy horizontal scale behind a load balancer. Store sessions in Redis/JWT carefully.

**Example:**
JWT access token

**Self-check:** Sticky sessions downside?

### Q3. Cache-aside pattern?
**Level:** Intermediate  
**Tags:** cache

**Terms to know:**
- **Cache-aside:** App checks cache; on miss load DB then fill cache.

**Answer:**
Speeds hot reads; you must handle TTL/invalidation and stampedes.

**Example:**
GET product → Redis → DB

**Self-check:** What is cache stampede?

### Q4. Message queue why?
**Level:** Intermediate  
**Tags:** queue

**Terms to know:**
- **Queue:** Buffer between producers and consumers.
- **Idempotent:** Safe to process twice.

**Answer:**
Absorb spikes, decouple services, retry work. At-least-once delivery means consumers must be idempotent.

**Example:**
send email job

**Self-check:** Exactly-once hard why?

### Q5. Strong vs eventual consistency?
**Level:** Intermediate  
**Tags:** consistency

**Terms to know:**
- **Eventual consistency:** Replicas converge later; brief staleness possible.

**Answer:**
Strong: always read latest (costlier). Eventual: higher availability/latency sometimes. Choose per feature.

**Example:**
bank ledger vs like count

**Self-check:** Read-your-writes?

### Q6. URL shortener sketch?
**Level:** Advanced  
**Tags:** case

**Terms to know:**
- **Base62:** Encode numbers with 0-9A-Za-z.

**Answer:**
Generate unique id → encode → store map short→long → redirect with cache; analytics async.

**Example:**
bit.ly style

**Self-check:** 301 vs 302?

### Q7. Rate limiting?
**Level:** Intermediate  
**Tags:** rate

**Terms to know:**
- **Token bucket:** Algorithm allowing bursts up to a capacity.

**Answer:**
Protect APIs; Redis counters; return 429; design for distributed consistency.

**Example:**
100 req/min/user

**Self-check:** Where store counters?

### Q8. CDN role?
**Level:** Basic  
**Tags:** cdn

**Terms to know:**
- **CDN:** Content Delivery Network—edge caches near users.

**Answer:**
Lower latency and origin load for static/media.

**Example:**
images/js at edge

**Self-check:** What not to cache blindly?

### Q9. Design RAG service briefly?
**Level:** Advanced  
**Tags:** ml

**Terms to know:**
- **RAG:** Retrieve docs then generate grounded answers.

**Answer:**
Ingest→chunk→embed→index→retrieve→rerank→LLM→cite; ACL; eval; cost controls.

**Example:**
enterprise wiki Q&A

**Self-check:** Main failure modes?

### Q10. Observability trio?
**Level:** Intermediate  
**Tags:** ops

**Terms to know:**
- **Metrics/logs/traces:** The three pillars of observability.

**Answer:**
Metrics for SLOs, logs for details, traces for latency across services.

**Example:**
p99 latency alert

**Self-check:** SLI vs SLO?

<!-- module_map: see ../README.md curriculum (15 modules) | updated 2026-07-26 -->
