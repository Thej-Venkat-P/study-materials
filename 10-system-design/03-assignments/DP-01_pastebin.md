# DP-01 · Pastebin: text that disappears on time

**Combines:** [01 — Estimation](../01-fundamentals/01_estimation_and_latency_numbers.md) · [05 — CDN and edge](../01-fundamentals/05_cdn_and_edge.md) · [06 — Databases](../01-fundamentals/06_databases_in_system_design.md) · [14 — Security](../01-fundamentals/14_security_fundamentals.md) · [15 — Storage](../01-fundamentals/15_storage_and_data_platforms.md) · Full design problem · Difficulty: easier · ~45 min · updated: 2026-12-26 · [how to use the assignments](assignments.md)

> The [URL shortener](../02-case-studies/01_url_shortener.md) is a close relative. Short codes, collisions and hot links are solved there; use those results in one sentence. New here: the **content** itself, its **expiry**, and pastes that may be read **only once**.

**Prompt.** Design a service where people paste text (code, logs, notes) and get a link to share.

| Assumption | Value |
|---|---|
| New pastes | 4 million per day |
| Views | 10 per paste on average, so 40 million per day |
| Size | 10 KB on average, at most 1 MB |
| Lifetime | chosen by the author: up to 1 day (40 % of pastes), 30 days (40 %), never expires (20 %) |

A paste can't be edited. It is **public** (listed and searchable) or **unlisted** (only people with the link find it). An author can choose **"burn after reading"**: the first reader sees the text, everybody after that sees "gone".

Targets:
- **Latency:** opening a paste takes less than 100 ms at p99, measured at our servers.
- **Expiry:** nobody can open a paste from us later than **1 minute** after its end. The bytes are deleted within **7 days**.
- **Takedown:** a reported paste is unreachable within **5 minutes**, everywhere.
- **Durability:** a confirmed paste isn't lost. **Availability:** 99.9 %.

**Deliver:**
- requirements and what you leave out;
- estimates, and what each number decides;
- the API and the data model;
- one diagram with the write path and the read path;
- deep dives: where the text lives, how expiry works, how "burn after reading" stays correct;
- failure modes and the main trade-offs.

## Rubric

Tick what your answer contains. All basics and most of "solid" is a good interview answer; "strong" is what makes it memorable.

**Basics**
- [ ] States the requirements with numbers: 10:1 reads to writes, 10 KB per paste, and the separate targets for "not readable" and "deleted".
- [ ] Estimates requests per second (average and peak) and storage, with units.
- [ ] Defines create, read and delete in the API, with a size limit and an expiry field.
- [ ] Separates metadata (small, queried) from the text (large, only fetched by key), or defends keeping them together with numbers.

**Solid**
- [ ] Computes storage **per lifetime class** and notices that "never" dominates.
- [ ] Checks the expiry on every read and treats deletion as a separate clean-up.
- [ ] Limits cache lifetimes by the paste's remaining life, and combines them with a purge for takedowns.
- [ ] Writes the text and the metadata in a safe order and says what happens to leftovers.
- [ ] Says from the numbers whether a cache is needed, instead of adding one by habit.

**Strong**
- [ ] Makes "burn" a single atomic step, and says who loses if the network fails at that moment.
- [ ] Knows that a chat program's link preview can burn a paste, and prevents it.
- [ ] Treats foreign text as dangerous: wrong content type, scripts, malware, leaked passwords, guessable links.

## Hints

<details><summary>Hint 1 — a nudge</summary>

Do the storage estimate three times, once for each lifetime. How much data is alive after five years in each group?
</details>

<details><summary>Hint 2 — two meanings of "expired"</summary>

"Nobody can read it" and "the bytes are gone" have different deadlines: one minute and seven days. They don't need the same mechanism. Which of the two can a slow background job do?
</details>

<details><summary>Hint 3 — burn after reading</summary>

Two people click at the same millisecond. Which component can decide that exactly one of them was first? And what does a messenger do with a link *before* any human clicks it?
</details>

<details><summary>Hint 4 — the key idea</summary>

Pastes never change, so copies are never wrong, only **too old**. Give every copy (browser, CDN) a lifetime of min(5 minutes, remaining life of the paste). Then the row in the database is the only place that must know the truth.
</details>

## Reference outline

<details><summary>Reference outline (open after your attempt)</summary>

**1. Estimates** (1 day ≈ 10⁵ s, peak = 3 × average, 1 KB = 1,000 bytes)

| Quantity | Calculation | Result |
|---|---|---|
| Creates | 4 M ÷ 10⁵ | 40/s, **120/s at peak** |
| Views | 40 M ÷ 10⁵ | 400/s, **1,200/s at peak** |
| Outgoing data | 1,200 × 10 KB × 8 | 12 MB/s ≈ **100 Mbit/s at peak** |
| New text | 4 M × 10 KB | 40 GB per day |
| Alive after 5 years: "1 day" | 1.6 M × 1 day × 10 KB | 16 GB |
| Alive after 5 years: "30 days" | 1.6 M × 30 days × 10 KB | 480 GB |
| Alive after 5 years: "never" | 0.8 M × 365 × 5 × 10 KB | **14.6 TB** |
| Metadata | 1.51 billion living rows × 300 bytes | 450 GB |
| App servers | 1,320 ÷ (1,000 × 60 %) = 2.2 → 3, plus 1 spare | **4** |

What the numbers decide:
- 120 writes/s and 1,200 reads/s fit on **one** relational node (a few thousand writes/s, about 10,000 simple reads/s). We need a second copy for safety, not for speed. A Redis cache would solve a problem we don't have.
- Without expiry, five years would need 73 TB instead of 15 TB. Of these 15 TB, 97 % belong to the "never" group.
- 15 TB of text would make backups of that one node slow. The text belongs in object storage (a service that stores files under a key).

**2. API**

```text
POST   /v1/pastes          {text, language, visibility, expires_in, burn}
                           Idempotency-Key: …   (a retry creates no second paste)
                           → 201 {id, url, delete_token}     413 if larger than 1 MB
GET    /v1/pastes/{id}     → 200 {metadata, text}            404 unknown, 410 gone
POST   /v1/pastes/{id}/reveal   → 200 {text} once, then 410  (burn pastes only)
DELETE /v1/pastes/{id}     with the delete_token → 204
GET    /v1/pastes?visibility=public&cursor=…    newest public pastes
```

**3. Data model**

```sql
CREATE TABLE pastes (
  id          VARCHAR(22) PRIMARY KEY,   -- random, see 5.4
  body_key    TEXT NOT NULL,             -- e.g. '30d/2026-12-26/k3Zp…'
  size_bytes  INT NOT NULL,
  language    TEXT,
  visibility  TEXT NOT NULL,             -- public | unlisted
  state       TEXT NOT NULL,             -- active | burned | removed
  burn        BOOLEAN NOT NULL,
  token_hash  BYTEA NOT NULL,            -- hash of the delete token
  created_at  TIMESTAMPTZ NOT NULL,
  expires_at  TIMESTAMPTZ                -- NULL = never
);
CREATE INDEX ON pastes (expires_at) WHERE expires_at IS NOT NULL;
CREATE INDEX ON pastes (created_at) WHERE visibility = 'public' AND state = 'active';
```

**4. High-level design**

```mermaid
flowchart TD
    U["Browser"] -->|"view"| CDN["CDN<br/>max 5 min"]
    U -->|"create, reveal, delete"| LB["Load balancer"]
    CDN -->|"miss"| LB
    LB --> A["Paste service<br/>4 servers"]
    A -->|"1. text"| O[("Object storage<br/>15 TB")]
    A -->|"2. row"| D[("Database<br/>+ standby copy")]
    A -->|"3. event"| Q["Queue"]
    Q --> S["Scanner<br/>malware, secrets"]
    S -->|"block"| D
    S -->|"purge"| CDN
    D -->|"expired rows"| J["Clean-up job"]
    J -->|"delete"| O
```

*Write path:* store the text under a new key, then insert the row, then answer. The scanner works later. *Read path:* the CDN answers if it can. Otherwise the service reads the row, checks `state` and `expires_at`, fetches the text and answers with a cache lifetime.

**5. Deep dives**

**5.1 Where does the text live?**

| Option | For | Against |
|---|---|---|
| in the database row | one write, one transaction | 15 TB in the most expensive storage, slow backups |
| in object storage | cheap, durable, grows without work | two systems, one more round trip per read |
| small texts in the row, large ones outside | fast for most pastes | two code paths |

*Decision:* object storage for all texts. The order matters: **text first, row second**. If the service crashes in between, an unused object remains, which nobody can see and the clean-up job deletes. The other order could leave a link that leads to nothing.

**5.2 Expiry in three layers**

1. **On read (exact).** If `now > expires_at`, answer `410`. This works to the second and needs no job.
2. **In copies.** Send `Cache-Control: max-age = min(300, seconds left)`. No CDN or browser copy outlives the paste. After a takedown we also purge the CDN; if the purge gets lost, the copy disappears after 5 minutes anyway.
3. **Deletion (slow).** 3.2 million pastes expire per day, 32 per second. The object key starts with the lifetime class, so a storage rule "delete everything under `30d/` after 30 days" does the bulk of the work. Such rules run late: Amazon S3 [removes expired objects asynchronously](https://docs.aws.amazon.com/AmazonS3/latest/userguide/lifecycle-expire-general-considerations.html) and warns of a delay (docs read in December 2026). That is fine for a 7-day target and useless for a 1-minute target. Our own daily job deletes old rows and looks for forgotten objects.

**5.3 Burn after reading**

Exactly one reader may win, so one atomic statement decides. The service loads the text first, then runs it:

```sql
UPDATE pastes SET state = 'burned'
WHERE id = :id AND state = 'active' AND (expires_at IS NULL OR expires_at > now());
```

One changed row means "you were first": send the text, then delete the object. Zero rows means `410`. Such pastes get `Cache-Control: no-store`.

- **Robots.** Messengers and mail scanners open links to show a preview. So `GET` only shows a page with the button "Show once", and the button sends the `POST …/reveal`. The open-source project PrivateBin asks for a [confirmation for the same reason](https://github.com/PrivateBin/PrivateBin/wiki/Encryption-format).
- **A lost answer.** If the connection breaks after the update, the text is gone and nobody has read it. The alternative, burning after the browser confirms, could show it twice. *Decision:* burn first. For a secret, "maybe never" is better than "maybe twice", and the author can send it again.

**5.4 Dangerous text**

- **Guessing.** Public pastes get 8 random base62 characters. Among 1.5 billion living pastes, one guess in about 145,000 would hit; at 1,000 guesses per second that is one every 2–3 minutes. So unlisted pastes get **22 characters** (131 random bits). An unlisted link is still not a login: GitHub says the same about its [secret gists](https://docs.github.com/en/get-started/writing-on-github/editing-and-sharing-content-with-gists/creating-gists).
- **Scripts.** Escape the text in the page. Serve the raw view as `text/plain` with `X-Content-Type-Options: nosniff`, from a separate domain without login cookies.
- **Abuse.** [Limit creates](../01-fundamentals/11_rate_limiting.md) per address, scan for malware and passwords, offer a report button.

**6. Failure modes**

| What breaks | Users see | We do |
|---|---|---|
| database primary | no new pastes for a minute; cached ones still open | promote the standby; it copies synchronously, so no confirmed paste is lost |
| object storage | errors for pastes that the CDN doesn't have | short timeout, clear message, retry creates with the same [idempotency key](../01-fundamentals/10_api_design.md) |
| scanner | nothing | the queue grows; alert on the age of its oldest message |
| clean-up job stops | nothing, but we break the 7-day promise | alert if any expired object is older than 3 days |
| CDN purge fails | a removed paste lives on | at most 5 minutes, because of the short lifetime |

**7. Trade-offs to mention:** short CDN lifetimes (more misses) for reliable takedowns; one database (simple) instead of a partitioned store, until rows reach a few terabytes; burn first (may lose a text) instead of burn after confirmation (may show it twice).
</details>

## Follow-up questions

<details><summary>1. A paste gets 5 million views in one hour. What happens?</summary>

That is about 1,400 views per second, more than our normal peak. The CDN takes them: with 100 edge locations and a lifetime of 300 seconds, about 100 ÷ 300 = 0.3 requests per second reach us.
</details>

<details><summary>2. "Never" costs 97 % of the storage. What would you offer the product manager?</summary>

Change the promise: "kept until nobody has opened it for one year". Store a `last_viewed_on` date, updated at most once per day and paste. Compression also helps, since text often shrinks to a third or less.
</details>

<details><summary>3. Could you build it so that even you can't read the pastes?</summary>

Yes. The browser encrypts the text and puts the key behind the `#` in the link; browsers don't send that part to the server. The price: no search, no malware scan, no language detection on the server, and a lost link can't be recovered. PrivateBin works like this.
</details>

<details><summary>4. The traffic grows 20-fold. What breaks first?</summary>

2,400 writes and 24,000 reads per second. Reads exceed one node, so now a cache for metadata or read copies are justified. The writes come close to the limit, and rows grow to 9 TB in five years. Partition the table by a hash of `id`, because nearly every query has the id.
</details>

## More practice

- [System Design Primer — Pastebin solution](https://github.com/donnemartin/system-design-primer/blob/master/solutions/system_design/pastebin/README.md) — the classic version with smaller numbers; compare its key generation with random codes.
- [PrivateBin](https://github.com/PrivateBin/PrivateBin) — an open-source pastebin whose server can't read the content.
- [Amazon S3 — expiring objects](https://docs.aws.amazon.com/AmazonS3/latest/userguide/lifecycle-expire-general-considerations.html) — what a storage rule promises, and what it doesn't.
