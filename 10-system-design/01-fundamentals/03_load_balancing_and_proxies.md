# Load balancing and proxies — the front door of every large system

**10 · System design › Fundamentals · Lesson 03** · ~90 min · Level: Core · Prerequisites: [lesson 02 — Scalability, availability and reliability](02_scalability_availability_reliability.md), [networking in the cloud](../../02-core-cs/03-networking/10_networking_in_the_cloud.md) · updated: 2026-12-26

> **Assignment:** [SD-03 · Design the front door of a telemedicine platform](../03-assignments/SD-03_load_balancing_and_proxies.md).

## What you'll learn

- Decide between **layer 4** and **layer 7** balancing, or a combination.
- Choose a **balancing algorithm** and explain why "send it to the least busy server" can go wrong.
- Design **health checks** that notice dead servers without removing healthy ones.
- Deploy without failed requests: **draining** and **slow start**.
- Judge **sticky sessions** and long-lived connections.
- Separate the jobs of load balancer, **reverse proxy** and **API gateway**.
- Keep the balancer from being a single point of failure, in one data centre and world-wide.

## Big picture

Think of the arrivals hall of an airport with 15 passport counters. A member of staff stands at the front of the line and sends each traveller to a counter. Travellers only need to find the hall, not a counter. A counter can close for a break without anybody noticing. But the staff member can also cause trouble: by sending people to a counter whose officer has left, or by sending a whole group to the one counter that looked empty a minute ago.

A **load balancer** is that member of staff. It gives many servers one address, spreads the work, and hides failures and changes. The [networking lesson](../../02-core-cs/03-networking/10_networking_in_the_cloud.md) introduced balancers, proxies and gateways. Here we make the *decisions*: which kind, which algorithm, which health check, and what breaks first.

The running example is **RailGo**, a planner for train journeys. At peak it receives **6,000 requests per second**. At 600 per server (1,000 at 60 % utilisation) that needs 10 app servers. To survive the loss of one of three zones, RailGo runs **15**, five per zone. Its requests are very uneven: 95 % of the searches take 20 ms, but 5 % (long journeys with many changes) take 800 ms.

## 1. Layer 4 or layer 7?

A **layer 4** balancer sees connections: addresses and ports. A **layer 7** balancer reads the HTTP request: path, headers, cookies. For the design the difference is this: *layer 4 decides once per connection, layer 7 decides for every request.*

| | Layer 4 | Layer 7 |
|---|---|---|
| **Strength** | very fast, works for every protocol, encryption can pass through untouched | routes by path or header, repeats failed requests, collects metrics per URL |
| **Cost** | knows nothing about requests, status codes or users | must decrypt TLS and parse each request, so more CPU per request |
| **Choose it for** | databases, mail, games, very high connection rates | web sites, APIs, microservices |
| **Wrong choice when** | few clients keep a connection open for hours | the traffic is not HTTP, or nobody but the server may decrypt it |

**The trap of long connections.** HTTP/2 and gRPC send many requests over *one* connection. A layer 4 balancer places this connection once, and then all its requests go to the same server. If ten internal clients open one connection each to 15 servers, at least five servers receive nothing, and new servers stay idle. The cure is balancing per request: a layer 7 proxy, or a client that opens connections to several servers.

Large systems often combine both. A thin layer 4 stage spreads connections over several layer 7 proxies, and these do the clever work:

```mermaid
flowchart TD
    C["Clients"] --> V["Layer 4 stage<br/>one public address"]
    V --> P["Several layer 7 proxies<br/>TLS, routing by path, retries"]
    P -->|"/search"| S["Search servers"]
    P -->|"/book"| B["Booking servers"]
    P -->|"/live"| L["Live-update servers"]
```

*Reading the diagram:* the layer 4 stage does little per packet, so a few machines carry everything. The layer 7 proxies need CPU for TLS and can be added freely. The three server groups scale separately. A slow search cannot use up the capacity for bookings.

## 2. Algorithms: who gets the next request?

| Algorithm | Idea | Good for | Weakness |
|---|---|---|---|
| **Random** | roll a die | very many small, equal requests | unlucky servers receive several slow requests at once |
| **Round robin** | one after the other | equal requests, equal servers | ignores that some requests are 40 × heavier |
| **Weighted** | like round robin, but stronger servers get more | mixed hardware, sending 5 % to a new version | weights must be maintained |
| **Least connections** (least requests) | the server with the fewest open requests | uneven requests | needs up-to-date numbers; attracts herds |
| **Two random choices** | pick two at random, take the less busy one | large installations with several balancers | slightly worse than perfect knowledge |
| **Hash of a key** | the same key always goes to the same server | caches, connections | popular keys make hot servers |

How much does the choice matter? This simulation sends RailGo's mix of requests to 10 servers that are about 70 % busy. The pure work takes 59 ms on average; everything above that is waiting. (**p90** means: 90 % of the requests are at least this fast.)

| Algorithm | Average | p90 | Average, load numbers 0.1 s old | p90, load numbers 0.1 s old |
|---|---|---|---|---|
| random | 82 ms | 186 ms | 82 ms | 186 ms |
| round robin | 78 ms | 159 ms | 78 ms | 159 ms |
| least connections | **59 ms** | **20 ms** | 163 ms | 371 ms |
| two random choices | **59 ms** | **20 ms** | **62 ms** | **35 ms** |

<details><summary>The simulation in Python (standard library only)</summary>

```python
import heapq
import random

SERVERS, WORKERS, RATE, N = 10, 8, 950, 200_000  # 8 parallel requests per server, 950 requests/s

def simulate(algorithm, info_age, seed=1):
    """Response times. The balancer's load numbers may be up to info_age seconds old."""
    rng = random.Random(seed)
    free_at = [[0.0] * WORKERS for _ in range(SERVERS)]  # when each worker becomes free
    open_until = [[] for _ in range(SERVERS)]            # end times of the open requests
    load, load_time, now, times = [0] * SERVERS, -1.0, 0.0, []
    for i in range(N):
        now += rng.expovariate(RATE)
        work = 0.800 if rng.random() < 0.05 else 0.020   # every 20th search is a slow one
        if now - load_time >= info_age:                  # refresh the view of the load
            for ends in open_until:
                while ends and ends[0] <= now:
                    heapq.heappop(ends)
            load, load_time = [len(ends) for ends in open_until], now
        if algorithm == "random":
            s = rng.randrange(SERVERS)
        elif algorithm == "round robin":
            s = i % SERVERS
        elif algorithm == "least connections":
            s = min(range(SERVERS), key=lambda k: (load[k], rng.random()))
        else:  # two choices: take the less loaded of two random servers
            s = min(rng.sample(range(SERVERS), 2), key=lambda k: load[k])
        end = max(now, heapq.heappop(free_at[s])) + work
        heapq.heappush(free_at[s], end)
        heapq.heappush(open_until[s], end)
        times.append(end - now)
    return sorted(times)

for info_age in (0, 0.1):
    for name in ("random", "round robin", "least connections", "two choices"):
        t = simulate(name, info_age)
        print(f"{info_age:>4} s  {name:<18} average {sum(t) / N * 1000:4.0f} ms   p90 {t[int(N * 0.9)] * 1000:4.0f} ms")
```
</details>

**What just happened:**

- Random and round robin let fast searches wait behind slow ones, although other servers are idle.
- With perfect knowledge, least connections removes nearly all waiting.
- With numbers that are only 0.1 seconds old, the same algorithm becomes the **worst**. For a tenth of a second *all* requests go to the server that looked empty, and it drowns. This is the **herd effect**.
- Two random choices avoids the herd, because each decision looks at a different pair.

Old numbers are normal: as soon as there are several balancers, each one sees only its own requests. That is why proxies use two choices, for example [Envoy](https://www.envoyproxy.io/docs/envoy/latest/intro/arch_overview/upstream/load_balancing/load_balancers) for its "least request" policy, and [nginx](https://nginx.org/en/docs/http/ngx_http_upstream_module.html) as `random two`. (nginx uses weighted round robin if you configure nothing.)

**A failure that looks like speed.** A broken server that answers every request with an error within 1 ms has the fewest open requests of all. Least connections then sends it *more* traffic. So the balancer must count errors as load, or stop using such a server. Google's SRE book describes this as [sinkholing traffic](https://sre.google/sre-book/load-balancing-datacenter/).

### Preview: hashing, when the server matters

Sometimes a request should always reach the same server, for example because this server has the matching data in its cache. The simple way is `server = hash(key) mod N`. It works until *N* changes: going from 10 to 11 servers sends **91 %** of the keys to a different server, and the caches are suddenly useless. **Consistent hashing** moves only about 1 of 11 keys, **9 %**. [Lesson 07](07_replication_partitioning_consistent_hashing.md) explains how.

## 3. Health checks: who is still alive?

The balancer asks each server regularly: "Are you well?" After a few failures in a row it stops sending requests there; after some successes it starts again. Three decisions are hidden in this simple idea.

**How fast?** Suppose RailGo checks every 10 seconds and removes a server after 3 failures. A dead server then receives traffic for up to 30 seconds. Its share is 6,000 ÷ 15 = 400 requests per second, so up to **12,000 requests fail**. Shorter intervals help, but a check that is too nervous removes servers that were only busy for a moment. Two additions work better than a shorter interval:

- **Passive checks:** the balancer watches real requests and stops using a server after several errors in a row. That takes less than a second under load.
- **One retry on another server**, for requests that may safely be repeated, such as a search. The user notices nothing. A booking must not be repeated blindly ([lesson 10](10_api_design.md) covers idempotency keys).

As a reference, an AWS Application Load Balancer checks every 30 seconds by default, removes a server after 2 failures, and brings it back after 5 successes ([documentation](https://docs.aws.amazon.com/elasticloadbalancing/latest/application/target-group-health-checks.html), as of December 2026).

**How deep?**

| Check | What it tests | Danger |
|---|---|---|
| **Shallow** (liveness) | the process answers | misses a server that is alive but useless |
| **Local** | also its own disk, memory, important threads | small, because servers rarely fail this together |
| **Deep** (dependencies) | also the database and other services | if the database hiccups for 10 seconds, **all** servers fail the check at once, and a small problem becomes a total outage |

Let the balancer use shallow or local checks. Watch dependencies with monitoring, and let the application react to them, for example by showing cached journeys.

**What if all servers look ill?** Then the check is probably wrong, not the servers. A good balancer then ignores the result and sends traffic to everybody. This is called **fail open**. The AWS balancer does it when no healthy server is left; Envoy already does it when [fewer than 50 %](https://www.envoyproxy.io/docs/envoy/latest/intro/arch_overview/upstream/load_balancing/panic_threshold) are healthy, because the remaining half could not carry the load anyway.

That this is not theory was visible in October 2025. During a large disruption in one AWS region, health checks of the network balancers alternated between "good" and "bad" for servers that were fine, so capacity was removed when it was needed most. The engineers [switched off the automatic failover](https://aws.amazon.com/message/101925/) for some hours. Automatic removal needs a brake.

### The life of a server behind a balancer

```mermaid
stateDiagram-v2
    [*] --> Starting
    Starting --> SlowStart: checks pass
    SlowStart --> InService: caches are warm
    InService --> Unhealthy: failures in a row
    Unhealthy --> SlowStart: successes in a row
    InService --> Draining: deployment or scale-in
    Draining --> [*]: no open requests, or time is up
```

*Reading the diagram:* two states are easy to forget.

- **Draining** makes deployments invisible: the server receives no *new* requests, finishes the open ones, and then stops. For searches 30 seconds are plenty. For connections that live for an hour you need a longer limit and clients that reconnect politely.
- **Slow start** protects a fresh server. Its caches are empty and its connection count is zero, so least connections would bury it under requests. Its share is increased over a minute instead.

A rolling deployment of RailGo takes the 15 servers one by one through this circle. At any moment 14 of 15 are working. If the new version fails its checks, the deployment stops after the first server.

## 4. Sticky sessions and long-lived connections

With a **sticky session** the balancer remembers, usually in a cookie, which server a user belongs to. It is tempting, because old software with sessions in memory works at once. The price:

- When the server dies or is replaced, its users lose their sessions.
- The load becomes uneven: heavy users stay together, and new servers only receive new users.
- Every deployment must wait for sessions to end.

So the better answer is to move the state out ([lesson 02](02_scalability_availability_reliability.md), section 2). Stickiness is acceptable as an *optimisation*, when losing it costs only time: a server that has the user's data in its cache, or large uploads in several parts.

**WebSockets** and other long connections are sticky by nature: a connection lives on one server. Three consequences for RailGo's live delays:

1. Count **connections**, not requests, when you balance and when you scale.
2. After adding servers, the old connections stay where they are. The balance only recovers as clients reconnect.
3. When a server with 20,000 connections dies, 20,000 clients come back at the same moment. Let each client wait a random time, for example 0–30 seconds, which turns the wave into about 670 per second. (Servers that do nothing but hold connections can carry ten times as many, as in the [chat case study](../02-case-studies/05_chat_and_messaging.md). Then the wave is ten times higher, too.)

## 5. Reverse proxy, API gateway, load balancer: who does what?

All three stand between client and server, and one product often plays all three roles. So discuss the *jobs*, not the product names:

| Role | Its job | RailGo |
|---|---|---|
| **Load balancer** | choose a healthy server | in front of each group |
| **Reverse proxy** | everything a web server needs once per request: TLS, compression, caching, limits for size and time | nginx or Envoy, or the managed balancer |
| **API gateway** | rules per *client*: who are you, what may you do, how much may you use? | for the travel agencies that use RailGo's API |

An API gateway pays off when many clients need the same rules: keys, quotas, versions, a bill. For a single web application it is often one more hop without a benefit.

Two warnings:

- **No business logic in the gateway.** "If the customer has a rail card, reduce the price" belongs in a service. Otherwise every team must change the same central component, and it becomes a bottleneck for people instead of requests.
- **Retry in one place only.** If the app, the gateway and the service each try three times, one failing database query is attempted 3 × 3 × 3 = **27 times**, exactly when the database is in trouble ([lesson 12](12_resilience_patterns.md)).

**Between internal services** there are three ways to balance:

| Way | How | Price |
|---|---|---|
| a central proxy | all calls go through a balancer | one more hop, about 0.5 ms per call |
| **client-side** | each client knows the list of servers and chooses itself | a library in every language, a register of servers |
| a **sidecar** | a small proxy next to each service (service mesh) | more CPU and more to operate |

Start with the central proxy. Change when hundreds of services call each other and the hops add up.

## 6. Who balances the balancer?

In [lesson 02](02_scalability_availability_reliability.md) every request passes the balancer, so it must not be a single point of failure. From small to large:

1. **A pair with a floating address.** Two machines, one active. If it dies, the second takes over its IP address within seconds. Simple, but half of the hardware waits, and one machine must carry everything.
2. **Several active balancers behind DNS.** The name has one address per zone. The clients spread themselves. If a zone fails, its address is removed. Managed cloud balancers work like this.
3. **One address, many machines.** The network routers send packets for the same IP address to many balancers, chosen by a hash of the connection. Google's [Maglev](https://research.google/pubs/maglev-a-fast-and-reliable-software-network-load-balancer/) (2016) is the well-known description. If a balancer disappears, the routers send its connections to a different one. So all of them use consistent hashing and pick the same server for the same connection, and the connection survives.

For most designs "a managed balancer with nodes in three zones" is enough, if you can say why.

### World-wide balancing

RailGo gets users in Asia, while the servers are in Europe. A round trip takes 150 ms. A new secure connection needs about three: one for TCP, one for TLS 1.3, one for the request. That is **450 ms** before anything is visible. There are two tools for sending users to a near location:

| | **DNS-based** | **Anycast** |
|---|---|---|
| How | the name server answers with the address of a near or healthy region | many locations announce the *same* IP address, the internet chooses a near one |
| Failover | as slow as the caches: the TTL (e.g. 60 s), and [some resolvers ignore it](https://sre.google/sre-book/load-balancing-frontend/) | seconds, no client keeps an old address |
| Weakness | often sees only the user's name server, not the user; coarse steering | needs a global network: a CDN or a cloud service |
| Use | choosing a region | reaching the nearest edge |

They are often combined. (What several regions mean for the *data*: [lesson 20](20_multi_region_systems.md).) Even **without** a second region an **edge** location helps, a small site near the users that accepts their connections:

```mermaid
flowchart LR
    U["User in Asia"] -->|"3 round trips<br/>of 20 ms"| E["Edge in Asia<br/>TLS ends here"]
    E -->|"1 round trip of 150 ms<br/>on an open connection"| LB["Load balancer<br/>in Europe"]
    LB --> A["App servers<br/>in 3 zones"]
```

*Reading the diagram:* the handshakes stay in the neighbourhood (3 × 20 ms), and only the request itself travels to Europe (150 ms). Together **210 ms** instead of 450, without moving a single server. [Lesson 05](05_cdn_and_edge.md) continues here.

A second region with its own servers raises two questions that belong in every answer:

- **Where does the data live?** Searches read timetables, which are easy to copy. Bookings change data. Either they all go to one region, or you must handle conflicts ([lesson 08](08_consistency_cap_and_consensus.md)).
- **Can the rest carry the load?** If Europe fails, Asia receives everything. If it is sized for its own users only, the second region fails right after the first.

## Visualize it

One search from the client to the server and back, with a server that dies at the wrong moment:

```mermaid
sequenceDiagram
    participant U as User
    participant L as Load balancer
    participant S3 as Server 3
    participant S9 as Server 9
    U->>L: GET /search Paris to Rome
    Note over L: two random choices, server 3 is less busy
    L->>S3: forward the request
    Note over S3: crashes
    S3--xL: connection reset
    Note over L: a search is safe to repeat, count an error for server 3
    L->>S9: the same request, once more
    S9-->>L: 200, 12 connections found
    L-->>U: 200, a little slower than usual
    Note over L: more errors in a row, server 3 is taken out
```

*Reading the diagram:* the user sees a slightly slower page and no error. Three ideas of this lesson work together: the algorithm chooses, the passive check notices, and the single retry hides the failure. For `POST /book` the balancer would return the error, because the first server may have stored the booking before it crashed.

## Common mistakes

- **Drawing one load balancer box and moving on.** → Say that it is managed and present in several zones, and what it does when a server fails.
- **Layer 4 in front of HTTP/2 or gRPC services.** All requests of a connection land on one server. → Balance per request.
- **Deep health checks at the balancer.** A short database problem removes every server. → Check the server itself, and fail open.
- **Sticky sessions as a design.** They hide state in the servers. → Move sessions into a shared store; use stickiness only as an optimisation.
- **Deploying without draining.** Each deployment then cuts open requests. → Drain, replace, slow start.
- **Trusting DNS for a quick failover.** Clients keep old addresses. → Plan minutes, or use anycast.

## Interview corner

**Q1. When do you choose layer 4, and when layer 7?**

<details><summary>Answer</summary>

Layer 7 for web traffic: I want routing by path, retries, metrics per URL and balancing per request. Layer 4 when the protocol is not HTTP, when TLS must reach the server unopened, or as a very fast first stage in front of several layer 7 proxies. The classic mistake is layer 4 with gRPC: one long connection carries all requests, so they all hit the same server.
</details>

**Q2. Why is "send it to the least loaded server" not always best?**

<details><summary>Answer</summary>

Because the balancer's knowledge is old or incomplete. With several balancers, or delayed numbers, all of them choose the same apparently idle server and overload it. Picking two servers at random and taking the less loaded one is nearly as good with fresh numbers and stays good with old ones. In addition, a broken server that fails quickly looks idle, so errors must count.
</details>

**Q3. What should a health check test?**

<details><summary>Answer</summary>

For the balancer: that this server can do its own work, meaning the process answers and its local resources are fine. Not the shared dependencies, because then one database problem marks all servers as ill at once. I would add passive checks on real traffic for speed, a threshold of a few failures against false alarms, and fail-open behaviour if most servers look ill. Dependencies are watched by monitoring.
</details>

**Q4. How do you deploy a new version without failing requests?**

<details><summary>Answer</summary>

Rolling: take one server out of rotation, let it finish its open requests (draining), replace it, wait for its health check, and increase its traffic slowly. Watch the error rate and stop automatically if it rises. I need spare capacity of at least one server, and both versions must work with the same database schema at the same time. Long-lived connections get a longer limit, and their clients reconnect after a random delay.
</details>

**Q5. Is the load balancer not a single point of failure itself?**

<details><summary>Answer</summary>

It would be if it were one machine. A managed balancer consists of nodes in several zones, with one address per zone in DNS. In your own data centre you use a pair with a floating address, or many balancers that share one address through the routers and pick servers by consistent hashing. What remains is the shared configuration: a wrong rule breaks all nodes at once, so its changes are also rolled out step by step.
</details>

## Exercises

### Exercise 1 — choose the balancer (easy)

Layer 4 or layer 7, and which algorithm? (a) an online shop with separate services for `/cart` and `/search`; (b) read copies of a PostgreSQL database; (c) a chat with 200,000 WebSocket connections; (d) a group of cache servers, each responsible for a part of the keys.

<details><summary>Solution</summary>

- **(a)** Layer 7, because the path decides. Least requests with two choices.
- **(b)** Layer 4, because the protocol is not HTTP. Least connections, since database connections live long and queries are uneven. Better still: a connection pool that knows which node is the primary.
- **(c)** Both work: layer 7 if the path or the login decides, layer 4 if raw connections are enough. Least **connections**.
- **(d)** Neither round robin nor least connections: the *key* must decide. Consistent hashing, usually in the client library.
</details>

### Exercise 2 — the cost of slow detection (medium)

A service receives 12,000 requests per second on 20 servers. Health checks run every 5 seconds, and 3 failures remove a server. (a) How many requests can fail when one server dies? (b) What changes with passive checks that react after 10 errors in a row? (c) Name one danger of removing servers that quickly, and a brake against it.

<details><summary>Solution</summary>

- **(a)** 12,000 ÷ 20 = 600 requests per second per server, for up to 15 seconds: about **9,000** failed requests.
- **(b)** 10 errors at 600 per second take about 17 ms, so roughly 10 requests per balancer fail, and a single retry hides most of them.
- **(c)** If a shared cause (database, bad release) produces errors everywhere, all servers are removed within a second. Brake: never remove more than a fixed share, for example 20 %, and fail open when too many look ill.
</details>

### Exercise 3 — the idle new servers (medium)

An internal service answers gRPC calls. Under load the team grows it from 4 to 8 servers. The four new ones stay at 2 % CPU, the old ones remain at 90 %. The balancer is a layer 4 balancer with least connections. Explain, and give a quick and a lasting solution.

<details><summary>Solution</summary>

- **Why:** gRPC keeps one HTTP/2 connection per client open for a long time. The balancer distributes connections, and there are no new ones, so the new servers get no work.
- **Quick:** let the servers close connections after a maximum age, for example 5 minutes plus a random part. The clients reconnect, and the new connections go to the new servers.
- **Lasting:** balance per request, with a layer 7 proxy that understands HTTP/2 (Envoy, a service mesh) or with client-side balancing over all server addresses.
- *How to notice it early:* compare the requests per second of the single servers. The average looked fine.
</details>

### Exercise 4 — a second region (hard)

RailGo opens a region in Singapore. Users there make 2,000 requests per second at peak, users in Europe 6,000. Of all requests, 3 % are bookings. Describe: how users reach a region, how many servers each region needs if one region may fail completely, where bookings are processed, and what a booking from Singapore costs in time.

<details><summary>Solution</summary>

- **Routing:** anycast or a CDN for the first contact, so that TLS ends near the user. The region is chosen by latency and health.
- **Servers:** for normal operation Europe needs 10 and Singapore 4 (2,000 ÷ 600, rounded up), plus zone reserves. But if one region fails, the other gets all 8,000 requests per second: 8,000 ÷ 600 = 13.3 → **14 servers in each region**. The peaks are some hours apart, so the real sum is smaller.
- **An alternative:** size Singapore small and, if Europe fails, answer only bookings and simple searches there. That is much cheaper and a legitimate decision if the business agrees.
- **Bookings:** 3 % of 8,000 = 240 per second, which one database handles easily. Keep the primary in Europe, and forward bookings from Singapore. Timetables are copied to both regions.
- **Time:** one round trip to Europe adds 150 ms. That is acceptable for a booking, **if** it is one call. Eight database calls from Singapore would cost 1.2 seconds. So forward the whole booking request to the European service, not each query.
</details>

## Recap

- A load balancer gives many servers one address and hides failures, deployments and growth.
- Layer 7 for HTTP (decides per request), layer 4 for everything else and for extreme rates (decides per connection). Long connections break layer 4 balancing.
- Two random choices is a robust default: close to perfect with fresh numbers, and immune to the herd effect with old ones. Count errors as load.
- Health checks: shallow, with a threshold, supported by passive checks and one safe retry. Fail open when most servers look ill.
- Drain before stopping, start slowly after starting.
- Sticky sessions are an optimisation, not a place for state.
- The balancer needs redundancy too. World-wide, DNS is simple and slow to change, anycast is fast and needs a global network.

## Go deeper

- [Google SRE book — load balancing in the datacenter](https://sre.google/sre-book/load-balancing-datacenter/) — why simple algorithms fail with uneven requests, and what Google does instead.
- [Google SRE book — load balancing at the frontend](https://sre.google/sre-book/load-balancing-frontend/) — DNS, virtual addresses and consistent hashing for the first step.
- [AWS Builders' Library — implementing health checks](https://aws.amazon.com/builders-library/implementing-health-checks/) — experiences with checks that caused the outage they should prevent.
- [Marc Brooker — the power of two random choices](https://brooker.co.za/blog/2012/01/17/two-random.html) — the herd effect and its cure, with graphs.
- [Maglev: a fast and reliable software network load balancer (Google, 2016)](https://research.google/pubs/maglev-a-fast-and-reliable-software-network-load-balancer/) — how one address is served by many machines.
- [Envoy — load balancing](https://www.envoyproxy.io/docs/envoy/latest/intro/arch_overview/upstream/load_balancing/load_balancing) — a modern proxy's options; good for checking the vocabulary of this lesson.

**Next:** [lesson 04 — Caching](04_caching.md).
