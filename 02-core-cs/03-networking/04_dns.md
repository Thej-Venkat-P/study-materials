# DNS — the Internet's phone book, and how it fails

**02 · Core CS › Networking · Lesson 04** · ~80 min · Level: Core · Prerequisites: [lesson 02 — IP addressing and routing](02_ip_addressing_and_routing.md), [lesson 03 — TCP and UDP](03_tcp_and_udp.md) · updated: 2026-11-20

## What you'll learn

- Explain what the **Domain Name System (DNS)** does and why it is a distributed, hierarchical database rather than one big file.
- Describe the **hierarchy**: root, top-level domains, authoritative servers, and the **zones** and **delegations** that connect them.
- Walk through a full **resolution**: stub resolver, recursive resolver, root, TLD, authoritative server.
- Read and write the common **record types**: A, AAAA, CNAME, NS, MX, TXT, SOA, PTR, SRV, CAA.
- Explain **TTL** and **caching** at every level, and what they mean for migrations and outages.
- Describe **DNS-based load balancing** and the main **failure modes** (stale caches, SERVFAIL, NXDOMAIN, resolver outages, lame delegation).

## Big picture

People remember names (`www.example.com`); routers forward by numbers (`192.0.2.10` or `2001:db8::10`, [lesson 02](02_ip_addressing_and_routing.md)). **DNS** translates one to the other. It is also used for much more: finding mail servers, proving domain ownership, publishing security policy, and steering users to the nearest data centre.

An everyday analogy is a phone book spread over many offices. Nobody keeps the whole book. A **central office** knows only which regional office handles each area code; each **regional office** knows which local office handles each exchange; the **local office** knows the actual number. To look someone up you ask your helpful neighbour (the **recursive resolver**), who works down the chain for you and remembers the answers for later (**caching**) so the next person asking gets an instant reply.

| Role | Real-world name | Example |
|---|---|---|
| The program asking | **stub resolver**, built into the operating system | your laptop's `getaddrinfo` call |
| The helpful neighbour | **recursive resolver** (recursor) | your ISP's, your company's, or a public one |
| The central office | **root servers** | 13 named root server identities, `a.root-servers.net` to `m.root-servers.net` |
| The regional office | **TLD servers** | the servers for `.com`, `.org`, `.uk`, `.in` |
| The local office with the real answer | **authoritative servers** | the name servers of `example.com` |

DNS is specified in RFC 1034 (concepts) and RFC 1035 (implementation and message format), with many later extensions. Links are at the end.

## 1. The namespace: a tree of labels

A **domain name** is a sequence of **labels** separated by dots, read right to left, from most general to most specific:

`www.example.com.`

- The final (usually invisible) dot is the **root**.
- `com` is a **top-level domain (TLD)**: generic ones (`com`, `org`, `net`), country codes (`uk`, `in`, `de`), and many newer ones.
- `example.com` is a **second-level domain**, the one you register through a **registrar**.
- `www` is a **subdomain** (a **host name** inside the zone), chosen freely by the owner of `example.com`.

Limits worth knowing: a label is at most 63 bytes and a full name at most 253 characters in text form. Names are case-insensitive.

```mermaid
flowchart TD
    Root["Root, the dot"] --> Com["com"]
    Root --> Org["org"]
    Root --> Uk["uk"]
    Com --> Ex["example.com"]
    Com --> Other["other-site.com"]
    Uk --> CoUk["co.uk"]
    Ex --> Www["www.example.com"]
    Ex --> Api["api.example.com"]
    Ex --> Mail["mail.example.com"]
```

*Reading the diagram:* DNS is a tree. Each node can be managed by a different organisation, which is the point: the root is run by a small set of operators, `.com` by its registry, and `example.com` by whoever registered it. The owner of `example.com` can create any number of names below it without asking anybody.

### Zones and delegation

A **zone** is the part of the tree managed as one unit by a set of name servers. `example.com` can be one zone containing `www`, `api` and `mail`; or the owner can **delegate** `eu.example.com` to other servers by adding **NS records** pointing at them, making `eu.example.com` a separate zone. The parent zone's NS records are how the tree is stitched together: the root zone says "ask these servers about `com`", the `com` zone says "ask these servers about `example.com`".

When a delegated name server's own name lies inside the zone it serves (`ns1.example.com` serving `example.com`), the parent also publishes a **glue record**, the server's IP address, to avoid a chicken-and-egg problem.

**What just happened:** names are read from the right, and each dot is a possible handover to another organisation's servers. That handover structure is exactly what a resolver follows in the next section.

## 2. Resolution step by step

Suppose your laptop wants the address of `www.example.com` and nothing is cached anywhere.

```mermaid
sequenceDiagram
    participant App as Application and stub resolver
    participant Rec as Recursive resolver
    participant Root as Root server
    participant Tld as com TLD server
    participant Auth as example.com authoritative server
    App->>Rec: A record for www.example.com ?
    Rec->>Root: A record for www.example.com ?
    Root->>Rec: not me, ask the com servers, here are their names and addresses
    Rec->>Tld: A record for www.example.com ?
    Tld->>Rec: not me, ask the example.com servers, here are their names and addresses
    Rec->>Auth: A record for www.example.com ?
    Auth->>Rec: answer 192.0.2.10, TTL 300
    Note over Rec: store the answer for 300 seconds
    Rec->>App: 192.0.2.10
```

*Reading the diagram:* the application asks one question of one server, its recursive resolver, and waits (**recursion**: the resolver does the work). The resolver then does the **iterative** work: at each step the server it asks either answers or says "I do not know, but this server does" (a **referral**). Root and TLD servers answer only with referrals; only the **authoritative** server of the zone knows the answer for its names. The final answer carries a **TTL**, the number of seconds anyone may cache it.

In practice almost everything is cached, so the typical case is much shorter: the NS records of `com` are cached for a day or more, so the resolver goes straight to a TLD or even the authoritative server, and the popular names are answered from cache without any outside traffic.

**Where the resolver address comes from:** your device learns it from DHCP ([lesson 02](02_ip_addressing_and_routing.md)) or from configuration, and you can replace it with a public resolver of your choice. Some applications and browsers can also bypass the operating system and use encrypted DNS to a resolver of their choice (see section 8).

**Transport:** DNS usually runs over **UDP on port 53**: one small datagram per question and per answer, with no handshake ([lesson 03](03_tcp_and_udp.md)). If an answer is too big for a UDP datagram the server sets the **TC (truncated)** bit and the client retries over **TCP port 53**. **EDNS(0)** (RFC 6891) lets clients and servers agree on larger UDP payloads. Encrypted variants are covered in section 8.

Example of what a lookup tool prints. This is an **illustration with documentation addresses**, not a real measurement; real answers for any real domain will differ.

```
$ dig www.example.com A

;; ->>HEADER<<- opcode: QUERY, status: NOERROR, id: 4711
;; flags: qr rd ra; QUERY: 1, ANSWER: 1, AUTHORITY: 0, ADDITIONAL: 1

;; QUESTION SECTION:
;www.example.com.        IN  A

;; ANSWER SECTION:
www.example.com.   300   IN  A   192.0.2.10

;; Query time: 23 msec
```

*Reading the example:* `status: NOERROR` means success; the flags `qr` (this is a response), `rd` (recursion desired, set by the client) and `ra` (recursion available, set by the resolver). The answer line has five fields: the name, the **TTL** in seconds (300), the class (`IN`, Internet), the **type** (`A`) and the data. The query time is short because a resolver nearby had to do little work; a cold lookup through the root, TLD and authoritative servers takes several round trips and is usually tens to hundreds of milliseconds.

**What just happened:** resolution is a chain of referrals followed by a resolver on the application's behalf, with caching making almost all of it unnecessary. `dig +trace www.example.com` makes `dig` do the chain itself and print each step, which is a good way to see it for real on your own machine.

## 3. Record types

A **resource record (RR)** is one fact in a zone. Each has a name, TTL, class (always `IN` in practice), type and data. The ones you will meet every week:

| Type | Meaning | Example data |
|---|---|---|
| **A** | IPv4 address of a name | `www.example.com. 300 IN A 192.0.2.10` |
| **AAAA** | IPv6 address of a name | `www.example.com. 300 IN AAAA 2001:db8::10` |
| **CNAME** | "this name is an alias for that name" | `blog.example.com. 3600 IN CNAME hosting.example.net.` |
| **NS** | the name servers that are authoritative for a zone (also used for delegation) | `example.com. 86400 IN NS ns1.example.net.` |
| **MX** | where to deliver email for the domain, with a priority (lower is tried first) | `example.com. 3600 IN MX 10 mail.example.com.` |
| **TXT** | free-form text: ownership proofs, SPF, DKIM, DMARC email policies | `example.com. 3600 IN TXT "v=spf1 -all"` |
| **SOA** | start of authority: zone's primary server, admin contact, serial number, refresh timers and the negative-caching TTL | one per zone |
| **PTR** | reverse lookup: the name for an IP address (under `in-addr.arpa` or `ip6.arpa`) | `10.2.0.192.in-addr.arpa. IN PTR www.example.com.` |
| **SRV** | host and port for a named service, with priority and weight | `_sip._tcp.example.com. IN SRV 10 5 5060 sip.example.com.` |
| **CAA** | which certificate authorities may issue certificates for the domain | `example.com. IN CAA 0 issue "ca.example.net"` |

Details that cause real bugs:

- **A CNAME replaces a name entirely.** A name with a CNAME cannot have any other record type, so you **cannot put a CNAME at the zone apex** (`example.com`, which must have SOA and NS records). Providers work around this with proprietary "ALIAS" or "ANAME" records that return A records computed at query time.
- **A CNAME chain costs lookups.** `www` to `lb.example.net` to `edge.cdn.example` is three names to resolve; resolvers follow them, but long chains add latency and failure points.
- **MX points at a name, not an IP**, and that name must not be a CNAME.
- **`example.com` and `www.example.com` are different names.** Configure both, or redirect one to the other.
- **Multiple records of the same name and type form a set** (an **RRset**), and are returned together.

**What just happened:** the table is the vocabulary of every DNS configuration screen. If you remember three things: A/AAAA map names to addresses, CNAME makes an alias (never at the apex), and NS records delegate.

## 4. TTL and caching

Every answer has a **TTL** (time to live, in seconds) chosen by the zone owner. Every cache between the client and the authoritative server may keep the answer for that long: the application, the operating system, the browser, and the recursive resolver. The authoritative server is asked again only when the cached copy expires.

Trade-offs:

| Long TTL (hours, a day) | Short TTL (30 to 300 seconds) |
|---|---|
| Fewer queries, lower latency for users, resilient if the authoritative servers are briefly down | Changes take effect quickly, failover is faster |
| A wrong or old answer lingers for hours | More queries to the authoritative servers, a slightly slower first lookup |

**Negative caching.** A "no such name" answer (**NXDOMAIN**) is cached too, for a time given by the zone's SOA record (RFC 2308). So if you look up a name before you create it and then add it, a resolver that remembered the non-existence can keep denying it for a while.

```mermaid
sequenceDiagram
    participant U as User laptop
    participant R as Resolver cache
    participant A as Authoritative server
    U->>R: www.example.com ?
    R->>A: miss, so ask
    A->>R: 192.0.2.10, TTL 300
    R->>U: 192.0.2.10
    Note over R: seconds 0 to 300, serve from cache
    U->>R: www.example.com ? at second 120
    R->>U: 192.0.2.10 with remaining TTL 180
    Note over A: owner changes the record to 192.0.2.99 at second 150
    U->>R: www.example.com ? at second 200
    R->>U: still 192.0.2.10, stale for 100 more seconds
    U->>R: www.example.com ? at second 310
    R->>A: expired, so ask again
    A->>R: 192.0.2.99, TTL 300
    R->>U: 192.0.2.99
```

*Reading the diagram:* the owner changed the record at second 150, but the resolver kept serving the old address until its copy expired at second 300. Anyone sitting behind that resolver sees the old address for up to a TTL after the change. With caches at several levels (and some software ignoring or extending TTLs), "up to the TTL" is a lower bound on how long a change takes to be visible everywhere.

**Practical rule for migrations:** lower the TTL (to 60 or 300 seconds) **well before** the change (at least one old-TTL ahead, so that all caches pick up the short value), make the change, verify, then raise the TTL again. Never lower it at the same moment you change the record.

**What just happened:** caching is why DNS scales to billions of lookups, and also why DNS changes are never instant. Plan for the old answer living on for as long as its TTL, plus a safety margin.

## 5. Load balancing and traffic steering with DNS

A name can be given more than one answer, and DNS can be used to spread or steer traffic:

- **Round-robin DNS:** publish several A records for one name. Resolvers typically return them in a rotating or shuffled order, and clients usually try the first, so load spreads roughly evenly. It is cheap but crude: the DNS system does not know which servers are healthy or busy, and clients and caches stick to a choice for a TTL.
- **Health-checked records:** managed DNS services (the DNS offerings of cloud providers and CDNs) probe each endpoint and remove unhealthy ones from the answer. With a short TTL, failover takes about a TTL plus the probe interval.
- **Weighted and latency-based answers:** return endpoint X to 90% of queries and Y to 10% (gradual rollouts), or the endpoint closest to the resolver.
- **Geo-DNS:** answer according to the (approximate) location of the resolver, so users in Europe get a European data centre. The resolver, not the user, is what the authoritative server sees (unless the EDNS Client Subnet extension passes part of the client's address along, with privacy trade-offs), so a user of a distant public resolver may be steered badly.
- **Anycast:** many servers announce the **same IP address** via BGP ([lesson 02](02_ip_addressing_and_routing.md)); each user's packets reach the nearest one. This is how root servers and large public resolvers are replicated worldwide: the 13 root server "letters" are served from many hundreds of physical sites (see [root-servers.org](https://root-servers.org/) for the current count).

DNS load balancing is **coarse**, because of caching. For fine-grained, per-request balancing and instant failover, systems put a **load balancer** in front ([lesson 10](10_networking_in_the_cloud.md)) and use DNS to point at the load balancer, or at several of them.

**What just happened:** DNS can distribute and steer traffic, but only at the granularity of a TTL and a resolver's location. It is the first tier of balancing, never the only one.

## 6. Failure modes and how to debug them

Most "the site is down" incidents involve DNS at some point. The common patterns:

| Symptom | Likely cause | What to check |
|---|---|---|
| `NXDOMAIN` (no such domain) | typo; record not created; registration expired; negative cache of an earlier lookup | the name, the zone, `dig` against the authoritative server |
| `SERVFAIL` | the resolver could not get an answer: authoritative servers down or lame, broken DNSSEC validation, or malformed data | `dig +trace`; try another resolver |
| Timeout | resolver unreachable or blocked; UDP/53 or TCP/53 filtered; overloaded server | network path, firewall, another resolver |
| Old address still returned | a cache with a long TTL | the TTL on the record, flush local caches, ask the authoritative server directly |
| Works for some users, not others | different resolvers hold different cached values; geo-DNS or split-horizon answers | query several resolvers and the authoritative server |
| Right name, wrong answer | hijacked or poisoned cache; misconfigured **split-horizon DNS** (different answers inside and outside a company network) | DNSSEC status, which resolver the device uses |
| Slow first request after idle | cold cache, plus a long chain of CNAMEs or slow authoritative servers | `dig` timing, number of CNAMEs |
| Delegation does not work | **lame delegation**: the parent's NS records point to servers that are not configured (or no longer exist) for the zone | compare the parent's NS set with the zone's NS set |

Wider failures:

- **Authoritative DNS provider outage.** If every name server of a domain sits at one provider and that provider is attacked or fails, the domain disappears once caches expire, however healthy the servers behind it. A famous example is the October 2016 attack on a major DNS provider, which made many popular sites unreachable for hours. Use two independent providers for critical domains and keep TTLs on NS records sensible.
- **Recursive resolver outage.** If your configured resolvers are down, **nothing works**, even though the Internet itself is fine, because every name lookup fails. Configure at least two resolvers, preferably on independent paths.
- **DNS and other dependencies.** When a company's own authoritative DNS servers were unreachable because their network announcements (BGP) were withdrawn, the company's names stopped resolving for the whole world, even for the internal tools needed to fix the problem (the October 2021 Facebook outage is the usual case study). Keep emergency access that does not depend on your own DNS.
- **Security attacks:** **cache poisoning** (feeding a resolver a forged answer; mitigated by random source ports and transaction IDs and by DNSSEC), **amplification** (small spoofed queries producing large replies aimed at a victim; mitigated by rate limiting and closing open resolvers), and **subdomain takeover** (a dangling CNAME to a service you no longer own).

**What just happened:** DNS is a dependency of nearly everything, so debugging starts with "does the name resolve, from which resolver, with which TTL?". Compare what a recursive resolver says with what the authoritative server says.

## 7. DNS in your code and on your machine

Applications rarely speak DNS directly. They call the operating system's resolver library, for example `getaddrinfo`, which Python's `socket.getaddrinfo` and `requests` use. That library consults, in order that depends on the configuration: a local cache, the **hosts file** (`/etc/hosts`, a static name-to-address list, which is how `localhost` maps to `127.0.0.1`), and then the configured resolver.

Practical consequences for programs:

- **A lookup is a network call.** It can be slow or fail, so give HTTP clients timeouts that include resolution, and handle errors (in Python `socket.gaierror`).
- **Many answers:** a name can return several addresses (IPv4 and IPv6, several servers). Good clients try them in turn (the "Happy Eyeballs" idea, RFC 8305, races IPv6 against IPv4 so a broken IPv6 path does not stall users).
- **Long-running programs can cache forever by accident.** Some runtimes and connection pools resolve a name once at start-up. If the address changes (a failover, a rolling deployment), the program keeps talking to the old one until restarted. Check how your client library handles re-resolution.
- **In containers and clusters** names are often resolved by a cluster-internal DNS service (for example, Kubernetes gives each Service a name), with its own caching and search-domain rules that multiply the number of queries for short names.

## 8. Privacy and security of DNS

Traditional DNS is unencrypted and unauthenticated: anyone on the path can read your lookups and, in principle, change the answers.

- **DNSSEC** (RFC 4033 to 4035) adds **digital signatures** to records, so a validating resolver can detect forged answers. It protects **integrity and authenticity**, not privacy, and is deployed unevenly.
- **DNS over TLS (DoT, RFC 7858)** and **DNS over HTTPS (DoH, RFC 8484)** encrypt the conversation between the client and its resolver, hiding queries from the local network. Browsers and operating systems can use them; the resolver operator still sees the lookups.
- Domain **ownership** and **certificate** issuance also depend on DNS (TXT proofs, CAA records), which is why DNS account security (registrar lock, two-factor authentication) is as important as server security. TLS and certificates come in [lesson 06](06_tls_and_https.md).

## Visualize it

Which cache answers? The same lookup from three situations, with the number of network round trips.

```mermaid
flowchart TD
    Q["Application asks for www.example.com"] --> L{"Is it in the OS or browser cache?"}
    L -->|"yes, within TTL"| A0["Answer at once, 0 network round trips"]
    L -->|"no"| R{"Is it in the recursive resolver's cache?"}
    R -->|"yes, within TTL"| A1["Answer after 1 round trip to the resolver"]
    R -->|"no"| T{"Does the resolver know the example.com name servers?"}
    T -->|"yes"| A2["Resolver asks the authoritative server: 1 plus 1 round trips"]
    T -->|"no"| A3["Resolver walks root, TLD, authoritative: 1 plus up to 3 round trips"]
```

*Reading the diagram:* each "yes" shortcut removes work further down. The first diamond is why a page you visited a minute ago loads without any DNS delay; the last branch is the cold path that makes the first visit to a new site slower. The **TTL** controls how long each cache says "yes".

## Common mistakes

- **Changing a record without lowering its TTL beforehand.** The old answer then lingers for the full old TTL. Lower the TTL first, wait one old TTL, change, then raise it again.
- **A CNAME at the apex, or next to other records.** It is invalid (a CNAME excludes all other types at that name). Use an ALIAS/ANAME feature or A/AAAA records.
- **Thinking DNS changes are instant, or that "propagation" is a thing the DNS does.** There is no push: each cache expires on its own TTL.
- **All name servers at one provider.** One outage takes the domain down. Use independent providers for important zones.
- **Pointing MX at a CNAME or an IP address.** MX must name a host that has A/AAAA records.
- **Forgetting AAAA or IPv6 behaviour.** A broken or missing IPv6 setup can slow down users whose clients prefer IPv6.
- **Using DNS round robin as the only high-availability mechanism.** DNS does not detect failures by itself and caches keep sending users to dead servers; add health checks and a load balancer.
- **Resolving a name once at process start** and keeping that address for days. Re-resolve (or use a client library that does) so failovers reach the program.
- **Ignoring negative caching.** After creating a missing record, an earlier "no such name" can be remembered by some resolvers for the SOA's negative TTL.
- **Treating DNS as private.** Unless you use DoT or DoH, lookups are visible on the network, and the resolver operator sees them even then.

## Interview corner

**Q1. What happens, step by step, when you type `www.example.com` in a browser, as far as DNS is concerned?**

<details><summary>Answer</summary>

The browser checks its own cache, then asks the operating system's stub resolver (which checks its cache and the hosts file), which sends the query to the configured recursive resolver. If the resolver has no cached answer it asks a root server (which refers it to the `.com` TLD servers), then the TLD server (which refers it to the name servers of `example.com`), then the authoritative server, which returns the address and a TTL. The resolver caches the answer for the TTL and returns it. The browser can then open a TCP connection to that address ([lesson 03](03_tcp_and_udp.md)).
</details>

**Q2. What is the difference between a recursive resolver and an authoritative server?**

<details><summary>Answer</summary>

An authoritative server holds the actual records for the zones it is responsible for and answers questions about them only; it does not look anything else up. A recursive resolver answers questions on behalf of clients about any name, by following referrals from the root downward, and caches the results. Root and TLD servers are authoritative servers whose answers are mostly referrals.
</details>

**Q3. What is a TTL, and what are the consequences of setting it too high or too low?**

<details><summary>Answer</summary>

The TTL is the number of seconds a cache may keep a record. High: fewer queries and better resilience if the authoritative servers fail, but changes and failovers take as long as the TTL to reach users. Low: changes and failover are fast, but there are more queries (cost and latency) and more dependence on authoritative servers being up. Operators lower the TTL before planned changes, and keep the NS and long-lived records higher.
</details>

**Q4. A, AAAA, CNAME, NS, MX and TXT records: what is each for? Why can't you put a CNAME at the zone apex?**

<details><summary>Answer</summary>

A and AAAA map a name to IPv4 and IPv6 addresses; CNAME makes a name an alias of another; NS lists the zone's authoritative servers (and delegates subzones); MX names the mail servers with priorities; TXT holds arbitrary text, used for domain verification and email authentication (SPF, DKIM, DMARC). A CNAME means "everything about this name is the same as that name", so it cannot coexist with any other record at the same name; the apex must carry SOA and NS records, so a CNAME there would be invalid. Providers offer ALIAS-style records that are flattened to A/AAAA at query time.
</details>

**Q5. How can you use DNS for load balancing, and what are its limits?**

<details><summary>Answer</summary>

Round-robin (several A records), weighted, latency-based or geographic answers, and health-checked records that drop failed endpoints; anycast also spreads DNS and service traffic by network location. Limits: caching means decisions last for a TTL, resolvers (not users) are what the authoritative server sees, clients may ignore the order, and DNS alone cannot see per-request load or react instantly. Put a proper load balancer behind the DNS name for fine-grained balancing and fast failover.
</details>

**Q6. A site migration to new servers went wrong: some users still hit the old server days later. What could explain it?**

<details><summary>Answer</summary>

A long TTL on the old record (caches kept it for hours or a day), a resolver or application that ignores or extends TTLs, programs that resolved the name once and kept the address (long-lived connections or pools), a hosts-file or hard-coded IP, or a second place with the old data (for example, another DNS provider still listed in the NS set). For future migrations: lower the TTL well in advance, check all name servers answer identically, keep the old server serving (or redirecting) until traffic drains, and make clients re-resolve.
</details>

**Q7. DNS is down but the rest of the network is fine. What do users experience, and how do you reduce the risk?**

<details><summary>Answer</summary>

If recursive resolvers fail, almost nothing works by name, even though connecting by IP address would; cached names keep working until their TTLs expire. If a domain's authoritative servers fail, the domain stops resolving as caches expire. Reduce the risk with at least two resolvers on independent paths for clients, at least two independent authoritative providers (with name servers on different networks) for critical domains, sensible TTLs, monitoring that queries from outside, and emergency access paths that do not need your own DNS.
</details>

## Exercises

Reasoning exercises with examples taken from the illustrations above.

### Exercise 1 — read a record (easy)

Interpret this line: `shop.example.com. 600 IN CNAME stores.example.net.` What does it say, how long can it be cached, and what other record types may exist at `shop.example.com`?

<details><summary>Solution</summary>

It says `shop.example.com` is an alias of `stores.example.net`; a resolver then looks up the address of `stores.example.net`. Caches may keep it for 600 seconds (10 minutes). **No other record types** may exist at that name, because a CNAME excludes everything else.
</details>

### Exercise 2 — who answers? (easy)

Name the kind of server that answers each: (a) "I do not know `www.example.com`, but ask the servers for `com`"; (b) "`www.example.com` is `192.0.2.10`, TTL 300"; (c) "the name servers for `example.com` are ..."; (d) the one your laptop talks to directly.

<details><summary>Solution</summary>

(a) A **root server** (referral to the TLD). (b) The **authoritative server** of `example.com`. (c) The **TLD server** for `com` (a referral with the NS set and glue). (d) The **recursive resolver**.
</details>

### Exercise 3 — TTL timeline (medium)

A record `www.example.com` has TTL 600 and a resolver cached it at time 0. At time 100 the owner changes the address. A user behind the resolver looks the name up at times 200, 590 and 650. What does each get, and when is the earliest moment that everyone behind that resolver sees the new address?

<details><summary>Solution</summary>

At 200 and 590 the resolver still holds the old answer (expires at 600), so the user gets the **old** address; at 650 the cache expired at 600, the resolver asks again and the user gets the **new** one. The earliest moment is **600**, 500 seconds after the change. (Other resolvers that cached the record later expire later; the worst case is the change time plus one TTL.)
</details>

### Exercise 4 — plan a migration (medium)

You will move `app.example.com` from `192.0.2.10` to `192.0.2.99` next Tuesday at 10:00. Its TTL is 86400 (24 hours). Describe the schedule of DNS changes and why.

<details><summary>Solution</summary>

Lower the TTL to 60 to 300 seconds at least **24 hours before** the move (by Monday 10:00 at the latest, preferably earlier), because caches that fetched the record just before the lowering keep it for up to 24 hours. On Tuesday at 10:00 change the address (caches now expire within minutes); verify from several resolvers and watch traffic on both servers; keep the old server running (or redirecting) until the old traffic drains. After a stable period (a day or two) raise the TTL back to a longer value to reduce load.
</details>

### Exercise 5 — design for resilience (medium)

A company puts its single authoritative DNS at one provider and its website on two data centres behind `www`, using two A records. Where are the single points of failure, and how would you improve the design?

<details><summary>Solution</summary>

Single points: (1) the one DNS provider: if it fails, `example.com` stops resolving once caches expire; (2) two plain A records give no health checking, so users keep being sent to a dead data centre until the record is changed and its TTL has expired; (3) any one registrar account (hijack risk). Improvements: use **two independent DNS providers** (NS records at both, with synced zones); use **health-checked** records or a global load balancer with a short TTL, or an anycast front door; add registrar locks and two-factor authentication; monitor resolution from outside.
</details>

### Exercise 6 — diagnose it (hard)

Users in one office report that `intranet.example.com` does not resolve, while from home it works and `www.example.com` works everywhere. `dig intranet.example.com` against the office resolver returns `NXDOMAIN`; asked against the public Internet, the same name returns an address. Give three plausible causes and the next check for each.

<details><summary>Solution</summary>

(1) **Split-horizon DNS:** the company's internal resolver has its own zone for `example.com` that lacks `intranet` (while the public zone has it). Check the internal zone's records and which resolver the office uses (DHCP settings). (2) **Negative caching:** the office resolver looked the name up before it was created and cached NXDOMAIN for the SOA negative TTL. Check the SOA minimum and flush that resolver's cache or wait. (3) **Delegation or forwarding problem:** the internal resolver forwards `example.com` to a server that is out of date or lame. Compare answers of the internal resolver, the forwarder and the authoritative server using `dig @server`, and check the NS set at the parent. Starting by comparing the answers of different servers separates the three quickly.
</details>

## Recap

- **DNS** is a distributed, hierarchical, cached database mapping names to records; **root**, **TLD** and **authoritative** servers form the tree, and delegation (NS records, glue) joins the levels.
- A lookup goes **stub resolver to recursive resolver**, which follows **referrals** from the root down and returns the answer; caches make most lookups instant.
- Know the records: **A/AAAA** (addresses), **CNAME** (alias, never at the apex and never with other types), **NS** (delegation), **MX** (mail), **TXT** (proofs and policies), **SOA**, **PTR**, **SRV**, **CAA**.
- **TTL** controls every cache; a change takes up to the old TTL to be seen, so lower it before migrations. Negative answers are cached too.
- DNS can steer traffic (round robin, weighted, geo, health-checked, anycast) but only coarsely, because of caching.
- Typical failures: **NXDOMAIN**, **SERVFAIL**, stale caches, lame delegation, provider or resolver outages; debug by asking different resolvers and the authoritative server directly.
- Plain DNS is neither private nor authenticated: **DNSSEC** protects integrity, **DoT/DoH** protect the path to the resolver.

## Go deeper

- [RFC 1034 — Domain Names: Concepts and Facilities](https://www.rfc-editor.org/rfc/rfc1034) — the design of the namespace, zones, resolvers and caching.
- [RFC 1035 — Domain Names: Implementation and Specification](https://www.rfc-editor.org/rfc/rfc1035) — message format and the original record types.
- [RFC 2308 — Negative Caching of DNS Queries](https://www.rfc-editor.org/rfc/rfc2308) — why "no such name" is cached and for how long.
- [RFC 8484 — DNS Queries over HTTPS (DoH)](https://www.rfc-editor.org/rfc/rfc8484) — how DNS is carried over HTTPS, and the privacy arguments around it.
- [MDN Web Docs — DNS (glossary)](https://developer.mozilla.org/en-US/docs/Glossary/DNS) — a short reference entry from the web platform docs.
- [Root Server Technical Operations Association](https://root-servers.org/) — the 13 root server identities, their operators and a map of the instances.
- [Computer Networking: A Top-Down Approach — companion resources](https://gaia.cs.umass.edu/kurose_ross/) — Kurose and Ross, the application-layer chapter on DNS, with Wireshark lab on DNS.

**Next:** [lesson 05 — HTTP](05_http.md).
