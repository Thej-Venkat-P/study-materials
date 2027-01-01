# Distributed message queue — build your own Kafka, from a file on one disk to a cluster that survives failures

**10 · System design › Case studies · Lesson 21** · ~130 min · Level: Stretch · Prerequisites: [message queues and streaming](../01-fundamentals/09_message_queues_and_streaming.md), [replication and partitioning](../01-fundamentals/07_replication_partitioning_consistent_hashing.md), [consistency and consensus](../01-fundamentals/08_consistency_cap_and_consensus.md) · updated: 2027-01-02

> **Before you read:** take 45 minutes and design a service to which 200 teams can send records, and from which other teams read them, in order, as often as they like. What is stored, where, and when do you tell the sender "your record is safe"?

## What you'll learn

- Store a stream of records in **segment files** and find any offset with a **sparse index**.
- Explain why an ordinary disk can serve millions of records per second: batches, page cache, zero copy.
- Follow the **high watermark** step by step, and say which records survive when a leader fails.
- Choose `acks` and `min.insync.replicas`, and calculate what the choice costs.
- Describe what happens when a member of a **consumer group** dies, and why some records are processed twice.
- Use **retention**, **compaction** and **tiered storage** for three different needs.
- Say what changes when messages are **deleted after processing**, as in SQS and RabbitMQ.

## Big picture

Think of the logbook of a ship. Every event is written on the next free line, in ink. Nobody erases a line. The captain reads today's page, the insurance company reads last month's, and each of them keeps their own bookmark. For safety, two officers copy each new line into their own books. If the logbook falls into the sea, one of the copies becomes the official one.

This is the whole design. The book is a **log**, a file where we only add at the end. The line number is the **offset**. The bookmark is the **committed offset** of a reader. The copies are **replicas**.

[Lesson 09](../01-fundamentals/09_message_queues_and_streaming.md) explained how to *use* such a system: topics, partitions, keys, delivery guarantees. Here we build the **broker** itself, the server that stores the records. We follow Apache Kafka, because its design is public and well documented. Statements about Kafka are valid for version 4.4, [released in October 2026](https://kafka.apache.org/blog/2026/10/22/apache-kafka-4.4.0-release-announcement/).

What makes this system special:

| Property | Consequence |
|---|---|
| The broker doesn't know what a record means | it can move bytes in large blocks without looking inside |
| Reading doesn't change anything | ten readers cost ten times the network, but no extra bookkeeping |
| A confirmed record must survive a dead server | the confirmation has to wait for copies, and this is the hardest part |
| The data never fits into memory | but almost all readers want the newest part, which does |

**Try it yourself:** the [lab](21_distributed_message_queue_lab.ipynb) builds the log, the index, compaction, a consumer group and a failing leader in Python.

## 1. Requirements

**Questions you would ask first,** with the answers we assume:

| Question | Answer |
|---|---|
| A queue of jobs, or a stream that many teams read? | a stream; section 6.8 shows what a job queue needs |
| How much data, how large is a record? | 1 million records per second on average, 1 KB each |
| How many independent readers per record? | four groups on average |
| How long are records kept? | 7 days, for some topics for ever |
| Which order is promised? | per key, so within one partition |
| May a confirmed record get lost? | no, also not when one data centre of the region burns |
| How late may a record arrive? | 50 ms at p99 from sender to reader |

**Functional requirements**

1. Create a **topic** with a number of partitions.
2. **Append** records to a partition and get their offsets.
3. **Read** from any offset that is still stored, again and again.
4. Share the partitions of a topic between the members of a **consumer group**, and remember the group's position.
5. Delete old records by age or size, or keep only the newest record of each key.

**Non-functional requirements**

- **Throughput:** 3 GB/s of new data at peak, and four times that for reading.
- **Durability:** a confirmed record survives the loss of any one server and of any one zone. (A **zone** is a data centre of a region with its own power and network.)
- **Availability:** if a server fails, its partitions accept writes again within 15 seconds.
- **Growth:** new servers take over load without a pause.

**Out of scope:** the meaning of the records, schemas, processing with windows ([lesson 16](../01-fundamentals/16_batch_and_stream_processing.md)), copies in another region ([lesson 20](../01-fundamentals/20_multi_region_systems.md)).

## 2. Estimates

One day ≈ 10⁵ s, peak = 3 × average, decimal units (1 KB = 1,000 bytes).

| Quantity | Calculation | Result |
|---|---|---|
| New data | 1 M/s × 1 KB | 1 GB/s, **3 GB/s at peak** |
| Records per day | 1 M × 10⁵ | 100 billion, 100 TB |
| Written to disks at peak, three copies | 3 GB/s × 3 | **9 GB/s** |
| Sent between brokers for the copies | 3 GB/s × 2 | 6 GB/s |
| Sent to consumers | 3 GB/s × 4 groups | 12 GB/s |
| Stored for 7 days | 100 TB × 7 | 700 TB, **2.1 PB with three copies** |

Divide this by 30 brokers, ten in each of three zones:

| Per broker at peak | Calculation | Result |
|---|---|---|
| Incoming | 9 GB/s ÷ 30 | 0.3 GB/s = 2.4 Gbit/s |
| Outgoing | (6 + 12) GB/s ÷ 30 | 0.6 GB/s = 4.8 Gbit/s |
| Outgoing when a zone is lost | (3 + 12) GB/s ÷ 20 | 6 Gbit/s |
| Disk space | 2.1 PB ÷ 30 | **70 TB** |
| Copies of partitions, with 2,000 topics of 10 partitions | 20,000 × 3 ÷ 30 | 2,000, a third of them as leader |

**What the numbers decide**

- **The network sends more than the disks receive.** Each record is written three times but sent six times. So sending must be cheap. That is section 6.1.
- **CPU and network are fine, the disk space is the problem.** 30 brokers with a 10 or 25 Gbit/s network have enough reserve, also without one zone. But 70 TB per broker means that replacing a broken one takes 70 TB ÷ 500 MB/s ≈ **39 hours**. During that time these partitions have only two copies. Section 6.6 moves old data away.
- **One request per record is impossible.** 3 million requests per second would keep the processors busy with unpacking requests. Records must travel in groups.

## 3. API

Five calls are enough. Clients use a binary protocol over TCP; here it is as text:

```text
produce(topic, partition, batch, acks)             → base_offset
    batch = { producer_id, epoch, first_sequence, records: [ { key, value, time }, … ] }

fetch(topic, partition, offset, max_bytes, max_wait) → { records, high_watermark }

join_group(group, member, topics)                  → { member_epoch, partitions: [3, 7] }
commit(group, member_epoch, { partition: offset })

find_offset(topic, partition, time)                → offset
```

Four details matter:

- **The client chooses the partition,** and talks directly to the broker that leads it. There is no router in the middle that would carry 15 GB/s. The client asks any broker for a map "partition → leader" and keeps it. If the map is old, the broker answers "not the leader", and the client loads the map again.
- **`fetch` is a pull.** The consumer asks when it is ready, so a slow consumer can never be flooded. To avoid asking a thousand times per second for nothing, the broker holds the request until there is data or `max_wait` ends. This is a **long poll**. (SQS has the same under the name *wait time*.)
- **`commit` contains the offset of the *next* record to read.** If you have processed 0 to 41, you commit 42. Mixing this up by one is a popular bug.
- **A batch has one number for the producer and a sequence.** Section 6.7 uses them against duplicates.

## 4. Data model

On the disk of a broker, a partition is a folder with files:

```text
payments-3/                                  topic "payments", partition 3
  00000000000000000000.log                   records 0 to 999,999
  00000000000000000000.index                 offset → position in the .log file
  00000000000000000000.timeindex             time → offset
  00000000000001000000.log                   records 1,000,000 to …
  00000000000001000000.index
  00000000000001000000.timeindex
  leader-epoch-checkpoint                    which leader started at which offset
```

| Data | Where | Access |
|---|---|---|
| Records | `.log` files, called **segments**; the file name is the first offset | append at the end, read forward |
| Index | two small files per segment | binary search |
| Positions of groups: (group, topic, partition) → offset | an internal topic, `__consumer_offsets`, on the brokers | the newest value per key |
| Cluster metadata: brokers, topics, leaders, replicas in sync | an internal log on the **controllers** | every broker follows it |
| Open transactions | an internal topic, `__transaction_state` | the newest value per key |

Look at the last three rows. The system stores its own state in its own logs. So there is only one mechanism for replication and recovery, and it must be correct.

**Why no database?** A B-tree can find any record by any key and change it. We need neither. Records are never changed, and the only question is "give me everything from offset *n* on". A plain file answers it with one search and one long read. The cost of a write doesn't depend on how much is stored already, and deleting old data is deleting a whole file.

## 5. High-level design

```mermaid
flowchart TD
    P["Producers<br/>batch per partition"] -->|"3 GB/s"| L
    subgraph Z["30 brokers in three zones"]
        L["Leader of<br/>payments-3<br/>zone A"]
        F1["Follower<br/>zone B"]
        F2["Follower<br/>zone C"]
        F1 -->|"fetch"| L
        F2 -->|"fetch"| L
    end
    L -->|"records up to the<br/>high watermark"| C["Consumer groups"]
    K["Controllers<br/>3 servers, Raft"] -->|"who leads what"| L
    L -->|"closed segments"| O[("Object storage<br/>old records")]
```

*Reading the diagram:* for each partition one broker is the **leader**. The other copies are **followers**. They get the data with the same `fetch` call as consumers: they ask, nobody pushes. A broker is the leader for about 670 partitions and a follower for about 1,330 others, so the load is spread.

**Write path**

1. The producer collects records for each partition for a few milliseconds and sends them as one compressed batch to the leader.
2. The leader checks the batch, gives it offsets and appends it to the active segment. "Written" means here: handed to the operating system. It is in memory and will reach the disk a bit later.
3. Both followers fetch the batch and append it to their files.
4. When all followers that are in sync have it, the leader confirms the batch to the producer. Only now can consumers see it.

**Read path**

1. The consumer asks the leader for records from offset 1,000,090.
2. The leader finds the segment and the position, and sends a block of bytes, up to the **high watermark**: the border between records that are safe and records that aren't yet.
3. The consumer unpacks, processes, and commits its new position every few seconds.

## 6. Deep dives

### 6.1 One broker, one disk, very fast

**Write in order.** A spinning disk needs about 10 ms to move its head to another place. If each record went to its own place, we would get 100 records per second. If the head stays and writes one long line, the disk takes about 200 MB/s, which is **200,000 records of 1 KB**. The factor is 2,000. An SSD has no head, and the difference is smaller, but long sequential writes are still the kindest load for it. So: append only.

There is a catch. With 2,000 partitions per broker the disk writes to 2,000 files at the same time. The operating system saves us: it collects the data in memory and writes large pieces per file.

**Use the page cache.** Linux keeps file pages in free memory, the **page cache**. A record that was just written is still there. A consumer that is two seconds behind reads from memory without touching the disk. Our broker gets 0.3 GB/s at peak, so 100 GB of free memory hold the last **333 seconds**, more than five minutes. Kafka doesn't build its own cache. Its [documentation](https://kafka.apache.org/44/design/design/) gives the reasons: the data would be in memory twice, a large Java heap makes garbage collection slow, and the page cache stays warm when the broker process restarts.

**Don't touch the bytes.** The usual way from file to network copies data four times: disk → page cache → program → socket buffer → network card. The program only passes the bytes on. The system call `sendfile` tells the kernel to send pages from the cache directly to the network card. This is called **zero copy**. It works only because a batch has the same format everywhere: as sent by the producer, in the file, and as received by the consumer. If the broker had to change a batch, it would have to load it. Encryption with TLS also removes the advantage, because the bytes must be encrypted in the program.

**Send groups.** A Kafka producer collects up to 16 KB per partition and waits [at most 5 ms](https://kafka.apache.org/44/configuration/producer-configs/) for more records (`batch.size`, `linger.ms`). A batch is also compressed as a whole, and records of one topic look alike, so this works much better than compressing each one. The broker stores and sends the batch in compressed form.

LinkedIn measured the effect of all four ideas in 2014: [about 820,000 records of 100 bytes per second](https://engineering.linkedin.com/kafka/benchmarking-apache-kafka-2-million-writes-second-three-cheap-machines) from one producer thread without copies, and 420,000 with three synchronous copies.

**Find an offset: the sparse index.** Records have different lengths, so the position in the file can't be calculated. A full index would have one entry of 8 bytes per record. Instead Kafka adds an entry only [after every 4 KB](https://kafka.apache.org/44/configuration/broker-configs/) of data. A segment of 1 GiB then has 262,144 entries, 2 MiB.

Example: a consumer wants offset **1,000,090**.

| Entry | Offset minus 1,000,000 | Position in the file |
|---|---|---|
| 0 | 0 | 0 |
| 1 | 38 | 4,120 |
| 2 | **77** | **8,250** |
| 3 | 119 | 12,400 |

```mermaid
flowchart LR
    Q["Wanted:<br/>offset 1,000,090"] --> S["1 · largest file name<br/>not above it:<br/>1000000.log"]
    S --> I["2 · binary search<br/>for 90 in the index:<br/>entry 77"]
    I --> R["3 · read from<br/>position 8,250"]
    R --> F["4 · skip 77 to 89,<br/>return from 90 on"]
```

*Reading the diagram:* step 1 needs no disk, because the file names are in memory. Step 2 takes at most 18 comparisons. Steps 3 and 4 read little more than 4 KB too much. That is nothing compared with the 1 MB that the consumer will get. The entry stores the offset *relative* to the file name, so 4 bytes are enough.

### 6.2 How many partitions?

A partition is the unit of everything: of order, of parallel reading, of copying, of moving load. Three borders help to choose the number for one topic:

- **Consumers.** Each partition has one reader per group. If the topic gets 3,000 records per second and one consumer manages 200, you need at least 15 partitions.
- **Throughput.** Plan with about 10 MB/s per partition, so that one slow consumer process can follow. Our 3 GB/s need at least 300 partitions in total.
- **Cost of too many.** Each partition has open files on three brokers, a fetch position, and an entry that must be changed when its leader fails. And the more partitions, the smaller each batch.

The last point is easy to miss. Our 20,000 partitions get 150 records per second each, if the load were equal. In 5 ms that is 0.75 records: no batch at all. In reality a few large topics carry most of the load and have good batches, and the small ones don't matter. But a small topic with 500 partitions is a mistake.

### 6.3 Copies: the high watermark, step by step

Three terms first. The **log end offset** (LEO) of a copy is the offset that its next record will get. The **in-sync replicas** (ISR) are the copies that keep up with the leader, including the leader itself. The **high watermark** (HW) is the smallest LEO among them. Everything below the HW is stored on every copy in the ISR, so it is **committed**. Consumers can't read above it.

Three copies, and offsets 0 to 3 are stored everywhere. Now one record arrives:

| Step | What happens | A (leader): LEO / HW | B: LEO / HW | C: LEO / HW |
|---|---|---|---|---|
| 0 | start | 4 / 4 | 4 / 4 | 4 / 4 |
| 1 | producer sends record 4 | **5** / 4 | 4 / 4 | 4 / 4 |
| 2 | B fetches from 4 and gets record 4 | 5 / 4 | **5** / 4 | 4 / 4 |
| 3 | C fetches from 4 and gets record 4 | 5 / 4 | 5 / 4 | **5** / 4 |
| 4 | B fetches from 5. So A knows: B has everything below 5 | 5 / 4 | 5 / 4 | 5 / 4 |
| 5 | C fetches from 5. Now all have it | 5 / **5** | 5 / 4 | 5 / **5** |
| 6 | B fetches from 5 again and learns the new HW | 5 / 5 | 5 / **5** | 5 / 5 |

**What just happened:** a fetch request does two jobs. It asks for data, and it confirms everything before its offset. So the leader learns in step 5 that the record is safe. In this moment it answers a producer that asked for `acks=all`. B learns the new high watermark only one round later. Remember this delay; it causes trouble below.

**What does the producer wait for?**

| Setting | The leader answers | After the leader's death |
|---|---|---|
| `acks=0` | never | lost records, and nobody knows |
| `acks=1` | after step 1 | confirmed records can be lost |
| `acks=all` (the default) | after step 5 | confirmed records exist on every copy in the ISR |

**The leader fails, with `acks=1`.** The cluster is at this point. Records 4 and 5 were confirmed after step 1:

```text
A (leader, epoch 7)   0 1 2 3 4 5     LEO 6, HW 4       records 4 and 5 are confirmed
B (in sync)           0 1 2 3 4       LEO 5
C (in sync)           0 1 2 3         LEO 4
```

1. A dies. The controller chooses a new leader from the ISR, say B, and raises the **leader epoch** from 7 to 8. The epoch is a number that grows with each change of the leader.
2. B's log ends at 5, so it gives offset 5 to the next new record. **The old record 5 is gone, although the producer got a confirmation.**
3. C fetches record 4 and the new record 5 from B. When C has them, the high watermark rises to 6.
4. A comes back as a follower. Its record 5 isn't the same as B's record 5. A asks B: "where did epoch 7 end?" B answers: "at offset 5". A cuts its log there and fetches the new record 5.

**The same failure with `acks=all`.** The HW was 4, so records 4 and 5 were not confirmed yet. The producer gets an error or no answer, and sends both again to B. B has record 4 already, recognises the repetition (section 6.7), and stores only 5. Nothing is lost, nothing is stored twice.

Two details that interviewers like:

- **The controller may also choose C,** although B has more records. Each member of the ISR has everything that is committed, and that is enough. B then cuts record 4 away. It was never confirmed.
- **Why the epoch, and not "cut everything above your high watermark"?** Kafka did exactly this until version 0.11. Look at step 5 in the first table: the record is committed and confirmed, but B still thinks that the HW is 4. If B restarts now, it cuts record 4 and wants to fetch it again. If A dies in this moment, B becomes the leader, and a confirmed record is lost. [KIP-101](https://cwiki.apache.org/confluence/display/KAFKA/KIP-101+-+Alter+Replication+Protocol+to+use+Leader+Epoch+rather+than+High+Watermark+for+Truncation) describes this error and the solution with epochs.

**How small may the ISR become?** A follower that hasn't caught up for 30 seconds (`replica.lag.time.max.ms`) is removed from the ISR, so that one slow server doesn't stop all writes. But if the ISR shrinks to the leader alone, `acks=all` means "one copy". So a second number is needed: `min.insync.replicas`, the smallest ISR for which writes with `acks=all` are accepted. With three copies:

| `min.insync.replicas` | One copy is down | Two copies are down | Judgement |
|---|---|---|---|
| 1 (the default) | writes work | writes work, **with a single copy** | one more failure loses confirmed data |
| **2** | writes work | writes are refused, reading works | the usual choice |
| 3 | writes are refused | writes are refused | each restart of a broker stops writes |

What does the last step cost? Assume that each broker is down for 0.1 % of the time, independently. Two or more of three are down for about **95 seconds per year**. At least one of three is down for **26 hours per year**. So the value 3 makes you 1,000 times less available, for a small gain in safety.

**All copies of the ISR are dead.** Now only a copy that was *not* in sync is alive. Two bad options:

- Wait until a member of the ISR comes back. The partition is down, nothing is lost.
- Take the old copy as leader: an **unclean election**. The partition works again, and the records that it didn't have are lost for all.

Kafka waits by default (`unclean.leader.election.enable=false`). That is right for payments. For measurements of temperature you may decide otherwise, per topic. Since version 4.1 new clusters also keep a list of [**eligible leader replicas**](https://kafka.apache.org/44/operations/eligible-leader-replicas/): copies that left the ISR when it fell below `min.insync.replicas`. From that moment the high watermark stands still, so these copies can't have missed a confirmed record, and they may become leader safely.

**And the disk?** In step 1 the record is in the page cache, not on the disk. If a server loses power, the last moments are gone *there*. Kafka doesn't force each write to the disk (`fsync`) and relies on the copies in other zones. This is a decision with a condition: the three copies must not share the same power supply. If you can't guarantee this, you need `fsync`, and each batch waits for the disk.

**What about a majority, as in Raft?** Raft ([lesson 08](../01-fundamentals/08_consistency_cap_and_consensus.md)) confirms when 2 of 3 have the record, so one slow server doesn't matter. But to survive two failures it needs five copies. The ISR needs three copies for the same promise. With 2.1 PB, two more copies would cost 1.4 PB. So: ISR for the large data, Raft for the small metadata.

### 6.4 The controller: who decides who is leader?

One group of servers must know the truth: which brokers live, which copy leads, who is in sync. For many years this was ZooKeeper, a separate system. Kafka 4 works [only without it](https://kafka.apache.org/44/getting-started/upgrade/). Three or five **controllers** keep a log of all changes and agree on it with a protocol that follows Raft. It's called **KRaft**.

```text
offset 9001   broker 12 is fenced (no heartbeat)
offset 9002   payments-3: leader 17, epoch 8, in sync [17, 24]
offset 9003   orders-0:   leader 24, epoch 31, in sync [24, 5]
```

Each broker follows this log like an ordinary topic, and keeps the result in memory. So a broker that restarts doesn't load everything; it reads on from its last offset. A standby controller has the same log in memory, so it can take over at once.

**How long is a partition without a leader?** Brokers send heartbeats to the controller. After 9 seconds of silence (`broker.session.timeout.ms`) the broker is **fenced**: it is treated as dead. The controller writes new leaders for its 670 partitions, and the brokers and clients learn about it within about a second. That is inside our target of 15 seconds. If a broker is stopped for maintenance, it gives its partitions away *before* it stops, and the gap is only milliseconds.

**What if the old leader isn't dead,** but only cut off from the controller? It still believes that it is the leader. It could accept writes, but it can't confirm them: its followers now fetch from the new leader, so the high watermark stands still, and it can't shrink the ISR without the controller. The epoch does the rest. Requests with an old epoch are refused. This is the same idea as the fencing token in [case 12](12_distributed_job_scheduler.md).

Here is the trap: with `acks=1` the isolated leader *does* confirm writes until it notices. These records are lost later.

### 6.5 Consumer groups: when a member dies

A topic has six partitions, and a group has three members. One broker is the **coordinator** of the group. It receives the heartbeats, distributes the partitions and stores the committed offsets.

```mermaid
flowchart LR
    subgraph N1["Before: epoch 5"]
        A1["Member A<br/>0, 1"]
        B1["Member B<br/>2, 3"]
        C1["Member C<br/>4, 5"]
    end
    subgraph N2["After: epoch 6"]
        A2["Member A<br/>0, 1, 4"]
        B2["Member B<br/>2, 3, 5"]
        C2["C refused:<br/>old epoch"]
    end
    N1 -->|"C silent for 45 s"| N2
```

What happens in detail, for partition 4:

1. C has committed offset **1,200**. It has processed up to 1,259 and crashes before the next commit.
2. The coordinator notices nothing for 45 seconds (the default timeout). With 500 new records per second in the partition, a backlog of 22,500 records grows.
3. The coordinator gives partition 4 to A and partition 5 to B, in a new epoch.
4. A starts at the committed offset 1,200. **The 60 records from 1,200 to 1,259 are processed a second time.**
5. C wasn't dead, only frozen for a minute. It wakes up and wants to commit 1,260. The coordinator refuses, because C's epoch is old.

Step 5 protects the *offsets*. It doesn't protect your database: if C writes there after waking up, nobody stops it. The consumer must be idempotent ([lesson 09, section 5](../01-fundamentals/09_message_queues_and_streaming.md)).

**How many duplicates?** At most the records processed since the last commit. With a commit every 5 seconds and 500 records per second: 2,500. If you commit after every record, there is at most one, but then each record costs a round trip. Committing after each batch is the usual middle.

**A rebalance is the change of the assignment,** and its price has changed over the years:

| Method | What stops | Who decides |
|---|---|---|
| classic, eager | *all* members give back *all* partitions, then get new ones | one member of the group |
| classic, cooperative | only the partitions that move, in two rounds | one member of the group |
| new protocol ([ready for production since 4.0](https://kafka.apache.org/44/operations/consumer-rebalance-protocol/)) | only the partitions that move; no common waiting point | the coordinator |

With the first method, a rolling restart of 50 members stops the whole group 50 times or more. In version 4.4 a consumer must still select the new protocol with `group.protocol=consumer`; the default is `classic`.

Three causes of rebalances that nobody wanted:

- **The member is slow, not dead.** If it doesn't ask for new records for 5 minutes (`max.poll.interval.ms`), it's removed. Its partitions go to the next member, which gets the same slow records, and is removed too. Fetch fewer records at once, or move the slow work elsewhere.
- **Each deployment** stops and starts all members. A fixed name per member (*static membership*) lets a member return within the timeout and keep its partitions.
- **Automatic scaling** reacts to the lag, adds members, this causes a rebalance, the lag grows, more members are added. Scale slowly.

**If you use Lambda:** the event source mapping is the consumer group. AWS runs the members, commits for you, and starts your function with a batch. If the function fails, by default the whole batch comes again, and the partition waits. So the rules about duplicates and blocked partitions are also valid there.

### 6.6 Three ways to forget

**Retention: delete by age.** The broker deletes whole segments when their newest record is older than the limit, [7 days by default](https://kafka.apache.org/44/configuration/broker-configs/). The active segment is never deleted; it is closed when it has 1 GiB or after 7 days. So in a quiet topic a record can live up to twice as long as promised. Remember this when a law says "delete after 30 days".

**Compaction: keep the newest value per key.** Some topics describe a *state*: the address of each customer, the price of each item. For them only the last record per key is interesting. Before (all seven records are in closed segments):

| Offset | 0 | 1 | 2 | 3 | 4 | 5 | 6 |
|---|---|---|---|---|---|---|---|
| Key | ana | ben | ana | cleo | ben | ana | dev |
| Value | Delhi | Pune | Mumbai | Goa | *null* | Chennai | Kochi |

Record 4 has no value. It means "ben is deleted" and is called a **tombstone**. The cleaner works in two passes:

1. Read the not yet cleaned part and build a table: key → last offset. Here: ana → 5, ben → 4, cleo → 3, dev → 6. Kafka stores 24 bytes per key, so the default buffer of 128 MiB is enough for about 5 million keys per run.
2. Copy the segments and leave out each record whose offset is smaller than the one in the table. Then exchange the files.

After:

| Offset | 3 | 4 | 5 | 6 |
|---|---|---|---|---|
| Key | cleo | ben | ana | dev |
| Value | Goa | *null* | Chennai | Kochi |

**What just happened:** the offsets stayed the same, and now there are gaps. Who asks for offset 1 gets 3 as the next one. The tombstone stays for another day (`delete.retention.ms`), so that a reader who is a few hours behind learns about the deletion. Later it disappears too. A consumer that is slower than this day would keep ben for ever.

A new service can now read the topic from the beginning and has the complete state, without a database dump. This is how the positions of groups and the state of stream processors are stored. Two limits: the active segment isn't compacted, so you will still see several records per key at the end. And compaction keeps the *last* record, not the *right* one; sending events in the wrong order is not repaired.

**Tiered storage: move old data away.** In the estimates, 70 TB per broker were the problem. But nearly everybody reads the last minutes. So closed segments are copied to object storage, and the broker deletes its local copy after some hours.

| | All on brokers | 6 hours local, 7 days remote |
|---|---|---|
| Disk per broker | 70 TB | 1 GB/s × 25,000 s × 3 ÷ 30 = **2.5 TB** |
| Copies of old data | 3 on our disks | 1 in object storage, which has its own protection ([case 22](22_object_storage.md)) |
| Replace a broken broker | 39 hours | **1.4 hours** |
| Index files per broker | 137 GB | 4.9 GB, fits into memory |
| Read a record from last Monday | 10 ms | some 100 ms for the first byte, then fast |
| New risk | – | a second system that can fail |

Kafka's version is [ready for production since 3.9](https://kafka.apache.org/blog/2024/11/06/apache-kafka-3.9.0-release-announcement/) (November 2024). It [doesn't work for compacted topics](https://kafka.apache.org/44/operations/tiered-storage/).

The next step would be to write *only* to object storage. Then brokers have no state at all, and the copies between zones, which cloud providers charge for, disappear. The price is latency, because each write waits for object storage. The Kafka project [accepted this plan in March 2026](https://aiven.io/blog/kip-1150-accepted-and-the-road-ahead) under the name *diskless topics*. The announcement of version 4.4 doesn't contain it yet.

### 6.7 No duplicates from retries, and transactions

**The problem.** The leader stores a batch, and the answer gets lost in the network. The producer sends again. Now the batch is stored twice.

**The idempotent producer.** At its start a producer gets a number, the **producer ID**, and counts its records per partition. The leader remembers the last sequence numbers:

| Arrives from producer 42 | The leader knows | Answer |
|---|---|---|
| sequence 0 to 9 | nothing | stored at offsets 500 to 509 |
| sequence 10 to 14 | last = 9 | stored at offsets 510 to 514; **the answer gets lost** |
| sequence 10 to 14 again | last = 14 | duplicate: not stored, answer "510" again |
| sequence 20 to 24 | last = 14, so 15 is missing | refused: a batch was lost on the way |

The numbers are part of the stored batch. So a follower that becomes leader knows them too. This is how B recognised record 4 in section 6.3. It costs almost nothing and is on by default. It doesn't help when your *program* sends the same order twice after a crash. That is a new record with a new number.

**Transactions.** A stream processor reads from topic X, calculates, writes to Y and Z, and commits its position in X. A crash in the middle would leave half of it. A transaction makes the writes and the commit one step:

1. The producer has a fixed name, `transactional.id`. When it starts, it gets a new epoch. An older process with the same name is locked out from now on.
2. It writes records to Y and Z. They are in the logs at once, but marked as open.
3. It sends "commit". A broker, the **transaction coordinator**, writes `prepare commit` to its internal topic. From here the result is decided.
4. The coordinator writes a small **marker** "committed" into each partition that took part, including the one with the offsets.

Readers with `isolation.level=read_committed` read only up to the first record that belongs to an open transaction, and they skip the records of aborted ones. The price: results become visible only after the commit, and a transaction that hangs blocks these readers, for up to a minute by default.

Say the limit clearly in an interview: this is exactly-once **from Kafka to Kafka**. As soon as an e-mail or another database is involved, you need an idempotent consumer.

### 6.8 What changes when messages are deleted after processing?

Our log doesn't know whether a record was processed. A job queue must know exactly this, for each message. Imagine you build SQS. Each message now has a life:

```mermaid
stateDiagram-v2
    [*] --> Waiting: send
    Waiting --> InFlight: receive, hidden for 30 s
    InFlight --> Deleted: consumer deletes it
    InFlight --> Waiting: time is over
    InFlight --> DeadLetter: received too often
    DeadLetter --> Waiting: sent back by a person
    Deleted --> [*]
```

*Reading the diagram:* the arrow "time is over" is the **visibility timeout**. The queue can't know whether the consumer died. It waits, and then shows the message to somebody else. If the first consumer was only slow, the message is processed twice. The dead-letter queue collects messages that fail each time.

What this costs compared with the log:

| | Log | Queue with deletion |
|---|---|---|
| State | one number per group and partition | one state per message |
| Writes per message | 1 | 3: send, receive (new state), delete |
| Index | sparse, 2 MiB per GiB | by the time at which a message becomes visible again |
| One slow message | the whole partition waits | only this message waits |
| More consumers | up to the number of partitions | as many as you like |
| Order | per partition | lost, unless a group of messages is locked while one is in flight |
| Read again next week | yes | no, it's gone |
| Five independent readers | five numbers | five queues with five copies |

So neither is better. **Events that many teams read: log. Jobs that one worker does, with very different durations: queue.**

**The services you know, compared** (documentation as of January 2027):

| | Model | Limits that shape a design |
|---|---|---|
| [SQS standard](https://docs.aws.amazon.com/AWSSimpleQueueService/latest/SQSDeveloperGuide/quotas-messages.html) | queue, at least once, order not promised | messages up to 1 MiB, kept 4 days by default and 14 at most; about [120,000 in flight](https://docs.aws.amazon.com/AWSSimpleQueueService/latest/SQSDeveloperGuide/sqs-visibility-timeout.html); a message can be hidden for at most 12 hours |
| SQS FIFO | queue with order per *message group* | while a message of a group is in flight, the rest of the group waits; duplicates are dropped for 5 minutes |
| SNS | no storage for readers: a copy is pushed to each subscriber | combine it with one SQS queue per subscriber |
| Kinesis Data Streams | log; a *shard* is a partition | on-demand streams scale by themselves, up to [10 GB/s of writes](https://docs.aws.amazon.com/streams/latest/dev/service-sizes-and-limits.html) in the largest regions |
| RabbitMQ [quorum queues](https://www.rabbitmq.com/docs/quorum-queues) | queue, copied with Raft | the broker pushes to consumers and routes by rules |
| Kafka share groups ([ready for production since 4.2](https://kafka.apache.org/blog/2026/02/17/apache-kafka-4.2.0-release-announcement/)) | a queue *on top of* the log | see below |

**A queue on top of a log.** Kafka's **share groups** keep the log as it is. In addition, a broker stores a small state for the records between two offsets: available, acquired, acknowledged. A record is locked for [30 seconds](https://kafka.apache.org/44/configuration/broker-configs/), like a visibility timeout. After 5 attempts it's given up, and since version 4.4 it can go to a dead-letter topic. By default, at most 2,000 records per partition are locked at the same time, so the state stays small. Other groups still read the same topic as a log.

## 7. Failure modes and operations

| What breaks | What users see | How you notice | What the system does, and you |
|---|---|---|---|
| A broker dies | writes to its 670 partitions stop for about 10 s | missing heartbeat | new leaders; the producers repeat; you replace the broker |
| A disk becomes slow, but doesn't fail | all producers of its partitions are slow | time of `acks=all` at p99 | the follower leaves the ISR after 30 s; a slow *leader* you must move by hand |
| A zone is lost | short pause, then normal | many partitions with two copies | 20 brokers carry the load, 6 Gbit/s each; no second failure is allowed for writes |
| ISR smaller than the minimum | writes are refused | number of partitions below the minimum: **wake somebody up** | producers keep records in memory, for 2 minutes by default |
| The majority of controllers is lost | everything runs, but no new leader can be chosen | no active controller | bring the controllers back before the next broker fails |
| A consumer is too slow | old data in the reports | lag in **seconds**, not in records | more members, up to the number of partitions |
| A consumer is slower than the retention | records are lost for this group | lag near the retention time | raise the retention first, then repair |
| One record crashes the consumer | the partition stands still | the same offset for minutes | after three attempts write it to a dead-letter topic and go on |
| One key gets 30 % of the load | one partition is late | compare the partitions | finer key, or split the key and give up its order |
| A reader starts at offset 0 of a large topic | others get slower | disk reads rise | the page cache is filled with old data; limit the bytes per client, or read from tiered storage |

**Watch first:** partitions below `min.insync.replicas` (must be zero), partitions with fewer copies than planned, the p99 of produce and fetch, the lag of each group in seconds, free disk space. A full disk stops the broker, and no copy helps if all disks fill equally fast.

## 8. Trade-offs

| Decision | Alternative | Why this one | When you'd switch |
|---|---|---|---|
| append-only files | a database with an index | 2,000 times more writes on a spinning disk, deletion is free | you must search by content or change records |
| sparse index | one entry per record | small enough for memory | reads of single records instead of long ranges |
| consumer pulls | broker pushes | nobody is flooded; large blocks | very low latency with few messages |
| ISR, all must confirm | majority of five | three copies survive two failures | one slow copy must never cost latency |
| `acks=all`, minimum 2 | `acks=1` | no confirmed record is lost by one failure | values that are replaced each second |
| no `fsync` per batch | `fsync` | fast; copies are in other zones | all copies share one power supply |
| tiered storage | more disks | brokers are replaced in an hour | small cluster, or only compacted topics |
| client finds the leader | load balancer in front | no extra hop for 15 GB/s | clients outside your network: use a gateway with HTTP |

## Visualize it

One broker fails while a producer is sending. Follow record 4 and watch who knows what:

```mermaid
sequenceDiagram
    participant P as Producer
    participant A as Broker A, leader
    participant B as Broker B
    participant K as Controller
    P->>A: record 4, sequence 4, acks=all
    A->>A: append, LEO 5, HW 4
    B->>A: fetch from 4
    A-->>B: record 4
    Note over A: A dies before it confirms
    Note over P: no answer, retry
    K->>K: no heartbeat for 9 s
    K->>B: you lead, epoch 8
    P->>A: retry fails
    P->>B: metadata? then record 4, sequence 4 again
    B->>B: sequence 4 known, no second copy
    Note over B: HW rises to 5 when broker C has record 4
    B-->>P: confirmed, offset 4
```

*Reading the diagram:* the producer never learns what happened to its first attempt. It doesn't need to, because repeating is harmless. Two mechanisms work together: the *copies* make sure that the record exists, and the *sequence number* makes sure that it exists once. Without the first you lose data, without the second you get duplicates.

## Common mistakes

- **"Kafka is fast because it stores in memory."** It writes to files. → Sequential writes, page cache, batches, zero copy. Name all four.
- **"The high watermark is the end of the log."** → It is the smallest end among the copies in sync. Records above it exist, but nobody may read them.
- **`acks=all` without `min.insync.replicas`.** If only the leader is in sync, "all" is one. → Three copies, minimum two, `acks=all`. The three belong together.
- **Choosing the new leader by the longest log.** → Any member of the ISR is right. Longer logs contain only unconfirmed records.
- **Expecting no duplicates after a rebalance.** → At least once. Say how many: the records since the last commit.
- **More consumers than partitions.** The rest sleeps. → Choose the number of partitions from the slowest consumer, with reserve.
- **Large files in records.** One record of 20 MB blocks its partition and the page cache. → Object storage plus a record with the address.
- **Putting a job with 20 minutes of work into a log.** The partition waits. → A queue with confirmation per message.

## Interview corner

**Q1. A producer got a confirmation, and the record is gone. How can this happen?**

<details><summary>Answer</summary>

Several ways, and each has a setting. With `acks=1` the leader confirmed alone and died before the followers fetched. With `acks=all` but a minimum of 1, the set of in-sync copies had shrunk to the leader, and it died. With an unclean election a copy that was behind became the leader. Or the record wasn't lost in the broker: the retention deleted it before the consumer came, or the consumer committed the offset before it processed the record and crashed. I would look at the leader changes of this partition first, then at the lag of the group.
</details>

**Q2. Why must consumers not read above the high watermark?**

<details><summary>Answer</summary>

Because such a record can still disappear. Suppose a consumer reads record 5, sends an e-mail, and then the leader dies. The new leader never had record 5 and gives the offset 5 to another record. The consumer has acted on something that never happened, and it skips the real record 5, because its position is already 6. With the high watermark, everything a consumer sees exists on all copies in sync.
</details>

**Q3. Traffic grows 10 times, to 30 GB/s at peak. What breaks first?**

<details><summary>Answer</summary>

Each broker would send 48 Gbit/s, so I need about ten times more brokers or a faster network. With 300 brokers I'd rather run several clusters of 50 to 100: a failure or a wrong setting then hits a part of the teams, and the metadata stays small. Before buying, I look at the four readers per record. A reader in the same zone can read from the follower there, which saves traffic between zones. Compression also often helps by a factor of two to four. The partitions themselves aren't a problem, because they are independent of each other.
</details>

**Q4. How would you guarantee a global order of all payments?**

<details><summary>Answer</summary>

One partition, so one leader and one consumer per group. With records of 1 KB a partition manages some 10 MB/s, about 10,000 payments per second, but the single consumer is usually the limit: at 2 ms each it does 500 per second. First I'd ask whether the order is needed between *different* accounts. Nearly always it's needed per account, and then the key is the account ID. If a real global order is needed, as on an exchange, I use one sequencer that gives out numbers and keep its work tiny. The [stock exchange](20_stock_exchange.md) goes this way.
</details>

**Q5. One consumer needs 20 minutes for some records. What do you do?**

<details><summary>Answer</summary>

In a log it blocks its partition, and after 5 minutes without a new request the group removes it, so the same record starts again somewhere else. Options: the consumer only *registers* the job in a queue or a table and commits at once; workers then take jobs with a confirmation per job. Or a share group, where each record has its own lock that can be renewed. I'd not raise the timeout to 30 minutes, because then a dead consumer is noticed after 30 minutes too.
</details>

## Exercises

### Exercise 1 — read the watermark (easy)

A partition has three copies, all in sync. Their log end offsets are: leader 120, B 118, C 112. (a) What is the high watermark at most? (b) Which offsets can a consumer read? (c) C hangs. After 30 seconds it leaves the ISR. What is the high watermark now? (d) Did removing C make any confirmed record unsafe?

<details><summary>Solution</summary>

(a) The smallest end: **112**. (b) Offsets 0 to **111**. (c) The ISR is now leader and B, so the high watermark rises to **118**. (d) No. Records 112 to 117 are confirmed now, and they exist on two copies. But the reserve is smaller. If B fails too, the ISR is the leader alone, and with a minimum of 2 writes are refused. C may return to the ISR when it has caught up with the leader.
</details>

### Exercise 2 — count the duplicates (easy)

A group commits every 10 seconds. Each partition gets 800 records per second, and the consumers keep up. One member with three partitions crashes. The timeout is 45 seconds. (a) How many records are processed twice at most? (b) How many records wait when the partitions get a new owner? (c) The new owner can process 2,400 records per second from these three partitions together. Is that enough?

<details><summary>Solution</summary>

(a) 10 s × 800 × 3 = **24,000** at most. (b) During 45 s, 45 × 800 × 3 = **108,000** new records arrive. In addition come the up to 24,000 that are repeated. (c) No. The three partitions bring 800 × 3 = 2,400 per second, exactly what it can process, so the backlog never gets smaller. With 3,000 per second it would shrink by 600 per second and need up to 132,000 ÷ 600 = 220 seconds. The lesson: a group needs reserve for the loss of a member.
</details>

### Exercise 3 — compaction by hand (medium)

A compacted topic contains: 0 `x=1`, 1 `y=5`, 2 `x=2`, 3 `y=null`, 4 `z=9`, 5 `x=3`, 6 `y=7`, and then in the active segment 7 `z=1`. (a) What remains after the cleaner has run? (b) What does a consumer see that starts at offset 0, and what is its final state? (c) Why is record 3 gone at once, although tombstones stay for a day?

<details><summary>Solution</summary>

(a) The cleaner looks only at closed segments, offsets 0 to 6. Last offsets there: x → 5, y → 6, z → 4. So **4 `z=9`, 5 `x=3`, 6 `y=7`** remain, plus 7 `z=1` in the active segment. (b) It reads 4, 5, 6, 7 and ends with x = 3, y = 7, z = 1. It saw two values for z; that is allowed. (c) The waiting time protects a tombstone that is the *last* record of its key. Here y was written again at offset 6, so a reader learns the right state from that record and doesn't need the tombstone.
</details>

### Exercise 4 — choose the settings (medium)

Choose copies, `acks`, the minimum of in-sync replicas, and clean-up for three topics: (a) payment orders, (b) positions of delivery vehicles, one per second and vehicle, (c) the current price of each product, read by every shop server at its start.

<details><summary>Solution</summary>

| Topic | Copies | `acks` | Minimum | Clean-up | Key |
|---|---|---|---|---|---|
| payment orders | 3 in three zones | all | 2, no unclean election | 30 days or more, tiered | account |
| vehicle positions | 2 or 3 | 1 | 1, unclean election allowed | delete after a day | vehicle |
| current prices | 3 | all | 2 | compact | product |

For (b) the next position arrives one second later, so a lost one is harmless, and being available is more important. For (c) compaction gives a new shop server the full price list, and after that all changes. Two traps: the price topic needs a tombstone when a product disappears. And a shop server must not open before it has read to the end of the log as it was when it started.
</details>

### Exercise 5 — delayed messages (hard)

Teams ask for "deliver this message in 3 hours". SQS offers a delay of up to 15 minutes per message. How would you add delays of any length to our log? Estimate the cost for 10,000 delayed messages per second with an average delay of 3 hours.

<details><summary>Solution</summary>

A log is read in order, so a message with 3 hours of delay would block the next one with 3 seconds. Options:

- **One topic per delay** (1 minute, 10 minutes, 1 hour). Within a topic all messages become due in the order of arrival, so reading in order is right. The consumer waits until the first one is due. Simple, and good for retries. Only fixed delays.
- **A separate store, sorted by due time.** A service reads the topic `delayed`, writes each message to a table with the key (time slot of one minute, random shard, ID), and another part reads the due slot and sends the messages to the target topic. This is the job scheduler of [case 12](12_distributed_job_scheduler.md).

Cost of the second: 3 h = 10,800 s, so 10,000 × 10,800 = **108 million** waiting messages, with 1 KB each 108 GB, or 324 GB with three copies. Writes: one insert and one delete per message, 20,000 per second. That needs a partitioned store, not a single relational node. When a slot of one minute is due, it contains 600,000 messages, so spread it over several shards, 16 for example, and read them in parallel.

Sending to the target topic and deleting from the store are two systems, so a crash between them sends a message twice. Use the ID of the delayed message as the record's ID, and say "at least once" in the contract.
</details>

## Recap

- A partition is a folder of segment files. Append at the end, find an offset with a sparse index, delete whole files.
- Speed comes from sequential writes, the page cache, batches and zero copy. The broker never opens a batch.
- **High watermark = smallest log end among the copies in sync.** Consumers see only what is below it, and `acks=all` waits for it.
- Three copies, minimum two in sync, `acks=all`: one failure loses nothing and stops nothing.
- The leader epoch decides what an old leader must cut from its log, and it locks out leaders that don't know that they were replaced.
- Controllers use Raft for small metadata; the large data uses in-sync replicas, because these need fewer copies.
- A dead consumer costs the timeout plus the records since the last commit. Consumers must be idempotent.
- Retention forgets by age, compaction by key, and tiered storage only moves.
- A queue with deletion needs a state for each message. It wins for jobs of different length and loses for many independent readers.

## Go deeper

- [Kafka documentation: Design](https://kafka.apache.org/44/design/design/) — the authors explain the page cache, in-sync replicas and compaction. Unusually readable for a manual.
- [KIP-101: leader epoch instead of high watermark for truncation](https://cwiki.apache.org/confluence/display/KAFKA/KIP-101+-+Alter+Replication+Protocol+to+use+Leader+Epoch+rather+than+High+Watermark+for+Truncation) — two small scenarios in which the old protocol lost data.
- [Benchmarking Apache Kafka: 2 million writes per second on three cheap machines (LinkedIn, 2014)](https://engineering.linkedin.com/kafka/benchmarking-apache-kafka-2-million-writes-second-three-cheap-machines) — old numbers, but the reasoning about each step is still right.
- [In Search of an Understandable Consensus Algorithm (Raft)](https://raft.github.io/raft.pdf) — the protocol behind the controllers.
- [Why Apache Kafka doesn't need fsync to be safe (Jack Vanlightly, 2023)](https://jack-vanlightly.com/blog/2023/4/24/why-apache-kafka-doesnt-need-fsync-to-be-safe) — what recovery does when a server loses the end of its log.
- [Amazon SQS visibility timeout](https://docs.aws.amazon.com/AWSSimpleQueueService/latest/SQSDeveloperGuide/sqs-visibility-timeout.html) — the exact rules of the other model.
- [KIP-848: the next generation of the consumer rebalance protocol](https://cwiki.apache.org/confluence/display/KAFKA/KIP-848%3A+The+Next+Generation+of+the+Consumer+Rebalance+Protocol) — epochs and assignments in detail.

**Next:** [case study 22 — Object storage](22_object_storage.md).
