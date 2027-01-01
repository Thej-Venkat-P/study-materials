# Batch and stream processing — computing over piles of data, and over data that never stops

**10 · System design › Fundamentals · Lesson 16** · ~85 min · Level: Stretch · Prerequisites: [lesson 15 — Storage and data platforms](15_storage_and_data_platforms.md), [lesson 09 — Message queues and streaming](09_message_queues_and_streaming.md) (the log, partitions, consumers) · updated: 2026-12-26

> **Assignment:** [SD-16 · A live readership dashboard for a news site](../03-assignments/SD-16_batch_and_stream_processing.md).

## What you'll learn

- Trace **MapReduce** on a small example, and explain how it survives broken machines.
- Read a **Spark** job as a graph of stages, and find the expensive part: the **shuffle**.
- Separate **event time** from **processing time**, and show how mixing them gives wrong numbers.
- Choose a **window**, and follow a **watermark** step by step.
- Decide what happens to **late data**.
- Explain **state, checkpoints** and what "exactly once" really promises.
- Compare **lambda** and **kappa**, and decide between batch and stream for a given problem.

## Big picture

There are two ways to do the dishes. You can let them pile up and wash everything in the evening: efficient, one bowl of water, but at four o'clock there is no clean cup. Or you wash each cup right after use: always clean cups, but you walk to the sink forty times, and you never finish.

- **Batch processing** works on a *finished* pile: "all rides of yesterday". The input has an end, so the result can be complete and correct.
- **Stream processing** works on data that keeps arriving: "all rides, as they happen". The input has no end, so you must decide *when* to give an answer, although something may still be missing.

| | Batch | Stream |
|---|---|---|
| Input | bounded (a finished set) | unbounded |
| Answer after | minutes to hours | milliseconds to seconds |
| Runs | from time to time | always |
| After an error | run it again | restore the state, replay the events |
| Hard part | moving large amounts of data | time, order, state |

**Running example.** *VeloCity* rents out bikes in a large city.

| Assumption | Value |
|---|---|
| Rides | 500,000 per day, 15 minutes on average, 2,000 stations |
| Position signals | every 10 seconds during a ride: 90 per ride, 45 million per day |
| Rate | 450 signals per second on average, 1,350 at peak (3 × average) |
| Volume | 200 bytes per signal: 9 GB per day, **3.3 TB per year** |

Two questions lead through the lesson. *How many minutes were ridden from each station last year?* This is a batch question. *How many rides started in the last five minutes, per district?* The team that redistributes the bikes needs the answer now: a stream question.

## 1. MapReduce: the idea in one example

Reading 3.3 TB from one disk at 500 MB/s takes almost two hours. With 100 machines it takes about a minute, if somebody organises the work. Google published a simple recipe for this in 2004, [MapReduce](https://research.google/pubs/mapreduce-simplified-data-processing-on-large-clusters/). You write two small functions, and the system does the rest.

Six rides lie on three machines. We want the total minutes per start station.

| Phase | Machine 1 | Machine 2 | Machine 3 |
|---|---|---|---|
| **Input** | A 10 min, B 5 min | A 20 min, C 15 min | B 25 min, A 5 min |
| **Map**: each ride → (station, minutes) | (A,10) (B,5) | (A,20) (C,15) | (B,25) (A,5) |
| **Shuffle**: same key → same machine | A: 10, 20, 5 | B: 5, 25 | C: 15 |
| **Reduce**: list → one result | A = **35** | B = **30** | C = **15** |

```mermaid
flowchart TD
    I1["Part 1"] --> M1["Map"]
    I2["Part 2"] --> M2["Map"]
    I3["Part 3"] --> M3["Map"]
    M1 -- "B, 5" --> R2["Reduce, key B"]
    M1 -- "A, 10" --> R1["Reduce, key A"]
    M3 -- "B, 25" --> R2
    M3 -- "A, 5" --> R1
    M2 -- "A, 20" --> R1
    M2 -- "C, 15" --> R3["Reduce, key C"]
```

**Map** looks at one record at a time, so it runs anywhere, best on the machine that already has the data. **Reduce** sees all values of one key. Between them is the **shuffle**: every mapper sends data to every reducer over the network. It is the only step in which machines must talk to each other, and nearly always the slowest.

Three ideas from the paper live on in every later system:
- **Failure is normal.** Input parts and the map function don't change, so if a machine dies, its tasks simply run again somewhere else.
- **Stragglers.** One slow machine delays the whole job. Near the end the system starts *backup copies* of the last tasks and takes whichever finishes first. In the paper, a sort took 44 % longer without them. (This is the hedged request of [lesson 13](13_observability.md) again.)
- **Combine early.** Machine 1 could add up its own values per station before sending. For sums and counts this shrinks the shuffle enormously.

## 2. Spark: a graph of steps instead of two

Real questions need more than one map and one reduce. A chain of MapReduce jobs writes everything to disk between two jobs. **Apache Spark** lets you describe the complete calculation, and plans it as one graph (a **DAG**, directed acyclic graph).

```python
result = (
    rides.where("day >= '2026-01-01'")          # look at one row at a time
         .join(stations, "station_id")          # small table, 2,000 rows
         .groupBy("district", "month")          # needs all rows of a key
         .agg({"minutes": "sum"})
)
result.write.parquet("minutes_per_district")    # only now does Spark start
```

The first lines compute nothing. Spark is **lazy**: it collects the steps, optimises the complete plan (reads only the needed columns, filters first), and starts with the last line.

```mermaid
flowchart LR
    subgraph s1["Stage 1, on every part separately"]
        A["Read rides"] --> B["Filter"] --> C["Join with stations<br/>copied to all machines"] --> D["Partial sums"]
    end
    subgraph s2["Stage 2"]
        E["Final sums per<br/>district and month"] --> F["Write files"]
    end
    D -- shuffle --> E
```

- A **narrow** step (filter, map) needs only its own part of the data. Spark runs narrow steps together, without moving anything.
- A **wide** step (group by, join, sort) needs rows from other parts. It causes a shuffle, and a shuffle cuts the job into **stages**.

**So reading a Spark job means counting its shuffles.** What does one cost? Suppose we group the 3.3 TB of raw signals by bike, on 10 machines with a 10 Gbit/s network (1.25 GB/s). Each machine sends about 330 GB: more than **4 minutes** for the network alone, plus writing to disk and sorting. Four remedies, in the order in which you should try them:

| Remedy | Effect at VeloCity |
|---|---|
| **Less data**: fewer columns, filter first | bike and time instead of 20 columns |
| **Partial sums** before the shuffle | at most 16 districts × 12 months = 192 rows per task instead of millions |
| **Broadcast join**: copy the small table to all machines | the join with 2,000 stations needs no shuffle at all |
| **Fight skew**: split a key that is much bigger than the others | the main station has 20 % of all rides, and its task runs while the others wait |

Recent Spark versions do much of this automatically: small tables (10 MB by default) are broadcast, and skewed parts are split while the job runs ([adaptive query execution](https://spark.apache.org/docs/latest/sql-performance-tuning.html)). You still need to recognise the problem in the job's timeline: 199 tasks finished in 10 seconds, one runs for 20 minutes.

**When is Spark wrong?** When the data fits on one machine. The 182 million ride records of a year are 18 GB, a size that DuckDB or a warehouse handles in seconds. Distributing costs time, too.

## 3. Streams: the question that never ends

A stream processor reads events from a durable log (such as Kafka, [lesson 09](09_message_queues_and_streaming.md)), keeps **state**, and writes results:

```mermaid
flowchart LR
    B["Bikes and app"] --> K[("Log<br/>partitioned by district")]
    K --> P1["Worker 1 with its state<br/>districts 1 to 8"]
    K --> P2["Worker 2 with its state<br/>districts 9 to 16"]
    P1 --> O[("Results")]
    P2 --> O
    O --> U["Redistribution team"]
```

Events with the same key go to the same worker, so each worker can count its districts alone. This is the shuffle again, only running all the time.

There are two styles. **One event at a time** (Flink, Kafka Streams) reacts within milliseconds. **Micro-batches** (the classic mode of Spark Structured Streaming) collect events for a second or so and run a small batch job. That is simple and efficient, and fast enough for most dashboards.

## 4. Event time and processing time

Every event has two times:
- **Event time:** when it happened, written by the device. "Ride started at 08:03."
- **Processing time:** when your system sees it.

Normally they differ by a second. But a customer starts a ride in an underground station without a network. The bike stores the event and delivers it 9 minutes later:

| Ride | Event time | Arrives | Window 08:00–08:05 by processing time | …by event time |
|---|---|---|---|---|
| 1 | 08:01 | 08:01 | counted | counted |
| 2 | 08:03 | 08:12 | **missing**, counted at 08:10–08:15 | counted |
| 3 | 08:04 | 08:04 | counted | counted |

With processing time the result depends on the network, and it is not repeatable. Suppose your job is down from 08:00 to 09:00 and then catches up: by processing time, all rides of that hour appear "at 09:00", as one huge peak that never happened. With event time, the replay gives the same result as the first run.

**Rule:** use event time for everything that says something about the world. Use processing time only for questions about your own system ("events per second right now") or when nobody will miss late data. And distrust device clocks: store the arrival time too, and refuse events from the future.

## 5. Windows

"Count all rides" never ends on a stream. So you cut the time into **windows**:

| Window | Example | Good for | Note |
|---|---|---|---|
| **Tumbling**: fixed, no overlap | rides per 5 minutes: 08:00–08:05, 08:05–08:10 | reports, charts | each event is in exactly one window |
| **Sliding** (hopping): fixed, overlapping | the last 10 minutes, updated every minute | alarms, moving averages | each event is in 10 windows: 10 times the state |
| **Session**: ends after a pause | one customer's activity until 30 minutes of silence | user behaviour | the length is unknown in advance, and windows can merge |

Two names cause confusion: Flink calls the overlapping window *sliding*, Kafka Streams calls it *hopping* and uses "sliding" for something slightly different.

## 6. Watermarks and late data

Now the core problem. It is 08:06, and the window 08:00–08:05 should be reported. Are all events here? You can never be sure. A **watermark** is the system's estimate, travelling with the data: *"I believe that all events up to time t have arrived."*

The usual rule: watermark = largest event time seen so far − allowed delay. The delay is your decision. Let's take 2 minutes and follow seven events in the order in which they **arrive**:

| Arrives | Event time | Watermark after it | What happens |
|---|---|---|---|
| 1st | 08:01 | 07:59 | window 08:00 counts 1 |
| 2nd | 08:03 | 08:01 | counts 2 |
| 3rd | 08:02 | 08:01 | out of order, no problem: counts 3 |
| 4th | 08:06 | 08:04 | belongs to window 08:05; window 08:00 stays open |
| 5th | 08:04 | 08:04 | still in time: counts **4** |
| 6th | 08:08 | **08:06** | the watermark has passed 08:05 → window 08:00 is reported: **4** |
| 7th | 08:03 | 08:06 | **late**: its window is already reported |

What do you do with the seventh event?

| Policy | How | Good when |
|---|---|---|
| **Drop** it, and count the drops | the default in most systems | dashboards |
| **Correct** the result | keep the window's state for longer ("allowed lateness") and send an update: 5 | the receiver can replace a value |
| **Set it aside** | a separate output for late events, added later by a batch job | billing, reports |

**How long should the delay be?** This is the central trade-off of streaming. A long delay gives complete but late results and needs more state. A short one gives fast but incomplete results. Measure it: if 99.5 % of the events arrive within 2 minutes, then 2 minutes cost you 0.5 %. And you can have both: report early ("provisional") and correct later ("final"). [Case study 19](../02-case-studies/19_ad_clicks_and_top_k.md) does exactly this with clicks that cost money, including a daily recount.

**The silent partition.** The watermark of a worker is the *smallest* of all its inputs. If one partition is silent, because a district sleeps at night, its watermark stands still, and *no* window closes. Everything looks healthy, but no results come out. Systems offer a setting that ignores idle inputs. Alert on the watermark's delay.

## 7. State, checkpoints and "exactly once"

The counts of open windows, the 5,200 rides now on the road, the event IDs seen for removing duplicates: all this is **state**. It lives inside the workers, in memory or on their local disk, because a network call per event would be too slow. So what if a worker dies?

**Checkpoints.** Every minute, say, the system saves a consistent snapshot of *all* state **together with the positions in the input log**. Flink does it without stopping: markers flow through the stream with the events, and each worker saves its state when the marker passes.

```mermaid
sequenceDiagram
    participant K as Log
    participant W as Worker
    participant C as Checkpoint store
    participant R as Result table
    K->>W: events 1 to 1000
    W->>C: save state and position 1000
    K->>W: events 1001 to 1400
    W->>R: results so far
    Note over W: crash
    C-->>W: new worker loads state, position 1000
    K->>W: events 1001 to 1400 again
    W->>R: same results again, overwrite
```

After a crash VeloCity's job repeats at most one minute: 60 × 450 = 27,000 events, a matter of seconds.

**"Exactly once"** is a famous and misleading term. Events 1001 to 1400 were *processed* twice. The [Flink documentation](https://nightlies.apache.org/flink/flink-docs-stable/docs/learn-flink/fault_tolerance/) says it precisely: every event *affects the state* exactly once. The world outside is not included. If the worker sends an e-mail per event, 400 e-mails go out twice. For correct results from end to end you need a source that can be replayed, plus one of these at the output:
- **idempotent writes:** "set the count of window 08:00 in district 5 to 4", not "add 1";
- **transactions:** results become visible only together with the checkpoint, so they appear later, by up to one interval.

**State must have an end.** To remove duplicates you would remember each event ID: 45 million per day × 50 bytes = 2.3 GB per day, for ever. Give each entry an expiry time. State that grows without limit is the most common reason why a streaming job dies after three weeks.

## 8. Lambda and kappa

Streaming is fast, batch is complete. How do you get both?

```mermaid
flowchart LR
    subgraph kap["Kappa: one path"]
        K1[("Log, kept long")] --> K2["Stream job, version 1"] --> K4["Results"]
        K1 -. replay from the start .-> K3["Stream job, version 2"] -.-> K4
    end
    subgraph lam["Lambda: two paths"]
        L1[("Events")] --> L2["Batch job, nightly"] --> L4["Combine when reading"]
        L1 --> L3["Stream job, now"] --> L4
    end
```

- **Lambda** goes back to a [2011 article by Nathan Marz](http://nathanmarz.com/blog/how-to-beat-the-cap-theorem.html). The stream gives a quick approximate result, and the batch job replaces it at night by the exact one. Robust, but you write the same logic **twice**, in two systems, and the results never match completely.
- **Kappa** was proposed by Jay Kreps, one of the creators of Kafka, in 2014. There is only the stream job. If the logic changes, start a second version that reads the log from the beginning, compare, then switch over. One code base, but the log must keep everything (or the lakehouse table does), and replaying a year takes capacity.

Today the gap is smaller. Spark and Flink run the *same* code on a finished table and on a stream, and open table formats ([lesson 15](15_storage_and_data_platforms.md)) can be read as both. A practical compromise: **one definition of the logic**, a stream for the provisional number, and a daily run of the same code that corrects the last few days.

## 9. Batch or stream? And with which tool?

**Ask what somebody will do with the answer.** If a person looks at the report each morning, streaming only makes it more expensive. A stream runs day and night, needs people who are on call, and is harder to test. Good reasons for streaming: an *action* within seconds or minutes (fraud, alarms, moving bikes), or results that belong into the product itself (arrival times).

| Needed freshness | Take |
|---|---|
| A day or an hour | batch: a scheduled SQL job |
| 1 to 15 minutes | small batches, run often |
| Seconds | streaming: Spark micro-batches, Flink, Kafka Streams |
| Milliseconds, with state | Flink or Kafka Streams |

| | **Spark** | **Flink** | **Kafka Streams** |
|---|---|---|---|
| What is it | a cluster engine for batch, SQL, ML and streams | a cluster engine built for streams | a **library** inside your own Java service |
| Strong at | large batch jobs; one tool for all | large state, event time, low latency | small to medium jobs from Kafka to Kafka |
| Price | latency of micro-batches | one more cluster to run | only Kafka as source and target |

State of things as of December 2026: Spark 4.3 and Flink 2.4 are the newest versions. Since Spark 4.1 a *real-time mode* aims at millisecond latency; [since 4.3 it covers a first set of queries with state](https://spark.apache.org/docs/latest/streaming/real-time-mode.html).

## Visualize it

The life of one window, from its first event until its state is deleted. The three words in capitals are its states:

```mermaid
flowchart TD
    A(["First event of the window"]) --> C["COLLECTING<br/>count each event"]
    C -- "watermark passes the end" --> R["REPORTED<br/>result is sent, state is kept"]
    R -- "late event" --> U["Send a correction"]
    U --> R
    R -- "allowed lateness is over" --> D["DELETED<br/>state is gone"]
    D -- "even later event" --> L["Separate late output"]
```

**Reading the diagram:** the window doesn't close when the *clock* shows 08:05 but when the *watermark* passes 08:05. Between REPORTED and DELETED the state is still there and costs memory. If the watermark stands still, the window stays in COLLECTING for ever: this is the silent partition of section 6.

## Common mistakes

- **Using arrival time for facts about the world.** After an outage, all charts show a peak that never existed.
- **Streaming because it sounds modern.** Ask who acts on the result within a minute.
- **Trusting "exactly once" for e-mails and payments.** It covers the state inside the engine. Outside you need idempotent operations.
- **Throwing late events away silently.** Count them. A rising number is the first sign of a broken device version.
- **State without expiry.** It grows until the job dies.
- **Ignoring skew.** One hot key makes one worker slow, and adding more workers doesn't help. Count partial sums first.
- **Not planning the catch-up.** If a job can process only slightly more than the normal rate, an hour of outage takes a day to work off.
- **Shuffling before filtering.** Reduce rows and columns first, then group.

## Interview corner

**Q1. What is a shuffle, and how do you make a slow Spark job faster?**

<details><summary>Answer</summary>

A shuffle moves rows between machines, so that all rows with the same key meet. It costs disk, serialisation and network. I look at the stages: which shuffle is large, and is one task much longer than the others? Then: filter earlier and read fewer columns, aggregate before the shuffle, broadcast small tables, and split skewed keys. Only after that do I add machines.
</details>

**Q2. Explain watermarks to somebody who has never heard of them.**

<details><summary>Answer</summary>

Events arrive late and out of order, but at some point I have to publish the count for 08:00 to 08:05. The watermark is the system's statement "I think I have seen everything up to time t". Usually it is the newest event time minus a tolerance, for example two minutes. When it passes 08:05 the window is reported. A larger tolerance gives more complete but later results. It is an estimate, so I also define what happens to events that come even later.
</details>

**Q3. Does "exactly once" mean that no event is processed twice?**

<details><summary>Answer</summary>

No. After a failure events since the last checkpoint are read and processed again. What is guaranteed is the *effect*: state and input position are restored together, so each event counts once in the state. For the output to be correct too, the target must accept repeated writes (overwrite by key) or take part in a transaction with the checkpoint. An e-mail can do neither.
</details>

**Q4. Lambda or kappa?**

<details><summary>Answer</summary>

I start with one code path. If the logic can run on a stream and the events are kept in a log or a table, kappa is simpler: to correct an error, replay. I add a batch path if the exact calculation is really different, for example a model over the complete history, or if replaying is too expensive. Often it is one SQL definition that runs as a stream for the provisional number and daily for the final one.
</details>

**Q5. Your streaming job was down for an hour. What happens when it comes back?**

<details><summary>Answer</summary>

It loads the last checkpoint and reads the log from the stored position, so nothing is lost if the log keeps data long enough. Event time makes the results the same as without the outage. The question is how long it takes to catch up: backlog ÷ (capacity − input rate). I would also check that the downstream database survives the burst, and show "data as of" on the dashboard. If old results are worthless, I skip to the newest data and fill the gap with a batch job.
</details>

## Exercises

### Exercise 1 — batch or stream? (easy)

Choose and justify: (a) monthly invoices for business customers; (b) blocking a stolen bike that leaves the city; (c) a map in the app with free bikes per station; (d) training a demand model on two years of rides.

<details><summary>Solution</summary>

- (a) **Batch.** There is a clear end (the month), and correctness matters more than speed.
- (b) **Stream.** An action within seconds, per event, with state (reported as stolen).
- (c) **Stream or very small batches.** 30 to 60 seconds old is fine. The simplest solution may be a counter per station that changes with each ride, without any stream engine.
- (d) **Batch.** Large, finished, repeated rarely.
</details>

### Exercise 2 — follow the watermark (medium)

Tumbling windows of 10 minutes, watermark = largest event time − 3 minutes, late events are dropped. Events arrive in this order (event times): 09:02, 09:07, 09:11, 09:05, 09:14, 09:09, 09:12. Which count is reported for the window 09:00–09:10, after which event, and which event is lost?

<details><summary>Solution</summary>

| Event | Watermark | Window 09:00–09:10 |
|---|---|---|
| 09:02 | 08:59 | 1 |
| 09:07 | 09:04 | 2 |
| 09:11 | 09:08 | 2 (belongs to the next window) |
| 09:05 | 09:08 | 3 |
| 09:14 | **09:11** | reported: **3** |
| 09:09 | 09:11 | late, **dropped** |
| 09:12 | 09:11 | belongs to 09:10–09:20, in time |

With a delay of 5 minutes the watermark after 09:14 would be 09:09, and the event 09:09 would have been counted. The report would have come later.
</details>

### Exercise 3 — catch up (medium)

VeloCity's job can process 2,000 events per second. It was down for one hour at the average rate of 450 events per second. How long does it take to catch up? What if the outage was in the peak hour (1,350 per second) and the peak continues?

<details><summary>Solution</summary>

Time = backlog ÷ (capacity − input).
- Average: 3,600 × 450 = 1.62 million events ÷ (2,000 − 450) = 1,045 s, about **17 minutes**.
- Peak: 3,600 × 1,350 = 4.86 million ÷ (2,000 − 1,350) = 7,477 s, more than **2 hours**.

Spare capacity decides, not capacity. If two hours are too long, the job must be able to grow for a while. The log needs enough partitions for that, because a partition can be read by only one worker of a group.
</details>

### Exercise 4 — design "bikes will run out" (hard)

The team wants a warning 15 minutes before a station has no bikes left. Design the pipeline: events, keys, state, window, time, output, and what happens at 08:00 when half of all rides start at 50 stations. Which part would you do in batch?

<details><summary>Solution</summary>

- **Events:** ride started (station, bike, event time), ride ended (station, …). About 1 million per day, 10 per second on average: small.
- **Key:** station. **State** per station: bikes now, plus departures and arrivals in a sliding window of 15 minutes that moves every minute. 2,000 stations × a few hundred bytes: under 1 MB.
- **Rule:** bikes now + expected change in the next 15 minutes ≤ 0 → warning. The simple forecast takes the net change of the last 15 minutes. A better one uses the usual pattern for this weekday and hour.
- **Batch part:** compute that usual pattern each night from a year of rides, and load it into the stream job as a small table.
- **Time:** event time with a short delay (30 seconds). A warning must come early, and a missing ride is no disaster. Correct the number of bikes from the stations' own count every few minutes, because lost events would add up.
- **Output:** one row per station, overwritten (idempotent). Send a warning once, and again only after the station has recovered, otherwise the team gets one per minute.
- **08:00:** 50 busy keys at a few events per second each are harmless. Say so. Skew matters at thousands of events per second.
- **Failure:** checkpoint every minute. After a restart, don't send warnings that are older than 5 minutes.
</details>

## Recap

- Batch works on finished data, streaming on data without an end. Choose by the action that follows, not by fashion.
- MapReduce: map locally, shuffle by key, reduce. The shuffle is the expensive part, in Spark too.
- Use event time for facts. Windows cut the stream, watermarks decide when a window is reported.
- Late data needs a policy: drop, correct, or set aside. And count it.
- Checkpoints save state and input position together. "Exactly once" is about the state; the output must be idempotent or transactional.
- One definition of the logic beats two pipelines that disagree.

## Go deeper

- [MapReduce: Simplified Data Processing on Large Clusters (OSDI '04)](https://research.google/pubs/mapreduce-simplified-data-processing-on-large-clusters/) — short and readable: tasks, failures, stragglers and combiners.
- [The Dataflow Model (VLDB 2015)](https://www.vldb.org/pvldb/vol8/p1792-Akidau.pdf) — the paper behind event-time windows, watermarks and triggers.
- [Apache Flink — Timely stream processing](https://nightlies.apache.org/flink/flink-docs-stable/docs/concepts/time/) — event time and watermarks in parallel streams, with good drawings.
- [Lightweight Asynchronous Snapshots for Distributed Dataflows](https://arxiv.org/abs/1506.08603) — how Flink saves a consistent state without stopping the stream.
- [Spark — RDD programming guide](https://spark.apache.org/docs/latest/rdd-programming-guide.html) — transformations, actions and the shuffle explained by its makers.
- [Microsoft — Big data architectures](https://learn.microsoft.com/en-us/azure/architecture/databases/guide/big-data-architectures) — lambda, kappa and lakehouse side by side.

**Next:** [lesson 17 — Search systems](17_search_systems.md).
