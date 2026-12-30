# TCP and UDP — ports, reliability and congestion control

**02 · Core CS › Networking · Lesson 03** · ~100 min · Level: Core · Prerequisites: [lesson 01 — Networking fundamentals](01_networking_fundamentals.md), [lesson 02 — IP addressing and routing](02_ip_addressing_and_routing.md) · updated: 2026-11-20

> **Companion lab:** [`03_tcp_and_udp_lab.ipynb`](03_tcp_and_udp_lab.ipynb) — simulate the TCP congestion window (slow start, AIMD sawtooth, timeouts), see why a bigger initial window speeds up short transfers, watch two flows converge to a fair share, and compute the retransmission timer. The sawtooth plot is in that lab.

## What you'll learn

- Explain what the **transport layer** adds on top of IP: **ports** and, for TCP, reliable ordered delivery.
- Compare **UDP** and **TCP**, and choose between them for a given application.
- Walk through the **TCP three-way handshake**, and the four-step **teardown**, and name the states involved (including **TIME_WAIT**).
- Explain how TCP achieves reliability: **sequence numbers, acknowledgements, retransmission** and **fast retransmit**.
- Distinguish **flow control** (do not overwhelm the receiver) from **congestion control** (do not overwhelm the network), and describe **slow start** and **AIMD**.
- Describe **head-of-line blocking** and why QUIC moved to UDP.

## Big picture

IP ([lesson 02](02_ip_addressing_and_routing.md)) delivers a packet to a **machine**, on a best-effort basis: it can lose, duplicate or reorder packets, and it does not say which program should receive the data. The **transport layer** fixes the first gap for everyone and the second for those who need it.

An analogy: IP is a postal service that delivers envelopes to a building, may lose some, and deliver others out of order. **UDP** adds an apartment number (the port) and nothing else: you drop a postcard and hope. **TCP** adds the apartment number **and** a careful clerk: numbered pages, receipts for each, resending missing pages, and slowing down if the postal service looks overloaded. You pay for the clerk with set-up time and some delay.

| | UDP (RFC 768) | TCP (RFC 9293) |
|---|---|---|
| Connection | none: just send datagrams | connection set up and torn down |
| Delivery | best effort: may be lost, duplicated, reordered | reliable, in order, no duplicates |
| Unit | datagram, boundaries preserved | byte stream, no boundaries |
| Header | 8 bytes | 20 bytes minimum |
| Flow and congestion control | none (the application must care) | built in |
| Typical use | DNS queries, video calls, games, QUIC, streaming | web (HTTP/1.1, HTTP/2), email, SSH, databases |

## 1. Ports and sockets

An IP address names a machine; a **port** names a **program** on it. A port is a 16-bit number (0 to 65535). The IANA registry splits them into **well-known ports** (0 to 1023, for standard services: 22 SSH, 53 DNS, 80 HTTP, 443 HTTPS), **registered ports** (1024 to 49151) and **dynamic or ephemeral ports** (49152 to 65535; operating systems often use their own range, Linux by default 32768 to 60999). A server listens on a fixed port; a client is assigned an ephemeral source port for each connection.

A connection (and a TCP socket) is identified by the **four-tuple**: source IP, source port, destination IP, destination port (plus the protocol). That is why one web server on port 443 can serve thousands of clients at once: each connection has a different source address or port, so the tuples differ. It is also why a NAT ([lesson 02](02_ip_addressing_and_routing.md)) must rewrite ports.

```mermaid
flowchart LR
    subgraph Client["Client 192.0.2.50"]
        B["Browser tab 1<br/>port 51000"]
        C["Browser tab 2<br/>port 51001"]
    end
    subgraph Server["Server 203.0.113.9"]
        W["Web server<br/>port 443"]
        D["DNS resolver<br/>port 53"]
    end
    B -->|"tuple 192.0.2.50:51000 to 203.0.113.9:443"| W
    C -->|"tuple 192.0.2.50:51001 to 203.0.113.9:443"| W
```

*Reading the diagram:* both tabs talk to the same server port, but they differ in the client port, so the server's operating system keeps the two connections apart. Incoming segments are delivered to the right socket by matching the whole tuple.

Programs use the **sockets API** to talk to the transport layer. [Lesson 08](08_socket_programming_lab.ipynb) is a hands-on lab; the shape of a localhost UDP exchange in Python looks like this (a sketch to read, not run here):

```python
import socket

server = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)   # DGRAM = UDP
server.bind(("127.0.0.1", 9999))                             # claim a port on the loopback address
client = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
client.sendto(b"ping", ("127.0.0.1", 9999))                  # one datagram, no connection
data, addr = server.recvfrom(1024)                           # data == b"ping"
```

`SOCK_STREAM` instead of `SOCK_DGRAM` gives TCP, with `listen`, `accept` and `connect` for the connection set-up.

**What just happened:** the point is the vocabulary. A **socket** is an endpoint a program holds; `bind` claims a local port; UDP sends one datagram with `sendto` and needs no connection. The same two programs over TCP would first `connect`, which triggers the handshake of section 3.

## 2. UDP: very little, on purpose

The UDP header is four fields of 16 bits each: source port, destination port, length and a checksum (RFC 768). That is all. UDP gives you:

- **Ports** (multiplexing several programs on one machine).
- **A checksum** to detect corrupted datagrams (optional in IPv4, mandatory in IPv6).
- **Message boundaries:** one `sendto` of 100 bytes arrives as one datagram of 100 bytes, or not at all.

It does **not** give you reliability, ordering, retransmission, congestion control or a connection. A lost datagram simply never arrives and nobody tells you.

Why would anyone want that?

- **Latency matters more than completeness:** a late audio sample is useless, so retransmitting it is worse than skipping it (voice and video calls, live games).
- **Tiny request and response:** a DNS query ([lesson 04](04_dns.md)) fits in one datagram each way; a TCP handshake would triple the cost.
- **You want your own rules:** QUIC (RFC 9000) builds reliable, congestion-controlled, encrypted streams **on top of UDP**, so it can evolve without waiting for operating systems to change TCP.

Because UDP has no congestion control, a careless application can flood a network; well-behaved UDP applications implement their own rate control.

**What just happened:** UDP is the thin wrapper: IP plus ports plus a checksum. Everything TCP does in the next sections is something a UDP application must do itself if it needs it.

## 3. The TCP connection: three-way handshake

TCP is **connection-oriented**: before data flows, the two sides agree to talk and exchange starting numbers. Each byte of the stream has a **sequence number**; each side picks a random **initial sequence number** (ISN) so that stray segments from old connections are not mistaken for new ones. The set-up uses three segments, the **three-way handshake**:

```mermaid
sequenceDiagram
    participant C as Client
    participant S as Server
    Note over S: LISTEN
    C->>S: SYN, seq = x
    Note over C: SYN_SENT
    S->>C: SYN+ACK, seq = y, ack = x+1
    Note over S: SYN_RECEIVED
    C->>S: ACK, ack = y+1
    Note over C,S: ESTABLISHED, data can flow
```

*Reading the diagram:* the **SYN** flag means "synchronise sequence numbers": the client says "my first byte will be number x". The server answers with its own SYN (its starting number y) and an **ACK** acknowledging x+1 (the next byte it expects from the client; the SYN itself uses one sequence number). The client's final ACK acknowledges y+1. After one round trip the client may already send data (it can include data with the third segment); the server can send once it has received the final ACK. So a new connection costs **one RTT** before the first request byte reaches the server, which is why connection reuse matters ([lesson 01](01_networking_fundamentals.md)'s round-trip arithmetic).

Things worth knowing:

- **Options** are negotiated in the SYN segments: the **maximum segment size** (MSS), the **window scale** factor (RFC 7323) that lets the 16-bit window field describe windows larger than 64 KB, **SACK** (selective acknowledgements, RFC 2018) and timestamps.
- **SYN flood:** an attacker sends many SYNs and never completes the handshake, filling the server's table of half-open connections. **SYN cookies** let the server avoid storing state until the final ACK.
- A segment to a closed port is answered with **RST** (reset), which tells the sender "no such connection": that is the "connection refused" error you see when no server is listening.

**What just happened:** you can now read a packet capture: `[S]` is a SYN, `[S.]` is SYN+ACK, `[.]` is a plain ACK. Three segments, one round trip, and both sides have agreed on starting numbers, window sizes and options.

## 4. Reliability: sequence numbers, ACKs, retransmission

TCP presents a **reliable, ordered byte stream** on top of unreliable IP. The mechanism is simple in outline:

1. The sender cuts the stream into **segments**, each labelled with the sequence number of its first byte.
2. The receiver sends back an **acknowledgement** carrying the next byte it expects (a **cumulative ACK**: "I have everything up to here").
3. The sender keeps a copy of unacknowledged data and a **retransmission timer** (the RTO, computed from measured round-trip times; the lab implements the RFC 6298 estimator). If the ACK does not arrive in time, it resends.
4. The receiver reorders segments by sequence number, discards duplicates, and delivers bytes to the application **in order**.

Waiting for each ACK before sending the next segment would waste the link (the bandwidth-delay product of [lesson 01](01_networking_fundamentals.md)), so the sender keeps a **window** of several segments in flight at once (a **sliding window**).

**Fast retransmit.** Waiting for the timer is slow. When a segment is lost but later ones arrive, the receiver keeps repeating the same ACK ("still need byte 3000"). Three **duplicate ACKs** in a row are taken as a strong hint that one segment was lost (and not only reordered), and the sender resends it **immediately**, without waiting for the timeout (RFC 5681).

```mermaid
sequenceDiagram
    participant S as Sender
    participant R as Receiver
    S->>R: segment 1
    R->>S: ACK 2
    S->>R: segment 2 (lost on the way)
    S->>R: segment 3
    R->>S: ACK 2 (duplicate 1)
    S->>R: segment 4
    R->>S: ACK 2 (duplicate 2)
    S->>R: segment 5
    R->>S: ACK 2 (duplicate 3)
    Note over S: three duplicate ACKs, so resend 2 now
    S->>R: segment 2 (retransmission)
    R->>S: ACK 6
```

*Reading the diagram:* here segments are numbered for readability (real TCP numbers bytes). Segment 2 never arrives, so every later segment makes the receiver repeat "I still want 2". After the third duplicate, the sender resends segment 2 without waiting for the timer. The receiver already holds 3, 4 and 5, so its next ACK jumps straight to 6. With **SACK**, the receiver also tells the sender exactly which later segments it holds, so the sender resends only the gap.

**Two small features that surprise people.** **Delayed ACKs:** a receiver may wait up to a short time (tens of milliseconds) to combine an ACK with data going the other way, so ACKs are not always immediate. **Nagle's algorithm:** a sender holds small writes back until the earlier data is acknowledged, to avoid sending many tiny segments; interactive programs that need low latency (games, some RPC systems) switch it off with the `TCP_NODELAY` socket option.

**What just happened:** reliability = numbering + acknowledgement + resending + reordering. The cost shows up in the diagram: segments 3, 4 and 5 arrived but could not be given to the application until 2 was repaired. That delay is **head-of-line blocking**, which section 8 returns to.

## 5. Flow control: protect the receiver

A fast sender can overrun a slow receiver, whose buffer is finite. TCP's answer is the **receive window** (`rwnd`): in every ACK the receiver advertises how much free buffer space it has, and the sender must never have more than that unacknowledged. If the application stops reading, the window shrinks towards 0 and the sender pauses (a **zero window**); when space frees up, the receiver announces it again. The 16-bit window field is scaled by the window-scale option, so windows of megabytes are possible on fast, long paths (the bandwidth-delay product from [lesson 01](01_networking_fundamentals.md) says how large they must be).

**Flow control** is about the receiver. **Congestion control** (next) is about the network in between. The sender obeys both:

`bytes in flight <= min(rwnd, cwnd)`

where `cwnd` is the **congestion window**.

## 6. Congestion control: protect the network

If every sender transmitted as fast as its receiver allowed, routers' queues would overflow and the network would collapse, with packets dropped and retransmitted again and again. That actually happened to the early Internet in 1986, and congestion control was added to TCP afterwards. The idea: the sender **estimates** how much the network can take, by probing, and treats packet loss (and, in some algorithms, rising delay) as the signal to slow down.

The sender keeps a **congestion window** `cwnd` (in segments; real TCP counts bytes). The classic rules (RFC 5681), simulated step by step in the lab:

1. **Slow start.** Start with a small `cwnd` (the **initial window**, 10 segments since RFC 6928) and **double** it every round trip (each ACK adds one segment). The name is ironic: the growth is exponential, "slow" only compared with sending everything at once. Slow start ends when `cwnd` reaches the **slow-start threshold** `ssthresh`, or when loss occurs.
2. **Congestion avoidance (additive increase).** Above `ssthresh`, grow by **one segment per RTT**: gentle probing for more capacity.
3. **Multiplicative decrease.** On loss signalled by three duplicate ACKs, **halve** `cwnd` (and set `ssthresh` to that value), then continue with additive increase. On a **timeout**, which signals more serious trouble, restart from `cwnd = 1` with slow start.

Together, "additive increase, multiplicative decrease" is **AIMD**. It produces the **sawtooth** pattern, and it has a famous property: competing flows converge to an equal share of the bottleneck (the lab shows two flows doing so).

Here is the lab's simulation of one sender on a path that holds 40 segments (the window is on the vertical axis, round-trip times on the horizontal one):

| RTT | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | ... |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `cwnd` | 1 | 2 | 4 | 8 | 16 | 32 | 64 | 32 | 33 | 34 | ... |

*Reading the table:* slow start doubles to 64, which is more than the path can carry, so a loss is detected and the window is halved to 32; from there it grows by one per RTT until it overshoots 40 again. The lab draws the whole picture, including a variant where a timeout sends the window back to 1, with the numbers behind it.

**Algorithms beyond Reno.** The rules above are the classic "Reno" behaviour. Modern stacks use refinements: **CUBIC** (RFC 9438), which grows the window as a cubic function of time since the last loss and is the default on Linux, and **BBR** from Google, which estimates the bottleneck bandwidth and round-trip time instead of reacting mainly to loss. As of November 2026 these are the main general-purpose choices; check your operating system's documentation for its default, because it can be changed per host.

**Throughput limits.** In steady state a TCP sender sends at most one window per RTT, so throughput is about `min(cwnd, rwnd) x MSS / RTT`. With a 50 ms RTT, a window of 10 segments of 1,460 bytes gives 14,600 bytes x 8 / 0.05 s = 2.3 Mbit/s: far below a gigabit link. Short transfers never leave slow start, which is why latency (RTT), not bandwidth, decides how fast small web pages load.

**What just happened:** TCP has two windows, one from the receiver (`rwnd`, told) and one from the sender's own estimate of the network (`cwnd`, inferred from loss). The smaller wins. That is why a fast link plus a big receive buffer still starts slowly after connecting: `cwnd` needs several round trips to grow.

## 7. Closing a connection and TIME_WAIT

TCP connections are **full duplex**: each direction is closed independently. The usual closing sequence uses four segments:

```mermaid
sequenceDiagram
    participant A as Side A
    participant B as Side B
    A->>B: FIN
    Note over A: FIN_WAIT_1
    B->>A: ACK
    Note over A: FIN_WAIT_2
    Note over B: CLOSE_WAIT
    B->>A: FIN
    Note over B: LAST_ACK
    A->>B: ACK
    Note over A: TIME_WAIT, then CLOSED
    Note over B: CLOSED
```

*Reading the diagram:* side A says "I have no more data" with a **FIN**; B acknowledges, may keep sending its own data, and later sends its own FIN; A acknowledges. (If both ACK and FIN are combined, three segments are enough.) A **RST** instead aborts the connection immediately, discarding queued data: it is used for errors, refused connections, and by some servers to close abruptly.

**TIME_WAIT.** The side that closes first (here A) does not disappear at once: it stays in **TIME_WAIT** for twice the **maximum segment lifetime** (MSL), because (1) its final ACK might be lost, so B might resend its FIN and A must still be able to answer; and (2) late duplicate segments from this connection should die out before the same four-tuple is reused. RFC 9293 gives MSL as 2 minutes, which means 4 minutes; Linux uses a fixed 60 seconds. This is normal, not a bug, but a server that **opens and closes many short connections** (a client making thousands of requests per second to one server) can pile up TIME_WAIT entries and run out of ephemeral ports for that destination. The fix is to **reuse connections** (keep-alive, pooling, HTTP/2), not to shorten timers blindly.

A compact picture of the main client-side states:

```mermaid
stateDiagram-v2
    [*] --> CLOSED
    CLOSED --> SYN_SENT: connect, send SYN
    SYN_SENT --> ESTABLISHED: receive SYN+ACK, send ACK
    ESTABLISHED --> FIN_WAIT_1: close, send FIN
    FIN_WAIT_1 --> FIN_WAIT_2: receive ACK
    FIN_WAIT_2 --> TIME_WAIT: receive FIN, send ACK
    TIME_WAIT --> CLOSED: wait 2 x MSL
```

**What just happened:** you can read the output of `ss -tan` (or `netstat -an`) by state name: many `ESTABLISHED` is normal, many `TIME_WAIT` means lots of short connections that closed first on this side, many `CLOSE_WAIT` usually means **your application forgot to close** sockets after the peer closed theirs, and many `SYN_RECV` can be a SYN flood.

## 8. Head-of-line blocking

TCP delivers one **ordered** byte stream. If one segment is lost, everything after it must wait in the receiver's buffer until the missing one is retransmitted, even though it has arrived. This is **head-of-line (HOL) blocking** at the transport layer. For a single request and response that is fine; it hurts when several independent things share one connection. HTTP/2 ([lesson 05](05_http.md)) multiplexes many requests ("streams") over a single TCP connection, so a single lost packet stalls **all** the streams, even though the data in the other streams was intact.

```mermaid
flowchart LR
    subgraph TCP["One TCP connection, one ordered byte stream"]
        direction LR
        a1["A1"] --> b1["B1"] --> a2["A2 lost"] --> b2["B2"] --> a3["A3"]
    end
    note["B2 and A3 arrived but are held back until A2 is retransmitted"]
    TCP --> note
```

*Reading the diagram:* requests A and B are interleaved on the same ordered stream. When A2 is lost, B2 and A3 have already arrived, but TCP cannot hand them to the application before A2. QUIC (RFC 9000) avoids this by giving each stream its own ordering: a loss in stream A delays only stream A. To change TCP's behaviour (which lives in operating-system kernels and in middleboxes that inspect or modify it), the designers instead put QUIC on **UDP** and implemented reliability, congestion control and encryption in user space. HTTP/3 (RFC 9114) runs on QUIC. As of November 2026, a large share of web traffic from major browsers to large providers uses HTTP/3, but TCP remains the base for most other traffic.

**What just happened:** head-of-line blocking is the cost of "in-order bytes". The fix is not "less loss" but "independent streams", and that is what justifies the large engineering effort of QUIC.

## Visualize it

All three TCP mechanisms side by side, as one decision a sender makes for each segment it considers sending:

```mermaid
flowchart TD
    Start["Data waiting to be sent"] --> Q1{"Bytes in flight less than rwnd?"}
    Q1 -->|"no"| W1["Wait: the receiver's buffer is full"]
    Q1 -->|"yes"| Q2{"Bytes in flight less than cwnd?"}
    Q2 -->|"no"| W2["Wait: the network may be full"]
    Q2 -->|"yes"| Send["Send a segment and start the timer"]
    Send --> Ack{"What comes back?"}
    Ack -->|"new ACK"| Grow["Grow cwnd: double per RTT in slow start, plus 1 per RTT after"]
    Ack -->|"3 duplicate ACKs"| Fast["Fast retransmit, halve cwnd"]
    Ack -->|"nothing before the RTO"| Slow["Retransmit, cwnd back to 1, double the RTO"]
```

*Reading the diagram:* the first two diamonds are the two windows: flow control (`rwnd`) and congestion control (`cwnd`). After sending, the three outcomes are good news (grow), a mild loss signal (halve) and a severe one (restart). The same pattern, whatever the algorithm, is "probe upwards, back off when the network complains". The lab plots exactly this behaviour as a sawtooth.

## Common mistakes

- **Assuming UDP is "just faster TCP".** It is faster only because it skips reliability, ordering and congestion control. If you need those, you must build them, and doing so well is hard.
- **Assuming TCP preserves message boundaries.** It is a byte stream: two `send` calls of 100 bytes can arrive as one `recv` of 200 or as three smaller ones. Protocols on TCP must frame their messages (length prefixes, delimiters).
- **Confusing flow control with congestion control.** `rwnd` protects the receiver's buffer; `cwnd` protects the network. Both limit the sender.
- **Reading "reliable" as "guaranteed delivery".** TCP guarantees that what the receiver's application reads is correct and in order, or that the connection fails with an error. A successful `send` only means the data was copied into the local kernel buffer, not that it arrived.
- **Opening a new connection per request.** Each handshake costs a round trip (more with TLS), and each new connection restarts slow start. Reuse connections.
- **Panicking about TIME_WAIT.** It is part of the protocol. Fix the cause (connection churn), not the symptom.
- **Ignoring CLOSE_WAIT.** A growing pile of CLOSE_WAIT sockets means your program is not closing connections after the peer did: a resource leak.
- **Leaving Nagle on for latency-critical small messages.** If every small write seems to be delayed by tens of milliseconds, try `TCP_NODELAY` (and batch writes instead where you can).
- **Blaming bandwidth for a slow small download.** Short transfers are limited by round trips and the initial window, not by the link speed.
- **Using TCP for real-time media.** A retransmitted old frame arrives too late to be useful, and head-of-line blocking delays the newer ones.

## Interview corner

**Q1. What is the difference between TCP and UDP, and when would you choose each?**

<details><summary>Answer</summary>

TCP is connection-oriented and gives a reliable, ordered byte stream with flow and congestion control; UDP is connectionless, sends independent datagrams, and gives no delivery, ordering or congestion guarantees. Choose TCP when correctness matters and some delay is acceptable (web pages, file transfer, databases, email). Choose UDP when low latency or control matters more than completeness (voice and video calls, games, DNS lookups) or when you are building your own transport on top, as QUIC does.
</details>

**Q2. Explain the TCP three-way handshake. Why three messages and why random sequence numbers?**

<details><summary>Answer</summary>

The client sends SYN with its initial sequence number x; the server replies SYN+ACK with its own number y and acknowledges x+1; the client sends ACK y+1. Three messages are the minimum to let both sides announce a starting number and confirm they have received the other's (two would confirm only one direction). Random initial numbers prevent old, delayed segments from a previous connection on the same four-tuple from being accepted as part of the new one, and make blind injection by an off-path attacker harder.
</details>

**Q3. How does TCP detect and recover from packet loss?**

<details><summary>Answer</summary>

Every byte has a sequence number and the receiver acknowledges the next byte it expects (cumulative ACKs, plus SACK for more detail). The sender keeps unacknowledged data and a retransmission timer; if no ACK arrives before the RTO it resends. A faster path is fast retransmit: three duplicate ACKs tell the sender a segment is missing, so it resends at once. The receiver reorders and discards duplicates before delivering to the application.
</details>

**Q4. What is the difference between flow control and congestion control?**

<details><summary>Answer</summary>

Flow control prevents a sender from overrunning the receiver's buffer: the receiver advertises its receive window, and the sender keeps no more than that in flight. Congestion control prevents senders from overloading the network: the sender maintains a congestion window estimated from loss (or delay) signals, with slow start, additive increase and multiplicative decrease. The sender's limit is the minimum of the two windows.
</details>

**Q5. Describe slow start and AIMD. Why does TCP not just send as fast as possible?**

<details><summary>Answer</summary>

Slow start begins with a small window (10 segments today) and doubles it each RTT until a threshold or a loss; congestion avoidance then adds one segment per RTT; on loss the window is halved (or reset to 1 on a timeout). Sending at full speed would overflow router queues, causing massive loss and retransmission (congestion collapse). AIMD probes for capacity gently, backs off sharply, and makes competing flows converge to fair shares.
</details>

**Q6. A server shows thousands of connections in TIME_WAIT. Is that a problem, and what would you do?**

<details><summary>Answer</summary>

TIME_WAIT is normal after the side that closes first finishes; it lasts about 60 seconds on Linux (2 x MSL in the RFC). Thousands are a symptom of many short-lived connections, not a bug by themselves. They become a problem if they exhaust ephemeral ports towards one destination. Fixes: keep connections alive and pool or reuse them (HTTP keep-alive, HTTP/2), let the server rather than the client close idle connections where appropriate, widen the ephemeral port range if needed. Tuning timers is a last resort, because TIME_WAIT protects against stale segments.
</details>

**Q7. What is head-of-line blocking and how do HTTP/2 and HTTP/3 deal with it?**

<details><summary>Answer</summary>

TCP delivers bytes strictly in order, so one lost segment holds back all data behind it even if it has arrived. HTTP/1.1 avoided sharing a connection by opening several; HTTP/2 multiplexes many streams on one TCP connection, fixing application-level blocking but leaving the TCP-level one: a lost packet stalls all streams. HTTP/3 runs on QUIC over UDP, where each stream is ordered independently, so a loss only delays the stream it belongs to.
</details>

## Exercises

Reasoning exercises; the lab has runnable versions of the congestion-window and timer exercises.

### Exercise 1 — pick a transport (easy)

Choose TCP or UDP and give a one-sentence reason: (a) downloading a 200 MB file; (b) a DNS query for one name; (c) a live video call; (d) sending a payment request to an API; (e) a multiplayer game's position updates, 60 per second.

<details><summary>Solution</summary>

(a) TCP: every byte must arrive intact and in order. (b) UDP: one small datagram each way, no handshake cost (DNS falls back to TCP for large answers). (c) UDP: a late frame is worthless, so retransmission would hurt; applications conceal loss instead. (d) TCP (with TLS): correctness matters. (e) UDP: a lost position update is superseded by the next one 16 ms later; waiting for retransmission would only add delay.
</details>

### Exercise 2 — read a handshake (easy)

A client with initial sequence number 1000 connects to a server whose initial number is 5000. Give the sequence and acknowledgement numbers of the three handshake segments.

<details><summary>Solution</summary>

1. Client to server: SYN, seq = 1000. 2. Server to client: SYN+ACK, seq = 5000, ack = 1001. 3. Client to server: ACK, seq = 1001, ack = 5001. A SYN consumes one sequence number, which is why each side acknowledges the other's number plus one.
</details>

### Exercise 3 — what is the ACK? (medium)

A receiver has received bytes 0 to 999 and 2000 to 2999 (nothing between). A segment carrying bytes 1000 to 1999 then arrives. Before it arrived, what ACK number did the receiver keep sending, and what is the ACK after? What does a later arrival of bytes 3000 to 3999 do before the gap is filled?

<details><summary>Solution</summary>

Before: the receiver keeps sending **ACK 1000** (cumulative: it still expects byte 1000), a duplicate ACK for each later segment; with SACK it would also report the block 2000 to 2999. When 1000 to 1999 arrives, everything up to 2999 is contiguous, so the ACK jumps to **3000**. Bytes 3000 to 3999 arriving while the gap was open would only produce another duplicate **ACK 1000** (and be held in the buffer), possibly the third duplicate that triggers fast retransmit.
</details>

### Exercise 4 — window arithmetic (medium)

A sender has `cwnd = 20` segments, the receiver advertises `rwnd = 12` segments, the MSS is 1,460 bytes and the RTT is 80 ms. (a) How many segments may be in flight? (b) What is the best throughput? (c) What would you change to increase it?

<details><summary>Solution</summary>

(a) The minimum, **12 segments**. (b) 12 x 1,460 = 17,520 bytes per RTT = 140,160 bits / 0.08 s = about **1.75 Mbit/s**. (c) The receive window is the limit, so increase the receiver's buffer (and ensure window scaling is on). Raising `cwnd` would change nothing while `rwnd` is smaller.
</details>

### Exercise 5 — the sawtooth (medium)

A flow's path holds 100 segments. In congestion avoidance the window oscillates between 50 and 100 segments (halving at each loss). (a) How many RTTs pass between two losses? (b) What is the average window, roughly, and what fraction of the path's capacity does the flow use on average?

<details><summary>Solution</summary>

(a) Additive increase gives one segment per RTT, so growing from 50 to 100 takes about **50 RTTs**. (b) The window goes linearly between 50 and 100, so the average is about **75 segments**: about **75%** of the capacity, even with no competing traffic. This classic result is why plain AIMD cannot fill a very fast, long path (the cycle becomes very long), and why newer algorithms such as CUBIC and BBR exist.
</details>

### Exercise 6 — diagnose it (hard)

A service calls an internal API over HTTPS, creating a new TCP connection for each call, about 3,000 calls per second to the same server and port. After some minutes, calls start to fail with "cannot assign requested address". `ss` shows about 28,000 sockets in TIME_WAIT. Explain what is happening, what limits the rate, and give three fixes in order of preference.

<details><summary>Solution</summary>

Each closed connection leaves its client side in TIME_WAIT for about 60 seconds, occupying one four-tuple. With a fixed destination IP and port, only the **source port** can vary: the ephemeral range (about 28,000 ports on Linux by default) is the budget. At 3,000 new connections per second, 60 s of TIME_WAIT means about 180,000 sockets are needed, so ports run out and the kernel cannot assign a new one: "cannot assign requested address". Fixes, best first: (1) **reuse connections** (keep-alive and a connection pool, or HTTP/2 multiplexing), which removes the handshake cost and slow start too; (2) spread across more server addresses or ports, or let the server close the connection first so the TIME_WAIT lands on the server side, and widen the client's ephemeral range; (3) only as a last resort, tune kernel options for reusing TIME_WAIT sockets for outgoing connections, understanding the safety trade-offs.
</details>

## Recap

- The transport layer adds **ports** (which program) to IP's machine-to-machine delivery; a connection is identified by the **four-tuple** of IP addresses and ports.
- **UDP** is a thin wrapper (ports, length, checksum): unreliable, unordered, no congestion control, but low delay and no set-up. DNS, real-time media and QUIC use it.
- **TCP** gives a reliable, ordered byte stream: **three-way handshake**, sequence numbers, cumulative ACKs (and SACK), retransmission by timer or **three duplicate ACKs**.
- **Flow control** (`rwnd`) protects the receiver; **congestion control** (`cwnd`) protects the network; a sender obeys the smaller.
- **Slow start** doubles the window per RTT, **congestion avoidance** adds one per RTT, loss **halves** it (a timeout resets it to 1): the AIMD sawtooth, which makes competing flows converge to fair shares.
- Closing takes FIN and ACK in each direction; the closer sits in **TIME_WAIT** (2 x MSL), so connection churn, not TIME_WAIT itself, is the real problem; reuse connections.
- **Head-of-line blocking** (one loss stalls everything behind it) is the reason HTTP/3 runs on QUIC over UDP.

## Go deeper

- [RFC 9293 — Transmission Control Protocol (TCP)](https://www.rfc-editor.org/rfc/rfc9293) — the current consolidated TCP specification: header, state machine, handshake and teardown.
- [RFC 768 — User Datagram Protocol](https://www.rfc-editor.org/rfc/rfc768) — the whole UDP specification fits on about two pages.
- [RFC 5681 — TCP Congestion Control](https://www.rfc-editor.org/rfc/rfc5681) — slow start, congestion avoidance, fast retransmit and fast recovery.
- [RFC 9000 — QUIC: A UDP-Based Multiplexed and Secure Transport](https://www.rfc-editor.org/rfc/rfc9000) — how streams, loss recovery and encryption are built on UDP.
- [High Performance Browser Networking: Building blocks of TCP](https://hpbn.co/building-blocks-of-tcp/) — handshake cost, slow start, flow and congestion control with web-performance consequences.
- [High Performance Browser Networking: Building blocks of UDP](https://hpbn.co/building-blocks-of-udp/) — when and why applications choose UDP, and NAT traversal.
- [Beej's Guide to Network Programming](https://beej.us/guide/bgnet/) — the classic free introduction to sockets in C, useful before [lesson 08](08_socket_programming_lab.ipynb).

**Next:** [lesson 04 — DNS](04_dns.md).
