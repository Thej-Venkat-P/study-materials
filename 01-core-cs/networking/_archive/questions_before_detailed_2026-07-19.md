<!-- kb_id: cs-net-interview-v2 | version: 2.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Networking

**Count:** 25

### Q1. OSI vs TCP/IP models?
**Level:** Basic  
**Tags:** osi  
**Answer:** OSI 7 conceptual layers; TCP/IP 4 practical. Map HTTP→App, TCP→Transport, IP→Internet.

**Self-check:** Name devices at L2 vs L3.

### Q2. TCP vs UDP?
**Level:** Basic  
**Tags:** tcp  
**Answer:** TCP reliable ordered connection; UDP datagram best-effort low overhead.

**Self-check:** 3 UDP use cases.

### Q3. HTTP methods & idempotency?
**Level:** Basic  
**Tags:** http  
**Answer:** GET safe/idempotent; PUT idempotent; POST often not; DELETE idempotent ideally.

**Self-check:** Why idempotency matters for retries?

### Q4. What does TLS provide?
**Level:** Basic  
**Tags:** https  
**Answer:** Confidentiality, integrity, authentication (certs). Mitigates eavesdropping/tampering.

**Self-check:** What is cert chain?

### Q5. DNS resolution steps?
**Level:** Intermediate  
**Tags:** dns  
**Answer:** Stub→recursive resolver→root/TLD/authoritative; caches TTLs.

**Self-check:** Where can DNS fail?

### Q6. TCP 3-way handshake?
**Level:** Intermediate  
**Tags:** handshake  
**Answer:** SYN, SYN-ACK, ACK establishes connection state & sequence numbers.

**Self-check:** What is TIME_WAIT?

### Q7. REST constraints (practical)?
**Level:** Intermediate  
**Tags:** rest  
**Answer:** Resource URIs, uniform interface, stateless requests, JSON common — not a strict RFC checklist in interviews.

**Self-check:** Design /users/{{id}}/orders.

### Q8. When gRPC?
**Level:** Intermediate  
**Tags:** grpc  
**Answer:** Internal services needing speed, streaming, codegen contracts. Browser clients often stick to REST/JSON.

**Self-check:** Protobuf benefit?

### Q9. Latency vs bandwidth with example?
**Level:** Advanced  
**Tags:** latency  
**Answer:** 1Gbps link with 200ms RTT still feels slow for chatty RPCs; batching & connection reuse help.

**Self-check:** How CDN helps?

### Q10. HTTP/1.1 vs HTTP/2?
**Level:** Advanced  
**Tags:** http2  
**Answer:** H1 sequential/head-of-line per connection; H2 multiplexed binary frames on one connection.

**Self-check:** Head-of-line blocking leftover?

### Q11. L4 vs L7 load balancing?
**Level:** Advanced  
**Tags:** lb  
**Answer:** L4 by IP/port; L7 by HTTP path/headers — can route /api smartly.

**Self-check:** Sticky sessions tradeoff?

### Q12. What is QUIC/HTTP3 aiming to fix?
**Level:** Stretch  
**Tags:** quic  
**Answer:** Faster connection setup, less HOL blocking by moving to UDP-based transport with streams.

**Self-check:** When still use H2?

### Q13. Name common HTTP status codes.
**Level:** Intermediate  
**Tags:** status  
**Answer:** 200 OK, 201 Created, 204 No Content, 301/302 redirects, 400/401/403/404, 429, 500/502/503.

**Self-check:** 401 vs 403?

### Q14. What is CORS?
**Level:** Intermediate  
**Tags:** cors  
**Answer:** Browser security restricting cross-origin requests unless server allows via headers.

**Self-check:** When matter for DS apps?

### Q15. Timeouts, retries, idempotency?
**Level:** Advanced  
**Tags:** timeouts  
**Answer:** Always set timeouts; retry only idempotent ops with backoff+jitter; use idempotency keys for payments.

**Self-check:** Retry storm?

### Q16. Well-known ports?
**Level:** Basic  
**Tags:** port  
**Answer:** 80 HTTP, 443 HTTPS, 22 SSH, 53 DNS, 5432 Postgres.

**Self-check:** What is a port?

### Q17. How do network partitions relate to CAP?
**Level:** Advanced  
**Tags:** cap-net  
**Answer:** Broken links between nodes force distributed DB tradeoffs.

**Self-check:** Example multi-AZ failure.

### Q18. WebSocket vs HTTP?
**Level:** Intermediate  
**Tags:** websocket  
**Answer:** Full-duplex persistent connection for realtime; HTTP request/response.

**Self-check:** Chat use case.

### Q19. At-least-once vs exactly-once delivery?
**Level:** Stretch  
**Tags:** rpc  
**Answer:** Networks duplicate; exactly-once needs idempotent handlers + dedupe store. Most systems at-least-once + idempotency.

**Self-check:** Why exactly-once hard?

### Q20. CDN purpose?
**Level:** Advanced  
**Tags:** cdn  
**Answer:** Cache static/edge content closer to users; reduce origin load & latency.

**Self-check:** What shouldn’t be CDN-cached blindly?

### Q21. DNS TTL tradeoffs?
**Level:** Intermediate  
**Tags:** dns-ttl  
**Answer:** Low TTL faster failover; high TTL less resolver traffic but slower change propagation.

**Self-check:** Blue/green cutover tip?

### Q22. Public vs private IP?
**Level:** Basic  
**Tags:** ip  
**Answer:** Private RFC1918 not routable on internet; NAT maps to public.

**Self-check:** Why NAT?

### Q23. TLS handshake high level?
**Level:** Advanced  
**Tags:** tls-handshake  
**Answer:** Agree cipher, authenticate server cert, derive session keys — then encrypted app data.

**Self-check:** What is SNI?

### Q24. REST vs GraphQL tradeoffs?
**Level:** Intermediate  
**Tags:** rest-vs-graphql  
**Answer:** REST simple/cacheable endpoints; GraphQL flexible queries but harder caching & abuse via deep queries.

**Self-check:** When GraphQL shines?

### Q25. Design an API rate limiter.
**Level:** Stretch  
**Tags:** design  
**Answer:** Token bucket/leaky bucket in Redis keyed by user; return 429; burst vs steady; distributed consistency.

**Self-check:** Where store counters?

