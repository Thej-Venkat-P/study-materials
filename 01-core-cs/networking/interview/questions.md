<!-- kb_id: cs-net-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — Networking

**Style:** beginner-detailed · **Count:** 10

OSI/TCP, HTTP, DNS, APIs — same beginner-detailed style as Databases.

### Q1. What happens when you type a URL into a browser?
**Level:** Basic  
**Tags:** http

**Terms to know:**
- **DNS:** Resolves domain names to IP addresses.
- **TLS:** Encrypts the HTTP connection (HTTPS).
- **TCP:** Reliable transport for ordered byte streams.

**Answer:**
Browser resolves DNS → opens TCP (then TLS for HTTPS) → sends HTTP request → server responds → browser renders. Caching/CDN may short-circuit parts.

**Example:**
https://example.com/docs → GET /docs

**Self-check:** Where does TLS sit relative to TCP?

### Q2. TCP vs UDP in plain English?
**Level:** Basic  
**Tags:** transport

**Terms to know:**
- **TCP:** Connection-oriented, reliable, ordered.
- **UDP:** Connectionless, no delivery guarantee.

**Answer:**
TCP for correctness (web, DB); UDP for low latency where loss is OK (video, DNS queries often UDP).

**Example:**
video call uses UDP; checkout API uses TCP

**Self-check:** When choose UDP?

### Q3. What is HTTP and REST briefly?
**Level:** Basic  
**Tags:** http

**Terms to know:**
- **HTTP:** Application protocol: methods, status codes, headers, body.
- **REST:** Style using resources + HTTP verbs + stateless servers.

**Answer:**
HTTP is the wire protocol; REST is an API design style commonly implemented over HTTP.

**Example:**
GET /users/42 → 200 JSON

**Self-check:** Idempotent methods?

### Q4. DNS role?
**Level:** Basic  
**Tags:** dns

**Terms to know:**
- **A/AAAA record:** Maps name to IPv4/IPv6.
- **CNAME:** Alias to another name.

**Answer:**
Distributed naming system so clients find service IPs; caching and TTLs matter for outages/rollouts.

**Example:**
lookup api.example.com

**Self-check:** What is TTL?

### Q5. Load balancer vs reverse proxy?
**Level:** Intermediate  
**Tags:** lb

**Terms to know:**
- **Load balancer:** Distributes traffic across backends.
- **Reverse proxy:** Fronts servers (TLS, routing, caching).

**Answer:**
Often the same box does both: terminate TLS, route by path, health-check backends.

**Example:**
nginx in front of 3 app pods

**Self-check:** L4 vs L7?

### Q6. gRPC vs REST?
**Level:** Intermediate  
**Tags:** grpc

**Terms to know:**
- **gRPC:** RPC over HTTP/2 with protobuf.
- **Protobuf:** Compact binary schema.

**Answer:**
gRPC: typed contracts, streaming, efficient binary; REST/JSON: simpler browser/debug story. Pick per client needs.

**Example:**
internal microservice RPC

**Self-check:** Browser-native gRPC?

### Q7. Connection pooling why?
**Level:** Intermediate  
**Tags:** pool

**Terms to know:**
- **Connection pool:** Reuse open DB/HTTP connections.

**Answer:**
Handshakes are expensive; pools cut latency and protect backends from connection storms.

**Example:**
SQLAlchemy pool_size

**Self-check:** Pool exhaustion symptom?

### Q8. What is a CDN?
**Level:** Basic  
**Tags:** cdn

**Terms to know:**
- **Edge cache:** Cache near users.
- **Origin:** Source of truth server.

**Answer:**
Caches static/media at edges to cut latency and origin load; invalidation/TTL must be designed.

**Example:**
images.js at edge

**Self-check:** Cache-Control role?

### Q9. How does HTTPS authenticity work (high level)?
**Level:** Advanced  
**Tags:** tls

**Terms to know:**
- **Certificate:** Signed identity of a server.
- **CA:** Certificate Authority that browsers trust.

**Answer:**
Server presents a cert chain; client verifies signatures to a trusted CA and that the name matches—then keys exchange for encryption.

**Example:**
padlock in browser

**Self-check:** What is MITM?

### Q10. Networking issues that hit ML systems?
**Level:** Intermediate  
**Tags:** ml

**Terms to know:**
- **Timeout:** Request aborted after waiting too long.
- **Retry storm:** Clients retry and overload a sick service.

**Answer:**
Model APIs, feature stores, object storage—need timeouts, backoff, idempotency, and circuit breakers.

**Example:**
embedding service 504s

**Self-check:** Why naive retries hurt?

