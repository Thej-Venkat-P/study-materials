# DP-02 · Photo sharing: heavy pictures, light feeds and honest counters

**Combines:** [04 — Caching](../01-fundamentals/04_caching.md) · [05 — CDN and edge](../01-fundamentals/05_cdn_and_edge.md) · [07 — Partitioning](../01-fundamentals/07_replication_partitioning_consistent_hashing.md) · [09 — Queues and streaming](../01-fundamentals/09_message_queues_and_streaming.md) · [15 — Storage](../01-fundamentals/15_storage_and_data_platforms.md) · Full design problem · Difficulty: medium · ~60 min · updated: 2026-12-26 · [how to use the assignments](assignments.md)

> The [news feed case study](../02-case-studies/04_news_feed.md) decides *which* posts a user sees (push, pull, celebrities). Treat it here as a ready service that returns a list of photo IDs. Your work is everything around the **pictures**: upload, sizes, delivery, and the numbers below them. Video needs a longer pipeline: [video streaming platform](../02-case-studies/07_video_streaming_platform.md).

**Prompt.** Design a photo-sharing app in the style of Instagram. Users upload photos, scroll through a feed, open profile pages (a grid of small pictures) and like photos.

| Assumption | Value |
|---|---|
| Daily active users | 100 million, all over the world |
| Uploads | 0.2 photos per user and day, 2 MB each (the phone has already reduced them) |
| Photos viewed | 100 per user and day, 10 on each feed page |
| Likes | 20 per user and day |
| Extreme case | a star's photo gets 2 million likes in 10 minutes |

Targets:
- **Upload:** the author sees the photo at once; 95 % of the uploads are ready for followers within **10 seconds**. A confirmed photo is never lost.
- **Feed:** page data in less than 200 ms at p99. The two pictures on the first screen appear within 1 second on a 10 Mbit/s mobile connection.
- **Likes:** a user can like a photo once. The number may be **10 seconds** old, but my own like is visible immediately.
- **Delete:** our servers and the CDN stop delivering a deleted photo within **1 minute**.

**Deliver:**
- requirements, and what you leave out;
- estimates for requests, storage, bandwidth and image processing;
- API and data model with partition keys;
- one diagram with the upload path and the viewing path;
- deep dives: the upload pipeline, picture sizes and delivery, the like counter;
- failure modes and trade-offs.

## Rubric

Tick what your answer contains. All basics and most of "solid" is a good interview answer.

**Basics**
- [ ] Estimates uploads, views and likes per second at peak, and storage per year, with units.
- [ ] Keeps pictures in object storage and only metadata in a database.
- [ ] Creates several sizes and delivers them through a CDN; shows the bandwidth that this saves.
- [ ] Has an API for upload, feed page, like and delete, with cursors for lists.

**Solid**
- [ ] Uploads go directly to object storage with a signed URL, not through the app servers.
- [ ] Processes images asynchronously, with visible states and safe repetition; publishes to feeds only when the photo is ready.
- [ ] Names partition keys for photos and likes, and the query that each one makes cheap.
- [ ] Stores each like once (unique per photo and user) and keeps the counter separately.
- [ ] Explains what happens to CDN copies after a delete, and how private photos are protected.

**Strong**
- [ ] Shows with a number why one counter row fails for the star, and fixes it without losing likes.
- [ ] Decides which sizes to create early, late or never, using the age of photos.
- [ ] Answers "did I like these ten photos?" without ten lookups.

## Hints

<details><summary>Hint 1 — a nudge</summary>

Compute the outgoing bandwidth twice: once with the 2 MB file, once with a picture of 100 KB that fits a phone screen.
</details>

<details><summary>Hint 2 — the upload</summary>

If 600 uploads per second of 2 MB each run through your app servers, what do these servers do all day? Who else could receive the bytes, if you only hand out a permission?
</details>

<details><summary>Hint 3 — the star</summary>

2 million likes in 10 minutes are about 3,300 per second for *one* photo. If every like updates the same row and holds its lock for 2 ms, how many fit into a second?
</details>

<details><summary>Hint 4 — the key idea</summary>

Keep two things apart: the **fact** ("Ana likes photo 7", exact, one row each) and the **number** (12,408, derived, may be a few seconds old). Facts for different users never touch the same row. The number can then be updated once per second, whatever the load.
</details>

## Reference outline

<details><summary>Reference outline (open after your attempt)</summary>

**1. Estimates** (1 day ≈ 10⁵ s, peak = 3 × average, decimal units)

| Quantity | Calculation | Result |
|---|---|---|
| Uploads | 20 M ÷ 10⁵ | 200/s, **600/s at peak** |
| Photo views | 10 billion ÷ 10⁵ | 100,000/s, **300,000/s at peak** |
| Feed pages | 300,000 ÷ 10 | 30,000/s at peak → 50 app servers at 600/s each |
| Likes | 2 billion ÷ 10⁵ | 20,000/s, **60,000/s at peak** |
| Stored per photo | original 2 MB + 300 KB + 100 KB + 30 KB | 2.43 MB |
| Storage | 20 M × 2.43 MB | 48.6 TB/day, **17.7 PB/year** before copies; originals are 82 % |
| Delivery, feed size | 300,000 × 100 KB × 8 | **240 Gbit/s at peak** |
| Delivery, original | 300,000 × 2 MB × 8 | 4,800 Gbit/s |
| Image processing | 600/s × 0.5 CPU seconds (assumed) | 300 busy cores, about 500 at 60 % load |
| Photo rows | 20 M × 1 KB | 20 GB/day, 7.3 TB/year |
| Like rows | 2 billion × 50 bytes | 100 GB/day, 36.5 TB/year |

What the numbers decide:
- The right size saves a factor of 20 in bandwidth. It also saves the target: two pictures of 100 KB need 0.16 s at 10 Mbit/s, two originals 3.2 s.
- 240 Gbit/s must come from a CDN. At a hit ratio of 95 % (assumed), 15,000 requests/s and 12 Gbit/s reach our storage.
- 60,000 like inserts per second are far more than one relational node can write. Likes need a partitioned store from the start. Photo rows (600/s) need it later, for size.

**2. API**

```text
POST   /v1/photos            {caption, bytes, checksum}
                             → 201 {photo_id, upload_url (valid 15 min)}
PUT    <upload_url>          the bytes, directly to object storage
GET    /v1/feed?cursor=…     → 10 × {photo_id, author, urls, w, h, preview, likes, liked_by_me}
GET    /v1/users/{id}/photos?cursor=…        profile grid
PUT    /v1/photos/{id}/like      DELETE /v1/photos/{id}/like      (repeating is harmless)
DELETE /v1/photos/{id}
```

**3. Data model**

| Table | Partition key, sort key | Makes cheap |
|---|---|---|
| `photos`: caption, state, w, h, file_key, like_count | `author_id`, `photo_id` descending | the profile grid: one partition, newest first |
| `likes`: created_at | `photo_id`, `user_id` | "insert once"; list who liked |
| `recent_likes` (cache) | `user_id` → set of photo IDs | "did I like these?" with one lookup |

How do we find a photo if we only have its ID? Put the partition into the ID. Instagram showed this in a [talk in 2012](https://media.postgresql.org/sfpug/instagram_sfpug.pdf): a 64-bit ID made of 41 bits of time, 13 bits for the shard and 10 bits for a sequence number. It sorts by time and tells you where to look.

**4. High-level design**

```mermaid
flowchart TD
    P["Phone"] -->|"1. create, like, feed"| A["App servers"]
    P -->|"2. photo, signed URL"| O[("Object storage<br/>17.7 PB per year")]
    P -->|"pictures"| CDN["CDN"]
    CDN -->|"5 % misses"| O
    O -->|"3. file arrived"| Q["Queue"]
    Q --> W["Image workers<br/>500 cores"]
    W -->|"4. sizes"| O
    W -->|"5. ready"| D[("Photo store")]
    W -->|"6. publish"| F["Feed service<br/>case study 04"]
    A --> C[("Cache")]
    C --- D
    A --> L[("Like store")]
    L -->|"changes"| K["Counter job<br/>sums per second"]
    K --> D
```

*Upload path:* steps 1–6. *Viewing path:* the app server gets ten IDs from the feed service, loads the ten photo rows from the cache in one call, and returns text and URLs. The phone loads the pictures from the CDN.

**5. Deep dives**

**5.1 The upload pipeline**

- **States:** `created → uploaded → ready`, or `failed`. The author's phone shows its local file immediately, so nobody waits for step 5.
- **Work per photo:** check that it is really an image and not absurdly large when unpacked; remove hidden data such as the GPS position; run the content check; write three sizes; set `ready`; tell the feed service. If followers got the ID before the sizes existed, they would see broken pictures.
- **Repetition:** a queue may deliver a job twice. File names are computed from the photo's `file_key` and the size, so a second run overwrites the same files with the same content.
- **Lost events:** a job looks for photos that stay in `uploaded` for 5 minutes and queues them again. `created` without a file for 24 hours is deleted.
- *Alternative:* resize during the request. Simpler, but the user waits, and an upload peak takes the feed down with it.

**5.2 Sizes and delivery**

| Option | Storage | First view | Problem |
|---|---|---|---|
| original only | smallest | slow | 20 × the bandwidth |
| all sizes and formats at upload | largest | fast | most files are never requested |
| each size on first request | small | slower once | the work arrives exactly when a photo becomes popular |

*Decision:* create three sizes at upload (1080 pixels wide: 300 KB, feed: 100 KB, grid: 30 KB), because new photos are viewed within minutes. Create rare sizes and newer formats such as [AVIF](https://web.dev/learn/images/avif), which is often smaller than JPEG at the same quality, on first request, and store them.

*Old photos:* interest falls quickly with age; Facebook built a separate "warm" store for this reason ([f4, 2014](https://www.usenix.org/conference/osdi14/technical-sessions/presentation/muralidhar)). After 30 days we move originals, 82 % of the bytes, to a cheaper storage class. They are only needed to create new sizes.

*URLs:* `…/{random file_key}/{size}` never changes its content, so the CDN may keep it for a year. On **delete**, set the state first (feeds and profiles filter it at once), then purge all sizes from the CDN, then delete the files. Repeat the purge until it is confirmed. Copies in browsers live at most one day. **Private accounts** need [signed URLs](../01-fundamentals/05_cdn_and_edge.md) that expire after some minutes; otherwise a leaked link works forever.

**5.3 Likes**

*The fact:* `insert (photo_id, user_id) if it does not exist`. A repeated tap or a retry changes nothing.

*The number:* three ways.

| Way | Good | Bad |
|---|---|---|
| count the rows on every view | always right | reads thousands of rows for one number |
| add 1 to the photo row with each like | simple, exact | one row lock of about 2 ms → at most 500 likes/s per photo; the star needs 3,300 |
| **sum the changes per photo, write once per second** | the hot row gets 1 update/s | up to a few seconds old |

*Decision:* the third. Every *real* change of the like store goes into a log, partitioned by `photo_id`. The counter job adds up one second and writes `+3,300` in one update, then refreshes the cached row. After a crash it could process a batch twice, so it stores its log position **in the same transaction** as the new number. A nightly job recounts photos that changed and reports differences. The second way is a good start for a small app; in 2015 Instagram [kept the count in one database cell per photo](https://www.wired.com/2015/11/how-instagram-solved-its-justin-bieber-problem/) instead of counting rows.

*My own like:* the app shows it immediately. For the next page, `recent_likes` holds the photos I liked in the last 30 days: 600 IDs × 8 bytes ≈ 5 KB per user, 480 GB for all. One lookup answers for all ten photos: 30,000 lookups/s instead of 300,000. For older photos, ask the like store.

**6. Failure modes**

| What breaks | Users see | We do |
|---|---|---|
| image workers | new photos stay "processing"; the feed is fine | queue; alert if the oldest job is older than 10 s; add workers |
| a broken file crashes the worker | one failed upload | after 3 attempts move it to a dead-letter queue, state `failed` |
| counter job | old numbers | nothing is lost; it continues from its stored position |
| one CDN provider | slow or missing pictures | a second provider; the app picks the host name from the API answer |
| star's photo row in the cache | nothing | app servers keep the hottest rows in memory for 1–2 s |

**7. Trade-offs to mention:** three sizes at upload (18 % of the storage) for fast first views; counters that are seconds old for unlimited likes; originals kept forever, because future formats need them.
</details>

## Follow-up questions

<details><summary>1. Designers want a fourth size for all existing photos. How long does it take?</summary>

One year of uploads is 7.3 billion photos. At 0.2 CPU seconds each, 1,000 cores need about 17 days, and all originals must be read from the cheap storage class. Better: create the size on first request and store it.
</details>

<details><summary>2. A user unlikes and likes quickly, on a bad connection. Can the number drift?</summary>

`PUT` and `DELETE` set a state instead of adding something, so repetition is harmless. Late requests can still arrive in the wrong order, so the app numbers its actions per photo and the store ignores older numbers. The counter only counts changes that the store really made.
</details>

<details><summary>3. How would you make scrolling feel instant?</summary>

Send width, height and a tiny blurred preview (some 30 bytes) with the feed data, so the layout doesn't jump. Load the next two or three pictures before they are visible, and ask for the next page when three photos are left.
</details>

<details><summary>4. What changes for users on another continent?</summary>

Pictures already come from a nearby CDN server. The feed data still makes a 150 ms round trip, so place app servers, caches and read copies in several regions. A like from far away then reaches the counter a bit later, which our 10 seconds allow.
</details>

## More practice

- [Case study 15 — Photo sharing](../02-case-studies/15_photo_sharing_instagram.md) — the complete design. Read it after your own attempt.
- [Finding a Needle in Haystack: Facebook's Photo Storage (OSDI 2010)](https://www.usenix.org/conference/osdi10/finding-needle-haystack-facebooks-photo-storage) — why billions of small files are hard for a normal file system.
- [How Instagram Solved Its Justin Bieber Problem (Wired, 2015)](https://www.wired.com/2015/11/how-instagram-solved-its-justin-bieber-problem/) — likes for a star, told without code.
- [Instagram's talk about PostgreSQL (2012, slides)](https://media.postgresql.org/sfpug/instagram_sfpug.pdf) — growing from one database to thousands of logical shards, and the ID scheme.
- [f4: Facebook's Warm BLOB Storage System (OSDI 2014)](https://www.usenix.org/conference/osdi14/technical-sessions/presentation/muralidhar) — cheaper storage for older photos.
