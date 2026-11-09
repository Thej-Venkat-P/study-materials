<!-- kb_id: cs-net-v3 | version: 3.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Networking

**Style:** beginner-detailed · **Count:** 2

Core networking for interviews, explained simply.

### Q1. What happens when you type a URL into a browser?
**Level:** Intermediate  
**Tags:** http

**Terms to know:**
- **DNS:** System that translates domain names to IP addresses.
- **TLS:** Security layer providing encryption and server authentication for HTTPS.
- **HTTP:** Application protocol for requesting web resources.

**Answer:**
Rough sequence: 1) Browser parses URL. 2) DNS finds the server IP (using caches along the way). 3) TCP connection (and TLS handshake for HTTPS). 4) Browser sends an HTTP request. 5) Server responds with status/headers/body. 6) Browser renders HTML/CSS/JS and may fetch more resources. Interviews want this story with awareness of caching and failure points (DNS fail, TLS fail, 5xx).

**Example:**
https://example.com/app → DNS → TCP+TLS → GET /app → 200 HTML.

**Self-check:** Where can latency hide in this path?

### Q2. TCP vs UDP in plain English?
**Level:** Basic  
**Tags:** transport

**Terms to know:**
- **TCP:** Reliable, ordered, connection-oriented transport.
- **UDP:** Lightweight datagram transport without delivery guarantees.

**Answer:**
TCP is like a tracked delivery service: handshake, acknowledgments, retransmission, ordering—great for APIs and databases. UDP is like tossing postcards quickly: lower overhead, no guarantee—used when timely delivery matters more than perfect reliability (video, gaming) or when the app will retry (DNS).

**Example:**
HTTPS uses TCP. A live video call often uses UDP-based media protocols.

**Self-check:** Would you build a payments API on UDP? Why?

