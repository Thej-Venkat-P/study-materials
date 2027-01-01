# Message queues and streaming — doing work later without losing it

**10 · System design › Fundamentals · Lesson 09** · ~90 min · Level: Core · Prerequisites: [lesson 04 — Caching](04_caching.md); [transactions](../../02-core-cs/01-databases/11_transactions_and_concurrency.md) and [replication and sharding](../../02-core-cs/01-databases/15_replication_sharding_and_scaling.md) from the databases track · updated: 2026-12-26

> **Assignment:** [SD-09 · Delivering hospital lab results to six systems](../03-assignments/SD-09_message_queues_and_streaming.md).

## What you'll learn

- Decide which parts of a request must happen now and which can happen later, and put numbers on the gain.
- Choose between a **task queue**, **publish/subscribe** and a **log**, and defend the choice.
- Explain the Kafka model: topics, partitions, offsets, consumer groups, replication.
- Say exactly what is **ordered** and what is not, and pick a key that gives you the order you need.
- Explain at-most-once, at-least-once and "exactly once" without the usual mistakes, and write an **idempotent consumer**.
- Handle overload and errors: backlog arithmetic, **backpressure**, retries, **dead-letter queues**.
- Publish an event if and only if the database change happened, with a **transactional outbox** or **change data capture**.

## Big picture

In a busy restaurant the waiter does not stand next to the cook until your plate is ready. They write a ticket, hang it on a rail and take the next order. The cooks take tickets when they have a free hand. If twenty orders come at once, the rail fills up, but the waiter is never blocked.

The rail is a **message queue**. One program (the **producer**) leaves a **message**, a small piece of data that describes work to do or something that happened, and another program (the **consumer**) picks it up later. The server that stores the messages is the **broker**. This way of working is called **asynchronous**: the producer does not wait for the result.

Our running example is *PrintBox*, an invented photo-print service with **2 million orders per day**. That is 2,000,000 ÷ 10⁵ s ≈ 20 orders per second on average and about 60 at peak (3 × average). When an order arrives, six things must happen. The durations are assumptions for this lesson:

| Step | Time | Must the customer wait for it? |
|---|---|---|
| store the order | 10 ms | yes, it is the promise we make |
| charge the card | 300 ms | yes, in this shop |
| render the print files | 2,000 ms of CPU | no |
| send the confirmation e-mail | 200 ms | no |
| add loyalty points | 50 ms | no |
| tell the warehouse | 100 ms | no |

| | All six inside the request | First two, then a message |
|---|---|---|
| Response time | 2,660 ms | 10 + 300 + 5 (publish) = **315 ms** |
| Availability, if every part is up 99.9 % of the time | 0.999⁶ ≈ 99.4 %, about 259 min down per month | 0.999³ ≈ 99.7 %, about 130 min |
| Render servers busy at peak | 60/s × 2 s = 120, and they must be there at 18:00 sharp | fewer; the queue spreads the peak |

So a queue buys **short responses**, **isolation** (the e-mail provider can be down without stopping sales), **load levelling** (a peak becomes a backlog, not an overload) and **independence** (new consumers don't touch the order service). The price: the work is *not finished* when the user gets the answer, messages arrive **twice** and sometimes **out of order**, errors happen where no user sees them, and there is one more system to run.

## 1. When asynchronous work is the right choice

Ask one question for every step: **what would we tell the user if this step failed ten minutes later?**

- "Nothing, we just try again" (e-mail, search index, statistics): asynchronous.
- "We would have to take back a promise" (the card is declined, the seat is gone): keep it in the request, or change the promise. "Your order is *received*" can be answered in 20 ms. "Your order is *paid*" cannot.

The API has to be honest about this. Return `202 Accepted` with a status the client can query, instead of a `200` that pretends the work is done ([lesson 10 — API design](10_api_design.md) covers long-running operations).

**Do not use a queue** when the caller needs the result to continue, or to hide that a service is permanently too slow. A queue moves work in time; it does not remove work.

For a small system, a **jobs table in the database you already have** is often the best queue. Workers take rows with `SELECT … FOR UPDATE SKIP LOCKED`, which lets each worker lock a different row, and the job is created in the same transaction as the order. That is fine for a few hundred jobs per second. Move to a broker when you need more throughput, many independent consumers, or replay.

## 2. Queue, publish/subscribe or log

Three models share the word "messaging", and they answer different questions.

```mermaid
flowchart LR
    subgraph Q["Task queue"]
        P1["Producer"] --> QQ["Queue"]
        QQ -->|"message 1"| W1["Worker A"]
        QQ -->|"message 2"| W2["Worker B"]
    end
    subgraph PS["Publish and subscribe"]
        P2["Producer"] --> T["Topic"]
        T -->|"copy"| S1["E-mail"]
        T -->|"copy"| S2["Loyalty"]
    end
    subgraph L["Log"]
        P3["Producer"] --> LG["Stored records 0 to 4"]
        LG -->|"reads at 4"| R1["Warehouse"]
        LG -->|"reads at 1"| R2["Analytics"]
    end
```

*Reading the diagram:* in the task queue each message goes to **one** worker. In publish/subscribe each subscriber gets **its own copy**. In the log the records stay where they are, and every reader keeps its own reading position.

| | Task queue | Publish/subscribe | Log (event stream) |
|---|---|---|---|
| Question it answers | "who does this job?" | "who wants to know?" | "what happened, in which order?" |
| After processing | the message is deleted | each copy is deleted | the record stays until its **retention** time ends |
| Add a consumer later | it shares the work | it gets new messages only | it can read the old ones too |
| Order | weak or per group | weak | strict within a partition |
| Replay after a bug | no | no | yes, move the position back |
| Retry of one message | easy | easy | harder: the reader moves forward in order (section 6) |
| Examples | Amazon SQS, RabbitMQ | Amazon SNS, Google Cloud Pub/Sub, RabbitMQ exchanges | Apache Kafka, Amazon Kinesis, Apache Pulsar |

The borders are not strict: SNS in front of several SQS queues gives every subscriber a durable queue of its own. Redis Pub/Sub is the odd one out: it stores nothing, so a subscriber that is offline misses the message for good ([at-most-once delivery](https://redis.io/docs/latest/develop/pubsub/)).

**Choosing in an interview.** "Render this print file" is a *command* for one worker, with long and uneven run times: a **task queue**. "Order 812 was paid" is a *fact* that several teams use: a **log**. PrintBox uses both.

## 3. The Kafka model

Kafka is the best-known log, and its vocabulary is used in most interviews.

- A **topic** is a named stream, such as `order-events`.
- A topic is split into **partitions**. Each partition is an append-only file of records, and each record gets a number, its **offset**: 0, 1, 2 and so on.
- A record has a **key** and a value. The default partitioner computes `hash(key) mod number of partitions`, so **the same key always lands in the same partition**, as long as the number of partitions stays the same.
- A **consumer group** is a set of consumers that share the work. Each partition is read by **exactly one consumer of the group** at any time; one consumer may read several partitions.
- The group stores its position as a **committed offset** per partition: "everything before this number is done".

```mermaid
flowchart LR
    P["Order service<br/>key = order_id"]
    subgraph T["Topic order-events"]
        P0["Partition 0<br/>offsets 0 to 41"]
        P1["Partition 1<br/>offsets 0 to 57"]
        P2["Partition 2<br/>offsets 0 to 39"]
    end
    subgraph G1["Group: e-mail"]
        A["Consumer A<br/>committed 40 and 57"]
        B["Consumer B<br/>committed 38"]
    end
    subgraph G2["Group: analytics"]
        C["Consumer C<br/>committed 12, 9 and 20"]
    end
    P --> P0
    P --> P1
    P --> P2
    P0 --> A
    P1 --> A
    P2 --> B
    P0 --> C
    P1 --> C
    P2 --> C
```

*Reading the diagram:* the e-mail group has two consumers for three partitions, so A reads two of them. A fourth consumer would sit idle: **the number of partitions is the upper limit for parallel consumers in a group**. Analytics is far behind, and that disturbs nobody, because its position is separate. The distance between the end of a partition and a group's committed offset is the **consumer lag**.

**Durability.** Each partition is copied to several brokers, usually three. The copies that keep up with the leader are the **in-sync replicas**. With `acks=all`, a write is confirmed only when all in-sync replicas have it, and `min.insync.replicas=2` refuses writes when fewer than two are left. With three copies, one broker can fail without losing confirmed records (replication itself: [lesson 07](07_replication_partitioning_consistent_hashing.md)). How a broker works inside (segments, high watermark, `acks`, share groups) is built step by step in [case study 21](../02-case-studies/21_distributed_message_queue.md).

**Sizing for PrintBox.** Each order produces about 10 events of 1 KB (created, paid, rendered, printed, packed and so on).

- 20 million events per day ≈ 200/s on average, 600/s at peak, 0.6 MB/s. Small for Kafka.
- Kafka keeps records for 7 days by default: 20 million × 1 KB × 7 = 140 GB, or 420 GB with three copies.
- The slowest consumer needs 20 ms per event, so one consumer handles 50/s. At peak that needs 600 ÷ 50 = **12 consumers, so at least 12 partitions**. We choose 24.

Leave room for growth, because adding partitions later changes `hash(key) mod n`: new events of an order may go to another partition than its old ones, and the order between them is lost. But don't create thousands "to be safe": each partition costs file handles, memory and recovery time.

**As of December 2026** Kafka no longer uses ZooKeeper: [version 4 runs only in KRaft mode](https://kafka.apache.org/43/getting-started/upgrade/), where Kafka manages its own metadata. And since version 4.2 it has production-ready [**share groups**](https://kafka.apache.org/blog/2026/02/17/apache-kafka-4.2.0-release-announcement/): consumers share the records of a partition and confirm them one by one, like a task queue. That removes the "one consumer per partition" limit and gives up the order within a partition.

## 4. Ordering

"Does the queue keep the order?" always needs the answer: **per what?**

- **Kafka** orders within a **partition**. Two events with different keys have no defined order between them.
- **SQS standard queues** offer best-effort order only; **SQS FIFO queues** order within a **message group**, the same idea as a key.
- **One global order** needs one partition and therefore one consumer. In the example above that is 50 events per second and no way to grow.

So choose the key from the question "**whose** events must stay in order?" For PrintBox it is the order: `created → paid → shipped` of order 812 must not be swapped, while orders 812 and 813 are independent. The key is `order_id`.

A key can also be too coarse. With `partner_id` as the key, a partner that sends 30 % of all orders fills one partition while others idle: a **hot partition**.

Even with the right key, order breaks in three common ways:

1. **Parallel work inside the consumer.** It reads in order, hands the records to 10 threads, and they finish in any order. Give all records of one key to the same thread.
2. **Retry on the side.** Event 5 fails and is parked for a minute, event 6 is processed, then event 5 comes back.
3. **Two sources** publish events about the same order.

The robust answer is to **not depend on arrival order**. Put a version number that grows per order into each event, and let the consumer ignore what is not newer:

```sql
UPDATE order_view
SET    status = 'shipped', version = 7
WHERE  order_id = 812 AND version < 7;   -- 0 rows changed: we already know something newer
```

This works for events that carry the whole new state. For events that carry a *change* ("add 5 points") a skipped event is lost, so they need the technique of the next section.

## 5. Delivery semantics and what "exactly once" means

The consumer does two things for each message: it **processes** it, and it **confirms** it (commits the offset, or deletes the message from the queue). It can crash between the two. The order of the two steps decides what happens then.

| Guarantee | Order of steps | After a crash in between | Use it for |
|---|---|---|---|
| **At most once** | confirm, then process | the message is **lost** | metrics where a gap is harmless |
| **At least once** | process, then confirm | the message is **processed again** | almost everything |
| **Exactly once** | both in one atomic step | neither or both happened | only possible inside one system that offers this atomic step |

```mermaid
sequenceDiagram
    participant B as Broker
    participant C1 as Consumer 1
    participant DB as Loyalty database
    participant C2 as Consumer 2
    B->>C1: offset 57, order 812 paid
    C1->>DB: add 5 points
    DB-->>C1: ok
    Note over C1: crash before the offset is committed
    B->>C2: offset 57 again, order 812 paid
    C2->>DB: add 5 points
    Note over DB: the customer now has 10 points
```

*Reading the diagram:* the broker did nothing wrong. It cannot know whether consumer 1 died before or after the database write. The sending side has the same uncertainty: if the confirmation of a publish gets lost, the producer must either send again (a possible duplicate) or give up (a possible loss). No protocol removes this uncertainty, so no broker can promise exactly-once **delivery** over an unreliable network.

What systems can give you is an **exactly-once effect**: the message may arrive twice, but the result is as if it had arrived once. Look at what the products really promise:

- **Kafka's idempotent producer** (on by default) numbers its records, so the broker drops duplicates created by the producer client's *own network retries*. If your application crashes and publishes the same event again, that is a new record.
- **Kafka transactions** make "read from topic A, write to topic B, commit the offset" one atomic step. Consumers of B must set `isolation.level=read_committed`, which is not the default. This covers **Kafka to Kafka** only. [The Kafka documentation](https://kafka.apache.org/43/design/design/) says that exactly-once for other destinations needs the cooperation of those systems.
- **SQS FIFO** drops a second send with the same deduplication ID [within five minutes](https://docs.aws.amazon.com/AWSSimpleQueueService/latest/SQSDeveloperGuide/FIFO-queues-exactly-once-processing.html). A retry after ten minutes gets through. A consumer that works longer than its **visibility timeout** (the time a received message stays hidden, 30 s by default) receives the message again.

An e-mail, a card payment and your own database are all "other destinations". So the working rule is: **choose at-least-once delivery and make the consumer idempotent.**

### The idempotent consumer

An operation is **idempotent** if doing it twice has the same effect as doing it once. There are four ways to get there, from the simplest to the strongest:

1. **Set, don't add.** `status = 'paid'` is naturally idempotent. `points = points + 5` is not.
2. **A natural unique key.** One points booking per order: `UNIQUE (order_id, reason)`. The second insert fails, and the consumer treats that as "already done".
3. **A table of processed messages**, written in the **same transaction** as the effect:

```sql
BEGIN;
INSERT INTO processed_messages (consumer, event_id)
VALUES ('loyalty', 'evt_9f2c')
ON CONFLICT DO NOTHING;
-- 0 rows inserted: a duplicate. Stop here, commit, confirm the message.
UPDATE accounts SET points = points + 5 WHERE customer_id = 7;
COMMIT;
-- only now confirm the message (commit the offset)
```

4. **Pass the key on.** For an external call, send the event ID as an idempotency key, so that the *other* system recognises the repetition.

In the third way, the marker belongs **where the effect is**. If the "already processed" check lives in Redis and the effect in the database, a crash between the two brings back the duplicate or loses the effect. Keep the IDs as long as a duplicate can arrive: with 7 days of retention, at least 7 days.

What if the external system knows no idempotency key, like a simple e-mail server? Then a small gap remains, and you choose the side: record "sent" *before* sending (rarely an e-mail is missing) or *after* (rarely one arrives twice). For an order confirmation, twice is better.

## 6. When consumers can't keep up

### Backlog arithmetic

PrintBox runs 80 render workers with 2 s per order: capacity **40 orders/s**. From 18:00 to 20:00, 60 orders arrive per second; afterwards 15.

| Time | Arriving | Rendered | Backlog at the end | Wait for a new order |
|---|---|---|---|---|
| until 18:00 | 15/s | 15/s | 0 | none |
| 18:00–19:00 | 60/s | 40/s | 20 × 3,600 = 72,000 | 72,000 ÷ 40 = 30 min |
| 19:00–20:00 | 60/s | 40/s | 144,000 | 60 min |
| from 20:00 | 15/s | 40/s | shrinks by 25/s | back to zero after 144,000 ÷ 25 = 5,760 s ≈ 1.6 h |

That is load levelling: 80 workers instead of 120, and prints that ship tomorrow don't mind one hour. A backlog is **delay**: wait ≈ backlog ÷ processing rate. And if the *average* arrival rate were above 40/s, the backlog would grow until something breaks. **A queue absorbs peaks, never a permanent overload.**

### Backpressure

**Backpressure** means that a full stage tells the stage before it to slow down. Without it, the excess piles up somewhere, at worst in the memory of a process. The options, in the usual order:

1. **Limit what is in progress.** Kafka and SQS consumers *pull*, so they take only what they can handle. With RabbitMQ, which pushes, set the **prefetch** limit.
2. **Add consumers** when the age of the oldest message grows, up to the number of partitions, and only if the consumers are the bottleneck. 100 more workers on a slow database make it slower.
3. **Separate by importance.** A password-reset e-mail must not wait behind 2 million newsletters.
4. **Drop what is worthless.** "Your parcel arrives in 10 minutes" is garbage after an hour. Give messages an expiry time.
5. **Push back to the source.** Bound the queue; when it is full, answer `429` or `503` ([lesson 11 — rate limiting](11_rate_limiting.md)).

### Retries and the dead-letter queue

Processing fails for two different reasons, and they need opposite treatment.

- **Transient:** the database was restarting, a call timed out. Retry with growing, randomised pauses ([lesson 12 — resilience patterns](12_resilience_patterns.md)).
- **Permanent:** a field is missing, the code has a bug. Such a **poison message** fails every time. Without a limit it is retried forever, and in a partition it **blocks every record behind it**.

The rule: after N attempts, move the message to a **dead-letter queue** (DLQ), a separate queue for messages that need a human or a fix. In a log, where one consumer walks through the records in order, pausing is done with **retry topics**:

```mermaid
flowchart TD
    M["Topic order-events"] --> C{"Processing works?"}
    C -->|"yes"| OK["Commit the offset"]
    C -->|"transient error"| R1["Topic retry-1m<br/>wait 1 minute"]
    C -->|"permanent error"| D["Dead-letter topic"]
    R1 --> C1{"Works now?"}
    C1 -->|"yes"| OK
    C1 -->|"no"| R2["Topic retry-30m<br/>wait 30 minutes"]
    R2 --> C2{"Works now?"}
    C2 -->|"yes"| OK
    C2 -->|"no"| D
    D --> H["Alert, fix, replay"]
```

*Reading the diagram:* the consumer first writes the record to the retry or dead-letter topic and then commits the offset of the original, so the main topic keeps moving. The price is order: later events of the same order overtake the parked one. If that is not acceptable, stop the partition until the event succeeds, or park all later events of the same key too.

In a task queue the broker does this for you: SQS moves a message to its DLQ after the `maxReceiveCount` you configure. Check the defaults, though: RabbitMQ's **quorum queues** allow [20 redeliveries by default since version 4.0](https://www.rabbitmq.com/docs/quorum-queues) and then drop the message, unless you configured a dead-letter target.

A DLQ needs an **owner, an alert on "not empty", the error text stored with the message, and a tested way to replay**. Without these it is a slow way of losing data.

## 7. Publishing safely: the dual-write problem

Before anything can be consumed, the order service must write to **two systems**: the order into its database and the event to the broker. No common transaction covers both.

| What the code does | Crash after the first step | Result |
|---|---|---|
| commit the order, then publish | the event is never sent | a paid order that is never printed |
| publish, then commit the order | the order is never stored | prints for an order that doesn't exist |

Retrying in memory doesn't help, because the crash also wipes the memory. The classic solution is the **transactional outbox**: write the event into a table of the *same database*, in the *same transaction* as the order. A separate process, the **relay**, publishes from there.

```mermaid
flowchart TD
    S["Order service"] --> TX
    subgraph TX["One database transaction"]
        O[("orders")]
        X[("outbox")]
    end
    X --> R["Relay: polls the table<br/>or reads the database log"]
    R -->|"publish, then mark as sent"| K["Topic order-events"]
    K --> E["E-mail"]
    K --> L["Loyalty"]
    K --> W["Warehouse"]
```

```sql
BEGIN;
INSERT INTO orders (id, customer_id, status) VALUES (812, 7, 'paid');
INSERT INTO outbox (event_id, event_type, event_key, payload)
VALUES ('evt_9f2c', 'order.paid', '812', '{"order_id": 812, "version": 2}');
COMMIT;
```

Either both rows exist or neither does. If the broker is down, events wait in the table, and the shop keeps selling. The relay may crash after publishing and before marking the row, so it publishes **again**: the outbox gives *at-least-once*, never exactly-once. The `event_id` in the row is what lets consumers recognise the repetition.

The relay can work in two ways:

- **Polling:** every 100 ms or so, read the unsent rows, publish them, mark them as sent. Simple, and enough for most systems. Don't replace the mark by `id > last_seen`: a transaction with a smaller ID can commit *later* and would be skipped.
- **Change data capture (CDC):** read the database's own replication log (the write-ahead log in PostgreSQL, the binlog in MySQL) and turn each committed change into an event. [Debezium](https://debezium.io/documentation/reference/stable/transformations/outbox-event-router.html) is a well-known tool with support for outbox tables. No polling load, and events in commit order. In exchange you run a connector, and if it stops, PostgreSQL keeps its log until the disk is full. Alert on that.

**CDC without an outbox** publishes the changes of the `orders` table itself. That is excellent for copies of data: search indexes, caches, the analytics database. Between teams it has a weakness: your private table layout becomes a public contract, and renaming a column breaks strangers. An outbox event is a contract that you write on purpose.

## Visualize it

One order on its way through the system, with one failure at each dangerous place, and the mechanism that catches it:

```mermaid
sequenceDiagram
    participant S as Order service
    participant DB as Order database
    participant R as Relay
    participant K as Kafka
    participant L as Loyalty
    S->>DB: order 812 + evt_9f2c
    Note over S: a crash now is harmless
    R->>DB: read unsent events
    R->>K: publish evt_9f2c
    Note over R: crash before marking as sent
    R->>K: publish evt_9f2c again
    K->>L: evt_9f2c
    Note over L: store ID, add 5 points
    K->>L: evt_9f2c again
    Note over L: ID known, skip
    L->>K: commit the offset
```

*Reading the diagram:* there is no "exactly once" anywhere. The outbox turns "maybe lost" into "maybe twice", and the consumer turns "maybe twice" into "one effect". A correct asynchronous pipeline needs both.

## Common mistakes

- **Claiming exactly-once delivery.** Say "at-least-once delivery with idempotent consumers", and name the key and the unique constraint that make it true.
- **Committing the offset before the work is done.** Auto-commit commits the records of earlier polls in the background (every 5 s by default). If your code hands records to other threads, the offset can be committed before the work is finished, and a crash loses it. Commit yourself, after processing.
- **Publishing after the commit and hoping.** It works in every test and loses events on the first bad deployment. Use an outbox.
- **"Kafka keeps the order."** Only within a partition. Name the key.
- **Watching only the length of the queue.** 10,000 messages are 2 seconds of work at 5,000/s and 14 hours at 0.2/s. Alert on the **age of the oldest message**.
- **A dead-letter queue that nobody reads.** Alert when it is not empty, and practise the replay.
- **Putting big files into messages.** Brokers limit the message size (Kafka about 1 MB per batch by default, SQS 1 MiB as of December 2026). Store the photo in object storage and send its address.
- **Changing the event format carelessly.** Old events sit in the log, and old consumers are running. Add optional fields; never rename or reuse them.

## Interview corner

**Q1. When would you use a task queue, and when a log like Kafka?**

<details><summary>Answer</summary>

A task queue when each message is a job for exactly one worker and needs its own retry and delay (rendering, e-mails). A log when several independent consumers need the same facts, when order per key matters, or when I want to replay history. The log costs me the limit of one consumer per partition and group, awkward retries of single messages, and more operational work. For a few hundred jobs per second I'd first consider a jobs table in the existing database.
</details>

**Q2. Kafka advertises exactly-once semantics. Does that mean my payment consumer can't charge twice?**

<details><summary>Answer</summary>

No. Kafka's guarantee covers reading from Kafka, processing and writing back to Kafka, with the offsets committed in the same transaction and consumers that read only committed data. A call to a payment provider is outside that transaction: if the consumer crashes after the charge and before the offset commit, the message comes again. I send an idempotency key derived from the payment's own ID to the provider, and record the result under a unique key in my database.
</details>

**Q3. How do you guarantee that an event is published if and only if the order was saved?**

<details><summary>Answer</summary>

With a transactional outbox: insert the order and an outbox row in one database transaction, and let a relay (a poller, or change data capture on the database log) publish the row. If the transaction rolls back, there is no event. If the broker is down, the row waits. The relay can publish a row twice, so consumers must deduplicate by event ID. Publishing directly after the commit can lose the event, and publishing before it can announce an order that never existed.
</details>

**Q4. Consumer lag grows every evening. What do you do?**

<details><summary>Answer</summary>

First: how old is the oldest message, compared with what the business needs? If it recovers at night, it may just be load levelling. If not, find the bottleneck. If the consumer's CPU is busy, add consumers up to the number of partitions. If it waits for a database or an API, batch the writes or speed up that dependency, because more consumers would only add pressure. Also check for a hot partition and for a poison message that is being retried.
</details>

**Q5. One message always crashes the consumer. What happens, and what should happen?**

<details><summary>Answer</summary>

In a partition, the consumer restarts, reads the same offset and crashes again, so everything behind it waits. It should catch the error, retry only transient ones, then write the message with the error text to a dead-letter topic and commit the offset. The dead-letter topic has an alert, an owner and a replay tool. If order per key matters, I also decide whether later events of that key may overtake.
</details>

**Q6. A user updates a profile, but the search page still shows the old name for a few seconds. Bug?**

<details><summary>Answer</summary>

It is the expected effect of updating the search index asynchronously: eventual consistency. I'd make sure the delay has a stated limit and an alert. For the user's own view I can hide it by showing the profile from the database. Making the index update part of the request would couple every profile change to the availability of the search system.
</details>

## Exercises

### Exercise 1 — backlog (easy)

A thumbnail service has 25 workers, each needing 0.5 s per image. Normally 30 images per second arrive. A marketing campaign brings 80 per second for 45 minutes. (a) What is the capacity? (b) How large is the backlog at the end of the campaign, and how long does a new image wait then? (c) How long until the backlog is gone? (d) How many workers would keep up with the campaign?

<details><summary>Solution</summary>

- (a) 25 ÷ 0.5 s = **50 images/s**.
- (b) (80 − 50) × 2,700 s = **81,000 images**; the wait is 81,000 ÷ 50 = 1,620 s = **27 minutes**.
- (c) Afterwards the backlog shrinks by 50 − 30 = 20/s: 81,000 ÷ 20 = 4,050 s ≈ **68 minutes**.
- (d) 80 × 0.5 = **40 workers**, with no reserve. If 27 minutes are acceptable, no extra worker is needed. If users are looking at an empty preview, scale out on the age of the oldest message.
</details>

### Exercise 2 — which guarantee do you have? (medium)

For each consumer, say what a crash at the worst moment does, and whether you would change it. (a) It receives a message from SQS, deletes it, then writes to the database. (b) It reads from Kafka, sends an SMS through a provider, then commits the offset. (c) It reads page views from Kafka, adds them to a counter in PostgreSQL and stores the partition's offset **in the same PostgreSQL transaction**; at start it reads the offset from PostgreSQL.

<details><summary>Solution</summary>

- **(a) At most once.** A crash after the delete loses the message. Write first, then delete, and make the write idempotent.
- **(b) At least once.** A crash after sending repeats the SMS. Pass the event ID as an idempotency key if the provider accepts one. Otherwise accept the rare second SMS, and make the gap small by storing "sent" immediately afterwards.
- **(c) An exactly-once *effect*.** The counter and the position change together or not at all; after a crash the consumer continues at the position that matches the counter. The Kafka documentation describes this approach for external systems. One condition remains: when a partition moves to another consumer, the old one may still be writing, so update the offset with a check (`WHERE next_offset = expected`) and roll back if it doesn't match.
</details>

### Exercise 3 — choose the key (medium)

A car-sharing company has these events: `car_unlocked`, `trip_started`, `position` (every 5 s), `trip_ended`, `car_locked`. Consumers: billing (needs start and end of a trip in order), a live map (needs the latest position of each car), and city statistics (positions per district and hour). There are 20,000 cars. Compare the keys `car_id`, `city` and "no key".

<details><summary>Solution</summary>

- **`car_id`:** all events of a car stay in order, and 20,000 keys spread evenly over, say, 24 partitions. **Choose this one.**
- **`city`:** the largest city makes a hot partition, and a car that crosses a border changes its key in the middle of a trip.
- **No key:** the best distribution, but `trip_ended` may be processed before `trip_started`.
- Extra: `position` events are up to 20,000 ÷ 5 = 4,000 per second. Put them into their own topic, so that they don't delay billing.
</details>

### Exercise 4 — find the holes (hard)

A team describes its design: "The order service saves the order, then sends `order.paid` to a queue. The loyalty worker checks in Redis whether the order ID was seen; if not, it stores the ID in Redis and adds the points in PostgreSQL. If anything fails, the message goes back to the queue." Find at least four problems and repair the design.

<details><summary>Solution</summary>

1. **Dual write in the order service.** A crash after saving means no event and no points. → Outbox in the order database.
2. **The marker and the effect live in two systems.** A crash after writing to Redis and before PostgreSQL means that the retry sees "already seen" and the points are lost. In the reverse order they could be added twice. → Insert the event ID, or `UNIQUE (order_id, reason)`, in the same PostgreSQL transaction as the points.
3. **Check, then set.** Two workers that receive the same message at once can both find "not seen". → A unique constraint decides, not an earlier read.
4. **Endless retries.** A broken message returns forever and uses up capacity. → A limit of attempts, growing pauses, a dead-letter queue with an alert.
5. **The order ID as the only key.** A later event about the same order, such as a refund that takes points back, would be thrown away as "seen". → Use the event ID, or the order ID plus the reason.
</details>

## Recap

- Keep in the request what you promise in the response. Move the rest behind a queue: shorter responses, isolation, levelled peaks.
- Task queue = one worker per job. Publish/subscribe = a copy for everyone. Log = stored history with one position per reader.
- In Kafka, partitions limit the parallelism and define the order; the key decides who shares a partition.
- Between "process" and "confirm" there is always a gap. At-least-once plus an **idempotent consumer** gives one effect; the marker must be stored together with the effect.
- Wait ≈ backlog ÷ processing rate. A queue levels peaks but never cures a permanent overload.
- Retry transient errors with pauses; park permanent ones in a dead-letter queue that someone owns.
- An outbox closes the gap between the database and the broker. It also delivers at least once.

## Go deeper

- [Apache Kafka documentation — design](https://kafka.apache.org/documentation/#design) — the authors' own explanation of the log, consumer positions, delivery semantics and replication.
- [Pattern: Transactional outbox (microservices.io)](https://microservices.io/patterns/data/transactional-outbox.html) — context, solution and drawbacks, with links to the two kinds of relay.
- [Avoiding insurmountable queue backlogs (Amazon Builders' Library)](https://aws.amazon.com/builders-library/avoiding-insurmountable-queue-backlogs/) — what goes wrong when a queue fills up, and how Amazon separates, drops and prioritises work.
- [Kafka: a Distributed Messaging System for Log Processing (2011)](https://www.microsoft.com/en-us/research/wp-content/uploads/2017/09/Kafka.pdf) — the original paper: why a simple log with consumer-side positions is fast.
- [Debezium — outbox event router](https://debezium.io/documentation/reference/stable/transformations/outbox-event-router.html) — a concrete outbox table and the configuration that publishes it.

**Next:** [lesson 10 — API design](10_api_design.md).
