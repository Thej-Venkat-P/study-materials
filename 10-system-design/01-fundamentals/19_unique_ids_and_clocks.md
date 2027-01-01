# Unique IDs and clocks — Snowflake, UUIDs and the trouble with time

**10 · System design › Fundamentals · Lesson 19** · ~100 min · Level: Core · Prerequisites: [databases in system design](06_databases_in_system_design.md), [partitioning](07_replication_partitioning_consistent_hashing.md), [consistency and clocks](08_consistency_cap_and_consensus.md) · updated: 2027-01-01

> **Companion lab:** [`19_unique_ids_and_clocks_lab.ipynb`](19_unique_ids_and_clocks_lab.ipynb) — build a Snowflake generator, give two processes the same number, turn the clock back, and measure what random keys do to an index.
> **Assignment:** [SD-19 · Receipt numbers for 6,000 tills](../03-assignments/SD-19_unique_ids_and_clocks.md).

## What you'll learn

- List what an ID can be good at, and why no scheme is good at everything.
- Explain where **auto-increment**, **ticket servers** and **leased ranges** reach their limits.
- Calculate with the **birthday formula** whether random IDs are long enough.
- Build and read a **Snowflake ID** bit by bit, and choose your own bits.
- Hand out **worker numbers** so that two processes never share one.
- Protect a generator against a **clock that jumps back**.
- Explain why random keys slow down a database index, and why ordered keys can overload a partition.
- Say what an ID reveals, and when to show a different one to the public.

## Big picture

Think of car licence plates. One office for a whole country could give out the numbers 1, 2, 3 and so on. Every dealer would have to call this office, and when its telephone is broken, nobody gets a car. So many countries do it differently: the first letters belong to a town, and the town counts for itself. No two cars get the same plate, although the towns never talk to each other.

A distributed system has the same problem. Every message, order and photo needs a name that no other object has. With one database it is easy: the database counts. With many servers that create objects at the same moment, somebody must divide the work.

The running example of this lesson is **Murmur**, a network for short messages:

| Fact about Murmur | Number |
|---|---|
| new messages | 500 million per day → 5,000/s on average, **15,000/s at peak** |
| app servers | 200 machines with 8 processes each, so 1,600 processes in three data centres |
| storage | 16 database shards |
| main query | "the newest 20 messages of this conversation" |

(1 day ≈ 10⁵ seconds, peak = 3 × average, as in [lesson 01](01_estimation_and_latency_numbers.md).)

You meet this topic again in nearly every case study. It is also a popular interview question of its own: "Design a unique ID generator."

## 1. What do we want from an ID?

| Wish | Why |
|---|---|
| **Unique** | the only duty. A duplicate overwrites somebody's data, or an insert fails |
| **No coordination** | each server creates IDs alone: no waiting, and no service that can take everything down |
| **Small** | the ID is stored in the table, in every index and in every row that refers to it |
| **Sorted by time** | "newest first" comes from the key itself, without a second index |
| **Hard to guess** | nobody can try the neighbours |
| **Short to type** | for people, on paper or on the telephone |

Some wishes contradict each other. A number that is sorted by time is easier to guess. An ID with enough random bits is long. So no scheme has everything:

| Scheme | Size | No coordination | Sorted by time | Hard to guess |
|---|---|---|---|---|
| auto-increment | 64 bits | no: one database | yes | no |
| ticket server, leased ranges | 64 bits | partly: one call per block | roughly | no |
| UUID version 4 | 128 bits | yes | no | yes |
| UUID version 7, ULID | 128 bits | yes | yes, by millisecond | mostly, but the time is visible |
| **Snowflake** | 64 bits | nearly: one worker number per process | yes, roughly | no |

**First ask whether you need a global ID at all.** The [chat case study](../02-case-studies/05_chat_and_messaging.md) names a message by two values: the conversation and a counter inside it. That is unique, short and has no gaps. It works because one server at a time is responsible for one conversation. This lesson is for the other situations, in which many writers create objects side by side.

## 2. One counter, and where it ends

**Auto-increment.** The database increases a counter with every insert. For one database it is the best solution: 8 bytes, sorted, no extra part. Use it until you have a reason not to. The reasons are:

- **Several databases.** Each of Murmur's 16 shards would count 1, 2, 3 for itself, and message 57 would exist 16 times.
- **The ID arrives late.** The app knows the ID only after the insert. It can't write the message and its attachments at the same time, and it can't repeat the insert safely after a timeout.
- **Merging.** Two companies or two regions that join their tables have to renumber.

**Counting in steps.** With two primary databases, one gives 1, 3, 5, … and the other 2, 4, 6, …. MySQL has settings for this (`auto_increment_increment` and `auto_increment_offset`). It works for two or three servers that never change. If you add a third server, the step must change everywhere at the same time.

**Ticket servers.** Flickr moved the counting out of the data. Since 2006, two small databases did [nothing except give out numbers](https://code.flickr.net/2010/02/08/ticket-servers-distributed-unique-primary-keys-on-the-cheap/), one the odd ones and one the even ones. If one fails, the other continues. Flickr uploaded about 60 photos per second at that time. Murmur needs 15,000 IDs per second at peak, which is several times more than what two ordinary nodes can write, and every message would wait for a call of its own.

**Leased ranges.** Give out a thousand numbers per call instead of one. Then 15,000 IDs need only 15 calls per second. [Case study 01](../02-case-studies/01_url_shortener.md) uses exactly this for short links and draws the sequence. The server hands out the numbers from memory, and a crash loses the rest of the block. Two properties remain:

- You still have a service that must be running. If it is down, servers can continue only until their block is used up.
- The order by time is only rough. Server A may still use numbers from a block that it got an hour ago.

```mermaid
flowchart TD
    subgraph one["One counter"]
        A1["App servers"] -->|"1 call per ID<br/>15,000 per s"| T["Counter"]
    end
    subgraph block["Leased ranges"]
        A2["App servers"] -->|"1 call per 1,000 IDs<br/>15 per s"| R["Range service"]
    end
    subgraph own["Own number range for ever"]
        A3["App servers"] -->|"1 call per process start<br/>or none"| W["Worker registry"]
    end
    one --> block --> own
```

*Reading the diagram:* from top to bottom the calls become rarer. The last step is the idea of Snowflake: every process gets *one* small number, and from then on all IDs that begin with it belong to the process alone.

## 3. Random numbers and the birthday problem

The opposite idea: don't ask anybody, throw dice. A **UUID** (universally unique identifier) has 128 bits and is written as 32 hexadecimal digits: `bdd640fb-0667-4ad1-9c80-317fa3b1799d`. In **version 4**, 122 bits are random; the others say "version 4" (the first digit of the third group) and mark the variant.

Can two be equal? Yes, in theory. How likely is it? In a room with 23 people, two have the same birthday with a probability of about 50 %. Most people expect a much larger group, because they think of *their own* birthday. But there are 253 *pairs*, and each pair may match. For *n* random IDs out of *N* possible ones:

```text
probability of at least one collision ≈ n² ÷ (2 × N)        (good as long as the result is small)
50 % is reached at about               n ≈ 1.18 × √N
```

| Random bits | Possible values N | 50 % after | Murmur reaches this after |
|---|---|---|---|
| 32 | 4.3 billion | 77,000 IDs | 15 seconds |
| 64 | 1.8 × 10¹⁹ | 5.1 billion IDs | **10 days** |
| 122 (UUIDv4) | 5.3 × 10³⁶ | 2.7 × 10¹⁸ IDs | 15 million years |

**What just happened:** 64 bits look enormous, and for a *counter* they are. For *random* numbers only the square root counts. So "64 random bits" is not a plan for Murmur, and 122 bits are safe for everybody. With 182 billion messages in a year, the chance of a single collision is about 3 × 10⁻¹⁵.

This only holds if the random numbers are good. Use the generator of the operating system (`uuid.uuid4()` or `secrets` in Python), never `random.random()` with a seed. And keep the primary-key constraint in the database. It costs nothing extra, and it turns a bug into an error instead of lost data.

The prices of version 4 are its size (16 bytes) and that it has no order. Section 9 shows what the missing order costs.

## 4. Random, but sorted by time: UUIDv7 and friends

Put the time in front and random bits behind it, and you get both: no coordination, and a rough order. The standard is **UUID version 7** from [RFC 9562](https://www.rfc-editor.org/rfc/rfc9562.html) (May 2024):

| Bits | Content |
|---|---|
| 48 | Unix time in milliseconds (enough until about the year 10889) |
| 4 | version, always 7 |
| 12 | random, or a counter, or a finer part of the time |
| 2 | variant |
| 62 | random, or partly a counter |

`01a2d0b1-257b-7000-aca4-1349024ea618`: the first 12 hexadecimal digits are the time, then comes the 7. Since the time is at the front, sorting by bytes means sorting by time.

Up to 74 random bits *per millisecond* make a collision practically impossible. If all of Murmur's servers create 15 IDs in the same millisecond, they compete only with each other, not with everything since the beginning.

**State of the tools (January 2027):** Python has [`uuid.uuid7()`](https://docs.python.org/3/library/uuid.html) since version 3.14; it contains a counter of 42 bits, so that IDs of one process always increase. PostgreSQL has [`uuidv7()`](https://www.postgresql.org/docs/18/functions-uuid.html) since [version 18](https://www.postgresql.org/about/news/postgresql-18-released-3142/) (September 2025).

Two relatives that are older than the standard: **[ULID](https://github.com/ulid/spec)** has 48 bits of time and 80 random bits, written as 26 characters without hyphens. **[KSUID](https://github.com/segmentio/ksuid)** has 32 bits of time in *seconds* and 128 random bits, 20 bytes in total. For a new system, UUIDv7 is the natural choice, because databases know the type.

## 5. Snowflake, bit by bit

In 2010 Twitter moved its posts from MySQL to systems without a central counter, and needed new IDs. The [requirements](https://github.com/twitter-archive/snowflake/tree/snowflake-2010) fit on one page: at least 10,000 IDs per second and process, no coordination between the machines, roughly sorted by time, and no more than 64 bits. The result, **Snowflake**, is a pattern that many companies have copied.

```mermaid
flowchart LR
    S["0<br/><br/>1 bit<br/>sign"] --- T["time<br/><br/>41 bits<br/>ms since the epoch"]
    T --- W["worker<br/><br/>10 bits<br/>0 to 1,023"]
    W --- Q["sequence<br/><br/>12 bits<br/>0 to 4,095"]
```

*Reading the diagram:* from left (highest bits) to right (lowest bits). Together 64 bits, one `BIGINT`.

**Why each part has its size**

- **1 bit, always 0.** Many languages and databases have only *signed* 64-bit integers, in which the top bit means "negative". It stays 0, so that the numbers are positive and sort correctly.
- **41 bits of time.** 2⁴¹ milliseconds are **69.7 years**. They are counted from an own start date, the **epoch**. Twitter's is 4 November 2010, 01:42:54.657 UTC ([source code](https://github.com/twitter-archive/snowflake/blob/snowflake-2010/src/main/scala/com/twitter/service/snowflake/IdWorker.scala): `1288834974657`), so its numbers last until July 2080. Counting from 1970 would end in 2039. Choose a date shortly before your first ID, and write it down in many places: without the epoch nobody can read the time, and it can never be changed.
- **10 bits for the worker.** 1,024 different processes. Twitter's code divided them into 5 bits for the data centre and 5 bits for the machine in it.
- **12 bits of sequence.** A counter for IDs of the same worker in the same millisecond: 4,096 per millisecond, so about **4.1 million per second and worker**, and 4.2 billion per second for all.

**Why is it unique?** Take any two IDs. If they come from different workers, the worker bits differ. If they come from the same worker in different milliseconds, the time differs. If they come from the same worker and the same millisecond, the sequence differs. There is no fourth case, *as long as* two promises hold: no worker number is used twice, and the clock of a worker never goes back. Sections 7 and 8 are about these two promises.

### Build one by hand

Murmur's epoch is 1 January 2026, 00:00 UTC. Worker 37 creates a message on 1 January 2027 at 10:00:00.123, and it is the sixth ID in this millisecond, so the sequence is 5.

```text
time:      365 days + 10 hours + 0.123 s after the epoch  = 31,572,000,123 ms
shift:     22 bits to the left = multiply by 2²² (4,194,304)
           31,572,000,123 × 4,194,304                     = 132,422,566,403,899,392
worker:    12 bits to the left = multiply by 2¹² (4,096)
           37 × 4,096                                     =                 151,552
sequence:                                                                         5
                                                    sum   = 132,422,566,404,050,949
```

Take it apart again with division and remainder:

```text
132,422,566,404,050,949 ÷ 4,194,304 = 31,572,000,123   remainder 151,557    → the time
                151,557 ÷ 4,096     = 37               remainder 5          → worker 37, sequence 5
```

Computers use shifts and masks for the same thing. The post with the ID `1212092628029698048` on Twitter: `(id >> 22) + 1288834974657` gives 1577820376771, which is 31 December 2019, 19:26:16.771 UTC. No database was asked.

### The generator

```python
def next_id(self):
    with self.lock:                                     # several threads may call us
        now = self.clock.now_ms()
        if now < self.last_ms:
            raise ClockMovedBack(self.last_ms - now)    # section 8: refuse, wait or borrow
        if now == self.last_ms:
            self.seq = (self.seq + 1) & 4095            # 4095 + 1 becomes 0
            if self.seq == 0:
                now = self.wait_for(self.last_ms + 1)   # this millisecond is full
        else:
            self.seq = 0
        self.last_ms = now
        return ((now - EPOCH) << 22) | (self.worker << 12) | self.seq
```

```mermaid
flowchart TD
    A["Read the clock"] --> B{"Compare with the<br/>last millisecond"}
    B -->|"smaller"| E["The clock went back:<br/>refuse, wait or borrow"]
    B -->|"larger"| C["sequence = 0"]
    B -->|"equal"| D{"sequence already<br/>4,095?"}
    D -->|"no"| F["sequence + 1"]
    D -->|"yes"| G["Wait for the next<br/>millisecond"]
    G --> C
    C --> H["Put the three<br/>parts together"]
    F --> H
```

*Reading the diagram:* the normal path is "larger" or "equal, no". Each takes well under a microsecond in compiled code and needs no network. That is the whole attraction: the ID is there *before* the message is sent anywhere.

**Library or service?** Twitter ran Snowflake as a small network service. Today most systems put the code into the app process as a library: one less call (0.5 ms) and one less thing that can fail. The service makes sense when you have far more processes than worker numbers.

## 6. Other layouts, and your own

Snowflake is a pattern, not a law. You have 63 bits to divide.

| | Time | Who | Sequence | Lasts | IDs per writer |
|---|---|---|---|---|---|
| **Twitter** 2010 | 41 bits, ms | 10 bits worker | 12 bits | 69.7 years | 4,096 per ms |
| **[Discord](https://docs.discord.com/developers/reference#snowflakes)** | 42 bits, ms, since 2015 | 5 bits worker + 5 bits process | 12 bits | 139 years | 4,096 per ms |
| **[Instagram](https://media.postgresql.org/sfpug/instagram_sfpug.pdf)** 2012 | 41 bits, ms, since August 2011 | **13 bits shard** | 10 bits | 69.7 years | 1,024 per ms and shard |
| **[Sonyflake](https://github.com/sony/sonyflake)** | 39 bits, **10 ms** | 16 bits machine | 8 bits | 174 years | 256 per 10 ms |

(Discord uses all 64 bits without a sign bit, and sends the IDs as text. The layouts are as documented in January 2027, except for Twitter and Instagram.)

**Instagram's idea** deserves a closer look. The IDs are made *inside the database*. Instagram had thousands of **logical shards**, each one a schema in PostgreSQL, spread over a few machines. Every shard had a function like this, and the ID column used it as its default value:

```sql
CREATE FUNCTION shard5.next_id(OUT result bigint) AS $$
DECLARE
    our_epoch  bigint := 1314220021721;        -- 24 August 2011
    shard_id   int    := 5;
    seq_id     bigint;
    now_ms     bigint;
BEGIN
    SELECT nextval('shard5.photo_seq') % 1024 INTO seq_id;
    SELECT floor(extract(epoch FROM clock_timestamp()) * 1000) INTO now_ms;
    result := ((now_ms - our_epoch) << 23) | (shard_id << 10) | seq_id;
END;
$$ LANGUAGE plpgsql;
```

What does it gain? First, no extra service and no worker numbers: the shard number is known anyway. Second, **the ID says where the row lives.** Whoever has only a photo ID can calculate `(id >> 10) & 8191` and knows the shard, without asking a directory. The logical shard never changes. When data move to a new machine, only the small table "shard → machine" changes. The [Instagram case study](../02-case-studies/15_photo_sharing_instagram.md) uses this format.

One detail: the sequence does not start at 0 in every millisecond. It is an ordinary counter modulo 1,024. So duplicates are possible only if one shard creates more than 1,024 rows in the same millisecond, or if the clock goes back at exactly the wrong place in the cycle. The primary key would refuse the second row.

**Choose your own bits for Murmur.** Ask three questions in this order:

1. **How long?** 41 bits of milliseconds: 69 years. Good.
2. **How many writers at the same time?** 1,600 processes. 10 bits (1,024) are too few. During a deployment old and new processes run side by side, so count twice: 3,200. That needs **12 bits** (4,096).
3. **What remains for the sequence?** 63 − 41 − 12 = **10 bits**, 1,024 IDs per millisecond. Is it enough? At peak, each process creates 15,000 ÷ 1,600 ≈ 9 IDs *per second*. More than enough.

Many designs copy 10 + 12 without this calculation. Yet few services need 4 million IDs per second from one process, and many have more than 1,024 processes.

## 7. Who hands out the worker numbers?

The lab lets two processes run with the same worker number. At only 10 IDs per second in each, several duplicates per minute appear, because both start every millisecond with sequence 0. So this is the critical part of the system.

| Way | Works when | Danger |
|---|---|---|
| **written in the configuration** | few machines that seldom change | somebody copies a file |
| **number given by the platform**, for example the ordinal of a [StatefulSet pod](https://kubernetes.io/docs/concepts/workloads/controllers/statefulset/) (`murmur-0`, `murmur-1`, …) | one such set, no second cluster | two clusters both have a pod 0: reserve bits for the cluster |
| **part of the IP address** (Sonyflake's default: the lower 16 bits) | one private network of this size | two networks with the same address ranges |
| **registry with a lease** (etcd, ZooKeeper, a database table) | servers come and go automatically | a process that freezes, see below |
| **shard number** (Instagram) | the database creates the ID | – |

Twitter's server of 2010 [registered its number in ZooKeeper](https://github.com/twitter-archive/snowflake/blob/snowflake-2010/src/main/scala/com/twitter/service/snowflake/SnowflakeServer.scala) at the start. If the number was taken, it refused to start. It also asked all other workers for their time, and stopped if its own clock was more than 10 seconds away from the average. Both checks are worth copying.

**The frozen process.** A lease is a right that ends by itself. The process must renew it, for example every 10 seconds, and it ends after 30. Look what can still happen:

```mermaid
sequenceDiagram
    participant A as Process A
    participant R as Registry
    participant B as Process B
    A->>R: I want a number
    R-->>A: number 7 until 10:00:30
    Note over A: 10:00:10 the machine freezes<br/>for 40 seconds
    Note over R: 10:00:30 the lease has ended
    B->>R: I want a number
    R-->>B: number 7 until 10:01:10
    Note over A: 10:00:50 A wakes up and<br/>knows nothing about the pause
    A->>A: creates IDs as number 7
    B->>B: creates IDs as number 7
```

*Reading the diagram:* nobody made an obvious mistake. A virtual machine that is moved to other hardware, or a long pause for garbage collection, is enough. The same problem exists with every lock that expires; [lesson 08](08_consistency_cap_and_consensus.md) solves it with a **fencing token**, which the storage checks. Here there is no storage that could check, so the process itself must be careful:

1. **Check before every ID** whether the lease still has, say, 5 seconds left. If not, raise an error. A background thread is not enough, because it was frozen too.
2. **Measure with the monotonic clock** (next section), not with the time of day.
3. **The registry waits** before it gives a number to somebody else, longer than the lease lasts.
4. **With enough bits, don't reuse numbers quickly.** Give them out in a circle, so that an old number comes back after hours and not after seconds.

## 8. Clocks that jump

A computer has two clocks, and mixing them up is a classic mistake:

| | **Wall clock** | **Monotonic clock** |
|---|---|---|
| Python | `time.time()` | `time.monotonic()` |
| Answers | "what time is it?" | "how much time has passed?" |
| Can go back | **yes** | never |
| Comparable between machines | roughly | no: it starts anywhere |
| Use | timestamps, Snowflake IDs | timeouts, leases, durations |

**Why does the wall clock go back?** The quartz in a computer is wrong by some seconds per day. The **Network Time Protocol (NTP)** asks better clocks and corrects it, in one of two ways:

- **Slew:** let the clock run a bit slower or faster until the error is gone. Nothing jumps.
- **Step:** set the clock to the right time at once, possibly backwards. The classic program `ntpd` [steps when the error stays above 128 ms](https://docs.ntpsec.org/latest/ntpd.html) for about 15 minutes, and slews below.

Other causes: a virtual machine that was paused and continues with the old time, a person who sets the clock, a dead battery on the board.

**Leap seconds.** The rotation of the Earth is not perfectly regular. Since 1972, a second has been inserted into the official time now and then. Many systems showed it as the same second twice, so time went back by one second. At the beginning of 2017 this hit [Cloudflare's DNS service](https://blog.cloudflare.com/how-and-why-the-leap-second-affected-cloudflare-dns/): a duration became negative, a function for random numbers refused it, and some lookups failed for hours. The usual protection is a **[leap smear](https://developers.google.com/time/smear)**: spread the extra second over 24 hours, so that no clock jumps. Good news: that one at the end of 2016 was the last so far, and the responsible conference decided in October 2026 that leap seconds end on [20 May 2027](https://www.bipm.org/en/cgpm-2026/resolution-5). All other reasons for jumps remain.

### What should the generator do?

| Reaction | What callers see | Good for | Limit |
|---|---|---|---|
| **refuse** | errors until the clock has caught up | several workers: the caller tries another one | a long jump takes the worker out for long |
| **wait** | one slow request | jumps of some milliseconds | set a maximum, e.g. 10 ms, then refuse |
| **borrow** | nothing | most libraries | the time in the IDs runs ahead of the clock; the same limit is needed |
| ignore | nothing, and duplicates later | – | never |

**Borrow** means: stay in the last millisecond that was used, and count up the sequence. If it is full, use the next millisecond, although the clock has not reached it. So the generator's time never goes back. It is the same idea as the hybrid logical clock that lesson 08 mentions.

*Decision for Murmur:* borrow up to 5 seconds, then refuse, set an alarm and take the process out of the load balancer.

**A restart forgets everything.** The process ends, the clock is corrected by −2 seconds, the process starts again with an empty `last_ms`. It now creates IDs for two seconds that it has used before. Remedies: store `last_ms` in the registry with every renewal of the lease and start only when the clock is past it; or take a *new* worker number at each start; or simply wait some seconds (Twitter's server had a configurable pause at the start).

**Help from the operators:** run the time service so that it slews and does not step after the start, use several time sources near you, and make the difference between the servers a metric with an alarm.

### "Sorted by time" means roughly

Two workers with clocks 5 ms apart create two IDs 1 ms apart. The later one can get the smaller number. In the lab, a quarter of all neighbours is then in the wrong order. Twitter's page promised an order that is right **within one second**, and aimed at some tens of milliseconds.

For a list of messages that is fine. In two situations it isn't:

- **Deciding who was first** (the last ticket, the newest version of a document). Use a version number, a transaction or the logical clocks of [lesson 08](08_consistency_cap_and_consensus.md).
- **Reading "everything after ID x".** A program reads all new messages and remembers the largest ID, 9,000. Then a message with the ID 8,990 is committed: its worker's clock was slightly behind, or its transaction took longer. The next question, "after 9,000", never returns it. It is lost for this reader, without an error. So read only up to "now minus 10 seconds", or use a log that gives its numbers at the moment of writing ([lesson 09](09_message_queues_and_streaming.md)).

## 9. What the key does to the database

Most databases keep the primary key in a **B-tree**: sorted pages of 8 or 16 KB ([databases lesson 10](../../02-core-cs/01-databases/10_indexes_and_query_performance.ipynb)). Where a new key goes depends on its value.

**Random keys** hit any page. That has three effects:

1. **Memory.** The index is fast only as long as *all* of it fits into memory. Take one of Murmur's shards with a billion messages: 40 bytes per entry (assumed), pages 69 % full → **58 GB for the index alone**. When it no longer fits, nearly every insert first reads a page from the disk.
2. **Writing.** At 940 inserts per second on this shard, 940 *different* pages of 8 KB change: 7.7 MB per second must be written back, for 38 KB of new entries.
3. **Space.** Full pages split in the middle. In the long run they are about ln 2 = 69 % full.

**Keys ordered by time** go to the last page. It is always in memory, and one page collects hundreds of entries before it is written. Databases recognise the pattern and leave the old pages (almost) full.

In the lab, with an index that is larger than its memory, only 6 % of the inserts with random keys find their page in memory, compared with 100 % for ordered ones. There is a surprise too: keys with the time in front and *random* bits behind it had the worst fill, 59 %. In one millisecond they arrive out of order, so pages are split in the middle and then never filled again. A counter behind the milliseconds fixes this, which is why `uuid7()` in Python has one. RFC 9562 estimates that the difference in speed between random and ordered keys can be [a factor of ten or more](https://www.rfc-editor.org/rfc/rfc9562.html#name-sorting).

**The other side: the hot end.** All writers want the same last page. Inside one machine, databases cope with this. In a cluster it depends on how the data are partitioned ([lesson 07](07_replication_partitioning_consistent_hashing.md)):

| Partitioning | Ordered key as the partition key | So |
|---|---|---|
| by **hash** of the key | spread evenly | fine; but a range query by time must ask all shards |
| by **range** of the key | all new rows on the last node | use random keys, or put another column first |
| by another column, e.g. `conversation_id`, then sorted by ID | spread by conversation | **best of both**: the newest messages of a conversation are neighbours |

Google's documentation for Spanner, which partitions by range, says it clearly: [don't use a key that only increases](https://docs.cloud.google.com/spanner/docs/schema-design) as the first part of the key in a table with many writes, and it recommends UUID version 4 or a number with reversed bits.

*Decision for Murmur:* the key is `(conversation_id, message_id)`, partitioned by the hash of the conversation. The Snowflake is the second part. "The newest 20" is one short read at the end of a range.

**How much does the size matter?** 16 instead of 8 bytes, in the table, one index and one reference: 24 bytes per message. For a table with a million rows, nobody will notice. For Murmur's 182 billion messages per year it is **4.4 TB per year** before copies, and the indexes need more memory. That is a reason for 64 bits at this size, and no reason in a small system.

## 10. What an ID gives away

- **How much you sell.** A customer orders on Monday and gets number 1,000,481, and on Tuesday 1,002,195. So you have about 1,700 orders per day. A Snowflake hides the amount quite well, a counter never does.
- **When something was created.** Snowflakes and UUIDv7 show it to the millisecond. For a public post that is harmless. For a patient's file or an account it may not be.
- **The neighbours.** If `/orders/1000481` is mine, somebody will try `1000482`. The real defence is a permission check on every request ([lesson 14](14_security_fundamentals.md)). IDs that can't be guessed are a second layer, never the only one. RFC 9562 says the same: [don't use a UUID as a permission](https://www.rfc-editor.org/rfc/rfc9562.html#name-security-considerations). For links that open something *without* a login, use at least 128 random bits from `secrets`, and let them expire.

**Two IDs.** A common solution: an internal ID (a number, for keys and joins) and a **public ID** (random) with its own unique index. It costs one more index, and you can change the internal side without breaking links. Many APIs add a prefix, such as `ord_7KQ2M9XF`, so that people and programs see at once what kind of object it is.

**JavaScript cuts large numbers.** In JavaScript all ordinary numbers are 64-bit floats, which store whole numbers exactly only up to 2⁵³ − 1 (about 9 × 10¹⁵). Our example above becomes:

```text
sent:      132422566404050949
received:  132422566404050944       ← another message, or none
```

With 22 bits behind the time, a Snowflake passes this limit **25 days** after its epoch, so a test in the first weeks doesn't show the bug. The rule: **in JSON, IDs are text.** X gives both forms and tells developers to [always use `id_str`](https://docs.x.com/fundamentals/x-ids); Discord sends only text.

## Visualize it

Which ID for which situation?

```mermaid
flowchart TD
    A{"One relational<br/>database?"} -->|"yes"| B["64-bit auto-increment,<br/>public ID if needed"]
    A -->|"no"| C{"Must the time or the<br/>order stay hidden?"}
    C -->|"yes"| D["UUID version 4"]
    C -->|"no"| E{"One owner per group,<br/>e.g. a conversation?"}
    E -->|"yes"| F["group ID + counter,<br/>no gaps"]
    E -->|"no"| G{"Billions of rows, so that<br/>8 bytes matter?"}
    G -->|"no"| H["UUID version 7"]
    G -->|"yes"| I["Snowflake with<br/>a worker registry"]
```

*Reading the diagram:* Snowflake is the last box on purpose. It is the smallest and fastest, but it is the only one that needs worker numbers and a careful eye on clocks. In most new systems, UUIDv7 is the honest answer.

The [lab](19_unique_ids_and_clocks_lab.ipynb) shows the rest in pictures: duplicates with a shared worker number, the four reactions to a clock that jumps, the pages that random and ordered keys touch, and the birthday curve.

## Common mistakes

- **"UUIDs are unique, so they need no thought."** Version 4 is unique but has no order. → Name the version and say why.
- **Random 64-bit IDs.** 5 billion IDs give an even chance of a collision. → Use the birthday formula, or 122 bits.
- **Worker number from the configuration, without a check.** A copied file creates duplicates silently. → A registry, or refuse to start when the number is taken.
- **Ignoring a clock that goes back.** The code runs, and the duplicates come weeks later. → Refuse, wait or borrow, with a test that turns a fake clock back.
- **Measuring leases and timeouts with the wall clock.** A correction makes them too long or too short. → Monotonic clock.
- **Believing that a larger ID was created later.** Only true up to the difference of the clocks. → Versions or a log when the order decides something.
- **IDs as numbers in JSON.** They are rounded in the browser. → Send text.
- **Time-ordered keys as the partition key in a range-partitioned store.** One node gets all writes. → Another column first, or a hash.
- **Building Snowflake for a small application.** → Auto-increment or UUIDv7.

## Interview corner

**Q1. Design an ID generator for 100,000 objects per second.**

<details><summary>Answer</summary>

First I ask: 64 or 128 bits, sorted by time or not, visible to users, how many writers? If 128 bits are fine, each app server creates UUIDv7 in a library and we are done. If it must be 64 bits, I use the Snowflake pattern: 41 bits of milliseconds since our own epoch, bits for the worker, bits for a sequence. 100,000 per second over 100 processes are one per millisecond and process, so the sequence can be small and I give more bits to the workers. Then I talk about the difficult parts: a registry with leases for the worker numbers, and what happens when a clock jumps back.
</details>

**Q2. What happens in a Snowflake generator when NTP turns the clock back by 50 ms?**

<details><summary>Answer</summary>

Without protection it creates IDs for these 50 ms a second time, and some are duplicates. So it compares the clock with the last millisecond it used. It can refuse (the caller goes to another worker), wait for 50 ms, or stay in the last millisecond and continue with the sequence. I would borrow for small jumps and refuse above some seconds, with an alarm. After a restart the memory is gone, so I also store the last time in the registry. And I ask operations to let NTP slew instead of step.
</details>

**Q3. UUIDv7 or Snowflake?**

<details><summary>Answer</summary>

UUIDv7 needs no worker numbers, and a wrong clock only disturbs the order, never the uniqueness. It costs 16 bytes instead of 8. Snowflake is half as large and fits into a BIGINT, but uniqueness depends on worker numbers and clocks. I take UUIDv7 by default. I take Snowflake when billions of rows with several indexes make the size visible, or when existing columns and clients expect 64 bits.
</details>

**Q4. Your inserts became slower and slower as the table grew. The key is a random UUID. Why?**

<details><summary>Answer</summary>

Each insert goes to a random page of the index. While the index fitted into memory, that was cheap. Now most inserts have to read a page from the disk first, and they make a different page dirty each time, which must be written back. I would check the cache hit ratio of the index to confirm it. New rows can get UUIDv7: same type, no migration of old rows, and inserts go to the end of the index. More memory helps for a while.
</details>

**Q5. Can you use Snowflake IDs to sort events from different services exactly?**

<details><summary>Answer</summary>

No, only roughly. The order is right up to the difference between the clocks, usually some milliseconds, sometimes more. Within one worker the order is exact. If the order decides something, for example which update wins, I use a version number in the row, a log with its own numbers, or logical clocks that follow cause and effect.
</details>

**Q6. How do you give worker numbers to containers that are started and stopped automatically?**

<details><summary>Answer</summary>

With leases in a consistent store such as etcd: a process takes a free number, renews it every 10 seconds and loses it after 30. Before every ID it checks with the monotonic clock that its lease is still safely valid, because it may have been frozen. The store waits before it gives a number to somebody else. If that is too much work, I ask whether UUIDv7 would do.
</details>

**Q7. Is it a security problem if order IDs can be guessed?**

<details><summary>Answer</summary>

Not if every request checks that this user may see this order; that check is needed in any case. Guessable IDs make a forgotten check much more harmful, and they show how many orders we have. So I use a random public ID as a second layer and keep the sequential one internal.
</details>

## Exercises

### Exercise 1 — read an ID (easy)

With Murmur's layout of section 5 (epoch 1 January 2026, 10 bits worker, 12 bits sequence): when and by which worker was ID 362,392,059,904,000 + 12,298 = **362,392,059,916,298** created?

<details><summary>Solution</summary>

Divide by 4,194,304: 86,401,000, remainder 12,298. So it was 86,401,000 ms after the epoch. One day has 86,400,000 ms, and 1,000 ms remain: **2 January 2026, 00:00:01.000 UTC**. The remainder divided by 4,096 is 3, remainder 10: **worker 3, sequence 10**, the eleventh ID of this millisecond.
</details>

### Exercise 2 — IDs for sensors (medium)

200,000 sensors create measurements without a connection, one per second, sometimes 20 in a burst. They need 64-bit IDs that stay unique for 30 years. Divide the 63 bits. Does the time have to be in milliseconds?

<details><summary>Solution</summary>

- **Sensors:** 18 bits give 262,144. That is only 31 % more than today, so 20 bits (1 million) are better.
- **With milliseconds:** 41 bits + 20 = 61, so 2 bits remain for the sequence: 4 per millisecond. A burst of 20 would wait 5 ms. Possible.
- **With seconds:** 30 bits are 34 years, 31 bits are 68 years. 63 − 31 − 20 = 12 bits: 4,096 per second and sensor. More relaxed, but the order inside a second is known only per sensor.
- **Better still:** each sensor is the only writer of its numbers and has a memory. So `sensor number + own counter` is unique *without any clock*: 20 bits + 43 bits. The time becomes an ordinary column. Cheap sensors have bad clocks, so this is the most robust answer.
</details>

### Exercise 3 — the restart (medium)

A process with worker number 12 crashes and is restarted after 4 seconds. Meanwhile the clock was corrected by −6 seconds. What can go wrong? Describe two solutions and what each one costs.

<details><summary>Solution</summary>

After the restart the clock shows 2 seconds *before* the crash. The new process has no memory of `last_ms`, begins with sequence 0, and repeats IDs of the last 2 seconds.

1. **A stored high-water mark.** With each renewal of the lease, the process writes "I won't use a time after T" (for example now + 15 s) to the registry. After a restart it waits until the clock has passed T, or begins at T and borrows. Cost: one small write every 10 seconds, and perhaps a wait of up to 15 seconds at the start.
2. **A new worker number at each start.** The old number is not given out again for an hour. Cost: many more numbers, so more worker bits. With 1,600 processes, two complete restarts within an hour use 3 × 1,600 = 4,800 numbers, and 12 bits give only 4,096.

Checking only "is my clock right now?" doesn't help: after the correction it *is* right. It was wrong before.
</details>

### Exercise 4 — from auto-increment to Snowflake (hard)

A shop has 1.9 billion order rows in one database, with auto-increment IDs in a **32-bit** column. It wants to split into four shards with Snowflake IDs. Plan the change without stopping the shop. Look for at least four traps.

<details><summary>Solution</summary>

**Traps**

1. **The column is too small.** A signed 32-bit integer ends at 2,147,483,647, so it will be full soon even without the project. All columns that contain order IDs must become 64 bits first: also in other tables, in exports and in the code of other teams.
2. **JavaScript.** From now on the IDs exceed 2⁵³. All APIs must send text, and old app versions must be able to handle it.
3. **Old and new must not collide.** No problem: the largest old ID is 1.9 billion. A Snowflake reaches this value about half a second after its epoch. So put the epoch some days before the change, and all new IDs are larger than all old ones. Sorting by ID still works.
4. **Code with hidden assumptions:** "ID + 1 is the next order", "the highest ID is the number of orders", invoice numbers made from the order ID. Gapless invoice numbers need their own counter.
5. **Old links** with short IDs must keep working. The router sends IDs below 2³¹ to the shard of the old data, the others by the rule for new ones.

**Order of steps:** (1) make all columns and clients ready for 64 bits and text; (2) let the application create the IDs, still in one database; (3) watch for a few weeks; (4) split into shards. Each step can be undone. Only after the first new ID there is no way back to 32 bits, so test step 1 in a copy with large numbers.
</details>

### Exercise 5 — pick the scheme (easy)

Choose an ID for each and give one reason: (a) a blog with one PostgreSQL database; (b) a link for resetting a password; (c) photos in 4,000 logical shards; (d) offline notes in a phone app that synchronises later; (e) invoice numbers of a company.

<details><summary>Solution</summary>

- **(a)** Auto-increment, 64 bits. One database, nothing else needed.
- **(b)** A random token with at least 128 bits from `secrets`, stored as a hash, valid for minutes. Not a UUIDv7: a part of it is the time, and the standard says that UUIDs are not secrets.
- **(c)** Snowflake with the shard number inside, as Instagram did: the ID leads to the shard. 4,000 shards need 12 bits.
- **(d)** UUIDv7, created on the phone. No number has to be assigned, and a wrong clock only disturbs the order.
- **(e)** One counter in the accounting database, in the same transaction as the invoice, because gaps are not wanted. The low speed doesn't matter.
</details>

## Recap

- Start with the wishes: unique, without coordination, small, sorted, hard to guess. No ID has all of them.
- Auto-increment is right for one database. Ranges make a central counter cheap. Random IDs need about 122 bits, because collisions begin near the *square root* of the number of values.
- **UUIDv7** = time + random bits: no coordination, 128 bits, the good default.
- **Snowflake** = 41 bits time, 10 bits worker, 12 bits sequence: 64 bits, 69.7 years, 4,096 IDs per millisecond and worker. Choose the bits for *your* number of processes.
- Two promises make it unique: no worker number twice (lease, check before every ID), and time never goes back (refuse, wait or borrow).
- "Sorted by time" holds up to the difference between the clocks.
- Random keys touch the whole index, ordered keys only its end. In a store partitioned by range, ordered keys overload one node.
- IDs reveal amounts, times and neighbours. Send 64-bit IDs as text.

## Go deeper

- [Twitter's Snowflake, version of 2010](https://github.com/twitter-archive/snowflake/tree/snowflake-2010) — the original requirements and the code. Reading it takes ten minutes.
- [RFC 9562 — Universally Unique IDentifiers](https://www.rfc-editor.org/rfc/rfc9562.html) — section 6 collects the best practices for counters, clocks, distributed generation and sorting.
- [Instagram's talk about PostgreSQL (2012, slides)](https://media.postgresql.org/sfpug/instagram_sfpug.pdf) — from one database to thousands of logical shards with IDs that know their shard.
- [Cloudflare — How and why the leap second affected Cloudflare DNS](https://blog.cloudflare.com/how-and-why-the-leap-second-affected-cloudflare-dns/) — a clear story about one line of code that trusted the clock.
- [Flickr — Ticket servers](https://code.flickr.net/2010/02/08/ticket-servers-distributed-unique-primary-keys-on-the-cheap/) — the simplest distributed solution, still a good answer for moderate load.
- [Google Cloud — Spanner schema design](https://docs.cloud.google.com/spanner/docs/schema-design) — why keys that only increase are a problem in a range-partitioned database, with remedies.

**Next:** [lesson 20 — Systems in several regions](20_multi_region_systems.md).
