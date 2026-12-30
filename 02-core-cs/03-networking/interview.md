# Networking — interview question bank

**02 · Core CS › 03 Networking › Interview bank** · 49 questions · Level: Core · updated: 2026-11-20

**How to use this bank.** 49 questions in 10 topic groups that follow lessons 01 to 10 of the track. Cover the answer, say yours out loud as if to an interviewer (60 to 90 seconds, with one concrete example), then open the answer and compare. Every question ends with the lesson that teaches it; go back there when your answer was thin. Each group runs from basic to harder, and the "Putting it together" group is where interviewers love to start. Defaults and product names (cloud services, browser behaviour, adoption of HTTP/3 and TLS versions) change; the answers describe the situation as of November 2026 and name the standard (RFC) where there is one. The lessons also have their own Interview corner and exercises for more practice.

---


## 1. Fundamentals and layers

**Q1. What is the difference between packet switching and circuit switching, and which does the Internet use?**

<details><summary>Answer</summary>

Circuit switching reserves a dedicated path for the whole call (the old telephone network): predictable, but idle capacity is wasted. Packet switching cuts data into packets that are forwarded independently and share links, which uses capacity efficiently and survives link failures but brings queueing delay, loss and reordering. The Internet is packet-switched, and TCP adds back the reliability that the network itself does not give.

Lesson: [01 · Networking fundamentals](01_networking_fundamentals.md)
</details>

**Q2. Explain bandwidth, latency and throughput. Why does a faster link not always make a page load faster?**

<details><summary>Answer</summary>

Bandwidth is the maximum rate of a link (bits per second); latency is the time for one bit or packet to get across (propagation, transmission, queueing and processing); throughput is what you actually achieve. Many page loads are limited by **round trips** (DNS, handshakes, request and response), not by bandwidth: ten times more bandwidth does not shorten a 100 ms round trip. Distance sets a floor, which is why CDNs and connection reuse help more than fatter pipes.

Lesson: [01 · Networking fundamentals](01_networking_fundamentals.md)
</details>

**Q3. Compare the OSI model and the TCP/IP model. Where do TLS, TCP, IP and Ethernet sit?**

<details><summary>Answer</summary>

OSI has seven layers (physical, data link, network, transport, session, presentation, application); TCP/IP collapses the top three into one application layer and the bottom two into a link layer, giving four or five layers. Ethernet and Wi-Fi are link layer, IP is the network layer, TCP and UDP are transport, and HTTP, DNS and similar protocols are application. TLS does not fit neatly: it runs on top of TCP and below HTTP, so people place it between transport and application (OSI layers 5 and 6).

Lesson: [01 · Networking fundamentals](01_networking_fundamentals.md)
</details>

**Q4. What is encapsulation? What does each layer add as data goes down the stack?**

<details><summary>Answer</summary>

Each layer wraps the data from the layer above with its own header (and sometimes a trailer): the application message gets a TCP or UDP header (ports, sequence numbers), that segment gets an IP header (source and destination addresses, TTL), and the packet gets a link-layer header (MAC addresses) and a checksum. The receiver unwraps in reverse order. Routers only look as high as the IP header, which is why they can forward anything.

Lesson: [01 · Networking fundamentals](01_networking_fundamentals.md)
</details>


## 2. IP addressing and routing

**Q5. How many addresses are in `192.168.10.0/26`, and how many hosts can it hold?**

<details><summary>Answer</summary>

A `/26` fixes 26 bits, leaving 6 host bits: 2^6 = 64 addresses. Traditionally the first (network) and last (broadcast) addresses are not usable for hosts, so 62 hosts. The range is `192.168.10.0` to `192.168.10.63`. Cloud providers reserve a few more addresses per subnet (about five), so check the provider's rule.

Lesson: [02 · IP addressing and routing](02_ip_addressing_and_routing.md)
</details>

**Q6. What are private IP addresses, and how does NAT let many devices share one public address?**

<details><summary>Answer</summary>

RFC 1918 reserves `10.0.0.0/8`, `172.16.0.0/12` and `192.168.0.0/16` for private use; they are not routable on the public Internet. A NAT device rewrites the private source address and port of outgoing packets to its own public address and a unique port, records the mapping, and reverses it for replies. It conserves IPv4 addresses and blocks unsolicited inbound traffic, but it breaks end-to-end addressing and complicates peer-to-peer and some protocols.

Lesson: [02 · IP addressing and routing](02_ip_addressing_and_routing.md)
</details>

**Q7. How does a router decide where to forward a packet?**

<details><summary>Answer</summary>

It looks up the destination address in its routing table and picks the entry with the **longest matching prefix** (the most specific route); a default route `0.0.0.0/0` catches the rest. It then decrements the TTL and forwards the packet to that route's next hop, rewriting the link-layer header for the next link. Routing protocols (OSPF inside a network, BGP between networks) fill the tables.

Lesson: [02 · IP addressing and routing](02_ip_addressing_and_routing.md)
</details>

**Q8. What happens, at the network level, when a laptop joins a Wi-Fi network and opens a web page?**

<details><summary>Answer</summary>

DHCP gives it an IP address, subnet mask, default gateway and DNS server. To send to an address outside its subnet it uses ARP to learn the gateway's MAC address, then sends frames to that MAC with the far IP as the destination. A DNS lookup comes first, then TCP and TLS handshakes and the HTTP request, with the router performing NAT for the private address.

Lesson: [02 · IP addressing and routing](02_ip_addressing_and_routing.md)
</details>

**Q9. What is IPv6 and why was it introduced? What changes for NAT?**

<details><summary>Answer</summary>

IPv6 uses 128-bit addresses (IPv4 has 32 bits, about 4.3 billion addresses, which are exhausted). It has a simpler fixed header, no router fragmentation, built-in autoconfiguration (SLAAC) and enough addresses for every device to have a global one, so NAT is not needed for address conservation. Firewalls are still needed, because global addresses are not the same as open ports. Most networks run dual stack during the long transition.

Lesson: [02 · IP addressing and routing](02_ip_addressing_and_routing.md)
</details>

**Q10. How does traceroute work?**

<details><summary>Answer</summary>

It sends packets with TTL 1, 2, 3 and so on. Each router decrements the TTL and, when it reaches zero, discards the packet and returns an ICMP "time exceeded" message revealing its address; the destination answers differently, which ends the trace. Timing each reply shows where delay appears. Some routers do not answer, so stars (`*`) are normal and do not always mean a failure.

Lesson: [02 · IP addressing and routing](02_ip_addressing_and_routing.md)
</details>


## 3. TCP and UDP

**Q11. TCP versus UDP: how do they differ and how do you choose?**

<details><summary>Answer</summary>

TCP gives a connection-oriented, reliable, ordered byte stream with flow and congestion control, at the cost of handshakes, retransmission delay and head-of-line blocking. UDP sends independent datagrams with no guarantees and almost no overhead. Use TCP when correctness matters (web, databases, file transfer); use UDP for latency-sensitive, loss-tolerant or custom-protocol traffic (DNS queries, real-time audio and video, games, and QUIC, which builds reliability on top).

Lesson: [03 · TCP and UDP](03_tcp_and_udp.md)
</details>

**Q12. Describe the TCP three-way handshake and say why it needs three steps.**

<details><summary>Answer</summary>

The client sends SYN with its initial sequence number; the server replies SYN-ACK with its own number and an acknowledgement; the client sends ACK. Both sides must learn and confirm each other's initial sequence number, which needs a message in each direction plus the final acknowledgement; two steps would leave the server unsure that the client received its number. It costs one round trip before data can flow.

Lesson: [03 · TCP and UDP](03_tcp_and_udp.md)
</details>

**Q13. How does TCP make delivery reliable?**

<details><summary>Answer</summary>

Every byte has a sequence number; the receiver acknowledges the highest in-order byte (cumulative ACKs, optionally SACK); the sender keeps a timer and retransmits unacknowledged data, and retransmits early on three duplicate ACKs (fast retransmit). A checksum detects corruption, and the receiver reorders segments and discards duplicates before handing the stream to the application.

Lesson: [03 · TCP and UDP](03_tcp_and_udp.md)
</details>

**Q14. What is the difference between flow control and congestion control?**

<details><summary>Answer</summary>

Flow control protects the **receiver**: it advertises a window of buffer space it can accept. Congestion control protects the **network**: the sender maintains a congestion window that grows by slow start and then additive increase, and shrinks multiplicatively on loss (AIMD). The sender may have in flight at most the smaller of the two windows.

Lesson: [03 · TCP and UDP](03_tcp_and_udp.md)
</details>

**Q15. What is TIME_WAIT, and why can many of them be a problem?**

<details><summary>Answer</summary>

After actively closing a connection, the side that sent the first FIN stays in TIME_WAIT for about twice the maximum segment lifetime (commonly 60 seconds on Linux). That guards against old duplicate segments confusing a new connection with the same addresses and ports, and ensures the final ACK can be resent. A client that opens huge numbers of short connections can run out of ephemeral ports; the cure is connection reuse (keep-alive, pooling), not removing the safety mechanism.

Lesson: [03 · TCP and UDP](03_tcp_and_udp.md)
</details>

**Q16. What is head-of-line blocking, and how do HTTP/2 and HTTP/3 deal with it?**

<details><summary>Answer</summary>

A lost packet in an ordered byte stream blocks delivery of everything behind it until it is retransmitted. HTTP/1.1 suffered it at the request level (one response at a time per connection); HTTP/2 multiplexes streams over one TCP connection but a lost TCP segment still stalls all streams; HTTP/3 over QUIC gives each stream independent delivery on UDP, so loss affects only the streams whose packets were lost.

Lesson: [03 · TCP and UDP](03_tcp_and_udp.md)
</details>


## 4. DNS

**Q17. Walk through how a DNS lookup of `www.example.com` is resolved.**

<details><summary>Answer</summary>

The application asks the OS resolver, which checks its cache and the hosts file, then asks the configured recursive resolver. If that resolver has no cached answer, it asks a root server for `.com`'s name servers, a `.com` server for `example.com`'s name servers, and finally the authoritative server, which returns the record. Each answer is cached for its TTL, and the result is returned to the client.

Lesson: [04 · DNS](04_dns.md)
</details>

**Q18. Name the main DNS record types and what each is for.**

<details><summary>Answer</summary>

`A` and `AAAA` map a name to IPv4 and IPv6 addresses; `CNAME` makes one name an alias of another (not allowed at the zone apex alongside other records); `MX` names mail servers with priorities; `NS` delegates a zone to name servers; `TXT` holds free text such as SPF and domain-ownership proofs; `SOA` describes the zone, including negative-caching time; `PTR` maps an address back to a name; `SRV` and `CAA` describe service locations and permitted certificate authorities.

Lesson: [04 · DNS](04_dns.md)
</details>

**Q19. What is TTL, and why does a DNS change not take effect everywhere at once?**

<details><summary>Answer</summary>

TTL tells resolvers how long they may cache a record. Until the old record's TTL expires, resolvers that cached it keep returning it (and negative answers are cached too). To migrate a service, lower the TTL well before the change, make the change, then raise it again. A short TTL gives faster failover at the price of more queries and a stronger dependency on the DNS provider.

Lesson: [04 · DNS](04_dns.md)
</details>

**Q20. Recursive resolver versus authoritative server?**

<details><summary>Answer</summary>

An authoritative server holds the actual records for a zone and answers only for it. A recursive resolver works on behalf of clients: it finds the answer by querying authoritative servers (starting from the roots), caches results and returns them. Your ISP, company or a public service runs the recursive resolver; the zone's owner (or their DNS provider) runs the authoritative servers.

Lesson: [04 · DNS](04_dns.md)
</details>

**Q21. Can DNS be used for load balancing, and what are its limits?**

<details><summary>Answer</summary>

Yes: return several addresses (round-robin) or different addresses by location or health (geo and latency steering, health-checked records). Limits: answers are cached for the TTL, so changes and failover are slow, clients pick among addresses unpredictably, and DNS knows nothing about actual load. For fast, fine-grained balancing, put a load balancer behind the DNS name.

Lesson: [04 · DNS](04_dns.md)
</details>


## 5. HTTP

**Q22. What does idempotent mean, and which methods are idempotent?**

<details><summary>Answer</summary>

A request is idempotent if repeating it has the same effect on the server as sending it once. GET, HEAD, OPTIONS, PUT and DELETE are idempotent (GET, HEAD and OPTIONS are also safe, meaning read-only); POST and usually PATCH are not. It decides what clients and proxies may retry automatically; non-idempotent requests need an idempotency key.

Lesson: [05 · HTTP](05_http.md)
</details>

**Q23. Distinguish 401 from 403, 301 from 302, and 502 from 504.**

<details><summary>Answer</summary>

401: not authenticated (missing or invalid credentials); 403: authenticated but not permitted. 301: permanent redirect; 302: temporary (both may turn POST into GET; 308 and 307 preserve the method). 502: a proxy received an invalid response from the upstream server; 504: the proxy timed out waiting for it.

Lesson: [05 · HTTP](05_http.md)
</details>

**Q24. How does HTTP caching work (Cache-Control, ETag, 304)?**

<details><summary>Answer</summary>

The server marks responses with `Cache-Control` (`max-age`, `public`/`private`, `no-cache` meaning "revalidate", `no-store`). Once stale, a cache sends a conditional request with `If-None-Match` (the ETag) or `If-Modified-Since`; if nothing changed the server answers `304 Not Modified` without a body. `Vary` lists request headers that change the response so that caches key on them.

Lesson: [05 · HTTP](05_http.md)
</details>

**Q25. What are the main differences between HTTP/1.1, HTTP/2 and HTTP/3?**

<details><summary>Answer</summary>

HTTP/1.1: text, one outstanding request per connection (browsers open several), keep-alive. HTTP/2: binary framing, header compression, many multiplexed streams on one TCP connection, but TCP-level head-of-line blocking. HTTP/3: the same semantics over QUIC (UDP) with per-stream loss recovery, TLS 1.3 built in and faster connection setup and migration.

Lesson: [05 · HTTP](05_http.md)
</details>

**Q26. What is CORS and why does a request work in curl but fail in the browser?**

<details><summary>Answer</summary>

Browsers enforce the same-origin policy: a page from one origin (scheme, host, port) may not read responses from another unless the other server allows it with `Access-Control-Allow-Origin` and related headers; some requests are preceded by an `OPTIONS` preflight. curl is not a browser, so the check does not apply. The fix is on the API server, and CORS is not an authentication mechanism.

Lesson: [05 · HTTP](05_http.md)
</details>

**Q27. HTTP is stateless. How do login sessions work?**

<details><summary>Answer</summary>

After authentication the server sets a cookie holding an unguessable session ID (with `Secure`, `HttpOnly` and `SameSite`) and keeps the session data server-side in a store shared by all servers; or the client holds a signed token (for example a JWT) in an `Authorization` header that servers verify without a lookup. Sessions are easy to revoke; tokens avoid shared state but are hard to revoke before they expire.

Lesson: [05 · HTTP](05_http.md)
</details>


## 6. TLS and HTTPS

**Q28. How does the TLS 1.3 handshake work and what does it achieve?**

<details><summary>Answer</summary>

ClientHello (versions, cipher suites, key share, SNI, ALPN); ServerHello with the server's key share; both derive keys and the rest is encrypted; the server sends its certificate chain, a signature over the transcript (CertificateVerify) and Finished; the client verifies and sends Finished. One round trip gives confidentiality, integrity and server authentication, with forward secrecy from the ephemeral key exchange.

Lesson: [06 · TLS and HTTPS](06_tls_and_https.md)
</details>

**Q29. Why does TLS use both symmetric and asymmetric cryptography?**

<details><summary>Answer</summary>

Asymmetric cryptography (Diffie-Hellman key agreement, RSA or ECDSA signatures) lets strangers agree on a secret and prove identity in public, but is slow. Symmetric ciphers (AES, ChaCha20) are fast but need a shared key. TLS uses asymmetric operations once per connection and symmetric AEAD encryption for the traffic.

Lesson: [06 · TLS and HTTPS](06_tls_and_https.md)
</details>

**Q30. How does a browser decide to trust a website's certificate?**

<details><summary>Answer</summary>

It verifies the chain of signatures from the server's leaf certificate through intermediates to a root in its trust store, checks that every certificate is within its validity period, that the hostname matches a Subject Alternative Name, that nothing has been revoked, and (in browsers) that certificate-transparency evidence exists. A missing intermediate, expired certificate, wrong name or unknown issuer causes an error.

Lesson: [06 · TLS and HTTPS](06_tls_and_https.md)
</details>

**Q31. What is forward secrecy, and what is HSTS?**

<details><summary>Answer</summary>

Forward secrecy: session keys come from ephemeral Diffie-Hellman values, so stealing the server's long-term private key later does not reveal past traffic; TLS 1.3 always has it. HSTS (`Strict-Transport-Security`, RFC 6797) tells the browser to use only HTTPS for the host for a period, preventing SSL stripping and click-through of certificate errors; preload lists cover the first visit.

Lesson: [06 · TLS and HTTPS](06_tls_and_https.md)
</details>

**Q32. What is mutual TLS and where is it used?**

<details><summary>Answer</summary>

Both sides present certificates, so the server authenticates the client cryptographically as well as the reverse. It is used for service-to-service traffic (often automated by a service mesh), zero-trust internal networks, device identity and strict partner APIs. The cost is running a CA and issuing and rotating many certificates.

Lesson: [06 · TLS and HTTPS](06_tls_and_https.md)
</details>


## 7. APIs and real-time communication

**Q33. REST, gRPC and GraphQL: when do you choose each?**

<details><summary>Answer</summary>

REST (resource-oriented HTTP and JSON) for public, cacheable, easy-to-debug APIs. gRPC (protobuf over HTTP/2, generated clients, streaming, deadlines) for fast internal service-to-service calls. GraphQL when many clients need different shapes of data in one round trip, at the cost of N+1 risks, cost limits and harder HTTP caching.

Lesson: [07 · APIs: REST, gRPC, GraphQL and WebSockets](07_apis_rest_grpc_graphql_websockets.md)
</details>

**Q34. How would you paginate a large, frequently changing list in an API?**

<details><summary>Answer</summary>

Use cursor (keyset) pagination: the response includes an opaque cursor encoding the last item's sort key, and the next request asks for items after it using an indexed query. It stays fast at any depth and does not duplicate or skip rows when items are inserted or removed, unlike offset pagination, which also slows down on deep pages.

Lesson: [07 · APIs: REST, gRPC, GraphQL and WebSockets](07_apis_rest_grpc_graphql_websockets.md)
</details>

**Q35. Polling, long polling, SSE and WebSockets: how do you choose?**

<details><summary>Answer</summary>

Polling is simplest but wasteful and delayed; long polling holds a request open for near-real-time over plain HTTP. SSE is one-way server push over HTTP with automatic reconnection (good for feeds, progress and LLM token streams). WebSockets give full-duplex low-latency messaging (chat, collaboration, games) but are stateful: they need heartbeats, reconnection logic, an Origin check and a pub/sub layer to scale across servers.

Lesson: [07 · APIs: REST, gRPC, GraphQL and WebSockets](07_apis_rest_grpc_graphql_websockets.md)
</details>

**Q36. How do you receive webhooks safely?**

<details><summary>Answer</summary>

Verify the signature (HMAC of the raw body with a shared secret) and a timestamp; respond with 2xx quickly and process asynchronously from a queue; make handling idempotent using the event ID since delivery is at-least-once and unordered; serve over HTTPS; and use the provider's event list or replay to recover missed events.

Lesson: [07 · APIs: REST, gRPC, GraphQL and WebSockets](07_apis_rest_grpc_graphql_websockets.md)
</details>

**Q37. How does a WebSocket connection begin?**

<details><summary>Answer</summary>

With an HTTP/1.1 request carrying `Upgrade: websocket` and a `Sec-WebSocket-Key`; the server answers `101 Switching Protocols` and a `Sec-WebSocket-Accept` derived from the key. The same TCP connection then carries WebSocket frames in both directions (RFC 6455); use `wss://` so it runs over TLS.

Lesson: [07 · APIs: REST, gRPC, GraphQL and WebSockets](07_apis_rest_grpc_graphql_websockets.md)
</details>


## 8. Sockets and servers

**Q38. Why can a TCP `recv` return half of a message, and how do you handle it?**

<details><summary>Answer</summary>

TCP delivers a byte stream, not messages: `recv(n)` returns whatever is available up to `n` bytes, and the sender's `send` boundaries are not preserved. Protocols add framing (a length prefix or a delimiter such as the blank line ending HTTP headers) and the reader loops until it has the whole message. `recv` returning zero bytes means the peer closed.

Lesson: [08 · Socket programming lab](08_socket_programming_lab.ipynb)
</details>

**Q39. How does a server handle thousands of simultaneous connections?**

<details><summary>Answer</summary>

One thread or process per connection is simple but costs memory and context switches. Thread pools bound that cost; event loops (asyncio, Node.js, nginx) use non-blocking sockets with `epoll` or `kqueue` to serve many idle connections from a few threads. The practical ceilings are file-descriptor limits, memory and CPU, and CPU-heavy work must stay off the event loop.

Lesson: [08 · Socket programming lab](08_socket_programming_lab.ipynb)
</details>

**Q40. What are the differences when using UDP sockets?**

<details><summary>Answer</summary>

No `listen`, `accept` or `connect` handshake is required; you `sendto` and `recvfrom` with an address; each call is one datagram with its boundary preserved; nothing guarantees delivery or order, and a send to a closed port fails silently. Applications add timeouts, acknowledgements and sequence numbers, or choose TCP or QUIC.

Lesson: [08 · Socket programming lab](08_socket_programming_lab.ipynb)
</details>


## 9. Putting it together

**Q41. What happens when you type a URL into a browser and press Enter?**

<details><summary>Answer</summary>

The browser parses the URL and checks HSTS and its caches; DNS resolves the host (browser, OS and resolver caches, else recursion through root, TLD and authoritative servers); packets go via the default gateway (ARP, NAT, hop-by-hop routing) to the server or CDN edge; TCP (or QUIC) and the TLS 1.3 handshake follow, with certificate verification; the HTTP request is sent; CDN, load balancer and application produce the response; the browser parses the HTML, fetches sub-resources and renders.

Lesson: [09 · What happens when you type a URL](09_what_happens_when_you_type_a_url.md)
</details>

**Q42. A page is slow. How do you find where the time goes?**

<details><summary>Answer</summary>

Use the browser's Network tab breakdown (queueing, DNS, connection, SSL, waiting for the first byte, download) for the slow requests, and confirm with `dig`, `curl -w` timings and `openssl s_client`. Long DNS or connect points at resolvers, distance or loss; long waiting at the server, its database or a distant origin; long download at size, compression or bandwidth. Then check server-side traces and the CDN hit rate.

Lesson: [09 · What happens when you type a URL](09_what_happens_when_you_type_a_url.md)
</details>

**Q43. How many round trips does a cold HTTPS request need before the first byte, and how do you reduce them?**

<details><summary>Answer</summary>

Over TCP with TLS 1.3: DNS, one for TCP, one for TLS and one for the request. TLS 1.2 adds one; HTTP/3 merges transport and TLS handshakes. Reduce them with caches (DNS, HTTP), connection reuse and pooling, TLS 1.3 and session resumption, HTTP/2 or 3, fewer third-party hosts, and a CDN that makes each round trip shorter.

Lesson: [09 · What happens when you type a URL](09_what_happens_when_you_type_a_url.md)
</details>


## 10. Cloud networking

**Q44. Layer 4 versus layer 7 load balancers?**

<details><summary>Answer</summary>

Layer 4 routes connections by IP and port without reading the payload: very fast, any TCP or UDP protocol, TLS passthrough. Layer 7 parses HTTP, so it routes by host, path or header, terminates TLS, rewrites headers, retries and applies WAF or auth, at the cost of more processing per request.

Lesson: [10 · Networking in the cloud](10_networking_in_the_cloud.md)
</details>

**Q45. Explain public subnets, private subnets and a NAT gateway in a VPC.**

<details><summary>Answer</summary>

A public subnet routes to an internet gateway, so its resources can have public addresses and be reachable (subject to firewall rules); a private subnet has no inbound route from the internet. A NAT gateway in a public subnet gives private resources outbound-only internet access. The usual design puts the load balancer in public subnets and application servers and databases in private ones, across at least two availability zones.

Lesson: [10 · Networking in the cloud](10_networking_in_the_cloud.md)
</details>

**Q46. Security group versus network ACL?**

<details><summary>Answer</summary>

Security groups attach to instances or interfaces, are stateful and allow-only (default deny), and can reference other groups so that, for example, only the app tier may reach the database. Network ACLs attach to subnets, are stateless (return traffic must be allowed explicitly) and support ordered allow and deny rules.

Lesson: [10 · Networking in the cloud](10_networking_in_the_cloud.md)
</details>

**Q47. What does a CDN do and what must you watch out for?**

<details><summary>Answer</summary>

It serves cached content from edge locations close to users and ends TCP, TLS and HTTP/3 there, reducing latency and origin load. Watch the TTLs and cache keys (never serve one user's personalised page to another), invalidation (prefer versioned file names), and that dynamic requests still reach the origin.

Lesson: [10 · Networking in the cloud](10_networking_in_the_cloud.md)
</details>

**Q48. What is a service mesh, and when is it worth it?**

<details><summary>Answer</summary>

Sidecar (or per-node) proxies handle mTLS, retries, timeouts, traffic splitting and metrics for every service-to-service call, configured by a control plane such as Istio or Linkerd, so application code does not. It pays off with many services and a platform team; for a few services the operational cost and extra latency usually outweigh the benefit.

Lesson: [10 · Networking in the cloud](10_networking_in_the_cloud.md)
</details>

**Q49. Why does latency matter for cloud design, and what are typical numbers?**

<details><summary>Answer</summary>

Light in fibre gives about 10 ms of round trip per 1,000 km, so a cross-Atlantic call costs roughly 70 to 90 ms, between zones 1 to 2 ms and within a zone about 0.5 ms. Sequential calls multiply these, so batch, parallelise, cache and co-locate chatty services and data; cross-zone and cross-region traffic is also billed as egress.

Lesson: [10 · Networking in the cloud](10_networking_in_the_cloud.md)
</details>
