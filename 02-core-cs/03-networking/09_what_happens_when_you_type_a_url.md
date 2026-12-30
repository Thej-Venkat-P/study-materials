# What happens when you type a URL — the whole networking stack in one request

**02 · Core CS › Networking · Lesson 09** · ~90 min · Level: Core · Prerequisites: [lesson 02 — IP addressing and routing](02_ip_addressing_and_routing.md), [lesson 03 — TCP and UDP](03_tcp_and_udp.md), [lesson 04 — DNS](04_dns.md), [lesson 05 — HTTP](05_http.md), [lesson 06 — TLS and HTTPS](06_tls_and_https.md) · updated: 2026-11-20

## What you'll learn

- Narrate, in order, everything that happens between pressing Enter on `https://www.example.com/` and seeing a page: **URL parsing, caches, DNS, routing, TCP, TLS, HTTP, server-side processing, rendering**.
- Name the **protocol and layer** responsible for each step, and the lesson that explains it.
- Count the **round trips** a cold page load costs and say which are removed by caches, connection reuse, TLS 1.3 and HTTP/3.
- Describe what sits **between** you and the origin server (CDN, load balancer, reverse proxy) and what the browser does after the first bytes arrive.
- Map a symptom ("it hangs", "certificate error", "slow first byte") to the **layer** that is probably failing and the **tool** to confirm it.
- Give a 2-minute and a 10-minute answer to this classic interview question.

## Big picture

"What happens when you type a URL into the browser and press Enter?" is the most popular networking interview question because **one answer touches every layer**: it checks whether you can connect the pieces of the track, not just recite them. This lesson is that connection. Each step below is a short summary with a pointer to the lesson that explains it in depth.

An analogy: **sending a letter to a stranger and getting a parcel back**. You look up their address in a phone book (DNS), work out the route (routing), phone ahead to agree that you are talking (TCP handshake), check each other's identity and agree on a secret code (TLS), write the request (HTTP), the company's mail room forwards it to the right department (load balancer, application), and the parcel comes back and you unpack it, discovering that it lists more parcels to fetch (rendering and sub-requests).

| Step | What happens | Layer and protocol | Lesson |
|---|---|---|---|
| 1 | The browser parses the URL and decides what you meant | application | 05 |
| 2 | Local caches and HSTS are checked | application | 05, 06 |
| 3 | The hostname is turned into an IP address | application, DNS over UDP or TCP | 04 |
| 4 | Packets are routed towards that address (ARP, gateway, NAT, many routers) | link and network, IP | 01, 02 |
| 5 | A TCP connection is established (or QUIC) | transport | 03 |
| 6 | TLS agrees on keys and checks the certificate | between transport and application | 06 |
| 7 | The browser sends the HTTP request | application | 05 |
| 8 | CDN, load balancer and application server produce the response | server side | 10 |
| 9 | The browser parses, requests sub-resources, renders | application | 05, 07 |

The whole walk-through is "as of November 2026" in its defaults; the shape of the answer has stayed stable for decades even as protocols changed.

## 1. The browser parses what you typed

You typed `www.example.com/docs?page=2` or perhaps only `example`. The browser first has to decide whether this is a **URL** or a **search query**. If it looks like a host name (has a dot, or a scheme such as `https://`) it is treated as a URL; otherwise the text goes to the default search engine. For a URL with no scheme the browser picks one (modern browsers try `https` first).

The URL is split into parts ([lesson 05](05_http.md), section 1): `https://www.example.com:443/docs?page=2#intro`: scheme `https`, host `www.example.com`, port `443` (the default for `https`, so it is usually omitted), path `/docs`, query `page=2` and fragment `intro`. The **fragment is never sent to the server**; the browser uses it later to scroll. Non-ASCII hostnames are converted to **Punycode** (for example `bücher.example` becomes `xn--bcher-kva.example`), and special characters in the path and query are **percent-encoded** (`%20` for a space).

**What just happened:** the browser now knows the **scheme** (which protocol and default port), the **host** (what to look up) and the **path and query** (what to ask for). Nothing has touched the network yet.

## 2. The browser checks what it already knows

The fastest request is the one never made. Before touching the network, the browser consults several local caches, each of which can short-circuit later steps:

1. **HSTS list.** If the host is known to be HTTPS-only ([lesson 06](06_tls_and_https.md), section 5), an `http://` URL is silently upgraded to `https://`, avoiding an insecure first request.
2. **Service worker and HTTP cache.** If a fresh copy of `/docs?page=2` is stored (`Cache-Control: max-age`, [lesson 05](05_http.md), section 6), the browser uses it and stops: **no network at all**. A stale copy leads to a **conditional request** later (`If-None-Match`, answered `304`).
3. **Connection pool.** If an open connection to `www.example.com:443` already exists (HTTP/2 and HTTP/3 reuse connections), steps 3 to 6 are skipped and the request goes straight on the wire.
4. **DNS cache** (next section): the browser has its own, so does the operating system.

```mermaid
flowchart TD
    A["URL typed"] --> B{"HTTPS only per HSTS?"}
    B -->|"yes"| B2["Use https"]
    B -->|"no"| B3["Use the scheme as typed"]
    B2 --> C{"Fresh copy in the HTTP cache?"}
    B3 --> C
    C -->|"yes"| Z["Render from cache, no network"]
    C -->|"no"| D{"Open connection to the host?"}
    D -->|"yes"| H["Send the HTTP request"]
    D -->|"no"| E["DNS, TCP, TLS first"]
    E --> H
```

*Reading the diagram:* each diamond is a cache or reuse check that can skip work. A warm repeat visit often ends at the first "yes" after the cache question; a cold first visit goes all the way down to "DNS, TCP, TLS first". The rest of the lesson describes that cold path.

## 3. DNS: from name to address

The network moves packets between IP addresses, so `www.example.com` must become, say, `93.184.216.34` (an example address; [lesson 04](04_dns.md) explains the details). The lookup order:

1. **Browser DNS cache**, if the name was resolved recently (respecting the record's TTL).
2. **Operating-system resolver**: checks the `hosts` file (a local override list) and its own cache. Your code calls something like `getaddrinfo`, which also decides between IPv4 and IPv6 answers.
3. **Recursive resolver**, usually your ISP's, your company's, or a public service, reached over **UDP port 53** (or encrypted DNS over HTTPS or TLS). If it has the answer cached it replies at once, one round trip.
4. Otherwise the resolver **walks the hierarchy**: it asks a **root server** where `.com` lives, a **`.com` TLD server** where `example.com`'s name servers live, and the **authoritative server** of `example.com`, which returns the A (IPv4) and AAAA (IPv6) records. It caches each answer for its TTL.

A response may also be a `CNAME` (alias), for instance `www.example.com` pointing at a CDN name, and the lookup continues for the target. **DNS-based load balancing and geo-steering** (lesson 04, section 5) mean that two users asking for the same name can get different addresses, each close to them.

With IPv4 and IPv6 both available, browsers use **"Happy Eyeballs"** (RFC 8305): they start connecting over IPv6 and, if it has not succeeded within a few hundred milliseconds, race IPv4 in parallel, so a broken IPv6 path does not stall the user.

**What just happened:** the cost depends entirely on the cache: a **hit** costs almost nothing, a **miss at the recursive resolver** can cost tens to a few hundred milliseconds. The browser now holds an IP address and a port.

## 4. Routing the packets there

To reach `93.184.216.34`, the browser's operating system builds packets and hands them to the network stack (lessons 01 and 02). The local steps:

1. **Is the destination on my own subnet?** Compare it with your address and subnet mask (CIDR, [lesson 02](02_ip_addressing_and_routing.md)). A public address is not, so the packet must go to the **default gateway** (your Wi-Fi router).
2. **ARP** finds the router's MAC address on the local network ("who has 192.168.1.1?"), unless it is already in the ARP cache. The frame is sent to that MAC address, and its IP destination stays the far-away server.
3. The **router performs NAT** (lesson 02): it rewrites the private source address (`192.168.1.23`, a port) to its single public address and a new port, and remembers the mapping so that the reply can be translated back.
4. From there each **router** along the path looks at the destination address, finds the **longest matching prefix** in its routing table and forwards the packet to the next hop, decrementing the **TTL** (which is what `traceroute` exploits). Between your ISP, a few transit networks and the destination network that is typically 8 to 20 hops, across different technologies (Wi-Fi, fibre, cable) joined by IP.

The destination is usually not a single machine. With a **CDN** the address is an **anycast** address announced from many locations, and the network delivers your packets to the nearest one; with a cloud front door it is a load balancer's address ([lesson 10](10_networking_in_the_cloud.md)).

**What just happened:** IP does the same thing at every hop, "find the next hop for this destination and forward", and **never guarantees delivery**: a router may drop a packet when its queue is full. Reliability is added above it.

## 5. TCP: a connection to the server

The browser opens a TCP connection to port 443 ([lesson 03](03_tcp_and_udp.md)). In the **three-way handshake** the client sends `SYN`, the server answers `SYN-ACK`, the client sends `ACK`; that costs **one round trip** before any data can flow (data may ride on the final ACK). Both sides have agreed on initial sequence numbers and window sizes; the connection starts in **slow start** with a small congestion window (10 segments, about 14 KB, by default), which is why the first few kilobytes of a page arrive in a hurry and the rest ramp up.

If instead the site uses **HTTP/3**, the browser uses **QUIC** over **UDP** ([lesson 05](05_http.md), section 7): the transport and TLS handshakes are merged, so steps 5 and 6 together take one round trip. How does the browser know to try it? From an earlier `Alt-Svc` header or a DNS HTTPS record advertising `h3`; the first visit normally uses TCP.

## 6. TLS: privacy and identity

On top of the TCP connection the browser starts the **TLS 1.3 handshake** ([lesson 06](06_tls_and_https.md), section 4), costing **one more round trip**:

1. `ClientHello` carries the **SNI** (`www.example.com`, so that the server picks the right certificate), the **ALPN** list (`h2`, `http/1.1`) and a key share.
2. The server answers with its key share. Everything after that is encrypted.
3. It sends its **certificate chain** and a **signature**. The browser verifies the chain up to a trusted root, checks the **name** against the Subject Alternative Names, checks the dates and (browsers) certificate-transparency evidence.
4. Both send `Finished`; application keys are derived. **ALPN** has selected HTTP/2 or HTTP/1.1.

**What just happened:** the browser now has an **authenticated, encrypted** pipe to the holder of the private key for that certificate, and it knows which HTTP version to speak. If any check fails, the user sees a certificate error and nothing else is sent.

## 7. The HTTP request

At last the browser sends the request ([lesson 05](05_http.md)):

```
GET /docs?page=2 HTTP/1.1
Host: www.example.com
User-Agent: ExampleBrowser/1.0
Accept: text/html,application/xhtml+xml
Accept-Language: en
Accept-Encoding: gzip, br
Cookie: sid=abc123
```

(An illustrative example. With HTTP/2 or 3 the same information is sent as compressed binary headers.) The request includes any **cookies** stored for this host, the languages and compressions the browser accepts, and, for a revalidation, `If-None-Match`. It travels through the TLS records, TCP segments, IP packets and frames, being wrapped at each layer (encapsulation, [lesson 01](01_networking_fundamentals.md)) and unwrapped in reverse at the destination.

## 8. Behind the front door: what the server side does

The request rarely reaches the application directly. A typical path ([lesson 10](10_networking_in_the_cloud.md) explains each part):

```mermaid
flowchart LR
    B["Browser"] --> CDN["CDN edge<br/>cache hit returns here"]
    CDN --> LB["Load balancer<br/>TLS termination"]
    LB --> RP["Reverse proxy"]
    RP --> A1["App server 1"]
    RP --> A2["App server 2"]
    A1 --> C["Cache, for example Redis"]
    A1 --> D["Database"]
    A2 --> D
```

*Reading the diagram:* the **CDN edge** may answer a cacheable request itself. Otherwise the request goes to a **load balancer**, which often **terminates TLS** (so the browser's encrypted connection ends there), chooses a healthy backend and forwards the request, perhaps through a **reverse proxy** that adds headers such as `X-Forwarded-For`, compresses, rate-limits or routes by path. The **application server** runs your code: it checks the cookie (a session lookup, [lesson 05](05_http.md)), asks a cache first, queries the **database** (databases track), renders HTML or JSON and returns it.

The response mirrors the request: a **status line** (`200 OK`), **headers** (`Content-Type: text/html`, `Content-Encoding: br`, `Cache-Control`, `Set-Cookie`, security headers such as `Strict-Transport-Security`) and the **body**, travelling back through the same layers. The time between the request leaving the browser and the first byte of response arriving is the **time to first byte (TTFB)**: one network round trip plus the server's own processing time. A redirect (`301` or `302` to another URL) simply starts the whole sequence again for the new URL (much of it skipped if the host and connection are the same).

## 9. The browser builds the page

The first response is usually only the **HTML document**. The browser:

1. **Parses the HTML** incrementally, as bytes stream in, building the **DOM** (the document tree).
2. Finds **sub-resources** (CSS files, scripts, images, fonts) and requests them. Requests to the same host reuse the connection (multiplexed in HTTP/2 and 3); other hosts need their own DNS, TCP and TLS, which is why a page that pulls from ten third-party domains is slow.
3. **CSS** blocks rendering (the browser will not paint unstyled content) and builds the **CSSOM**; scripts without `async` or `defer` block HTML parsing while they download and run.
4. Combines DOM and CSSOM into a **render tree**, computes **layout** (sizes and positions), **paints** pixels and **composites** layers onto the screen. JavaScript may then make more requests (`fetch`, XHR, WebSockets, [lesson 07](07_apis_rest_grpc_graphql_websockets.md)) and change the page.

This sequence is the **critical rendering path**; performance work shortens it by making the critical resources few, small, cached and close to the user (CDN), and by deferring everything not needed for the first paint.

**What just happened:** a single typed address turned into *dozens* of requests (a typical page makes tens to a couple of hundred), each of which may hit caches, reuse connections, or trigger new lookups.

## 10. Putting it together

```mermaid
sequenceDiagram
    participant U as You and the browser
    participant R as DNS resolver
    participant E as CDN edge or server
    participant O as Origin application
    U->>U: parse URL, check HSTS and caches
    U->>R: DNS query for www.example.com
    R->>U: A and AAAA records, TTL 300
    U->>E: TCP SYN
    E->>U: SYN-ACK
    U->>E: ACK and TLS ClientHello
    E->>U: ServerHello, certificate, Finished
    U->>E: Finished and GET /docs
    alt edge has a fresh copy
        E->>U: 200 OK from cache
    else cache miss
        E->>O: forward the request
        O->>E: 200 OK with HTML
        E->>U: 200 OK with HTML
    end
    U->>U: parse HTML, request CSS, JS and images, render
```

*Reading the diagram:* time flows downwards; every arrow pair that goes there and back is a round trip. The cold path has **DNS (1 round trip to the resolver, more if it must walk the hierarchy), TCP (1), TLS 1.3 (1) and the request itself (1)**.

### A latency budget (an illustrative example)

Suppose the round trip to a CDN edge is **30 ms**, your resolver's cache misses (it needs 60 ms to walk the hierarchy), and the page is cached at the edge:

| Step | Round trips | Time |
|---|---|---|
| DNS (resolver cache miss, one round trip to the resolver plus its own lookups) | 1 + resolver work | 30 + 60 = **90 ms** |
| TCP handshake | 1 | **30 ms** |
| TLS 1.3 handshake | 1 | **30 ms** |
| HTTP request to first byte (edge cache hit) | 1 | **30 ms** (+ about 1 ms of edge work) |
| **Time to first byte** | | **about 181 ms** |

Now the improved cases: a **warm DNS cache** removes 90 ms; **connection reuse** removes TCP and TLS (60 ms); **HTTP/3** merges TCP and TLS into one round trip (saves 30 ms on a first visit); **TLS 1.2** instead of 1.3 would add 30 ms; a **CDN miss** adds the edge-to-origin round trip and the application time. With a **150 ms** transatlantic RTT to a single origin and no CDN, the same four round trips cost about 600 ms: this is the basic reason for CDNs.

## 11. When something goes wrong: layer by layer

The fastest way to troubleshoot is to walk the same list and find the first step that fails.

| Symptom | Likely layer | Confirm with |
|---|---|---|
| "Server not found" | DNS | `dig www.example.com` or `nslookup`; try another resolver |
| works by IP but not by name | DNS | `curl --resolve` or the hosts file; compare resolvers |
| "No route to host" or `ping` fails | network and routing | `traceroute`, `ip route`, firewall rules |
| hangs for a long time, then times out | firewall or a dropped SYN (TCP never completes) | `curl -v --connect-timeout 5`, `nc -vz host 443` |
| "Connection refused" immediately | nothing listens on that port (a TCP reset came back) | `nc`, `ss -ltn` on the server |
| certificate warning | TLS: expired, wrong name, untrusted issuer | `openssl s_client -connect host:443 -servername host` |
| `502 Bad Gateway`, `504 Gateway Timeout` | proxy or load balancer cannot get a good answer from the application | proxy and application logs; health checks |
| `4xx` | the request, or authentication or permissions | the request in the browser's Network tab; `curl -v` |
| slow time to first byte | server processing, a database call, or a distant origin | the Network tab's timing breakdown, server tracing |
| the page loads but looks broken | a sub-resource failed (CORS, mixed content, a blocked script) | the browser console and the Network tab |

The browser's **developer tools, Network tab**, shows the same breakdown for every request: *queueing, DNS lookup, initial connection, SSL, request sent, waiting (TTFB), content download*. Reading it is the practical skill that this lesson builds.

## Visualize it

The same page load drawn as boxes in the order the steps occur, for three setups (numbers are illustrative round-trip counts times a 40 ms RTT, plus fixed server time):

```mermaid
flowchart LR
    subgraph T1["Cold: TCP + TLS 1.3, DNS miss, no CDN"]
        a1["DNS 120 ms"] --> a2["TCP 40"] --> a3["TLS 40"] --> a4["request + server 140"]
    end
    subgraph T2["Warm DNS, reused connection"]
        b1["DNS 0"] --> b2["TCP 0"] --> b3["TLS 0"] --> b4["request + server 140"]
    end
    subgraph T3["HTTP/3, DNS cached, CDN hit"]
        c1["DNS 0"] --> c2["QUIC + TLS 40"] --> c4["request + edge 41"]
    end
```

*Reading the diagram:* the left box totals about 340 ms, the middle box 140 ms, the right box about 81 ms. The server's own work did not change between the first two; everything saved came from **not repeating** DNS, TCP and TLS. The right box shows what shrinking the distance and the handshakes achieves. Remember: you cannot beat the speed of light, so the strategies are fewer round trips (caching, reuse, HTTP/3) and shorter ones (CDN, regional deployments).

## Common mistakes

- **Starting the answer at "the browser sends an HTTP request".** An interviewer wants the whole chain: URL parsing, caches, DNS, TCP, TLS, then HTTP. Start earlier.
- **Forgetting the caches.** Browser, OS and resolver DNS caches, the HTTP cache and the connection pool explain why repeat visits are fast; mention them at each step.
- **Saying DNS "goes to a server in the root".** The usual path is the stub resolver to a **recursive resolver**, which is usually a cache hit and only walks root, TLD and authoritative servers on a miss.
- **Mixing up what TLS and TCP each do.** TCP gives reliable ordered delivery; TLS adds encryption and authentication **on top**. They are separate handshakes (merged only in QUIC).
- **Saying the browser connects to "the web server".** In practice it reaches a CDN edge or load balancer; the application servers are behind it, and TLS often ends at the front.
- **Treating the first response as the whole page.** It is the HTML; dozens of sub-requests follow.
- **Counting round trips wrongly.** TCP is 1, TLS 1.3 is 1 (TLS 1.2 is 2), then the request is 1: a cold HTTPS request to the first byte is 3 round trips of network plus DNS and server time.
- **Blaming "the network" for everything.** Use the layered table: separate DNS time, connect time, TLS time and server time before concluding anything.
- **Assuming one request per page.** Third-party scripts, fonts and analytics add DNS lookups and connections to other hosts.

## Interview corner

**Q1. What happens when you type `https://www.example.com` in a browser and press Enter?**

<details><summary>Answer</summary>

Short version: the browser parses the URL and checks HSTS and its caches; resolves the name through DNS (browser and OS caches, then the recursive resolver, which walks root, TLD and authoritative servers on a miss); sends packets via the default gateway (ARP, NAT, then hop-by-hop IP routing) to the server or CDN edge; completes the TCP handshake (or QUIC); performs the TLS 1.3 handshake, verifying the certificate chain and hostname; sends the HTTP request; the CDN, load balancer and application server produce a response; and the browser parses the HTML, requests sub-resources and renders the page. Mention the caches and which steps connection reuse skips.
</details>

**Q2. How many round trips does a cold HTTPS request cost before the first byte?**

<details><summary>Answer</summary>

Over TCP with TLS 1.3: one for DNS (to the resolver, more if it must recurse), one for the TCP handshake, one for TLS, and one for the request and first byte of response. TLS 1.2 adds a round trip. HTTP/3 over QUIC merges the transport and TLS handshakes, saving one. Warm caches and connection reuse remove DNS, TCP and TLS entirely.
</details>

**Q3. Where do caches appear in that sequence?**

<details><summary>Answer</summary>

Browser HTTP cache (and service workers), browser and OS DNS caches, the recursive resolver's cache, the ARP cache, TLS session tickets, the connection pool, CDN edges, reverse-proxy caches, application caches such as Redis, and database buffer caches. Each skips a later step; the correct headers and TTLs govern how stale they may be.
</details>

**Q4. What changes if the site uses a CDN?**

<details><summary>Answer</summary>

DNS returns an address of a nearby edge (via geo-DNS or anycast); TCP and TLS are completed with that nearby edge, so handshake round trips are short; cacheable responses come straight from the edge; a miss makes the edge fetch from the origin over its own optimised, reused connections. The browser never talks to the origin directly, and TLS ends at the edge.
</details>

**Q5. A page loads very slowly. How do you find out where the time goes?**

<details><summary>Answer</summary>

Open the browser's Network tab and read the timing breakdown for the slow request: DNS lookup, initial connection, SSL, waiting (TTFB), download. Long DNS points at resolvers or TTLs; long connect or SSL at distance or lost packets; long waiting at server processing, a slow database or an origin far from the edge; long download at payload size, compression and bandwidth. Confirm with `dig`, `curl -w` timings or `openssl s_client`, then check server-side traces.
</details>

**Q6. What is the difference between the browser reaching the load balancer and the application server?**

<details><summary>Answer</summary>

The browser's TCP and TLS connection is to the front door (CDN edge or load balancer), which usually terminates TLS, picks a healthy backend with a policy (round robin, least connections), and opens or reuses its own connection to it, adding headers like `X-Forwarded-For`. The application server sees the load balancer as its client, which is why the real client address arrives in a header.
</details>

## Exercises

Reasoning exercises. Nothing needs a network.

### Exercise 1 — put the steps in order (easy)

Order these: TLS handshake, DNS lookup, HTTP request, TCP handshake, HSTS and cache check, rendering, URL parsing, ARP for the gateway.

<details><summary>Solution</summary>

URL parsing; HSTS and cache check; DNS lookup; TCP handshake; TLS handshake; HTTP request; rendering. **ARP** for the gateway is not a step of its own: it happens the first time any packet has to leave the local network (here, the DNS query), and the result stays in the ARP cache, so by the TCP handshake it is usually already done.
</details>

### Exercise 2 — round-trip arithmetic (easy)

The RTT to a server is 50 ms. How long to the first response byte for a cold request with a warm DNS cache over TCP and TLS 1.3, ignoring server time? And over HTTP/3 on a first visit? And for a reused HTTP/2 connection?

<details><summary>Solution</summary>

TCP 50 + TLS 50 + request 50 = **150 ms**. HTTP/3 first visit: QUIC with TLS 1.3 50 + request 50 = **100 ms**. Reused connection: only the request, **50 ms**.
</details>

### Exercise 3 — what the cache skipped (medium)

A user visits a site a second time within the cache lifetime of the HTML (`max-age=600`) and the browser shows the page instantly with no request in the Network tab (status "from memory cache"). Which steps of this lesson were skipped? And if the HTML had instead been stale with a valid `ETag`, what would happen?

<details><summary>Solution</summary>

Everything after the cache check: DNS, ARP/routing, TCP, TLS and the HTTP request were all skipped; only rendering remained. With a stale copy and an `ETag`, the browser sends a **conditional request** (`If-None-Match`) on a reused connection, or a fresh one if none is open; the server answers `304 Not Modified` without a body and the browser reuses the cached HTML, saving the transfer but not the round trip.
</details>

### Exercise 4 — diagnose from symptoms (medium)

For each, name the layer and one command: (a) `curl https://shop.example.com` immediately prints "Connection refused"; (b) it hangs for 30 seconds and times out; (c) it prints "SSL certificate problem: certificate has expired"; (d) it returns `502`; (e) it works by IP address and fails by name.

<details><summary>Solution</summary>

(a) TCP: nothing is listening on that port (a reset came back); `nc -vz shop.example.com 443`, and check the service and port mapping. (b) Network or firewall dropping SYN packets; `curl -v --connect-timeout 5`, `traceroute`, check security groups. (c) TLS certificate expiry; `openssl s_client -connect shop.example.com:443 -servername shop.example.com` and read the validity dates, then renew. (d) The proxy or load balancer got a bad response from the application; check backend health and logs. (e) DNS; `dig shop.example.com`, compare resolvers, check the record and TTL.
</details>

### Exercise 5 — design the faster page (medium)

A product page on `shop.example.com` takes 900 ms to first byte for users 8,000 km away from the single origin (RTT about 160 ms). Propose four changes that reduce it, with the step each one removes.

<details><summary>Solution</summary>

(1) Put a **CDN** in front and cache the HTML where possible: the TCP and TLS handshakes then run against a nearby edge (RTT maybe 20 ms) instead of 160 ms. (2) **Keep connections alive** and enable HTTP/2 or HTTP/3: removes repeated handshakes for sub-resources. (3) Use **TLS 1.3** (and session resumption): one round trip fewer than TLS 1.2. (4) **Raise DNS TTLs** sensibly and use a fast authoritative provider: fewer cache misses. Also: reduce server time with application and database caching, and deploy a regional origin for uncacheable requests.
</details>

### Exercise 6 — trace a redirect (hard)

The user types `example.com`. The server redirects `http://example.com` to `https://example.com`, which redirects to `https://www.example.com`. List the network work that happens, assuming a cold start and no HSTS entry, and say what HSTS and a better redirect design would change.

<details><summary>Solution</summary>

Request 1: DNS for `example.com`, TCP to port 80, `GET /` answered `301` to `https://example.com/`. Request 2: new TCP connection to port 443, TLS handshake, `GET /` answered `301` to `https://www.example.com/`. Request 3: DNS for `www.example.com`, a new connection (a different host name, so no reuse unless the certificate covers it and the connection coalesces in HTTP/2), TLS again, then the real `GET` with `200`. That is roughly **3 TCP handshakes, 2 TLS handshakes and 2 DNS lookups before any content**. Improvements: redirect straight to the final URL in one hop (`http://example.com` to `https://www.example.com`), use HSTS (after the first visit the browser upgrades to `https` itself, skipping the port-80 request), and make `www` and the apex name resolve to the same service with one certificate that covers both.
</details>

## Recap

- A cold page load is a chain: **parse URL, check HSTS and caches, DNS, route packets, TCP, TLS, HTTP request, server side (CDN, load balancer, application, database), parse and render**, with dozens of sub-requests afterwards.
- Every step has a **cache or reuse** shortcut (HTTP cache, DNS caches, connection pool, session tickets, CDN); repeat visits skip most of the chain.
- A cold HTTPS request costs about **DNS + 3 round trips** to first byte (TCP, TLS 1.3, request); TLS 1.2 adds one, **HTTP/3** removes one, **reuse** removes two.
- DNS maps a name to an address through the **recursive resolver**; IP routing forwards hop by hop with no delivery guarantee; **TCP** adds reliability; **TLS** adds privacy and identity.
- The browser rarely talks to the application directly: a **CDN, load balancer and reverse proxy** stand in front, and TLS usually ends there.
- Troubleshoot **layer by layer**: DNS, then connect, then TLS, then HTTP status, then server time; the Network tab breaks the time down for you.

## Go deeper

- [alex/what-happens-when](https://github.com/alex/what-happens-when) — a famous, very detailed community write-up of this exact question, down to the keyboard interrupt and the kernel.
- [High Performance Browser Networking: Primer on Web Performance](https://hpbn.co/primer-on-web-performance/) — the critical rendering path and a latency-focused view of the same chain.
- [MDN Web Docs — How browsers work](https://developer.mozilla.org/en-US/docs/Web/Performance/Guides/How_browsers_work) — navigation, response and rendering in the browser, step by step.
- [MDN Web Docs — Critical rendering path](https://developer.mozilla.org/en-US/docs/Web/Performance/Guides/Critical_rendering_path) — DOM, CSSOM, render tree, layout and paint.
- [RFC 8305 — Happy Eyeballs Version 2](https://www.rfc-editor.org/rfc/rfc8305) — how browsers race IPv6 and IPv4 connections.
- [Kurose & Ross — Computer Networking: A Top-Down Approach, companion resources](https://gaia.cs.umass.edu/kurose_ross/) — the textbook whose "a day in the life of a web page request" example is the best long-form version of this lesson.
- [Chrome DevTools — Network features reference](https://developer.chrome.com/docs/devtools/network/reference/) — how to read the timing breakdown for a request.

**Next:** [lesson 10 — Networking in the cloud](10_networking_in_the_cloud.md).
