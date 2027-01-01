# Replication, partitioning and consistent hashing — copies, slices, and who owns what

**10 · System design › Fundamentals · Lesson 07** · ~85 min · Level: Core · Prerequisites: [lesson 06 — Databases in system design](06_databases_in_system_design.md), [Replication, sharding and scaling](../../02-core-cs/01-databases/15_replication_sharding_and_scaling.md) · updated: 2026-12-26

> **Companion lab:** [`07_replication_partitioning_consistent_hashing_lab.ipynb`](07_replication_partitioning_consistent_hashing_lab.ipynb) — draw the ring, watch keys move, measure virtual nodes, crash a machine, and split a hot key.
> **Assignment:** [SD-07 · Partitioning the activity data of 30 million fitness bands](../03-assignments/SD-07_replication_partitioning_consistent_hashing.md).

## What you'll learn

- Turn **replication lag** into a design decision: which reads tolerate it, how to route the others, and what a failover can lose.
- Compare **range, hash and directory** partitioning, and combine them in a compound key.
- Find **hot spots** and "celebrity" keys with arithmetic, and pick a fix.
- Plan a **rebalancing**: how much data moves, how fast, and what can go wrong.
- Explain **consistent hashing** with **virtual nodes**, and say when fixed slots are the better choice.
- Handle **secondary indexes** on partitioned data.

## Big picture

Two very different things are called "adding database servers":

- **Replication**: every server has the *same* books. If one library burns down, nothing is lost, and more readers can be served. But each new book must be bought for every library.
- **Partitioning** (sharding): every library has *different* books. Together they hold far more. But you must know where to go, and a question like "how many books are about cats?" sends you to all of them.

Large systems do both: they cut the data into partitions, and keep several copies of each. The databases section explained the mechanics. Here you design with them.

**Running example.** *Loop* is a music streaming service. It stores one row for each song that someone plays.

| Assumption | Value |
|---|---|
| Plays | 50 million daily users × 40 songs = 2 billion per day |
| Writes | 20,000 per second on average, **60,000 at peak** (3 ×) |
| Size | 100 bytes per play → 200 GB per day, 73 TB per year, **219 TB with 3 copies** |
| Query A | "my recently played songs", newest first |
| Query B | "how often was this song played today?" |
| Query C | "all plays of yesterday", to pay the artists |

One node takes a few thousand writes per second; we calculate with 3,000. With three copies, the cluster must absorb 180,000 writes per second, so we need about **60 nodes**, each with 3.65 TB after a year. Replicas alone could never do this ([lesson 06](06_databases_in_system_design.md), section 5). Partitioning is required.

## 1. Replication lag: from a number to a promise

In the usual setup one replica of each partition is the **leader** and takes all writes. **Followers** copy its log, mostly **asynchronously**: the leader answers "done" before they have the change. The delay is the **lag**. It is often a few milliseconds. It becomes seconds or minutes when a follower replays a large batch job, runs a long report, or has a weak network.

**What users notice.** Three effects, each with a name for the promise that prevents it:

| The user sees | Promise that prevents it | Cheapest way to keep it |
|---|---|---|
| "I added a song to my list, and it's gone" | **read-your-writes** | read your own fresh data from the leader |
| "Refresh: 12 songs. Refresh again: 11 songs" | **monotonic reads** | always send one user to the same follower |
| "The answer is there, but not the question" | **consistent prefix** | keep related rows in one partition |

**Three ways to route reads**, from simple to precise:

1. **By time.** After a write, send this user's reads to the leader for 10 seconds. One flag in the session. Wrong when the lag exceeds 10 seconds.
2. **By data.** *Own* profile and lists from the leader, everything else from followers. No state needed. Works when users mostly write their own data.
3. **By position.** The write returns its position in the log. The next read carries it, and a follower answers only if it has replayed at least that far. Exact, but every layer must pass the position along.

```mermaid
sequenceDiagram
    participant U as App
    participant L as Leader
    participant F1 as Follower 1
    participant F2 as Follower 2
    U->>L: add song to list
    L-->>U: ok, log position 812
    L-)F1: position 812
    U->>F2: read list, need 812
    F2-->>U: I am at 790, try another
    U->>F1: read list, need 812
    F1-->>U: list with the new song
```

**What failover does with the lag.** If the leader dies, a follower takes over. Everything it hadn't received is **gone**, although the user saw "done". Each of Loop's 60 nodes leads about 1,000 writes per second. With a lag of 200 ms, about 200 confirmed writes disappear. For play counts that's fine. For payments it isn't: there you wait for at least one follower before you confirm (*semi-synchronous*), and pay one more round trip, about 0.5 ms inside a data centre. So lag is not only a freshness problem. It is also your **possible data loss**; operations people call it the *recovery point objective* (RPO).

**Which kind of replication?** Take a single leader per partition unless you have a reason not to:

| Layout | Reason to choose it | What you get in return |
|---|---|---|
| **Single leader** | the default: one order of writes, no conflicts | a short write pause during failover |
| **Multi-leader** | users in several regions must write fast locally, or devices work offline | conflicting writes that *you* must resolve, see [lesson 20 — Systems in several regions](20_multi_region_systems.md) |
| **Leaderless, quorums** | writes must go on while nodes fail | conflicts and subtle consistency, see [lesson 08 — Consistency, CAP and consensus](08_consistency_cap_and_consensus.md) |

## 2. Three ways to cut the data

A **partition key** decides which rows live together. There are three schemes for mapping it to a partition:

```mermaid
flowchart LR
    R1["Range<br/>key: user name"] --> R2["split points<br/>G and N"] --> R3["A–F: partition 1<br/>G–M: partition 2<br/>N–Z: partition 3"]
    H1["Hash<br/>key: user id"] --> H2["hash of the id<br/>mod 4,096"] --> H3["one of 4,096<br/>partitions"]
    D1["Directory<br/>key: customer"] --> D2["lookup table"] --> D3["acme: partition 7<br/>zoo: partition 2"]
```

| | **Range** | **Hash** | **Directory** |
|---|---|---|---|
| Neighbouring keys | stay together | are scattered | as you like |
| "From … to …" queries | one or few partitions | **all** partitions | depends |
| Load | uneven; new data often hits one place | even, as long as no single key is hot | you control it |
| Extra parts | a table of split points | none | a lookup service that must never fail |
| Used by | Bigtable, HBase, CockroachDB | Cassandra, DynamoDB, Redis Cluster | many multi-tenant products |

**Combine them.** Good designs hash one part of the key and sort by the rest. For Loop:

```text
partition key: user_id          → hashed: spreads 50 million users evenly
sort key:      played_at DESC   → inside the partition, rows are sorted by time
```

Query A becomes perfect: go to one partition, read the first 50 rows. Now test the key against the other two queries. Query B needs every partition, because the plays of one song are spread over all users. Query C too. **One key serves one kind of question.** The others need a second copy with another key (section 6), or an analytics store.

What if we partition by time instead? Then query C is easy, but look at the writes: every play happens *now*, so all 60,000 writes per second hit the partition "today", while 364 others sleep. Time as the first part of a key is the most common design mistake in this topic.

**Checklist for a partition key:**

1. It is part of the most frequent query.
2. It has many different values (a country is not enough).
3. No value gets much more than its share, today and after your biggest customer signs.
4. Rows that must change in one transaction share it.

## 3. Hot spots and celebrity keys

Hashing spreads *keys*. It does not spread *traffic*. If one key gets a large part of the requests, its partition is hot, however good the hash.

For query B, Loop keeps a table `plays_by_song`, partitioned by `song_id`. On Friday a star releases a song that takes 5 % of all plays. That is 0.05 × 60,000 = **3,000 increments per second on one row**: a full node for one key, plus lock waiting. Adding nodes changes nothing, because the key stays in one place. Managed stores have this limit in writing: a DynamoDB partition is designed for at most 1,000 write units and 3,000 read units per second ([docs](https://docs.aws.amazon.com/amazondynamodb/latest/developerguide/bp-partition-key-design.html)).

| Fix | How | Price |
|---|---|---|
| **Split the key** | write to `song42#0` … `song42#15` at random: 188 per second each | a read adds up 16 rows; you need a list of hot keys |
| **Collect first** | each app server counts in memory and writes once per second | a crash loses up to a second of counts |
| **Cache** (hot *reads*) | short in-process cache, request coalescing | slightly stale data |
| **Own partition** | the directory moves the key to its own node | works up to one node, no further |

For counters, collecting first is usually best: 1,000 app servers × one write per second is still 1,000, so combine it with splitting for the few stars. Detect hot keys automatically (count the top keys per partition), because marketing will not always tell you about the release.

A **large tenant** is the slow version of the same problem. If you partition a business product by customer, one customer will some day be bigger than a node. Decide early how a customer can be cut further, for example `(customer_id, bucket)`.

## 4. Rebalancing: moving house while the party goes on

Nodes are added, replaced and lost. Partitions must then move while users keep reading and writing. A good scheme has four properties: the load is fair afterwards, **as little as possible moves**, nothing stops, and the work is throttled.

**The scheme that fails: `node = hash(key) mod N`.** A key stays only if both remainders agree, so N/(N+1) of all keys move. From 60 to 61 nodes that is 98 %: Loop would copy 215 of its 219 TB to gain one node.

**The scheme that works: put a layer in between.** Keys map to partitions, and partitions map to nodes. Only the second mapping changes.

| Method | Partitions | When a node joins | Watch out |
|---|---|---|---|
| **Fixed number** (Redis Cluster: 16,384 slots) | created once, many more than nodes | whole partitions move to it | too few: you can't grow; too many: overhead |
| **Dynamic splitting** (HBase, CockroachDB) | split when too big, merge when small | takes over some partitions | a new, empty table starts with *one* partition: split it in advance |
| **Ring with virtual nodes** (Cassandra) | defined by the nodes' positions | takes a slice from many nodes | see section 5 |

**How long does it take?** The 61st node must receive its share, 219 / 61 ≈ 3.6 TB. At a throttled 100 MB/s that is **10 hours**. Two lessons follow. Add nodes *before* you need them: at 60 % disk use, not at 95 %. And don't let a program start such a move without a human or strict limits. If a node is only slow, an automatic rebalance adds copying load to a cluster that is already struggling, and makes it worse.

**How the switch works for one partition:** copy a snapshot to the new node, then stream the changes that happened meanwhile, then switch the map entry, then delete the old copy. During the switch, a request that reaches the old node gets the answer "moved, ask node 61".

**Choose the number of partitions for the future.** Notion cut its PostgreSQL data into 480 logical shards on 32 machines in 2021, because 480 can be divided evenly by 32, 40, 48 and many other numbers ([their post](https://www.notion.com/blog/sharding-postgres-at-notion)). For Loop, 4,096 partitions with 3 copies on 60 nodes give about 205 partition copies per node, about 18 GB each after a year: small enough to move one in minutes.

## 5. Consistent hashing, step by step

**The problem.** Every client must find the owner of a key without asking a central table, and few keys may move when nodes change.

**The idea.** Bend the range of hash values into a circle. Hash each *node name* to a point on the circle. Hash each *key* to a point too. A key belongs to **the first node clockwise**. The nodes below are the ones from the lab; the numbers say how far round the circle they sit, from 0 to 100:

```mermaid
flowchart LR
    A["Node A<br/>at 18"] -->|"keys 18–24"| B["Node B<br/>at 24"]
    B -->|"keys 24–47"| E["Node E, new<br/>at 47"]
    E -->|"keys 47–69"| C["Node C<br/>at 69"]
    C -->|"keys 69–88"| D["Node D<br/>at 88"]
    D -->|"keys 88–100<br/>and 0–18"| A
```

*Reading the diagram:* the arrow into a node shows the keys that it owns. Before E joined, C owned everything from 24 to 69. E lands at 47 and takes 24–47 from C. **No other arc changes.** If E dies, the arc goes back to C. (The lab shows the real circle with its keys.)

The lookup is a binary search in a sorted list of node positions, so every client can do it alone, as long as all clients know the same list.

**Why the simple ring isn't enough.** Look at the arcs: before E came, C owned 45 % of the circle and B 6 %. And when a node dies, its *whole* load falls on one neighbour, which may then die as well.

**Virtual nodes.** Give every machine V positions instead of one (`A#0`, `A#1`, …). Now each machine owns many small arcs. The lab measured three effects:

- **Fairer shares.** The typical deviation from a fair share is about 1/√V: 92 % for one position, 24 % for 16, 8 % for 128.
- **Many heirs.** With 8 machines and one position each, one neighbour inherited everything, and its load nearly tripled. With 128 positions, seven machines shared it.
- **Weights.** A machine with twice the disk gets twice the positions.

**Copies on the ring.** The key's replicas are the next N **different machines** clockwise. Different *positions* are not enough: two of them may be the same machine. Good systems also skip machines in the same rack or zone.

**Ring or fixed slots?** An honest comparison, because interviews love the ring more than databases do:

| | Ring with random positions | Fixed partitions + table |
|---|---|---|
| Must be shared | the list of node positions | the table "partition → nodes" |
| Partition sizes | vary | equal |
| Copy, back up or repair one partition | awkward: borders move when nodes join | easy: a partition is a fixed set of files |
| Best for | caches, load balancers, peer-to-peer | databases |

Amazon's Dynamo made the ring famous. Yet the same 2007 paper reports in section 6.2 that the team moved from random positions to equal-sized partitions, because placement and partitioning could then change independently ([Dynamo paper](https://www.allthingsdistributed.com/files/amazon-dynamo-sosp2007.pdf)). In an interview: name the ring, explain why it moves so little, then say that you would use many fixed partitions for a database.

## 6. Secondary indexes: finding data without the partition key

Loop's plays are partitioned by user. How do we answer query B, "plays of song 42"? Two kinds of index exist:

```mermaid
flowchart LR
    Q1["Local index:<br/>plays of song 42?"] --> P1["Partition 1<br/>+ index of its own rows"]
    Q1 --> P2["Partition 2<br/>+ index of its own rows"]
    Q1 --> P3["Partition 3<br/>+ index of its own rows"]
```

```mermaid
flowchart LR
    Q2["Global index:<br/>plays of song 42?"] --> G["Index partition<br/>for songs 40–49"]
    P1["Partition 1"] -.->|"updated a moment later"| G
    P2["Partition 2"] -.->|"updated a moment later"| G
    P3["Partition 3"] -.->|"updated a moment later"| G
```

| | **Local index** (each partition indexes itself) | **Global index** (the index has its own partitioning) |
|---|---|---|
| Write | one partition, one transaction | two partitions; usually updated asynchronously |
| Read by the indexed value | ask **all** partitions, merge | ask one |
| Fresh? | yes | often a little stale (for example in DynamoDB, by [design](https://docs.aws.amazon.com/amazondynamodb/latest/developerguide/GSI.html)) |
| New risk | slow reads | the index has its own hot keys: our star again |

**Why "ask all" hurts.** Suppose a node answers slowly in 1 % of the cases. A query to one node is slow in 1 % of the cases. A query to 60 nodes waits for the *slowest* one: 1 − 0.99⁶⁰ = **45 %** of these queries are slow. This is called *tail amplification*, and [lesson 13](13_observability.md) — observability comes back to it. It also means that more nodes don't help such queries: every query uses all of them.

**Decision for Loop.** Query A uses the main table. Query B gets its own small table of counters per song and hour, fed from the stream of plays. Query C goes to the nightly export. That is the general pattern: **a global index, a materialised view and a "second table" are the same idea**, a copy with another partition key, kept up to date from the first.

## 7. Who knows where a key lives?

The map "partition → nodes" must reach whoever sends the request:

- **A smart client** keeps the map in memory and calls the right node directly. Fastest. The library must exist for every language and must handle an outdated map.
- **A proxy** in the middle (Vitess for MySQL, `mongos` for MongoDB) knows the map. Simple clients, one more hop of about 0.5 ms.
- **Any node** accepts the request and forwards it. Simple too, with one extra hop most of the time.

The map itself must not have two versions of the truth. If two nodes both believe that they lead partition 7, they will both accept writes. So the map usually lives in a small, strongly consistent store such as etcd or ZooKeeper, or inside the database's own consensus group. That is the topic of [lesson 08](08_consistency_cap_and_consensus.md).

## Visualize it

Loop after all decisions, with one play on its way:

```mermaid
flowchart TD
    APP["App server"] -->|"play: user 7, song 42"| ST["Stream of plays"]
    ST --> W["Writer<br/>hash(user 7) = partition 1,211"]
    MAP["Partition map<br/>1,211: nodes 5, 23, 48"] -.-> W
    W --> L[("Node 23<br/>leader of 1,211")]
    L -->|"replicate"| F1[("Node 5<br/>follower, zone B")]
    L -->|"replicate"| F2[("Node 48<br/>follower, zone C")]
    ST --> CNT["Counter job<br/>adds up per second"]
    CNT --> SONG[("Counters by song<br/>star songs split 16 ways")]
    ST --> EXP["Nightly export<br/>for artist payments"]
```

*Reading the diagram:* the left path answers query A, the middle one query B, the right one query C. The same event is stored three times, each time under the key that its question needs. Node 23 leads partition 1,211 and is a follower for many others, so the leaders are spread too: if all leaders sat on a few nodes, those would take all the writes.

## Common mistakes

- **Partitioning by date because the data is a history.** All writes hit "today" → hash the entity, sort by time.
- **Assuming that a good hash prevents hot spots.** It spreads keys, not popularity → find the biggest key and calculate its load.
- **`hash mod N` with the number of nodes.** → Use a fixed number of partitions, or a ring.
- **Choosing a key for storage and forgetting the queries.** Every query then asks every partition → start from the most frequent query.
- **Adding capacity when the disks are full.** Rebalancing itself needs disk, network and hours → act at about 60 %.
- **Reading own writes from a follower.** → Route by data, by time or by log position.
- **Treating asynchronous replicas as "no data loss".** The last moments before a crash can vanish → wait for a second copy where it matters.
- **Placing replicas on the next positions of the ring.** They may be the same machine, rack or zone → ask for different ones explicitly.

## Interview corner

**Q1. How do you choose a partition key?**

<details><summary>Answer</summary>

From the most frequent query and from the write pattern. The key should appear in that query, have many values, carry no value with far more than its share, and keep rows together that change together. Then I test it: where do all writes of this second go? What does the largest user do to it? Which queries now touch all partitions, and can they live with a second copy or some delay? Often the answer is a compound key: hash the entity, sort by time.
</details>

**Q2. Explain consistent hashing. Why virtual nodes?**

<details><summary>Answer</summary>

Nodes and keys are hashed onto a circle, and a key belongs to the next node clockwise. A joining node takes over only the arc before it, about 1/(N+1) of the keys, while `mod N` moves N/(N+1). With one position per node the arcs are very uneven, and a dead node's load falls on one neighbour. With V positions per machine, the deviation shrinks to about 1/√V, a failure is shared by many, and stronger machines get more positions.
</details>

**Q3. One partition runs at 100 % CPU, the others at 20 %. What do you do?**

<details><summary>Answer</summary>

Find out whether it is one key or many. Many moderately busy keys: split the partition or move some keys to another node. One hot key: for reads, cache it and coalesce requests; for writes, split it into several sub-keys or collect updates before writing. If the key design is the reason (dates, a huge customer), plan a new key and migrate. Short term: rate-limit the source. Long term: alert on the top keys per partition.
</details>

**Q4. A user updates a profile picture and sees the old one. Give three fixes and their costs.**

<details><summary>Answer</summary>

Read your own profile from the leader (a bit more leader load, simple). Pin the user to the leader for some seconds after a write (session state; fails if the lag is longer). Pass the log position of the write and read only from a follower that has reached it (exact, but needs support in all layers). The app can also simply show the new picture locally. Making all replication synchronous would work, but slows down every write for one user's convenience.
</details>

**Q5. How would you grow a sharded database from 60 to 80 nodes without downtime?**

<details><summary>Answer</summary>

With many fixed partitions, a quarter of the data (20/80) moves to the new nodes. For each partition: copy a snapshot, stream later changes, switch the map entry, keep the old copy until the check passes. Move few partitions at a time, throttle, and watch latency. Move followers first, leaders last, by a planned handover. Do it early: with 2.7 TB per new node at 100 MB/s, each node needs about 8 hours.
</details>

## Exercises

### Exercise 1 — which scheme? (easy)

Choose range, hash or directory partitioning: (a) a cache of web pages by URL; (b) log lines that are always read as "service X from 14:00 to 14:10"; (c) a business product with 3,000 customers, five of them huge, some of which must stay in the EU.

<details><summary>Solution</summary>

- (a) **Hash** of the URL (ring or fixed slots): only exact lookups, even load.
- (b) **Hash or range on the service, then sorted by time.** Time alone would send all writes to one partition. A very chatty service needs a bucket too: `(service, bucket)`.
- (c) **Directory**: place the five big customers on their own nodes and EU customers in EU partitions. The table has only 3,000 entries, so cache it in every app server.
</details>

### Exercise 2 — moving data (medium)

A cluster of 20 nodes holds 40 TB including copies. You add 5 nodes. How much data moves with (a) many fixed partitions, (b) `hash mod N`? How long does (a) take at 80 MB/s per receiving node?

<details><summary>Solution</summary>

(a) The new nodes must hold 5/25 of the data: **8 TB**, 1.6 TB each. 1.6 × 10¹² B / 8 × 10⁷ B/s = 20,000 s ≈ **5.6 hours**, all five in parallel.

(b) A key stays only if `h mod 20 = h mod 25`. The remainders repeat every 100 numbers (the least common multiple), and only 0 … 19 agree: 20 of 100. So 80 % moves: **32 TB**, four times as much, most of it between old nodes.
</details>

### Exercise 3 — the auction (medium)

An auction site partitions bids by `auction_id`. A famous painting gets 4,000 bids per second in the last minute. The rule: a bid must be higher than the current highest one. Why is splitting the key into 16 parts not a good idea here? What would you do?

<details><summary>Solution</summary>

A counter can be split, because additions can be done in any order. "Is this bid higher than the current maximum?" needs the **one** current value. With 16 parts, two bids could both be accepted as the highest.

Better: put a queue per auction in front, with one consumer that decides in memory, in order, and writes accepted bids in batches. One process can compare far more than 4,000 numbers per second; the slow part was the row lock with one transaction per bid. Also reject bids early that are lower than a cached (slightly old) maximum: the maximum only grows, so such a rejection is always right.
</details>

### Exercise 4 — critique a design (hard)

"We store chat messages in 32 partitions by `hash(message_id)`. Followers are asynchronous, reads go to random followers. For the chat window we ask all partitions for the last 50 messages of the chat." List the problems and propose a better design. (Traffic: 20,000 chat windows opened per second.)

<details><summary>Solution</summary>

**Problems**
1. Every window asks all 32 partitions: 20,000 × 32 = 640,000 partition reads per second, and with 1 % slow answers per node, 1 − 0.99³² = 28 % of the windows are slow.
2. Random followers: messages appear, disappear and come back (no monotonic reads), and the sender may not see their own message.
3. An answer can be visible before the question, because both live in different partitions with different lag.
4. Growing beyond 32 partitions means hashing everything again, if the 32 is the number of nodes.

**Better:** partition key `(chat_id, month)`, hashed; sort key `message_id`, which grows with time. A window is one partition and one sorted read. The order inside a chat is fixed by its leader. Each user is pinned to one replica; own messages are shown at once by the app. Use many fixed partitions, for example 4,096, on however many nodes are needed. A chat with a million members is a hot key for *reads*: cache its latest messages.
</details>

## Recap

- Replication copies, partitioning divides; big systems do both, partition by partition.
- Lag is a freshness problem for readers *and* the amount of data that a failover can lose.
- One partition key serves one kind of question. Hash the entity, sort by time; other questions need another copy.
- Hashing spreads keys, not popularity. Split, collect or cache hot keys.
- Put partitions between keys and nodes. `mod N` moves nearly everything; good schemes move only the new node's share.
- On a ring, a key belongs to the next node clockwise. Virtual nodes bring the deviation down to about 1/√V and share the load of a dead machine.
- Local indexes make reads ask everybody; global indexes make writes touch two places.

## Go deeper

- [Dynamo: Amazon's Highly Available Key-value Store](https://www.allthingsdistributed.com/files/amazon-dynamo-sosp2007.pdf) — the ring, preference lists and three placement strategies, from the people who ran them.
- [Consistent Hashing and Random Trees](https://www.cs.princeton.edu/courses/archive/fall09/cos518/papers/chash.pdf) — the 1997 paper that introduced the idea, for web caches.
- [Notion — Sharding Postgres](https://www.notion.com/blog/sharding-postgres-at-notion) — choosing the key, the number of shards and the migration, told honestly.
- [Discord — How Discord stores trillions of messages](https://discord.com/blog/how-discord-stores-trillions-of-messages) — hot partitions, and request coalescing as the cure.
- [Redis Cluster specification](https://redis.io/docs/latest/operate/oss_and_stack/reference/cluster-spec/) — fixed slots, moving them live, and how clients learn the map.
- [Designing Data-Intensive Applications](https://dataintensive.net/) — the chapters on replication and sharding are the standard text; the second edition appeared in 2026.

**Next:** [lesson 08 — Consistency, CAP and consensus](08_consistency_cap_and_consensus.md).
