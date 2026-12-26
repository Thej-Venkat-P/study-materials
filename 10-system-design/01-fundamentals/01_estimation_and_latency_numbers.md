# Estimation and latency numbers — from "how many users?" to "how many servers?"

**10 · System design › Fundamentals · Lesson 01** · ~90 min · Level: Core · Prerequisites: [lesson 00 — How to approach system design](00_how_to_approach_system_design.md) · updated: 2026-12-26

> **Companion lab:** [`01_estimation_and_latency_numbers_lab.ipynb`](01_estimation_and_latency_numbers_lab.ipynb) — an estimation calculator, the latency numbers on a logarithmic axis, and an experiment that shows how wrong a rough guess may be.
> **Assignment:** [SD-01 · Size a platform for smart electricity meters](../03-assignments/SD-01_estimation_and_latency_numbers.md).

## What you'll learn

- Calculate with powers of ten and two, and keep bits and bytes apart.
- Recall the **latency numbers** and what one machine can do, as orders of magnitude.
- Turn "10 million users" into **requests per second, storage, bandwidth, memory and servers**.
- Tell **average** from **peak**, and recognise systems where "3 × average" is wrong.
- Check a result by a second route, and say what each number **decides**.

## Big picture

You are planning a party for 40 people and need pizza. You do not call all guests. You think: "three slices each, eight slices per pizza, so 15 pizzas." Perhaps 13 would do, perhaps 17 are needed. But you know that it is neither 2 nor 150. This is a **back-of-the-envelope estimate**: a few rounded numbers, multiplied, that tell you the *size* of the problem.

In system design the size decides the architecture. A service with 5 requests per second and one with 50,000 have different designs, even if their functions are the same. Between 5 and 7 there is no difference. So we want the right **power of ten**, quickly, and we want to know what follows from it:

| The number | It is compared with | It decides |
|---|---|---|
| writes per second at peak | what one database node can write | one database, or a queue or partitioning |
| reads per second at peak | what one database node can read | read copies, a cache |
| storage per year | what fits on one machine | archive, object storage, partitioning |
| outgoing bandwidth | one server's network card, and the bill | a CDN |
| size of the frequently used data | the memory of one machine | one cache node or a cluster |

## 1. Units: the part where most mistakes happen

**Decimal prefixes.** In this course's estimates 1 KB = 1,000 bytes, 1 MB = 10⁶, 1 GB = 10⁹, 1 TB = 10¹², 1 PB = 10¹⁵. Computers count in powers of two, but the two systems are close to each other:

| Power of two | Exact value | Close to | Difference |
|---|---|---|---|
| 2¹⁰ | 1,024 | 10³ (thousand, K) | 2 % |
| 2²⁰ | 1,048,576 | 10⁶ (million, M) | 5 % |
| 2³⁰ | 1.07 × 10⁹ | 10⁹ (billion, G) | 7 % |
| 2⁴⁰ | 1.10 × 10¹² | 10¹² (trillion, T) | 10 % |

The difference disappears in the rounding. One exact value is worth knowing: 2³² ≈ **4.3 billion** is the number of values of a 32-bit integer. A table that may get more rows needs 64-bit ids.

**Seconds.** One day has 86,400 seconds. We round to **10⁵**. The error is about 14 %, far smaller than the error of any guess about users. This gives the most useful shortcut of the lesson:

> **1 million per day ≈ 10 per second.** So 50 million per day ≈ 500 per second.

**Bits and bytes.** Networks are measured in **bits** per second, storage in **bytes**. One byte has 8 bits, so a link with 1 Gbit/s carries **125 MB/s**.

**Sizes of common things,** good enough for estimates:

| Thing | Size | Thing | Size |
|---|---|---|---|
| number, timestamp | 8 bytes | small preview picture | 30 KB |
| unique id (UUID) | 16 bytes | photo in an app | 500 KB – 2 MB |
| short text message | 200 bytes | one minute of music (128 kbit/s) | 1 MB |
| a record as JSON | 1 KB | one minute of HD video (5 Mbit/s) | 40 MB |

**Multiply with prefixes, not with zeros.** K × K = M, K × M = G, M × M = T. For example, 5 million workouts × 1 KB = 5 GB. No zeros to count, no zeros to lose.

## 2. Latency numbers

**Latency** is the time one operation takes. The [networking track](../../02-core-cs/03-networking/10_networking_in_the_cloud.md) has a longer table; for design discussions five numbers are enough. The third column stretches time so that one nanosecond becomes one second:

| Operation | Time | If 1 ns were 1 second |
|---|---|---|
| read from main **memory** | ~100 ns | 1.7 minutes |
| random read from an **SSD** | ~100 µs | 28 hours |
| **round trip inside a data centre** | ~0.5 ms | 6 days |
| seek on a **spinning disk** | ~10 ms | 4 months |
| **round trip between continents** | ~150 ms | almost 5 years |

These are orders of magnitude. A modern SSD can be several times faster, a busy network slower. A [widely copied version of the list](https://gist.github.com/jboner/2841832) names Jeff Dean and Peter Norvig of Google as its sources and is still discussed and updated.

What to conclude from the numbers:

- **Memory is about 1,000 times faster than an SSD.** That is why databases keep recently used data in memory, and why caches work.
- **Another machine is far away.** A round trip costs as much as 5,000 memory reads. One call that fetches 100 items beats 100 calls.
- **Distance cannot be optimised away.** If users in Asia must see a page within 200 ms, a server in Europe allows *one* round trip, and opening a secure connection already needs more. So data or connections must move closer to the users.
- **A spinning disk hates jumping.** At 10 ms per seek it manages about 100 random reads per second. It is still fine for reading large files from start to end.

### A latency budget

A request is a sum of such numbers. Suppose the feed page of a fitness app may take 200 ms:

```mermaid
sequenceDiagram
    participant P as Phone, same country
    participant A as App server
    participant C as Cache
    participant D as Database
    P->>A: GET /feed
    A->>C: get 10 workouts in one call
    C-->>A: 8 found (0.5 ms)
    A->>D: read the 2 missing ones
    D-->>A: 2 rows (0.5 ms network + 1 ms reading)
    Note over A: build the answer, 5 ms
    A-->>P: page data
    Note over P,A: phone and back, 40 ms
```

*Reading the diagram:* the servers need 0.5 + 1.5 + 5 = 7 ms, the network to the phone 40 ms (an assumption for a mobile connection). The total is **47 ms**, and most of it is distance. Now place the database on another continent: the total rises to about 197 ms because of one single arrow. A second call to it would break the budget.

The method: list the steps that happen **one after the other** and add them up. Of steps that run in parallel, count only the slowest.

## 3. What one machine can do

This course uses the following values everywhere:

| Machine | Rule of thumb | What limits it |
|---|---|---|
| **app server**, ordinary business logic | ~1,000 requests/s | CPU, waiting for other systems |
| **relational database**, simple reads by index | ~10,000 reads/s | CPU, and the SSD if the data does not fit in memory |
| **relational database**, writes | a few thousand writes/s | every commit must be safe on disk; indexes must be updated |
| **Redis** or a similar in-memory store | ~100,000 simple operations/s | mostly one CPU core, and the network |
| **network card** | 10 Gbit/s = 1.25 GB/s or more | — |

Real values differ by up to a factor of 10 in both directions, depending on hardware, query and row size. Present them as what they are: "I'll assume about a thousand requests per second per server; we would measure that." What counts is that you compare the load with *something*.

**Do not plan for 100 %.** When a server is almost fully busy, new requests have to wait in line. In the simplest model of a queue, the average response time is *service time ÷ (1 − utilisation)*:

| Utilisation | 50 % | 60 % | 80 % | 90 % | 95 % |
|---|---|---|---|---|---|
| Response time compared with an idle server | 2 × | 2.5 × | 5 × | 10 × | 20 × |

Real servers with many cores behave better than this model, but the shape is the same: flat at first, then a wall. So size for about **60 % utilisation at peak**, and add a spare machine for the day one of them fails.

## 4. The recipe, worked once

The running example is a **fitness app**. Users record workouts (a GPS track, sometimes with a photo) and scroll through a feed of their friends' workouts.

```mermaid
flowchart TD
    U["Active users per day"] --> N["Actions per day<br/>users × actions each"]
    N -->|"÷ 100,000 s"| A["Average per second"]
    A -->|"× 3"| K["Peak per second"]
    K -->|"÷ 600 per server"| S["App servers"]
    K -->|"compare with one node"| DB["Database, cache"]
    N -->|"× bytes stored"| G["Storage per day"]
    G -->|"× 365 × copies"| Y["Storage per year"]
    K -->|"× bytes sent × 8"| B["Bandwidth at peak"]
    G -->|"recent, often used part"| M["Memory for a cache"]
```

*Reading the diagram:* everything starts from actions per day. Dividing by time leads to machines, multiplying by size leads to disks. Bandwidth needs both.

**Step 1 — assumptions.** Write them down and say them aloud.

- 10 million **daily active users** (DAU: people who use the app on a given day, not everybody who ever registered).
- Each records 0.5 workouts a day and opens the feed 5 times. One feed page shows 10 workouts.
- One workout: summary 1 KB; GPS track 60 KB (one hour, one point per second, 16 bytes per point); map preview 30 KB; a photo of 500 KB for every second workout, so 250 KB on average. Together 341 KB.

**Step 2 — requests per second** (often called **QPS**, queries per second).

- Workouts: 10 M × 0.5 = 5 M per day → 50 per second → **150/s at peak**.
- Feed pages: 10 M × 5 = 50 M per day → 500 per second → **1,500/s at peak**.
- Each page needs 10 workouts: **15,000 lookups/s at peak**.

*Decision:* one relational database handles 150 writes per second without effort. But 15,000 lookups per second are more than the 10,000 of one node. We need a cache or read copies.

**Step 3 — storage.**

- 5 M × 341 KB ≈ **1.7 TB per day** ≈ **620 TB per year**, and about 1.9 PB per year in three copies.
- The summaries alone: 5 M × 1 KB = 5 GB per day ≈ 1.8 TB per year.

*Decision:* two kinds of data, two kinds of storage. The small structured part goes into the database. Tracks, previews and photos go to **object storage**, a service that keeps files under a key at low cost. The photos are 73 % of all bytes, so "can we make them smaller?" is worth more than any database tuning.

**Step 4 — bandwidth.**

- One feed page: 10 × 1 KB of data and 10 × 30 KB of previews = 310 KB.
- 1,500 pages/s × 310 KB = 465 MB/s. Times 8: about **3.7 Gbit/s** at peak. Pictures are 97 % of it.

*Decision:* pictures come from a **CDN** (servers near the users that keep copies of files). If it answers 95 % of the picture requests, our own systems send 0.12 Gbit/s of data plus 5 % of 3.6 Gbit/s, together 0.3 Gbit/s.

**Step 5 — memory.** People look at recent workouts. The summaries of the last 7 days: 5 M × 7 × 1 KB = **35 GB**, with the store's own overhead perhaps 50 GB.

*Decision:* this fits into the memory of one large machine, and 15,000 lookups per second are far below the 100,000 it can do. One cache node with a second copy is enough. [Lesson 04](04_caching.md) shows how to estimate the hit ratio.

**Step 6 — servers.** 1,650 requests/s at peak ÷ (1,000 × 60 %) = 2.75 → 3 servers, plus 1 spare = **4 app servers**.

How many requests are in progress at the same time? **Little's law** answers this: *number in the system = arrival rate × time each one stays*. With 1,650 requests/s and 0.1 s each, about **165** are open at any moment. This tells you how many threads or database connections you need. It holds for everything that arrives and leaves, even for visitors in a museum.

## 5. Average and peak

Machines must survive the busiest moment, not the average one. The usual rule is **peak = 3 × average**. It can be explained: the evening has a bit more than twice the average load, the busiest weekday adds perhaps 25 %, and short bursts another 10 %. The product is about 3. Use the rule by default, and check whether your system is an exception:

| Situation | Better assumption |
|---|---|
| private use, users in one country | 3 × average |
| an office tool in one time zone | 5–10 × average (8 working hours, rush at the full hour) |
| users all over the world | 1.5–2 × average |
| **everybody at the same moment** (ticket sale, exam results, push message) | compute the burst: users ÷ seconds |
| machines that report on a schedule | flat *if* the times are spread, a huge spike at :00 if not |

The fourth row is dangerous. If 2 million people open the app within one minute after a marathon, that is about 33,000 requests per second, almost 70 times our average of 500. Adding servers automatically comes too late, because new servers need minutes to start. You prepare capacity in advance, or you let people wait in an orderly queue.

## 6. Precision and sanity checks

**Round hard.** 57.87 per second pretends to know something that you do not know. Say "about 50" or "about 60". Carry the units instead of the digits.

**How wrong may it be?** If four guesses are each wrong by up to a factor of 2, the product could be wrong by 16. The lab simulates this: about 80 % of the results are within a factor of 3, because errors in different directions cancel. That is enough to tell one server from ten.

**Which guess matters?** Double each assumption and see what happens to the result. Here users, workouts per user and photo size dominate the storage; the size of the summary is irrelevant. So ask the interviewer about the photos.

**Check by a second route.** Three quick tests:

1. **Per person.** 1.7 TB per day ÷ 10 M users = 170 KB per user and day, about 60 MB per year. Plausible for somebody with a few photos a week.
2. **Against a limit.** Does a number exceed what physics or one machine allows? Then the design must split it, or the number is wrong.
3. **Backwards.** 1,500 pages/s ÷ 3 × 100,000 s = 50 M pages per day ÷ 10 M users = 5 per user. The assumption returns, so no zero was lost.

## Visualize it

The same system with its numbers on the arrows. Draw it like this in an interview: it shows that the numbers and the boxes belong together.

```mermaid
flowchart TD
    P["Phones<br/>10 M active per day"] -->|"1,650 requests/s"| LB["Load balancer"]
    P -->|"pictures, 3.6 Gbit/s"| CDN["CDN"]
    LB --> A["4 app servers"]
    A -->|"15,000 lookups/s"| C[("Cache<br/>35 GB, 7 days")]
    A -->|"150 writes/s, misses"| D[("Database<br/>1.8 TB per year")]
    A -->|"files, 1.7 TB per day"| O[("Object storage<br/>620 TB per year")]
    CDN -->|"5 % misses, 0.2 Gbit/s"| O
```

*Reading the diagram:* all rates are peak values unless a period is given. The heavy streams (pictures, files) avoid the database completely, and the many small lookups end in memory. What remains for the database is tiny. The [lab](01_estimation_and_latency_numbers_lab.ipynb) adds plots: the latency scale, a day with its peak, the effect of each assumption, and the spread of a rough estimate.

## Common mistakes

- **Mixing bits and bytes.** Link speeds are in bits, file sizes in bytes. → Write "Gbit/s" and "GB/s", and divide by 8 when you cross over.
- **Using registered users.** 100 million accounts may mean 10 million active people a day. → Start from daily active users and actions per user.
- **Sizing for the average.** The system is then too small every evening. → Multiply by 3, or compute the burst if everybody can act at once.
- **Forgetting the multipliers.** One feed page causes 10 lookups; one stored byte becomes three copies plus an index. → Follow one action through the system and count.
- **False precision.** "1,736.1 requests per second" costs time and convinces nobody. → One or two digits.
- **Stopping at the number.** The arithmetic feels like progress. → Finish the sentence: "…, so one database is enough."

## Interview corner

**Q1. Why can you use 100,000 seconds for a day?**

<details><summary>Answer</summary>

A day has 86,400 seconds. With 10⁵ the rate comes out about 14 % too low, but the division becomes a shift of the decimal point. The inputs, such as actions per user, are uncertain by a factor of 2 or more, so 14 % does not change any decision. I also multiply by a peak factor and leave free capacity.
</details>

**Q2. An SSD read takes 100 µs and a network round trip 500 µs. Why can a remote cache still be faster than the database?**

<details><summary>Answer</summary>

Because the database is usually reached over the same network, so both pay the round trip. After that, the database parses and plans the query, reads several index and table pages, and may wait for locks or a free connection, while the cache does one lookup in memory. Capacity matters as well: a cache node answers about ten times as many simple requests per second. Compared with one *local* SSD read, a remote cache is indeed slower. That is why very hot data is sometimes also kept inside the app server.
</details>

**Q3. How many app servers do we need for 12,000 requests per second at peak?**

<details><summary>Answer</summary>

I assume 1,000 requests per second per server for ordinary logic and at most 60 % utilisation at peak, so 600 each: 12,000 ÷ 600 = 20 servers. If they stand in three zones and one zone may fail, the other two must carry everything: 10 per zone, 30 in total. The first thing to measure is the 1,000, because everything depends on it.
</details>

**Q4. Estimate the storage for voice messages in a chat app with 50 million daily users.**

<details><summary>Answer</summary>

Assume that every fifth user sends one voice message a day, 20 seconds long, compressed to 16 kbit/s, which is 2 KB per second. That gives 10 million messages × 40 KB = 400 GB per day, about 146 TB per year, and about 440 TB in three copies. So the audio belongs in object storage, with only a reference in the message table. The least certain input is the share of users; if every second user sends one, the result grows 2.5 times, and the decision stays the same.
</details>

**Q5. The interviewer says: "I think your number is ten times too high." What do you do?**

<details><summary>Answer</summary>

I go back to the assumptions, since they are written down: "Which one looks wrong to you, five feed views per user?" Then I change that input and follow the consequence: "With 0.5 views we have 1,500 lookups per second. Then the database is enough, and I would remove the cache." The interviewer often wants to see exactly this connection between number and design.
</details>

## Exercises

### Exercise 1 — warm-up (easy)

Without a calculator: (a) 20 million requests per day in requests per second, average and peak; (b) 300 Mbit/s in MB/s; (c) 5 million records of 2 KB; (d) 1.5 TB per day, in PB per year; (e) a service handles 30 requests per second on average, how many per day?

<details><summary>Solution</summary>

- **(a)** 20 × 10 = 200 per second, 600 at peak.
- **(b)** 300 ÷ 8 ≈ 38 MB/s.
- **(c)** M × K = G: 10 GB.
- **(d)** 1.5 × 365 ≈ 550 TB ≈ 0.55 PB.
- **(e)** 30 × 10⁵ = 3 million per day.
</details>

### Exercise 2 — spot the impossible claim (medium)

Which of these statements cannot be true? (a) "We store 1 billion events of 1 KB per day. A year fits on a 10 TB disk." (b) "Our page makes 100 database calls one after the other, inside one data centre, and answers within 20 ms." (c) "One cache node with 64 GB of memory holds 1 billion sessions of 1 KB." (d) "Four app servers handle our 2,000 requests per second."

<details><summary>Solution</summary>

- **(a) Impossible.** 10⁹ × 1 KB = 1 TB per day, 365 TB per year. The disk is full after 10 days.
- **(b) Impossible.** 100 × 0.5 ms = 50 ms for the round trips alone. With one combined call or parallel calls it could work.
- **(c) Impossible.** 10⁹ × 1 KB = 1 TB, about 16 such nodes even without overhead.
- **(d) Plausible.** 500 requests/s per server is 50 % of our rule of thumb. If one server fails, the others run at about 67 %. That is acceptable.
</details>

### Exercise 3 — an internet radio (medium)

An online radio has 500,000 listeners at the same time during a football match. The stream has 128 kbit/s. A server has a 10 Gbit/s network card that should be used to at most 60 %. Estimate the bandwidth and the number of servers. Which resource is the bottleneck, and what would you propose?

<details><summary>Solution</summary>

- 500,000 × 128 kbit/s = 64 × 10⁹ bit/s = **64 Gbit/s**.
- Usable per server: 6 Gbit/s. 64 ÷ 6 ≈ 10.7 → **11 servers**, plus spares, only for sending bytes.
- **Bandwidth** is the bottleneck, not CPU and not a database.
- All listeners hear the same few seconds of sound. That is ideal for a **CDN**: cut the stream into small files of a few seconds and let the edge servers deliver them. The origin then sends each file only a few times.
- "3 × average" would be wrong here. The match is an event, so we used the number of simultaneous listeners directly.
</details>

### Exercise 4 — live tracking (hard)

The fitness app grows to 100 million daily users. A new function: friends can follow a workout **live**. The phone sends its position every 5 seconds; a workout lasts one hour. How many position updates per second arrive at peak? Can one Redis node take them? Which question should you have asked first?

<details><summary>Solution</summary>

- Workouts: 100 M × 0.5 = 50 M per day → 500 **start** per second on average.
- **Little's law:** 500 per second × 3,600 s = **1.8 million workouts in progress** on average.
- Updates: 1.8 M ÷ 5 s = 360,000 per second, about **1.1 million per second at peak**.
- One Redis node takes about 100,000 simple operations per second. At 60 % utilisation we would need 18 nodes, just for writing.
- The question to ask first: **how many people actually share live?** If it is 5 %, the peak is 54,000 updates per second, and one node (with a copy) is enough. One product rule, "send live positions only when the user has switched sharing on", saves 17 nodes.

The usual mistake is to take the 500 starts per second for the number of active workouts.
</details>

## Recap

- An estimate looks for the right power of ten and ends with a decision.
- 1 day ≈ 10⁵ s, so 1 million per day ≈ 10 per second. Peak ≈ 3 × average, unless everybody acts at once.
- Memory ~100 ns, SSD ~100 µs, round trip in a data centre ~0.5 ms, disk seek ~10 ms, between continents ~150 ms.
- One app server ~1,000 requests/s, one relational database ~10,000 indexed reads/s and a few thousand writes/s, one Redis node ~100,000 operations/s. Plan for 60 % utilisation.
- Storage = items × size × days × copies. Bandwidth = rate × size × 8. In progress = rate × duration (Little's law).
- Large files dominate storage and bandwidth, small records dominate the number of operations. Store them separately.

## Go deeper

- [Latency numbers every programmer should know](https://gist.github.com/jboner/2841832) — the classic list, with years of comments and updates.
- [Interactive latency numbers by year](https://colin-scott.github.io/personal_website/research/interactive_latency.html) — a slider from 1990 to 2020 shows what became faster and what did not.
- [System Design Primer — powers of two and latency tables](https://github.com/donnemartin/system-design-primer#appendix) — the tables of this lesson on one page, for repetition.
- [Little's law (Wikipedia)](https://en.wikipedia.org/wiki/Little%27s_law) — the formula, its few conditions, and examples.
- [Google SRE workbook — non-abstract large system design](https://sre.google/workbook/non-abstract-design/) — a real design exercise from Google in which estimates change the architecture several times.

**Next:** [lesson 02 — Scalability, availability and reliability](02_scalability_availability_reliability.md).
