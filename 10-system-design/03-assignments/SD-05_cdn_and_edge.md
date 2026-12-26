# SD-05 · Shipping a game update to five million players

**Lesson:** [05 — CDN and edge](../01-fundamentals/05_cdn_and_edge.md) · ~45 min · Level: Core · updated: 2026-12-26 · [how to use the assignments](assignments.md)

**Prompt.** A studio has an online game with **5 million installed players** around the world. On Friday at 18:00 UTC it releases a big update. The complete new game is **20 GB**. The files that really changed since the previous version add up to **4 GB**. From past releases the studio expects **30 % of the players** to download within the **first 4 hours**. The files are built in one region and stored in object storage there.

Targets:
- **Speed:** a player with a 100 Mbit/s line should be limited by their own line, not by your servers.
- **Secrecy:** nobody can look at the new content before 18:00 UTC.
- **Safety:** a corrupted or half-finished download must never start; a bad release can be withdrawn in minutes.
- **Entitlement:** only accounts that own the game can download it.
- **Money:** assume **$0.01 per GB** delivered (a negotiated high-volume price). Show what your design costs.

**Deliver:**
- the bandwidth estimate, with and without your optimisations;
- how the files are cut up, named and cached;
- what you push ahead of time and what you leave to pull;
- how access is checked without breaking the cache;
- the release sequence at 18:00 and the rollback;
- what happens when one CDN has a bad evening;
- what you would monitor.

**Rubric — a strong answer:**

- [ ] Computes the naive peak: 1.5 M players × 20 GB in 4 hours is 30 PB, about **17 Tbit/s** on average over the window, and concludes that no origin can do this alone.
- [ ] Sends only the changed 4 GB (a five-fold saving in time, bandwidth and money).
- [ ] Cuts the files into chunks of a few megabytes, named by their content hash, cached for a year; a small **manifest** lists the chunks of a version.
- [ ] Lets players **pre-load** encrypted chunks days before, and releases only a small key at 18:00.
- [ ] Keeps user-specific tokens out of the cache key, and blocks direct access to the origin.
- [ ] Protects the origin: shield, request coalescing, a warmed cache before release.
- [ ] Uses two CDNs with a switch in the client or in the manifest service, and says how traffic is moved.
- [ ] Explains rollback as "point to the old manifest", not as "purge everything".
- [ ] Names the metrics: throughput per region, error rate per CDN, byte hit ratio, origin traffic, finished installs.

**Hints**

<details><summary>Hint 1</summary>

The cheapest byte is the one you never send. Which part of the 20 GB does an existing player already have? And how would the client find out?
</details>

<details><summary>Hint 2</summary>

Everybody wants the files at 18:00, but nothing forces you to *send* them at 18:00. What could you deliver early without giving away the secret?
</details>

<details><summary>Hint 3</summary>

At 17:59 thousands of impatient clients ask for a file that does not exist yet. What does a CDN do with a `404` answer, and what do players see at 18:01?
</details>

**Reference outline**

<details><summary>Reference outline (open after your attempt)</summary>

1. **Estimates.**
   - Naive: 5 M × 30 % = 1.5 M downloads × 20 GB = 30 PB in 14,400 s ≈ 2.1 TB/s ≈ **16.7 Tbit/s**. The real peak in the first minutes is higher.
   - Changed files only: 4 GB each → **3.3 Tbit/s** in the same window.
   - With pre-loading: 5 M × 4 GB = 20 PB over 48 hours ≈ **0.9 Tbit/s**, at hours you choose.
   - Money for all 5 M players: 100 PB × $0.01/GB = **$1 million** for full downloads, **$200,000** for the changed files.
2. **Files.** Split the game into chunks of about 4 MB. The name is the hash of the content, for example `/chunks/9f3c…`. Unchanged chunks keep their name, so clients skip them. 4 GB is about 1,000 chunks. The manifest (a few hundred KB, signed by the studio) maps files to chunk hashes; the client verifies each hash before it uses a chunk, and swaps the new version in only when all chunks are present.
3. **Caching.** Chunks never change: `Cache-Control: public, max-age=31536000, immutable`. The pointer "current version → manifest" is small and mutable: a TTL of about 30–60 s.
4. **Push and pull.** Pull is enough for chunks once the first players in a region have asked. Warm the shield and the large edges beforehand by requesting the popular chunks yourself. Pre-loading is a push to the *clients*: encrypted chunks go out from Wednesday on.
5. **Release at 18:00.** Publish the decryption key and flip the version pointer. If half of the 5 M clients ask within 10 minutes, that is about 4,200 key requests per second. The key is public at that moment, so the CDN can serve it. Before 18:00, answer with `Cache-Control: no-store` (or a TTL of a few seconds), otherwise a cached "not found" outlives the release.
6. **Access.** The launcher logs in, the backend checks ownership and returns a signed token for the path prefix `/chunks/`, valid for a few hours. The edge checks the token, then removes it from the cache key, so all players share one cached copy. The storage bucket accepts requests only from the CDN.
7. **Two CDNs.** Both pull from the same shield or bucket. The manifest service hands out a host list with weights; the client tries the next host after errors or slow chunks. Changing the weights moves traffic within a minute, faster than waiting for DNS caches.
8. **Rollback.** Point "current version" back to the previous manifest. The old chunks are still cached and stored. Nothing is purged.
9. **Monitoring.** Throughput and errors per CDN, region and ISP; byte hit ratio; origin egress; share of clients that completed; hash failures.

Main trade-offs to mention:
- small chunks (better reuse, finer retry) vs more requests and a larger manifest;
- pre-loading (flat traffic) vs data that you send to players who never play;
- two CDNs (resilience, price pressure) vs lower hit ratio and double configuration.
</details>

**More practice:**

- [Netflix Open Connect overview (PDF)](https://openconnect.netflix.com/Open-Connect-Overview.pdf) — a real push CDN: how and when Netflix fills its caches ahead of demand.
- [web.dev — Content delivery networks](https://web.dev/articles/content-delivery-networks) — a checklist for configuring a CDN; compare it with your design.
- [System Design Primer — interview questions with solutions](https://github.com/donnemartin/system-design-primer#system-design-interview-questions-with-solutions) — pick a design and decide what belongs at the edge.
