# SD-16 · A live readership dashboard for a news site

**Lesson:** [16 — Batch and stream processing](../01-fundamentals/16_batch_and_stream_processing.md) · ~60 min · Level: Stretch · updated: 2026-12-26 · [how to use the assignments](assignments.md)

**Prompt.** A news site has **30 million page views per day**. While an article is open, the page or the app sends a "still reading" signal every **15 seconds**. A visit lasts about one minute, so each page view causes one start event and four signals. An event has 300 bytes. When big news breaks, traffic jumps to **ten times** the average within two minutes, and half of it goes to a single article. The mobile app also works offline: it stores its events and sends them when the phone is online again, sometimes hours later.

Who needs what:
- **Editors** (200 people) look at a dashboard: readers *right now* per article, the top 50, and the change against the same time last week. Numbers may be 10 seconds old. Small errors are fine.
- **Authors** are paid by the number of page views of a day. This number may come the next morning, but it must be right within 0.1 %, without robots.

**Deliver:**
- the estimate: events per second (average and breaking news), bytes per day, size of the state;
- the pipeline from the browser to both users, as a diagram;
- a definition of "reading right now" that a program can compute;
- event time or processing time, windows, watermark and the treatment of late events, for *each* of the two numbers;
- what happens to the article that gets half of the traffic;
- what happens when the stream processor crashes for five minutes;
- why you use one pipeline or two.

**Rubric — a strong answer:**

- [ ] Estimates 150 million events per day, 1,500 per second on average and **15,000 at breaking news**, and explains why the usual factor of 3 is not enough here.
- [ ] Puts a durable log between collection and processing, so that a peak or a crash delays data but loses none.
- [ ] Defines "reading now" with a time limit slightly longer than the signal interval, for example "a signal within the last 30 seconds".
- [ ] Uses **different time rules**: arrival time (or a very short watermark) for the live number, event time with late data for the payment.
- [ ] Spreads the hot article over several workers with a two-step count.
- [ ] Bounds the state: entries expire.
- [ ] Makes the output repeatable, so that a restart doesn't count twice.
- [ ] Computes the payment from the stored raw events in a daily job, and says when the number is final.
- [ ] Names the signals to watch: lag, watermark delay, share of late events, difference between live and final numbers.

**Hints**

<details><summary>Hint 1</summary>

A phone comes out of the subway and sends events that are 40 minutes old. Is this person reading *now*? Did the author earn this page view?
</details>

<details><summary>Hint 2</summary>

If all events of one article go to one worker, breaking news sends 7,500 events per second to it. What if ten workers count partial sums, and one adds ten small numbers each second?
</details>

<details><summary>Hint 3</summary>

The two numbers have different consumers, different deadlines and different tolerances. Must they come from the same code? What would you say to an author who compares both?
</details>

**Reference outline**

<details><summary>Reference outline (open after your attempt)</summary>

1. **Estimate.** 30 M × 5 = 150 M events per day ÷ 10⁵ s = 1,500/s. Breaking news: 15,000/s. News comes in shocks, so the design uses factor 10. Volume: 45 GB per day, 1.35 TB in 30 days, before compression. Readers at the peak: 15,000 signals/s × 15 s = **225,000 at the same time**. With 100 bytes per reader the state is about 23 MB. This fits into one process; we use several for safety.
2. **Pipeline.** Browser or app → collection API (checks, adds the arrival time, answers at once) → durable log with 24 partitions, kept 7 days → (a) stream processor → small key-value store → dashboard; (b) the same log → raw events in columnar files, partitioned by day → nightly job → payment table.
3. **Event.** Event ID (random, created on the device), visit ID, article ID, type, event time, arrival time, app version. No name, no e-mail.
4. **Live number.** A reader is *reading* if their last signal **arrived** within the last 30 seconds (two intervals, so one lost signal doesn't matter). State: visit → article and last arrival. A timer removes silent visits. Every 5 seconds the processor writes the count per article. Events older than 60 seconds by event time are ignored here: this person isn't reading now.
5. **Payment number.** Day of the **event time**. The nightly job for day D runs at 04:00 on D+1, but offline phones deliver later. So it recomputes the last 3 days each night, and day D is final on D+3. Steps: remove duplicates by event ID, remove known robots and visits with impossible patterns, count the start events per article. Measure the share that arrives after three days; if it is above 0.1 %, extend the period.
6. **Hot article.** Step 1: partition by *visit ID*, so events spread evenly; each worker counts its visits per article. Step 2: every second each worker sends its partial counts, partitioned by article. The hot article's worker now adds 24 numbers per second instead of 7,500 events.
7. **Crash for five minutes.** The log keeps the events. On average 5 × 60 × 1,500 = 450,000 events wait. With a capacity of 20,000/s they are gone in about 24 seconds; at breaking news (4.5 million waiting, only 5,000/s spare) it takes 15 minutes. For the live number we may skip: old signals are worthless, so start at the newest position. The dashboard shows "data from 14:05", not a wrong zero. For the payment, nothing is lost.
8. **Repeatable output.** Live: overwrite "article → count" instead of adding to it. Payment: replace the whole day partition.
9. **One or two pipelines?** Two, on purpose, but from **one log**. The numbers mean different things ("reading now" and "views of the day"), so this isn't the same logic written twice. If the live view also showed "views today", I would let the nightly number correct it and label the live one as provisional.
10. **Monitoring.** Consumer lag in seconds, share of late events, duplicates, events per app version (a sudden zero means a broken release), difference between the live and final number of views.

Trade-offs to mention:
- a time limit of 30 seconds (stable) against 20 (more nervous, more current);
- exact visitor sets against sketches such as HyperLogLog, if the dashboard also wants "different people today" (about 12 KB per article, below 1 % error);
- micro-batches every 5 seconds would also meet the 10-second target, with less to operate.
</details>

**More practice:**

- [Apache Flink — Learn Flink: Event-driven applications and windows](https://nightlies.apache.org/flink/flink-docs-stable/docs/learn-flink/streaming_analytics/) — event time, watermarks and windows, with exercises.
- [The Dataflow Model (VLDB 2015)](https://www.vldb.org/pvldb/vol8/p1792-Akidau.pdf) — the paper that separates *what*, *where*, *when* and *how* results are computed.
- [Redis — HyperLogLog](https://redis.io/docs/latest/develop/data-types/probabilistic/hyperloglogs/) — counting different visitors with a fixed 12 KB.
