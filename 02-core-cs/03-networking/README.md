# 02.3 · Networking

> **Status: complete (2026-11-20).** All 10 lessons (incl. the socket-programming lab), 2 companion labs and the interview bank (49 questions) are written and checked; every lesson follows the [lesson format](../../README.md#how-lessons-work) and links to the next one. Lesson code uses only 127.0.0.1 — nothing reaches the internet.

From packets to HTTPS and APIs: addressing and routing, TCP and UDP, DNS, HTTP/1.1–3, TLS, REST/gRPC/GraphQL/WebSockets, a sockets lab, and cloud networking.

**Prerequisites:** [Python basics](../../01-python/README.md) for the labs.
**Format:** Markdown lessons with mermaid diagrams, plus notebook labs where a simulation helps.

## Curriculum

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Networking fundamentals](01_networking_fundamentals.md) | Core | markdown | packets and packet switching; LAN/WAN; bandwidth vs latency vs throughput (visual); OSI vs TCP/IP; encapsulation | ready |
| 02 | [IP addressing and routing](02_ip_addressing_and_routing.md) · [lab](02_ip_addressing_and_routing_lab.ipynb) | Core | markdown + lab | IPv4/IPv6; CIDR and subnets (lab with the `ipaddress` module); private IPs and NAT; routing; ARP; DHCP; the traceroute idea | ready |
| 03 | [TCP and UDP](03_tcp_and_udp.md) · [lab](03_tcp_and_udp_lab.ipynb) | Core | markdown + lab | ports; UDP; the TCP handshake (mermaid sequence); ACKs and retransmission; flow control; congestion control (slow start/AIMD plot); teardown; TIME_WAIT; head-of-line blocking | ready |
| 04 | [DNS](04_dns.md) | Core | markdown | hierarchy; resolution steps (mermaid); record types; TTL and caching; DNS load balancing; failure modes | ready |
| 05 | [HTTP](05_http.md) | Core | markdown | request/response anatomy; methods and idempotency; status codes; headers; cookies/sessions; caching headers; HTTP/1.1 vs 2 vs 3 (QUIC); CORS | ready |
| 06 | [TLS and HTTPS](06_tls_and_https.md) | Core | markdown | the basic ideas of symmetric vs asymmetric crypto; certificates and CAs; the TLS 1.3 handshake (mermaid); HSTS; mTLS | ready |
| 07 | [APIs REST gRPC GraphQL WebSockets](07_apis_rest_grpc_graphql_websockets.md) | Core | markdown | REST design; gRPC/protobuf; GraphQL; WebSockets; SSE; webhooks; polling vs long-polling | ready |
| 08 | [Socket programming lab](08_socket_programming_lab.ipynb) | Core | notebook | TCP/UDP echo server and client on localhost; a raw HTTP request by hand; requests/httpx | ready |
| 09 | [What happens when you type a URL](09_what_happens_when_you_type_a_url.md) | Core | markdown | end-to-end walkthrough with a mermaid sequence diagram | ready |
| 10 | [Networking in the cloud](10_networking_in_the_cloud.md) | Core | markdown | L4 vs L7 load balancers; reverse proxies; CDNs; firewalls/security groups; VPCs and subnets; service mesh idea; latency numbers → `10-system-design` | ready |

## Track files

- [`interview.md`](interview.md) — 49 interview questions in 10 topic groups (lessons 01–10), collapsible answers, each linking to the lesson that teaches it

## Sources and further study

Links are checked online before the track is marked complete.

- [Kurose & Ross resources](https://gaia.cs.umass.edu/kurose_ross/)
- [High Performance Browser Networking](https://hpbn.co/)
- [Cloudflare Learning Center](https://www.cloudflare.com/learning/)
- [MDN HTTP](https://developer.mozilla.org/en-US/docs/Web/HTTP)
- [Beej's Guide to Network Programming](https://beej.us/guide/bgnet/)
