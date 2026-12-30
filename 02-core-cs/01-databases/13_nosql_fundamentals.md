# NoSQL fundamentals — the other families of databases and when each one earns its place

**02 · Core CS › Databases · Lesson 13** · ~90 min · Level: Core · Prerequisites: [lesson 01 — What is a database?](01_what_is_a_database.md), [lesson 02 — Relational model and keys](02_relational_model_and_keys.ipynb), [lesson 09 — Normalization](09_normalization.md), [lesson 11 — Transactions and concurrency](11_transactions_and_concurrency.md), [lesson 12 — Database design case study](12_database_design_case_study.md) · updated: 2026-11-13

> **Companion lab:** [`13_nosql_fundamentals_lab.ipynb`](13_nosql_fundamentals_lab.ipynb) — no NoSQL server needed: dicts as documents, a dict as a key–value store with expiry, a graph as an adjacency list, and a toy "replicas disagree" demo of eventual consistency.

## What you'll learn

- Explain **why** NoSQL systems appeared and what "NoSQL" does and does not mean.
- Describe the data shape, strengths and weaknesses of the four main families: **key–value, document, wide-column and graph** — and name a product for each.
- State the **CAP theorem** correctly (a choice during a network partition) and contrast **ACID** with **BASE**.
- Define **eventual consistency** and recognise when it is acceptable.
- Know the "specialist" stores — **search, time-series, vector** — and what problem each solves.
- **Choose** a database for a concrete workload, and explain **polyglot persistence** and its costs.

## Big picture

Until the early 2000s "database" nearly always meant a relational database on one big server. Then web companies hit limits: more users than one machine could serve, data that did not fit neat rows, and a need to stay up even when parts of the system failed. They built their own stores, published the designs (Google's Bigtable, Amazon's Dynamo), and an ecosystem followed.

An analogy: a relational database is a **well-run filing office** — every form has a fixed layout, clerks check each form against the rules, and two clerks never edit the same form at once. NoSQL stores are **specialist tools**: a coat-check (hand over a ticket, get your coat back, extremely fast), a folder of loose documents (each one self-contained), a warehouse with a huge shelving system (add more shelves, keep stocking), a map of connections (who knows whom). None replaces the filing office; each is better at one job.

| | Relational (lessons 01–12) | NoSQL (this lesson) |
|---|---|---|
| Data shape | Tables of rows with a fixed schema | Key–value pairs, documents, wide rows, graphs |
| Query style | Declarative SQL, ad-hoc joins | Often by key or by the access patterns you designed for |
| Scaling | Mostly vertical, replicas for reads | Designed to spread data over many machines |
| Consistency | Strong, ACID transactions | Often tunable; sometimes eventual |
| Schema | Enforced by the database | Flexible; enforced by the application ("schema on read") |
| Best when | Data is structured, relationships matter, correctness first | Scale, flexibility, or a very specific access pattern dominates |

**"NoSQL" means "not only SQL"** — a loose label for non-relational stores, not a rejection of SQL. Several of them now offer SQL-like languages (Cassandra's CQL, DynamoDB's PartiQL), and several relational databases store JSON documents. The boundary is blurry; what matters is the **data model** and the **trade-offs**.

## 1. Why NoSQL appeared

Four pressures, usually in combination:

1. **Scale beyond one machine.** A relational database can be **replicated** for reads, but writes still land on one primary. Spreading *writes* over many machines (partitioning, [lesson 15](15_replication_sharding_and_scaling.md)) is hard when queries join tables and transactions span rows. Stores that give up some of those features can partition naturally.
2. **Flexible and varied data.** Product catalogues where a phone has a "screen size" and a shirt has a "collar size", event streams whose fields change monthly, content with nested structure. Altering a relational schema with a billion rows is slow and risky; a document store accepts a new field today.
3. **Availability and geography.** A shop that must keep accepting orders when a data-centre link breaks, and let users in several continents write to a nearby copy, accepts a weaker consistency in return.
4. **Impedance mismatch and speed of development.** Application code works with objects and nested structures; mapping them onto many tables and back (ORMs) is friction. A document that mirrors the object can be stored and loaded in one operation.

**What just happened:** note that none of these says "SQL is bad". Each says "this *particular workload* is awkward on one relational server". Most systems are still fine on PostgreSQL — and a sensible default is to **start relational and adopt a specialist store when a measured need appears**.

### The price: what you give up

Every design choice that enabled scale removed something: usually **joins**, **multi-row transactions**, **ad-hoc queries** and **uniform constraints**. When you pick a NoSQL store you take over duties the relational database did for free: keeping duplicated data consistent, enforcing the schema in code, planning every query in advance. [Lesson 14](14_nosql_data_modeling.md) is about doing that well.

## 2. The four families

### 2.1 Key–value stores

The simplest model: a giant dictionary. You store a **value** (opaque bytes, a string, a number, sometimes a structure) under a unique **key** and read it back by that key. There are no queries on the value's contents.

```mermaid
flowchart LR
    App["Application"] -->|"GET session:8f3a"| KV["Key-value store"]
    KV --- K1["session:8f3a -> user 42, cart [7, 9]"]
    KV --- K2["rate:ip:203.0.113.5 -> 17 (expires in 40 s)"]
    KV --- K3["feature:dark_mode -> on"]
```

- **Strengths:** extremely fast and simple (often in memory, sub-millisecond), trivially partitioned by key, built-in expiry (TTL), counters, queues and sets in stores such as Redis.
- **Weaknesses:** you can only look things up by key (no "all sessions of user 42" unless you maintain that index yourself), no relationships, limited persistence guarantees in pure caches.
- **Typical uses:** caches, session stores, rate limiters, leaderboards, feature flags, shopping carts (DynamoDB), job queues.
- **Examples (as of November 2026):** **Redis** (and its fork **Valkey**), **Memcached**, **Amazon DynamoDB** (key–value with an optional sort key, [lesson 14](14_nosql_data_modeling.md)), etcd.

Real syntax — *not run here, needs a Redis server*:

```text
SET session:8f3a "user=42" EX 1800      # store with a 30-minute time to live
GET session:8f3a                        # -> "user=42"
INCR rate:ip:203.0.113.5                # atomic counter, returns the new value
ZADD leaderboard 1520 "ana" 1340 "bo"   # sorted set: score + member
ZREVRANGE leaderboard 0 2 WITHSCORES    # top three players
```

**What just happened:** every command names a key. `INCR` is one atomic operation done *inside* the store — the same idea as `SET bal = bal + 1` in [lesson 11](11_transactions_and_concurrency.md) — and `EX` makes the entry disappear on its own, which is why this family is so popular for caches.

### 2.2 Document stores

A **document** is a self-describing, nested structure — in practice JSON (or BSON, a binary JSON). Documents live in **collections**; documents in one collection need not have the same fields. The store understands the structure, so you can **query and index inside** documents.

```mermaid
flowchart TD
    C["Collection: orders"] --> D1["Document 1001"]
    C --> D2["Document 1002"]
    D1 --> F1["customer: Asha"]
    D1 --> F2["items: array"]
    F2 --> I1["pen x2, 1.50"]
    F2 --> I2["ruler x1, 2.00"]
    D2 --> F3["customer: Ben"]
    D2 --> F4["coupon: SPRING"]
```

- **Strengths:** the document mirrors the application object, so one read returns everything a screen needs (no joins); flexible schema; rich queries and secondary indexes; easy horizontal partitioning of whole documents.
- **Weaknesses:** relationships *between* documents are awkward (references are manual); duplicated data must be updated everywhere; multi-document transactions exist in some products but are slower and limited; a flexible schema becomes an undocumented one without discipline.
- **Typical uses:** content management, product catalogues, user profiles, event and log records, mobile-app back ends.
- **Examples (November 2026):** **MongoDB**, **Couchbase**, **Amazon DocumentDB** (MongoDB-compatible API), **Firestore**; also PostgreSQL's `JSONB` columns for document-like data inside a relational system.

Real syntax — *not run here, needs a MongoDB server*:

```javascript
db.orders.insertOne({
  _id: 1001, customer: "Asha", status: "shipped",
  items: [ { sku: "pen", qty: 2, price: 1.5 }, { sku: "ruler", qty: 1, price: 2.0 } ]
})

db.orders.find({ customer: "Asha", "items.sku": "pen" })   // query inside nested array
db.orders.updateOne({ _id: 1001 }, { $set: { status: "delivered" } })
db.orders.createIndex({ customer: 1, status: 1 })
```

**What just happened:** the order and its line items are **one document**, where in [lesson 12](12_database_design_case_study.md)'s relational design they are two tables joined by a key. Reading the order is one lookup; the price of that convenience is that a query like "total quantity of pens sold across all orders" has to open every document's array (or use an aggregation pipeline).

### 2.3 Wide-column stores

Despite the name this is *not* a column-oriented analytics database. A wide-column store organises data as **tables of rows** where each row has a **partition key** (which machine holds it) and a **clustering (sort) key** (the order of rows within the partition). Different rows may have different columns, and a partition can hold millions of rows. The design descends from Google's **Bigtable** paper.

```mermaid
flowchart LR
    subgraph P1["Partition: sensor 7"]
        R1["10:00 -> temp 21.4"]
        R2["10:01 -> temp 21.5"]
        R3["10:02 -> temp 21.7"]
    end
    subgraph P2["Partition: sensor 9"]
        R4["10:00 -> temp 18.0"]
        R5["10:01 -> temp 18.1"]
    end
    Client["Query: sensor 7, 10:00 to 10:02"] --> P1
```

- **Strengths:** huge write throughput, near-linear scaling by adding nodes, no single point of failure (Cassandra is leaderless), fast reads of a **range within one partition** (everything for sensor 7 between two times).
- **Weaknesses:** you must **design the table for each query** — no joins, limited ad-hoc filtering; a badly chosen partition key creates a "hot" machine; consistency is tunable and by default eventual; operating a cluster is work.
- **Typical uses:** time-series and IoT events, messaging inboxes, activity feeds, large-scale write-heavy logs.
- **Examples (November 2026):** **Apache Cassandra**, **ScyllaDB** (Cassandra-compatible, written in C++), **Apache HBase** (Bigtable-style on Hadoop), Google **Bigtable**.

Real syntax (Cassandra Query Language, CQL) — *not run here, needs a Cassandra cluster*:

```sql
CREATE TABLE readings (
    sensor_id  int,
    ts         timestamp,
    temp_c     double,
    PRIMARY KEY ((sensor_id), ts)      -- partition key sensor_id, clustering key ts
) WITH CLUSTERING ORDER BY (ts DESC);

SELECT ts, temp_c FROM readings
WHERE sensor_id = 7 AND ts >= '2026-11-13 10:00:00' AND ts < '2026-11-13 10:05:00';
```

**What just happened:** CQL looks like SQL but `WHERE` must name the partition key; the engine will refuse a query it cannot answer from one partition (without an explicit `ALLOW FILTERING`). The table was shaped by the question "give me one sensor's readings in a time window".

### 2.4 Graph databases

Data is **nodes** (things), **edges** (relationships between them) and **properties** on both. The database stores edges as first-class links, so following a relationship is a pointer jump rather than a join — the cost of "friends of friends of friends" depends on how many nodes you touch, not on table sizes.

```mermaid
flowchart LR
    Asha(("Asha")) -->|"FRIEND"| Ben(("Ben"))
    Ben -->|"FRIEND"| Chen(("Chen"))
    Asha -->|"BOUGHT"| P1["Product: kettle"]
    Chen -->|"BOUGHT"| P1
    Chen -->|"BOUGHT"| P2["Product: teapot"]
```

- **Strengths:** relationship-heavy questions are natural and fast — shortest path, recommendations ("people who bought this also bought"), fraud rings, access-control hierarchies, knowledge graphs.
- **Weaknesses:** harder to partition across machines (connected data resists being split); less suited to bulk aggregations; a smaller ecosystem and skill pool.
- **Examples (November 2026):** **Neo4j** (query language **Cypher**, which inspired the ISO **GQL** standard published in 2024), Amazon Neptune, JanusGraph, ArangoDB (multi-model).

Real syntax (Cypher) — *not run here, needs a graph database*:

```text
MATCH (a:Person {name: "Asha"})-[:FRIEND*1..2]->(f:Person)
RETURN DISTINCT f.name                           // friends and friends of friends

MATCH (me:Person {name: "Asha"})-[:FRIEND]->(:Person)-[:BOUGHT]->(p:Product)
WHERE NOT (me)-[:BOUGHT]->(p)
RETURN p.name, count(*) AS friends_who_bought ORDER BY friends_who_bought DESC
```

**What just happened:** the patterns in parentheses and arrows *draw* the path to find. The `*1..2` means "one or two hops". The same question in SQL needs a self-join per hop or a recursive CTE ([lesson 06](06_subqueries_and_ctes.ipynb)); in a graph store it is the main use case.

### 2.5 Side by side

| | Key–value | Document | Wide-column | Graph |
|---|---|---|---|---|
| Unit of storage | key → value | JSON document | row in a partition | node and edge |
| Query by | key | key, fields inside the document | partition key + clustering range | relationship pattern |
| Joins | none | none (embed or reference) | none | native (traversal) |
| Schema | none | flexible | declared columns, flexible rows | flexible |
| Scales out | trivially | well | very well | with difficulty |
| Typical product | Redis, DynamoDB | MongoDB | Cassandra | Neo4j |
| Reach for it when | lookups by id, caching, counters | self-contained records with varying shape | huge write streams read by partition | the relationships are the question |

## 3. Specialist stores: search, time-series, vector

Three more categories you will meet in practice. They are usually **additional** stores kept in sync with a main database rather than primary ones.

- **Search engines** (Elasticsearch, OpenSearch, Apache Solr): an **inverted index** maps each word to the documents containing it, giving full-text search with ranking, typo tolerance and faceted filters ("laptops under 800, brand X"). Built on Apache Lucene. Poor as a system of record: eventual consistency and weaker durability guarantees than a database.
- **Time-series databases** (InfluxDB, TimescaleDB — which is a PostgreSQL extension, Prometheus): optimised for append-mostly data keyed by time — metrics, sensor readings — with compression, downsampling and retention policies ("keep 1-second data for a week, 1-minute data for a year").
- **Vector databases** (pgvector, Milvus, Qdrant, Pinecone, and vector support inside Elasticsearch and MongoDB): store embeddings — lists of numbers produced by a machine-learning model — and find the **nearest neighbours** of a query vector, the building block of semantic search and retrieval-augmented generation (covered in the Gen AI track of this course). Landscapes like this one change quickly; check each product's current documentation before choosing.

**What just happened:** the three categories share a pattern — a *specific access pattern* (word lookup, time-window scan, nearest neighbour) that a general-purpose table with a B-tree index serves badly, so a specialised index structure is built into the store.

## 4. CAP, ACID and BASE

When data lives on several machines, some **failures are inevitable**: a network link drops, a node crashes. Two messages can no longer cross, and the system is **partitioned** into groups that cannot talk to each other.

### The CAP theorem

Eric Brewer's conjecture, proved by Gilbert and Lynch, says a distributed data store can guarantee at most two of three properties:

- **C**onsistency (in CAP's sense: *linearizability*) — every read sees the most recent write, as if there were one copy of the data.
- **A**vailability — every request to a working node gets a (non-error) response.
- **P**artition tolerance — the system keeps working despite messages between nodes being lost.

The careful reading: **partitions will happen**, so P is not optional. The real choice is *what to do while partitioned*:

```mermaid
flowchart TD
    Part["Network partition:<br/>node B cannot reach node A"] --> Choice{"Request arrives at B"}
    Choice -->|"Refuse or wait"| CP["CP: stay consistent,<br/>give up availability"]
    Choice -->|"Answer from local data"| AP["AP: stay available,<br/>data may be stale or diverge"]
    CP --> CPex["Examples: HBase, etcd, MongoDB with majority reads and writes"]
    AP --> APex["Examples: Cassandra and DynamoDB at low consistency levels"]
```

- A **CP** system returns an error (or blocks) rather than a possibly stale answer — right for a bank balance or a lock service.
- An **AP** system answers from whatever it has and **reconciles later** — right for a product page or a "likes" counter, where a slightly old number is better than an error page.

Two honest caveats. First, CAP says nothing about normal operation; **PACELC** extends it: *if Partitioned choose Availability or Consistency, **E**lse (no partition) choose **L**atency or **C**onsistency* — even with a healthy network, waiting for replicas to agree costs time. Second, products are not simply "CP" or "AP": many let you pick **per request** (Cassandra's consistency levels, DynamoDB's strongly consistent reads, MongoDB's read and write concerns). Single-node relational databases are not in this discussion at all — CAP is about replicated data.

### ACID versus BASE

| | **ACID** ([lesson 11](11_transactions_and_concurrency.md)) | **BASE** |
|---|---|---|
| Stands for | Atomicity, Consistency, Isolation, Durability | **B**asically **A**vailable, **S**oft state, **E**ventually consistent |
| Philosophy | Correctness first; the database prevents bad states | Availability first; the application tolerates temporary disagreement |
| Typical in | Relational databases, some NoSQL (MongoDB transactions, DynamoDB transactions) | Cassandra, DynamoDB default reads, caches, search indexes |
| Cost | Coordination, locks, lower availability under partition | Stale reads, conflicts to resolve, harder reasoning |

**Eventual consistency** means: if no new writes arrive, all replicas **eventually** converge to the same value. In between, two clients can read different values. Common reconciliation rules: **last write wins** (by timestamp — simple, but can lose a write), **merge** (union of two shopping carts), or **conflict-free replicated data types** (CRDTs — counters and sets that merge mathematically).

```mermaid
sequenceDiagram
    participant C1 as Client 1
    participant R1 as Replica 1
    participant R2 as Replica 2
    participant C2 as Client 2
    C1->>R1: write likes = 11
    R1-->>C1: ok
    C2->>R2: read likes
    R2-->>C2: 10 (stale)
    R1->>R2: replicate likes = 11
    C2->>R2: read likes again
    R2-->>C2: 11
```

**What just happened:** the second client read **10** after the first client's write was acknowledged, because replication had not reached replica 2 yet. Whether that is acceptable is a *product* question: for a like counter, yes; for "is this seat still free?", no. The lab replays this scenario with plain Python.

## 5. How to choose

Do not start from products; start from **the workload**. A short procedure:

1. **List the access patterns** — the 5–10 queries and writes that matter, with rough rates (reads per second, writes per second) and latency needs.
2. **Decide the consistency need** — which operations must be correct *now* (payments, inventory) and which may be a few seconds stale (counters, feeds).
3. **Estimate size and growth** — gigabytes fit on one PostgreSQL server; hundreds of terabytes or millions of writes per second may not.
4. **Look at the shape** — fixed and relational? nested and varied? a stream of timestamped events? a network of connections?
5. **Count the operational cost** — managed service or self-run cluster? Team skills? Backup and monitoring story?

```mermaid
flowchart TD
    S["Start: what is the dominant need?"] --> A{"Relational data, transactions,<br/>ad-hoc queries?"}
    A -->|"yes"| SQL["Relational database<br/>PostgreSQL, MySQL"]
    A -->|"no"| B{"Single-key lookups,<br/>cache, counters?"}
    B -->|"yes"| KV["Key-value<br/>Redis, DynamoDB"]
    B -->|"no"| C{"Self-contained records<br/>with varying shape?"}
    C -->|"yes"| DOC["Document<br/>MongoDB, JSONB"]
    C -->|"no"| D{"Massive writes read<br/>by partition or time?"}
    D -->|"yes"| WC["Wide-column<br/>Cassandra, ScyllaDB"]
    D -->|"no"| E{"Relationships<br/>are the question?"}
    E -->|"yes"| G["Graph<br/>Neo4j"]
    E -->|"no"| X["Specialist: search, time-series, vector"]
```

| Workload | Reasonable first choice | Why |
|---|---|---|
| Online shop: orders, payments, inventory | Relational | Transactions and joins matter; volume fits one primary |
| Session store, API rate limiter | Redis | Key lookup, TTL, atomic counters |
| Product catalogue with varying attributes | Document store or relational `JSONB` | Flexible shape, one read per product page |
| Millions of sensor readings per second | Cassandra, ScyllaDB or a time-series database | Append-heavy, read by device and time window |
| "Friends who also bought", fraud rings | Graph database | Multi-hop traversals |
| Site search with filters and typo tolerance | Elasticsearch or OpenSearch | Inverted index and ranking |
| Semantic search over documents | pgvector or a vector database | Nearest-neighbour search on embeddings |

### Polyglot persistence

Real systems often use **several** stores, each for what it does best — an e-commerce site might keep orders in PostgreSQL, sessions and carts in Redis, product search in Elasticsearch and recommendations in a graph database. This is **polyglot persistence**.

```mermaid
flowchart LR
    App["Shop application"] --> PG["PostgreSQL<br/>orders, payments"]
    App --> RD["Redis<br/>sessions, cache"]
    App --> ES["Elasticsearch<br/>product search"]
    PG -->|"change events"| ES
```

The cost is real: more systems to operate, back up and monitor; **data must be kept in sync** (usually the relational database is the **source of truth** and the others are derived copies, updated by change events — see the system design track on [messaging](../../10-system-design/01-fundamentals/09_message_queues_and_streaming.md) and [caching](../../10-system-design/01-fundamentals/04_caching.md)); and there is no transaction across stores. **Rule of thumb:** each additional database must earn its place with a measured need. Plenty of successful products run entirely on PostgreSQL plus a cache.

## Visualize it

The landscape of this lesson in one map — what each family is optimised for, ordered from the most flexible queries to the easiest scaling out:

```mermaid
flowchart LR
    REL["Relational<br/>most flexible queries<br/>hardest to scale writes"] --> GR["Graph<br/>flexible traversals<br/>hard to partition"]
    GR --> DOC["Document<br/>queries inside documents<br/>scales by document"]
    DOC --> WC["Wide-column<br/>queries by partition key<br/>scales almost linearly"]
    WC --> KV["Key-value<br/>queries by key only<br/>easiest to scale"]
```

*Reading the map:* the order is a rough teaching aid, not a measurement. The pattern is the familiar trade: stores that give up ad-hoc queries (key–value, wide-column) are the easiest to spread over many machines, while the relational model keeps the most flexible querying at the price of harder write scaling. Document stores sit in the middle. Modern systems keep moving these boundaries — distributed SQL databases (CockroachDB, Google Spanner, YugabyteDB) combine SQL with horizontal scale — so treat each box as a default, not a rule.

## Common mistakes

- **"NoSQL scales, SQL doesn't."** A single PostgreSQL or MySQL server handles very large workloads; many companies serve millions of users on one primary plus replicas. Measure before you migrate.
- **Choosing NoSQL "for flexibility" and then needing joins.** Data with many relationships ends up reimplementing joins in application code, slowly and with bugs. If your questions are ad hoc and relational, stay relational.
- **Reading CAP as "pick any two".** Partitions are not optional in a distributed system; the choice is consistency versus availability *during* a partition, and many systems let you tune it per query.
- **Assuming "schemaless" means "no schema".** The schema moves into your code: every reader must handle old and new shapes. Document the shape and validate on write.
- **Using a key–value cache as the only copy of important data.** Caches evict and restart. Treat them as derived data with a source of truth elsewhere.
- **Hot partition keys.** A wide-column or key–value store spreads load by key; a key such as the current date or a single popular user sends all traffic to one machine ([lesson 15](15_replication_sharding_and_scaling.md) revisits this).
- **Forgetting eventual consistency in the UI.** "Saved!" followed by a page that shows the old value confuses users; design for read-your-writes where it matters.
- **Polyglot sprawl.** Adding a store per feature multiplies operations and sync problems; add one only for a proven need.
- **Comparing products by popularity rankings.** A ranking tells you what is common, not what fits your workload.

## Interview corner

**Q1. What is NoSQL and why did it emerge?**

<details><summary>Answer</summary>

A family of non-relational stores (key–value, document, wide-column, graph and others) that emerged when web-scale companies needed to spread writes across many machines, store varied or nested data without costly migrations, and stay available during failures. They typically trade joins, multi-row transactions and strict consistency for horizontal scale and flexibility. The name means "not only SQL"; many now support SQL-like queries and some offer transactions.
</details>

**Q2. State the CAP theorem. Is it "pick two of three"?**

<details><summary>Answer</summary>

During a network partition, a replicated store cannot be both consistent (linearizable) and available (every request answered). Since partitions can always occur, the real decision is C versus A *while partitioned*; when the network is healthy you can have both. It is also refined by PACELC (latency versus consistency when there is no partition), and many stores let you choose per operation.
</details>

**Q3. Compare ACID and BASE.**

<details><summary>Answer</summary>

ACID guarantees atomic, consistent, isolated, durable transactions — the database prevents invalid states. BASE (basically available, soft state, eventually consistent) favours availability: replicas may disagree for a while and converge later, so the application tolerates stale reads and resolves conflicts. They are ends of a spectrum; some NoSQL stores offer ACID transactions, and relational systems with replicas also show stale reads.
</details>

**Q4. When would you pick a document database over a relational one?**

<details><summary>Answer</summary>

When the main unit of work is a self-contained, nested record with a varying shape (product catalogue entry, user profile, CMS page), the access pattern is "load the whole thing by id", and cross-record joins and multi-record transactions are rare. If you need many ad-hoc joins, strong constraints across entities or complex transactions, relational is the better fit — and PostgreSQL's `JSONB` often covers the flexible-attribute case.
</details>

**Q5. What is a wide-column store and how does it differ from a column-oriented warehouse?**

<details><summary>Answer</summary>

A wide-column store (Cassandra, HBase) groups rows by a partition key, sorts them within the partition by a clustering key, and spreads partitions over nodes; it is for write-heavy workloads read by partition. A column-oriented warehouse (BigQuery, ClickHouse, Parquet files) stores each *column* contiguously to scan and aggregate a few columns over billions of rows quickly. The names are similar; the workloads are opposite (OLTP-style access versus OLAP).
</details>

**Q6. What is eventual consistency? Give an example where it is fine and one where it is not.**

<details><summary>Answer</summary>

If writes stop, all replicas converge to the same value, but reads in the meantime may be stale. Fine for a like counter, a feed or a product-view count. Not fine for inventory at checkout, an account balance, or a uniqueness check (two replicas could each accept the same username). Such operations need strong consistency, a quorum, or a transaction on one authoritative node.
</details>

**Q7. What is polyglot persistence, and what is its main downside?**

<details><summary>Answer</summary>

Using different databases for different parts of one system, each matched to its access pattern (relational for orders, Redis for sessions, a search engine for text search). The downside is operational complexity and keeping the copies in sync: there is no cross-store transaction, so one store is usually the source of truth and the others are derived via change events, with the possibility of temporary inconsistency.
</details>

## Exercises

Design and reasoning exercises; the companion lab has hands-on versions.

### Exercise 1 — match the store (easy)

Pick the most natural family (key–value, document, wide-column, graph) for each: (a) a login session with automatic expiry; (b) a social network's "people you may know"; (c) a blog post with comments and tags that vary per post; (d) the last 30 days of readings from 2 million smart meters, queried by meter and time range.

<details><summary>Solution</summary>

(a) key–value (TTL); (b) graph (multi-hop traversal over friendships); (c) document (self-contained, varying shape); (d) wide-column (partition by meter id, cluster by timestamp; or a time-series database).
</details>

### Exercise 2 — CP or AP? (easy)

For each operation say whether you would favour consistency or availability during a partition, and why: (a) transferring money between accounts; (b) showing the number of people viewing a video; (c) reserving a seat at a concert; (d) loading a user's timeline.

<details><summary>Solution</summary>

(a) Consistency — a wrong balance is worse than a refused transfer. (b) Availability — an approximate, slightly stale count is fine. (c) Consistency — selling one seat twice is the failure to prevent (a CP choice, or a single authoritative node). (d) Availability — an older timeline is better than an error.
</details>

### Exercise 3 — spot the wrong claim (medium)

Which claims are wrong? (1) "MongoDB has no schema, so you never have to think about structure." (2) "CAP means a database must give up one of consistency, availability and partition tolerance." (3) "Redis is only a cache." (4) "A graph database is faster than SQL for all queries."

<details><summary>Solution</summary>

(1) Wrong — the schema moves into the application; the shape still matters and can be validated. (2) Misleading — partitions cannot be given up in a distributed system; the real trade is C versus A *during* a partition. (3) Wrong — Redis is often used as a primary store for sessions, queues, leaderboards, with optional persistence; but treat any single in-memory store with care for important data. (4) Wrong — graph stores excel at multi-hop relationship queries but are not better at bulk aggregation or simple lookups.
</details>

### Exercise 4 — choose for a workload (medium)

A ride-hailing company needs: (a) driver and rider accounts and payments; (b) the live position of 100,000 drivers updated every 3 seconds, queried "drivers near this point"; (c) trip history for customer support, 5 years of it; (d) a search box for support articles. Suggest stores and say which is the source of truth.

<details><summary>Solution</summary>

(a) A relational database (transactions for payments) — the source of truth for accounts and money. (b) An in-memory store with geospatial indexes (Redis geo commands) or a specialised geo index; the data is transient, so losing it briefly is acceptable. (c) Trip history in the relational database initially, moved to a wide-column or object/analytical store when the volume demands, partitioned by rider and time. (d) A search engine fed from the articles' source of truth. The relational database remains the single source of truth; the rest are derived or transient.
</details>

### Exercise 5 — eventual consistency in the UI (medium)

A user posts a comment; the page reloads and the comment is missing for two seconds because the read hit a lagging replica. Give two ways to fix the experience without making the whole system strongly consistent.

<details><summary>Solution</summary>

(1) **Read your writes**: after a write, route that user's next reads to the primary (or to a replica that has caught up, tracked with a version or timestamp) for a short window. (2) **Optimistic UI**: render the new comment locally from the response of the write call, merging it into the page without re-reading. Also possible: a session-sticky replica choice (monotonic reads) so the user never goes back in time. [Lesson 15](15_replication_sharding_and_scaling.md) develops these.
</details>

### Exercise 6 — migration question (hard)

A team wants to move its working PostgreSQL shop database to a document store "because it scales". List the questions you would ask before agreeing, and one situation in which you *would* agree.

<details><summary>Solution</summary>

Ask: What is the measured bottleneck (CPU, write rate, storage, latency)? Have vertical scaling, read replicas, indexing, caching and partitioning in PostgreSQL been tried? What are the access patterns, and do they need joins and cross-entity transactions (orders and inventory)? What consistency is needed for payments? Who will operate the new system, and what is the migration and rollback plan? Agree when the data is naturally document-shaped and write volume or data size genuinely exceeds what one tuned relational primary can handle, and the lost features (joins, transactions) are not needed — or for a *specific* sub-workload (e.g. product catalogue) while orders stay relational.
</details>

## Recap

- NoSQL means "not only SQL": a set of data models (**key–value, document, wide-column, graph**) that trade joins, multi-row transactions and strict consistency for scale, flexibility or speed on a specific access pattern.
- **Key–value** = fast lookup by key; **document** = self-contained nested records; **wide-column** = partitioned, sorted rows for massive writes; **graph** = relationships as first-class data.
- Specialist stores — **search**, **time-series**, **vector** — serve access patterns a B-tree serves badly, usually as derived copies of a primary database.
- **CAP:** partitions will happen, so the choice is consistency versus availability *during* one; PACELC adds latency versus consistency otherwise; many stores tune this per request.
- **ACID** prevents bad states; **BASE** accepts temporary disagreement (**eventual consistency**) in exchange for availability; decide per operation which one you need.
- Choose from **access patterns, consistency needs, size and operational cost**, not from fashion; start relational and add a specialist store for a proven need.
- **Polyglot persistence** is powerful and costly: keep one source of truth and sync the rest.

## Go deeper

- [Dynamo: Amazon's Highly Available Key-value Store](https://www.allthingsdistributed.com/files/amazon-dynamo-sosp2007.pdf) — the 2007 paper that popularised eventual consistency, consistent hashing and tunable quorums.
- [Bigtable: A Distributed Storage System for Structured Data](https://research.google/pubs/bigtable-a-distributed-storage-system-for-structured-data/) — Google's paper behind wide-column stores such as HBase and Cassandra's data model.
- [CAP Twelve Years Later: How the "Rules" Have Changed](https://www.infoq.com/articles/cap-twelve-years-later-how-the-rules-have-changed/) — Brewer's own correction of the "pick two of three" reading.
- [MongoDB manual](https://www.mongodb.com/docs/manual/) — documents, collections, queries, indexes and transactions, with a data-modelling section.
- [Redis documentation](https://redis.io/docs/latest/) — the data types (strings, hashes, sorted sets, streams) and commands behind the key–value examples.
- [Apache Cassandra documentation](https://cassandra.apache.org/doc/latest/) — the data model, CQL and consistency levels in the wide-column example.
- [Neo4j Cypher manual](https://neo4j.com/docs/cypher-manual/current/) — the graph query language used above, with a pattern-matching tutorial.

**Next:** [lesson 14 — NoSQL data modelling](14_nosql_data_modeling.md).
