# Networking fundamentals — packets, layers and the numbers that matter

**02 · Core CS › Networking · Lesson 01** · ~75 min · Level: Core · Prerequisites: none (basic comfort with bytes and bits) · updated: 2026-11-13

## What you'll learn

- Explain **packet switching** and why the Internet uses it instead of reserving a wire for every conversation.
- Tell **LAN**, **WAN** and **the Internet** apart, and name the devices on the way (host, switch, router).
- Separate **bandwidth**, **latency** and **throughput**, and compute transmission and propagation delay by hand.
- Compute a **bandwidth-delay product** and say why a fast link can still feel slow.
- Describe the **TCP/IP model** and the **OSI model**, and say which layer a given protocol or problem lives at.
- Walk through **encapsulation**: how an application message is wrapped in a segment, a packet and a frame, and unwrapped on the other side.

## Big picture

Every system you will build in this course — a web API, a database cluster, a model-serving endpoint — talks to other machines. When something is slow, flaky or insecure, the cause is very often in the network, and you cannot debug it without a mental model of what the network does.

The model is surprisingly small. Machines cut data into small pieces (**packets**), each piece is passed from one device to the next until it arrives, and the whole job is organised into **layers** so that each layer solves one problem and can be swapped without touching the others.

An everyday analogy is the postal service. You write a letter (the message), put it in an envelope with an address (a packet), the envelope travels through sorting offices that look only at the address (routers), and the receiving house reads the letter. Nobody at a sorting office cares what the letter says, and you do not care which trucks it rode on. The envelope-inside-a-parcel-inside-a-container idea is exactly **encapsulation**, which you meet in section 5.

| Layer of the problem | Question it answers | Where this course covers it |
|---|---|---|
| Physical and link | How do bits cross one cable or Wi-Fi hop? | this lesson (overview) |
| Network (IP) | How does a packet find a machine across many networks? | [lesson 02](02_ip_addressing_and_routing.md) |
| Transport (TCP, UDP) | How do two programs exchange data reliably, or quickly? | [lesson 03](03_tcp_and_udp.md) |
| Application (DNS, HTTP) | What do the programs actually say to each other? | lessons 04 and 05 |
| Security (TLS) | How do we keep the conversation private and authentic? | [lesson 06](06_tls_and_https.md) |

## 1. Packet switching

There are two classic ways to connect two machines across a network.

- **Circuit switching** (the old telephone network): before you talk, the network reserves a path and a fixed slice of capacity for the whole call. Nobody else can use that slice, even when you are silent.
- **Packet switching** (the Internet): the data is cut into chunks called **packets**. Each packet carries a **header** (addresses and a few control fields) and a **payload** (a slice of your data). Every packet is forwarded independently, and packets from many conversations share the same links.

```mermaid
flowchart LR
    A["Laptop"] --> S1["Switch"]
    S1 --> R1["Router 1"]
    R1 --> R2["Router 2"]
    R1 --> R3["Router 3"]
    R2 --> R4["Router 4"]
    R3 --> R4
    R4 --> S2["Switch"]
    S2 --> B["Server"]
```

*Reading the diagram:* there are two possible routes between the laptop and the server (through Router 2 or Router 3). Packet switching lets consecutive packets of one conversation take either route, and lets another conversation use the same routers at the same time. A router is a device that looks at a packet's destination address and decides which outgoing link to use; [lesson 02](02_ip_addressing_and_routing.md) explains how.

Each router uses **store-and-forward**: it receives a whole packet, checks it, then sends it onwards. If packets arrive faster than the outgoing link can send them, they wait in a **queue** (a buffer). If the buffer is full, the router **drops** a packet. Dropping is not a bug; it is how the network says "slow down", and TCP ([lesson 03](03_tcp_and_udp.md)) listens for it.

**Why share links?** Statistical multiplexing. Suppose a 1 Mbit/s link, and every user needs 100 kbit/s while active but is active only 10% of the time. Circuit switching must reserve a slice per user, so it supports 10 users. With packet switching, 35 users can share the link: the chance that more than 10 of them are active at the same instant is about 0.04% (a binomial calculation, the classic example in Kurose and Ross). Almost always there is enough capacity, and the 3.5x gain in users is free. The price: when too many are active at once, packets queue up or are dropped. A circuit gives a guarantee; packets give efficiency.

**What just happened:** we did not run anything here; we computed. Ten users times 100 kbit/s fills the 1 Mbit/s link, so a circuit-switched link supports exactly ten. For packets the probability of more than ten of 35 users being active when each is active with probability 0.1 is the tail of a binomial distribution, which comes to 0.00042. Sharing is cheap because busy periods rarely coincide.

## 2. LAN, WAN, and the Internet

| Term | What it is | Typical devices | Typical speed and delay |
|---|---|---|---|
| **LAN** (local area network) | a network in one place: a home, an office, a data-centre rack | switch, Wi-Fi access point | 1 to 100 Gbit/s; well under 1 ms |
| **WAN** (wide area network) | links across cities or countries, usually rented from a carrier | routers, long-haul fibre | 1 Mbit/s to 100s of Gbit/s; 10s of ms |
| **The Internet** | thousands of independently run networks (called **autonomous systems**) joined by routers, agreeing on one addressing and one packet format (IP) | everything above | whatever the path gives |

Two devices you will see everywhere:

- A **switch** connects machines on the **same** LAN. It forwards frames using **MAC addresses** (a hardware address burned into a network card, such as `3c:22:fb:00:00:01`; the example is made up).
- A **router** connects **different** networks. It forwards packets using **IP addresses**.

A **host** is any machine that sends or receives data (laptop, phone, server). When you load a web page, your host sends data through a switch or Wi-Fi access point, then your home router, then your internet provider's routers, possibly several carriers, and finally the server's own LAN. Every one of those devices is a **hop**.

**What just happened:** nothing to run, but the vocabulary matters. "Same LAN" means "reachable without a router, using MAC addresses". "Different network" means "a router has to be involved, using IP addresses". [Lesson 02](02_ip_addressing_and_routing.md) builds on exactly this split.

## 3. Bandwidth, latency, throughput

These three are constantly confused.

- **Bandwidth** is the *capacity* of a link: the maximum number of bits it can send per second (Mbit/s, Gbit/s). Think of the width of a pipe.
- **Latency** is the *delay*: how long one bit (or one packet) takes to get from A to B. Think of the length of the pipe. The **round-trip time (RTT)** is the delay there and back.
- **Throughput** is the *actual* rate you achieve: bits delivered per second. It is at most the bandwidth, and often much less, because of queueing, loss, protocol overheads or a slow sender.

Notation: **Mbit/s** is megabits per second; a **byte** is 8 bits. A 100 Mbit/s link moves at most 12.5 megabytes per second. Network people use bits; file sizes use bytes. This catches people out.

### The four delays of one hop

When a packet crosses one hop, the total delay is the sum of four parts.

| Delay | Meaning | Formula | Example |
|---|---|---|---|
| **Processing** | the router reads the header and picks a link | microseconds, ignore here | about 0 |
| **Queueing** | waiting behind other packets | depends on load; 0 to many ms | varies |
| **Transmission** | pushing all the packet's bits onto the wire | `packet size / bandwidth` | 1,500 B at 100 Mbit/s = 12,000 bit / 100,000,000 bit/s = **0.12 ms** |
| **Propagation** | the signal travelling along the cable | `distance / signal speed` | 1,000 km at about 200,000 km/s (light in fibre travels at roughly two thirds of its speed in a vacuum) = **5 ms** |

```mermaid
sequenceDiagram
    participant A as Sender
    participant R as Router
    participant B as Receiver
    Note over A: transmission delay: bits pushed out
    A->>R: packet travels, propagation delay
    Note over R: queueing and processing
    Note over R: transmission delay again on the next link
    R->>B: packet travels, propagation delay
```

*Reading the diagram:* transmission delay depends on **size and bandwidth** (it shrinks when the link gets faster). Propagation delay depends on **distance** (it never shrinks, because nothing travels faster than light). A faster link makes big transfers quicker, but it cannot shorten the time for the first byte to cross an ocean.

**Worked example.** London to New York is about 5,570 km. In fibre at 200,000 km/s the signal needs 5,570 / 200,000 = 0.02785 s, about 28 ms one way, so the **RTT cannot be below about 56 ms**, whatever you pay for. Real paths are longer than the great-circle line, so measured RTTs are typically larger; as an order of magnitude, tens of milliseconds for a transatlantic path. A 1 Gbit/s link does not change that floor.

**Another example.** Downloading 100 MB over a 100 Mbit/s link: 100 MB = 800 Mbit, so the transfer takes at least 8 s. Over a 1 Gbit/s link it takes at least 0.8 s. Here bandwidth dominates. Loading a tiny page of 5 KB from far away is the opposite: transmission takes microseconds, and the **round trips** (each at least 56 ms in the example above) dominate. Web performance work is mostly about **reducing the number of round trips**.

### Bandwidth-delay product

The **bandwidth-delay product (BDP)** is `bandwidth x RTT`. It is the amount of data that can be "in flight" (sent but not yet acknowledged) on the path, like the volume of the pipe. For a 100 Mbit/s path with a 50 ms RTT: 100,000,000 bit/s x 0.05 s = 5,000,000 bit = **625,000 bytes**. A sender that waits for an acknowledgement after every 64 KB can send only 64 KB per 50 ms, about 10 Mbit/s: one tenth of the link. That is why a fast link can feel slow, and it is the reason TCP's window size ([lesson 03](03_tcp_and_udp.md)) matters.

**What just happened:** the numbers above were computed by hand (and double-checked in Python while writing this lesson). The rules to remember: transmission delay = size / bandwidth; propagation delay = distance / speed; RTT is twice the one-way propagation plus everything else; BDP = bandwidth x RTT.

## 4. The layered models

The job "send data from a program here to a program there" is split into layers. Each layer talks to the layer above and below, and, conceptually, to the *same* layer on the other machine through a **protocol** (an agreed set of message formats and rules).

### The TCP/IP model (what the Internet actually uses)

| Layer | Job | Examples | Unit of data |
|---|---|---|---|
| **Application** | what the programs say | HTTP, DNS, SMTP, SSH | message |
| **Transport** | delivers data between two *programs* (ports) | TCP, UDP, QUIC | segment (TCP) or datagram (UDP) |
| **Internet (network)** | delivers packets between two *machines* across networks | IP, ICMP | packet |
| **Link** | moves frames across one hop | Ethernet, Wi-Fi | frame |

RFC 1122 (Requirements for Internet Hosts) describes this four-layer structure. Some textbooks split the bottom layer into "link" and "physical" to get five layers, which is the version Kurose and Ross teach.

### The OSI model (a teaching reference)

The International Organization for Standardization defined the seven-layer **OSI model** (Open Systems Interconnection). The Internet was not built from it, but people still use its numbers when they talk ("a layer 7 load balancer", "a layer 2 switch").

| OSI # | OSI layer | Rough TCP/IP equivalent | Example |
|---|---|---|---|
| 7 | Application | Application | HTTP, DNS |
| 6 | Presentation | (inside Application) | encoding, compression, TLS (arguable) |
| 5 | Session | (inside Application) | session management |
| 4 | Transport | Transport | TCP, UDP |
| 3 | Network | Internet | IP, routers |
| 2 | Data link | Link | Ethernet, MAC addresses, switches |
| 1 | Physical | Link | cables, radio, voltages |

```mermaid
flowchart TD
    subgraph OSI["OSI model"]
        direction TB
        o7["7 Application"]
        o6["6 Presentation"]
        o5["5 Session"]
        o4["4 Transport"]
        o3["3 Network"]
        o2["2 Data link"]
        o1["1 Physical"]
        o7 --> o6 --> o5 --> o4 --> o3 --> o2 --> o1
    end
    subgraph TCPIP["TCP/IP model"]
        direction TB
        t4["Application: HTTP, DNS"]
        t3["Transport: TCP, UDP"]
        t2["Internet: IP"]
        t1["Link: Ethernet, Wi-Fi"]
        t4 --> t3 --> t2 --> t1
    end
```

*Reading the diagram:* layers 5 to 7 of OSI collapse into the single TCP/IP application layer; layers 1 and 2 collapse into the link layer. When someone says "layer 4", they mean transport (TCP/UDP, ports); "layer 7" means application (HTTP). In practice, the boundaries are fuzzy: TLS, for example, sits between transport and application and does not fit neatly in either model.

**Why layers?** Each layer hides detail from the one above. HTTP does not care whether the packets travel over Wi-Fi or fibre; Wi-Fi does not care what HTTP is. You can replace IPv4 with IPv6, or TCP with QUIC, without rewriting every other layer. The cost is some overhead and occasional "layer violations" (a firewall that looks at HTTP is a layer-3 device peeking at layer 7).

**What just happened:** a table lookup you should be able to do from memory. Given "a switch", answer layer 2; "a router", layer 3; "TCP", layer 4; "HTTP", layer 7.

## 5. Encapsulation

When an application sends data, each layer **wraps** the data from above with its own header (and sometimes a trailer). The receiver **unwraps** in reverse. This is **encapsulation**.

```mermaid
flowchart TD
    A["Application message: HTTP request, e.g. 200 bytes"]
    T["Transport: TCP header (20 B, minimum) + message = segment"]
    N["Network: IP header (20 B, minimum) + segment = packet"]
    L["Link: Ethernet header (14 B) + packet + trailer (4 B) = frame"]
    P["Physical: the frame as bits on the wire or radio"]
    A --> T --> N --> L --> P
```

*Reading the diagram:* each box contains the previous one. A 200-byte HTTP request becomes a 220-byte segment, a 240-byte packet, and a 258-byte Ethernet frame (the sizes assume a minimal TCP header, a minimal IPv4 header, and Ethernet II framing with its 4-byte frame check sequence; real headers are often a little bigger because of options). The destination reverses the steps, reading the Ethernet header, then IP, then TCP, then hands the 200 bytes to the application.

Fields each layer adds, in plain terms:

- **TCP or UDP header:** source and destination **port** (which program), plus sequence numbers and flags for TCP.
- **IP header:** source and destination **IP address** (which machine), a **TTL** (time to live, a hop counter that stops loops), and the protocol number (TCP is 6, UDP is 17).
- **Ethernet header:** source and destination **MAC address** (which network card on this hop). The MAC addresses **change at every hop**; the IP addresses stay the same end to end.

**MTU and fragmentation.** Each link has a **maximum transmission unit (MTU)**, the largest packet it carries. Classic Ethernet uses 1,500 bytes. If a packet is larger than the next link's MTU, IPv4 routers could split it into **fragments**; in modern practice senders avoid this by choosing segment sizes that fit (TCP uses a **maximum segment size**, MSS, often 1,460 bytes: 1,500 minus 20 minus 20). A web page larger than 1,460 bytes therefore arrives as many segments.

**What just happened:** header sizes add up. For a tiny payload the headers are a large share of the bytes: a 1-byte message in TCP over IPv4 over Ethernet is 1 + 20 + 20 + 14 + 4 = 59 bytes on the wire (real frames are padded to a 64-byte minimum by Ethernet; the principle is what matters). For a full 1,460-byte segment the overhead is only about 5%. That is why chatty protocols with many tiny messages waste capacity.

## Visualize it

How one request descends through the stack on the sender, crosses a router, and ascends on the receiver:

```mermaid
sequenceDiagram
    participant App1 as Browser app
    participant Net1 as Sender OS: TCP, IP, link
    participant R as Router: IP and link only
    participant Net2 as Receiver OS: link, IP, TCP
    participant App2 as Web server app
    App1->>Net1: write request bytes
    Net1->>Net1: add TCP header then IP header then Ethernet header
    Net1->>R: frame to the router MAC
    R->>R: strip Ethernet, read IP, choose next hop, add new Ethernet header
    R->>Net2: frame to the receiver MAC
    Net2->>Net2: strip Ethernet then IP then TCP
    Net2->>App2: deliver request bytes
```

*Reading the diagram:* the router only goes up to the IP layer: it never looks at TCP or the HTTP request. It rewrites the link-layer header for the next hop and keeps the IP packet unchanged (except for decreasing the TTL). Only the two end hosts run the transport and application layers. This is the **end-to-end principle**: keep the network simple and put intelligence at the edges.

## Common mistakes

- **Confusing bandwidth with latency.** "We bought a faster line" fixes big downloads, not slow first bytes. Ask whether the work is bytes (bandwidth) or round trips (latency).
- **Mixing bits and bytes.** A "100 Mbit/s" connection downloads at most 12.5 MB/s. Divide by 8, and then by a bit more for header overhead.
- **Quoting bandwidth as if it were throughput.** Measured throughput is lower because of loss, queueing and the sender's own limits (the congestion window in [lesson 03](03_tcp_and_udp.md)).
- **Thinking a router reads your HTTP.** A normal router looks only at the IP header. Devices that inspect higher layers (firewalls, load balancers, proxies) are doing extra work on purpose.
- **Treating OSI as the law.** The Internet follows the TCP/IP model; the seven OSI layers are a vocabulary. Protocols such as TLS and QUIC do not map cleanly to one OSI layer.
- **Assuming packets arrive in order, exactly once.** IP gives no such promise: packets can be dropped, duplicated or reordered. Reliability is the transport layer's job (TCP), not IP's.
- **Forgetting that MAC addresses change at every hop.** They identify a card on this link only; IP addresses are the end-to-end ones.
- **Ignoring physics.** No optimisation beats the speed of light in fibre. If the server is 10,000 km away, move the server (a CDN, a regional deployment) or send fewer round trips.
- **Ignoring headers on tiny messages.** Thousands of 1-byte messages cost far more than one message of 1,000 bytes. Batch them.

## Interview corner

**Q1. What is the difference between bandwidth, latency and throughput?**

<details><summary>Answer</summary>

Bandwidth is the maximum rate a link can carry (capacity, in bit/s). Latency is the time for data to travel from one point to another (or round trip, RTT). Throughput is the rate you actually achieve, bounded by the bandwidth but reduced by loss, queueing, protocol overhead and endpoint limits. A satellite link can have high bandwidth and high latency; a short cable can have the reverse.
</details>

**Q2. Explain packet switching versus circuit switching. Why did the Internet choose packets?**

<details><summary>Answer</summary>

Circuit switching reserves a path and capacity for the whole conversation, so it gives a guaranteed rate but wastes capacity when the users are idle. Packet switching splits data into packets that are forwarded independently and share links, so it uses capacity efficiently for bursty traffic and needs no set-up, but packets can queue, be lost, reorder or arrive late. Most data traffic is bursty, so packet switching supports many more users for the same capacity; the transport layer adds reliability where it is needed.
</details>

**Q3. Name the layers of the TCP/IP model and give a protocol for each.**

<details><summary>Answer</summary>

Application (HTTP, DNS, SSH), Transport (TCP, UDP, QUIC), Internet (IP, ICMP) and Link (Ethernet, Wi-Fi). The OSI model splits this into seven layers: application, presentation, session, transport, network, data link and physical.
</details>

**Q4. What is encapsulation? What changes at each hop and what stays the same?**

<details><summary>Answer</summary>

Each layer adds its own header to the data from the layer above, producing segment, packet and frame; the receiver strips them in reverse. As a packet crosses routers, the Ethernet header (MAC addresses) is rewritten at every hop and the IP TTL decreases, but the source and destination IP addresses and the TCP/UDP header stay unchanged end to end (apart from devices like NAT that rewrite addresses deliberately, [lesson 02](02_ip_addressing_and_routing.md)).
</details>

**Q5. A page loads quickly in the same city but slowly from another continent, even though the bandwidth is identical. Why?**

<details><summary>Answer</summary>

Round-trip latency: propagation delay grows with distance and cannot be reduced. A page load needs several round trips (DNS lookup, TCP handshake, TLS handshake, the request itself, further requests for resources), so each one multiplies the distance penalty. Fixes: serve from a closer location (CDN, regional deployment), reuse connections, reduce the number of round trips, and use newer protocol versions that save handshakes.
</details>

**Q6. What is the bandwidth-delay product and why does it matter?**

<details><summary>Answer</summary>

BDP = bandwidth x RTT: the number of bytes that can be in flight on the path. To fill a link, the sender must be allowed to have at least that much unacknowledged data outstanding. If the window is smaller than the BDP, the sender sits idle waiting for acknowledgements and throughput falls below the bandwidth. It is the reason window sizes and congestion control matter on fast, long-distance links.
</details>

**Q7. Which layer is a switch, a router and a load balancer at?**

<details><summary>Answer</summary>

A classic switch works at layer 2 (frames, MAC addresses); a router at layer 3 (IP packets). Load balancers come in two kinds: layer 4 (they forward connections by IP and port) and layer 7 (they read HTTP and can route by path or header); [lesson 10](10_networking_in_the_cloud.md) covers them.
</details>

## Exercises

Thinking and arithmetic exercises; there is no code to run. Use a calculator.

### Exercise 1 — which layer? (easy)

For each item, say which TCP/IP layer it belongs to: (a) a MAC address; (b) the port number 443; (c) an IPv4 address; (d) the `Host:` header of a web request; (e) a Wi-Fi access point.

<details><summary>Solution</summary>

(a) Link. (b) Transport. (c) Internet (network). (d) Application (HTTP). (e) Link (it forwards frames over radio; strictly layers 1 and 2).
</details>

### Exercise 2 — transmission and propagation (easy)

A 3,000-byte message is sent over a 10 Mbit/s link that is 2,000 km long (signal speed 200,000 km/s). Compute the transmission delay, the propagation delay, and the time until the **last** bit arrives.

<details><summary>Solution</summary>

Transmission: 3,000 x 8 = 24,000 bit / 10,000,000 bit/s = 2.4 ms. Propagation: 2,000 / 200,000 = 0.010 s = 10 ms. The last bit leaves the sender at 2.4 ms and then needs 10 ms to travel, so it arrives at about **12.4 ms** (ignoring queueing and processing).
</details>

### Exercise 3 — the download (medium)

You download a 450 MB file over a 200 Mbit/s connection. (a) What is the minimum time? (b) The link is shared with three other people who download at the same time, all getting equal shares. What is the minimum now? (c) How long would a 2 KB API response take on this link if the server's RTT is 80 ms and the request needs one round trip (ignore handshakes)?

<details><summary>Solution</summary>

(a) 450 MB = 3,600 Mbit; 3,600 / 200 = **18 s**. (b) Four equal shares: 50 Mbit/s each; 3,600 / 50 = **72 s**. (c) Transmission of 2 KB = 16,000 bit / 200,000,000 bit/s = 0.08 ms, negligible. The RTT dominates: about **80 ms**. Bandwidth matters for the file and is irrelevant for the tiny response.
</details>

### Exercise 4 — bandwidth-delay product (medium)

A link has a bandwidth of 1 Gbit/s and an RTT of 40 ms. (a) What is the BDP in bytes? (b) A sender may have at most 256 KB (262,144 bytes) unacknowledged. What is the best throughput it can reach, as a fraction of the link?

<details><summary>Solution</summary>

(a) 1,000,000,000 x 0.04 = 40,000,000 bit = **5,000,000 bytes** (5 MB). (b) The sender can send 262,144 bytes per RTT, i.e. 262,144 x 8 / 0.04 = 52,428,800 bit/s, about **52 Mbit/s: roughly 5%** of the link. A bigger window (at least 5 MB) is needed to fill it.
</details>

### Exercise 5 — header overhead (medium)

A program writes a 100-byte message through TCP over IPv4 over Ethernet (minimum headers: 20 + 20 + 14, plus 4 bytes of trailer). What fraction of the frame is not your data? How would the fraction change if you batched 10 such messages into one write?

<details><summary>Solution</summary>

Frame = 100 + 20 + 20 + 14 + 4 = 158 bytes; overhead = 58 bytes, about **37%**. A batched write of 1,000 bytes gives a 1,058-byte frame with the same 58 bytes of overhead: about **5.5%**, and you send one frame instead of ten (also fewer interrupts, fewer ACKs). It is the argument for batching and for connection reuse.
</details>

### Exercise 6 — why is it slow? (hard)

A team in Mumbai runs a service in a Virginia (US) data centre, roughly 13,000 km away. Users complain that each page takes seconds, even though the page is only 80 KB and everyone has a 100 Mbit/s connection. The page needs 1 DNS lookup, a TCP handshake, a TLS handshake (assume 1 round trip), the HTML request, and then 6 sequential requests for scripts and images. (a) What is the lowest possible RTT? (b) How many round trips approximately, and what is the minimum wait? (c) Propose three changes, in the order you would try them.

<details><summary>Solution</summary>

(a) One way at 200,000 km/s: 13,000 / 200,000 = 65 ms; RTT at least **130 ms** (real paths are longer, so 200 ms or more is plausible). (b) Round trips: DNS 1 (if not cached at a nearby resolver), TCP 1, TLS 1, HTML 1, then 6 sequential fetches = about **10**; 10 x 130 ms = **1.3 s at the very least**, and several seconds in practice when RTT is 200+ ms, even though the 80 KB itself takes 6.4 ms at 100 Mbit/s. (c) In order: put a **CDN** in front (static content from a nearby edge, TLS terminated nearby); **reuse connections and fetch in parallel** (HTTP/2 or HTTP/3 multiplexing, [lesson 05](05_http.md); preconnect hints); **reduce requests** by bundling and inlining critical resources, and consider a regional deployment of the dynamic part. Raising bandwidth is not on the list: the delay is round trips, not bytes.
</details>

## Recap

- The Internet uses **packet switching**: data is cut into packets that share links, are forwarded independently, may be queued, dropped or reordered.
- A **switch** forwards frames inside one LAN by MAC address; a **router** connects networks by IP address; every device on the way is a **hop**.
- **Bandwidth** is capacity, **latency** is delay, **throughput** is what you actually get. Transmission delay = size / bandwidth; propagation delay = distance / speed; the second one cannot be bought away.
- **Bandwidth-delay product** = bandwidth x RTT = how much data must be in flight to fill the path.
- **TCP/IP** has four layers (application, transport, internet, link); **OSI** has seven and is mainly a shared vocabulary ("layer 4", "layer 7").
- **Encapsulation** wraps data in a TCP/UDP header, then an IP header, then a link header; MAC addresses change at each hop, IP addresses are end to end.
- Performance work is usually about **fewer round trips** and **nearer servers**, not only faster links.

## Go deeper

- [Computer Networking: A Top-Down Approach — companion resources](https://gaia.cs.umass.edu/kurose_ross/) — Kurose and Ross, the standard university textbook, with slides and interactive exercises on delays and layers.
- [High Performance Browser Networking: Primer on latency and bandwidth](https://hpbn.co/primer-on-latency-and-bandwidth/) — Ilya Grigorik's free book; why latency, not bandwidth, limits most web pages.
- [RFC 1122 — Requirements for Internet Hosts: Communication Layers](https://www.rfc-editor.org/rfc/rfc1122) — the standard description of the link, internet, transport and application layers of the Internet.
- [RFC 791 — Internet Protocol](https://www.rfc-editor.org/rfc/rfc791) — the original IPv4 specification: header fields, TTL, fragmentation.
- [Wikipedia — OSI model](https://en.wikipedia.org/wiki/OSI_model) — the seven layers with the protocols and devices usually placed at each.
- [Beej's Guide to Network Programming](https://beej.us/guide/bgnet/) — a free guide that shows how layers appear when you write sockets code (used in [lesson 08](08_socket_programming_lab.ipynb)).
- [MDN — Evolution of HTTP](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Evolution_of_HTTP) — how the application layer grew on top of these foundations (a preview of [lesson 05](05_http.md)).

**Next:** [lesson 02 — IP addressing and routing](02_ip_addressing_and_routing.md).
