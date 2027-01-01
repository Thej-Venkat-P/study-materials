# Ad clicks and top-k — one stream of events, an exact bill tomorrow and a good guess now

**10 · System design › Case studies · Lesson 19** · ~120 min · Level: Core · Prerequisites: [batch and stream processing](../01-fundamentals/16_batch_and_stream_processing.md), [message queues and streaming](../01-fundamentals/09_message_queues_and_streaming.md), [search autocomplete](08_search_autocomplete.md) · updated: 2027-01-02

> **Before you read:** take 45 minutes. An advertising network gets 1 billion clicks per day. Advertisers pay per click and want to see their numbers live. Design the counting. Then answer a second question: which 100 ads were clicked most in the last hour?

## What you'll learn

- Separate two questions that look alike: **what do we bill?** and **what is happening now?**
- Make a click hard to forge and count it once, with a **signed token** and an exact memory of seen IDs.
- Count a very popular ad without overloading one worker, by **aggregating in two stages**.
- Say what late events cost in money, and what to do with them.
- Find differences between the live number and the bill by **reconciliation**.
- Calculate a **top-k list**, and explain why merging the top lists of several servers gives wrong results.
- Use **Count-Min** and **Space-Saving** by hand, and know when a plain dictionary is better.
- Tell **trending** from merely popular.

## Big picture

Think of a football stadium. During the match, the speaker says "about 40,000 people are here today". That number must come quickly, and nobody minds if it's wrong by 300. On the next morning, the accountant counts the tickets, because the clubs share the money by them. This number may take a day, but it must be exact, and it must be possible to count again.

Nobody would ask the accountant to shout the number during the match, or pay the clubs by the estimate of the speaker. Ad clicks need both people:

| | Bill | Dashboard and top lists |
|---|---|---|
| Question | how many valid clicks do we charge? | what is happening right now? |
| Error allowed | none that we can't explain | about 1 % |
| Age allowed | a day | a minute |
| If it's wrong | money, lawyers, lost trust | somebody looks at a slightly wrong chart |
| Source | the stored **raw events** | the **stream** |

The mistake to avoid is building one system that tries to be both, and gets neither.

What makes this system special:

| Property | Consequence |
|---|---|
| Each event is worth money | duplicates and lost events must be *findable*, not only rare |
| Somebody has a reason to cheat | the input can't be trusted |
| Events arrive late | the same minute has several results over time |
| One campaign can get a fifth of all clicks | the load isn't equal |

**Try it yourself:** the [lab](19_ad_clicks_and_top_k_lab.ipynb) generates clicks with duplicates and late events, and compares all methods of this lesson with the exact result.

## 1. Requirements

**Questions you would ask first,** with the answers we assume:

| Question | Answer |
|---|---|
| How many events? | 1 billion clicks and 100 billion views of ads per day |
| What does a click cost? | 10 cents on average |
| Who reads the numbers? | 100,000 advertisers (live), our accounting (daily), our fraud team |
| How fresh must the live number be? | one minute |
| How exact must the bill be? | every charged click can be shown, with time and place |
| Top lists of what? | ads per country and hour; and devices with very many clicks, for the fraud team |

**Functional requirements**

1. Record each click and send the user to the page of the advertiser.
2. Show clicks and costs per ad and minute.
3. Write a correct bill per campaign and day.
4. Recognise invalid clicks, and don't charge them.
5. Return the top 100 ads of the last hour, and a list of trending topics.

**Non-functional requirements**

- **No lost money:** a click that we have answered is stored, also if a server fails.
- **Click latency:** the redirect takes less than 50 ms at p99 on our side.
- **Freshness:** live numbers are at most 60 seconds old.
- **Repeatable:** if the rules change or a bug is found, every day of the last 13 months can be counted again.

**Out of scope:** which ad is shown to whom (an ML problem, see [case 13](13_ml_system_recommendations.md)), the payment itself ([case 11](11_payment_system.md)).

## 2. Estimates

One day ≈ 10⁵ s, peak = 3 × average, decimal units.

| Quantity | Calculation | Result |
|---|---|---|
| Clicks | 1 billion ÷ 10⁵ | 10,000/s, **30,000/s at peak** |
| Views | 100 billion ÷ 10⁵ | 1 M/s, 3 M/s at peak |
| Raw clicks, 500 bytes each | 1 billion × 500 | 15 MB/s at peak, 500 GB/day, **183 TB/year** |
| Rows "ad and minute" | 300,000 ads with clicks × 1,440 minutes | 432 million/day, 21.6 GB |
| IDs to remember for one day | 1 billion × 50 bytes | **50 GB** |
| Money | 1 billion × 10 cents | **$100 million per day** |

**What the numbers decide**

- **30,000 clicks per second isn't much for a log.** 15 MB/s fit on a few brokers. The difficulty is correctness, not volume.
- **An error of 0.1 % is $100,000 per day.** So "roughly right" is fine for the screen and impossible for the bill.
- **The state for duplicates fits into memory,** if we spread it: 50 GB over 32 workers are 1.6 GB each.
- **Views are 100 times more.** We need them for the click rate (clicks ÷ views). Nobody pays per single view here, so views are aggregated early, and only a sample is kept raw.

## 3. API

```text
GET  /c/{token}                          → 302 Location: https://shop.example/…
       token = view_id, ad_id, campaign, publisher, price, shown_at, signature

GET  /v1/ads/{ad}/stats?from=…&to=…&step=1m
       → [ { minute, clicks, cost, state: "provisional" | "final" }, … ]

GET  /v1/top?list=ads&country=IN&window=1h&k=100
       → { as_of, items: [ { ad, clicks, error_at_most } ] }

GET  /v1/trends?country=IN               → [ { topic, now, usual } ]
```

Two details carry most of the design:

- **The token.** The address behind the ad isn't just `/click?ad=7`. When the ad is *shown*, our ad server creates a token with a fresh `view_id` and signs it with a secret key (HMAC, as for the signed addresses of [lesson 05](../01-fundamentals/05_cdn_and_edge.md)). So nobody can invent a click for a view that never happened, or change the price.
- **The field `state`.** The API says honestly that a number can still change. The screen shows it in grey. This one word saves hundreds of questions to the support team.

## 4. Data model

| Data | Key | Content | Where, how long |
|---|---|---|---|
| `clicks_raw` | day, hour | every field of each click, also of invalid ones, with the reason | files in object storage, 13 months |
| `clicks` (log) | `view_id` | the same events, in transit | log, 7 days |
| `seen` | `view_id` | arrival time | memory of the stream workers, 24 hours |
| `ad_minute` | `ad_id`, minute | clicks, cost, state | column store for analytics, 7 days |
| `ad_hour`, `ad_day` | `ad_id`, hour or day | sums of the row above | 13 months, and for ever |
| `billing_day` | campaign, day, version | valid clicks, amount, hash of the input files | relational database, 10 years |

**Why a column store for `ad_minute`?** A dashboard asks "sum of two columns for one campaign over three days". That reads few columns and many rows. Column stores such as ClickHouse, Apache Druid or Apache Pinot are made for this ([lesson 15, section 5](../01-fundamentals/15_storage_and_data_platforms.md)).

**Why keep the raw events?** Because every other table is a *result* of them and of some rules. The rules will change, and they will contain errors. With the raw events you can repair any result. Without them a wrong sum stays wrong for ever. 183 TB per year sound like a lot, but for object storage they aren't, and compressed column files need only a part of it.

## 5. High-level design

```mermaid
flowchart TD
    U["Browser"] -->|"GET /c/token"| CS["Click servers<br/>check signature,<br/>store, redirect"]
    CS --> K[("Log: clicks<br/>by view_id")]
    K --> S["Stream job<br/>duplicates, rules,<br/>sums per minute"]
    K --> R[("Raw files")]
    S --> A[("Column store<br/>provisional")]
    A --> D["Dashboard,<br/>top lists"]
    S --> B["Budget service<br/>stops campaigns"]
    R -->|"next morning"| J["Daily recount"]
    J --> L[("Billing")]
    J -->|"final numbers"| A
    L --> I["Invoice"]
```

*Reading the diagram:* the path splits after the log. On the left is the fast path, on the right the exact one. Both begin with the same events. Only the right path leads to an invoice.

**What happens with one click**

1. The click server checks the signature. It takes its own clock as the event time, because the clock of the phone can't be trusted.
2. It writes the click to the log and waits for the confirmation (`acks=all`, [case 21](21_distributed_message_queue.md)), about 10 ms.
3. It answers with `302`, and the browser goes to the advertiser.
4. Within seconds the stream job has counted the click, and it appears on the dashboard.
5. The next morning a batch job counts all raw files of the day again and writes the bill.

**If the log isn't available,** the click server writes the event to its local disk and redirects anyway. The user must not wait because our statistics are broken. The events are sent later. So they are *late events*, and the system must be able to handle these anyway.

## 6. Deep dives

### 6.1 The same click twice

Where do duplicates come from?

| Cause | Same `view_id`? | What to do |
|---|---|---|
| The click server repeats a write after a timeout | yes | count once |
| The user double-clicks, or goes back and clicks again | yes | count once: one view pays for one click at most |
| The stream job restarts and reads again | yes | section 6.3 |
| The same person sees the ad again and clicks again | no | two honest clicks; rules may limit it |
| A program clicks | no | fraud, section 6.5 |

So the `view_id` decides, and the rule is simple: the first click of a view counts.

**To know "first", we need a memory.** One billion IDs of 16 bytes need about 50 bytes each in a hash table, 50 GB in total. Every ID can be forgotten after 24 hours, because the token is only valid that long: a click with an older token is refused by the click server. Note how the two rules fit together. Without an end time in the token, the memory would have to grow for ever.

**Could a Bloom filter save the memory?** It needs 10 bits per ID, 1.25 GB instead of 50. But it's wrong in about 0.8 % of the cases: it says "seen" for a new ID. We would refuse 0.8 % of the honest clicks, $800,000 per day. So not alone. It works as a *first step*: if the filter says "new", this is certain, and we needn't search any further. Only when it says "maybe seen", we look into the exact table, which can then lie on a local SSD. (How the filter works: [DSA lesson 41 — Probabilistic data structures](../../08-dsa/41_probabilistic_data_structures.ipynb).)

Here is the general rule. **An approximate structure is allowed where its error points into the harmless direction.** In the crawler of [case 09](09_web_crawler.md), a page that is skipped by mistake hurts nobody. Here it costs money.

### 6.2 One ad gets a fifth of all clicks

A worker checks duplicates and updates sums, about 5,000 clicks per second. At peak we need 30,000 ÷ 5,000 = 6 workers, so 32 give a comfortable reserve.

Now a large sports event begins, and one ad gets 20 % of all clicks: 6,000 per second. If the log is partitioned by `ad_id`, all of them land on *one* worker. It's overloaded, its partition gets late, and all other ads in this partition are late too. More workers don't help.

**Idea 1: put the ad on several workers,** by adding a random number to its key. That works for the sum. But then the same `view_id` can land on two workers, and both count it. Duplicates are back.

**Idea 2: partition by `view_id`, and add in two stages.**

```mermaid
flowchart LR
    K[("Clicks by<br/>view_id")] --> W1["Worker 1<br/>drop duplicates,<br/>sum per ad, 10 s"]
    K --> W2["Worker 2<br/>the same"]
    K --> W32["Worker 32<br/>the same"]
    W1 -->|"ad 7: 1,875"| S[("Partial sums<br/>by ad_id")]
    W2 -->|"ad 7: 1,875"| S
    W32 -->|"ad 7: 1,875"| S
    S --> F["Final workers<br/>ad 7: 60,000 in 10 s"]
```

*Reading the diagram:* the `view_id` is random, so each worker gets 1/32 of everything, 938 clicks per second. All copies of one click go to the same worker, so the duplicate check is local and exact. Every 10 seconds each worker sends one partial sum per ad. The popular ad needed 6,000 messages per second before, and now **3.2**.

The price is 10 seconds of delay. It's a small price, because 60 seconds are allowed.

**What can be added in stages?** Sums, counts, minimum and maximum. An average: send sum and count, and divide at the end. **Not** the number of different users: if 500 people were seen by worker 1 and 400 by worker 2, the union can be anything from 500 to 900. For this you send a *mergeable* structure, such as a HyperLogLog, or partition by user. And **not a top-k list**. Section 6.6 shows why.

### 6.3 Late clicks, as an amount of money

[Lesson 16](../01-fundamentals/16_batch_and_stream_processing.md) explains windows and watermarks. In short: we count per minute of *event time*, and a **watermark** says "I believe that everything up to time t is here". When it passes the end of a minute, this minute is reported. Here we ask what the delay of the watermark is worth. Assume that we measured these delays from click to worker:

| Wait for | Clicks that arrive later | Per day | Money |
|---|---|---|---|
| 10 seconds | 1 % | 10 million | $1 million |
| 2 minutes | 0.1 % | 1 million | **$100,000** |
| 1 hour | 0.01 % | 100,000 | $10,000 |

No waiting time makes the error zero. And a dashboard that waits for an hour is useless. So we stop looking for the one right delay, and let the same minute have *three* results. An example, minute 14:05 of one ad:

| When | Result | State | How |
|---|---|---|---|
| 14:06:10 | 412 | provisional | the partial sums so far, updated every 10 s |
| 14:08:00 | 431 | provisional | the watermark has passed, with 2 minutes of delay |
| next day, 06:00 | **428** | final | recount of the raw files: 433 clicks, minus 5 invalid ones |

**Writing results so that repeating is harmless.** A worker may crash after writing and before saving its position. Then it writes again. `clicks = clicks + 19` would count twice. So we write the whole value with a version:

```sql
INSERT INTO ad_minute (ad_id, minute, clicks, version) VALUES (7, '14:05', 431, 3)
ON CONFLICT (ad_id, minute) DO UPDATE
SET    clicks = EXCLUDED.clicks, version = EXCLUDED.version
WHERE  ad_minute.version < EXCLUDED.version;
```

Uber described a real pipeline of this kind [in 2021](https://www.uber.com/blog/real-time-exactly-once-ad-event-processing/): Flink with windows of one minute, results in Apache Pinot and Hive, and a unique ID on each result, so that the receivers can drop repeated ones.

**What about a click that arrives after the bill?** A server was broken and delivers 2,000 clicks three days later. Don't change a bill that was sent. Add a correction to the next one: "+2,000 clicks of 30 December". Accountants have worked in this way for centuries: nothing is erased, a wrong entry gets a second entry ([case 11](11_payment_system.md)).

### 6.4 The daily recount, and comparing the two

**Two programs or one?** In the **lambda** architecture, batch and stream are two programs with the same logic. They drift apart: somebody changes a rule in one and forgets the other. In the **kappa** architecture there is only the stream, and a recount is a replay. We take the compromise of lesson 16: **one definition of the rules**, executed twice. Flink and Spark can run the same code over a stream and over files. The fast run is provisional, the slow run on closed files is the truth.

The recount is cheap. 500 GB read with 200 MB/s on each of 50 cores take less than a minute for reading, and some minutes in all. So we can count the last three days again every night, and a whole month when a rule changes.

**Reconciliation** means to compare numbers that should be equal, at three places:

```mermaid
flowchart LR
    A["Click servers<br/>redirects sent<br/>1,000,000,000"] --- B["Log<br/>records written<br/>1,000,000,000"]
    B --- C["Raw files<br/>rows<br/>1,000,000,000"]
    C --- D["Recount<br/>valid 956,000,000<br/>duplicates 23,000,000<br/>invalid 21,000,000"]
    D --- E["Stream<br/>valid 955,100,000"]
```

*Reading the diagram:* the first three numbers must be equal. The fourth explains each row: 956 + 23 + 21 = 1,000 million. The fifth may differ a little, and we know why: late events, and rules that need a whole day.

Compare per hour and per ad, not only the sum, because two errors can cancel each other. Set a limit, for example 0.5 % per hour, and stop the invoices automatically if it is crossed. A bill that is one day late is annoying. A wrong bill to 100,000 customers is a disaster.

### 6.5 Fraud, and budgets that are used up

**Why would anybody click without interest?** A publisher gets a part of each payment, so they let programs click on their own page. Or a competitor wants to use up your budget. The industry's rules [distinguish](https://mediaratingcouncil.org/sites/default/files/Standards/IVT%20Addendum%20Update%20062520.pdf) simple cases, which a list or a fixed rule can find, from *sophisticated* ones, which need analysis of many signals.

| Level | When | Examples |
|---|---|---|
| Signature, age of the token | in the click server | forged or old addresses |
| Simple rules | in the stream, within seconds | more than 20 clicks per minute from one device; addresses of data centres; a click 50 ms after the view |
| Patterns | in the daily recount | a publisher with a click rate five times as high as similar ones; 500 devices with the same rhythm |
| People | days later | a complaint of an advertiser |

Three design rules:

- **Never delete an invalid click. Mark it, with the reason and the version of the rule.** You'll need it as evidence, and to correct yourself.
- **Don't tell the attacker.** The redirect works as usual. If you refuse, they learn your limit within an hour.
- **Money can flow back.** If a pattern is found after a week, the advertiser gets a credit, as a correction entry.

**Budgets.** An advertiser says: at most $100 per day. The stream adds up the costs, and the budget service tells the ad servers to stop. Each second of delay costs money: with 50 clicks per second at 10 cents and 60 seconds of delay, we deliver **$300** too much, three times the whole budget. The ads can't be charged, so this is our loss. Two ideas help. The partial sums of section 6.2 go to the budget service every 10 seconds, without waiting for the watermark. And the ad servers show an ad more rarely when its budget is nearly used up. This slowing down is called *pacing*.

### 6.6 Top-k on many servers: the wrong way first

**On one server** a top list is easy. A dictionary counts, and a heap finds the largest k values. For 2 million ads the dictionary needs about 100 MB, and `heapq.nlargest(100, …)` reads each counter once. Done. (Heaps: [DSA lesson 13](../../08-dsa/13_heaps_and_priority_queues.ipynb).)

**On two servers** we might let each one send its own top 2, and merge:

| Ad | Server 1 | Server 2 | True sum |
|---|---|---|---|
| A | **50** | 0 | 50 |
| B | **40** | 5 | 45 |
| C | 39 | **39** | **78** |
| D | 0 | **45** | 45 |

Server 1 sends A 50, B 40. Server 2 sends D 45, C 39. Merged: A 50, D 45, B 40, C 39. So the top 2 would be **A and D**. The true top 2 are **C and A**. The winner of the whole contest is missing, because it was only third on server 1.

**What just happened:** an ad that is good everywhere, but the best nowhere, is invisible in short lists. Longer lists make this rarer, but don't exclude it. We can calculate how wrong the result may be: an ad that is missing from a list has at most the smallest count in this list. So an unseen ad can have up to 40 + 39 = **79**. The second place of our merged list has 45. As 79 is larger than 45, the result isn't proven.

Three correct ways:

1. **Partition by the item.** Each ad is counted on exactly one server. Then each local number is the true sum, and merging the local top 100 is right. Our second stage in section 6.2 is partitioned by `ad_id` already, so we get this for free.
2. **Merge the full counters,** not the lists. Fine for 2 million ads.
3. **Ask twice.** Merge the lists, take the count on place k as the limit, and ask all servers for the exact numbers of every item that could still reach it.

**The same trap with time.** "Top 100 of the last hour" can't be made from 60 top lists of one minute. An ad that is always on place 101 is missing 60 times. Keep the *counters* per minute and add them. When a minute leaves the window, subtract its counters:

```text
hour = hour + counters[14:05] − counters[13:05]      then take the largest 100
```

### 6.7 When the dictionary doesn't fit: two sketches

For ads we don't need any approximation, and it's good to say so. But the fraud team wants the devices with the most clicks, and there are 300 million of them: 15 GB for each window. And topics or search phrases have no upper limit at all. Here **sketches** help: small structures with a known error.

**Count-Min sketch.** A table with a few rows of counters. Each row has its own hash function. To add an item, increase one counter in each row. To ask for its count, read its counters and take the *smallest*. A tiny example with 2 rows of 5 counters, after A 7 times, C 3 times, B twice and D once:

| | 0 | 1 | 2 | 3 | 4 |
|---|---|---|---|---|---|
| Row 1 (A→1, B→3, C→1, D→4) | 0 | **10** | 0 | 2 | 1 |
| Row 2 (A→0, B→2, C→4, D→2) | 7 | 0 | **3** | 0 | 3 |

- C: row 1 says 10 (A is in the same place), row 2 says 3. The smallest is 3: right.
- E was never seen. Assume that it falls on place 1 in row 1 and on place 2 in row 2. The answer is min(10, 3) = **3**, and the truth is 0.

So the answer is never too small, sometimes too large. With 2.7 million counters per row and 5 rows, it's too large by more than *one millionth of all clicks* in only 0.7 % of the questions. For the 108 million clicks of a peak hour, that is an error of 108, in 54 MB instead of 15 GB. For a device with 50,000 clicks this is nothing. For one with 20 clicks the answer is useless. **Sketches are for the large ones.**

The sketch can't list its items. So we add a heap with the best 100 so far: for each click, update the sketch, ask for the new count, and put the item into the heap if it is large enough. And **two sketches of the same size can be added, cell by cell.** So the merging problem of section 6.6 disappears: each server sends its table of 54 MB.

**Space-Saving.** This one keeps exactly *m* counters with names. A known item: add 1. A new item when all places are used: it takes the place of the *smallest* one and **inherits its count**, plus 1. The inherited part is noted as the possible error. With m = 3 and the stream A A B A C A D B E A:

| Arrives | Counters: name count (error) | What happened |
|---|---|---|
| A A B A C A | A 4 (0), B 1 (0), C 1 (0) | all have a place |
| D | A 4 (0), C 1 (0), **D 2 (1)** | D replaces B |
| B | A 4 (0), D 2 (1), **B 2 (1)** | B replaces C |
| E | A 4 (0), D 2 (1), **E 3 (2)** | E replaces B |
| A | A 5 (0), D 2 (1), E 3 (2) | |

**What just happened:** A has 5, which is exactly right. E is shown with 3, but it may be wrong by 2, and the truth is 1. B appeared twice and is missing. The [paper](https://www.cs.ucsb.edu/sites/default/files/documents/2005-23.pdf) proves two things: no count is wrong by more than *n ÷ m* (all events divided by the places), and every item with more than *n ÷ m* events is in the table. With 10,000 places and 108 million clicks: everything above 10,800 is found for certain, in less than 1 MB.

```mermaid
flowchart TD
    Q["Top-k needed"] --> A{"Do all counters<br/>fit into memory?"}
    A -->|"yes"| B["Dictionary + heap:<br/>exact"]
    A -->|"no"| C{"Can you partition<br/>by the item?"}
    C -->|"yes"| D["Dictionaries on<br/>several servers: exact"]
    C -->|"no, or too expensive"| E{"Also counts of<br/>any item needed?"}
    E -->|"yes"| F["Count-Min + heap"]
    E -->|"no, only the top"| G["Space-Saving"]
```

*Reading the diagram:* begin at the top, and stop as early as you can. Many candidates start at the bottom, with the clever structure, for 2 million ads that need 100 MB. Ready-made versions exist: Redis, for example, has [Count-Min](https://redis.io/docs/latest/develop/data-types/probabilistic/count-min-sketch/) and a [Top-K type](https://redis.io/docs/latest/develop/data-types/probabilistic/top-k/) that lets old counts decay.

### 6.8 Trending isn't the same as popular

The most frequent topic is "weather", every day. Nobody calls that a trend. A **trend** is a topic with much more interest *than usual for it*. Three candidates in the last hour:

| Topic | Now | Usual at this hour | Now ÷ usual | (Now − usual) ÷ √usual | with + 100 under the root |
|---|---|---|---|---|---|
| weather | 12,000 | 11,500 | 1.04 | 4.7 | 4.6 |
| eclipse | 900 | 20 | 45 | 197 | **80** |
| "asdfg" | 6 | 0.1 | **60** | 19 | 0.6 |

- **Sorting by "now"** finds the weather.
- **Sorting by the ratio** finds a typing error that six people made.
- **Distance measured in normal variation.** If 11,500 events are usual, then about ±107 are pure chance (the square root). So +500 is a little unusual, and +880 on 20 is sensational. The last column adds 100 under the root, so that tiny numbers can't win. Now the order is right: eclipse, weather, asdfg.

What else belongs to a real trend list: the usual value must be for *this hour and weekday*, as "good morning" peaks each day. Count *different people*, not events, or one program makes a trend. Take the list from several networks and countries. And keep a person who can remove an entry. The half-life counters of [case 08, section 6.4](08_search_autocomplete.md) are another way to compare "recent" with "usual", without storing each hour.

## 7. Failure modes and operations

| What breaks | What users see | How you notice | What the system does, and you |
|---|---|---|---|
| The log is down | nothing, the redirect works | writes to local disk | events are sent later and arrive as late ones |
| The stream job stands still | grey numbers don't move | age of the watermark above 2 minutes | restart from the last checkpoint; the bill isn't affected |
| One partition has no events | *no* minute is closed | watermark stands still, although events flow | ignore idle inputs after 30 s |
| A new version counts views as clicks | numbers jump | the comparison per hour | stop the invoices, count again from the raw files |
| The recount fails at 06:00 | invoices are late | the job's alarm | yesterday stays provisional; never send a bill from the stream |
| A hot ad | its numbers are 10 s later | size of the partial sums | nothing, the two stages absorb it |
| Clock of a click server is wrong by an hour | clicks in the wrong minute | event time minus arrival time per server | refuse events from the future; take the server out |
| The signing key was stolen | many "valid" clicks for views that don't exist | clicks without a view in the recount | change the key (two are valid for a day), mark the clicks |

**Watch:** age of the watermark, difference between stream and recount per hour, share of duplicates and of invalid clicks (a jump is either a bug or an attack), number of clicks without a matching view, and the amount spent above budgets.

**A test that runs all the time:** an artificial advertiser gets exactly 1,000 generated clicks per hour, with 50 duplicates and 20 late ones. If its bill isn't exactly what you expect, you know it before a customer does.

## 8. Trade-offs

| Decision | Alternative | Why this one | When you'd switch |
|---|---|---|---|
| bill from raw files, screen from the stream | everything from the stream | the bill can be repeated and explained | amounts so small that nobody asks |
| same rules executed twice | two programs (lambda) | no drifting apart | the two engines can't share code |
| exact table of seen IDs | Bloom filter alone | its errors would cost $800,000 per day | errors are harmless, e.g. statistics |
| partition by `view_id`, two stages | by `ad_id`, one stage | no hot partition, duplicates stay local | no ad is ever large |
| whole value with version | add to the old value | repeating is harmless | – |
| watermark 2 minutes | 1 hour | the screen needs speed, the recount repairs the rest | no recount exists |
| dictionary for ads | sketch | 100 MB, exact | hundreds of millions of keys |
| corrections as new entries | change the old bill | auditable | never |

## Visualize it

One click with a complicated life: it is sent twice, it is late, and still it's billed once.

```mermaid
sequenceDiagram
    participant B as Browser
    participant C as Click server
    participant L as Log
    participant S as Stream job
    participant A as Column store
    participant R as Recount
    B->>C: 14:05:58, view 812
    C->>L: write, no answer in time
    C->>L: write again
    C-->>B: 302 to the shop
    L->>S: view 812, first copy, 14:08:10
    Note over S: 14:05 closed at 14:08
    S->>S: late, put aside
    L->>S: view 812, second copy
    S->>S: seen already, drop
    Note over A: 14:05 shows 431
    L-->>R: next day, raw files of the day
    R->>R: one click for view 812
    R->>A: final, 428
```

*Reading the diagram:* the stream did two right things, and its number still lacks this click. That's no error. It's what we decided in section 6.3. The recount sees both copies on equal terms: for it, no event is early or late. It counts the view once, and its number replaces the other one.

## Common mistakes

- **One number for everything.** → Ask who uses it. A bill and a chart have different rights to be wrong.
- **Trusting `ad_id` in the address.** Anybody can write a loop. → Signed token with a `view_id` and an end time.
- **A Bloom filter for the bill.** It refuses honest clicks. → Exact table; the filter only as a first step.
- **Partitioning by `ad_id` and hoping.** → Two stages; say which functions can be added in stages.
- **Adding to the stored value.** After a restart you count twice. → Write the whole value, with a version.
- **Merging top lists.** → Merge counters, or partition by the item.
- **Starting with a sketch.** → First calculate the size of the dictionary.
- **Trends by ratio.** Typing errors win. → Compare with the usual variation, and demand a minimum.

## Interview corner

**Q1. The dashboard showed 10,200 clicks yesterday evening, and the bill says 10,050. The advertiser complains. What do you answer, and what do you check?**

<details><summary>Answer</summary>

The evening number was provisional, and the API marked it so. The bill excludes duplicates that were found later and invalid clicks. I can show both, because invalid clicks are marked with a reason and never deleted. What I check: is the difference typical? For this advertiser it is 1.5 %. If others have 0.3 %, maybe a publisher was blocked that showed many of their ads. I'd also make it visible in the product: "150 clicks were removed as invalid, you don't pay for them." A difference in this direction creates trust, if it is explained.
</details>

**Q2. Why not simply increase a counter in the database for each click?**

<details><summary>Answer</summary>

30,000 updates per second are more than one relational node does, and 6,000 of them would hit one row. But the worse problem is correctness: a counter has no memory. If a click was sent twice, or the process crashed between two steps, nobody can find out or repair it. The events are facts, the counter is a result. I store facts first and calculate results from them as often as needed.
</details>

**Q3. Can you get exactly-once billing from a stream with Flink?**

<details><summary>Answer</summary>

Flink can make the *state* exact: after a crash, each event has affected the sums once. With a transactional or idempotent output, the results are right too. So technically yes, for all events that arrive in time. What the stream can't know: clicks that come after the window is closed, fraud that only a whole day of data shows, and a bug in my own rules. All three need a second look at the raw data. So I let the recount write the bill, even if the stream is perfect.
</details>

**Q4. How do you show the top 100 of the last 5 minutes, hour and day at the same time?**

<details><summary>Answer</summary>

I keep the counters per ad in slices: one per minute for the last hour, one per hour for the last day. Each list adds the slices it needs; when a slice leaves, I subtract it. With 2 million ads and 50 bytes that is at most 100 MB per slice, in reality much less, because most ads have no clicks in a given minute. The servers are partitioned by ad, so each one sends its top 100, and a small service merges them. I don't build the list for a day from lists for an hour, because an ad that is on place 101 each hour would be missing.
</details>

**Q5. An advertiser wants the number of different people who clicked, for any range of days.**

<details><summary>Answer</summary>

These numbers can't be added: who clicked on Monday and on Tuesday is one person. Exactly, I'd have to store all user IDs per ad. A HyperLogLog estimates the number with about 1 % error in at most 12 KB, and two of them can be merged without counting anybody twice. So I store one per ad and day, and merge the days of the range at the request. I show the result as "about 48,000". For a bill I wouldn't use it.
</details>

**Q6. Traffic grows ten times. What changes?**

<details><summary>Answer</summary>

300,000 clicks per second need 320 instead of 32 stream workers, or faster ones; the partitioning by `view_id` spreads them evenly. The state for duplicates grows to 500 GB, so I move it to local SSDs with a Bloom filter in front. The raw files grow to 5 TB per day, still an ordinary batch job. What doesn't scale by itself is the second stage for the largest ads, but it gets one partial sum per worker, so 32 per second instead of 3.2. The design stays the same.
</details>

## Exercises

### Exercise 1 — is this top list proven? (easy)

Three servers send their top 3 of ads that are spread randomly. Server 1: P 90, Q 80, R 30. Server 2: P 70, S 60, Q 25. Server 3: Q 65, P 50, T 20. (a) Merge them. (b) How many clicks can an ad have that appears in no list? (c) Are P and Q certainly the top 2?

<details><summary>Solution</summary>

(a) P = 90 + 70 + 50 = **210**, Q = 80 + 25 + 65 = **170**, S = 60, R = 30, T = 20. (b) At most the smallest count of each list: 30 + 25 + 20 = **75**. (c) Yes. An unseen ad has at most 75. S can have at most 60 + 30 + 20 = 110, R at most 30 + 25 + 20 = 75, T at most 20 + 30 + 25 = 75. All are below 170. So here the short lists are enough, and we can prove it. That's the value of the limit: you know *when* you have to ask again.
</details>

### Exercise 2 — Space-Saving by hand (medium)

Two counters, and the stream X Y X Z X Y. Write down the counters with their errors after each step. What is the largest possible error according to the rule *n ÷ m*, and does it hold?

<details><summary>Solution</summary>

| Arrives | Counters: name count (error) |
|---|---|
| X | X 1 (0) |
| Y | X 1 (0), Y 1 (0) |
| X | X 2 (0), Y 1 (0) |
| Z | X 2 (0), **Z 2 (1)**, which replaced Y |
| X | X 3 (0), Z 2 (1) |
| Y | X 3 (0), **Y 3 (2)**, which replaced Z |

n ÷ m = 6 ÷ 2 = **3**. X is exact. Y is shown with 3, the truth is 2, so it's wrong by 1; the noted limit is 2, and both are below 3. Every item with more than 3 events must be in the table. X has exactly 3, so the rule doesn't promise it, but it's there.
</details>

### Exercise 3 — the live number is too high (medium)

For one hour, the stream shows 0.4 % *more* valid clicks than the recount, and only in 1 of 32 partitions, where the difference is 12.8 %. Late events make the stream too low, not too high. What could it be, and how do you find out?

<details><summary>Solution</summary>

0.4 % × 32 = 12.8 %, so the numbers fit: everything comes from one partition. Something there was counted twice.

- **The worker restarted** and its memory of seen IDs was empty or old, while the results of the time before had been written already. Check: is there a restart in this hour? Are state and position saved together in *one* checkpoint?
- **Results are added instead of replaced.** After the restart the partial sums were sent again with new IDs. Check: take one ad and compare the partial sums in the log of stage 2. The same worker, window and ad must appear only once.
- **Two workers were alive.** The old one was cut off for some seconds, and both wrote. Check: two different worker IDs for one partition. Repair: the version of the partition assignment is part of each result, and older versions are refused ([case 12](12_distributed_job_scheduler.md)).

The bill is right in all cases. This is why the exact path exists. But don't ignore it: the budget service uses the same numbers and stops campaigns too early.
</details>

### Exercise 4 — refund for a bad publisher (medium)

After ten days, the fraud team finds that a publisher created 3 million clicks with a program, in an even distribution over 8 days, for 4,000 campaigns. 5 of these days were already billed. Describe the steps.

<details><summary>Solution</summary>

1. **Mark, don't delete:** a new rule version with the publisher and the time range. The raw rows stay; the recount adds the reason.
2. **Recount all 8 days** with the new rule: 8 × 500 GB, minutes to an hour. It writes *new versions* of `billing_day`, next to the old ones.
3. **The 3 days that weren't billed** use the new version. Nothing else to do.
4. **The 5 billed days:** for each campaign, difference = new − old version. In total 3 million × 5/8 = 1,875,000 clicks. Write credits for the next invoice, with a link to the days.
5. **The publisher** was paid for these clicks, or will be: stop the payment, or book a claim.
6. **Dashboards** show the new numbers with a note. A number that changes silently destroys trust.
7. **Check:** the sum of all credits must equal the sum of all marked and billed clicks × price.

Steps 2 to 4 work only because raw events, versions of results, and the version of the rule exist.
</details>

### Exercise 5 — top searches without raw data (hard)

A browser company wants the 1,000 most frequent search words of its 200 million users, but promises never to learn what a single user searched. What can you take from this lesson, and what has to change?

<details><summary>Solution</summary>

What we can reuse: a Count-Min sketch is a table of sums, and sums are kinder to privacy than lists of events. But our servers saw each event in the clear before they added it. That's forbidden here.

- **Add noise on the phone.** Each phone writes one word of the day into a small sketch of its own, and then flips some of the bits at random, with a known probability. The server gets only the changed table. For one user it proves nothing, as each bit may be a lie. Over millions of users, the lies can be calculated away, because we know how often they happen. The name for this is *local differential privacy*.
- **The price is accuracy.** The noise grows with √(number of users), so only words of very many users become visible. Rare words vanish, and that is intended.
- **Finding the words:** the sketch answers "how often?", it doesn't list words. So we need a list of candidates, for example from a dictionary, or phones also report pieces of words.
- **Limit the number of reports** per user and day. Otherwise the noise of one person averages out over weeks, and the truth appears.

In an interview it's enough to see three things: who sees raw events, that noise costs accuracy, and that the number of reports must be limited.
</details>

## Recap

- Two questions, two paths: the **stream** is fast and provisional, the **recount of the raw events** is slow and final. Only the second one writes a bill.
- A signed token with a `view_id` makes clicks hard to forge, and gives the key for "count once".
- Approximate structures are allowed only where their errors are harmless.
- Partition by something random, add up in two stages. Sums can be added, different users and top lists can't.
- No waiting time catches all late events. Let a minute have several results, and mark them.
- Merge counters, never top lists. Counters fit into memory more often than you think.
- Count-Min is never too low; Space-Saving keeps the names of the large ones, with a known error.
- A trend is the distance from the usual, measured in normal variation.

## Go deeper

- [Real-Time Exactly-Once Ad Event Processing (Uber, 2021)](https://www.uber.com/blog/real-time-exactly-once-ad-event-processing/) — a complete real pipeline with Kafka, Flink and Pinot.
- [Photon: joining of continuous data streams (Google, 2013)](https://research.google/pubs/photon-fault-tolerant-and-scalable-joining-of-continuous-data-streams/) — how Google matches clicks with searches for the bill, across data centres.
- [The Dataflow Model (Google, 2015)](https://research.google/pubs/the-dataflow-model-a-practical-approach-to-balancing-correctness-latency-and-cost-in-massive-scale-unbounded-out-of-order-data-processing/) — the paper behind event time, windows and watermarks.
- [Efficient Computation of Frequent and Top-k Elements in Data Streams (2005)](https://www.cs.ucsb.edu/sites/default/files/documents/2005-23.pdf) — Space-Saving, with the proofs.
- [Count–min sketch](https://en.wikipedia.org/wiki/Count%E2%80%93min_sketch) — the formula for the error and the size.
- [Site Reliability Workbook: Data Processing Pipelines (Google)](https://sre.google/workbook/data-processing/) — how to run such pipelines, with targets for freshness and correctness.

**Next:** [lesson 20 — Stock exchange](20_stock_exchange.md).
