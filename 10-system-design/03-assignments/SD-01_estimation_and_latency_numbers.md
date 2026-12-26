# SD-01 · Size a platform for smart electricity meters

**Lesson:** [01 — Estimation and latency numbers](../01-fundamentals/01_estimation_and_latency_numbers.md) · **Lab:** [estimation lab](../01-fundamentals/01_estimation_and_latency_numbers_lab.ipynb) · ~45 min · Level: Core · updated: 2026-12-26 · [how to use the assignments](assignments.md)

**Prompt.** An electricity company has **10 million smart meters**. Each meter sends one reading **every 15 minutes**, always at :00, :15, :30 and :45. A reading has **50 bytes** (meter number, time, energy value, signature).

- Customers use an app: **1 million users a day**, about 3 views per user. A view shows one day of one meter as a curve (96 readings).
- Readings must be kept for **3 years**, in three copies.
- Next year the company may switch to one reading **per minute**.

Targets:
- a reading is visible in the app within **5 minutes**;
- no confirmed reading is lost;
- the curve loads in under **300 ms** at p99.

You are not asked for a complete design. You are asked for the **numbers**, and for what they decide.

**Deliver:**
- average and peak rate for writes and for reads;
- storage per day, per year, and for 3 years with copies;
- network traffic into the platform;
- the number of app servers;
- for every number one sentence: "this means that …";
- two sanity checks, and the assumption you trust least;
- what changes with one reading per minute.

**Rubric — a strong answer:**

- [ ] Writes the assumptions down first, with units, and rounds to one or two digits.
- [ ] Gets the average write rate right: about 10,000 readings per second.
- [ ] Notices that "peak = 3 × average" is **wrong** here, estimates the synchronised burst, and proposes a way to remove it.
- [ ] Keeps bits and bytes, and one copy and three copies, clearly apart.
- [ ] Compares the write rate with one relational database node and concludes that single-row inserts are not the way.
- [ ] Sees that reads are few, but that one read touches 96 readings, and lays out the data for that.
- [ ] Remembers that a 50-byte payload travels in a much larger request.
- [ ] Performs at least two sanity checks by a different route.
- [ ] Shows which conclusions survive the switch to one-minute readings and which do not.

**Hints**

<details><summary>Hint 1</summary>

Every meter sends 4 readings per hour, so 96 per day. Multiply once, then divide by 10⁵ seconds. How does the result compare with "a few thousand writes per second"?
</details>

<details><summary>Hint 2</summary>

At 12:00:00 all 10 million meters send at the same time. If the messages arrive within 10 seconds, how many are that per second? Does a reading have to be sent *exactly* at 12:00:00 to be correct?
</details>

<details><summary>Hint 3</summary>

Two questions about storage layout. How many bytes does one row per reading need, compared with one row per meter and day that holds 96 values? And which layout answers "show me yesterday" with one read?
</details>

**Reference outline**

<details><summary>Reference outline (open after your attempt)</summary>

1. **Write rate.** 10 M × 96 = 960 million readings per day ÷ 10⁵ = **9,600 per second** on average (with the exact 86,400 seconds: 11,111).
2. **Peak.** The daily rhythm of people does not matter; meters do not sleep. The clock matters: 10 M messages within 10 seconds are **1,000,000 per second**, about 100 times the average. *Decision:* each meter waits a fixed random offset between 0 and 15 minutes before it sends (**jitter**). The time inside the reading stays 12:00:00. The load becomes flat, about 11,000 per second. But a reading may now arrive almost 15 minutes late, which breaks the 5-minute target. So spread over **4 minutes** instead: 10 M ÷ 240 s ≈ **42,000 per second**. This is the peak we size for, unless the company relaxes the target. (Ask!)
3. **Storage.** 960 M × 50 bytes = **48 GB per day**, 17.5 TB per year, 53 TB for 3 years, **158 TB in three copies** — before indexes.
4. **A better layout.** One row per meter and day: 16 bytes of key plus 96 values of 4 bytes = 400 bytes instead of 4,800. That is **12 times less**: 4 GB per day, 1.5 TB per year. It also turns a view into **one** lookup. Raw signed readings, if the law requires them, go to cheap object storage in compressed files.
5. **Read rate.** 3 M views ÷ 10⁵ = 30 per second, **90 at peak**. One node serves that easily. With one row per reading it would still be 90 × 96 ≈ 8,600 rows per second. No cache is needed.
6. **Network.** The payload is only 11,111 × 50 bytes ≈ 0.6 MB/s. With about 500 bytes of protocol overhead per message (an assumption) it is 6 MB/s ≈ **50 Mbit/s**, and four times that in the 4-minute window is still harmless. Bandwidth decides nothing. **New encrypted connections** do: tens of thousands of handshakes per second cost far more CPU than the readings. Keep connections open or let a local collector send for many meters.
7. **App servers.** At 1,000 requests/s and 60 % utilisation: 42,000 ÷ 600 = **70 servers** for the short window, but only 19 if the load is flat (11,111 ÷ 600). The 5-minute target costs about 50 servers. That is a number worth showing to the customer.
8. **Database.** 10,000 or more single inserts per second exceed one relational node. Put a durable queue behind the app servers and write in batches of 1,000 readings, or partition by meter number.
9. **Sanity checks.** Per meter: 96 × 50 bytes = 4.8 KB per day, 1.75 MB per year, less than one photo. Plausible. The other way round: 17.5 TB ÷ 10 M meters = 1.75 MB. It fits.
10. **One reading per minute.** Everything about writes grows 15-fold: 167,000 per second on average, 263 TB per year with one row per reading. The batching design survives with more partitions; "one relational database" does not. Reads stay at 90 per second.
11. **Least trusted assumption.** The protocol overhead and the length of the burst. Both can be measured with 1,000 meters in a pilot.
</details>

**More practice:**

- [Google SRE book — addressing cascading failures](https://sre.google/sre-book/addressing-cascading-failures/) — what a synchronised burst does to a service that was sized for the average.
- [AWS Builders' Library — timeouts, retries, and backoff with jitter](https://aws.amazon.com/builders-library/timeouts-retries-and-backoff-with-jitter/) — why adding randomness to periodic work removes peaks.
- [Fermi problem (Wikipedia)](https://en.wikipedia.org/wiki/Fermi_problem) — more estimates to train on, from piano tuners to the size of an explosion.
