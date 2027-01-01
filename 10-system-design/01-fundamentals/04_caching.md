# Caching — trading freshness and memory for speed

**10 · System design › Fundamentals · Lesson 04** · ~75 min · Level: Core · Prerequisites: [estimation](01_estimation_and_latency_numbers.md), [scalability](02_scalability_availability_reliability.md), [load balancing](03_load_balancing_and_proxies.md) · updated: 2026-11-10

> **Companion lab:** [`04_caching_lab.ipynb`](04_caching_lab.ipynb) — simulate LRU/LFU/FIFO caches on realistic traffic, size a cache from its hit-ratio curve, and watch a cache stampede happen (and get fixed).
> **Assignment:** [SD-04 · Caching for a product catalogue](../03-assignments/SD-04_caching.md).

## What you'll learn

- Where caches sit in a system — from the browser to the database — and what each layer is good for.
- The read pattern (**cache-aside**, read-through) and the write patterns (**write-through**, **write-back**, **write-around**), with their trade-offs.
- How to pick an **eviction policy** (LRU, LFU, FIFO, TTL), and how to estimate the hit ratio you'll get.
- How to keep cached data **fresh enough**: TTLs, invalidation on write, versioned keys.
- The classic failure modes — **stampede, hot keys, penetration, avalanche** — and their standard fixes.
- How to talk about Redis vs Memcached and size a cache with back-of-the-envelope numbers.

## Big picture

Think of a desk and a library. The library (your database) holds everything, but every trip takes minutes. Your desk (the cache) is small, but whatever is on it you can reach in a second. So you keep the books you use often on the desk. When the desk is full and you need a new book, something has to go back to the library — that's **eviction**. And if the library gets a new edition of a book you have on your desk, your copy is now **stale** — that's the **invalidation** problem.

Caching works because real traffic is wildly uneven: a small fraction of items gets most of the requests (a popular product, today's home page, a celebrity's profile). Keep those hot items in fast memory and most requests never touch the slow, expensive system behind it.

The payoff in numbers. Reading from memory takes about 100 ns, a round trip to Redis in the same data centre about 0.5–1 ms, and a database query typically 5–50 ms. With a **hit ratio** `h` (the fraction of requests served from cache), the average latency is roughly

```text
average latency ≈ t_cache + (1 − h) × t_db
database load   ≈ (1 − h) × request rate
```

| Hit ratio | Average latency (t_cache = 1 ms, t_db = 20 ms) | Requests reaching the DB |
|---|---|---|
| 0 % (no cache) | 20 ms | 100 % |
| 80 % | 5 ms | 20 % |
| 90 % | 3 ms | 10 % |
| 99 % | 1.2 ms | 1 % |

Going from 90 % to 99 % hit ratio cuts database load **ten-fold** — the last few percent matter enormously. The price you pay is memory, complexity and **staleness**: a cache is a copy, and copies can be out of date. Most caching decisions are really decisions about how stale is acceptable.

## 1. Where caches live

```mermaid
flowchart LR
    U([User]) --> B[Browser cache]
    B --> CDN[CDN edge cache]
    CDN --> LB[Load balancer]
    LB --> A1[App server<br/>in-process cache]
    LB --> A2[App server<br/>in-process cache]
    A1 --> R[(Distributed cache<br/>Redis or Memcached)]
    A2 --> R
    R -. on a miss .-> DB[(Database<br/>with its buffer pool)]
```

| Layer | What it caches | Strength | Watch out for |
|---|---|---|---|
| **Browser / client** | static files, API responses (HTTP `Cache-Control`, `ETag`) | zero network cost | you can't purge it — use versioned file names |
| **CDN edge** | images, video, JS/CSS, cacheable API responses | close to users worldwide | invalidation takes time to propagate |
| **In-process** (a dict / LRU inside each app server) | very hot, small, read-mostly data | fastest possible (nanoseconds) | each server has its own copy → inconsistent copies, memory per server |
| **Distributed cache** (Redis, Memcached) | query results, objects, sessions, counters | shared by all servers, large, ~1 ms | network hop, a new system to run |
| **Database buffer pool** | recently used disk pages | automatic | not something you design, but it's why "warm" databases are faster |

In interviews, "add a Redis cache in front of the database" is the default move — but say *what* is cached, *how it's kept fresh*, and *what happens when it fails*.

## 2. Reading: cache-aside

The most common pattern is **cache-aside** (also called *lazy loading*): the application checks the cache first, and on a **miss** loads from the database and stores the result for next time.

```mermaid
sequenceDiagram
    participant App
    participant Cache
    participant DB
    App->>Cache: GET product:42
    alt hit
        Cache-->>App: cached product
    else miss
        Cache-->>App: nothing
        App->>DB: SELECT * FROM products WHERE id = 42
        DB-->>App: row
        App->>Cache: SET product:42 (expires in 300 s)
    end
```

In code it's a few lines:

```python
def get_product(product_id):
    key = f"product:{product_id}"
    product = cache.get(key)
    if product is not None:
        return product                      # hit: no database work
    product = db.fetch_product(product_id)  # miss: go to the source of truth
    cache.set(key, product, ttl=300)        # keep it for 5 minutes
    return product
```

Only data that's actually requested gets cached, and a cache failure just means more database load (the app still works). The costs: the first request for each item is slow, and the cached copy can go stale.

**Read-through** is the same idea moved into the cache layer: the application only talks to the cache, and the cache itself loads missing items from the database (a library or a managed cache does it for you).

## 3. Writing: through, back or around

When data changes, the cache and the database must not drift apart for too long.

| Pattern | How a write works | Good | Bad |
|---|---|---|---|
| **Write-through** | write to the cache **and** the database, synchronously | cache always has fresh data for keys it holds | every write pays both latencies; caches data that may never be read |
| **Write-back** (write-behind) | write to the cache; flush to the database later, in batches | very fast writes, absorbs bursts | data loss if the cache dies before flushing; harder consistency |
| **Write-around** | write to the database only; **delete** (invalidate) the cached key | simple, no wasted cache space | the next read is a miss |

The most widely used combination is **cache-aside reads + write-around with invalidation**: update the database, then delete the cache key, so the next read reloads a fresh copy.

```mermaid
sequenceDiagram
    participant App
    participant DB
    participant Cache
    App->>DB: UPDATE products SET price = 79 WHERE id = 42
    DB-->>App: ok
    App->>Cache: DEL product:42
    Note over Cache: the next read misses and reloads the fresh row
```

Why *delete* rather than *update* the cache? If two writers race, "update cache" can leave the older value in the cache last. Deleting is idempotent: whoever reads next loads the current database value. (A rare race remains — a slow reader can write back an old value just after the delete — which is why TTLs stay on as a safety net, and why some systems add a second, delayed delete or use **versioned keys** like `product:42:v17`.)

## 4. Eviction: what to throw out when the cache is full

| Policy | Evicts | Works well when | Weakness |
|---|---|---|---|
| **LRU** (least recently used) | the item untouched for the longest | recent use predicts future use — most web traffic | one big scan can flush the hot set |
| **LFU** (least frequently used) | the item with the fewest hits | popularity is stable over time | slow to forget yesterday's hits ([how it works inside](../../08-dsa/25_design_a_data_structure.ipynb)) |
| **FIFO** | the oldest inserted item | simplicity matters most | ignores popularity entirely |
| **TTL expiry** | items past their time-to-live | data has a natural freshness limit | not a size limit by itself |

Redis lets you choose with `maxmemory-policy` — `allkeys-lru`, `allkeys-lfu`, `volatile-ttl` (only keys with a TTL) or `noeviction` (refuse writes when full). The [lab](04_caching_lab.ipynb) runs all three policies on Zipf-distributed traffic and plots the **hit ratio against cache size** — the curve you use to size a cache. It rises steeply at first and then flattens, so a cache holding 10–20 % of items often catches most of the requests.

## 5. Freshness: TTLs and invalidation

> "There are only two hard things in Computer Science: cache invalidation and naming things." — Phil Karlton

Two complementary tools:

- **Time-to-live (TTL):** every entry expires after a set time. Simple, and it bounds staleness: with a 60 s TTL, data is never more than about 60 s old. The trade-off is direct — a longer TTL gives a higher hit ratio but staler data (the lab plots it).
- **Explicit invalidation:** delete or update keys when the underlying data changes — from the write path, or from a change-data-capture stream (the database publishes every change; a consumer deletes the matching cache keys).

Use both: invalidation for freshness, TTL as the safety net for anything invalidation misses. And decide freshness **per field**, not per object: a product's description can be an hour stale, its price a minute, but the stock count at checkout must come from the database.

## 6. Failure modes every design discussion expects

| Problem | What happens | Standard fixes |
|---|---|---|
| **Cache stampede** (thundering herd) | a very hot key expires; thousands of requests miss at once and all hit the database | **request coalescing** (one request rebuilds, the others wait or get the old value), early/probabilistic refresh before expiry, serve stale while revalidating |
| **Hot key** | one key gets so much traffic that its single cache shard melts | replicate the key across shards (`key#1…key#n`), add an in-process cache in front |
| **Cache penetration** | requests for keys that don't exist always miss (bugs, scrapers, attacks) | cache the "not found" result with a short TTL; a Bloom filter of valid IDs |
| **Avalanche** | many keys expire at the same moment (same TTL set during a bulk load) | add random **jitter** to TTLs; stagger warm-up |
| **Cold start** | a fresh or restarted cache has a 0 % hit ratio | warm the cache before shifting traffic; roll restarts gradually |

Request coalescing for the stampede case (the same inside one program, in code: [low-level design 08](../04-low-level-design/08_thread_safe_cache_and_logger.ipynb)):

```mermaid
sequenceDiagram
    participant R1 as Request 1
    participant RN as Requests 2..N
    participant Cache
    participant DB
    R1->>Cache: GET home (expired)
    RN->>Cache: GET home (expired)
    R1->>Cache: take the rebuild lock (succeeds)
    RN->>Cache: take the rebuild lock (fails)
    RN-->>RN: serve the stale value or wait briefly
    R1->>DB: one query
    DB-->>R1: fresh data
    R1->>Cache: SET home (new TTL) and release the lock
```

Facebook's memcache paper calls its version of this a **lease**. The lab simulates the difference: without coalescing, a key with 20,000 requests/s and a 50 ms rebuild sends about 1,000 queries to the database; with it, one.

## 7. Redis vs Memcached

| | **Redis** | **Memcached** |
|---|---|---|
| Data model | strings plus lists, hashes, sets, sorted sets, streams… | strings (blobs) only |
| Persistence | optional (snapshots, append-only file) | none — pure cache |
| Replication / clustering | built-in replicas, Redis Cluster sharding | client-side sharding |
| Threading | mostly single-threaded command execution (I/O threads available) | multi-threaded |
| Typical use | cache **plus** leaderboards, rate limiters, queues, sessions | large, simple, multi-threaded object caching |

In interviews either is fine for "a distributed cache". Pick Redis when you also need its data structures (sorted sets for a leaderboard, counters for rate limiting).

## 8. Sizing a cache — back of the envelope

Example: 10 million products, about 2 KB each when cached → 20 GB for everything. Traffic is skewed, so caching the hottest 20 % (4 GB) might serve roughly 75–90 % of requests, depending on how skewed it is (the lab's Zipf traffic gives about 76–85 % at that size) — replay real traffic to draw the curve for your system. 4 GB fits comfortably on one Redis node; add a replica for availability, and shard only when memory or throughput demands it (a single Redis node handles roughly 100k simple operations per second). Then estimate database load at peak: 50,000 reads/s × 10 % misses = 5,000 queries/s — make sure the database can take that **plus** a cold-cache burst.

## Visualize it

The diagrams above show where caches sit and how requests flow. The [companion lab](04_caching_lab.ipynb) adds the quantitative side, with plots of:
- the Zipf traffic that makes caching work;
- hit ratio vs cache size for LRU, LFU and FIFO — and what happens when popularity shifts;
- average latency vs hit ratio;
- staleness vs TTL;
- database queries during a stampede, with and without coalescing.

## Common mistakes

- **Caching without an invalidation story.** Say how each cached item becomes fresh again: TTL, delete on write, or both.
- **Updating the cache on write instead of deleting.** Races can leave old data in the cache; delete and let the next read reload.
- **One TTL for everything.** Freshness needs differ per field; identical TTLs also cause avalanches — add jitter.
- **Assuming the cache is always up.** Plan for misses, restarts and a cold cache; the database must survive the fallback load.
- **Caching data that must be exact** — balances, stock at checkout, permissions — without a plan to read the source of truth when it matters.
- **Ignoring hot keys** — a single celebrity or homepage key can overload one shard while the others idle.
- **Not measuring.** Track hit ratio, evictions, latency and memory; "we added a cache" means nothing without a hit ratio.

## Interview corner

**Q1. Explain cache-aside. What happens on a write?**

<details><summary>Answer</summary>

Reads check the cache; on a miss they read the database and populate the cache (often with a TTL). Writes go to the database, then delete the cache key so the next read reloads fresh data. It's simple and resilient: if the cache is down, reads just go to the database.
</details>

**Q2. Write-through vs write-back?**

<details><summary>Answer</summary>

Write-through writes cache and database synchronously: consistent, but writes are slower. Write-back writes the cache and flushes to the database later: fast writes and burst absorption, but you can lose data if the cache fails before flushing, and readers of the database may see old data. Use write-back only when you can tolerate (or protect against) that loss.
</details>

**Q3. How do you choose a TTL?**

<details><summary>Answer</summary>

From the freshness requirement of each piece of data: how stale may it be? Longer TTLs raise the hit ratio and cut load but increase staleness. Combine a TTL (a safety net) with explicit invalidation on writes, and add random jitter so keys don't all expire together.
</details>

**Q4. What is a cache stampede and how do you prevent it?**

<details><summary>Answer</summary>

When a hot key expires, many concurrent requests miss and all query the database at once. Prevent it with request coalescing (a lock or lease so only one request rebuilds while the others wait or get the stale value), refreshing hot keys before they expire (probabilistic early expiry), or never letting very hot keys expire (background refresh).
</details>

**Q5. LRU or LFU?**

<details><summary>Answer</summary>

LRU adapts quickly to changing access patterns and is a strong default for web traffic. LFU keeps long-term popular items better when popularity is stable, but adapts slowly when trends shift (unless frequencies decay over time, as in Redis's LFU). Measure the hit ratio on real traces when it matters.
</details>

**Q6. Your database is overloaded by reads of a few very popular keys even with Redis. What now?**

<details><summary>Answer</summary>

That's a hot-key problem. Options: an in-process cache with a short TTL on each app server for those keys; replicate the hot key across several shards and pick one at random; make sure stampede protection is in place; and serve heavy static content from a CDN.
</details>

## Exercises

### Exercise 1 — the value of the last few percent (easy)

Cache latency is 1 ms, the database's is 25 ms, and traffic is 40,000 reads/s. Compute the average latency and the database queries per second at hit ratios of 90 % and 98 %.

<details><summary>Solution</summary>

Average latency ≈ t_cache + (1 − h) × t_db:
- **90 %:** 1 + 0.10 × 25 = **3.5 ms**; database load = 0.10 × 40,000 = **4,000 queries/s**.
- **98 %:** 1 + 0.02 × 25 = **1.5 ms**; database load = 0.02 × 40,000 = **800 queries/s**.

Eight percentage points of hit ratio cut database load **5×** — often the difference between one database server and a sharded cluster.
</details>

### Exercise 2 — pick a strategy (medium)

For each item, choose what to cache (if anything), the read/write pattern and the freshness mechanism: (a) user profile pages (read-heavy, edited rarely); (b) a game leaderboard updated thousands of times per second; (c) a product's stock count, shown on the product page and checked at checkout; (d) session data for logged-in users.

<details><summary>Solution</summary>

- **(a) Profiles:** cache-aside with a long TTL (e.g. 1 hour) plus delete-on-write when a user edits; optionally a CDN for public profiles.
- **(b) Leaderboard:** keep it *in* Redis as a sorted set (`ZINCRBY`, `ZREVRANGE`) — the cache is the primary structure, persisted periodically. Write-back style: accept that a crash loses a few seconds of scores, or append scores to a durable log.
- **(c) Stock:** on the product page, a short-TTL cached value (a few seconds) or an "in stock / low stock" flag is fine. At checkout, always read and decrement in the database (or with an atomic counter that is the source of truth) — never trust the cache.
- **(d) Sessions:** store them in Redis with a TTL equal to the session timeout. Use replication for availability, since losing the cache logs users out.
</details>

### Exercise 3 — protect the home page (hard)

The home-page payload is cached under one key and read 50,000 times per second. Rebuilding it takes 200 ms of database work. Every time the key expires, the database spikes. Design the fix.

<details><summary>Solution</summary>

Without protection, about 50,000 × 0.2 = 10,000 requests miss during each rebuild. Combine:
1. **Request coalescing / a lock:** the first miss takes a short lock (`SET lock:home 1 NX EX 5`) and rebuilds; everyone else serves the **stale** copy (keep a stale copy under a second key, or store a soft expiry inside the value).
2. **Refresh ahead:** a background job rebuilds the key every N seconds, before it expires, so user requests never see a miss.
3. **TTL jitter** for related keys, and an **in-process cache** (1–5 s) on each app server to absorb the 50k reads/s before they reach Redis.
4. **Monitor** the miss rate on this key and alert on rebuild time.
</details>

## Recap

- Caching keeps hot data in fast storage; the hit ratio drives both latency and database load, and the last few percent matter most.
- Default design: **cache-aside reads + delete-on-write**, with **TTLs** as a safety net. Choose freshness per field.
- Eviction: LRU is the default; LFU suits stable popularity; size the cache from the hit-ratio curve.
- Know the failure modes — stampede, hot keys, penetration, avalanche, cold start — and the fix for each.
- Redis when you need data structures or persistence; Memcached for simple multi-threaded caching.

## Go deeper

- [Scaling Memcache at Facebook (NSDI '13)](https://www.usenix.org/conference/nsdi13/technical-sessions/presentation/nishtala) — the classic paper: leases against stampedes, regional pools, invalidation at scale.
- [Redis — key eviction](https://redis.io/docs/latest/develop/reference/eviction/) — every `maxmemory-policy` and how Redis approximates LRU and LFU.
- [AWS — Caching best practices](https://aws.amazon.com/caching/best-practices/) — cache-aside vs write-through, TTLs and the thundering herd, in practical terms.
- [System Design Primer — Cache](https://github.com/donnemartin/system-design-primer#cache) — a compact summary of cache layers and update strategies, with further links.
- [Optimal Probabilistic Cache Stampede Prevention (VLDB 2015)](https://www.vldb.org/pvldb/vol8/p886-vattani.pdf) — the maths behind refreshing keys early, at random, before they expire.

**Next:** [lesson 05 — CDN and edge](05_cdn_and_edge.md).
