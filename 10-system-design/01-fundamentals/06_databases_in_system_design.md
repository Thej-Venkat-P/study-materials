# Databases in system design — let the questions choose the store

**10 · System design › Fundamentals · Lesson 06** · ~80 min · Level: Core · Prerequisites: [lesson 04 — Caching](04_caching.md), [Indexes and query performance](../../02-core-cs/01-databases/10_indexes_and_query_performance.ipynb), [NoSQL fundamentals](../../02-core-cs/01-databases/13_nosql_fundamentals.md) · updated: 2026-12-26

> **Assignment:** [SD-06 · Choosing the data stores for a parcel service](../03-assignments/SD-06_databases_in_system_design.md).

## What you'll learn

- Write an **access-pattern table** and derive the store from it, not the other way round.
- Use a **decision matrix** for relational, document, key–value, wide-column, search, columnar and object stores.
- Treat **indexes** and **denormalisation** as purchases: faster reads, paid for with writes.
- Say what **read replicas** can and cannot do, with one formula.
- Size a **connection pool** with Little's law.
- Count the real cost of **a second database**, and spot the *dual-write* bug.
- List what to do **before sharding**, and the signs that it is time.

## Big picture

Imagine you must buy a vehicle. If somebody says "I bought a tractor, now what shall we do with it?", you laugh. But teams say "we use MongoDB, now how do we model this?" every day. The sensible order is: *what* do we carry, *how often*, *how far*, and *what happens when it is late?* Then the vehicle is nearly obvious.

The databases section taught how the vehicles work inside. This lesson is about choosing: in an interview you have about five minutes for it, in a job you live with the answer for ten years.

**Running example.** *Stride* is an app for runners. A phone records a run with one GPS point per second. Friends see the run in a feed and give a thumbs-up, a "kudos". There are 10 million accounts and 2 million daily users. Rates use 1 day ≈ 10⁵ s and peak = 3 × average.

| # | Access pattern | Per day | Average → peak | What it needs |
|---|---|---|---|---|
| 1 | Save a finished run | 1 million | 10/s → 30/s | never lost |
| 2 | Save its GPS points (3,600 per run) | 3.6 billion | **36,000/s → 108,000/s** | never lost |
| 3 | Open one run: details and map | 40 million | 400/s → 1,200/s | fast; the whole track at once |
| 4 | Open the feed: 20 latest runs of the people I follow | 20 million | 200/s → 600/s | may be some seconds old |
| 5 | Give a kudos | 10 million | 100/s → 300/s | one per person and run |
| 6 | Find people and clubs by name | 2 million | 20/s → 60/s | typo-tolerant is nice |
| 7 | Pay for a subscription | 100,000 | 1/s → 3/s | exact, auditable |
| 8 | "How did average pace change per country?" | a few | — | minutes are fine |

This table is the most useful thing you can draw in the first ten minutes of a design. Everything below is read from it.

## 1. From access patterns to a store

Four questions about each row decide most of it:

1. **By what key is it read?** One known key, a range, or any combination of filters?
2. **What must change together?** That is the transaction boundary.
3. **How many, how big, how fast?** Compare with one node: a few thousand writes per second, about 10,000 simple indexed reads per second.
4. **How wrong may it be, and for how long?**

Then the matrix. "Weak at" matters more than "strong at", because it is what you will suffer from.

| Family | Strong at | Weak at | Take it when |
|---|---|---|---|
| **Relational** (PostgreSQL, MySQL) | transactions, joins, new questions later | writes beyond one node | default; money, relations, unknown future queries |
| **Document** (MongoDB) | one read returns a whole nested object | joins, rules across documents | records are self-contained and vary in shape |
| **Key–value** (Redis, DynamoDB) | huge rates by exact key | any question without the key | sessions, counters, carts, known lookups |
| **Wide-column** (Cassandra, ScyllaDB) | very many writes, reads by partition in sorted order | queries you didn't plan, transactions | event histories, messages, sensor data |
| **Search** (Elasticsearch, OpenSearch) | words, typos, ranking, filters | being the source of truth | a *copy* of data that people search |
| **Columnar / warehouse** (ClickHouse, BigQuery) | sums over billions of rows | single-row reads and updates | reports and analytics, also as a copy |
| **Object storage** (S3 and others) | cheap, durable, any size | changing a part, searching inside | files, images, archives, large blobs |

How each family works is in [NoSQL fundamentals](../../02-core-cs/01-databases/13_nosql_fundamentals.md); object storage and warehouses come back in [lesson 15](15_storage_and_data_platforms.md) — storage and data platforms.

```mermaid
flowchart TD
    A["One access pattern"] --> B{"Large file or blob,<br/>read as a whole?"}
    B -->|"yes"| OBJ["Object storage,<br/>key kept in the database"]
    B -->|"no"| C{"Needs transactions, joins<br/>or open questions?"}
    C -->|"yes"| D{"Fits one primary<br/>for the next 2 years?"}
    D -->|"yes"| SQL["Relational"]
    D -->|"no"| DSQL["Sharded or<br/>distributed SQL"]
    C -->|"no"| E{"Always read by<br/>one known key?"}
    E -->|"yes"| KV["Key-value, document<br/>or wide-column"]
    E -->|"no"| F["Keep the truth in a main store,<br/>add a search or<br/>analytics copy"]
```

**A default, not a religion.** Start relational unless the table shows a row that breaks it. The reason is question 1: most young products don't know their queries yet, and SQL answers questions that you didn't plan. A key–value or wide-column model is fast exactly because it answers *only* the planned ones.

## 2. The model can matter more than the product

Row 2 looks like a disaster: 108,000 points per second at peak. A relational node takes a few thousand writes per second. The table would grow by 1.3 trillion rows per year. The reflex is "we need Cassandra".

Look at the access pattern again. A run arrives **once**, complete, when the runner presses stop. It is read **as a whole**, to draw a map. Nobody asks for "point 1,204". So the unit of storage is not the point but the track:

| | One row per point | One file per run |
|---|---|---|
| Writes at peak | 108,000/s | **30/s** |
| Size | 40 bytes + row overhead and index | 3,600 × 40 B = 144 KB, less when compressed |
| Volume | 144 GB per day | 144 GB per day (52.6 TB per year), on cheap storage |
| "Show the map" | range read of 3,600 rows | one read by key |
| "All runs through this street" | possible with a spatial index | not possible: needs a separate process |

The file goes to object storage under `tracks/{run_id}`. The relational row of the run holds the key and a summary: distance, time, start point, a simplified line for the feed picture. The problem is gone, and no new database was needed.

**What just happened:** we changed the *grain* of the data until the rate fitted. Before you pick a bigger engine, ask: "Do I read it in the same pieces in which I write it?" The last row of the table is the price: if a product feature asks about single points, you need another copy of the data, built for that question.

After this step, the relational database gets 30 + 300 + 3 ≈ **333 writes per second** at peak and about **1,860 reads per second**. One node can do that.

## 3. Indexes: buy only what a query pays for

[Indexes](../../02-core-cs/01-databases/10_indexes_and_query_performance.ipynb) turn a full scan into a few page reads. At design level they are a purchase with three prices.

**Write price.** One `INSERT` writes the table *and every index*. Suppose the kudos table has a primary key and two more indexes. That is four structures per insert: 300 kudos per second become 1,200 structure updates.

**Space price.** Kudos grow by 3.65 billion rows per year. At about 40 bytes per entry, *each* index adds 146 GB per year.

**Memory price.** An index is fast while the used part is in memory. A memory read takes about 100 ns, an SSD read about 100 µs, a thousand times more. When the active part of data and indexes outgrows memory, latency jumps although nobody changed the code. Watch this limit: it usually comes *before* the disk is full.

So derive indexes from the access-pattern table, and write the query next to each one:

| Index | Serves | Remark |
|---|---|---|
| `runs(user_id, started_at DESC)` | profile page, rebuilding a feed | equality first, then the sort order |
| `kudos(run_id, user_id)` unique | "who liked it", "one per person" | one index does both jobs, and is the primary key |
| `users(lower(name))` | row 6, prefix search | enough for 60 searches per second |
| ~~`runs(country)`~~ | only row 8 | no: analysts get their own copy |

If you can't name the query, don't create the index. If a query has no index, say so in the design: "this one scans; it runs once a night".

## 4. Denormalisation: pay on write or on read

**Normalised** data stores each fact once ([normalisation](../../02-core-cs/01-databases/09_normalization.md)). **Denormalised** data stores a copy or a pre-computed result where it is read. The question is always: how often is it read, how often does it change, and how many copies must change with it?

**Example 1: the kudos count.** The feed shows 20 runs with their counts. Counting on read means 600 × 20 = 12,000 counts per second at peak. Storing `kudos_count` in the run's row means one extra update per kudos: 300 per second. Store it. Three things come with the copy:

- The insert and the counter update must happen in **one transaction**, or the count drifts.
- A star's run may get a hundred kudos per second. All of them update **one row**, and each transaction waits for the lock of the one before. Collect them for a second and add them in one step, or split the counter into several rows.
- Repair it: a nightly job recounts and corrects.

**Example 2: the feed.** Assume each user follows 200 people and has 200 followers.

| | Build on read | Build on write |
|---|---|---|
| What happens | look up the latest runs of 200 people, merge | put the run's id into 200 followers' lists |
| Work per day | 20 M opens × 200 = **4 billion** lookups | 1 M runs × 200 = **200 million** inserts |
| Peak | 120,000 lookups/s | 6,000 inserts/s |
| Weak point | every open is slow | someone with 5 million followers |

Reads win by 20 to 1, so build on write. But 6,000 inserts per second is too much for our one database. The lists are short, simple and can be rebuilt, so they fit a key–value store such as Redis (about 100,000 simple operations per second per node). The celebrity problem has its own case study: [news feed](../02-case-studies/04_news_feed.md).

**Rule:** denormalise when reads outnumber writes × copies clearly, when you know **who repairs** the copy, and when a short disagreement hurts nobody. Never for rows like number 7: an account balance has one home.

## 5. Read replicas: what they can and can't do

A **read replica** receives every change from the primary and answers reads. (Mechanics: [Replication, sharding and scaling](../../02-core-cs/01-databases/15_replication_sharding_and_scaling.md).) Two facts drive the design.

**Replicas repeat all writes.** If applying the writes takes a share *w* of a node's capacity, each replica has only 1 − *w* left for reads:

```text
read capacity ≈ replicas × (1 − w) × capacity of one node
```

| Share of a node used by writes | Read capacity of 5 replicas |
|---|---|
| 10 % | 4.5 nodes |
| 30 % | 3.5 nodes |
| 60 % | 2 nodes |
| 90 % | 0.5 node |

**What just happened:** replicas are great while writes are few. When the primary drowns in writes, its replicas drown in the same writes. No number of replicas fixes that. Only fewer writes or splitting the data do.

**Replicas lag.** So decide per access pattern where it may read:

| Read from a replica | Read from the primary |
|---|---|
| other people's runs, feeds, profiles, search | my own run directly after I saved it |
| exports and reports (on a *separate* replica) | subscription state when we charge or unlock |

A replica is no backup either: it copies a wrong `DELETE` within a second. How users experience lag, and how to hide it, is section 1 of [lesson 07](07_replication_partitioning_consistent_hashing.md).

This simple shape goes further than most people think. In January 2026, OpenAI reported that ChatGPT's main PostgreSQL ran on **one primary** with nearly 50 read replicas, serving millions of queries per second. New write-heavy workloads went to other, sharded systems ([Scaling PostgreSQL](https://openai.com/index/scaling-postgresql/)).

## 6. Connection pooling: the smallest fix with the biggest effect

Each PostgreSQL connection is a server process with its own memory. The default maximum is typically [100 connections](https://www.postgresql.org/docs/current/runtime-config-connection.html). Stride has 40 app servers with 50 threads each: up to **2,000** connections, nearly all idle. How many are busy at one moment? **Little's law** answers:

```text
busy connections = queries per second × time per query
                 = 2,193 × 0.004 s ≈ 9
```

Nine! A **pooler** (PgBouncer, or the pool inside your driver) lets 2,000 clients share a few dozen real connections.

```mermaid
flowchart LR
    A1["App server 1<br/>50 threads"] --> P["Pooler<br/>2,000 client connections"]
    A2["App server 2<br/>50 threads"] --> P
    A3["App servers 3 to 40<br/>50 threads each"] --> P
    P -->|"40 server connections"| DB[("Primary")]
    P -->|"40 server connections"| R[("Replica")]
```

- **How big?** Begin near twice the number of CPU cores of the database, then measure ([PostgreSQL wiki](https://wiki.postgresql.org/wiki/Number_Of_Database_Connections)). A bigger pool often makes the database *slower*, because processes fight for the same cores and locks.
- **It protects you on a bad day.** If queries slow from 4 ms to 400 ms, Little's law asks for 877 busy connections. A pool of 40 says no: requests wait in the application, time out there, and the database survives. Set that timeout.
- **It has a catch.** In *transaction* mode the pooler gives you a different server connection for each transaction. Whatever belongs to a session breaks: `SET`, `LISTEN`, session advisory locks ([feature table](https://www.pgbouncer.org/features.html)).

## 7. A second database is a second pet

Using several stores, each for what it does best, is called **polyglot persistence**. In a diagram each one is a small cylinder. In reality it needs backups that somebody has restored, upgrades, monitoring, access rules, people who understand it at 3 a.m., and a way to stay in step with the others. That last point causes the classic bug, the **dual write**:

```mermaid
sequenceDiagram
    participant App
    participant DB as Database
    participant S as Search index
    App->>DB: save club "Lisbon Runners"
    DB-->>App: committed
    Note over App: the process crashes here
    App--xS: index the club (never sent)
    Note over DB,S: club exists, nobody can find it
```

Swapping the order doesn't help; then the index may contain a club that was never saved. No transaction covers both systems. The cure: write to **one** store, the *source of truth*, and derive the others from its stream of changes. The stream can be replayed after a crash. (How: the outbox pattern and change data capture, [lesson 09](09_message_queues_and_streaming.md) — message queues and streaming.) Two rules follow:

1. Every fact has exactly one source of truth.
2. Every derived store can be **deleted and rebuilt**. Try it before you need it.

**Ask first whether you need the second store at all.** PostgreSQL alone offers JSON documents, full-text search, a simple job queue and (as an extension) vector search. Each is weaker than the specialist, and each is free of synchronisation. Stride's 60 name searches per second stay in PostgreSQL. A search engine is worth its keep when search *is* the product.

## 8. Before you shard

**Sharding** splits one table over several primaries. It is the only tool here that multiplies *write* capacity, and the most expensive one to undo. Joins and transactions across shards become hard or impossible, unique constraints hold only within a shard, and every schema change runs many times. So climb this ladder first:

| Step | Fixes | Stops helping when |
|---|---|---|
| 1. Fix the worst queries, add the missing index, stop N+1 loops | CPU, latency | the top queries are all good |
| 2. Pool connections | connection storms | few busy connections, still slow |
| 3. Cache hot reads | repeated reads | the misses alone are too many |
| 4. Bigger machine | everything, for a while | the largest machine is near |
| 5. Read replicas | read load | writes fill the node (section 5) |
| 6. Move bulk out: blobs, old rows, logs | size, memory, write rate | the core tables alone are too big |
| 7. **Vertical split**: groups of tables on their own servers | writes, size | one *single* table is too big |
| 8. **Shard**, or move to distributed SQL | writes, size | — |

Real order of events at Figma ([2024](https://www.figma.com/blog/how-figmas-databases-team-lived-to-tell-the-scale/)): one large PostgreSQL in 2020; then caching, replicas and a dozen vertical splits by the end of 2022; then sharding, first shipped in September 2023 after about nine months of work.

**Signs that step 8 is near:** the primary runs above half of its measured write limit and grows steadily; one table is so big that index builds, vacuum or restores take longer than you can accept; steps 1–7 are done. Begin early, because the project takes months. For Stride: 333 writes per second now. If they triple every year, they reach about 3,000 per second in two years. So the plan is: no sharding now, but **choose the future shard key today** (`user_id`) and put it into every big table.

**Distributed SQL** (Spanner, CockroachDB, YugabyteDB and others) does the sharding for you and keeps transactions. You pay with latency, because every commit needs an agreement between several machines ([lesson 08 — Consistency, CAP and consensus](08_consistency_cap_and_consensus.md)), and with a new system to learn. For a new product that *will* need many regions it can be the simpler path. As a rescue for an overloaded database it is a migration like any other.

## Visualize it

Stride, at today's size. Whatever a thick arrow points to could be deleted and rebuilt:

```mermaid
flowchart TD
    APP["App servers"] --> POOL["Pooler"]
    POOL -->|"writes, own data"| PG[("PostgreSQL primary<br/>users, runs, kudos, payments")]
    POOL -->|"other reads"| RR[("2 read replicas")]
    PG -->|"replication"| RR
    APP -->|"track files"| OBJ["Object storage<br/>144 GB per day"]
    APP --> RED[("Redis<br/>feed lists, cache")]
    PG ==>|"change stream"| W["Feed worker"]
    W ==> RED
    PG ==>|"nightly export"| DWH[("Analytics store<br/>row 8")]
```

*Reading the diagram:* there are two places of truth: the primary for facts, and object storage for tracks. The app writes to them directly. The feed worker and the analytics store live from what the primary publishes, so they can be late but not wrong forever. Search is missing on purpose. When a new box is proposed, ask which of the eight rows in the first table needs it.

## Common mistakes

- **Naming the product first.** "We'll use Cassandra" before the access patterns → write the table, then choose.
- **"NoSQL because it scales."** Scaling needs a key that spreads the load. Without one, a wide-column store has hot partitions and no joins → check the key first.
- **One row for each tiny event, by reflex.** → Ask in which pieces the data is read; store that piece.
- **An index for every column, just in case.** Writes slow down, memory fills up → one index per named query, and drop the unused ones.
- **Raising `max_connections` when connections run out.** The database gets slower → add a pooler, and find out why queries take so long.
- **Sharding as the first idea.** It costs months and takes joins away → climb the ladder.

## Interview corner

**Q1. SQL or NoSQL for this system? How do you decide?**

<details><summary>Answer</summary>

"From the access patterns. I list the main reads and writes with rates, sizes and freshness. If the data is relational, needs transactions, or the queries aren't known yet, I take a relational database; one node handles a few thousand writes and about 10,000 simple reads per second. I choose a key–value or wide-column store for a pattern that is always read by one key and exceeds one node, and I say what I lose: ad-hoc queries and transactions across keys." Decide per pattern, not for the whole system.
</details>

**Q2. The database is slow. Walk me through what you do before sharding.**

<details><summary>Answer</summary>

Measure first: which queries take the most total time, CPU or disk or locks or connections? Then the ladder: fix queries and indexes, pool connections, cache hot reads, use a bigger machine, add replicas if reads dominate, move blobs and old rows out, split table groups onto separate servers. Shard only when a single table's writes or size exceed a node, and start months before that.
</details>

**Q3. You add five read replicas and nothing gets better. Why?**

<details><summary>Answer</summary>

Possible reasons: the bottleneck is writes, and each replica replays all of them; the reads still go to the primary because the application was never told to use replicas; the slow part is one bad query, which is just as slow on a replica; or the replicas lag so much that they were taken out of rotation. Check the share of capacity that writes use, and the routing.
</details>

**Q4. When is denormalisation the right choice?**

<details><summary>Answer</summary>

When reads clearly outnumber the writes multiplied by the number of copies, when a short disagreement is harmless, and when there is a clear owner that updates and repairs the copy. Example: a like count in the post's row, updated in the same transaction and recounted at night. Not for balances or permissions, where a wrong copy does damage.
</details>

**Q5. How large should the connection pool be?**

<details><summary>Answer</summary>

Busy connections = queries per second × time per query (Little's law). 2,000 queries per second at 5 ms need 10. Real pools start at about twice the database's CPU cores. All app servers together must stay under the limit, so with many servers put a shared pooler in the middle. A small pool also acts as a brake when the database slows down.
</details>

## Exercises

### Exercise 1 — pick the store (easy)

Choose a store for each and give one reason: (a) shopping carts that expire after 7 days; (b) bank transfers; (c) 10 years of PDF invoices; (d) temperature readings from 200,000 sensors, one per second each, always read as "sensor X, last 24 hours"; (e) the monthly revenue report.

<details><summary>Solution</summary>

- (a) **Key–value** (Redis with a TTL, or DynamoDB): read by one key, expiry built in.
- (b) **Relational**: two rows must change together, and auditors ask unplanned questions.
- (c) **Object storage**, with the metadata (customer, month, object key) in the relational database.
- (d) **Wide-column or time-series**: 200,000 writes per second are far beyond one relational node, and the read has one key (sensor) and a time range.
- (e) A **columnar** store or a replica: a big sum that mustn't disturb the primary.
</details>

### Exercise 2 — is the replica plan enough? (medium)

A primary handles 10,000 simple operations per second. Today: 2,000 writes and 7,000 reads per second (count one write as one operation). The team plans 3 replicas and wants to move all reads there. What is the read capacity? What happens when all traffic doubles, and when it grows four-fold?

<details><summary>Solution</summary>

- **Today:** w = 20 %. 3 × 0.8 × 10,000 = **24,000 reads/s** for 7,000: comfortable.
- **Double:** 4,000 writes, w = 40 %, capacity 18,000 for 14,000 reads: still fine, about 78 % busy. One lost replica would leave 12,000: too little. Add a fourth.
- **Four-fold:** 8,000 writes, w = 80 %. Each replica has 2,000 left, 6,000 in total for 28,000 reads. Even 14 replicas would only just do, and the primary is at 80 % from writes alone. This is the point where writes must be reduced or split.
</details>

### Exercise 3 — count or store? (medium)

A forum shows the number of replies next to each of the 50 threads on a page. The page is opened 400 times per second; 20 replies are written per second. (a) Compare the work for counting on read and storing the count. (b) Name one thing that can go wrong with the stored count, and the fix.

<details><summary>Solution</summary>

(a) On read: 400 × 50 = 20,000 counts per second. Stored: 20 extra updates per second, a thousand times less.

(b) *Drift:* a reply is deleted by a moderator, but the code path forgets the counter. Do both in one transaction or a database trigger, and recount at night. Also possible: *lock waiting* when one thread gets very many replies at once; then batch the increments.
</details>

### Exercise 4 — review a colleague's design (hard)

"Our recipe app has 50,000 daily users. Recipes are in MongoDB, users in PostgreSQL, ingredients in Neo4j, search in Elasticsearch, ratings in Cassandra, sessions in Redis. The API writes to the stores one after the other." Write your review: the rates (assume 20 reads and 1 write per user and day), the risks, and your proposal.

<details><summary>Solution</summary>

**Rates.** 1 million reads per day = 10/s (30/s at peak), 50,000 writes per day = 0.5/s. One small PostgreSQL server handles this hundreds of times over.

**Risks.** Six systems to back up, upgrade and understand. Sequential writes to several stores are dual writes: each crash leaves them different. "Recipes by users I follow, with their ratings" now needs a join across three databases, written by hand.

**Proposal.** PostgreSQL for all facts: users, recipes (a JSONB column for flexible steps), ingredients and ratings as normal tables. Its full-text search for search. Sessions in PostgreSQL or Redis. Add a specialist only when a measured pattern needs it; the first candidate is the search engine, fed from changes. Migrate store by store, beginning with Cassandra and Neo4j, which give the least here.
</details>

## Recap

- List the access patterns with rates, sizes and freshness; the store follows from them. Relational is the default.
- Change the grain before the engine: 108,000 points per second became 30 files per second.
- An index costs writes, space and memory. Name the query it serves.
- Denormalise when reads beat writes × copies, and decide who repairs the copy.
- Replicas add reads, never writes: capacity ≈ replicas × (1 − w).
- Busy connections = rate × duration. Use a small pool and a timeout.
- One source of truth per fact; all other stores must be rebuildable from it.
- Shard last, but choose the shard key early.

## Go deeper

- [Scaling PostgreSQL to power 800 million ChatGPT users](https://openai.com/index/scaling-postgresql/) — pooling, replicas, caching and rate limits on one primary, in a real system.
- [How Figma's databases team lived to tell the scale](https://www.figma.com/blog/how-figmas-databases-team-lived-to-tell-the-scale/) — from vertical splits to sharding, and why the team stayed with PostgreSQL.
- [Use The Index, Luke](https://use-the-index-luke.com/) — the best free book on designing indexes from queries.
- [HikariCP — About pool sizing](https://github.com/brettwooldridge/HikariCP/wiki/About-Pool-Sizing) — why small pools win, with experiments.
- [Martin Fowler — Polyglot persistence](https://martinfowler.com/bliki/PolyglotPersistence.html) — the short text that made the term popular, including its warnings.
- [AWS — Choosing a database](https://docs.aws.amazon.com/decision-guides/latest/databases-on-aws-how-to-choose/databases-on-aws-how-to-choose.html) — a vendor's decision table; compare it with section 1.

**Next:** [lesson 07 — Replication, partitioning and consistent hashing](07_replication_partitioning_consistent_hashing.md).
