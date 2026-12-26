# CDN and edge — serving users from around the corner, and deciding what may live there

**10 · System design › Fundamentals · Lesson 05** · ~75 min · Level: Core · Prerequisites: [lesson 04 — Caching](04_caching.md), [HTTP](../../02-core-cs/03-networking/05_http.md) (section 6, caching headers), [Networking in the cloud](../../02-core-cs/03-networking/10_networking_in_the_cloud.md) (section 3, CDNs) · updated: 2026-12-26

> **Assignment:** [SD-05 · Shipping a game update to five million players](../03-assignments/SD-05_cdn_and_edge.md).

## What you'll learn

- Say in numbers what a CDN buys you: **latency**, **offload** and **protection**, and which of the three your system needs.
- Choose between a **pull** and a **push** CDN.
- Design a **cache key**, and see how a careless one ruins the hit ratio or leaks private pages.
- Combine **TTLs, versioned file names and purging** so that a deploy is safe.
- Estimate the hit ratio at an edge, and decide when an **origin shield** is worth it.
- Handle **dynamic** content, **video** and **private files** at the edge.
- Recognise when a CDN does **not** help, and what happens when the CDN itself fails.

## Big picture

A publisher prints a magazine in one city. Posting each copy from there would be slow, and the local post office would drown. So the publisher sends one parcel to a kiosk in each town, and readers walk to their kiosk. Only for a rare back issue must the kiosk phone the printing house.

A **content delivery network** (CDN) is that chain of kiosks. The **edge** is the kiosk: a cache server in a city near the user (a *point of presence*, or PoP). The **origin** is the printing house: your own servers or your object storage. The networking lesson showed how a request finds its nearest edge (DNS or anycast) and how HTTP headers control caches. This lesson is about the design decisions: what do you put there, under which key, for how long, and what does it cost?

**Running example.** *Wayfarer* is a travel magazine with many photos. All its servers are in Virginia; its readers are everywhere.

| Assumption | Value |
|---|---|
| Page views | 10 million per day → 100 per second on average, 300 per second at peak (3 × average) |
| One page view | 25 requests, 2.5 MB: one 50 KB HTML page, 4 script and style files (450 KB together), 20 photos of 100 KB |
| Requests | 2,500 per second on average, **7,500 per second** at peak |
| Bandwidth | 2 Gbit/s on average, **6 Gbit/s** at peak |
| Volume | 25 TB per day, 750 TB per month |

(We use 1 day ≈ 10⁵ seconds and decimal units, 1 KB = 1,000 bytes, as in [lesson 01](01_estimation_and_latency_numbers.md) — estimation and latency numbers.)

With a CDN, most of that never arrives in Virginia:

```mermaid
flowchart LR
    U1["Readers in Sydney"] --> E1["Edge Sydney"]
    U2["Readers in Paris"] --> E2["Edge Paris"]
    U3["Readers in Boston"] --> E3["Edge Boston"]
    E1 -->|"misses only"| S["Shield cache<br/>near the origin"]
    E2 -->|"misses only"| S
    E3 -->|"misses only"| S
    S -->|"few requests"| O["Origin in Virginia<br/>app servers and<br/>object storage"]
```

| Hit ratio at the CDN | Origin bandwidth at peak | Origin requests at peak |
|---|---|---|
| 0 % (no CDN) | 6,000 Mbit/s | 7,500/s |
| 90 % | 600 Mbit/s | 750/s |
| 95 % | 300 Mbit/s | 375/s |
| 99 % | 60 Mbit/s | 75/s |

Two hit ratios exist. The **request hit ratio** counts requests and tells you about load on servers. The **byte hit ratio** counts bytes and tells you about bandwidth and money. A site with many tiny API calls and a few huge videos can be poor at the first and excellent at the second. The table assumes that they are equal.

## 1. What a CDN buys you

**Latency.** Say a round trip between continents takes 150 ms, and one to a nearby edge 10 ms. A new HTTPS connection needs three round trips before the first byte arrives: one for TCP, one for TLS 1.3, one for the request itself (HTTP/3 merges the first two). Assume the origin needs 50 ms to build the page.

| Path (new connection, far-away reader) | Arithmetic | First byte after |
|---|---|---|
| No CDN | 3 × 150 + 50 | **500 ms** |
| CDN, cache **hit** | 3 × 10 | **30 ms** |
| CDN, content **not cacheable** | 3 × 10 + 150 + 50 | **230 ms** |

**What just happened:** the last row surprises many people. Even when nothing is cached, the reader wins 270 ms. The two handshakes run against the nearby edge, and the edge reuses a connection to Virginia that is already open. So a CDN speeds up login pages and API calls too.

**Offload.** The origin serves 375 requests per second instead of 7,500. You buy fewer servers, and a sudden front-page story is absorbed by machines that you don't own.

**Protection.** The edge has far more bandwidth than you do. It can absorb a flood of junk traffic (a DDoS attack), filter bad requests (a *web application firewall*), and serve a stale copy while your origin is down.

## 2. Pull or push?

There are two ways to get a file to the edge.

- **Pull:** the edge fetches a file from the origin the first time a reader asks. You only change DNS and headers. The first reader in each region waits.
- **Push:** you copy files to the CDN's storage *before* anyone asks. You decide what is where, and you must also clean up.

| | **Pull** | **Push** |
|---|---|---|
| Who starts the copy | the first request | you (a deploy step or a nightly job) |
| First request | slow (a miss) | fast |
| Unpopular files | cost nothing: never copied | cost storage and transfer everywhere |
| Work for you | almost none | upload pipeline, retries, deletion |
| Origin must be up on a miss | yes | no |
| Best for | websites, APIs, long lists of small files | large files with **predictable** demand: films, game updates |

Netflix is the famous push example. Its own CDN, Open Connect, fills its servers inside internet providers during quiet hours, because Netflix can predict well what people will watch tomorrow ([Open Connect overview](https://openconnect.netflix.com/Open-Connect-Overview.pdf)).

**Decision.** Start with pull. Add a small push step (*cache warming*: request the important files yourself before a launch) for events that you know in advance. Build real push only when files are big, demand is predictable, and the first miss is expensive. Wayfarer uses pull.

## 3. The cache key: the decision that matters most

The edge stores answers in a big dictionary. The **cache key** is the lookup key. By default it is usually the host name, the path and the query string. Everything in the key splits the cache. Everything **outside** the key is assumed not to matter.

Both mistakes hurt:

- **Too much in the key** → many copies of the same thing, low hit ratio.
- **Too little in the key** → one reader gets an answer that was made for another.

```mermaid
flowchart TD
    Q["Does the response change<br/>with this input?"] -->|"no"| D["Leave it out of the key<br/>utm_source, session id"]
    Q -->|"yes"| N{"How many values<br/>can it take?"}
    N -->|"a few"| K["Normalise it, then add it<br/>language: en, fr, de"]
    N -->|"one per user"| P["Do not cache at the edge,<br/>or split the page"]
```

**A worked example.** One photo page gets 10 requests per hour at each edge, and the TTL is one hour. Section 5 shows that this gives a hit ratio of about 91 %. Now a developer adds language (5 values), device type (3) and compression (2) to the key. That is 5 × 3 × 2 = 30 variants. Each variant now sees one request every three hours, and the hit ratio drops to **25 %**. Nothing else changed.

Rules that work in practice:

1. **Drop marketing parameters** (`utm_source`, `fbclid`) from the key, and sort the remaining parameters. `?a=1&b=2` and `?b=2&a=1` are the same page.
2. **Normalise before you add.** `Accept-Language: fr-CH,fr;q=0.9` has thousands of spellings. A small edge function reduces it to `fr`.
3. **Never use the raw `User-Agent` or `Cookie` header** in the key. Nearly every user has a different value.
4. **Prefer separate URLs** (`/fr/guide/lisbon`) to header-based variants. They are easy to cache, purge and debug.
5. **If the answer depends on a header, that header must be in the key** (or in `Vary`), or the answer must not be cached.

Rule 5 is also a security rule. In **web cache poisoning**, an attacker finds a header that is *not* in the key but changes the page, and stores a harmful answer for everybody. In **web cache deception**, a victim is led to a URL such as `/account/x.css`: the origin returns the private account page, and the CDN caches it because the name looks like a static file. The defence: cache by an **explicit allow-list** of paths, and let the origin's `Cache-Control` win. (PortSwigger's pages in *Go deeper* have hands-on labs for both.)

## 4. TTLs, versioned names and purging

A new version of a file must replace the old one. There are three tools, in order of preference.

**1. Versioned names.** Put a hash of the content into the file name: `app.3f9a1c.js`. A changed file gets a new name, so the old copy is never wrong. Cache it for a year. This works for the 24 static files of a Wayfarer page.

**2. Short TTLs** for things whose URL must stay the same, such as the HTML page. Give browsers and the CDN different values, because **you can purge the CDN, but you cannot purge a browser**:

| Content | Header | Why |
|---|---|---|
| Hashed scripts, styles, photos | `Cache-Control: public, max-age=31536000, immutable` | the name changes when the content changes |
| Article HTML, for browsers | `Cache-Control: public, max-age=0` | browsers check every time |
| Article HTML, for the CDN | `CDN-Cache-Control: max-age=300, stale-while-revalidate=60` | the CDN keeps it 5 minutes, then refreshes in the background |
| Breaking-news JSON | `Cache-Control: public, max-age=0, s-maxage=1` | `s-maxage` is for shared caches only; see section 6 |
| Account page | `Cache-Control: private, no-store` | personal |

`CDN-Cache-Control` is the standard header for rules that only a CDN should follow ([RFC 9213](https://www.rfc-editor.org/rfc/rfc9213.html)). Why not simply `s-maxage=300, stale-while-revalidate=60`? Because the HTTP standard says that a shared cache must **not** serve a stale answer that carries `s-maxage`. A CDN that follows the rule ignores the second directive ([Cloudflare documents this](https://developers.cloudflare.com/cache/concepts/cache-control/)). Check how your CDN reads the headers before you rely on them.

**3. Purging** (also called invalidation): you tell the CDN to forget something. You can purge one URL, a prefix, or everything with a **tag**. Tags are the useful form: the origin labels each response, for example `article-812`, and one call removes the article page, its preview and the home page that lists it. Know the limits:

- Speed differs. Cloudflare reported a global median below 150 ms for tag, host and prefix purges ([Instant Purge, 2024](https://blog.cloudflare.com/instant-purge/)). Other CDNs may need seconds to minutes. A median is not a guarantee.
- **"Purge everything" is dangerous.** The hit ratio falls to zero, and Wayfarer's origin suddenly gets 7,500 requests per second instead of 375.

**The order of a deploy matters.** HTML names the hashed files. If the new HTML is out before the new files, readers get `404` errors, and the CDN may even cache them. If you delete the old files, readers with old HTML break.

```mermaid
sequenceDiagram
    participant D as Deploy job
    participant O as Origin storage
    participant C as CDN
    D->>O: 1. upload new files app.77b2.js (keep app.3f9a.js)
    D->>O: 2. publish new HTML that names app.77b2.js
    D->>C: 3. purge tag "html"
    Note over C: readers with old HTML still find app.3f9a.js
    D->>O: 4. days later, delete files no HTML uses any more
```

## 5. How often will the edge have it?

A CDN with 100 edges is **100 separate caches**. Each one must fetch its own copy. So the question is not "is this photo popular?" but "is it asked for again **at this edge** before its TTL ends?"

If requests for one object arrive at random at rate λ (per hour) at one edge, and the TTL is T hours, then every miss is followed by about λT hits. That gives a handy estimate:

```text
hit ratio at one edge ≈ λT / (1 + λT)
```

It assumes that the object is not evicted for lack of space. Now take 100 edges, a TTL of 1 hour, and requests spread evenly:

| Requests per hour, worldwide | Per edge | Edge hit ratio | Origin fetches per hour |
|---|---|---|---|
| 100,000 | 1,000 | 99.9 % | 100 |
| 1,000 | 10 | 90.9 % | 91 |
| 100 | 1 | 50 % | 50 |
| 10 | 0.1 | 9.1 % | 9 |

**What just happened:** popular objects are easy. The trouble is the **long tail**: old articles that a few people read per hour. For them, half or more of the requests travel to Virginia. Two cures:

- **A longer TTL.** With 24 hours instead of one, the "100 per hour" photo goes from 50 % to 96 %. Versioned names make this free.
- **An origin shield** (also *tiered cache*): one extra cache layer that all edges ask first. For the "100 per hour" photo, the 50 misses now meet in one place. The shield answers nearly all of them, and the origin sees about **1 fetch per hour** instead of 50.

A shield also performs **request coalescing**: if 40 edges miss at the same moment, it sends one request to the origin and shares the answer. ([Lesson 04](04_caching.md) calls the problem a stampede.) The price is one more hop on a miss and usually a fee per request. AWS itself advises against it for content that is rarely cacheable or simply passed through ([Origin Shield docs](https://docs.aws.amazon.com/AmazonCloudFront/latest/DeveloperGuide/origin-shield.html)).

One detail: a copy that comes from the shield is already some minutes old. The `Age` header says so, and the edge keeps it only for the *remaining* lifetime. So the TTLs of two layers don't add up.

## 6. Dynamic content and code at the edge

"Our pages are dynamic, so a CDN is useless" is wrong more often than right. Try these in order.

**Micro-caching.** The breaking-news list is requested 3,000 times per second at peak and changes every few minutes. Cache it for **one second**. With a shield, the origin builds it about once per second instead of 3,000 times, and nobody sees news that is more than about a second old.

**Split the page.** The article is the same for everyone. Only the corner with "Hello, Ana" is personal. Cache the page as a public *shell*, and let the browser fetch the small personal part from `/api/me` (`private, no-store`).

**Edge compute.** CDNs run small functions on each request, next to the cache:

```mermaid
flowchart LR
    R["Request"] --> F1["Edge function<br/>check token, clean the key,<br/>choose test group"]
    F1 --> C{"In cache?"}
    C -->|"hit"| A["Answer"]
    C -->|"miss"| O["Origin"]
    O --> C
```

| Good at the edge | Bad at the edge |
|---|---|
| redirects, header changes, cache-key clean-up | anything that needs several queries to a database in one region |
| checking a signed token (no database needed) | long or memory-hungry work |
| A/B test assignment, country-specific banners | logic that must be strongly consistent worldwide |

The left column needs only the request and perhaps a small, replicated key–value table. The right column needs data that lives elsewhere: an edge function in Sydney that makes four database calls to Virginia waits 4 × 150 = 600 ms. Running it in Virginia is faster. **Move code to the edge only if its data is there too.**

**Pass-through.** What is left (checkout, login) goes to the origin, still over the faster connection of section 1.

## 7. Video and other large media

A film is not delivered as one file. The server cuts it into **segments** of a few seconds and encodes each one at several quality levels (**renditions**). A small text file, the **manifest**, lists them. The player measures its download speed and picks the next segment's quality. This is **adaptive bitrate streaming**; the common formats are HLS ([RFC 8216](https://www.rfc-editor.org/rfc/rfc8216.html)) and DASH.

For a CDN this is ideal: a segment is an ordinary file with a fixed name that never changes. Suppose Wayfarer streams a live event to 200,000 viewers at 4 Mbit/s, with 4-second segments and 5 renditions:

- Traffic to viewers: 200,000 × 4 Mbit/s = **800 Gbit/s**, or 50,000 segment requests per second.
- New segments produced: 5 per 4 seconds = **1.25 per second**, 2 MB each at this bitrate.

With a shield, the origin serves a couple of files per second while the edges serve 800 Gbit/s. That ratio is why live events are possible at all. Two details to mention:

- Segments get a long TTL. The **live manifest** changes every few seconds, so its TTL must be shorter than one segment, or viewers fall behind.
- Big downloads use HTTP **range requests** ("bytes 0–4,000,000, please"), so an edge can cache parts of a file and a player can jump to minute 50.

The upload and encoding pipeline is a case study of its own: [video streaming platform](../02-case-studies/07_video_streaming_platform.md).

## 8. Private files: signed URLs and signed cookies

Wayfarer sells a video course. The files should come from the edge, but only for customers. Asking the origin "may Ana see this?" for every segment would undo the offload. Instead, the application checks **once** and hands out a signed permission that the edge can verify by itself.

```python
import hashlib
import hmac

def sign(path, expires, key):
    message = f"{path}|{expires}".encode()
    return hmac.new(key, message, hashlib.sha256).hexdigest()

def allowed(path, expires, signature, key, now):      # runs at the edge
    if now > expires:
        return False
    return hmac.compare_digest(sign(path, expires, key), signature)
```

The URL carries the expiry time and the signature. If a customer changes the path or the expiry, the signature no longer matches. (This sketch uses a shared secret. Several CDNs use a public-key signature instead, so the edge never holds a secret that can sign.)

```mermaid
sequenceDiagram
    participant B as Browser
    participant A as Application
    participant E as CDN edge
    participant S as Storage bucket
    B->>A: GET /course/9 (logged in)
    A->>A: does Ana own course 9?
    A-->>B: signed cookie for /video/9/, valid 2 hours
    B->>E: GET /video/9/seg_001.ts + cookie
    E->>E: verify signature and expiry
    E->>S: only on a miss
    S-->>E: segment
    E-->>B: segment
```

Four rules make it work:

1. **Verify first, then look up, and keep the signature out of the cache key.** Otherwise each customer has a private copy, and the hit ratio is near zero.
2. **Signed URL for one file, signed cookie for many** (hundreds of segments).
3. **Lock the origin.** If the bucket is public, people skip the CDN and the check. Allow only the CDN's identity.
4. **Short lifetimes.** A signed link can be shared until it expires. There is no easy way to take one link back, short of rotating the key.

## 9. Cost, failure, and when to say no

**Cost.** Assume a blended price of $0.05 per GB. (CloudFront, for example, lists $0.085 per GB for the first paid tier in the US and Europe, and down to $0.02 above 5 PB, as of December 2026.) Wayfarer's 750 TB per month cost 750,000 × 0.05 = **$37,500**. Compare that with what the origin would pay for the same traffic: cloud providers charge for outgoing data anyway. The best lever is not the price but the bytes. A newer image format that makes photos 40 % smaller saves $12,000 per month here, because photos are 80 % of the bytes.

**Failure.** The CDN stands in front of everything. When it fails, you are offline although your servers are fine. On 18 November 2025, a faulty configuration file inside Cloudflare's network stopped core traffic for about three hours for a large number of sites ([post-mortem](https://blog.cloudflare.com/18-november-2025-outage/)). Your options:

| Option | Gives you | Costs you |
|---|---|---|
| Accept it | simplicity | an outage that you can't fix |
| Bypass: DNS straight to the origin | a way out | the origin must survive **20 ×** its usual traffic (6 Gbit/s instead of 300 Mbit/s), and its address is exposed |
| Two CDNs | resilience, better negotiation | double configuration, features limited to what both offer, a colder cache in each |

Most companies should accept it, and know that they did. In the other direction, `stale-if-error` (in the CDN's header) lets the CDN hide an outage of *your* origin.

**When a CDN doesn't help much:**

- All users are close to the origin, or inside one company network.
- Every response is personal and tiny, and the time goes into the database, not into the network.
- Traffic is so low that the edge copy always expires before the next request (section 5).
- Traffic is mostly **writes** or service-to-service calls inside a data centre.
- Rules say that the data must not leave a country, and the CDN can't guarantee it.

## Visualize it

One request, all layers, and where each decision from this lesson applies:

```mermaid
flowchart TD
    A["Request from a browser"] --> B{"Fresh in the<br/>browser cache?"}
    B -->|"yes"| Z["Done, no network"]
    B -->|"no"| V{"Private path?<br/>signature valid?"}
    V -->|"not valid"| X["403"]
    V -->|"ok or public"| K["Build the cache key<br/>drop utm, normalise language"]
    K --> C{"Fresh at the edge?"}
    C -->|"yes"| H["Answer in about 30 ms"]
    C -->|"no"| S{"Fresh at the shield?"}
    S -->|"yes"| M["Store at the edge, answer"]
    S -->|"no"| O["One coalesced request<br/>to the origin"]
    O --> M
```

*Reading the diagram:* go from top to bottom. Every "yes" ends the journey early, and the earlier the exit, the cheaper the request. The access check comes **before** the cache lookup, and the key is cleaned **before** it is used. The origin sees only what falls through all three caches, once per object and TTL.

## Common mistakes

- **Caching a page that belongs to one user.** A cookie changed the page, but the key didn't contain it → allow-list the paths that may be cached; send `private, no-store` for the rest.
- **A long `max-age` on HTML.** You can't take it back from browsers → `max-age=0` for browsers, a separate TTL for the CDN.
- **Caching errors by accident.** A `404` or `500` during a deploy is kept for minutes → set explicit, very short TTLs for errors.
- **Measuring one global hit ratio.** It hides a path at 5 % → measure per path and per content type, in requests *and* bytes.
- **Leaving the origin open.** Attackers and bots go around the CDN → accept only traffic that comes from the CDN.
- **Moving logic to the edge while its data stays home.** Each query crosses an ocean → keep code next to its data.
- **Forgetting that the origin has shrunk.** After a year of 95 % offload, it can't survive a purge-all → load-test the origin with a cold cache, and purge in steps.

## Interview corner

**Q1. When would you choose a push CDN over a pull CDN?**

<details><summary>Answer</summary>

Pull is the default: almost no work, and unpopular files cost nothing. Push wins when files are large, demand is predictable and the first miss would hurt: film catalogues, game updates. The price is an upload pipeline and storage for files that nobody may request. The middle way is pull plus cache warming before big events.
</details>

**Q2. How do you roll out a new version of a website without serving a mix of old and new files?**

<details><summary>Answer</summary>

Static files get a content hash in their name and a one-year TTL; HTML gets a short CDN TTL. Upload the new files, publish the new HTML, purge the HTML by tag. Keep the old files for some days, because old HTML is still open in tabs. Roll back by publishing the old HTML: its files still exist.
</details>

**Q3. Your CDN hit ratio is 40 %. How do you raise it?**

<details><summary>Answer</summary>

First split the number by path and content type. Then look for the usual causes: tracking parameters, cookies or raw headers in the cache key; short or missing `Cache-Control`; `Set-Cookie` on static files (many CDNs refuse to cache those); long-tail objects whose TTL is shorter than the time between two requests at one edge. Fixes: normalise the key, lengthen TTLs with versioned names, add an origin shield. If most traffic is truly personal, 40 % may be fine: look at origin load and latency instead.
</details>

**Q4. Can a CDN help an API whose responses can't be cached?**

<details><summary>Answer</summary>

Yes, in three ways. Handshakes end at a nearby edge, which reuses warm connections to the origin: about 270 ms saved on a new connection between continents. The edge rejects bad tokens and attacks early. And many "uncacheable" answers can be cached for one second, which removes nearly all load for popular endpoints. It doesn't help if the time is spent in the database.
</details>

**Q5. How do you serve private video through a CDN?**

<details><summary>Answer</summary>

The application checks the right to watch once and returns a signed cookie with a path prefix and a short expiry. The edge verifies it without calling the origin, then looks up the segment under a key without the signature, so all customers share one copy. The bucket accepts only the CDN. Mention the limit: a link can be shared until it expires, and stopping determined copying needs DRM (digital rights management), which encrypts the media itself.
</details>

## Exercises

### Exercise 1 — origin load (easy)

A photo site delivers 12 Gbit/s at peak. The byte hit ratio at the CDN is 92 %. How much bandwidth must the origin deliver? What changes if a wrong deploy lowers the hit ratio to 84 %?

<details><summary>Solution</summary>

Origin bandwidth = 12 Gbit/s × (1 − 0.92) = **0.96 Gbit/s**. At 84 % it is 12 × 0.16 = **1.92 Gbit/s**. A drop of eight points *doubles* the origin's load. Watch the *miss* ratio: "8 % → 16 %" sounds as serious as it is; "92 % → 84 %" doesn't.
</details>

### Exercise 2 — long-tail arithmetic (medium)

A museum has 1 million images. A typical image is requested 24 times per day worldwide. The CDN has 50 edges, and the TTL is 1 day. Estimate the edge hit ratio, then the total hit ratio with an origin shield. Would you pay for the shield?

<details><summary>Solution</summary>

Per edge: 24 / 50 = 0.48 requests per day, so λT = 0.48 and the hit ratio ≈ 0.48 / 1.48 = **32 %**. The origin would get 24 × 0.68 ≈ 16.2 fetches per image and day.

The shield receives those 16.2 requests per day: λT = 16.2, hit ratio 16.2 / 17.2 = 94 %. About 0.94 requests per image and day reach the origin, so the total hit ratio is 1 − 0.94 / 24 = **96 %**: the origin's load falls 17-fold. But first try a longer TTL, which is free: with 30 days, λT = 14.4 and the edge alone reaches 94 %, as long as it has room for the files.
</details>

### Exercise 3 — the leaked account page (medium)

After a CDN change, some users of a shop see other people's names in the page header. The new rule was: "cache everything under `/` for 5 minutes to survive the sale". Explain what happened, what you do in the first ten minutes, and how you prevent it.

<details><summary>Solution</summary>

The HTML contains a personal header built from the session cookie. The rule caches all paths, and the key has no cookie, so the first visitor's page is served to everyone at that edge for five minutes.

**First ten minutes:** switch the rule off, *then* purge all HTML (the other order refills the cache with new personal pages), and tell the security team: this is a data leak, not only a bug.

**Prevention:** cache only allow-listed paths; let the origin's `private` win over CDN rules; move the personal header into a separate `private` API call; add a test that logs in as two users and compares what the CDN gives them.
</details>

### Exercise 4 — the case against (hard)

A start-up sells dashboards to 40 companies in one country. Each dashboard is personal, takes 3 seconds to load, and 2.8 seconds of that are database queries. A colleague proposes a CDN "to make it fast". Write the short answer you would give, with numbers and a better plan.

<details><summary>Solution</summary>

"The network takes at most 0.2 of the 3 seconds. Users are in the same country as the server, so a CDN could save well under 100 ms, about 3 % of the page. The dashboards are personal, so the edge can't share copies.

Better: (1) fix the 2.8 seconds: missing indexes and repeated queries; (2) pre-compute the daily numbers in a summary table; (3) cache each customer's result for a minute on our side. Put the static scripts behind a CDN too, because it is cheap, but don't expect it to fix the dashboards."

The point: measure where the time goes before you pick a building block.
</details>

## Recap

- A CDN gives latency, offload and protection. Even uncacheable requests get faster, because handshakes end nearby.
- Start with pull; push only large files with predictable demand.
- The cache key decides everything: too much in it kills the hit ratio, too little leaks data.
- Version file names, give HTML a short CDN TTL, purge by tag, and deploy files before the HTML that names them.
- Each edge is its own cache: hit ratio ≈ λT / (1 + λT). Long TTLs and an origin shield rescue the long tail.
- Verify signatures before the lookup, keep them out of the key, and lock the origin.
- A CDN doesn't fix slow databases, and a CDN outage is your outage: decide in advance what you do about it.

## Go deeper

- [web.dev — Content delivery networks](https://web.dev/articles/content-delivery-networks) — a practical guide to choosing and configuring a CDN, with a checklist.
- [MDN — HTTP caching](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Caching) — the headers of section 4 in detail, with common patterns.
- [CloudFront — Use Origin Shield](https://docs.aws.amazon.com/AmazonCloudFront/latest/DeveloperGuide/origin-shield.html) — how the cache layers work together, and when the extra one isn't worth it.
- [PortSwigger — Web cache poisoning](https://portswigger.net/web-security/web-cache-poisoning) and [Web cache deception](https://portswigger.net/web-security/web-cache-deception) — how bad cache keys are attacked, with free labs.
- [Cloudflare — Instant Purge](https://blog.cloudflare.com/instant-purge/) — how a purge reaches a worldwide network in well under a second.
- [RFC 5861 — stale-while-revalidate and stale-if-error](https://www.rfc-editor.org/rfc/rfc5861.html) — two small directives that hide refreshes and outages.

**Next:** [lesson 06 — Databases in system design](06_databases_in_system_design.md).
