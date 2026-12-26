# SD-06 · Choosing the data stores for a parcel service

**Lesson:** [06 — Databases in system design](../01-fundamentals/06_databases_in_system_design.md) · ~45 min · Level: Core · updated: 2026-12-26 · [how to use the assignments](assignments.md)

**Prompt.** A parcel service moves **5 million parcels per day**. Each parcel is scanned about **10 times** on its way (depot, truck, doorstep). You choose where the data lives and how it is laid out. Assume 1 day ≈ 10⁵ s and a peak of 3 × the average.

| Access pattern | Volume per day | Needs |
|---|---|---|
| Store a scan event (about 200 bytes) | 50 million | never lost; hand scanners are sometimes offline and send late, or twice |
| Tracking page: status and history of one parcel | 30 million | under 100 ms; a new scan visible within 1 minute |
| Merchant portal: "my parcels of the last 30 days", filter by status | 2 million | under 500 ms |
| Customer service: find a parcel by recipient name and postcode | 200,000 | under 1 s |
| Monthly invoice per merchant | once a month | exact |
| Delivery times per region, over two years | a few analysts | minutes are fine |

Scans must be online for **90 days** and archived for **7 years**.

**Deliver:**
- the rates and sizes, computed;
- one table: access pattern → store → key or index;
- how a scan is written, including late and duplicate scans;
- what you denormalise and how it stays right;
- pooling and replicas;
- what you deliberately do *not* add yet, and the number that would change your mind;
- what the next step is when volume triples.

**Rubric — a strong answer:**

- [ ] Computes 500 scans/s on average and 1,500/s at peak, 10 GB per day, 900 GB online, and about 26 TB for the archive.
- [ ] Sees that one relational primary can hold this, but without much headroom if every scan causes several row writes.
- [ ] Makes scan writes **idempotent** with a natural key, and ignores a late scan when it updates the current status.
- [ ] Keeps the current status on the parcel row (denormalised), so lists don't need the scan table.
- [ ] Names each index and the query it serves, and counts its write cost.
- [ ] Partitions the scan table by time, so that deleting old data is a cheap drop.
- [ ] Sends analysts to a separate analytical copy, not to the primary.
- [ ] Justifies every extra store, or explains why there is none.
- [ ] Gives a trigger and a shard key for later (parcel number), and says which queries that key makes harder.

**Hints**

<details><summary>Hint 1</summary>

Write down how many *row changes* one scan causes: the event, the parcel's status, each index. Multiply by 1,500. How close is that to "a few thousand writes per second"?
</details>

<details><summary>Hint 2</summary>

A scanner was offline in a tunnel. Its scan "loaded on truck, 09:10" arrives after "delivered, 11:30". What must your `UPDATE` check?
</details>

<details><summary>Hint 3</summary>

Six access patterns do not need six databases. Which two patterns would really hurt the main database if they ran on it?
</details>

**Reference outline**

<details><summary>Reference outline (open after your attempt)</summary>

1. **Numbers.** 50 M scans per day = 500/s, peak 1,500/s. Tracking 300/s, peak 900/s. 50 M × 200 B = 10 GB per day → 900 GB for 90 days, 3.65 TB per year, 25.6 TB in 7 years (before compression).
2. **Main store: one relational database.** Money (invoices), relations (merchant, parcel, scan) and several kinds of filters all ask for SQL.
   - `parcels(tracking_no PK, merchant_id, recipient, postcode, status, status_at, created_at)`
   - `scans(tracking_no, scanned_at, scanner_id, event, depot)`, primary key on the first three columns, partitioned by day.
3. **Write path.** Scanners send batches to an ingest endpoint. Per scan:
   - `INSERT … ON CONFLICT DO NOTHING`: a repeated scan has the same key and changes nothing.
   - `UPDATE parcels SET status = …, status_at = :t WHERE tracking_no = … AND status_at < :t`: a late scan can't move the status backwards.
   - That is two row writes per scan, 3,000/s at peak, near the limit of one node. Insert in batches of 50–100 rows, and put a queue in front to flatten the peak ([lesson 09 — message queues and streaming](../01-fundamentals/09_message_queues_and_streaming.md)). "Visible within one minute" allows it.
4. **Indexes.** `scans` primary key serves the tracking history. `parcels(merchant_id, created_at)` serves the portal. `parcels(postcode, recipient)` serves customer service: 6 searches per second at peak don't justify a search engine.
5. **Reads.** Two replicas: portal, customer service and tracking pages read there; a few seconds of lag fit into the one-minute promise. A cache with a 30 s TTL takes repeated tracking lookups. Check lag, and route away from a replica that is more than 30 s behind.
6. **Analytics and archive.** Each night, export yesterday's partition as columnar files to object storage. Analysts query those files. They are also the 7-year archive. After 90 days, drop the partition: a metadata change instead of deleting 50 million rows.
7. **Invoices.** Run them from the primary data of the closed month, on a replica that has caught up, and store the result as rows. A sent invoice never changes.
8. **Pooling.** 40 app servers with 50 threads each could open 2,000 connections. A pooler reduces them to a few dozen.
9. **Not added yet.** Search engine (trigger: fuzzy search or > 100 searches/s), wide-column store or sharding (trigger: sustained peak above about half of what the primary was measured to handle).
10. **Volume × 3.** 4,500 scans per second and 2.7 TB online. First move `scans` out of the relational database into a store partitioned by `tracking_no`; `parcels` stays. That is the smallest cut, because scans are append-only and are read by one key. Merchant and customer-service queries only need `parcels`.

Main trade-offs to mention:
- one database (simple, transactional) vs a special store for scans (more headroom, two systems to run);
- a queue in front (smooth, delayed) vs direct writes (fresh, fragile at peak);
- status on the parcel row (fast lists) vs deriving it from scans (always right, slow).
</details>

**More practice:**

- [PostgreSQL docs — Table partitioning](https://www.postgresql.org/docs/current/ddl-partitioning.html) — how partitions are declared, pruned and dropped.
- [Azure Architecture Center — data store overview](https://learn.microsoft.com/en-us/azure/architecture/guide/technology-choices/data-store-overview) — a vendor's own decision guide; try it on the table above.
- [Databases A-series](../../02-core-cs/01-databases/README.md) — SQL assignments, if the schema part felt slow.
