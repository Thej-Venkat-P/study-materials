# URL shortener — one tiny redirect, done 30,000 times per second

**10 · System design › Case studies · Lesson 01** · ~90 min · Level: Core · Prerequisites: [how to approach system design](../01-fundamentals/00_how_to_approach_system_design.md), [estimation](../01-fundamentals/01_estimation_and_latency_numbers.md), [caching](../01-fundamentals/04_caching.md) · updated: 2026-12-26

> **Before you read:** set a timer to 45 minutes and design it yourself. The task in one sentence: *"Design a service that turns a long web address into a short one, and sends everybody who opens the short one to the long one."*

## What you'll learn

- Generate short, unique codes in three ways (**counter ranges, hashing, random codes**), and calculate how often they collide.
- Decide how many **base62** characters a code needs.
- Choose between the redirects **301** and **302**, and explain what the choice does to click counts.
- Serve a read-heavy workload from a cache, including viral links, unknown codes and links that were created a second ago.
- Count a billion clicks per day without slowing down a single redirect.
- Handle custom aliases, expiry and abuse, which many candidates forget.

## Big picture

A cloakroom takes your heavy coat and gives you a small numbered ticket. The ticket is easy to carry, and it has no meaning on its own: only the cloakroom's list says that ticket 8412 belongs to the coat on hook 17. A **URL shortener** does the same with web addresses. It stores a long address under a short **code** and gives you `https://sho.example/8V3Qx1Z`. When somebody opens this short link, the service looks up the code and answers with a **redirect**: an HTTP response that says "go to this address instead".

This is a favourite first interview question: the functions fit into two sentences, so there is time to go deep. What makes the system special:

| Property | Consequence for the design |
|---|---|
| Reads outnumber writes by about 100 to 1 | the redirect path gets all the attention; caching works very well |
| A link almost never changes after its creation | cached copies rarely become stale |
| The only frequent question is "what is behind this code?" | one key, one value: a simple data model |
| A link is printed on paper and lives for years | a code must never change its meaning, and the service must not disappear |
| Everybody can hide any address behind it | spammers and fraudsters will use it too |

The fourth row is not theory. Google announced that all links of its closed shortener goo.gl would stop working in August 2025, and weeks before the date it decided to [keep the links that were still in use](https://blog.google/technology/developers/googl-link-shortening-update/).

## 1. Requirements

**Questions you would ask first,** with the answers we assume:

| Question | Answer |
|---|---|
| How many new links and how many clicks per day? | 10 million new links, 1 billion clicks |
| How long must a link live? | 5 years by default; the owner may choose an earlier end |
| How fresh must the statistics be? | a delay of a few minutes is fine |
| Are links secret? | no; everybody who has the link may open it |

**Functional requirements**

1. Create a short link for a long URL, optionally with a **custom alias** (`/spring-sale`) and an expiry date.
2. Redirect a short link to its destination.
3. Show the owner the clicks per hour, by country and by device type.
4. Let the owner change the destination, or switch the link off.

**Non-functional requirements**

- **Latency:** a redirect takes less than 50 ms at p99, measured at our servers.
- **Availability:** 99.99 % for redirects (about 53 minutes of downtime per year), 99.9 % for creating links. A failed creation annoys one user; failed redirects break every poster and every mail.
- **Durability:** a confirmed link is never lost, and a code never points to another person's destination.
- **Takedown:** a link reported as fraud stops working within one minute.

**Out of scope:** accounts, billing, web pages, QR-code images.

## 2. Estimates

For estimates we use 1 day ≈ 10⁵ seconds, peak = 3 × average, and decimal units (1 KB = 1,000 bytes). The [estimation lesson](../01-fundamentals/01_estimation_and_latency_numbers.md) explains why.

| Quantity | Calculation | Result |
|---|---|---|
| new links per second | 10 M ÷ 10⁵ | 100 on average, **300 at peak** |
| redirects per second | 1 B ÷ 10⁵ | 10,000 on average, **30,000 at peak** |
| links after 5 years | 10 M × 365 × 5 | **18.25 billion** |
| storage for links | 18.25 B × 500 bytes | **9.1 TB**, or 27 TB with three copies |
| click records | 1 B × 100 bytes | **100 GB per day**, 36.5 TB per year |
| bandwidth for redirects | 30,000 × 500 bytes | 15 MB/s, about 120 Mbit/s |
| memory for hot links | 20 M links × 500 bytes | **10 GB** |

The 500 bytes per link are an assumption: mostly the long URL, plus the owner, dates and database overhead. A reality check: in July 2023 an engineer of Bitly [described a typical day](https://cloud.google.com/blog/products/databases/bitly-migrates-link-data-from-mysql-to-bigtable-for-scalability) as about 360 million clicks and scans and 6 to 7 million new links, with about 40 billion active links in 26 TB (before replication), so 650 bytes per link. Our order of magnitude is right.

**What the numbers decide**

- **Writes are easy.** 300 inserts per second fit on one ordinary database node, which handles a few thousand.
- **Reads need a cache or several nodes.** 30,000 lookups per second are about three times what one relational node serves (about 10,000 simple indexed reads per second).
- **Storage decides the kind of database.** The load would tempt us to use one server with replicas. But 9 TB on one server makes every backup, restore and upgrade slow, and it keeps growing. We want data that is partitioned from the start.
- **Click records are the biggest data set by far.** They must not live in the same database as the links.

## 3. API

```text
POST  https://api.sho.example/v1/links
      Idempotency-Key: 5f0c…
      { "url": "https://shop.example/sale?ref=poster",
        "alias": "spring-sale",                (optional)
        "expires_at": "2027-06-30T00:00:00Z" } (optional)
      → 201 { "code": "spring-sale", "short_url": "https://sho.example/spring-sale" }
      → 409 alias is taken    → 422 URL not allowed    → 429 too many requests

GET   https://sho.example/{code}
      → 302 Location: https://shop.example/sale?ref=poster
      → 404 unknown code      → 410 expired or switched off

PATCH https://api.sho.example/v1/links/{code}      { "url": …, "status": "disabled" }
GET   https://api.sho.example/v1/links/{code}/stats?from=…&to=…&by=hour
```

Three details:

- **Two host names.** The API and the website live on their own host, the short domain serves *only* codes. So no alias can ever hide one of our own pages.
- **The idempotency key** lets a client repeat a `POST` after a lost answer without creating a second link. [Lesson 10](../01-fundamentals/10_api_design.md) explains the mechanism.
- **404 or 410?** `410 Gone` says that the link did exist and will not come back.

## 4. Data model

List the access patterns first, then choose keys:

| Access pattern | How often | Served by |
|---|---|---|
| find the destination of a code | 30,000/s at peak | `links`, by primary key |
| create a link if the code is free | 300/s | `links`, conditional insert |
| list my newest links | rarely | `links_by_owner`, by owner and date |
| clicks per hour of one link | rarely | `clicks_hourly`, by code and hour |

```mermaid
erDiagram
    LINKS ||--o{ CLICKS_HOURLY : "is counted in"
    LINKS ||--|| LINKS_BY_OWNER : "is listed in"
    LINKS {
        string code PK
        string long_url
        string owner_id
        string status
        datetime created_at
        datetime expires_at
    }
    LINKS_BY_OWNER {
        string owner_id PK
        datetime created_at PK
        string code PK
    }
    CLICKS_HOURLY {
        string code PK
        datetime hour PK
        string country PK
        string device PK
        int clicks
    }
```

*Reading the diagram:* `LINKS` has one row per code and answers the redirect with a single key lookup. `LINKS_BY_OWNER` is a second copy of a few columns, sorted for "my newest links". Several `PK` lines form one combined key. `CLICKS_HOURLY` holds counts, not single clicks.

**Which database for the links?** Every frequent query uses the primary key, there are no joins, and the data grows to many terabytes. That is the home ground of a partitioned **key–value store** (for example DynamoDB, Cassandra or Bigtable): it spreads the rows over nodes by their key, and you add nodes when the data grows. It must support one special operation: *insert only if the key does not exist yet* (all three can do it). A sharded relational database works as well, but then moving shards is your job; Bitly gave this reason for leaving its manually sharded MySQL setup. Accounts stay in a small relational database. The [databases lesson](../01-fundamentals/06_databases_in_system_design.md) discusses such splits.

## 5. High-level design

```mermaid
flowchart TD
    V["Visitors"] -->|"GET code"| R["Redirect service<br/>behind a load balancer"]
    O["Link owners"] -->|"create, edit, stats"| A["Link API<br/>behind a load balancer"]
    R --> C[("Cache<br/>hot links")]
    R -->|"on a miss"| S[("Link store<br/>key-value")]
    R -. "click events" .-> Q["Event log"]
    A --> S
    A --> B["URL checker<br/>known bad sites"]
    Q --> G["Aggregator"]
    Q --> X[("Object storage<br/>raw events")]
    G --> H[("Hourly counts")]
```

*Reading the diagram:* solid arrows are part of a request, the dashed arrow happens after the visitor has already received the answer. The **redirect service** is small, does one thing and must always work; the **link API** contains everything else (it also reads the hourly counts when an owner asks for statistics). A bad release of the API cannot take the redirects down.

**Write path (create a link)**

```mermaid
sequenceDiagram
    participant U as Owner
    participant A as Link API
    participant B as URL checker
    participant S as Link store
    participant C as Cache
    U->>A: POST /v1/links with a long URL
    A->>B: is this address known as bad?
    B-->>A: no
    A->>A: pick a random code, 7 characters
    A->>S: insert row if the code is free
    alt code is free
        S-->>A: inserted
        A->>C: store code and destination
        A-->>U: 201 with the short URL
    else code is taken
        S-->>A: exists already
        A->>A: pick another code and try again
    end
```

**Read path (open a link)**

1. The visitor's browser sends `GET /8V3Qx1Z`. The load balancer passes it to any redirect server.
2. The server looks in its own memory, then in the shared cache, then in the link store. It stops at the first hit.
3. It checks `status` and `expires_at`, and answers `302`, `404` or `410`.
4. It puts a small click event into a buffer in memory. A background thread sends the buffer to the event log.

**How many servers?** With about 1,000 requests per second for one app server doing ordinary business logic, 30,000 redirects need 30 servers. We run 45, spread over three **availability zones** (separate data centres of one region), so that 30 remain when a zone fails. A redirect is lighter than ordinary business logic, so a load test will probably allow fewer.

## 6. Deep dives

### 6.1 Short codes that are unique

**How long must a code be?** With the 62 characters `0–9`, `A–Z` and `a–z`, a code of length *n* has 62ⁿ possible values:

| Length | Possible codes | Is it enough for 18.25 billion links? |
|---|---|---|
| 5 | 916 million | no |
| 6 | 56.8 billion | yes, but 32 % of all codes would be in use |
| **7** | **3.52 trillion** | **yes, 0.52 % in use** |
| 8 | 218 trillion | yes, 0.008 % in use |

Seven characters it is.

**Base62 by hand.** A code can simply be a number written with 62 digits instead of 10. Divide by 62 again and again and collect the remainders. With `0–9` = 0–9, `A–Z` = 10–35 and `a–z` = 36–61, the number 2,026,000 becomes:

```text
2,026,000 ÷ 62 = 32,677  remainder 26  → Q
   32,677 ÷ 62 =    527  remainder  3  → 3
      527 ÷ 62 =      8  remainder 31  → V
        8 ÷ 62 =      0  remainder  8  → 8        read upwards: 8V3Q
```

Check: 8 × 62³ + 31 × 62² + 3 × 62 + 26 = 1,906,624 + 119,164 + 186 + 26 = 2,026,000. This is only a way of *writing* a number. The real question is who hands out the numbers.

**Option A: a counter with ranges.** One central counter gives 1, 2, 3 …, and no number appears twice. To avoid asking it for every link, each API server leases a whole range:

```mermaid
sequenceDiagram
    participant A as API server A
    participant B as API server B
    participant K as Range counter
    A->>K: next range, please
    K-->>A: 57,000,000,000 to 57,000,999,999
    B->>K: next range, please
    K-->>B: 57,001,000,000 to 57,001,999,999
    Note over A: hands out its numbers from memory
    Note over B: crashes and loses its range, no problem
```

Numbers above 62⁶ (56.8 billion) have seven characters, so we start there. With one million numbers per range, 10 million links per day need only about 10 leases per day. If a server crashes, the rest of its range is lost. That does not matter: we have 3.52 trillion numbers. ([Lesson 19](../01-fundamentals/19_unique_ids_and_clocks.md) compares counters with other ways to create IDs.) The weakness: consecutive numbers give consecutive codes (1,000,000 → `4C92`, 1,000,001 → `4C93`), so anybody can walk through all links. The fix is a reversible, keyed shuffle of the number (*format-preserving encryption*) before the base62 step. (In 2010 Flickr described a simple relative of this idea: two [ticket servers](https://code.flickr.net/2010/02/08/ticket-servers-distributed-unique-primary-keys-on-the-cheap/), one for odd and one for even numbers, so that one may fail.)

**Option B: hash the URL.** Calculate SHA-256 of the long URL and keep the first 7 base62 characters. The same URL always gives the same code, which sounds elegant, but there are two problems. Different URLs can get the same code (a **collision**), because we cut a long hash to 7 characters; you must check, and hash again with an added number. And two customers who shorten the same page usually want *two* links, each with its own statistics and expiry date.

**Option C: random codes.** Pick 7 characters with a cryptographically secure random generator and try to insert the row:

```python
import secrets
import string

ALPHABET = string.digits + string.ascii_uppercase + string.ascii_lowercase

def new_code(length=7):
    return "".join(secrets.choice(ALPHABET) for _ in range(length))
```

How often is a random code already taken? The chance is simply the share in use: 0.03 % with 1 billion links, and 0.52 % after five years with 18.25 billion. Then about 52,000 of the 10 million daily inserts need a second attempt, which is cheap. But you must check: the chance that *any* two of all codes are equal (the **birthday problem**) reaches 50 % after only 2.2 million random codes.

The check must be **atomic**: between "does it exist?" and "insert", another server could take the code. Let the database decide in one step:

```sql
INSERT INTO links (code, long_url, owner_id) VALUES ('8V3Qx1Z', 'https://…', 'u-77')
ON CONFLICT (code) DO NOTHING;      -- 1 row inserted: it is yours; 0 rows: taken, try again
```

**Custom aliases** need this conditional insert anyway: two users may ask for `/spring-sale` at the same moment, and exactly one may win. Aliases live in the same table as generated codes. An alias must have 8 to 30 characters, so it can never collide with a generated code, and a list of offensive words is refused.

| | Counter ranges | Hash of the URL | Random code |
|---|---|---|---|
| collisions | none | must be checked | must be checked |
| can codes be guessed one by one? | yes, unless shuffled | no | no |
| works if regions create links independently | yes, one range per region | only with a global check | only with a global check |

**Decision:** random codes with a conditional insert. We get uniqueness without another component. **I would switch to counter ranges** if several regions had to create links independently of each other, because then a global uniqueness check costs a round trip between continents (about 150 ms).

### 6.2 301 or 302, and how to count clicks

HTTP offers two classic redirects, defined in [RFC 9110](https://www.rfc-editor.org/rfc/rfc9110.html#name-301-moved-permanently):

| | `301 Moved Permanently` | `302 Found` |
|---|---|---|
| meaning | the resource has a new address, use that one from now on | go there this time, but keep using the old address |
| caching without a `Cache-Control` header | a browser may store it and skip us next time | not stored, unless a header allows it |
| repeated click by the same visitor | may never reach our servers | reaches us every time |
| change the destination, or switch off a bad link | visitors with a stored copy keep going to the old page | works at once |
| search engines | Google [takes it as a sign](https://developers.google.com/search/docs/crawling-indexing/301-redirects) that the destination is the main address | no such sign |

**Decision:** `302`, together with `Cache-Control: private, no-store`, so that no browser or proxy keeps the answer. We promised statistics, editable destinations and takedown within a minute, and a stored `301` breaks all three. The price is that every click costs us a request. A shortener without statistics and with fixed destinations could use `301` and save a part of the traffic. (`307` and `308` are stricter siblings that keep the request method. Short links are opened with `GET`, so it makes no difference here.)

**Counting.** The obvious solution, `UPDATE links SET clicks = clicks + 1`, turns every read into a write: 30,000 per second at peak, and with a viral link they all fight for the *same row*. Instead, we separate the click from the counting, as the dashed arrow in the high-level design shows:

- The redirect server only adds an event (event ID, code, time, country, device type) to a list in memory. The visitor does not wait for it.
- Once per second the list goes to a durable **event log** such as Kafka ([lesson 09](../01-fundamentals/09_message_queues_and_streaming.md)).
- An aggregator adds up the events and writes one number per link, hour, country and device type. If 5 million different links are clicked in an hour, that is about 1,400 rows per second (more when split by country) instead of 10,000 updates, and no row is hot.
- The raw events stay in cheap object storage for 90 days (9 TB), so that counts can be recalculated after a bug.

**What do we lose?** If a redirect server crashes, up to one second of its events is gone: about 670 clicks at peak (30,000 ÷ 45). If the log is unreachable for longer than the buffer can hold, more events are lost, but the redirects keep working. That is right for marketing statistics, and wrong if customers pay per click (exercise 3). If the log delivers an event twice after a retry, the event ID lets the aggregator ignore the copy.

*Unique visitors* cannot be added up like clicks. A **HyperLogLog** estimates how many different values it has seen, with [at most 12 KB per counter](https://redis.io/docs/latest/develop/data-types/probabilistic/hyperloglogs/) in Redis and a standard error of 0.81 %.

### 6.3 A cache that serves almost everything

We use [cache-aside](../01-fundamentals/04_caching.md): look in the cache; on a miss, read the store and fill the cache. Suppose that the 20 million hottest links, 10 GB, give a hit ratio of 90 %. Then the store sees 3,000 reads per second at peak; with 95 % it sees 1,500. One cache node (about 100,000 simple operations per second) could do it alone; a replica gives availability.

The interesting part is the special cases:

- **A viral link.** One link in a famous post gets 20,000 clicks per second, all of them for one cache key on one node. Each redirect server therefore keeps the few thousand hottest links in its own memory for **10 seconds**. Now the shared cache sees at most one request per server every 10 seconds for this link: 4.5 per second for 45 servers.
- **Unknown codes.** Scanners try random codes, and each one would reach the store. So we cache the *negative* answer ("does not exist") too, for 30 seconds.
- **A brand-new link.** The owner creates a link and clicks it one second later. Two things could answer "404" now: a copy of the store that has not received the row yet, and a negative entry from the previous point. So the API writes the new link into the shared cache, which replaces a negative entry. The redirect service repeats a failed lookup as a **strongly consistent read** (one that sees every confirmed write) before it says 404, and never keeps a negative answer in its own memory. And it fills the shared cache only if the key is still empty (`SET … NX`), so it cannot overwrite the fresh link.
- **Changes and takedowns.** The API updates the store and then *overwrites* the entry in the shared cache. The usual advice is to delete it, but here this leaves a gap: a slow redirect server that read the old row a moment earlier could put it back, and it would stay for the entry's whole lifetime (one hour). With "fill only if empty" it cannot. The copies in the servers' memory disappear after at most 10 seconds. After a takedown the API opens the link as a test, and repeats the step if it still redirects.

### 6.4 Expiry and abuse

**Expiry.** Check `expires_at` *on every read* and answer `410`. Deleting the row is a separate, slow clean-up job. Do not rely on the automatic deletion of a database for correctness: DynamoDB, for example, removes expired items only [within a few days](https://docs.aws.amazon.com/amazondynamodb/latest/developerguide/TTL.html). And **never give an expired code to somebody else**. The old link is still printed on a poster, and the new owner could be a fraudster. Keep a small marker ("used, gone") instead of the full row. Codes are not scarce.

**Abuse** decides whether such a company survives. If criminals hide phishing pages behind your domain, mail providers and browsers will block the *whole* domain, and with it every honest link.

- **At creation:** accept only `http` and `https` addresses; refuse your own domain and other shorteners (no chains, no loops); ask a list of known bad sites. Google's Web Risk is one such service; its free sibling, Safe Browsing, [is for non-commercial use only](https://developers.google.com/safe-browsing/reference/Appropriate.Usage).
- **After creation:** check again regularly, because the page behind an address can change. Accept reports, and switch a link off with one click.
- **Limits:** a new account may create, for example, 50 links per day ([lesson 11](../01-fundamentals/11_rate_limiting.md)). Free users get another short domain than paying customers, so that damage to its reputation stays there.
- **Guessing.** Random codes cannot be counted through, but 0.52 % in use also means that one random guess in about 190 finds a real link. In 2016 two researchers [scanned the 5- and 6-character codes of real shorteners](https://arxiv.org/abs/1604.02734) and found private cloud folders and map routes. So slow down clients that produce many 404s, and tell users that a short link is *not* a password. Private content needs a login behind the link, or a token of 22 base62 characters (128 random bits).

## 7. Failure modes and operations

| What breaks | What users see | What we do |
|---|---|---|
| one redirect server | nothing | the load balancer's health check removes it |
| the shared cache | slower redirects | its replica takes over; else read the store directly, see below |
| the link store, some nodes | nothing: three copies of each row | the store repairs itself; replace the node |
| the link store completely | hot links work, others return an error | keep serving the cached entries and extend their lifetime; wake the on-call engineer |
| the event log | redirects work, statistics are late | buffer a limited amount, then drop events and count them |
| the URL checker | creating links fails or waits | accept the link, but show a warning page until it has been checked |

**Can the store survive without the cache?** Then it gets the full 30,000 reads per second. If one node holds 2 TB, the first year's data (5.5 TB with copies) needs three nodes. With about 10,000 simple reads each, they would be *exactly* at their limit. After five years the store has 14 nodes and it is no problem. So we start with five nodes instead of three.

**What to watch:** the redirect rate by status code (a jump of 404s means a scanner, or a bug in creation), p50 and p99 latency, the hit ratio of both cache levels, the number of insert retries, the age of the newest hourly count, and reported links per day. An artificial client creates a link and opens it once a minute, from outside: this one test covers most of the system. The [observability lesson](../01-fundamentals/13_observability.md) turns such signals into alerts.

## 8. Trade-offs

| Decision | Alternative | Why | When I would switch |
|---|---|---|---|
| random codes, conditional insert | counter ranges, shuffled | no extra component; aliases need the condition anyway | several regions create links independently |
| 7 characters | 6 or 8 | 0.52 % in use after 5 years: few retries, no recycling | 8 characters when more than a few percent are in use |
| `302`, no caching in the browser | `301` | statistics, edits and takedown work | no statistics, destinations never change |
| partitioned key–value store | relational database with replicas | terabytes of rows, only key lookups | below about 1 TB, a relational database is simpler |
| click events through a log | a counter in the link's row | redirects stay fast; no hot row | below a few hundred clicks per second, the counter is fine |
| may lose a second of clicks | write each click durably before the redirect | latency and availability come first | customers pay per click |

## Visualize it

This is how the system grows. Start with the first box, and be able to name the reason for each next step:

```mermaid
flowchart TD
    S1["Stage 1: one relational database<br/>two app servers<br/>a few hundred clicks/s"]
    S2["Stage 2: add a cache and an event log<br/>a few thousand clicks/s"]
    S3["Stage 3: partitioned key-value store<br/>45 redirect servers<br/>30,000 clicks/s, 9 TB"]
    S4["Stage 4: redirects in several regions<br/>creation stays in one home region"]
    S1 -->|"counters fight for rows"| S2
    S2 -->|"backups take hours"| S3
    S3 -->|"visitors on other continents wait 150 ms"| S4
```

*Reading the diagram:* the label on each arrow is the pain that justifies the next stage. In an interview, design stage 3, because it matches the numbers, and mention stage 1 as the version for a small start-up. Exercise 4 is about stage 4.

## Common mistakes

- **Spending 20 minutes on base62.** It is a way to write numbers. → One minute for the conversion, then talk about who guarantees uniqueness.
- **"Hashes don't collide."** A full SHA-256 practically never does, but the first 7 characters do. → Say how you detect it and what you do then.
- **Checking first, inserting second.** Two servers can both see "free". → Use a unique key and a conditional insert.
- **Choosing 301 because "the link is permanent".** Then you lose repeated clicks, and you cannot take back a bad link. → Derive the code from the requirements.
- **Counting clicks inside the redirect.** It makes the most frequent request slow and creates a hot row. → Send an event and aggregate later.
- **No word about abuse.** An unchecked redirect service gets its domain blocked. → One minute on checks, limits and takedown.
- **Treating short links as secret.** Short means guessable. → Use long random tokens or a login.

## Interview corner

**Q1. Traffic grows 100-fold. What breaks first?**

<details><summary>Answer</summary>

At peak we get 3 million redirects and 30,000 new links per second.

- **Redirects:** the servers are stateless, but 3 million requests per second should not travel to one region. I would answer them in many locations, each with a copy of the hot links.
- **Inserts:** too many for one node, but the store is partitioned by code, and random codes spread evenly.
- **Code length:** after five years 1.8 trillion links would use about 52 % of all 7-character codes, so every second insert would need a retry. New links get 8 characters; old ones stay valid.
- **Click data:** 10 TB per day. Keep raw events for days, not months, or keep only a sample.
</details>

**Q2. Should the same long URL always give the same short link?**

<details><summary>Answer</summary>

Usually not. Two owners want separate statistics and expiry dates, and even one owner may want different links for a poster and a newsletter. If the product wants it, do it per owner: an index on `(owner_id, hash of the URL)`, and compare the full URL after a hit.
</details>

**Q3. The p99 latency of redirects has doubled, but the median has not changed. Where do you look?**

<details><summary>Answer</summary>

The median is a cache hit, so the cache path is healthy. The slowest 1 % are probably misses that go to the store. I would check the hit ratio (did it fall because of a scanner or a restarted cache node?), then the latency of each store node (one slow node, one hot partition?), then waits for a database connection in the redirect service. Latency metrics split by "hit in memory, hit in cache, miss" make this a one-minute question.
</details>

**Q4. How do you take a fraudulent link down worldwide within seconds?**

<details><summary>Answer</summary>

The status in the store is the truth, and then the copies must go. The entry in the shared cache is overwritten in every region. For the copies in server memory there are two ways: a short lifetime (10 seconds in our design), or a broadcast channel on which every server hears "drop this code". The lifetime is the guarantee; a server can miss a broadcast. It works only because we send `302` with `no-store`: nothing is stored in browsers.
</details>

**Q5. Would you put a CDN in front?**

<details><summary>Answer</summary>

Not as an ordinary cache: a CDN that answers alone hides clicks from us. But it can end the TLS connection close to the visitor and absorb attacks. Or it can run the redirect logic itself at the edge, with a copy of the hot links, and send the click events from there. That is attractive for a worldwide audience; the price is that takedowns must reach every location ([lesson 05](../01-fundamentals/05_cdn_and_edge.md)).
</details>

**Q6. Your key–value store has no conditional insert. What now?**

<details><summary>Answer</summary>

Then uniqueness must come from the way the codes are made: counter ranges, where each number is handed out once. The range counter needs an atomic operation, but only ten times a day, so one small relational table is enough. Custom aliases still need a real check; I would keep them in the same relational database with a unique key, because they are rare.
</details>

## Exercises

### Exercise 1 — how long must a code be? (easy)

A company stores 50 million short links to delivery notes. A single random guess should find an existing link with a probability below one in a million. How many base62 characters are needed? How large is the chance with 7 characters?

<details><summary>Solution</summary>

The chance of a hit is `stored links ÷ possible codes`. For one in a million we need at least 50 M × 1 M = 5 × 10¹³ possible codes.

- 7 characters: 3.52 × 10¹² codes, so one guess in about **70,000** hits. Not enough.
- 8 characters: 2.18 × 10¹⁴ codes, one in about **4.4 million**. Enough.

This is only a hurdle: a botnet with 1,000 guesses per second still finds a link about every 73 minutes. Delivery notes contain addresses, so the page needs a second check (for example the postcode) or a much longer token.
</details>

### Exercise 2 — how big should a range be? (medium)

You use counter ranges with 40 API servers. At peak they create 300 links per second together. Each server restarts once a day and then forgets the rest of its range. Compare ranges of 1,000 and of 1,000,000 numbers: how long can a server work if the range counter is down, and how many numbers are wasted?

<details><summary>Solution</summary>

One server creates 300 ÷ 40 = 7.5 links per second at peak.

| Range size | A full range lasts | Wasted per day, at most |
|---|---|---|
| 1,000 | 1,000 ÷ 7.5 = **133 s** | 40 × 1,000 = 40,000 |
| 1,000,000 | 133,333 s = **37 hours** | 40 × 1,000,000 = 40 million |

With large ranges the counter may be down for a day and nobody notices. The waste is harmless: 10 million used and 40 million wasted numbers per day would empty the 7-character space only after 3.52 × 10¹² ÷ 50 M ≈ 70,000 days, about 193 years. Fetch the *next* range when half of the current one is used, so that even a server at the end of its range survives an outage.
</details>

### Exercise 3 — customers pay per click (medium)

A new product charges advertisers 2 cents per click. Now a lost second of events is lost money, and a click counted twice is a complaint. Change the design.

<details><summary>Solution</summary>

- **Do not lose clicks:** the redirect server writes the event to the log and waits for the confirmation *before* it answers. That adds a few milliseconds, which the 50 ms budget allows. Do it only for paid links, and leave all others as they are.
- **Decide what happens if the log is down.** Either the visitor gets an error (no click is lost), or we redirect and write the event to the server's local disk, to be sent later. The second loses clicks only if the disk dies too. The business owner decides, not the engineer.
- **Do not count twice:** each event has an ID made by the redirect server. The aggregator stores the counts and its position in the log in *one* transaction, so after a restart it continues exactly there, and it ignores IDs it has already seen.
- **Do not count nonsense** such as bots or repeated clicks within seconds. Keep the raw events as evidence and apply these rules in a later step that can be repeated.
- **Check:** compare the number of redirects in the load balancer's log with the billed clicks every day.
</details>

### Exercise 4 — three regions (hard)

The service now has visitors in Europe, America and Asia. A visitor in Asia waits about 150 ms only for the round trip to Europe. Redirects should be fast everywhere, and the redirect must keep working if one region fails completely. Draw the design, and say what happens to creation, to a link clicked one second after its creation, and to takedowns.

<details><summary>Solution</summary>

**Redirects:** a full redirect stack (load balancer, servers, cache, a copy of the link store) in each region. DNS or anycast sends each visitor to the nearest healthy region.

**Creation:** one **home region** does the inserts, so the uniqueness check stays local. Owners in Asia wait 150 ms or a little more for a creation, which is acceptable. If the home region fails, another region is promoted. Until then no links can be created, while the redirects continue.

**A new link:** the row needs a moment to reach the other regions, usually less than a second. If a region does not find a code, it asks the home region before it says 404, and it stores the negative answer for a short time only. If the home region is down, it answers with a temporary error (`503`), not with `404`.

**Takedown:** the change is replicated like any row, and a small consumer in each region updates the local cache when it arrives. Measure the delay end to end with a test link.

**The alternative** is creation in all regions: then give each region its own counter ranges, or its own first character, so that generated codes cannot collide. Aliases would still need one common place. I would start with the home region, because it is simpler and meets the requirements.
</details>

## Recap

- The estimates shape the design: 300 creations and 30,000 redirects per second, 9 TB of links, and 100 GB of click records per day.
- Seven base62 characters give 3.52 trillion codes. Random codes with an **atomic conditional insert** are simple; counter ranges avoid the check and suit several regions.
- `302` keeps statistics, edits and takedowns possible; `301` gives this up for less traffic.
- Clicks travel through an event log and are added up later. The redirect never waits for statistics.
- Cache hot links, protect against viral links with a short copy in memory, cache "not found" briefly, and think about the link that is one second old.
- Never reuse a code, and plan for abuse from the first day.

## Go deeper

- [From MySQL to NoSQL: Bitly's big move to Bigtable](https://cloud.google.com/blog/products/databases/bitly-migrates-link-data-from-mysql-to-bigtable-for-scalability) — how a real shortener moved 40 billion links to a key–value store in six days, with double writes and a gradual switch.
- [Bitly: lessons learned building a distributed system that handles 6 billion clicks a month](https://highscalability.com/bitly-lessons-learned-building-a-distributed-system-that-han/) — an older talk summary (2014) about queues, analytics and operations.
- [Hello Interview — design a URL shortener](https://www.hellointerview.com/learn/system-design/problem-breakdowns/bitly) — the same question with notes on what is expected at each level; compare it with your own attempt.
- [System Design Primer — design Pastebin or Bit.ly](https://github.com/donnemartin/system-design-primer/blob/master/solutions/system_design/pastebin/README.md) — a compact second solution with other choices, for example hashing.
- [Gone in Six Characters: Short URLs Considered Harmful for Cloud Services](https://arxiv.org/abs/1604.02734) — why short codes are public, shown with real scans.
- [RFC 9110 — HTTP semantics, redirection status codes](https://www.rfc-editor.org/rfc/rfc9110.html#name-redirection-3xx) — the exact meaning of 301, 302, 307 and 308.

**Next:** [lesson 02 — Rate limiter service](02_rate_limiter_service.md).
