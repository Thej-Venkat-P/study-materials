# Web crawler — read five billion pages a month and stay welcome

**10 · System design › Case studies · Lesson 09** · ~95 min · Level: Core · Prerequisites: [estimation](../01-fundamentals/01_estimation_and_latency_numbers.md), [partitioning and consistent hashing](../01-fundamentals/07_replication_partitioning_consistent_hashing.md), [message queues](../01-fundamentals/09_message_queues_and_streaming.md), [DNS](../../02-core-cs/03-networking/04_dns.md), [HTTP](../../02-core-cs/03-networking/05_http.md) · updated: 2026-12-26

> **Before you read:** set a timer to 45 minutes and design it yourself. The task in one sentence: *"Design a crawler that downloads billions of web pages for a search engine, keeps them up to date, and doesn't annoy the owners of the sites."*

## What you'll learn

- Explain why a crawler's limit is **politeness**, not hardware.
- Build a **URL frontier** that respects priorities *and* the pause that every host needs.
- Obey **robots.txt** as RFC 9309 demands, including the cases that most people get wrong.
- Remember 50 billion addresses with a **Bloom filter**, and calculate what its errors cost you.
- Recognise duplicate and nearly identical pages.
- Escape **crawler traps**, and defend yourself against hostile sites.
- Decide which page to visit again, and see why "the more it changes, the more often we visit" is wrong.
- Spread the work over many machines and survive the loss of one.

## Big picture

Imagine you want to map a huge city by visiting its houses. At each door you ask two things: "May I look around?" and "Which other houses do you know?" You write the new addresses on a list and walk on. After a week you notice the real problems. The list grows faster than you can walk. The same house has five addresses. One house has a corridor that never ends. And if you ring at the same door every second, somebody will call the police.

A **web crawler** is this visitor: take an address from the list, download the page, collect its links, repeat. The loop has five lines. The design is about everything around it:

| Property | Consequence for the design |
|---|---|
| The servers belong to other people | the speed per site is limited by manners, not by our network |
| The web is practically infinite | we choose *what not to crawl*; priority is everything |
| The same content appears under many addresses | duplicate checks for addresses *and* for content |
| Pages change without telling us | visits must be planned again and again |
| Some sites are broken or hostile | limits everywhere, and no trust in any input |
| No user waits for an answer | throughput counts, not latency; we decide the load ourselves |

## 1. Requirements

**Questions you would ask first,** with the answers we assume:

| Question | Answer |
|---|---|
| What is it for? | a general search engine; other uses would change the priorities |
| How much? | 5 billion page downloads per 30 days, new pages and repeated visits together |
| Which content? | HTML only; no images, no videos |
| JavaScript pages? | download the HTML; render only a small part of the pages |
| How long do we keep pages? | the latest version, plus one older one |

**Functional requirements**

1. Start from a list of known pages (**seeds**) and find new pages by following links and sitemaps.
2. Store the content with its metadata for the indexing team.
3. Visit pages again; important, changing pages more often.
4. Obey `robots.txt` and let an operator block a site within one minute.

**Non-functional requirements**

- **Politeness:** at most one open connection per host, and a pause between requests. This rule beats all others.
- **Throughput:** 5 billion pages in 30 days.
- **Robustness:** no page, however strange, may stop a worker for longer than a time limit.
- **Recovery:** a lost machine costs minutes of work, not the crawl.
- **Extensibility:** a new content type is a new module, not a new crawler.

**Out of scope:** the search index, ranking, pages behind a login. We do not try to get around blocks or paywalls.

## 2. Estimates

We use 1 day ≈ 10⁵ s and decimal units. The usual factor of 3 for peak traffic does **not** apply: we produce the load ourselves, evenly around the clock. We plan for 2 × average instead, to catch up after an outage.

| Quantity | Calculation | Result |
|---|---|---|
| pages per second | 5 B ÷ (30 × 10⁵) | **1,700/s** (3,400 when catching up) |
| size of a page | assumed 200 KB of HTML, 40 KB compressed | |
| bandwidth in | 1,700 × 40 KB × 8 | 0.5 Gbit/s, **1.1 Gbit/s** planned |
| storage | 5 B × 40 KB | **200 TB per month** |
| open connections | 1,700 × 1.5 s per download | 2,500 at the same time |
| CPU for unpacking and parsing | 1,700 × 20 ms | 34 cores |
| links found | 60 per page | **100,000/s**, 300 billion per month |
| known addresses | assumed | **50 billion** |
| address records | 50 B × 100 bytes | 5 TB, or 15 TB with three copies |

A reality check. The public archive Common Crawl published 2.2 billion pages with 382 TiB of uncompressed content for [November 2026](https://commoncrawl.org/blog), about 190 KB per page. And in 2008, researchers in Texas downloaded 6.3 billion pages in 41 days, 1,789 pages per second, on **one** server; they found 394 billion links, 63 per page ([IRLbot paper](https://irl.cse.tamu.edu/people/hsin-tsang/papers/www2008.pdf)).

**What the numbers decide**

- **Downloading is easy.** 1.1 Gbit/s and 34 cores are a handful of machines. We take 20 smaller ones, for safety and for memory.
- **Politeness is the bottleneck.** With 5 seconds between two requests to the same host, 1,700 pages per second need at least 8,500 *different hosts at any moment*. And a shop with 10 million pages takes 116 days at one page per second. No hardware changes that.
- **The hard number is 100,000 per second:** for each link found, we must decide "do we know this one already?" among 50 billion.
- **We know ten times more addresses than we can visit in a month.** So the order matters more than the speed.

## 3. API

A crawler has no public API. It has a control interface for operators and a contract with the teams that use its results:

```text
POST /v1/seeds              { "urls": ["https://news.example/"], "priority": "high" }
PUT  /v1/hosts/{host}/rules { "blocked": true, "reason": "owner complained" }
GET  /v1/urls?url=…         → { "state": "fetched", "last_fetch": "…", "http_status": 200,
                                "next_visit": "…", "content_ref": "crawl-2026-12/000412.warc.gz@88213" }

Event for consumers, topic "pages":
{ "url", "fetched_at", "http_status", "content_ref", "content_hash", "changed": true, "links": 57 }
```

And there is an interface to the *site owners*, which is easy to forget: an honest `User-Agent` such as `ExampleBot/1.0 (+https://example.com/bot)`, with a page behind it that explains what the bot does, how to stop it, and whom to contact.

## 4. Data model

```mermaid
erDiagram
    HOST ||--o{ URL : "contains"
    URL ||--o{ PAGE_VERSION : "was downloaded as"
    HOST {
        string host PK
        string robots_rules
        datetime robots_fetched_at
        int delay_ms
        int page_budget
        boolean blocked
    }
    URL {
        string host PK
        string url_hash PK
        string url
        string state
        float priority
        datetime next_visit
        string etag
        int unchanged_visits
    }
    PAGE_VERSION {
        string url_hash PK
        datetime fetched_at PK
        string content_hash
        string content_ref
    }
```

| Data | Store | Why | Alternative |
|---|---|---|---|
| `URL`, `HOST` | partitioned key–value or wide-column store; key starts with the host | 50 billion rows, simple access by key, all rows of a host together | a relational database would need manual sharding from the first day |
| page content | object storage, about 5,000 pages packed into one 200 MB file | see below | one object per page |
| frontier | queues on the disk of each worker, with checkpoints | fast; can be rebuilt from `URL` | a central queue service: no notion of "one host at a time" |
| seen-filter | Bloom filter in memory | 100,000 checks per second | see 6.3 |

**Why pack pages?** Object stores charge per write request. At an assumed $5 per million writes, 5 billion small objects cost $25,000 per month, only to create them. Packed into 200 MB files, there are a million writes, for $5. The common file format is **WARC**, an ISO standard for web archives: each record contains the request, the headers and the content. The table stores the file name and the position, so a single page can still be read with one range request.

## 5. High-level design

```mermaid
flowchart TD
    S["Seeds and<br/>sitemaps"] --> F["URL frontier<br/>what next, and when?"]
    F -->|"1 host and URL"| R["robots.txt check"]
    R -->|"2 allowed"| D["Fetcher<br/>with DNS cache"]
    D -->|"3 page"| P["Parser"]
    P -->|"4 content"| C{"Content<br/>seen before?"}
    C -->|"no"| O[("Object storage<br/>and page event")]
    P -->|"5 links"| N["Clean up and<br/>filter links"]
    N --> B{"URL<br/>seen before?"}
    B -->|"no"| U[("URL table")]
    U -->|"6 due"| F
    D -->|"status, time"| U
```

One round through the loop:

1. The **frontier** hands out a URL whose host may be contacted now.
2. The cached `robots.txt` rules of the host are checked.
3. The **fetcher** resolves the name, connects, sends conditional headers if we know the page, and reads at most 5 MB within at most 30 seconds.
4. The parser takes out text and links. New content is stored, and an event tells the indexing team.
5. Links are brought into a standard form and filtered. Unknown ones are written to the URL table.
6. A scheduler moves URLs that are due from the table into the frontier.

The fetcher waits for the network nearly all the time. So one process with an event loop handles hundreds of connections; one thread per page would waste memory ([I/O and concurrency](../../02-core-cs/02-operating-systems/03_threads_and_concurrency_basics.md)).

## 6. Deep dives

### 6.1 The frontier: priority and politeness at the same time

A single queue fails at once. Pages link mostly to their own site, so neighbours in the queue belong to the same host. We would either hammer this host or stand still.

Two goals pull in different directions: *important pages first* and *no host too often*. The design of the Mercator crawler solves it with two rows of queues ([Najork and Heydon, 2001](https://www.cs.cornell.edu/courses/cs685/2002fa/mercator.pdf)), and it is still the standard answer:

```mermaid
flowchart TD
    N["New or due URL"] --> PR["Prioritizer"]
    PR --> F1["Front queue 1<br/>high"]
    PR --> F2["Front queue 2<br/>normal"]
    PR --> F3["Front queue 3<br/>low"]
    F1 --> RT["Router<br/>prefers high priority"]
    F2 --> RT
    F3 --> RT
    RT --> B1["Back queue<br/>only news.example"]
    RT --> B2["Back queue<br/>only shop.example"]
    RT --> B3["Back queue<br/>only blog.example"]
    B1 --> H["Heap: which host<br/>may be asked next?"]
    B2 --> H
    B3 --> H
    H --> W["Fetchers"]
```

- **Front queues** stand for priority. The router takes from the high one most often, but not always, so that low ones don't starve.
- **Back queues** stand for politeness. Each contains URLs of exactly **one** host, so requests to one host can't overtake each other.
- A **heap** holds one entry per back queue: the earliest time at which this host may be contacted. A fetcher takes the smallest entry, waits until that time if necessary, downloads one page, and puts the entry back with a new time.

The back half in code:

```python
import heapq


def crawl(hosts, delay, fetch_time, end):
    """hosts: name -> list of paths. One heap entry per host."""
    ready = [(0, host) for host in sorted(hosts)]       # (earliest time, host)
    heapq.heapify(ready)
    clock, log = 0, []
    while ready and clock < end:
        allowed_at, host = heapq.heappop(ready)
        clock = max(clock, allowed_at)                  # wait if this host needs a pause
        log.append((clock, host, hosts[host].pop(0)))
        clock += fetch_time
        if hosts[host]:
            heapq.heappush(ready, (clock + delay, host))
    return log
```

With a delay of 5 s and downloads of 1 s, three pages of `a.example`, one of `b.example` and two of `c.example` give:

```text
second 0  a.example /1        second 6   a.example /2
second 1  b.example /x        second 8   c.example /q
second 2  c.example /p        second 12  a.example /3
```

Notice seconds 3 to 5: the fetcher is idle although there is work. With three hosts, that can't be avoided. With 8,500 active hosts, somebody is always ready.

**How long is the pause?** A fixed second is nothing for a big news site and a lot for a hobby server. Mercator waited ten times as long as the last download had taken: a slow answer means a tired server, so we slow down automatically. *Our rule:* the larger of 2 seconds and 3 × the last download time, at most 60 s. With downloads of 1.5 s on average, that is the pause of about 5 s from our estimate; Mercator's factor of 10 would need three times as many active hosts. On `429 Too Many Requests` or `503`, wait as long as the `Retry-After` header says, and double the pause of the whole host.

**What is "a host"?** Thousands of small sites can live on one machine, behind one IP address. So apply a second limit per IP address. And one owner can create a million subdomains, so the *page budget* is counted per registered domain (`example.com`), not per host name.

### 6.2 robots.txt, read carefully

A site publishes its rules at `/robots.txt`. Since 2022 they have an official specification, [RFC 9309](https://www.rfc-editor.org/rfc/rfc9309.html). Fetch it before the first page of a host. The details matter:

| Situation | What the RFC says |
|---|---|
| a group names our bot | obey this group only, not the `*` group |
| several rules match a path | the longest (most specific) wins; if equal, prefer `allow` |
| answer 4xx (for example 404) | no rules: we may crawl |
| **answer 5xx, or no answer** | **assume that everything is forbidden** |
| redirects | follow at least five |
| caching | not longer than 24 hours |
| size | read at least 500 KiB |

The fourth row surprises people. A server in trouble must not be punished with a full crawl because its robots file is missing. After a long time, for example 30 days, we may treat it like a 404.

An example:

```text
User-agent: *
Disallow: /search
Allow: /search/about
```

`/search?q=tea` is forbidden. `/search/about` is allowed, because the matching rule is longer. `/searchlight` is **forbidden** too: a rule is a simple prefix, it knows no word boundaries.

Two remarks. `Crawl-delay` is widespread but not part of the RFC; we respect it, up to a sensible limit. And robots.txt is a request, not access protection: a page that is listed there is public and may be known from other sites. Whether a page may be used for training AI models is a separate question. An IETF group works on a common way to express it, and as of December 2026 there are [only drafts](https://datatracker.ietf.org/group/aipref/about/).

### 6.3 "Have I seen this address?" 100,000 times per second

**First, clean up.** Many spellings mean the same page. Make host names lower case, remove the part after `#`, remove default ports, resolve `../`, drop known tracking parameters (`utm_source`). Don't be too clever: paths are case-sensitive, and removing an unknown parameter may merge different pages.

**Then compare** with 50 billion known addresses. The options for 20 machines:

| Option | Memory, total | Per machine | Exact? |
|---|---|---|---|
| all addresses as text in memory (80 bytes) | 4 TB | 200 GB | yes |
| 8-byte hashes in memory | 400 GB plus overhead | 20–40 GB | practically: about 70 colliding pairs in total |
| hashes on SSD, one read each | small | 5,000 reads per second | yes |
| **Bloom filter, 0.1 % errors** | **90 GB** | **4.5 GB** | no |

A **Bloom filter** is a long row of bits, all 0 at first. To add an address, compute *k* hash values and set these *k* bits to 1. To check one, look at its *k* bits. If any of them is 0, the address is **certainly new**. If all are 1, it is **probably known**: other addresses may have set these bits by accident. The size for *n* entries and an error rate *p*:

```text
bits per entry = −ln(p) / (ln 2)²        k = bits per entry × ln 2

p = 1 %     9.6 bits   k = 7     50 B entries: 60 GB
p = 0.1 %  14.4 bits   k = 10    50 B entries: 90 GB
```

An error means here: a new page is wrongly considered known, and we never visit it. Is that acceptable? We can visit only every tenth known address anyway. Losing one in a thousand is invisible next to that. *Decision:* the Bloom filter.

Three things to say aloud:

- **It doesn't forget and it doesn't grow.** Filled with twice the planned number of entries, a filter with 10 bits per entry goes from 0.8 % to **14 %** errors. So measure how full it is, and build a new one from the URL table every month. With a new set of hash functions, a page that was unlucky this month gets its chance next month.
- **"Bloom filter first, then an exact check on disk" saves little here.** This well-known combination is great when most answers are "not there". But most links point to pages we already know. For them the filter says "probably known", and we would go to the disk anyway.
- **A small cache helps a lot.** Every page of a site links to the same menu. Remove duplicates per page, and remember the last million addresses in each worker, before asking anybody.

A different solution, if you need exactness: collect new links for some minutes, sort them, and merge them with a sorted file of all known hashes. Reading in sequence is far faster than jumping. Because nobody waits, the delay is harmless. The IRLbot paper is about exactly this.

### 6.4 The same page, again and again

Different addresses often have the same content: mirror sites, print versions, session numbers in the address.

- **Identical:** hash the extracted text with SHA-256 and look it up. Cheap and exact, but one different date breaks it.
- **Nearly identical:** **SimHash** computes a 64-bit fingerprint in such a way that *similar texts get similar fingerprints*. Each word (or group of words) is hashed to 64 bits and votes on each bit: +1 for a 1, −1 for a 0, with a weight. The sign of the sum decides the final bit. Changing a few words changes few votes, so few bits flip.

Google's researchers found that for 8 billion pages, "at most 3 different bits out of 64" is a reasonable limit ([Manku, Jain and Das Sarma, 2007](https://research.google.com/pubs/archive/33026.pdf)). How do you find such a neighbour without comparing billions of pairs? Cut the 64 bits into **four** blocks of 16. If only three bits differ, at least one block is *completely equal*, because three errors can't hit four blocks. So keep four sorted tables, each with another block in front, and compare only the entries with the same block. With 8 billion entries, that still leaves about 130,000 candidates per table, so the paper uses more tables with longer common parts, for example 16 tables with 28 equal bits, which leaves about 30 candidates each.

What do we do with a duplicate? Keep one main address, store the others as pointers, and *visit the copies rarely*. The biggest gain is not the storage, it is the visits.

### 6.5 Traps and hostile pages

A calendar has a link "next month", forever. A shop offers all combinations of 12 filters. Another site puts a new session number into each link. Nobody meant harm, but the crawler never gets out.

No single rule recognises all traps. So use several cheap limits:

- maximum length of an address (2,000 characters) and depth (for example 15 clicks from the start page);
- a **page budget per domain**, which grows with the domain's reputation and with useful content. This is the strongest rule, because it works against traps that you have never seen;
- stop following a pattern (`/calendar?month=…`) when most of its pages are duplicates or almost empty;
- a report about hosts with extreme numbers, for a human.

**Trust nothing that comes from outside:**

- *Endless answers:* limit size, time and number of redirects. Limit the size **after** unpacking as well: a compressed file of 1 MB can become 1 GB.
- *Requests to ourselves:* a page links to `http://10.0.0.5/admin`, or a public name resolves to an internal address. A naive crawler then attacks its own network (server-side request forgery). Check the IP address **after** the DNS lookup and connect to exactly this address; run the fetchers in a network segment without access to internal systems.
- *JavaScript:* render pages only in isolated processes. A browser needs, say, 5 CPU-seconds per page: for all pages that would be more than 8,000 cores, for one selected percent about 80.

### 6.6 When to come back

Visiting a page again costs politeness budget that a new page could use. First make visits cheap: send the `ETag` or date of the last version, and an unchanged page is answered with `304 Not Modified`, without content.

Then decide the frequency. Intuition says: a page that changes nine times as often deserves nine times as many visits. Let us calculate. Page A changes 9 times per day on average, page B once per day, both at random moments. We can afford **one** visit per day in total. How likely is our copy up to date at a random moment? (For change rate λ and visit rate *f*, it is *f*/λ × (1 − e^(−λ/f)).)

| Policy | Visits A / B per day | A up to date | B up to date | Average |
|---|---|---|---|---|
| proportional to changes | 0.9 / 0.1 | 10 % | 10 % | 10 % |
| equal | 0.5 / 0.5 | 6 % | 43 % | 24 % |
| **only B** | 0 / 1 | 0 % | 63 % | **32 %** |

Page A is a lost cause: moments after our visit, it has changed again. Cho and Garcia-Molina showed in 2000 that equal visits always beat proportional ones, and that the best policy visits pages that change *too often* less ([Synchronizing a Database to Improve Freshness](https://www.kth.se/social/files/554f1d5bf27654514fd00393/synchronizing-a-database-to-improve-freshness.pdf)).

But pages are not equally important. If A is the front page of a big newspaper, users want it to be fresh. *Decision:* start with one interval per class (news front pages every 10 minutes, normal pages monthly), then adapt it per page: found changed → halve the interval; unchanged → multiply it by 1.5, within the limits of the class. Multiply the priority by the importance of the page. Use `lastmod` in sitemaps as a hint, but check whether a site tells the truth: some set today's date on everything.

### 6.7 Many machines, one crawler

How do 20 machines share the work without visiting the same host at the same time?

*Decision:* partition **by host**, with consistent hashing. Everything about one host lives on one machine: back queue, pause, robots rules, DNS entry, part of the seen-filter. So politeness needs no agreement between machines.

```mermaid
flowchart TD
    subgraph M1["Machine 1: its share of the hosts"]
        A1["Frontier"] --> A2["Fetch and parse"]
    end
    subgraph M2["Machine 2"]
        B1["Frontier"] --> B2["Fetch and parse"]
    end
    A2 -->|"links to own hosts"| A1
    A2 -->|"links to other hosts, in batches"| L["Log, partitioned<br/>by host"]
    B2 --> L
    L --> A1
    L --> B1
    A1 -. "checkpoint" .-> K[("URL table")]
    B1 -. "checkpoint" .-> K
```

Links to foreign hosts travel in batches through a partitioned log. A big site is no hot spot in the usual sense, because politeness limits it to about one request per second.

**When a machine dies,** the coordination service notices the missing heartbeat, and its hosts are given to the others. They load the due URLs from the URL table and continue. Pages that were downloaded after the last checkpoint are downloaded again: harmless, because storing the same page twice changes nothing. One rule protects the site owners: the new machine doesn't know the time of the last visit, so it starts **every** inherited host with a full pause.

## 7. Failure modes and operations

| What breaks | What you notice | What the design does |
|---|---|---|
| one fetcher machine | missing heartbeat | hosts move to other machines; restart from checkpoint |
| a site has problems | rising share of 5xx and slow answers for a host | pause doubles, up to one day; robots 5xx means full stop |
| a trap | many addresses, few new texts for one domain | the page budget ends it |
| our DNS resolver is overloaded | time for name lookups rises; many workers wait | own caching resolvers, asynchronous lookups, names resolved in advance |
| a parser bug crashes on one page | the same URL fails 3 times | set the page aside in a dead-letter queue |
| a bug in the politeness code | **complaints by e-mail** | a second, independent limit per IP in the outgoing proxy; global stop switch |

The last row needs the most attention. All other errors cost *us* something; this one costs others. So the limit exists twice, in different code.

**Metrics:** pages per second, share of 2xx/3xx/4xx/5xx, *useful* pages (new or changed) per download, age of important pages, number of hosts ready in the heap (if it falls below the number of free connections, the crawl is limited by politeness), fill level of the Bloom filter.

DNS deserves its own number. With 50 million active hosts and one lookup per day each, there are 500 lookups per second, and each may take from 20 ms to several seconds. The Mercator authors already called DNS a well-documented bottleneck. The remedy is the same today: a cache, plus lookups that don't block.

## 8. Trade-offs

| Decision | Alternative | Why | When you'd switch |
|---|---|---|---|
| partition by host | partition by URL hash | politeness and robots rules stay local | never for a public crawler |
| Bloom filter with 0.1 % errors | exact set, or sorted merge | 90 GB; we can't visit everything anyway | complete archives: a library must not miss a page |
| own frontier on local disks | general message queue | needs "one host at a time, not before 14:03:07" | a crawl of a few hundred sites: a queue with delays is enough |
| pages packed in WARC files | one object per page | a million instead of 5 billion writes | small crawls |
| adaptive revisits | everything once a month | freshness where it matters | when all pages are equal, such as an archive snapshot |
| render 1 % of the pages | render all | 80 instead of 8,000 cores | if tests show that important content is missing |

## Visualize it

The life of one address. Every state is a value in the URL table, so any machine can continue after a crash:

```mermaid
flowchart TD
    A["discovered"] -->|"known or over budget"| X["dropped"]
    A -->|"new and allowed"| B["waiting<br/>next_visit is set"]
    B -->|"due"| C["in frontier"]
    C -->|"forbidden by robots.txt"| Z["blocked<br/>check again later"]
    C -->|"200"| D["stored"]
    C -->|"304 or same hash"| E["unchanged"]
    C -->|"404 or 410, three times"| G["gone"]
    C -->|"429, 5xx, timeout"| F["failed<br/>host slows down"]
    D -->|"interval halved"| B
    E -->|"interval times 1.5"| B
    F -->|"later"| B
```

**Reading the diagram:** follow a page that never changes: *waiting → in frontier → unchanged → waiting*, each time with a longer interval. It costs less and less. A trap never gets far: after the budget is used up, its addresses go from *discovered* straight to *dropped*.

## Common mistakes

- **One big first-in-first-out queue.** Links come in groups per host, so you overload a site or wait → one queue per host and a heap.
- **Making it fast first.** Hardware is not the limit. Talk about politeness before you talk about threads.
- **Treating a failed robots.txt as "no rules".** A 404 means that; a 500 means *stop*.
- **A Bloom filter without numbers.** Say the size, the error rate, what an error costs, and what happens when it is full.
- **Comparing addresses only.** Mirrors and session numbers produce the same page under new names → content hash and SimHash.
- **No limits on size, time, redirects, depth.** The web contains everything, including endless files.
- **Visiting changing pages in proportion to their changes.** Mathematically worse than equal visits.
- **Pretending to be a browser.** An honest user agent with a contact address prevents blocks and letters from lawyers.

## Interview corner

**Q1. What if we need 100 times as many pages?**

<details><summary>Answer</summary>

500 billion downloads per month are 170,000 per second. Machines grow linearly (thousands of cores, 110 Gbit/s), storage to 20 PB per month. The real limit is politeness: with a pause of 5 s, 850,000 hosts must be active at any time, and big sites can't deliver their pages at one per second. So we need agreements with large sites (feeds, sitemaps with correct dates, higher permitted rates), better priorities, and crawling from several regions. The Bloom filter becomes 9 TB for 5 trillion addresses; the budget per domain then does more than any filter.
</details>

**Q2. How do you make sure that no host is contacted by two machines at the same time?**

<details><summary>Answer</summary>

Each host belongs to exactly one machine, by consistent hashing with a membership list from a coordination service. During a change, two machines could both believe that they own a host. So ownership is a lease with an end time: the old owner stops when it can't renew the lease, the new one starts after it has run out, and adds a full pause. The independent limit in the outgoing proxy covers the remaining cases.
</details>

**Q3. Breadth-first or depth-first?**

<details><summary>Answer</summary>

Neither in pure form. Depth-first disappears in the first deep site or trap. Breadth-first finds important pages early, since they are linked from many places, but it treats all links equally. In practice, use a priority: links from different domains, importance of the linking page, distance from the seeds, how often pages of this site were useful, and the time since the last visit. With equal priorities, it behaves like breadth-first.
</details>

**Q4. A site owner complains that you overload the server. What do you do?**

<details><summary>Answer</summary>

First stop: block the domain through the operator interface; it works within a minute. Then read the log: how many requests per second, from which machines, with which pause? Typical causes: several host names on one IP address, expensive search pages, a retry loop, or somebody else who uses our user-agent string (publish your IP ranges, so owners can check that). Fix the cause for all sites, not only for this one, and answer the owner with facts.
</details>

**Q5. How do you find pages that nobody links to?**

<details><summary>Answer</summary>

Sitemaps, which are named in `robots.txt`; feeds; addresses that users submit; and protocols by which sites announce changes. A page that is in none of them and has no links is probably not meant to be found. We don't guess addresses.
</details>

**Q6. How would you test a crawler?**

<details><summary>Answer</summary>

Never on the real web first. Build a small artificial web: a server that produces pages from a rule, including traps, slow answers, wrong lengths, redirect loops, a robots file with errors and hosts that return 503. Since you know this web, you can check coverage, duplicates and the exact distance between two requests to a host. Then run on a few sites that agreed, then on one percent of the hosts. Replaying recorded WARC files tests the parser without a network.
</details>

## Exercises

### Exercise 1 — a job-ads crawler (easy)

You want to download 300 million job ads in 10 days, 25 KB compressed each. Calculate pages per second, bandwidth, and storage. With a pause of 4 seconds per host, how many hosts must be active? One portal has 40 million ads and permits 2 requests per second. What follows?

<details><summary>Solution</summary>

- 300 M ÷ (10 × 10⁵ s) = **300 pages/s**.
- 300 × 25 KB = 7.5 MB/s = **60 Mbit/s**; storage **7.5 TB**.
- 300 × 4 = **1,200 active hosts**.
- The portal needs 40 M ÷ 2 = 20 million seconds, about **231 days**. It doesn't fit into 10 days. Ask for a data feed, take only new ads (sitemap with dates), or choose the most important categories. More machines don't help.
</details>

### Exercise 2 — apply the rules (easy)

Our bot is called `ExampleBot`. May it fetch the four paths?

```text
User-agent: *
Disallow: /

User-agent: ExampleBot
Disallow: /private
Allow: /private/press
```

(a) `/news/today` (b) `/private/plan.html` (c) `/private/press/2026` (d) `/privateer-story`

<details><summary>Solution</summary>

A group names our bot, so only this group counts, and `Disallow: /` of the `*` group is ignored.

- (a) **yes**: no rule matches.
- (b) **no**: `/private` matches.
- (c) **yes**: both rules match, and `/private/press` is longer.
- (d) **no**: `/private` is a prefix of `/privateer-story`. The owner probably didn't intend this, but the rule says so.
</details>

### Exercise 3 — size the filter (medium)

A smaller crawler knows 2 billion addresses. How large is a Bloom filter with 1 % and with 0.1 % errors? The product manager says: "Next year we will have 4 billion; the filter will simply get a bit less precise." Answer with numbers.

<details><summary>Solution</summary>

- 1 %: 2 B × 9.6 bits ÷ 8 = **2.4 GB**. 0.1 %: 2 B × 14.4 bits ÷ 8 = **3.6 GB**.
- At twice the planned number of entries, a 1 % filter reaches about **14–16 %** errors: every seventh new page would be ignored. Errors grow much faster than the content.
- Plan for the size at the end of the filter's life. 4 billion entries at 0.1 % need 7.2 GB, which is no problem for one machine. And rebuild it regularly from the URL table, because entries can't be deleted from a simple Bloom filter.
</details>

### Exercise 4 — a visit plan (medium)

You may make 10 visits per day to five pages of equal importance. Page 1 changes 100 times per day, pages 2 to 5 change twice per day each. Compare "2 visits for each" with "2.5 visits for each of the pages 2 to 5". Use *f*/λ × (1 − e^(−λ/f)). What changes if page 1 is the most-read page?

<details><summary>Solution</summary>

- Equal: page 1 has 2/100 × (1 − e^(−50)) = 2 %. The others have 2/2 × (1 − e^(−1)) = 63.2 % each. Average: (2 + 4 × 63.2) ÷ 5 = **51.0 %**.
- Without page 1: the others have 2.5/2 × (1 − e^(−0.8)) = 68.8 % each. Average: 4 × 68.8 ÷ 5 = **55.1 %**.
- If page 1 has, say, half of all readers, weights decide: 0.5 × 2 % + 0.5 × 63.2 % = 32.6 % against 0.5 × 0 + 0.5 × 68.8 % = 34.4 %. Giving it up is still slightly better *by this measure*. But readers don't need the page to be perfectly up to date; "not older than 15 minutes" is a different goal, and then page 1 gets its own fixed interval (about 100 visits per day). Choose the measure before you optimise.
</details>

### Exercise 5 — crawl for a price comparison (hard)

You follow the prices of 50 million products in 2,000 online shops, and a price must not be older than 24 hours. Shops differ: some have 1,000 products, some 5 million. What is different from the search-engine crawler? Find the point where the plan is impossible, and design around it.

<details><summary>Solution</summary>

- **Load:** 50 M per day are 500 pages/s: easy for us. Per shop it isn't: 5 million products per day are about **58 requests per second** to one host (5 M ÷ 86,400). No polite crawler does that. At 1 request per second, a shop with more than 86,400 products can't be covered in a day.
- **So for big shops:** product feeds or an API, by contract. Many shops want to be listed and will deliver files. List pages also help: one category page shows 50 prices, so 5 million products need 100,000 pages, close to one request per second.
- **Priorities:** products that users look at, and products whose price changes often, are visited first; the others get a visible "price from yesterday".
- **Frontier:** only 2,000 hosts, all known. No discovery of new sites, no traps of unknown kind, a small URL set that fits into memory exactly. Instead of a Bloom filter, one table row per product.
- **Parsing is the hard part here:** each shop has its own page structure. Prefer structured data in the page (schema.org markup), check plausibility (a price that falls by 95 % is probably a parsing error), and raise an alarm per shop when the share of pages without a price jumps.
- **Rules:** robots.txt and the shops' terms apply as before; a shop that says no is taken out.
</details>

## Recap

- The loop is simple. The limits are other people's servers and an endless web.
- Frontier: front queues for priority, one back queue per host for politeness, a heap for the time.
- RFC 9309: the longest rule wins, 4xx means free, 5xx means stop, cache for a day at most.
- A Bloom filter remembers 50 billion addresses in 90 GB. Its error costs a few pages, and it must be rebuilt before it is overfull.
- Compare content, not just addresses: exact hash, then SimHash.
- Budgets per domain beat traps, including unknown ones.
- Visit with conditional requests, adapt the interval, weigh by importance; not in proportion to changes.
- Partition by host. After a failure, repeat some work and keep the pause.

## Go deeper

- [High-Performance Web Crawling (Najork and Heydon, 2001)](https://www.cs.cornell.edu/courses/cs685/2002fa/mercator.pdf) — the Mercator crawler: frontier, DNS, duplicate checks. Old, clear, still valid.
- [IRLbot: Scaling to 6 Billion Pages and Beyond (WWW 2008)](https://irl.cse.tamu.edu/people/hsin-tsang/papers/www2008.pdf) — duplicate checks on disk and budgets against spam, on a single server.
- [RFC 9309 — Robots Exclusion Protocol](https://www.rfc-editor.org/rfc/rfc9309.html) — short enough to read completely.
- [Detecting Near-Duplicates for Web Crawling (WWW 2007)](https://research.google.com/pubs/archive/33026.pdf) — SimHash and the search among 8 billion fingerprints.
- [Synchronizing a Database to Improve Freshness (SIGMOD 2000)](https://www.kth.se/social/files/554f1d5bf27654514fd00393/synchronizing-a-database-to-improve-freshness.pdf) — the mathematics of visiting pages again.
- [Google: reduce the crawl rate](https://developers.google.com/search/docs/crawling-indexing/reduce-crawl-rate) — how a big crawler reacts to 429, 500 and 503, seen from the site owner's side.

**Next:** [lesson 10 — Ride sharing and geospatial](10_ride_sharing_and_geospatial.md).
