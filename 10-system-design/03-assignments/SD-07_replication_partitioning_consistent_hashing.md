# SD-07 · Partitioning the activity data of 30 million fitness bands

**Lesson:** [07 — Replication, partitioning and consistent hashing](../01-fundamentals/07_replication_partitioning_consistent_hashing.md) · **Lab:** [consistent hashing lab](../01-fundamentals/07_replication_partitioning_consistent_hashing_lab.ipynb) · ~50 min · Level: Core · updated: 2026-12-26 · [how to use the assignments](assignments.md)

**Prompt.** A company has sold **30 million fitness bands**. Each one sums up steps and heart rate **every 15 minutes, at the full quarter hour**, and sends one reading (about 60 bytes) through the owner's phone. You design the store for these readings. Assume 1 day ≈ 10⁵ s, that one storage node takes 3,000 writes per second, and that each reading is kept on 3 nodes.

| Access pattern | Volume | Needs |
|---|---|---|
| Store a reading | 96 per band and day | never lost; may arrive hours late (phone offline) |
| "My activity, last 30 days" in the app | 3 million per day | under 200 ms |
| Steps per city in the last quarter hour, for a public live map (1,000 cities) | every minute | at most 5 minutes old |
| Monthly bonus per owner: an insurer pays for active days | once a month | exact |
| Employers with a health programme: "all our participants, last month". The largest one has 200,000 participants | 500 per day | under 10 s |

**Deliver:**
- write rate, daily volume, yearly volume, number of nodes;
- the partition key and the sort key, with two rejected alternatives;
- a plan against the quarter-hour peak;
- how each of the five patterns is answered;
- the partition count, how partitions are placed on nodes, and what happens when you grow from 50 to 60 nodes;
- which reads may go to a lagging replica;
- what you would monitor.

**Rubric — a strong answer:**

- [ ] Computes 2.88 billion readings per day: 28,800/s on average, but **500,000/s** if all bands send within the same minute.
- [ ] Flattens the peak at the source (random delay per band) and in front of the store (a queue).
- [ ] Partitions by band, sorts by time, and explains why partitioning by time puts all writes on one partition.
- [ ] Limits the size of one partition (for example one per band and month).
- [ ] Serves the city sums from a **pre-aggregated** table instead of asking all partitions.
- [ ] Handles the employer with 200,000 participants separately (a "whale"), and says what a naive query would do.
- [ ] Plans rebalancing with numbers: how much data moves, at what speed, for how long.
- [ ] Decides per read whether lag matters, and makes the bonus wait for late data.
- [ ] Names the metrics: load per partition, replication lag, disk per node, late readings.

**Hints**

<details><summary>Hint 1</summary>

The average is 28,800 writes per second. Look at a clock: when exactly do 30 million bands send? What is the rate in that minute?
</details>

<details><summary>Hint 2</summary>

Try the key `quarter_hour`. Where do all writes of this moment go? Then try `band_id`. Which of the five patterns became hard?
</details>

<details><summary>Hint 3</summary>

A query that asks 200,000 partitions is slow no matter how good the partitioning is. Could you write the same reading a second time, under another key, for the few employers who need it?
</details>

**Reference outline**

<details><summary>Reference outline (open after your attempt)</summary>

1. **Numbers.** 30 M × 96 = 2.88 billion per day → 28,800/s. All within one minute: 500,000/s. Volume: 173 GB per day, 63 TB per year, 189 TB with three copies.
2. **Peak.** Each band waits a fixed random time between 0 and 10 minutes, derived from its id: 30 M / 600 s = **50,000/s**. A queue takes the readings and hides short disturbances. The live map (5 minutes old at most) counts the delay from the moment of arrival; agree on that with the product team, or use a 3-minute spread at 167,000/s.
3. **Nodes.** 50,000 × 3 copies / 3,000 = **50 nodes**, each with about 3.8 TB after one year. Writes and storage fit together well.
4. **Key.** Partition key `(band_id, month)`, hashed; sort key `reading_time`. One month is about 2,900 rows, 173 KB. The app's 30-day chart reads one or two partitions. Late readings simply land in the right place.
   - Rejected: `reading_time` first. All writes of a moment hit one partition.
   - Rejected: `city`. Only 1,000 values, very different in size, and a big city would be a hot partition.
5. **City sums.** A stream job adds up the readings per city and quarter hour and writes the totals every minute, 1,000 rows. Scatter-gather over all partitions every minute would be a permanent full scan.
6. **Whales.** Readings of people in an employer's programme are written a second time into a table with the key `(employer_id, bucket, day)`, `bucket = hash(band_id) % 32`. The largest employer has 200,000 × 96 × 30 = 576 million rows per month; for its overview, store daily totals per participant instead (6 million rows).
7. **Bonus.** Start the calculation two days after the end of the month, read from up-to-date replicas (quorum reads, see [lesson 08](../01-fundamentals/08_consistency_cap_and_consensus.md)), and list the bands with gaps.
8. **Placement.** 4,096 fixed partitions with a table "partition → 3 nodes" in different zones. From 50 to 60 nodes: 189 TB × 10/60 = **31.5 TB** move, 3.2 TB into each new node. At a throttled 50 MB/s per node that takes about 18 hours. `hash mod N` would move nearly everything.
9. **Lag.** The app chart may read any replica: a missing quarter hour hurts nobody. The bonus calculation may not.
10. **Monitoring.** Writes per partition (top 10), lag per replica, disk per node, queue length, number of bands without a reading for 24 hours.

Main trade-offs to mention:
- month buckets (bounded partitions) vs one partition per band (simpler queries, endless growth);
- writing whale data twice (storage, a second path) vs slow scatter-gather;
- longer random delay (cheaper cluster) vs a fresher live map.
</details>

**More practice:**

- [DynamoDB — Best practices for partition keys](https://docs.aws.amazon.com/amazondynamodb/latest/developerguide/bp-partition-key-design.html) — limits per partition, and how to spread writes.
- [Discord — How Discord stores trillions of messages](https://discord.com/blog/how-discord-stores-trillions-of-messages) — hot partitions in real life, and what helped.
- [Meta — Scaling services with Shard Manager](https://engineering.fb.com/2020/08/24/production-engineering/scaling-services-with-shard-manager/) — placing and moving shards for hundreds of applications.
