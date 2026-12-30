# Networking in the cloud — load balancers, CDNs, firewalls, VPCs and service meshes

**02 · Core CS › Networking · Lesson 10** · ~100 min · Level: Core · Prerequisites: [lesson 02 — IP addressing and routing](02_ip_addressing_and_routing.md), [lesson 03 — TCP and UDP](03_tcp_and_udp.md), [lesson 05 — HTTP](05_http.md), [lesson 06 — TLS and HTTPS](06_tls_and_https.md), [lesson 09 — what happens when you type a URL](09_what_happens_when_you_type_a_url.md) · updated: 2026-11-20

## What you'll learn

- Compare **layer 4 and layer 7 load balancers**, choose an algorithm, and explain health checks, TLS termination and connection draining.
- Explain **reverse proxies**, **API gateways** and **CDNs**, and how each reduces latency or load.
- Design a **VPC** (virtual private cloud): CIDR blocks, **public and private subnets**, route tables, internet and NAT gateways, availability zones.
- Write sensible **firewall rules**: **security groups** versus **network ACLs**, stateful versus stateless, default deny.
- Explain what a **service mesh** adds (mTLS, retries, observability) and what it costs.
- Use **latency numbers** to reason about where time goes, and connect them to system-design decisions.

## Big picture

Everything so far (IP, TCP, DNS, HTTP, TLS) is the same in the cloud. What changes is that the physical network disappears behind **software-defined** equivalents: you do not plug in routers and firewalls, you **create** them with API calls. You get a **private virtual network** inside the provider's data centres, **managed load balancers** to spread traffic, **managed firewalls** attached to each machine, and **CDNs** with servers spread across the world. For a data or ML engineer this matters because model endpoints, pipelines and databases are all deployed inside such networks, and most "it cannot connect" incidents are a routing, firewall or DNS configuration.

An analogy: a **corporate campus**. The campus has a **perimeter fence** with a **main gate** (the internet gateway), a **reception desk** that sends visitors to whichever office is free (the load balancer), **departments** in separate buildings with their own badge rules (subnets and security groups), a **mail room** that lets staff send letters out without revealing building numbers (NAT), **branch offices** in other cities that stock popular brochures so customers do not travel to HQ (the CDN), and **internal phone lines** between teams that need an extra identity check (a service mesh).

| Need | Cloud building block | Section |
|---|---|---|
| spread traffic over many servers, survive failures | load balancer | 1 |
| shield and route to backends, add headers, compress | reverse proxy, API gateway | 2 |
| serve content close to users | CDN | 3 |
| a private address space and routing for your resources | VPC, subnets, route tables, gateways | 4 |
| decide who may talk to whom | security groups, network ACLs, firewalls | 5 |
| secure and observe service-to-service calls | service mesh | 6 |
| reason about speed | latency numbers | 7 |

The names differ per provider, so this lesson uses generic terms with examples: **AWS** (Elastic Load Balancing, VPC, security groups, CloudFront), **Google Cloud** (Cloud Load Balancing, VPC with firewall rules, Cloud CDN) and **Azure** (Load Balancer, Application Gateway, virtual networks and network security groups, Front Door). Product names and defaults change often; check the current documentation. Statements about behaviour here are as of November 2026.

## 1. Load balancers

A **load balancer (LB)** accepts connections on one address and distributes them over a pool of **backends**, so that a service scales horizontally and survives the loss of a machine. A **health check** (a periodic probe, for example `GET /health` expecting `200`, or a TCP connect) removes unhealthy backends from rotation and adds them back when they recover.

### Layer 4 versus layer 7

The layer numbers refer to the OSI model ([lesson 01](01_networking_fundamentals.md)).

| | **Layer 4** (transport) | **Layer 7** (application) |
|---|---|---|
| Looks at | IP addresses, ports, TCP or UDP | the full HTTP request: host, path, headers, cookies |
| Decision | pick a backend per **connection** | pick a backend per **request** |
| Speed | very fast, minimal processing, millions of connections | slower per request, but much smarter |
| TLS | usually **passthrough** (does not decrypt) or terminates | **terminates** TLS, then talks to backends in plain or re-encrypted HTTP |
| Features | static IPs, any TCP or UDP protocol (databases, gRPC, games, MQTT) | path and host routing (`/api` to one service, `/img` to another), redirects, header rewriting, WAF, auth, retries, sticky cookies |
| Examples | AWS Network Load Balancer, Azure Load Balancer, GCP passthrough network LB, HAProxy in TCP mode | AWS Application Load Balancer, Azure Application Gateway, GCP external Application LB, nginx, Envoy |

```mermaid
flowchart LR
    C["Clients"] --> L4["Layer 4 LB<br/>sees IP and port only"]
    L4 --> S1["Server 1"]
    L4 --> S2["Server 2"]
    C2["Clients"] --> L7["Layer 7 LB<br/>reads the HTTP request"]
    L7 -->|"path /api"| A["API service"]
    L7 -->|"path /static"| B["Static service"]
    L7 -->|"host admin.example.com"| D["Admin service"]
```

*Reading the diagram:* the layer 4 balancer treats a connection as an opaque pipe and picks one of two identical servers. The layer 7 balancer opens the request and routes by **content**, which is what lets one public address front many different services (microservices, [lesson 07](07_apis_rest_grpc_graphql_websockets.md)).

### Balancing algorithms

| Algorithm | Idea | Good when | Weakness |
|---|---|---|---|
| **Round robin** | take backends in turn | requests are similar in cost | ignores how loaded each backend is |
| **Weighted round robin** | bigger machines get a larger share | mixed hardware | weights are static |
| **Least connections** | send to the backend with the fewest open connections | long-lived or uneven requests | needs connection tracking |
| **Least response time / power of two choices** | pick two at random, send to the less loaded | large pools, avoids herd effects | slightly more state |
| **IP or key hash** | the same client or key always goes to the same backend | caches and stickiness | uneven load, remapping when the pool changes (**consistent hashing** reduces that) |

**Sticky sessions** (**session affinity**) send one user to the same backend using a cookie or an IP hash. They are a workaround for servers that keep user state in memory ([lesson 05](05_http.md), section 5); the better design stores sessions in a shared store, so any backend can answer.

Other features to know:

- **TLS termination.** The LB holds the certificate, decrypts, and forwards plain HTTP to backends (cheap, allows layer 7 routing) or **re-encrypts** to them (needed when the internal network is not trusted, [lesson 06](06_tls_and_https.md) exercise 6). **TLS passthrough** keeps end-to-end encryption but allows only layer 4 routing.
- **Connection draining** (deregistration delay): before removing a backend for a deploy, stop sending **new** requests but let in-flight requests (and WebSockets, lesson 07) finish within a time limit.
- **Preserving the client IP.** A layer 7 LB opens a new connection to the backend, so the backend sees the LB's address; the original client IP arrives in `X-Forwarded-For` or `Forwarded`, or via the **PROXY protocol** on layer 4 (lesson 05, section 4).
- **Idle timeouts.** LBs close idle connections (often 60 seconds); long-lived connections need keep-alives or a longer timeout.
- **High availability of the LB itself.** Managed LBs are themselves distributed across zones and have multiple addresses; the DNS name points at all of them ([lesson 04](04_dns.md)). **Global** load balancing across regions uses DNS steering or anycast.

**What just happened:** a load balancer turns many machines into one logical service. Layer 4 is the fast, simple, protocol-agnostic choice; layer 7 is the flexible choice for HTTP traffic. Health checks and draining are what make failures and deployments invisible to users.

## 2. Reverse proxies and API gateways

A **forward proxy** acts for **clients** (a company proxy that fetches web pages for employees, filters and logs). A **reverse proxy** acts for **servers**: clients talk to it as if it were the website, and it forwards requests to hidden backends. Software such as **nginx**, **HAProxy**, **Envoy** and **Caddy**, or the managed layer 7 balancers above, play this role.

What a reverse proxy usually does:

- **Routing** by host and path, plus load balancing across the backends.
- **TLS termination** and HTTP version translation (HTTP/2 or 3 to clients, HTTP/1.1 to backends).
- **Caching** and **compression** of responses ([lesson 05](05_http.md), section 6).
- **Protection**: rate limiting, request size limits, hiding the internal topology, a **WAF** (web application firewall) that blocks common attacks.
- **Header management**: adds `X-Forwarded-For`, a request ID for tracing, strips internal headers.

An **API gateway** is a reverse proxy specialised for APIs ([lesson 07](07_apis_rest_grpc_graphql_websockets.md)): it adds **authentication and authorisation** (API keys, OAuth tokens), per-client **quotas and rate limits**, **request and response transformation**, versioning, usage analytics, and sometimes aggregates several backend calls into one response (the "backend for frontend" pattern). Managed examples: Amazon API Gateway, Azure API Management, Google's API Gateway, or open-source Kong and Envoy-based gateways.

The trade-off is that every proxy is **one more hop** (a little latency), **one more component to scale and keep available**, and a place where headers, timeouts and body-size limits can break requests in confusing ways: a request that works against the application directly but fails through the proxy usually points at proxy limits or header rewriting.

## 3. Content delivery networks (CDNs)

A **CDN** is a worldwide fleet of caching reverse proxies (**edge** locations, also called points of presence) that sit between users and your **origin**. Examples: Amazon CloudFront, Google Cloud CDN, Azure Front Door and CDN, Akamai, Fastly. (Cloudflare is another large one.)

How it works (building on [lesson 04](04_dns.md) and [lesson 09](09_what_happens_when_you_type_a_url.md)):

1. Your domain's DNS (usually a `CNAME`) points at the CDN, which returns the address of a **nearby edge**, chosen by geo-aware DNS or by **anycast** routing, in which many locations announce the same IP address and the network delivers each packet to the closest.
2. The user's TCP and TLS handshakes run against the **nearby** edge: short round trips (lesson 09, section 10).
3. On a **cache hit** the edge answers from memory or disk. On a **miss** it fetches from the origin over its own long-lived, optimised connections, stores the result according to `Cache-Control` and its own rules, and answers.
4. Many CDNs add a **tiered cache** or **origin shield**: edges ask a regional cache first, so the origin sees one request per object instead of one per edge.

```mermaid
sequenceDiagram
    participant U as User in Singapore
    participant E as Edge in Singapore
    participant O as Origin in Virginia
    U->>E: GET /logo.png
    E->>O: GET /logo.png on a miss
    O->>E: 200 OK, Cache-Control max-age 86400
    E->>U: 200 OK, X-Cache Miss
    U->>E: GET /logo.png from another user
    E->>U: 200 OK, X-Cache Hit
```

*Reading the diagram:* only the first request travels to the origin; later users in the region are served by the edge. The `Age` and a provider-specific header such as `X-Cache` (the name varies) show whether a hit occurred.

Benefits: **latency** (a short path), **offload** (the origin serves a small fraction of requests), **resilience** (stale content can be served if the origin is down, with `stale-if-error`), **absorbing traffic spikes and some DDoS attacks**, and **TLS and HTTP/3 at the edge**. Cache control: **TTLs** from `Cache-Control` (`s-maxage` for shared caches), a **cache key** (usually the URL, sometimes selected headers or cookies; a wrong key means serving one user's page to another), **invalidation or purge** to remove changed content early, and **versioned file names** (`app.8c1d9f.js`) so that nothing needs purging. Most CDNs also run **edge compute** (small functions at the edge) for redirects, A/B tests and authentication checks.

**Cache what is public and identical for everybody** (static assets, public pages, downloadable model files); do **not** cache personalised responses without a `Vary` or a cache key that separates users.

## 4. VPCs, subnets and routing

A **VPC** (virtual private cloud; Azure calls it a virtual network, VNet) is your **private, isolated network** inside a cloud region. You choose its IP range in **CIDR** notation ([lesson 02](02_ip_addressing_and_routing.md)), typically from the private ranges of RFC 1918, such as `10.0.0.0/16` (65,536 addresses), and split it into **subnets**.

- A **subnet** is a smaller range (for example `10.0.1.0/24`, 256 addresses) located in **one availability zone (AZ)**: one data centre or group of them within the region. To survive an AZ failure, spread resources over subnets in at least two AZs. Providers reserve a few addresses per subnet (AWS and Azure reserve five), so a `/24` leaves 251 usable.
- A **route table** says where traffic for each destination goes. `10.0.0.0/16 -> local` means "inside the VPC, deliver directly". `0.0.0.0/0 -> internet gateway` is a **default route** to the internet. Longest-prefix match, as in lesson 02, picks the winning route.
- A **public subnet** has a route to an **internet gateway**, and its resources can have **public IP addresses**, so they are reachable from the internet (subject to firewall rules). A **private subnet** has **no** route from the internet; its resources have only private addresses.
- Private resources that need to **reach out** (to download packages, call an external API) use a **NAT gateway** placed in a public subnet. It performs NAT (lesson 02): outbound connections work, inbound connections from outside are impossible. (NAT gateways usually bill per hour and per gigabyte, a common surprise on a cloud bill.)

```mermaid
flowchart TD
    I(["Internet"]) --> IGW["Internet gateway"]
    IGW --> LB["Load balancer<br/>public subnets, AZ a and AZ b"]
    LB --> APP["App servers<br/>private subnets, AZ a and AZ b"]
    APP --> DB[("Database<br/>isolated subnets, AZ a and AZ b")]
    APP --> NAT["NAT gateway<br/>in a public subnet"]
    NAT --> IGW
```

*Reading the diagram:* the **only** component that faces the internet is the load balancer. Application servers live in **private subnets**: they receive traffic only from the load balancer and reach the internet only outward through NAT. The database sits in an even more restricted subnet with no internet route at all. Each tier is replicated across two AZs. This **three-tier layout** is the standard pattern; a model-serving endpoint or a data pipeline fits in the middle tier.

Connecting networks:

| Need | Mechanism |
|---|---|
| two VPCs talk privately | **VPC peering** (one-to-one, not transitive) or a **transit gateway / hub** (many networks through one hub) |
| your office or data centre to the VPC | **site-to-site VPN** (IPsec over the internet) or a dedicated line (AWS Direct Connect, Azure ExpressRoute, Google Cloud Interconnect) |
| use a managed service (storage, a database, a partner API) without going over the internet | **private endpoints** (AWS PrivateLink, Azure Private Link, Google Private Service Connect): the service gets a private IP inside your subnet |
| a human administrator reaches private servers | a **bastion host**, a VPN, or a managed session service, instead of public SSH |

Planning notes: choose CIDR ranges that **do not overlap** with other VPCs or your office networks (overlapping ranges cannot be peered or routed), and leave room to grow: renumbering a network is painful. **IPv6** is often available as **dual stack** and removes the NAT need for outbound traffic through an egress-only gateway. **DNS** also works privately: a private hosted zone resolves internal names (`db.internal`) to private addresses only inside the VPC.

## 5. Firewalls: security groups and network ACLs

Cloud firewalls decide **who may connect to what**. Two layers are typical (AWS names shown; Azure has network security groups and Google has VPC firewall rules):

| | **Security group** | **Network ACL** |
|---|---|---|
| Attached to | an instance or network interface (a load balancer, a database) | a subnet |
| Statefulness | **stateful**: if an inbound request is allowed, the reply is automatically allowed | **stateless**: you must allow both directions, including the ephemeral ports ([lesson 03](03_tcp_and_udp.md)) of replies |
| Rules | **allow** rules only; everything not allowed is denied | allow **and** deny rules, evaluated in order |
| Typical use | the main, per-application control | a coarse subnet-wide safety net, blocking an abusive range |

**Default deny.** Start with nothing allowed and add the minimum. A well-built set of security groups chains by **reference** instead of by IP:

| Security group | Inbound rule |
|---|---|
| `lb-sg` | TCP 443 from `0.0.0.0/0` (the world) |
| `app-sg` | TCP 8080 **from `lb-sg`** only |
| `db-sg` | TCP 5432 **from `app-sg`** only |

Now the database can be reached only from application servers, and the application servers only through the load balancer, even if the servers' IP addresses change. The principle is **least privilege**, and it limits the **blast radius** if one component is compromised (an attacker on a web server cannot reach the database from the internet, and cannot reach any other port of it).

Common mistakes with firewalls: opening a port to `0.0.0.0/0` "temporarily" (SSH on 22, a database on 5432, an admin console), forgetting the **egress** side (outbound rules), and debugging a **timeout** (a dropped packet: the firewall) as though it were a **refused** connection (nothing is listening, [lesson 09](09_what_happens_when_you_type_a_url.md), section 11). Higher layers add a **WAF** (HTTP-level rules against SQL injection and bots), **DDoS protection**, and **network firewalls** that inspect traffic between VPCs and the internet. Remember also that a firewall is only one layer: **identity-based access** (IAM roles, tokens) and **encryption** (TLS everywhere) are the others, and the modern **zero-trust** approach assumes that being inside the network proves nothing ([lesson 06](06_tls_and_https.md), section 6).

## 6. Service meshes

In a microservice system, hundreds of services call one another over HTTP or gRPC. Every call needs retries, timeouts, encryption, authentication and metrics. Writing all that into each service, in each language, is repetitive and error-prone. A **service mesh** moves it into the **network layer**.

How it works: a small proxy (typically **Envoy**) is deployed next to each service instance as a **sidecar** (a second container in the same pod, in Kubernetes terms). All traffic in and out of the service passes through its sidecar; a **control plane** (for example Istio or Linkerd) pushes configuration and certificates to all sidecars (the **data plane**).

```mermaid
flowchart LR
    subgraph P1["Pod A"]
        A["Service A"] --> SA["Sidecar proxy"]
    end
    subgraph P2["Pod B"]
        SB["Sidecar proxy"] --> B["Service B"]
    end
    SA -->|"mTLS, retries, metrics"| SB
    CP["Control plane<br/>policy and certificates"] -.-> SA
    CP -.-> SB
```

*Reading the diagram:* service A talks to what it thinks is service B, but the call goes through two proxies that encrypt it with **mTLS** ([lesson 06](06_tls_and_https.md), section 6), apply timeouts and retries, and emit metrics. The application code did not change.

A mesh provides: automatic **mTLS** with short-lived certificates and **service identity**; **traffic management** (retries, timeouts, circuit breaking, canary releases by percentage of traffic); **policy** (which service may call which); and uniform **observability** (request rate, errors and latency per service pair, and distributed traces).

The costs: more moving parts to run and upgrade, extra **latency and CPU** for every proxied hop, and a debugging layer. Some implementations avoid per-pod sidecars (as of November 2026, Istio offers an "ambient" mode using per-node proxies, and eBPF-based approaches such as Cilium exist). A mesh pays off with **many services and a platform team**; a handful of services rarely needs one. A **library** or a managed load balancer may be enough.

## 7. Latency numbers and where the time goes

Network design is mostly about **distance** and **round trips**. Light in optical fibre travels at about two thirds of its speed in vacuum, roughly **200,000 km per second**, so **every 1,000 km costs about 5 ms one way, 10 ms round trip**, before any queuing or routing delay. Rough numbers every engineer should have in their head (orders of magnitude, as popularised by Jeff Dean and updated by others; real values vary with hardware and year):

| Operation | Approximate time |
|---|---|
| read from main memory | 100 ns |
| send 1 KB over a 1 Gbit/s network (transmission only) | 10 microseconds |
| read 1 MB sequentially from memory | about 0.1 to 0.25 ms |
| SSD random read | 0.1 millisecond |
| round trip **within a data centre** (same zone) | 0.5 ms |
| round trip **between zones** of one region | about 1 to 2 ms |
| read 1 MB sequentially from SSD | about 0.5 to 1 ms |
| HDD seek | about 10 ms |
| round trip **within a continent** (e.g. 2,000 km) | 20 to 40 ms |
| round trip **across the Atlantic** | 70 to 90 ms |
| round trip **Europe to Australia** | 250 to 300 ms |

Consequences for cloud design:

- **Round trips dominate.** A page that needs 30 sequential API calls of 0.5 ms each is fine inside a data centre (15 ms) and hopeless across the Atlantic (2.4 seconds), so **batch, parallelise, cache and co-locate** things that talk a lot.
- **Co-locate** a service with its database in the same region (and ideally the same zone for latency-critical paths), but keep replicas in other zones for availability.
- **Move data to the user** with CDNs and regional replicas, or move compute to the data: sending a 1 TB dataset over a 1 Gbit/s link takes over two hours; processing it where it lives is cheaper.
- **Egress costs money.** Traffic between zones, between regions and out to the internet is typically billed per gigabyte (as of November 2026 pricing differs by provider and region; check the price list), while traffic inside a zone is often free. Chatty cross-zone designs can cost more than the servers.
- **Tail latency.** A request that fans out to 100 backends is as slow as its slowest one, so the 99th percentile of each part matters (this is a core idea of the system design track, see [observability](../../10-system-design/01-fundamentals/13_observability.md)).
- **Bandwidth is not latency** ([lesson 01](01_networking_fundamentals.md)): a bigger link does not shorten a round trip.

## Visualize it

One request's journey from a user to a database, annotated with the components of this lesson and the round trips of [lesson 09](09_what_happens_when_you_type_a_url.md):

```mermaid
flowchart TD
    U["User"] -->|"DNS returns the nearest edge"| E["CDN edge<br/>TLS, HTTP/3, cache"]
    E -->|"miss, reused connection"| G["Public layer 7 LB<br/>routes by path, TLS termination"]
    G --> W["API gateway<br/>auth, rate limit"]
    W -->|"mTLS in the mesh"| S1["Service A"]
    S1 -->|"mTLS in the mesh"| S2["Service B"]
    S2 --> D[("Database<br/>private subnet")]
    FW1["Security groups<br/>allow only the previous hop"] -.- G
    FW1 -.- S1
    FW1 -.- D
```

*Reading the diagram:* each solid arrow is a network hop with its own latency, a place where something can fail, and a place to measure. The dotted lines show security groups restricting every component to accept traffic only from the previous hop. When a request is slow or failing, you walk this chain from the left, exactly as in lesson 09's troubleshooting table.

## Common mistakes

- **Putting databases or internal services in public subnets with public IPs.** Keep data stores in private or isolated subnets; reach them through the application tier, a bastion or a VPN.
- **Opening `0.0.0.0/0` on SSH, RDP or database ports.** Restrict to specific sources or use security-group references.
- **Using one availability zone.** One AZ failure then takes the whole service down. Spread each tier over at least two.
- **Overlapping CIDR ranges between VPCs or with the office network.** They cannot be peered or routed together later. Plan ranges centrally.
- **Relying on sticky sessions** instead of shared session storage; uneven load and lost sessions at every deploy.
- **Forgetting health checks and draining.** The balancer sends traffic to a dead instance, or deployments cut in-flight requests.
- **Trusting `X-Forwarded-For` blindly** or logging the load balancer's IP as the client. Configure which proxies are trusted.
- **Caching personalised responses at the CDN** because the cache key ignores cookies or the `Authorization` header. Mark them `private`/`no-store` or key by user.
- **Ignoring idle timeouts** on LBs and NAT gateways, which silently drop long-lived connections (WebSockets, database pools); use keep-alives.
- **Ignoring egress and NAT costs.** Cross-zone chatter and large downloads through a NAT gateway add up; use private endpoints and keep traffic local.
- **Adopting a service mesh early.** For a few services it is more operational burden than benefit.

## Interview corner

**Q1. What is the difference between a layer 4 and a layer 7 load balancer? When do you use each?**

<details><summary>Answer</summary>

A layer 4 balancer routes connections using IP addresses and ports without looking at the payload: very fast, protocol-agnostic (any TCP or UDP service), good for databases, gRPC passthrough, static IPs and extreme throughput. A layer 7 balancer parses HTTP and routes each request by host, path, headers or cookies, can terminate TLS, rewrite headers, run auth or WAF rules and retry: the choice for web and API traffic and microservice routing, at the cost of more processing per request.
</details>

**Q2. How do you load balance a service, and what happens when a backend fails or is being deployed?**

<details><summary>Answer</summary>

Put a load balancer in front of several instances in different zones and pick an algorithm (round robin, least connections, hashing). Health checks remove failing instances automatically. For deployments, connection draining stops new requests to an instance while in-flight ones finish; rolling, blue-green or canary deployments shift traffic gradually. Session state belongs in a shared store, not in the instance, so that any instance can serve any request.
</details>

**Q3. Explain a public subnet, a private subnet and a NAT gateway.**

<details><summary>Answer</summary>

A public subnet has a route to an internet gateway, so resources with public IPs there are reachable from the internet. A private subnet has no such route, so its resources are unreachable from outside. A NAT gateway, placed in a public subnet and used as the default route of the private subnets, lets private resources open outbound connections (updates, external APIs) while blocking inbound connections initiated from outside.
</details>

**Q4. Security group versus network ACL?**

<details><summary>Answer</summary>

Security groups attach to instances or interfaces, are stateful (replies to allowed connections are allowed automatically) and have allow rules only, so anything not allowed is denied. Network ACLs attach to subnets, are stateless (both directions and ephemeral ports must be allowed) and have ordered allow and deny rules. Security groups are the main per-application control, referencing other groups instead of IPs; NACLs are an optional coarse layer, for example to block a range.
</details>

**Q5. What does a CDN do, and how can it serve dynamic or private content safely?**

<details><summary>Answer</summary>

It caches content at edge locations near users and terminates TCP, TLS and HTTP/3 there, cutting round-trip time, offloading the origin and absorbing spikes. Static, public content is cached by TTL (`Cache-Control`, `s-maxage`), with versioned file names or purges for changes. Dynamic or personalised content is either marked non-cacheable, cached only with a cache key that includes what varies (user, language), or just proxied over the CDN's optimised connections to the origin, still benefiting from fast edge handshakes.
</details>

**Q6. What problem does a service mesh solve, and what does it cost?**

<details><summary>Answer</summary>

It moves cross-cutting concerns of service-to-service calls (mTLS identity and encryption, retries, timeouts, circuit breaking, traffic splitting, metrics and tracing) out of application code into sidecar proxies controlled by a central control plane. The costs are operational complexity, added latency and resource use per hop, and a harder debugging path; it is worthwhile mainly for many services run by a platform team.
</details>

**Q7. Why does network latency matter so much in cloud architecture, and what can you do about it?**

<details><summary>Answer</summary>

Latency is bounded by distance (about 10 ms of round trip per 1,000 km in fibre) and every sequential request pays it, so chatty designs are slow across regions. Reduce round trips (batching, parallel calls, caching, HTTP/2 and 3, connection reuse), shorten them (CDNs, regional deployments, co-locating services and data) and avoid unnecessary cross-zone or cross-region hops, which also cost money for egress.
</details>

## Exercises

Design and reasoning exercises. No cloud account is needed.

### Exercise 1 — choose the balancer (easy)

Pick layer 4 or layer 7 and say why: (a) a fleet of MQTT brokers for IoT devices (a custom TCP protocol); (b) one domain serving `/api` from a Python service and `/` from a static site; (c) a gRPC service with a million long-lived connections where the clients verify the server's own certificate.

<details><summary>Solution</summary>

(a) **Layer 4**: not HTTP, and raw TCP speed matters. (b) **Layer 7**: routing by path. (c) **Layer 4 with TLS passthrough** keeps the server's certificate end to end and handles huge connection counts (a layer 7 balancer can also front gRPC, but then it terminates TLS and the clients see the balancer's certificate).
</details>

### Exercise 2 — carve up the network (easy)

You have the VPC `10.0.0.0/16` and need public and private subnets in two AZs (four subnets in total, all `/24`). Write the four CIDR blocks and the number of usable addresses in each if the provider reserves 5 addresses per subnet.

<details><summary>Solution</summary>

For example: public AZ-a `10.0.0.0/24`, public AZ-b `10.0.1.0/24`, private AZ-a `10.0.10.0/24`, private AZ-b `10.0.11.0/24` (any non-overlapping `/24` blocks inside the `/16` are fine; separating the public and private numbering makes rules easier to read). A `/24` has 256 addresses, so **251 usable**. The VPC still has about 60,000 addresses free for more subnets.
</details>

### Exercise 3 — write the security groups (medium)

A web app: load balancer, app servers on port 8080, PostgreSQL on 5432, and an admin who needs to reach the app servers by SSH for debugging from the office network `203.0.113.0/24`. Write the inbound rules for each group, and say which side must be open for a reply to a request to arrive.

<details><summary>Solution</summary>

`lb-sg`: TCP 443 (and 80 for redirects) from `0.0.0.0/0`. `app-sg`: TCP 8080 from `lb-sg`; TCP 22 from `203.0.113.0/24` (better: a bastion or managed session service instead of public SSH). `db-sg`: TCP 5432 from `app-sg`. Replies need **no** inbound rule: security groups are **stateful**, so the response to an allowed connection is allowed automatically. (With a stateless network ACL you would also have to allow the ephemeral ports 1024 to 65535 for the replies.)
</details>

### Exercise 4 — why can't the private server download updates? (medium)

An app server in a private subnet times out running `pip install` against a public package index. The security group allows all outbound traffic. List what you would check and the fix.

<details><summary>Solution</summary>

Check the subnet's **route table**: it needs `0.0.0.0/0` pointing to a **NAT gateway** (not to nothing, and not directly to an internet gateway, which would require a public IP on the instance). Check that the NAT gateway sits in a **public subnet** with a route to the internet gateway and has a public address. Check any network ACL on the subnets allowing outbound traffic and the ephemeral return ports, and DNS resolution inside the VPC. A timeout (not a refusal) points at routing or a firewall dropping the packets. Alternatively use a **private endpoint** or an internal package mirror, which also avoids NAT charges.
</details>

### Exercise 5 — latency budget (medium)

A dashboard in Frankfurt calls an API in Virginia (RTT about 90 ms). The page makes 12 sequential API calls of 20 ms server time each, over an already-open connection. How long does it take? Suggest three changes and estimate the new time for the first two.

<details><summary>Solution</summary>

Each call costs 90 + 20 = 110 ms, so 12 calls cost **1.32 s**. Changes: (1) make the independent calls **in parallel** (HTTP/2 multiplexing): about one round trip plus the slowest call, **about 110 ms**; (2) **batch** them into one aggregate endpoint (or GraphQL query): 90 + say 60 = **about 150 ms**; (3) deploy a **regional replica** or edge cache near Frankfurt, so the RTT is 10 ms. Combined, the page is dominated by server time rather than distance.
</details>

### Exercise 6 — design a safe, scalable endpoint (hard)

Design the network for a public machine-learning inference API: TLS, rate limiting, auto-scaling model servers that load a large model from object storage, a metadata database, calls from partners that must be authenticated, and a requirement that the model servers have no inbound internet access. Name the components and subnets, and say how each concern is met.

<details><summary>Solution</summary>

Front: DNS to a **CDN or global layer 7 LB** (TLS 1.3, HTTP/2 or 3, DDoS protection, WAF rules). Behind it an **API gateway** for API keys or OAuth tokens, per-client quotas and rate limits. A **layer 7 load balancer in public subnets** (two AZs) forwards to the **model servers in private subnets** (two AZs; autoscaling group or Kubernetes with a health check on a `/ready` endpoint that returns `200` only after the model is loaded; connection draining on scale-in). Model files come from object storage through a **private endpoint** (no NAT, no egress charges, no internet path). The **metadata database** sits in isolated subnets. Security groups: LB accepts 443 from the gateway or the world; model servers accept only the LB's port from `lb-sg`; the database accepts only from the model-server group. Partner authentication by tokens (and mTLS for high-trust partners). Add observability (per-hop latency, errors) and a mesh only if the number of internal services grows.
</details>

## Recap

- **Layer 4 load balancers** route connections by IP and port (fast, any protocol); **layer 7** balancers route requests by HTTP content and terminate TLS. Health checks and draining make failures and deployments invisible.
- **Reverse proxies and API gateways** shield the backends and add routing, caching, auth, quotas and headers; they are also extra hops and failure points.
- **CDNs** put cached content, TLS and HTTP/3 near users using geo-DNS or anycast; control them with TTLs, cache keys, versioned names and purges.
- A **VPC** is a private address space split into **subnets per availability zone**, with **route tables**; public subnets route to an internet gateway, private ones use a **NAT gateway** for outbound traffic; **peering, VPNs and private endpoints** connect networks and services.
- **Security groups** (stateful, allow-only, attached to instances, chained by reference) and **network ACLs** (stateless, per subnet) implement **default deny and least privilege**.
- A **service mesh** moves mTLS, retries and observability into sidecar proxies; it helps at large scale and costs complexity.
- **Latency is distance and round trips** (about 10 ms of RTT per 1,000 km): batch, parallelise, cache and co-locate, and watch egress costs.

## Go deeper

- [AWS — What is Amazon VPC?](https://docs.aws.amazon.com/vpc/latest/userguide/what-is-amazon-vpc.html) — VPCs, subnets, route tables, gateways and security groups as one coherent documentation set.
- [Google Cloud — Load balancing overview](https://cloud.google.com/load-balancing/docs/load-balancing-overview) — the taxonomy of application versus network load balancers, regional versus global.
- [Microsoft Azure — Load-balancing options](https://learn.microsoft.com/en-us/azure/architecture/guide/technology-choices/load-balancing-overview) — a decision guide that compares layer 4 and layer 7 services and global versus regional options.
- [Envoy — What is Envoy?](https://www.envoyproxy.io/docs/envoy/latest/intro/what_is_envoy) — the proxy behind most service meshes, with the data plane and control plane ideas.
- [Istio — Architecture](https://istio.io/latest/docs/ops/deployment/architecture/) — a concrete service mesh: control plane, sidecars and ambient mode.
- [Latency Numbers Every Programmer Should Know](https://gist.github.com/jboner/2841832) — the classic table behind section 7.
- [High Performance Browser Networking: Primer on Latency and Bandwidth](https://hpbn.co/primer-on-latency-and-bandwidth/) — the speed of light, propagation and why bandwidth is not latency.

**Next:** [04-software-engineering · lesson 01 — SDLC models](../04-software-engineering/01_sdlc_models.md).
