# IP addressing and routing — how a packet finds a machine

**02 · Core CS › Networking · Lesson 02** · ~90 min · Level: Core · Prerequisites: [lesson 01 — Networking fundamentals](01_networking_fundamentals.md) · updated: 2026-11-13

> **Companion lab:** [`02_ip_addressing_and_routing_lab.ipynb`](02_ip_addressing_and_routing_lab.ipynb) — use Python's `ipaddress` module to compute CIDR networks, split blocks into subnets (VLSM), tell private from public addresses, and build a toy routing table with longest-prefix match and a traceroute simulation.

## What you'll learn

- Read an **IPv4** address as 32 bits, and an **IPv6** address as 128 bits, and say why both exist.
- Read **CIDR** notation (`192.0.2.0/24`) and compute a network's mask, size, first and last address, and usable hosts.
- Split a block into **subnets** and decide whether two hosts are on the same subnet.
- Explain **private addresses** and **NAT**, and what NAT breaks.
- Describe how a **router** forwards a packet using a **routing table** and **longest-prefix match**, and what a **default gateway** is.
- Explain what **ARP** and **DHCP** do when a laptop joins a network, and what **traceroute** shows.

## Big picture

[Lesson 01](01_networking_fundamentals.md) showed that the Internet moves **packets** hop by hop, and that routers forward them using **IP addresses**. This lesson is about those addresses and the forwarding rules.

An IP address plays the role of a postal address: structured so that a sorting office far away can send the letter in the right general direction without knowing the exact house. A postcode says "this region"; the street says "this part of the region". An IP address works the same way: the first bits identify a **network**, the remaining bits identify a **host** inside it. A router far away only needs to know which way to send traffic for "that network", not for each of the billions of hosts in it. That hierarchy is what keeps routing tables manageable.

| Question | Mechanism | Section |
|---|---|---|
| Who am I on this network? | an IP address, usually handed out by DHCP | 6 |
| Which addresses are on my network? | prefix length (CIDR) | 1, 2 |
| How do I reach a host on another network? | send to the default gateway; routers use routing tables | 5 |
| What is the MAC address of the next hop? | ARP | 6 |
| How can many hosts share one public address? | NAT | 4 |
| What path did my packet take? | traceroute (TTL trick) | 7 |

The specifications this lesson relies on are RFC 791 (IPv4), RFC 4632 (CIDR), RFC 1918 (private ranges), RFC 3022 (NAT), RFC 826 (ARP), RFC 2131 (DHCP) and RFC 8200 (IPv6). Links are at the end.

## 1. IPv4 addresses and CIDR

An **IPv4 address** is a 32-bit number, written as four decimal numbers (each 0 to 255, one byte, called an **octet**) separated by dots: `192.0.2.130`. Underneath it is `11000000 00000000 00000010 10000010`. There are 2^32, about 4.3 billion, possible addresses. That seemed plenty in 1981 and is not (section 4 and section 8).

An address has two parts: a **network part** (the leading bits, the same for every host on that network) and a **host part** (the remaining bits, unique within the network). Where is the boundary? Early IP fixed it by "class" (A, B, C); since 1993 the Internet uses **CIDR** (Classless Inter-Domain Routing, RFC 4632): you write the boundary explicitly as a **prefix length** after a slash.

`192.0.2.128/26` means: the first 26 bits are the network part, the last 6 are the host part.

| Piece | Value for `192.0.2.128/26` | How to get it |
|---|---|---|
| Netmask | `255.255.255.192` | 26 ones then 6 zeros |
| Network address | `192.0.2.128` | host bits all 0 (the address ANDed with the mask) |
| Broadcast address | `192.0.2.191` | host bits all 1 |
| Addresses in the block | 64 | 2^(32-26) = 2^6 |
| Usable host addresses | 62 | 64 minus the network and broadcast addresses |

The **network address** names the block itself; the **broadcast address** means "every host on this network". Neither is assigned to a host (except in the special `/31` and `/32` cases: a `/31` is allowed on a point-to-point link, RFC 3021, and a `/32` is a single host).

A handy way to remember sizes: every extra prefix bit halves the block. `/24` is 256 addresses, `/25` is 128, `/26` is 64, `/27` is 32, `/28` is 16, `/30` is 4. A **netmask** is just the prefix written as an address. To test whether an address is in a network: AND the address with the mask and compare with the network address. Two hosts are on the **same subnet** when that comparison gives the same result for both.

**What just happened:** there was nothing to run, but you can check every row of the table with the lab (section 2 there prints exactly these values for `192.0.2.128/26`). The one idea to take away: **the prefix length is a boundary in the 32 bits**; everything else (mask, size, range) follows from it.

## 2. Subnets, and why they exist

A **subnet** is a block carved out of a bigger block. An organisation receives `10.20.0.0/22` (1,024 addresses) and splits it into four `/24` networks: one per building, one per department, or one per environment (production, staging, development). Borrowing two bits from the host part gives 2^2 = 4 subnets of 256 addresses each.

Why bother?

- **Broadcast containment:** broadcasts (like ARP requests below) reach only the hosts of one subnet, so a smaller subnet means less noise.
- **Security and policy:** firewall rules and routing rules are written per prefix ("the database subnet only accepts traffic from the application subnet").
- **Routing hierarchy:** the outside world needs one route to `10.20.0.0/22`, not four. Merging blocks like this is **aggregation** (or supernetting); the opposite is subnetting.
- **Cloud design:** cloud networks (a VPC and its subnets, [lesson 10](10_networking_in_the_cloud.md)) are described exactly this way.

Different subnets can have different sizes: **VLSM** (variable-length subnet masks) gives 60 servers a `/26` (62 usable), 20 printers a `/27` (30 usable) and a router-to-router link a `/30` (2 usable). Allocate the largest first, because a block must start at a multiple of its own size. The lab implements this and checks your own version.

```mermaid
flowchart TD
    Corp["10.20.0.0/22<br/>1024 addresses"]
    A["10.20.0.0/24<br/>building A"]
    B["10.20.1.0/24<br/>building B"]
    C["10.20.2.0/24<br/>servers"]
    D["10.20.3.0/24<br/>guests"]
    Corp --> A
    Corp --> B
    Corp --> C
    Corp --> D
```

*Reading the diagram:* the four `/24` boxes together cover exactly the `/22`. Outside the company a single route for `10.20.0.0/22` is enough; inside, routers and firewalls distinguish the four.

## 3. IPv6

IPv6 (RFC 8200) uses **128-bit** addresses, written as eight groups of four hexadecimal digits separated by colons: `2001:0db8:0000:0000:0000:0000:0000:0001`. Two shortening rules: drop leading zeros in a group, and replace **one** run of all-zero groups by `::`. So the address above is `2001:db8::1`. (`2001:db8::/32` is reserved for documentation, RFC 3849, so it is safe to use in examples like this one.)

Notable differences from IPv4:

| Topic | IPv4 | IPv6 |
|---|---|---|
| Address size | 32 bits | 128 bits |
| Typical subnet | any size, `/24` common | `/64` for almost every LAN |
| Header | 20 bytes minimum, variable, has a checksum | 40 bytes fixed, no checksum |
| Fragmentation | routers may fragment | only the sender fragments (path MTU discovery) |
| Address assignment | DHCP, or manual | SLAAC (hosts build their own address from the router's advertised prefix), or DHCPv6 |
| Finding a neighbour's MAC | ARP | Neighbor Discovery (NDP, ICMPv6; RFC 4861) |
| Broadcast | yes | no (multicast instead) |
| NAT needed to share addresses | very common | not needed |

One `/64` holds 2^64 addresses, which is about 4.3 billion times the entire IPv4 address space. The point of IPv6 is not "more addresses for fun" but **removing the scarcity** that forced NAT.

**Adoption (as of November 2026):** IPv6 deployment has grown steadily for a decade, but IPv4 is still used everywhere and the two run side by side (**dual stack**). The share of users who reach Google over IPv6 is published, and updated continuously, on [Google's IPv6 statistics page](https://www.google.com/intl/en/ipv6/statistics.html); check it for the current value, because it differs sharply between countries and networks.

**What just happened:** you now have the rule for reading any IPv6 address: expand `::` into as many zero groups as needed to reach eight groups, and the network part of a normal LAN address is the first 64 bits.

## 4. Private addresses and NAT

IPv4's 4.3 billion addresses ran out for central allocation: the global free pool held by IANA (the organisation that hands out blocks to regional registries) was exhausted in February 2011. Two ideas stretched the supply: **private addresses** and **NAT**.

**Private addresses (RFC 1918)** are three ranges that anyone may use inside their own network and that are never routed on the public Internet:

| Range | Size | Typical use |
|---|---|---|
| `10.0.0.0/8` | 16.7 million addresses | large organisations, cloud networks |
| `172.16.0.0/12` (172.16.0.0 to 172.31.255.255) | about 1 million | medium networks, Docker's default bridge |
| `192.168.0.0/16` | 65,536 | homes, small offices |

Other special blocks you will see: `127.0.0.0/8` (**loopback**, the machine itself; `127.0.0.1` is "localhost"), `169.254.0.0/16` (**link-local**, self-assigned when DHCP fails, RFC 3927), `100.64.0.0/10` (shared address space for carrier-grade NAT, RFC 6598), and the documentation blocks `192.0.2.0/24`, `198.51.100.0/24`, `203.0.113.0/24` (RFC 5737) used in this lesson.

Because private addresses are reused in millions of homes, a packet with source `192.168.1.20` cannot just be sent to the Internet: replies would not know where to go. **NAT** (Network Address Translation, RFC 3022) is a device (usually your home router) that sits between the private network and the Internet and **rewrites** addresses. The common form is **NAPT**, also called PAT or "masquerading": it rewrites the source address **and port**, and remembers each mapping in a table.

```mermaid
sequenceDiagram
    participant PC as Laptop 192.168.1.20
    participant NAT as Home router, public 198.51.100.7
    participant Web as Server 203.0.113.9
    PC->>NAT: src 192.168.1.20:51000 to dst 203.0.113.9:443
    Note over NAT: table entry: 192.168.1.20:51000 is public port 40001
    NAT->>Web: src 198.51.100.7:40001 to dst 203.0.113.9:443
    Web->>NAT: src 203.0.113.9:443 to dst 198.51.100.7:40001
    Note over NAT: look up port 40001, rewrite destination back
    NAT->>PC: src 203.0.113.9:443 to dst 192.168.1.20:51000
```

*Reading the diagram:* the server only ever sees the router's public address and port `40001`. Many laptops behind the same router are told apart by their different **public port numbers** in the table. (Ports are explained in [lesson 03](03_tcp_and_udp.md); for now, a port says which program on a machine.) A packet arriving from the Internet with no matching table entry has nobody to be delivered to, so the router drops it. That is why NAT behaves like a one-way door.

What NAT costs:

- **No inbound connections by default.** Outside hosts cannot start a conversation with a machine behind NAT unless you configure **port forwarding** or use tricks (hole punching, relays) as video calls do.
- **Breaks the end-to-end principle** ([lesson 01](01_networking_fundamentals.md)): the address the server sees is not the address the client has. Logs, rate limits and geolocation see the NAT's address, so many users can look like one.
- **State in the middle:** the table has a limited size and entries time out, so long idle connections can silently die (which is why keep-alive messages exist).
- **NAT is not a security mechanism**, though it blocks unsolicited inbound packets as a side effect; a firewall is the real tool.

Internet providers also use **carrier-grade NAT (CGNAT)**, adding another layer of NAT in their own network from `100.64.0.0/10`, so some home connections have no public IPv4 address at all.

**What just happened:** the trace shows one outbound connection and its reply, with the NAT table as the memory that lets the reply find its way. If you remember one fact: NAT rewrites addresses and ports on the way out and reverses them on the way back, and it can do so only for conversations that started from inside.

## 5. Routing and forwarding

Two words that are easy to mix up:

- **Forwarding** is the per-packet action: look at the destination address, choose the outgoing link, send. It is fast and local.
- **Routing** is the process of building the tables that forwarding uses: figuring out which paths exist and which are best. It is slower and involves exchanging information with other routers.

### The host's decision

When your laptop sends a packet it asks one question: **is the destination on my own subnet?** It ANDs the destination with its own netmask and compares with its own network address.

- **Yes:** it sends the packet directly to the destination (ARP finds the MAC address, section 6).
- **No:** it sends the packet to its **default gateway**, the router on its subnet, and the router takes over.

An example of what a Linux machine shows with `ip route` (clearly an example; the addresses are from the documentation block):

```
default via 192.0.2.1 dev eth0
192.0.2.0/24 dev eth0 proto kernel scope link src 192.0.2.50
```

*Reading the example:* the second line says "everything in `192.0.2.0/24` is directly reachable on interface `eth0`"; the first line says "everything else goes via `192.0.2.1`", the default gateway (`default` is the prefix `0.0.0.0/0`).

### The router's decision: longest-prefix match

A router keeps a **routing table** (the *forwarding information base*, FIB): rows of `(destination prefix, next hop, outgoing interface, metric)`. For each packet, it finds **all** rows whose prefix contains the destination address and picks the one with the **longest prefix**, the most specific. Example table:

| Prefix | Next hop |
|---|---|
| `0.0.0.0/0` | ISP gateway |
| `10.0.0.0/8` | core |
| `10.1.0.0/16` | data centre 1 |
| `10.1.2.0/24` | rack 2 |
| `10.1.2.128/25` | lab |

A packet to `10.1.2.200` matches all five rows; the `/25` is longest, so it goes to the lab. A packet to `10.1.2.5` skips the `/25` (that block starts at `.128`) and uses the `/24`. A packet to `203.0.113.9` matches only the default route. The lab runs this exact table and plots which route wins. The default route has prefix length 0, so it only wins when nothing else matches.

Longest-prefix match is what makes both aggregation (big, general routes) and exceptions (small, specific routes) possible in the same table. It is also how a more specific route can "steal" traffic, which is the root of some real-world route hijacks.

After choosing the next hop, the router decrements the **TTL**, recomputes the header checksum (IPv4), builds a new link-layer header for the next hop and sends the packet on. If the TTL becomes 0, the router discards the packet and tells the sender (ICMP "time exceeded").

### How routers learn routes

- **Static routes:** an administrator types them in. Simple, fine for small networks.
- **Interior protocols** (inside one organisation, an **autonomous system**, AS): **OSPF** (RFC 2328) and similar protocols make routers exchange link information and compute shortest paths.
- **BGP** (Border Gateway Protocol, RFC 4271): the protocol between autonomous systems. Each AS announces which prefixes it can reach; routers choose among the announcements using policies (business agreements, preferences, path length), not just shortest distance. BGP is what holds the Internet together, and mistakes or attacks in it can take down or redirect whole prefixes.

**What just happened:** the Internet's routing works in two stages. The sender decides "local or via gateway" with a mask comparison; each router decides "which next hop" with longest-prefix match; routing protocols fill in the tables beforehand. No single device knows the full path; each one knows only the next hop.

## 6. ARP and DHCP: what happens when a laptop joins a network

Two small protocols make "plug in and it works" possible.

**DHCP (Dynamic Host Configuration Protocol, RFC 2131)** gives a new host its IP address, netmask, default gateway and DNS server. The host has no address yet, so it **broadcasts**. The exchange has four steps, nicknamed **DORA**:

1. **Discover:** the client broadcasts "is there a DHCP server?" (UDP, from port 68 to port 67).
2. **Offer:** a server proposes an address.
3. **Request:** the client says "I will take that one" (also broadcast, so other servers know).
4. **Acknowledge:** the server confirms and grants a **lease**, a time limit after which the client must renew.

**ARP (Address Resolution Protocol, RFC 826)** solves the problem from [lesson 01](01_networking_fundamentals.md): on a LAN, frames are delivered by **MAC address**, but the host knows only the next hop's **IP address**. It **broadcasts** "who has 192.0.2.1? tell 192.0.2.50", and the owner replies with its MAC. The answer is cached in an **ARP table** for a while. (IPv6 uses Neighbor Discovery for the same job.)

```mermaid
sequenceDiagram
    participant L as New laptop
    participant D as DHCP server
    participant G as Gateway 192.0.2.1
    L->>D: DISCOVER (broadcast)
    D->>L: OFFER 192.0.2.50, gateway 192.0.2.1, DNS server, lease time
    L->>D: REQUEST 192.0.2.50 (broadcast)
    D->>L: ACK
    Note over L: wants to reach an outside host, so first needs the gateway MAC
    L->>G: ARP request (broadcast), who has 192.0.2.1
    G->>L: ARP reply, 192.0.2.1 is at the gateway MAC
    L->>G: first data frame, to the gateway MAC, with the real destination IP inside
```

*Reading the diagram:* the laptop starts with nothing, so everything starts with broadcasts. After DHCP it knows its own IP, its gateway and its DNS server. Before sending data off the subnet it needs the gateway's MAC address, which ARP supplies. The data frame carries the **gateway's MAC** as the link-layer destination but the **far server's IP** as the IP destination: the two addresses name different things, as lesson 01 said.

Security note: ARP has no authentication. A malicious host on the same LAN can answer ARP requests falsely (**ARP spoofing**) and attract other hosts' traffic. That is one reason untrusted devices should be on separate networks and why switches offer features to check ARP.

**What just happened:** DHCP answers "who am I and where is the gateway?"; ARP answers "what is the MAC of this IP on my LAN?". When DHCP fails, the host assigns itself a `169.254.x.y` link-local address, which is a useful clue in debugging: seeing one means "the machine could not reach a DHCP server".

## 7. The traceroute idea

How do you see the path your packets take? Using the **TTL** field. Every router decrements the TTL and, when it reaches 0, drops the packet and sends back an ICMP "time exceeded" message (RFC 792) from its own address. `traceroute` (`tracert` on Windows) exploits this:

1. Send a probe with TTL 1: the first router drops it and answers. Now you know hop 1.
2. Send a probe with TTL 2: the second router answers. Hop 2.
3. Keep increasing the TTL until the destination itself answers.

Example output (an illustration with documentation addresses, not a real measurement):

```
 1  192.0.2.1      0.9 ms   0.8 ms   0.8 ms
 2  198.51.100.1   7.2 ms   7.0 ms   7.4 ms
 3  198.51.100.77  9.8 ms   9.9 ms  10.1 ms
 4  * * *
 5  203.0.113.250  34.0 ms  33.8 ms  34.2 ms
```

*Reading the example:* each line is one router with three round-trip times (three probes per hop). Hop 4 printed `* * *`: that router did not answer (many routers ignore or rate-limit such probes, or a firewall blocks them), but the path continues beyond it. A big jump in time between two lines suggests a long link (e.g. a sea cable) or a congested one. Caveats: the return path may differ from the forward path, and different probes of the same trace may take different routes (load balancing). The lab simulates the TTL mechanism so you can see the replies line up.

## Visualize it

Everything above in one picture: a laptop on a home network sends a request to a server on the Internet.

```mermaid
flowchart LR
    L["Laptop<br/>192.168.1.20/24"] -->|"dst is off-subnet, so send to gateway MAC"| H["Home router with NAT<br/>192.168.1.1 inside<br/>198.51.100.7 outside"]
    H -->|"source rewritten to public IP and port"| I["ISP router<br/>longest-prefix match"]
    I --> T["Transit router<br/>BGP learned routes"]
    T --> S["Server<br/>203.0.113.9"]
```

*Reading the diagram:* at the first arrow the laptop applies the "same subnet?" test and chooses its default gateway. The home router translates the source address (NAT) and forwards by its default route. Every router after that makes an independent longest-prefix decision. Between the laptop and the home router the packet's link-layer addresses are laptop and router; at each later link they change, but the IP destination `203.0.113.9` stays constant, and the source stays `198.51.100.7` after NAT.

## Common mistakes

- **Guessing the private ranges.** `172.16.0.0/12` ends at `172.31.255.255`; `172.32.x.x` is public. Know the three ranges exactly, or use `ipaddress` in Python.
- **Forgetting the two reserved addresses.** A `/24` has 254 usable hosts, a `/30` only 2. Size subnets with the minus two in mind.
- **Overlapping address plans.** Two networks that both use `10.0.0.0/16` cannot be connected (by VPN or peering) without NAT or renumbering. Plan non-overlapping ranges early, especially across cloud accounts.
- **Choosing a subnet that is too small.** Growth then forces renumbering. Leave headroom; cloud providers also reserve a few addresses per subnet (check their documentation).
- **Taking the first matching route instead of the longest.** Routing tables are not "first match wins" (firewall rule lists often are). Longest prefix wins, in any order.
- **Thinking NAT is a firewall.** NAT blocks unsolicited inbound traffic only as a side effect of having no table entry; it does not inspect or authorise anything.
- **Assuming one public IP equals one user.** NAT and CGNAT put many users behind one address; blocking an address can block thousands of people.
- **Reading `* * *` in traceroute as a break.** It means "no reply to this probe", not "no path". Look at later lines.
- **Mixing up MAC and IP roles.** MAC addresses identify a card on one link and change at every hop; IP addresses identify the end hosts (except where NAT rewrites them).
- **Ignoring IPv6.** An IPv6-only network, or a user with IPv6 and a broken IPv4 path, can break services that only handle IPv4 addresses (for example, code that stores addresses in a 32-bit integer).

## Interview corner

**Q1. What does `10.1.2.3/20` mean? How many hosts can the network hold, and what are its first and last addresses?**

<details><summary>Answer</summary>

`/20` means 20 network bits and 12 host bits: 2^12 = 4,096 addresses, 4,094 usable. The third octet is split: 20 = 16 + 4, so the network address zeroes the host bits `10.1.0.0` (the third octet 2 rounded down to a multiple of 16 is 0), and the broadcast address is `10.1.15.255`. The block runs `10.1.0.0` to `10.1.15.255`; `10.1.2.3` is inside it.
</details>

**Q2. How does a router decide where to send a packet? What happens when several routes match?**

<details><summary>Answer</summary>

It looks up the destination address in its forwarding table. Every entry whose prefix contains the address is a candidate; the one with the **longest prefix** (most specific) wins; the default route `0.0.0.0/0` matches everything and so only wins when nothing else does. The router then decrements the TTL, rewrites the link-layer header for the chosen next hop and transmits. If the TTL hits 0 the packet is dropped and an ICMP message is returned.
</details>

**Q3. What is NAT, how does it let many devices share one public IP, and what are its drawbacks?**

<details><summary>Answer</summary>

NAT (usually NAPT) rewrites the source IP and port of outbound packets to the router's public address and a chosen port, stores the mapping, and reverses it for replies. The port number distinguishes the devices. Drawbacks: unsolicited inbound connections have no mapping (so peer-to-peer needs port forwarding or hole punching), the end-to-end address is hidden (logging, rate limiting and geolocation suffer), mappings expire (idle connections die), and it adds state and complexity. IPv6 removes the need for it.
</details>

**Q4. What is the difference between a switch, a router and a default gateway?**

<details><summary>Answer</summary>

A switch forwards frames within one LAN using MAC addresses. A router connects different IP networks and forwards packets by routing table. A default gateway is not a separate device type: it is the router address that a host uses for every destination outside its own subnet.
</details>

**Q5. Walk through what happens, at the network level, when a laptop joins Wi-Fi and then sends a packet to a server on the Internet.**

<details><summary>Answer</summary>

DHCP (DORA) gives it an IP address, mask, gateway and DNS server. For an off-subnet destination it ARPs for the gateway's MAC and sends the frame with the gateway's MAC and the server's IP. The home router applies NAT, then forwards by longest-prefix match (the default route to the ISP). Each router along the way rewrites the link header and decrements the TTL; BGP- and OSPF-learned routes decide the path. The server's reply returns through the NAT table to the laptop.
</details>

**Q6. Why is IPv6 not simply "IPv4 with longer addresses"? Name three differences.**

<details><summary>Answer</summary>

Examples: a fixed 40-byte header without a checksum and with extension headers; no router fragmentation (senders use path MTU discovery); no broadcast (multicast instead) and Neighbor Discovery instead of ARP; stateless address autoconfiguration (SLAAC); and an address space so large (/64 per LAN) that NAT is unnecessary. Both protocols need transition mechanisms, and dual stack is the common approach.
</details>

**Q7. How does traceroute work, and why might it show `* * *`?**

<details><summary>Answer</summary>

It sends probes with increasing TTL (1, 2, 3, ...). Each router that decrements the TTL to 0 drops the probe and replies with ICMP "time exceeded", revealing its address; the destination finally answers differently (an echo reply or port unreachable). `* * *` means a probe got no answer: the router may be configured not to answer, may rate-limit ICMP, or a firewall may block the probes. It does not by itself mean the path is broken.
</details>

## Exercises

Design and reasoning exercises; the lab has the code versions of the first few.

### Exercise 1 — read a CIDR block (easy)

For `203.0.113.64/27`, give the netmask, the number of usable hosts, and the first and last usable address.

<details><summary>Solution</summary>

Prefix 27 means 5 host bits: 32 addresses, 30 usable. Netmask: 27 ones, so the last octet has the top 3 bits set: 128 + 64 + 32 = 224, giving `255.255.255.224`. The block starts at `.64` (a multiple of 32) and ends at `.95`; the network address is `.64`, the broadcast `.95`, so the usable addresses run from `203.0.113.65` to `203.0.113.94`.
</details>

### Exercise 2 — same subnet? (easy)

A host is configured `192.168.10.200/25`. Can it send directly (no gateway) to `192.168.10.100`? To `192.168.10.130`?

<details><summary>Solution</summary>

`/25` splits the last octet at 128: the host's subnet is `192.168.10.128/25` (addresses .128 to .255). `.100` is **outside** (it belongs to `192.168.10.0/25`), so the host must use the gateway. `.130` is inside, so it can send directly after an ARP request.
</details>

### Exercise 3 — split a block (medium)

You are given `172.20.0.0/16` and need at least 60 subnets, each with at least 500 usable hosts. What prefix length do you choose, and how many subnets and hosts does that give?

<details><summary>Solution</summary>

500 hosts need 502 addresses, so 9 host bits (512 addresses, 510 usable): prefix `/23`. From `/16` to `/23` borrows 7 bits, giving 2^7 = 128 subnets, comfortably more than 60. A `/22` (1,022 hosts) would give only 64 subnets, which also works but wastes address space; `/23` fits "at least 500" most tightly.
</details>

### Exercise 4 — longest-prefix match (medium)

A router has these routes: `0.0.0.0/0` via A; `192.0.2.0/24` via B; `192.0.2.64/26` via C; `192.0.2.96/27` via D. Which next hop for the destinations `192.0.2.70`, `192.0.2.100`, `192.0.2.200` and `198.51.100.1`?

<details><summary>Solution</summary>

`192.0.2.70`: in the `/24` and in the `/26` (64 to 127) but not in the `/27` (96 to 127), so **C**. `192.0.2.100`: also in the `/27` (96 to 127), the longest, so **D**. `192.0.2.200`: only in the `/24`, so **B**. `198.51.100.1`: only the default route, so **A**.
</details>

### Exercise 5 — NAT table (medium)

Two laptops behind one NAT router (public IP `198.51.100.7`) both open a connection from local port 51000 to the same server `203.0.113.9:443`. What must the NAT router do so that both connections work? What happens to an unsolicited packet from the Internet to `198.51.100.7:40002` if no table entry exists?

<details><summary>Solution</summary>

It must map the two flows to **different public source ports** (say 40001 and 40002), since the same local port 51000 would otherwise look like one connection to the server. The table then holds `laptop1:51000 <-> 40001` and `laptop2:51000 <-> 40002`; replies are routed back by looking up the destination port. An unsolicited packet to port 40002 with no entry cannot be mapped to any inside host, so the router drops it (unless a static port-forwarding rule exists for that port).
</details>

### Exercise 6 — plan an address space (hard)

A company plans a cloud network in `10.50.0.0/16`: three environments (production, staging, development), each with a public subnet (needs up to 100 hosts), an application subnet (up to 400 hosts) and a database subnet (up to 30 hosts). It might later connect to an office network that uses `10.50.0.0/20`. Propose a plan. What goes wrong and how would you fix it?

<details><summary>Solution</summary>

Sizes: public 100 hosts needs a `/25` (126 usable); application 400 needs a `/23` (510 usable); database 30 needs a `/27` (30 usable exactly, so use a `/26` for headroom). Per environment: 128 + 512 + 64 = 704 addresses, which fits in a `/22` (1,024) per environment, with room to grow; three environments take three `/22` blocks, e.g. `10.50.16.0/22`, `10.50.20.0/22`, `10.50.24.0/22`. Problem: the office network `10.50.0.0/20` (10.50.0.0 to 10.50.15.255) is inside the same `/16`, so the plan must avoid it; starting at `10.50.16.0` does exactly that, which is why the plan above skips the first sixteen /24 blocks. More generally, the fix is to **agree on a company-wide address plan before building**: non-overlapping blocks per site and per environment, leaving unallocated space between them, since overlapping ranges cannot be peered without NAT or renumbering. Also leave room for the few addresses a cloud provider reserves per subnet.
</details>

## Recap

- An IPv4 address is 32 bits; **CIDR** `a.b.c.d/p` splits it into `p` network bits and `32 - p` host bits. A block holds 2^(32 - p) addresses, two of them reserved (network and broadcast) in normal subnets.
- **Subnetting** carves a block into smaller ones (VLSM gives each the size it needs); **aggregation** merges aligned neighbours into one route.
- **Private ranges** are `10/8`, `172.16/12` and `192.168/16`. **NAT** lets many private hosts share one public address by rewriting addresses and ports, at the cost of hiding the end-to-end address and blocking inbound connections.
- **IPv6** has 128-bit addresses, `/64` subnets, no broadcast and no need for NAT; it runs next to IPv4 (dual stack).
- A host sends **on-link** destinations directly (ARP finds the MAC) and everything else to the **default gateway**; routers choose the next hop by **longest-prefix match**, with `0.0.0.0/0` as the fallback.
- **DHCP** (DORA) configures a new host; **ARP** maps an IP address to a MAC address on the local link; **BGP** joins autonomous systems and OSPF-like protocols work inside one.
- **Traceroute** reveals the path by sending probes with increasing TTL and reading the "time exceeded" replies.

## Go deeper

- [RFC 4632 — Classless Inter-domain Routing (CIDR)](https://www.rfc-editor.org/rfc/rfc4632) — the specification of prefix notation and route aggregation.
- [RFC 1918 — Address Allocation for Private Internets](https://www.rfc-editor.org/rfc/rfc1918) — the three private ranges, with the reasons.
- [RFC 3022 — Traditional IP Network Address Translator](https://www.rfc-editor.org/rfc/rfc3022) — NAT and NAPT as originally described, including the problems.
- [RFC 8200 — Internet Protocol, Version 6 (IPv6) Specification](https://www.rfc-editor.org/rfc/rfc8200) — header format, extension headers and fragmentation rules.
- [RFC 2131 — Dynamic Host Configuration Protocol](https://www.rfc-editor.org/rfc/rfc2131) — the DORA exchange and lease handling.
- [Python documentation — `ipaddress`](https://docs.python.org/3/library/ipaddress.html) — the module the lab uses to do all this arithmetic.
- [Computer Networking: A Top-Down Approach — companion resources](https://gaia.cs.umass.edu/kurose_ross/) — Kurose and Ross, chapter 4 and 5 on the network layer, with Wireshark labs on IP, ICMP, NAT and DHCP.

**Next:** [lesson 03 — TCP and UDP](03_tcp_and_udp.md).
