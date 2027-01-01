# Distributed key–value store and cache — a Dynamo-style design, from the quorum down to the disk

**10 · System design › Case studies · Lesson 03** · ~90 min · Level: Core · Prerequisites: [caching](../01-fundamentals/04_caching.md), [databases in system design](../01-fundamentals/06_databases_in_system_design.md), [replication, partitioning, consistent hashing](../01-fundamentals/07_replication_partitioning_consistent_hashing.md), [consistency, CAP and consensus](../01-fundamentals/08_consistency_cap_and_consensus.md) · updated: 2026-12-26

## What you'll learn

- Turn "design a key–value store" into requirements with numbers, and find out which number sizes the cluster.
- Follow one write and one read through a leaderless cluster with three copies and tunable quorums.
- Detect conflicting versions with version vectors, and choose between "last write wins" and merging.
- Explain the three repair mechanisms (hinted handoff, read repair, anti-entropy with Merkle trees) and why you need all three.
- Describe the storage engine inside one node: write-ahead log, memtable, SSTables, compaction, Bloom filters.
- Say precisely what changes when the same system is **only a cache**.

## Big picture

A **key–value store** is a dictionary that is too big and too busy for one machine. You can `put` a value under a key, `get` it and `delete` it. There are no joins and no queries by content.

Think of the lockers in a station: with the number you get your bag back at once. Nobody can answer "which lockers contain a red bag?", and that is why the service is fast and why you can simply add another row of lockers.

Try the problem yourself for 45 minutes before you read on. Take these numbers: 2 billion keys, 300,000 reads and 60,000 writes per second at peak, and shopping carts among the data.

What makes this system special: you design **a database itself**, not a system that uses one. The interviewer expects you to explain what happens inside each box.

One warning about names. **Dynamo** is an internal Amazon system, described in a famous [paper of 2007](https://www.allthingsdistributed.com/files/amazon-dynamo-sosp2007.pdf). **DynamoDB** is the AWS service. It took over ideas, but it is built differently: each partition has a leader chosen by a consensus protocol ([DynamoDB paper, 2022](https://www.usenix.org/conference/atc22/presentation/elhemali)). This lesson follows Dynamo and Apache Cassandra, and compares with the leader-based design in section 6.1.

## 1. Requirements

The store holds the online state of a large shop: carts, sessions, user preferences, recently viewed products.

**Functional**

1. `put(key, value)`, `get(key)`, `delete(key)`. Keys up to 1 KB, values up to 1 MB, typically 1 KB.
2. An optional **time to live** (TTL) per entry: a session disappears by itself.
3. The caller chooses, per table or per request, how strong a read or write must be.

**Non-functional**

| Quality | Target |
|---|---|
| Latency | p99 below 10 ms for reads and writes inside one region |
| Availability | 99.99 % of requests succeed; the loss of one data-centre zone is not an outage |
| Durability | a confirmed write survives the loss of any one node or zone |
| Growth | add nodes while the system runs; no downtime, no manual re-sharding |
| Consistency | after a confirmed write, a normal read returns it; an "add to cart" is never silently lost |

A **zone** is a separate building with its own power and network, close enough for about 0.5 ms round trips. We use three.

**Out of scope:** queries by value, range scans over keys, transactions across keys, several regions (exercise 4 touches the transactions).

**Questions you would ask:**

- *May two clients write the same key at the same moment, and what should happen then?* For sessions the newest may win; carts must be merged.
- *Is it more important to accept a write or to be exact?* For carts: accept it.
- *Is this the only copy of the data?* If a database behind it holds the truth, you need a cache, and most of the work disappears (section 6.5).

## 2. Estimates

One day counts as 10⁵ s, peak is three times the average, and 1 KB is 1,000 bytes ([estimation lesson](../01-fundamentals/01_estimation_and_latency_numbers.md)). Assume 2 billion keys, 10 billion reads and 2 billion writes per day.

| Quantity | Calculation | Result |
|---|---|---|
| Reads | 10 × 10⁹ ÷ 10⁵ | 100,000/s, **300,000/s at peak** |
| Writes | 2 × 10⁹ ÷ 10⁵ | 20,000/s, **60,000/s at peak** |
| Data | 2 × 10⁹ × 1,100 bytes (1 KB value + 100 bytes key and metadata) | 2.2 TB |
| Data with 3 copies | 2.2 TB × 3 | **6.6 TB** |
| Work for the storage nodes at peak | writes 60,000 × 3 copies + reads 300,000 × 2 copies | 180,000 + 600,000 = **780,000 operations/s** |

The last row surprises many candidates: 360,000 client requests become 780,000 operations inside the cluster.

**How many nodes?** Assume that one node with NVMe SSDs handles 30,000 such small operations per second with stable latency. (A relational node does about 10,000 simple reads; here there is no SQL, no join, and writes are sequential. Benchmark it before you buy.)

- In normal operation: 780,000 ÷ 30,000 = 26 nodes.
- If one of three zones fails, the remaining nodes do all reads (600,000) and two copies of each write (120,000): 720,000 operations/s. With **36 nodes** (12 per zone), 24 remain: 720,000 ÷ 24 = 30,000 per node. That just fits.

So we take 36 nodes, each holding 6.6 TB ÷ 36 ≈ 183 GB. **What the numbers decide:** the request rate sizes this cluster, not the disk space.

## 3. API

```text
get(table, key, consistency = QUORUM)
    → { values: [ ... ], context }          usually one value; several after a conflict

put(table, key, value, context, ttl = none, consistency = QUORUM)
    → { context }

delete(table, key, context, consistency = QUORUM)

consistency: ONE | QUORUM | ALL
```

The unusual field is `context`. It is an opaque token with the version of the data you read. A client that changes a value sends the context back, and so tells the store: "my change is based on *this* version". Without it, the store could not distinguish an update from a conflict.

Two errors matter to callers: `UNAVAILABLE` (too few copies reachable, nothing was attempted) and `TIMEOUT` (too few copies answered in time). After a **timeout, the write may still have happened**. Repeating a `put` of a whole value is harmless; an operation such as "add 1" would not be, so the API doesn't offer it.

## 4. Data model

**One record on a node:**

| Field | Example | Purpose |
|---|---|---|
| `key` | `cart:81723` | hashed to find the partition |
| `value` | 1 KB of bytes | the store does not look inside |
| `version` | `{A: 2, B: 1}` | version vector, see 6.2 |
| `timestamp` | 1782432000123 | for "last write wins" tables |
| `expires_at` | optional | TTL |
| `deleted` | false | a **tombstone** if true: "this key was deleted" |

**One table setting per kind of data:**

| Table | Copies N | Default W / R | Conflict rule | TTL |
|---|---|---|---|---|
| `cart` | 3 | 2 / 2 | keep both versions, client merges | 90 days |
| `session` | 3 | 2 / 2 | last write wins | 1 day |
| `recently_viewed` | 3 | 1 / 1 | last write wins | 30 days |

N is the number of copies, W the number of copies that must confirm a write, and R the number that must answer a read.

**The cluster map.** The hash of the key, a number in a fixed range, is cut into **4,096 equal partitions**. A partition (537 MB here, about 490,000 keys) is the unit that is placed, copied, compared and moved. The map says, for each partition, which three nodes hold it: always one per zone. With 36 nodes, each node holds 4,096 × 3 ÷ 36 ≈ 341 partition copies.

Why not `hash(key) mod 36`? Because adding one node would move almost every key; [lesson 07](../01-fundamentals/07_replication_partitioning_consistent_hashing.md) shows the arithmetic. Dynamo's authors tried three ways of cutting the hash ring, and equal-sized partitions spread evenly over the nodes worked best.

## 5. High-level design

```mermaid
flowchart TD
    C["Client library<br/>caches the partition map"] --> K["Coordinator<br/>any node that holds the key"]
    K --> A["Node A, zone 1<br/>copy 1"]
    K --> B["Node B, zone 2<br/>copy 2"]
    K --> D["Node C, zone 3<br/>copy 3"]
    A --> SA[("Storage engine")]
    B --> SB[("Storage engine")]
    D --> SD[("Storage engine")]
```

All nodes run the same program. There is no master: any node can **coordinate** a request, which means that it contacts the copies and counts their answers. The client library knows the partition map and calls one of the three right nodes directly, which saves a network hop. A client without the library may call any node through a load balancer, and that node forwards the request.

**The write path**, with W = 2:

```mermaid
sequenceDiagram
    participant App as Client
    participant K as Coordinator (node A)
    participant B as Node B
    participant C as Node C
    App->>K: put cart 81723 with context
    K->>K: new version, write to own log and memtable
    par to all other copies
        K->>B: replicate
    and
        K->>C: replicate
    end
    B-->>K: ok
    Note over K: 2 of 3 confirmed, so W is reached
    K-->>App: ok with new context
    C-->>K: ok, a little later
```

1. The coordinator creates the new version and stores it.
2. It sends the record to **all** other copies at once, not only to one. W only decides how many confirmations it waits for.
3. As soon as two copies have confirmed, the client gets its answer. The third arrives a moment later, or fails and is repaired (6.3).

**The read path**, with R = 2: the coordinator asks two copies, one for the full value and one only for a short hash of it, to save bandwidth. If the two agree, it returns the value. If they differ, it fetches both versions, returns the newer one (or both, if they conflict) and writes the result back to the stale copy.

**The latency budget:** client to coordinator 0.5 ms, coordinator to a copy 0.5 ms, an SSD read 0.1 ms. The typical request needs 1–2 ms; the rest of the 10 ms is for bad moments, such as a busy node. If one copy is late, the coordinator asks the third one and takes whichever answers first (**speculative retry**), so a single slow node doesn't determine the p99.

## 6. Deep dives

### 6.1 How many copies must answer, and is a leader better?

If **W + R > N**, every read asks at least one copy that has the last confirmed write. With N = 3 the useful settings are:

| W / R | Read sees the last confirmed write? | Survives one lost copy? | Use |
|---|---|---|---|
| 1 / 1 | not guaranteed | yes, even two | recently viewed products |
| **2 / 2** | yes | yes, for reads and writes | the default |
| 3 / 1 | yes | reads yes, **writes no** | data that hardly ever changes |
| 1 / 3 | yes | writes yes, **reads no** | rarely useful |

Assume each copy is reachable 99 % of the time, independently. Then two of three are reachable in 99.97 % of cases, but all three only in 97.03 %. Waiting for all copies makes a system *less* available than a single machine (99 %).

**A quorum is not a transaction.** Two traps that interviewers like:

- A write that reached only one copy is reported as failed, but it stays there, and a later read may spread it. "Failed" means "unknown".
- With W = R = 2, two clients that write at the same time both succeed. The overlap guarantees that you *see* the conflict, not that none exists.

**Alternative: one leader per partition.** All writes of a partition go to one node, which orders them and copies them through a consensus protocol (Raft, Multi-Paxos). There are no conflicts, and "write only if the version is still 7" is easy. DynamoDB chose this: only the leader of a partition serves writes and strongly consistent reads. The price is a pause for the affected partitions while a new leader is elected.

**Decision:** leaderless with N = 3, W = R = 2. The requirement says that accepting an "add to cart" matters most, and a cart can be merged. If the interviewer adds counters, unique names or stock levels, switch to leaders for those tables and say why. (How a shop merges the cart of a guest with the cart of the account: [case 18](18_online_shop_and_flash_sales.md), section 6.1.)

### 6.2 Two versions of the same key

Lena's phone and laptop both change the cart while the network is disturbed. Which version is right?

**Option 1: last write wins (LWW).** Every write carries a timestamp and the largest one survives. It is simple, needs no client logic, and Cassandra does it, separately for every column. But the losing write disappears silently, and "last" depends on clocks. If node A's clock is 200 ms ahead, a write at A beats a write that happened 100 ms *later* at B.

**Option 2: version vectors** (the Dynamo paper says vector clocks). A version is a small map: how many writes has each node coordinated for this key?

- Version `{A: 2, B: 1}` is **newer** than `{A: 1, B: 1}`: no counter is smaller, one is larger. The old one can be dropped.
- `{A: 2, B: 1}` and `{A: 1, B: 2}` are **concurrent**: each has seen a write that the other has not. The store keeps both, called **siblings**.

On the next read the client receives both siblings, merges them (for a cart: all items of both) and writes the result with a version that is newer than both. The diagram in [Visualize it](#visualize-it) shows the complete sequence.

Merging has a weak point that the Dynamo paper names itself: added items are never lost, but **deleted items can come back**, because a plain union cannot see a deletion. The repair is to store the removal as data as well: item, quantity, and a "removed" marker with its own version. Data types with such built-in merge rules are called **CRDTs** (conflict-free replicated data types).

Conflicts are rare: in Amazon's cart service, 99.94 % of the requests in 24 hours saw exactly one version.

**Decision:** LWW for sessions and recently viewed products, where only the newest value has a meaning. Siblings for carts. Synchronise the clocks in any case.

### 6.3 A node is down: three levels of repair

```mermaid
flowchart TD
    W["Write arrives,<br/>node C does not answer"] --> H["Hinted handoff<br/>coordinator keeps the record for C"]
    H -->|"C is back within 3 hours"| OK["All copies equal"]
    H -->|"C was away longer, hints stopped"| RR["Read repair<br/>fixes keys that somebody reads"]
    RR --> AE["Anti-entropy<br/>compares Merkle trees, fixes the rest"]
    AE --> OK
```

**Hinted handoff** treats short failures. The coordinator stores the record together with a *hint*: "this belongs to C". When C is back, the hints are replayed. A node receives 20,000 × 3 ÷ 36 ≈ 1,670 writes per second on average, so one hour of downtime creates 6 million hints, about 6.6 GB spread over the other nodes. So hints are limited; Cassandra's default is [3 hours](https://cassandra.apache.org/doc/latest/cassandra/managing/operating/hints.html), and its documentation calls them "best effort".

Does a hint count as a confirmation? Dynamo said yes: a stand-in node takes the place of the missing one, a **sloppy quorum**. Writes then succeed almost always, but the overlap rule W + R > N no longer holds, because the reads may ask nodes that don't have the write. **Decision:** we count only the three real copies. With one copy per zone, two remain when a zone fails, and W = 2 still works.

**Read repair** fixes a stale copy when a read discovers it. Keys that nobody reads stay wrong.

**Anti-entropy** finds the rest. Two nodes that share a partition must compare about 490,000 records without sending them all. Each builds a **Merkle tree**: the leaves are hashes of small groups of records, and every parent is the hash of its children.

- Equal root hashes mean that the partition is identical: one comparison, done.
- Otherwise compare the children, and follow only the branch that differs. With 4,096 leaves the tree has 12 levels below the root. One wrong record is found after about 25 hash comparisons, and then one group of about 120 records is exchanged.

**Deletes need special care.** If a delete simply removed the record, a copy that was down would still have it, and the repair would copy the "missing" record back: the deleted entry becomes a zombie. So a delete writes a **tombstone**, which wins over older versions. Tombstones may be removed only after every copy has certainly seen them. Cassandra keeps them [10 days](https://cassandra.apache.org/doc/latest/cassandra/managing/operating/compaction/tombstones.html) by default. So run anti-entropy for every partition more often than that, for instance weekly.

**How do nodes know who is there?** Keep two questions apart:

- *Who is alive right now?* Every second, each node exchanges its knowledge with one random other node: **gossip**. News spreads like a rumour: in a small simulation, all 36 nodes knew after 5–7 rounds, and 1,000 nodes after about 10. Each node judges by itself, from the rhythm of the heartbeats, whether another one is dead.
- *Who is a member and owns which partition?* That changes only when an **operator** decides it. A node that is away for ten minutes must not trigger the copying of 183 GB. Dynamo spread this map by gossip too. The safer choice is a small consensus group that numbers each version of the map. Cassandra is moving this way with [transactional cluster metadata](https://cwiki.apache.org/confluence/display/CASSANDRA/CEP-21%3A+Transactional+Cluster+Metadata) in version 6 (alpha releases as of December 2026).

### 6.4 Inside one node: the storage engine

A node receives 5,000 writes per second at peak (180,000 ÷ 36), about 5.5 MB/s, in random key order. Two families of engines exist:

- A **B-tree** changes pages in place. Reads are predictable, but each small write touches a random page.
- An **LSM tree** (log-structured merge tree) never changes a file. It collects writes in memory and writes sorted files in one go.

```mermaid
flowchart TD
    W["put"] --> L[("Write-ahead log<br/>append only")]
    W --> M["Memtable<br/>sorted, in memory"]
    M -->|"full, about 256 MB"| S0["New SSTables<br/>sorted, never changed"]
    S0 -->|"compaction merges files,<br/>keeps the newest version"| S1["Larger SSTables"]
    R["get"] --> M
    R --> BF{"Bloom filter<br/>per SSTable"}
    BF -->|"maybe"| S0
    BF -->|"maybe"| S1
    BF -->|"certainly not"| SK["Skip the file"]
```

**A write** is appended to the **write-ahead log** (so that it survives a crash) and put into the **memtable**, a sorted structure in memory (often a skip list, see [DSA lesson 28](../../08-dsa/28_b_trees_and_skip_lists.ipynb), section 8). When the memtable is full, it is written as an **SSTable** (sorted string table), and the log part is no longer needed. At our peak, a memtable of 256 MB fills in about 47 seconds.

**When is a write safe?** An append only reaches the operating system's memory; a power cut loses it. Forcing the disk after every record is slow. The compromise is **group commit**: collect the records of a few milliseconds, force the disk once, confirm all of them.

**A read** must look into the memtable and into every SSTable that might contain the key. Two things keep that number small:

- A **Bloom filter** per file answers "certainly not here" or "maybe here". About 10 bits per key give a false-alarm rate of 1 %. For 167 million records per node that is about 208 MB of memory. If a key lives in one of 20 files, the filters reduce the useless disk reads from 19 to 0.19 on average.
- **Compaction** merges files in the background and drops overwritten and deleted versions. Without it, our average load would add 158 GB per node and *day*, more than 600 files, although the real data is only 183 GB.

Compaction is a trade between three costs, called **amplification**:

| Strategy | Idea | Disk writes | Files per read | Extra space | Good for |
|---|---|---|---|---|---|
| Size-tiered | merge files of similar size | low | many | high | write-heavy data |
| Levelled | on each level, files don't overlap | high | few | low | reads and overwrites |
| Time window | one file group per hour or day | lowest | few for recent data | low | time series with a TTL |

**Decision:** an LSM tree with levelled compaction. Our values are overwritten often, and the nodes do about three times more reads than writes. If a byte is rewritten 20 times on average (an assumption; measure it), 5.5 MB/s become 110 MB/s of disk writes at peak: noticeable, but fine for an NVMe disk. The B-tree is a respectable alternative; DynamoDB stores its partitions in B-trees with a write-ahead log. Prefer it when reads dominate.

**TTL** fits in nicely: an expired record counts as deleted at the moment of the read, and a later compaction removes it from the disk. No background job searches for old sessions.

### 6.5 What changes when it is only a cache?

Now a database holds the truth, and the store should only make reads fast. The interface is the same, but almost every decision changes, because **losing an entry is allowed**.

| Question | Store (our design) | Cache |
|---|---|---|
| Where is the truth? | here | in the database behind it |
| Where are the data? | on disk, hot part in memory | in memory only |
| Copies | 3, for durability | 1, or 2 so that a failure doesn't flood the database |
| Confirmed writes | 2 of 3 | 1; the replica follows asynchronously |
| Memory or disk is full | alarm, add nodes | **evict** the least useful entry |
| `get` finds nothing | the key doesn't exist | a miss: ask the database, then fill the cache |
| Conflicts, repair | version vectors, Merkle trees | delete the entry and load it again |
| Restart | replay the log | start empty, warm up |

**Sizing the cache.** Assume the hottest 10 % of the keys serve 90 % of the reads. That is 200 million entries × 1,100 bytes = 220 GB. With 25 GB of data per node we need 9 nodes. Each would serve (300,000 + 60,000) ÷ 9 = 40,000 operations per second, below the rule of thumb of 100,000 for a Redis node. So **memory** sizes the cache, while the **request rate** sized the store.

**Eviction and TTL** are two different things. TTL removes entries because they are *too old to trust*. Eviction removes good entries because there is *no room*. Redis approximates LRU: it samples [five random keys by default](https://redis.io/docs/latest/develop/reference/eviction/) and evicts the one that has not been used for the longest time, which saves the memory for a full ordering. The [caching lesson](../01-fundamentals/04_caching.md) compares the policies.

**Losing a cache node.** With a hit ratio of 90 %, the database sees 30,000 misses per second at peak. If one of nine nodes disappears, its keys miss as well: another 30,000 per second. The database load **doubles**. That is the real reason for a replica of a cache node. Facebook described a cheaper variant in [2013](https://www.usenix.org/conference/nsdi13/technical-sessions/presentation/nishtala): a small pool called *Gutter*, about 1 % of the servers, steps in for failed ones and keeps entries only briefly.

**Redis Cluster** shows the cache side of our decisions: [16,384 hash slots](https://redis.io/docs/latest/operate/oss_and_stack/reference/cluster-spec/) instead of our 4,096 partitions, one primary per slot, asynchronous replicas. Its specification says openly that confirmed writes can be lost during a failover. For a cache that is fine. For carts it is not.

Would a cache in front of a relational database have been enough for our shop? Check the writes: 60,000 per second pass through every cache and hit the database, which handles a few thousand per node. **A cache doesn't remove writes.** Here you need the store.

## 7. Failure modes and operations

| What breaks | What users see | How you notice | What the system does |
|---|---|---|---|
| One node | nothing; slightly higher p99 | hints grow, node marked down | two copies answer, hints collect |
| One zone | nothing, if the capacity was planned | one third of all nodes down | 24 nodes carry the peak (section 2) |
| Two nodes in two zones | errors for partitions that lived on both: 1 in 144, about 0.7 % | `UNAVAILABLE` rate | the table could fall back to W = R = 1; the owner decides that in advance |
| A disk dies | nothing | disk errors | a new node copies 183 GB from many peers: about 30 minutes at 100 MB/s |
| Compaction falls behind | reads become slower and slower | number of SSTables per read | limit writes, give compaction more disk time |
| A clock is wrong | with LWW, updates "do not stick" | clock-offset monitoring | take the node out |

**Adding a node.** The operator adds it, the new map assigns it an equal share of partitions (about 315, taken from the 12 other nodes of its zone), and the files are streamed at a limited rate. During the copy, new writes go to the old *and* the new owner. Only when a partition is complete does the map switch its reads. In practice you add three nodes, one per zone.

**Watch** p99 per node, hints waiting, partitions not repaired for a week, SSTables per read, disk usage (compaction needs free space) and the share of reads that found siblings.

## 8. Trade-offs

| Decision | Alternative | Why this one | When you'd switch |
|---|---|---|---|
| Leaderless, N = 3 | leader per partition with Raft or Paxos | writes are accepted while any two copies live | counters, unique names, conditional writes |
| W = R = 2 | W = R = 1 | reads see confirmed writes | data that may be stale, lowest latency |
| Strict quorum | sloppy quorum | the overlap rule keeps its meaning | "never reject a write" is worth more than fresh reads |
| Siblings for carts, LWW elsewhere | LWW everywhere | no silently lost items | clients can't be trusted to merge |
| 4,096 fixed partitions | random virtual nodes | even load, simple copy and repair | the data grows so much that partitions exceed some 10 GB |
| LSM tree, levelled | B-tree | sequential writes, cheap overwrites | read-dominated, very stable latency |
| Operator decides membership | automatic | no copying because of a short failure | thousands of nodes, where failures are daily business |

## Visualize it

This is the critical path of 6.2: a cart is changed on two sides of a network failure and becomes whole again.

```mermaid
sequenceDiagram
    participant P as Phone
    participant A as Node A
    participant B as Node B
    participant L as Laptop
    Note over A,B: both hold bread, version A1
    Note over A,B: network failure between A and B
    P->>A: put bread + milk, based on A1
    Note over A: version A2
    L->>B: put bread + tea, based on A1
    Note over B: version A1 B1
    Note over A,B: connected again,<br/>copies exchanged
    P->>A: get cart
    A-->>P: two siblings, A2 and A1 B1
    P->>A: put bread + milk + tea, based on both
    Note over A,B: version A3 B1,<br/>newer than both
```

*Reading the diagram:* neither `{A: 2}` nor `{A: 1, B: 1}` contains the other, so nobody may throw one away. The phone merges and names both versions as its basis. The new version `{A: 3, B: 1}` is at least as large in every counter, so all copies can drop the siblings. (To keep the picture small, each side accepts a write with one copy, as with W = 1. With W = 2 the same conflict appears when two clients write at the same moment.)

## Common mistakes

- **Mixing up Dynamo and DynamoDB.** One is leaderless with quorums, the other has a leader per partition. Say which one you mean.
- **"W + R > N means strong consistency."** It means that reads overlap with confirmed writes. Concurrent writes, failed writes and sloppy quorums still produce surprises.
- **Deleting a record by removing it.** A repaired copy brings it back. Write a tombstone, and repair more often than tombstones are removed.
- **Forgetting the copies in the estimate.** Three copies and two reads per request more than double the load of the nodes.
- **Re-replicating at once when a node is silent.** A restart takes minutes, copying hundreds of gigabytes takes longer and overloads the others.
- **Offering an LSM tree without compaction.** The interviewer's next question is what a read does with 600 files.
- **Building a cache with the machinery of a database.** If the data can be loaded again, drop quorums, repair and disks, and talk about hit ratio and eviction.

## Interview corner

**Q1. What if traffic grows 100×?**

<details><summary>Answer</summary>

The design scales by adding nodes: 78 million node operations per second need about 2,600 nodes at 30,000 each, plus reserve. Before that, reduce the work: a cache or R = 1 for tables that accept stale data halves the read load. Three parts don't scale silently. The number of partitions is fixed at 4,096, so choose more or allow splitting. One gossip cluster of thousands of nodes is hard to operate, so split into several clusters ("cells") by table or customer; the failure of one then hits only a part of the users. And hot keys don't become colder when you add nodes.
</details>

**Q2. One key receives 200,000 reads per second. What happens?**

<details><summary>Answer</summary>

Only its three copies can serve it. With R = 2 that is 400,000 node operations on three nodes, more than 130,000 each: they collapse, together with all other keys they hold. Remedies in this order: merge identical reads at the coordinator (one read answers many waiting requests), cache the key in the client or the application for a second, read with R = 1, and for a hot *write* key split it into several keys and add them up when reading. Detect it by counting the most frequent keys per node.
</details>

**Q3. Is W = R = 2 with N = 3 strongly consistent?**

<details><summary>Answer</summary>

Not in the strict sense (linearizable). A read overlaps with every *confirmed* write. But two concurrent writes can both succeed, a write reported as failed may still appear, and while a write is on its way, one reader can see the new value and a second reader, slightly later, the old one, unless the store repairs the copies before it answers. If you need "exactly one winner", use a consensus protocol for that key.
</details>

**Q4. A customer deletes the account. When is the data really gone?**

<details><summary>Answer</summary>

The tombstone hides the data immediately. The bytes disappear from a copy when compaction merges the tombstone with the old record; backups live longer. State the maximum time in the privacy policy, or encrypt each user's data with an own key and destroy the key.
</details>

**Q5. Can the store answer "all sessions of user 17"?**

<details><summary>Answer</summary>

Not with a hashed key: neighbouring keys lie on different partitions, and you'd have to ask all of them. If the question is known in advance, extend the model: a *partition key* (user 17) chooses the partition and a *sort key* (session ID) orders the records inside it. Then it is one partition and a short range. That is the model of Cassandra and DynamoDB. For unknown questions, copy the data into another system.
</details>

## Exercises

### Exercise 1 — choose N, W and R (easy)

Choose settings and a conflict rule, with one sentence of reasoning each: (a) feature switches, read by every server each second, changed twice a day; (b) sensor readings, 500,000 per second, losing a few is fine; (c) the shipping address of a customer.

<details><summary>Solution</summary>

- **(a) Feature switches:** N = 3, W = 3, R = 1 gives cheap reads that always see the last confirmed write. The change fails if one copy is down, but it can be repeated a minute later. W = 2 and R = 1 plus a short cache is also defensible, because switches may be a few seconds late. LWW.
- **(b) Sensor readings:** N = 2 or 3, W = 1, R = 1. Every reading has its own key (sensor and time), so conflicts can't occur.
- **(c) Address:** N = 3, W = R = 2: the customer must see the new address right after saving. LWW is acceptable, because two simultaneous changes by one person are rare; showing siblings to the user would confuse more than it helps.
</details>

### Exercise 2 — newer or concurrent? (easy)

Compare the pairs: (a) `{A: 3, B: 1}` and `{A: 2, B: 1}`; (b) `{A: 1}` and `{B: 1}`; (c) `{A: 2, B: 2}` and `{A: 2, B: 2, C: 1}`; (d) `{A: 4, B: 1, C: 1}` and `{A: 3, B: 2, C: 1}`. For the concurrent ones, which version does the merged write get if node A coordinates it?

<details><summary>Solution</summary>

A missing counter counts as 0.

- **(a)** The first is newer. **(c)** The second is newer.
- **(b)** Concurrent. Take the larger value of each counter, then add one for the coordinator: `{A: 2, B: 1}`.
- **(d)** Concurrent: A is larger in the first, B in the second. Merged by A: maximum `{A: 4, B: 2, C: 1}`, then `{A: 5, B: 2, C: 1}`.
</details>

### Exercise 3 — five hours of downtime (medium)

A node is off for five hours at average load. The hint window is three hours. Describe the state of its data when it returns, how much is missing, and what repairs it. What would you have done differently if the outage had lasted twelve days?

<details><summary>Solution</summary>

- The first three hours are kept as hints: 1,667 writes/s × 10,800 s = 18 million records, about 19.8 GB. They are replayed at a limited rate after the return.
- The last two hours are missing: 12 million writes, about 13 GB (fewer distinct keys, because some were overwritten).
- Meanwhile reads with R = 2 are correct: at least one of the two copies has the newest version, and read repair fixes the keys that are read.
- An anti-entropy run for this node's 341 partitions fixes the rest. Start it at once instead of waiting for the weekly run.
- **Twelve days** is longer than the tombstone period of 10 days. The other copies may have removed tombstones already, so the old records of this node could bring deleted data back. Don't let it join. Wipe it and fill it as a new node.
</details>

### Exercise 4 — a unique user name (hard)

A product manager asks: "Can we also store user names here? Each name may exist only once." Show how the current design fails, then propose a change.

<details><summary>Solution</summary>

**How it fails.** Two people request "mia" at the same moment. Both clients read (nothing found, R = 2), both write (W = 2 succeeds twice). With LWW one of them silently loses the name after being told "ok". With siblings the store reports a conflict later, when both people already use the name. A quorum doesn't create an order between the two writes.

**What is needed:** the operation "write only if absent", with one order for all attempts on this key.

- **Consensus per key:** the copies agree with a Paxos-style protocol before the write counts. Cassandra offers this as lightweight transactions. It needs several round trips instead of one, which is fine for registrations (a few per second).
- **A leader per partition** for this table: the leader checks and writes, and copies the result to a majority before it confirms.
- **Or keep names elsewhere:** a relational table with a unique constraint. A few hundred registrations per second fit on one node.

**Recommendation:** the relational table if the company has one already; otherwise the conditional write for this one table. Not for all tables: carts would pay with latency and availability for a guarantee that they don't need.
</details>

## Recap

- State first whether the store holds the truth or is a cache. This one answer decides about copies, quorums, repair and disks.
- Count the copies in the estimate: 360,000 client requests became 780,000 node operations, and they sized the cluster.
- N = 3 with one copy per zone and W = R = 2 survives a zone and lets reads see confirmed writes, but it doesn't order concurrent writes.
- LWW is simple and loses data silently; version vectors detect conflicts and leave the merge to someone who understands the data.
- Hints fix short failures, read repair fixes what is read, Merkle trees fix the rest. Tombstones must live longer than the interval between repairs.
- An LSM tree turns random writes into sequential ones; Bloom filters and compaction keep its reads fast.
- A cache relieves the database of reads, not of writes, and losing a cache node is a load problem, not a data problem.

## Go deeper

- [Dynamo: Amazon's Highly Available Key-value Store (2007)](https://www.allthingsdistributed.com/files/amazon-dynamo-sosp2007.pdf) — the original; sections 4 and 6 contain nearly everything in this lesson, including the experience in production.
- [Amazon DynamoDB: A Scalable, Predictably Performant, and Fully Managed NoSQL Database Service (2022)](https://www.usenix.org/conference/atc22/presentation/elhemali) — the leader-based successor, with replication groups, log replicas and admission control.
- [Apache Cassandra — Dynamo architecture](https://cassandra.apache.org/doc/latest/cassandra/architecture/dynamo.html) — the same ideas in a system you can run today: tokens, gossip, consistency levels, repair.
- [RocksDB overview](https://github.com/facebook/rocksdb/wiki/RocksDB-Overview) — memtable, log, SSTables and compaction styles of the most used embedded LSM engine.
- [Redis Cluster specification](https://redis.io/docs/latest/operate/oss_and_stack/reference/cluster-spec/) — hash slots, redirections, and an honest section about lost writes.
- [How Discord stores trillions of messages (2023)](https://discord.com/blog/how-discord-stores-trillions-of-messages) — hot partitions, compaction trouble and request merging in a real Cassandra-style system.
- [Jepsen analyses](https://jepsen.io/analyses) — what distributed databases really do when the network breaks.

**Next:** [lesson 04 — News feed](04_news_feed.md).
