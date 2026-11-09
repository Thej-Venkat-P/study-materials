# 02.3 · Networking

> **Status: being rebuilt.** Lessons marked *planned* aren't written yet. Progress is tracked in the [root README](../../README.md), and every lesson follows the [lesson format](../../README.md#how-lessons-work).

From packets to HTTPS and APIs: addressing and routing, TCP and UDP, DNS, HTTP/1.1–3, TLS, REST/gRPC/GraphQL/WebSockets, a sockets lab, and cloud networking.

**Prerequisites:** [Python basics](../../01-python/README.md) for the labs.
**Format:** Markdown lessons with mermaid diagrams, plus notebook labs where a simulation helps.

## Curriculum

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Networking fundamentals | Core | markdown | packets and packet switching; LAN/WAN; bandwidth vs latency vs throughput (visual); OSI vs TCP/IP; encapsulation | planned |
| 02 | IP addressing and routing | Core | markdown + lab | IPv4/IPv6; CIDR and subnets (lab with the `ipaddress` module); private IPs and NAT; routing; ARP; DHCP; the traceroute idea | planned |
| 03 | TCP and UDP | Core | markdown | ports; UDP; the TCP handshake (mermaid sequence); ACKs and retransmission; flow control; congestion control (slow start/AIMD plot); teardown; TIME_WAIT; head-of-line blocking | planned |
| 04 | DNS | Core | markdown | hierarchy; resolution steps (mermaid); record types; TTL and caching; DNS load balancing; failure modes | planned |
| 05 | HTTP | Core | markdown | request/response anatomy; methods and idempotency; status codes; headers; cookies/sessions; caching headers; HTTP/1.1 vs 2 vs 3 (QUIC); CORS | planned |
| 06 | TLS and HTTPS | Core | markdown | the basic ideas of symmetric vs asymmetric crypto; certificates and CAs; the TLS 1.3 handshake (mermaid); HSTS; mTLS | planned |
| 07 | APIs REST gRPC GraphQL WebSockets | Core | markdown | REST design; gRPC/protobuf; GraphQL; WebSockets; SSE; webhooks; polling vs long-polling | planned |
| 08 | Socket programming lab | Core | notebook | TCP/UDP echo server and client on localhost; a raw HTTP request by hand; requests/httpx | planned |
| 09 | What happens when you type a URL | Core | markdown | end-to-end walkthrough with a mermaid sequence diagram | planned |
| 10 | Networking in the cloud | Core | markdown | L4 vs L7 load balancers; reverse proxies; CDNs; firewalls/security groups; VPCs and subnets; service mesh idea; latency numbers → `10-system-design` | planned |

## Track files

- `interview.md` — interview questions with collapsible answers *(planned)*

## Sources and further study

Links are checked online before the track is marked complete.

- [Kurose & Ross resources](https://gaia.cs.umass.edu/kurose_ross/)
- [High Performance Browser Networking](https://hpbn.co/)
- [Cloudflare Learning Center](https://www.cloudflare.com/learning/)
- [MDN HTTP](https://developer.mozilla.org/en-US/docs/Web/HTTP)
- [Beej's Guide to Network Programming](https://beej.us/guide/bgnet/)
