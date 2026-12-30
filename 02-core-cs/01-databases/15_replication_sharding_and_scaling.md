# Replication, sharding and scaling — spreading a database over many machines

**02 · Core CS › Databases · Lesson 15** · ~100 min · Level: Core · Prerequisites: [lesson 10 — Indexes and query performance](10_indexes_and_query_performance.ipynb), [lesson 11 — Transactions and concurrency](11_transactions_and_concurrency.md), [lesson 13 — NoSQL fundamentals](13_nosql_fundamentals.md), [lesson 14 — NoSQL data modelling](14_nosql_data_modeling.md) · updated: 2026-11-13

> **Companion lab:** [`15_replication_sharding_and_scaling_lab.ipynb`](15_replication_sharding_and_scaling_lab.ipynb) — simulate how many keys move when a node is added under modulo hashing versus consistent hashing (with a plot), see virtual nodes even out the load, and replay replication lag with read-your-writes.

## What you'll learn

- Order the usual ways to scale a database — **bigger machine, cache, pooling, read replicas, partitioning** — and say when each stops being enough.
- Explain **leader–follower**, **multi-leader** and **leaderless (quorum)** replication, and synchronous versus asynchronous replication.
- Describe **replication lag** and the guarantees that hide it: **read-your-writes**, **monotonic reads**, **consistent prefix**.
- Compare **range**, **hash** and **consistent-hash** partitioning, and explain **rebalancing**, **virtual nodes** and **hot keys**.
- Explain why **secondary indexes** and **joins** are hard across partitions.
- Describe, at a glance, **distributed transactions** (two-phase commit, sagas) and why designs try to avoid them.

## Big picture

One database server has limits: its disks fill, its CPUs saturate, its network card tops out, and if it dies the application dies with it. Two different tools fight these limits, and they solve **different problems**:

- **Replication** keeps **copies of the same data** on several machines. It gives you **availability** (another copy takes over), **read capacity** (spread reads over copies) and **lower latency** (a copy near the user). It does **not** help you store more data than one machine holds, nor handle more writes than the single writer can.
- **Partitioning** (also called **sharding**) **splits the data** so each machine holds a *part*. It gives you **more storage and more write capacity**. A partition that is not replicated is a single point of failure, so real systems **do both**: split the data into partitions and replicate each partition.

An analogy: a bakery that gets popular. First buy a bigger oven (vertical scaling). Then put a display case in front so that most customers never reach the oven (cache). Then open a second shop that sells copies of the same menu so customers can go to either (replication). When there are too many different cakes for one kitchen, give each kitchen a **range of the menu** (partitioning).

```mermaid
flowchart LR
    S0["1. One server<br/>tune queries and indexes"] --> S1["2. Bigger server<br/>vertical scaling"]
    S1 --> S2["3. Cache and<br/>connection pooling"]
    S2 --> S3["4. Read replicas<br/>scale reads and availability"]
    S3 --> S4["5. Partitioning<br/>scale data and writes"]
    S4 --> S5["6. Replicated partitions<br/>across regions"]
```

Climb the ladder **one rung at a time**, only when measurements show the current rung is exhausted. Each step adds operational complexity and removes a convenience (single-node transactions, simple joins). This lesson is at the **database level**; the wider architecture — load balancers, queues, CDNs, service boundaries — is covered in the [system design track](../../10-system-design/README.md) of this course.

## 1. Replication basics

A **replica** is a copy of the database kept up to date by shipping every change from the **leader** (also called primary or master) to **followers** (replicas, secondaries, standbys). The shipped record of changes is the **replication log**. Three common forms:

| Log type | What is shipped | Notes |
|---|---|---|
| Statement-based | The SQL statements | Breaks on non-deterministic functions (`NOW()`, `RANDOM()`) |
| Physical (WAL shipping) | The write-ahead log bytes ([lesson 11](11_transactions_and_concurrency.md)) | Exact copy; ties followers to the same storage format and major version (PostgreSQL streaming replication) |
| Logical (row-based) | Which rows changed and how | Decoupled from storage; allows replicating to other versions or systems (PostgreSQL logical replication, MySQL row-based binlog, change data capture) |

### Leader–follower (single-leader) replication

```mermaid
flowchart LR
    C1["Clients: writes"] --> L["Leader"]
    L -->|"replication log"| F1["Follower 1"]
    L -->|"replication log"| F2["Follower 2"]
    R1["Clients: reads"] --> F1
    R2["Clients: reads"] --> F2
    R3["Reads that need the<br/>latest data"] --> L
```

All writes go to the leader, so there is **one order** of changes and no write conflicts. Followers apply the log in the same order and serve **reads**. This is the default model of PostgreSQL, MySQL, SQL Server and many others, and of MongoDB replica sets and Redis replication.

### Synchronous, asynchronous, semi-synchronous

When does the leader tell the client "committed"?

| Mode | The leader waits for… | Durability | Latency | Risk |
|---|---|---|---|---|
| **Asynchronous** | nothing from followers | A leader crash can lose commits that had not been shipped | Lowest | Data loss on failover; followers lag |
| **Synchronous** | every follower to confirm | Strongest | Highest; one slow or dead follower blocks writes | Availability suffers |
| **Semi-synchronous** | at least one follower (or a quorum) | Survives the loss of the leader | Moderate | The usual production compromise |

**What just happened:** "committed" is a promise, and the promise costs time. Asynchronous replication is fast but can lose the last few transactions if the leader dies; synchronous replication is safe but one slow replica stalls the system. Semi-synchronous (one synchronous follower, the rest asynchronous) is how most serious deployments balance the two.

### Failover

If the leader fails, a follower must be **promoted**. The steps — detect the failure (a timeout), choose the follower with the most complete log, reconfigure clients to write to it, and make the old leader rejoin as a follower — hide several traps:

- **Lost writes:** with asynchronous replication the new leader may lack the last commits.
- **Split brain:** the old leader comes back believing it is still the leader; two leaders accept writes. Systems prevent this with **fencing** and with **consensus protocols** (Raft, Paxos) that guarantee at most one leader per term. Many modern databases embed Raft (etcd, CockroachDB, MongoDB's election protocol, among others).
- **Wrong timeout:** too short triggers needless failovers under load; too long extends the outage.

## 2. Replication lag and what users notice

With asynchronous replication a follower is always a little **behind** the leader — the **replication lag**, usually milliseconds, sometimes seconds or minutes under load or network trouble. A read from a lagging follower returns **stale** data. The system is **eventually consistent** for reads ([lesson 13](13_nosql_fundamentals.md)). Three user-visible anomalies and their remedies:

```mermaid
sequenceDiagram
    participant U as User
    participant L as Leader
    participant F as Lagging follower
    U->>L: POST comment
    L-->>U: saved
    L-)F: replicate comment (still in flight)
    U->>F: GET comments
    F-->>U: list without the new comment
    Note over U,F: The user's own write has vanished
    L-)F: comment arrives
    U->>F: GET comments
    F-->>U: list with the comment
```

| Guarantee | Meaning | Anomaly it prevents | Typical technique |
|---|---|---|---|
| **Read-your-writes** (read-after-write) | A user always sees their own writes | The comment that "vanishes" after posting | Read recently written data from the leader; or remember the leader's log position at the write and read only from a follower that has reached it |
| **Monotonic reads** | A user never sees data go back in time | Refreshing shows the new value, then the old one, because the second request hit a more-lagging follower | Pin each user to one replica (hash of the user id) |
| **Consistent prefix reads** | Related writes are seen in the order they happened | A reply appearing before the question it answers | Keep causally related writes in the same partition, or track causality |

A practical recipe: after a write, **for a short window (say 10–60 seconds) send that user's reads to the leader**, then go back to followers. Also route reads that must be correct now (checking inventory before charging a card) to the leader always. Remember that if users reach the app from several devices the "last write" information must live on the server (a session or a token), not on one device.

**What just happened:** lag is invisible to the database and very visible to people. The guarantees above are cheap ways to keep users from noticing it, without paying for synchronous replication everywhere.

## 3. Multi-leader and leaderless replication

### Multi-leader

Several nodes accept writes and replicate to each other. The reasons: **several data centres** (each region has a local leader so writes are fast and survive an inter-region outage), **offline-capable clients** (a phone is a leader of its own data — calendar and notes apps), and **collaborative editing**.

The price is **write conflicts**: two leaders accept different changes to the same row concurrently. Options for **conflict resolution**: avoid them (route each record's writes to one home region), last-write-wins by timestamp (loses updates, depends on synchronised clocks), merge values, or **CRDTs**, and ask the user. Because of the complexity, multi-leader is used rarely inside one data centre, and many teams prefer one leader per region for different data sets.

### Leaderless (Dynamo style) and quorums

In Dynamo, Cassandra and Riak-style systems **any replica accepts reads and writes**. A client (or coordinator) sends each write to **N replicas** (the replication factor, typically 3) and waits for **W** acknowledgements; a read asks **R** replicas and returns the newest version it sees.

```mermaid
flowchart LR
    C["Client write<br/>N=3, W=2"] --> A["Replica A: ack"]
    C --> B["Replica B: ack"]
    C --> D["Replica C: slow or down"]
    Rd["Client read<br/>R=2"] --> B
    Rd --> D
```

The **quorum rule**: if **W + R > N**, every read set overlaps every write set in at least one replica, so a read sees the latest acknowledged write (with N=3: W=2, R=2). `W=1, R=1` is fastest and may be stale; `W=N` makes writes fail if any replica is down. Out-of-date replicas are repaired by **read repair** (a read that notices a stale replica updates it), **hinted handoff** (a neighbour holds writes for a down replica) and background **anti-entropy** (comparing data with Merkle trees). Even with a quorum, edge cases (concurrent writes, sloppy quorums, clock skew) mean "strong consistency" is not automatic; Jepsen's analyses (Go deeper) show how real systems fail these tests.

| Model | Writes go to | Conflicts | Used by | Best for |
|---|---|---|---|---|
| Single-leader | one leader | none | PostgreSQL, MySQL, MongoDB | Most applications |
| Multi-leader | several leaders | yes — must be resolved | multi-region setups, offline apps | write latency in many regions |
| Leaderless | any replica (quorum) | yes — versioning, LWW, CRDTs | Cassandra, DynamoDB, Riak | always-on, huge scale |

## 4. Partitioning (sharding)

When the data or the write rate exceeds one machine, **split the data into partitions** (shards), each on its own node (or replicated group). Everything from [lesson 14](14_nosql_data_modeling.md) about partition keys applies; here is the machinery.

### Range partitioning

Each partition owns a **contiguous range of keys**: A–F, G–M, N–Z; or dates 2026-01 to 2026-03. Range scans are efficient (all of March's orders sit together). The risk is **skew**: if everyone writes today's date, one partition takes all the traffic; and uneven ranges leave some nodes fuller than others. Used by HBase, Bigtable, and MongoDB's ranged sharding.

### Hash partitioning

Hash the key and use the hash to pick the partition. A good hash scatters keys evenly, which cures most skew, but **neighbouring keys end up on different partitions**, so range queries must ask every partition. Cassandra and DynamoDB hash the partition key (and keep range order only *within* a partition via the sort key).

The simplest hash scheme is `node = hash(key) mod N`. It has a **fatal flaw**: when N changes (a node is added), `mod N` changes for almost every key, so nearly **all data must move**.

```text
hash(key) mod 4  ->  node 0..3            add a fifth node:
hash(key) mod 5  ->  node 0..4            about 80% of the keys now map to a different node
```

### Consistent hashing

**Consistent hashing** places both nodes and keys on a **ring** (the hash space, as a circle). A key belongs to the **first node clockwise** from its position. Adding a node steals only the keys between it and its predecessor — about **1/N** of the data instead of nearly everything.

```mermaid
flowchart LR
    subgraph RING["Hash ring, clockwise"]
        direction LR
        n1["Node A at 10"] --> k1["key x at 25"] --> n2["Node B at 40"] --> k2["key y at 60"] --> n3["Node C at 75"] --> k3["key z at 90"] --> n1
    end
    Note1["key x goes to B, key y to C, key z to A"]
```

A bare ring has two problems: with few nodes the arcs are **uneven** (one node may own a third of the ring and another a tenth), and the new node takes load only from **one neighbour**. The fix is **virtual nodes** (vnodes): each physical machine appears at **many** positions (say 128 or 256) on the ring. Load evens out, and a new machine takes a little from many nodes. Dynamo, Cassandra (vnodes, configurable) and Riak use this idea; some systems (Redis Cluster with its 16,384 hash slots, Couchbase vBuckets, Elasticsearch shards) use the simpler **fixed number of slots**, assigned to nodes in groups — moving a slot moves a known set of keys. The lab simulates both.

### Rebalancing

When nodes join or leave, partitions must move. Strategies:

- **Fixed number of partitions** (far more partitions than nodes, say 1,000 partitions on 10 nodes): adding a node moves *whole* partitions; the key-to-partition mapping never changes. Used by Elasticsearch, Riak, Couchbase.
- **Dynamic splitting**: a partition that grows past a size splits in two (HBase, MongoDB chunks, DynamoDB).
- **Proportional to nodes**: a fixed number of partitions *per node*; a new node takes random existing partitions and splits them (Cassandra's vnodes).

Moving data is expensive, so do it **gradually and throttled**, and prefer **manual or supervised** rebalancing: an automatic rebalance triggered by a node that is merely slow can overload the cluster further.

### Routing: who knows where a key lives?

A client must reach the right node: (1) ask **any** node and let it forward; (2) a **routing tier** (proxy: Vitess, mongos, Envoy) holds the map; (3) a **smart client** caches the partition map. A coordination service (ZooKeeper, etcd) or a gossip protocol keeps the map current.

### Hot keys

Hashing balances *keys*, not *traffic*. One celebrity key (a viral post, the most popular product) is still one key on one partition. Fixes from lesson 14: shard the key (`post#17#0..9`) and aggregate on read; cache the hot value; or detect hot keys and split them specially.

### Secondary indexes and joins across partitions

A partition key covers one access path. Queries by other columns need **secondary indexes**:

| Approach | How | Read | Write |
|---|---|---|---|
| **Local** (document-partitioned) index | Each partition indexes its own data | Must ask **every** partition (scatter–gather) | One partition updated |
| **Global** (term-partitioned) index | The index is itself partitioned by the indexed value | One partition for the lookup | May touch several partitions (and is often updated asynchronously) |

**Joins** across partitions are costly: data must be shipped between nodes. The standard answers are to **co-locate** related rows by sharing the partition key (all of a customer's orders live with the customer; Citus calls this co-location), to **denormalise** (lesson 14), or to do joins in an analytics system.

## 5. Distributed transactions at a glance

If one transaction must change data in **two partitions** (debit an account on shard 1, credit on shard 2), single-node ACID ([lesson 11](11_transactions_and_concurrency.md)) is not enough. Options:

- **Avoid it.** Choose the partition key so that a transaction's data is in one partition (the customer id for customer-centric work). The easiest distributed transaction is the one you never run.
- **Two-phase commit (2PC).** A coordinator asks all participants to **prepare** (they promise they can commit and hold their locks); if all say yes it tells them to **commit**, otherwise to **abort**. It gives atomicity, but a coordinator crash after the prepare phase **blocks** participants holding locks, and it adds latency. Used inside some databases and by XA transactions across systems.
- **Consensus-based commit** (Google Spanner, CockroachDB, YugabyteDB, TiDB): each partition is a Raft/Paxos group, and transactions across groups use a commit protocol on top, giving serialisable transactions at the price of cross-region latency. As of November 2026 these "distributed SQL" databases are the mainstream answer when you want SQL *and* horizontal scale.
- **Sagas.** Split the business operation into local transactions, each with a **compensating action** (refund, restock) run if a later step fails. No global locks, but intermediate states are visible and compensations are application code. Common between microservices.

```mermaid
sequenceDiagram
    participant Co as Coordinator
    participant A as Shard 1
    participant B as Shard 2
    Co->>A: prepare (debit 100)
    Co->>B: prepare (credit 100)
    A-->>Co: yes
    B-->>Co: yes
    Co->>A: commit
    Co->>B: commit
```

**What just happened:** the coordinator makes sure both shards agree before either commits. If it dies between *prepare* and *commit*, A and B sit holding locks, waiting — the blocking problem that makes people reach for consensus protocols or sagas.

## 6. Smaller tools that come first

Before replicas and shards, cheaper measures usually buy a lot:

- **Connection pooling.** Opening a database connection is slow and each connection costs memory (PostgreSQL uses a process per connection). A pooler (PgBouncer, ProxySQL, the pool built into your driver) keeps a few hundred connections open and multiplexes thousands of clients over them. A common first cause of "the database is down" is simply too many connections.
- **Caching in front of the database.** A cache such as Redis or Memcached answers hot reads from memory. Patterns — cache-aside, write-through, expiry, invalidation — and their pitfalls are in the [caching lesson](../../10-system-design/01-fundamentals/04_caching.md) of the system design track.
- **Read replicas** for reporting and read-heavy endpoints (with the lag caveats of section 2).
- **Query and index tuning** ([lesson 10](10_indexes_and_query_performance.ipynb)) — often the cheapest 10x.
- **Archiving and partitioning old data** within one server (declarative table partitioning in PostgreSQL), which is a single-node cousin of sharding: smaller indexes, easy drop of old partitions.

## Visualize it

How the three ways of mapping keys to nodes react when a fifth node joins a four-node cluster — the fraction of keys that must move:

```mermaid
flowchart TD
    Add["Add a 5th node to a 4-node cluster"] --> M["hash mod N<br/>about 80% of keys move"]
    Add --> CH["Consistent hashing<br/>about 20% of keys move<br/>only to the new node"]
    Add --> FS["Fixed slots, e.g. 16384<br/>whole slots move<br/>about 20% of data"]
    M --> Bad["Huge data shuffle,<br/>cache stampede"]
    CH --> Good["Gradual, targeted transfer"]
    FS --> Good
```

*Reading the diagram:* with `mod N` almost everything changes owner, which for a cache means nearly every request misses at once. Consistent hashing and fixed slots both limit movement to roughly the new node's fair share (1/5 here) and make every moved key go **to the new node**. The lab measures these numbers.

## Common mistakes

- **Scaling out too early.** A well-indexed single PostgreSQL server with a cache and a replica serves far more than most teams ever need. Measure, tune, then split.
- **Treating replicas as a backup.** A replica faithfully copies an accidental `DELETE` within moments. Backups and point-in-time recovery are separate.
- **Reading from followers right after writing** and being surprised by missing data. Provide read-your-writes for the user who wrote.
- **`hash(key) mod N` with a changing N.** Every resize reshuffles the whole data set; use consistent hashing or fixed slots.
- **Choosing a shard key by convenience.** A low-cardinality, monotonic or skewed key (date, status, country) creates hot shards; changing the shard key later means moving everything.
- **Cross-shard queries and transactions as the common case.** If most requests touch many shards, the shard key is wrong or the system is a poor fit for sharding.
- **Assuming automatic failover is safe.** Test it: split brain, lost commits and flapping are real. Rehearse failovers.
- **Sync replication to everything.** One slow follower then stalls every write; use semi-synchronous replication.
- **Ignoring monitoring of lag.** Replication lag is the first metric to alert on; set a threshold and route reads away from lagging followers.
- **Forgetting that the failure model matters.** A partition between data centres is normal; design (and test) for it ([lesson 13](13_nosql_fundamentals.md)'s CAP trade-off).

## Interview corner

**Q1. Replication versus sharding — what is the difference and when do you need each?**

<details><summary>Answer</summary>

Replication copies the same data to several nodes: it adds availability and read capacity but not write capacity or storage. Sharding splits the data across nodes: it adds storage and write capacity but, alone, reduces availability (losing a shard loses its data) — so shards are replicated too. Use replicas first (cheap, simple); shard when one writer or one disk is the proven limit.
</details>

**Q2. What is replication lag and how do you handle read-your-writes?**

<details><summary>Answer</summary>

Lag is the delay before a follower applies a change the leader has committed (asynchronous replication). Reads from a follower may be stale, including the user's own just-written data. Handle read-your-writes by sending a user's reads to the leader for a short time after they write, or by recording the log position of their write and reading only from a follower that has applied it; also pin users to one replica for monotonic reads.
</details>

**Q3. Explain quorums (W + R > N).**

<details><summary>Answer</summary>

In a leaderless system with N replicas, a write must be acknowledged by W and a read must consult R. If W + R > N, any read set overlaps any write set in at least one replica, so the read sees the newest acknowledged write. With N=3, W=2 and R=2 tolerates one replica down for both reads and writes. Lower W or R trades consistency for latency and availability. Edge cases (concurrent writes, sloppy quorums, clock skew) can still produce stale or lost data.
</details>

**Q4. Why is `hash(key) mod N` a bad sharding scheme, and what is consistent hashing?**

<details><summary>Answer</summary>

When N changes, `mod N` changes for most keys, so nearly all data moves. Consistent hashing places nodes and keys on a ring and assigns each key to the next node clockwise; adding or removing a node affects only the neighbouring arc, roughly 1/N of the keys. Virtual nodes (many ring positions per machine) even out load and spread the transfer over many peers.
</details>

**Q5. How would you choose a shard key for a multi-tenant SaaS?**

<details><summary>Answer</summary>

Use the tenant id: most queries and transactions are within one tenant, so they stay on one shard and joins are local. Watch for very large tenants (a "whale" can overload one shard — give it a dedicated shard or sub-shard by a second column) and make sure the tenant id is in every table's key. Avoid keys that are low-cardinality or time-based unless combined with a tenant or shard component.
</details>

**Q6. What is a hot partition and how do you mitigate it?**

<details><summary>Answer</summary>

A partition receiving disproportionate traffic, saturating one node regardless of cluster size. Mitigate with a higher-cardinality key, write-sharding the hot key with a suffix and merging on read, caching hot reads, splitting the partition's range, or isolating the hot tenant or item.
</details>

**Q7. How do you handle a transaction that spans two shards?**

<details><summary>Answer</summary>

First try to avoid it by choosing the shard key so the transaction's rows co-locate. Otherwise use two-phase commit (atomic but blocking if the coordinator fails and slower), a distributed SQL database with consensus-based commits (Spanner, CockroachDB), or a saga of local transactions with compensating actions (eventual consistency, intermediate states visible).
</details>

## Exercises

Design and reasoning exercises; the lab runs the hashing simulations.

### Exercise 1 — replicas or shards? (easy)

For each symptom, say whether replication, sharding, caching or tuning is the first thing to try: (a) the reporting dashboard makes the main database slow; (b) one table has 8 TB and does not fit on the biggest server; (c) the same product page is read 10,000 times a second; (d) a query that took 20 ms now takes 4 s.

<details><summary>Solution</summary>

(a) A read replica for reporting (with lag accepted). (b) Sharding (or archiving old data) — only partitioning splits the data. (c) A cache in front of the database. (d) Tuning first — check the plan and indexes ([lesson 10](10_indexes_and_query_performance.ipynb)); nothing needs to scale out.
</details>

### Exercise 2 — quorum settings (easy)

With N=5 replicas, which of these settings guarantee that a read sees the latest acknowledged write: (W=3, R=3), (W=2, R=2), (W=5, R=1), (W=1, R=5)? Which stays writable with two replicas down?

<details><summary>Solution</summary>

W+R > N is needed (> 5): (3,3) = 6 yes; (2,2) = 4 no; (5,1) = 6 yes; (1,5) = 6 yes. With two replicas down, only 3 are available: (3,3) still works for reads and writes; (5,1) cannot write; (1,5) cannot read. So (W=3, R=3) is the balanced choice.
</details>

### Exercise 3 — how many keys move? (medium)

A cache cluster of 10 nodes uses `hash(key) mod N`. A node is added (N becomes 11). Roughly what fraction of keys changes node, and what fraction would move under consistent hashing?

<details><summary>Solution</summary>

A key stays on its node only if `h mod 10 == h mod 11`, which happens for about 1 key in 11 on average (about the share that falls in the overlapping residues), so roughly **90%** of the keys change node. With consistent hashing (or fixed slots) the new node takes its fair share, about **1/11 ≈ 9%**, and nothing moves between the old nodes.
</details>

### Exercise 4 — the vanishing comment (medium)

Users post a comment and the page immediately reloads from a follower, so their comment is missing for a second. Propose two fixes, one in the application and one in infrastructure, and say what each costs.

<details><summary>Solution</summary>

Application: after a write return the new comment in the response (optimistic UI) or set a short-lived "read from leader" flag on the session (read-your-writes) — costs extra leader load for that window. Infrastructure: route to a follower only if its replicated log position is at least the user's last-write position (the proxy tracks positions) — costs complexity in the proxy; or use synchronous (or semi-synchronous) replication for that data — costs write latency and availability.
</details>

### Exercise 5 — choose and defend a shard key (medium)

A ride-hailing company stores trips (id, rider id, driver id, city, start time, fare). Queries: a rider's recent trips; a driver's earnings today; trips in a city for the operations team. Pick a shard key and discuss what is hard.

<details><summary>Solution</summary>

A single key cannot serve all three. A common design: shard the primary `trips` table by **rider id** (rider history is a single-shard query, trips distribute evenly), keep a **derived table sharded by driver id** for earnings (written asynchronously from trip events — the same trip stored twice, [lesson 14](14_nosql_data_modeling.md)), and send city-level operations queries to an analytics store, not the OLTP shards. Hard parts: keeping the driver table consistent with the trip table, drivers with many trips, city-level hotspots if city were the key (a big city would overload one shard).
</details>

### Exercise 6 — failover trade-offs (hard)

A primary with one asynchronous follower fails; the follower is 2 seconds behind. List what you lose by promoting it, and design a setup that avoids that loss and the cost.

<details><summary>Solution</summary>

You lose up to 2 seconds of committed transactions (clients were told "committed"); later, when the old primary returns, its extra writes conflict with the new history and are usually discarded (or cause split brain without fencing). Using **semi-synchronous** replication to at least one follower means commits are acknowledged only after one follower has them, so a promoted follower has every acknowledged commit. The cost is added commit latency (a network round trip) and reduced write availability if no synchronous follower is reachable (the system must then decide whether to block or degrade). Use fencing or a consensus protocol to ensure only one leader.
</details>

## Recap

- **Replication** copies data (availability, read capacity, nearby copies); **partitioning** splits data (storage, write capacity); production systems replicate each partition.
- Leader–follower replication is the default: one writer, ordered log, followers serve reads; **semi-synchronous** replication balances durability and latency; failover needs fencing against split brain.
- **Lag** causes stale reads; the cheap fixes are **read-your-writes**, **monotonic reads** and **consistent prefix**.
- **Multi-leader** and **leaderless** systems accept writes in several places and must resolve conflicts; with quorums **W + R > N** reads overlap the latest write.
- **Range** partitioning keeps ranges together but can skew; **hash** partitioning spreads load but scatters ranges; **`mod N` is a trap** because adding a node moves almost every key — **consistent hashing** with **virtual nodes**, or **fixed slots**, moves only about 1/N.
- Hot keys, cross-shard secondary indexes, joins and transactions are the hard parts of sharding; **choose the shard key to keep related data together**.
- Before sharding try tuning, connection pooling, caching and read replicas; use sagas, 2PC or distributed SQL only when a cross-partition transaction cannot be avoided.

## Go deeper

- [Designing Data-Intensive Applications](https://dataintensive.net/) — chapters 5 (Replication), 6 (Partitioning) and 9 (Consistency and consensus) are the definitive textbook treatment.
- [PostgreSQL docs — High availability, load balancing and replication](https://www.postgresql.org/docs/current/high-availability.html) — streaming and logical replication, synchronous modes and failover in one real database.
- [MySQL Reference Manual — Replication](https://dev.mysql.com/doc/refman/8.4/en/replication.html) — binary-log replication, semi-synchronous replication and group replication.
- [Dynamo: Amazon's Highly Available Key-value Store](https://www.allthingsdistributed.com/files/amazon-dynamo-sosp2007.pdf) — consistent hashing with virtual nodes, quorums, hinted handoff and read repair in one paper.
- [The Raft consensus algorithm](https://raft.github.io/) — an interactive visualisation and the paper behind leader election in many modern databases.
- [Jepsen — Analyses](https://jepsen.io/analyses) — independent tests showing how real databases behave under partitions and failures.
- [PgBouncer — lightweight connection pooler for PostgreSQL](https://www.pgbouncer.org/) — the standard first tool when connections, not queries, are the bottleneck.

**Next:** [lesson 16 — SQL for analytics patterns](16_sql_for_analytics_patterns.ipynb).
