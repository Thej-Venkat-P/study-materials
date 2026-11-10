# System design assignments

updated: 2026-11-10 · One assignment per fundamentals lesson and case study, added as the lessons are written.

## How to use these

1. **Time-box it:** 45 minutes, like an interview slot.
2. **Design before you look:** write your answer first — requirements, estimates, API, data model, a diagram, deep dives, trade-offs. Paper, a markdown file or a drawing tool such as [Excalidraw](https://excalidraw.com/) all work.
3. **Score yourself** against the **rubric**, which lists what interviewers look for.
4. **Stuck?** Open one **hint** at a time.
5. **Compare** with the **reference outline**. There are many good designs: check that you covered the same *concerns*, not that you made the same choices.

## SD-04 · Caching for a product catalogue

**Lesson:** [04 — Caching](../01-fundamentals/04_caching.md) · **Lab:** [caching lab](../01-fundamentals/04_caching_lab.ipynb) · ~45 min · Level: Core

**Prompt.** An online shop has 10 million products. Product pages receive **50,000 reads per second** at peak, and there are about **200 product updates per second** (mostly price and stock changes). Each page needs:
- the product's details (name, description, image URLs — about 2 KB);
- its price;
- an "in stock" indicator.

Targets:
- **Latency:** page data p99 under 50 ms; a database query takes up to 30 ms at p99.
- **Freshness:** prices shown may be at most **60 seconds** old, and the stock indicator at most **5 seconds** old.
- **Checkout:** stock must be **exact**.

**Deliver:**
- what you cache, and where;
- the read and write paths;
- how each field stays fresh enough;
- sizing;
- what happens when the cache is cold, slow or down;
- what you would monitor.

**Rubric — a strong answer:**

- [ ] Restates the requirements with numbers: a 250:1 read:write ratio, freshness per field, exact stock at checkout.
- [ ] Estimates cache memory (10 M × 2 KB ≈ 20 GB in total, much smaller for the hot set) and the database load at the expected hit ratio.
- [ ] Serves images and static assets from a CDN, product data from a distributed cache, and considers an in-process cache for the hottest products.
- [ ] Uses cache-aside reads with TTLs chosen **per field** — long for details, ≤ 60 s for price, ≤ 5 s (or not cached) for stock.
- [ ] Invalidates on write (update the database, then delete the key) — ideally driven by change events — with the TTL as a safety net.
- [ ] Reads stock from the source of truth at checkout (an atomic reservation), never from the cache.
- [ ] Handles the stampede, hot-key, penetration, avalanche and cold-start cases.
- [ ] Explains the behaviour when the cache fails (fallback with load shedding or a circuit breaker), and names the metrics: hit ratio, evictions, latency, database QPS.

**Hints**

<details><summary>Hint 1</summary>

Split the page data by how fresh it must be. Details, price and stock have very different requirements — they don't need the same TTL, or even the same cache entry.
</details>

<details><summary>Hint 2</summary>

Work out the database load at 90 % and at 99 % hit ratio: 50,000 × 0.10 = 5,000 queries/s versus 500. Which one can a single database handle comfortably — and what happens during a cold start?
</details>

<details><summary>Hint 3</summary>

200 updates per second is tiny next to 50,000 reads — but who tells the cache that a price changed? Think about the write path, and about a stream of database change events.
</details>

**Reference outline**

<details><summary>Reference outline (open after your attempt)</summary>

1. **Requirements.**
   - 50k reads/s and 200 writes/s.
   - Details can be hours stale, price ≤ 60 s, stock ≤ 5 s on the page.
   - Checkout needs exact stock.
2. **Layers.**
   - A CDN serves images, JS/CSS and — for anonymous users — optionally a short-TTL rendered page.
   - A Redis (or Memcached) cluster holds product data, split by volatility: `product:{id}` (details and price, TTL 60 s) and `stock:{id}` (TTL 5 s). A stock change then doesn't evict the whole product, and the app fetches both with one `MGET` or a pipeline.
   - A tiny in-process LRU (1–2 s TTL) on each app server absorbs the hottest products.
3. **Sizing.**
   - 20 GB holds everything; the hot 20 % is about 4 GB, and stock flags add about 0.5 GB.
   - A three-shard cluster with replicas gives memory headroom and failover.
   - Expect a 90–98 % hit ratio, i.e. 1,000–5,000 database reads/s. Size the database (with read replicas) for the 5,000 plus cold-start bursts.
4. **Read path.** Cache-aside: on a miss, read the database (a replica is fine for details and price), then `SET` with the TTL plus ±10 % jitter.
5. **Write path.**
   - Writes go to the primary database.
   - A change-data-capture stream (for example Debezium → Kafka) feeds a consumer that deletes `product:{id}` or `stock:{id}`. TTLs catch anything missed.
   - For bulk catalogue imports, use versioned keys or a staged warm-up.
6. **Checkout.** Reserve stock atomically in the database or an inventory service: `UPDATE … SET stock = stock - 1 WHERE id = ? AND stock > 0`. Never decide from the cache.
7. **Failure modes.**
   - **Stampede on a hot product:** a single-flight lock, and serve the stale copy meanwhile.
   - **Hot keys:** the local cache, plus key replicas.
   - **Penetration (unknown IDs):** cache "not found" for about 30 s and validate IDs.
   - **Avalanche:** TTL jitter.
   - **Cold start:** pre-warm the top-N products from analytics before shifting traffic.
8. **Cache outage.** The database can't take 50k reads/s. Put a circuit breaker and rate limiting on the fallback path, and degrade gracefully (e.g. hide the stock badge) instead of failing pages.
9. **Monitoring.**
   - Hit ratio per key type, evictions, memory, p99 latency, database QPS.
   - Periodic sampling that compares cached values with the database, to measure real staleness.

Main trade-offs to mention:
- separate keys vs one object (fewer bytes invalidated vs an extra lookup);
- CDC-driven invalidation vs application-level deletes (more robust vs simpler);
- serving stale data during a rebuild vs making users wait.
</details>

**More practice:**

- [System Design Primer — interview questions with solutions](https://github.com/donnemartin/system-design-primer#system-design-interview-questions-with-solutions) — several designs lean heavily on caching (Pastebin, Twitter timeline, web crawler).
- [InfoQ — Building a global caching system at Netflix](https://www.infoq.com/articles/netflix-global-cache/) — how Netflix's EVCache replicates cached data across regions.
- [Scaling Memcache at Facebook (NSDI '13)](https://www.usenix.org/conference/nsdi13/technical-sessions/presentation/nishtala) — the leases and invalidation pipeline behind a huge read-heavy system.
