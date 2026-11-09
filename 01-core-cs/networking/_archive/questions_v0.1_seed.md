<!-- kb_id: cs-net-interview | version: 1.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Networking
Levels: **Basic** · **Intermediate** · **Advanced** · **Stretch**
Cover answers, then use Self-check. Add new Qs at the bottom (append-only preferred).

### Q1. HTTP vs HTTPS?
**Level:** Basic  
**Tags:** HTTP  
**Answer:** HTTPS = HTTP over TLS: encryption, integrity, server auth (certs).

**Self-check:** What does a cert prove?

### Q2. TCP vs UDP?
**Level:** Basic  
**Tags:** TCP/UDP  
**Answer:** TCP: reliable, ordered, connection-oriented. UDP: datagram, low overhead, no delivery guarantee.

**Self-check:** When use UDP?

### Q3. What happens when you type a URL?
**Level:** Intermediate  
**Tags:** DNS  
**Answer:** DNS resolve → TCP(/TLS) → HTTP request → response; caches at browser/OS/resolver/CDN.

**Self-check:** Where can latency hide?

### Q4. REST vs gRPC?
**Level:** Intermediate  
**Tags:** APIs  
**Answer:** REST: resource HTTP APIs, often JSON. gRPC: protobuf + HTTP/2, streaming, strong contracts — common internally.

**Self-check:** Tradeoffs for public APIs?

<!-- superseded 2026-07-19 -->
