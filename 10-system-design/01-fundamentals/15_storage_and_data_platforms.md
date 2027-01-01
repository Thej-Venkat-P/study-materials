# Storage and data platforms — where files live, and how millions of them become answers

**10 · System design › Fundamentals · Lesson 15** · ~85 min · Level: Core · Prerequisites: [Indexes and query performance](../../02-core-cs/01-databases/10_indexes_and_query_performance.ipynb), [Replication, sharding and scaling](../../02-core-cs/01-databases/15_replication_sharding_and_scaling.md), [lesson 05 — CDN and edge](05_cdn_and_edge.md) · updated: 2026-12-26

> **Assignment:** [SD-15 · One data platform for a supermarket chain](../03-assignments/SD-15_storage_and_data_platforms.md).

## What you'll learn

- Choose between **block**, **file** and **object** storage.
- Design the **upload and download of large files** without sending them through your servers.
- Compare **replication** with **erasure coding** in numbers, and explain why neither is a backup.
- Say why **OLTP** and **OLAP** are kept apart, and why analytics uses **columnar files**.
- Distinguish **warehouse, lake and lakehouse**, and explain what an **open table format** (Iceberg, Delta Lake) adds to a folder of files.
- Pick **partitions and file sizes**, and recognise the small-files problem.
- Plan the pipeline (**ETL or ELT**), governance and cost.

## Big picture

Three ways to store your things:
- **Block storage** is an empty room that you rent. You build your own shelves, and only you have the key. Fast, flexible, all the work is yours.
- **File storage** is a shared filing cabinet with drawers and folders. Several people open it at the same time.
- **Object storage** is a cloakroom. You hand in a coat and get a ticket. With the ticket you get the *whole* coat back. You can't sew on a button while it hangs there; you can only hand in a new one. In return the cloakroom never gets full, and it is cheap.

The second half of the lesson is about another difference. A shop's till must record one sale in milliseconds. The head office wants to know which products sold best in three years. Both need "the sales data", but they need it stored in opposite ways.

**Running example.** *AeroCheck* inspects wind turbines with drones.

| Assumption | Value |
|---|---|
| Flights | 2,000 per day |
| Photos and video | 5 GB per flight → **10 TB per day**, 3.65 PB per year |
| Sensor readings (vibration, wind, position) | 10 per second during 30 minutes → 36 million rows per day, 200 bytes each |
| Users | technicians look at photos of one turbine; analysts search for patterns over years |

```mermaid
flowchart LR
    D["Technician's laptop<br/>after the flight"] -- "photos, video" --> O[("Object storage")]
    D -- "flight record" --> P[("Relational database<br/>OLTP")]
    D -- "sensor file" --> O
    P -- "changes" --> E["Pipeline"]
    O --> E
    E --> T[("Columnar tables<br/>OLAP")]
    T --> A["Analysts and reports"]
    O --> C["CDN"] --> V["Technicians and customers"]
```

## 1. Block, file and object storage

| | **Block** | **File** | **Object** |
|---|---|---|---|
| You see | a raw disk | folders and files | a flat list: key → bytes + metadata |
| Access | from **one** machine (normally) | many machines, over the network | everybody, over HTTP |
| Change a part | yes, any block | yes | **no**, replace the whole object |
| Latency | below 1 ms to a few ms | a few ms | tens of ms for the first byte |
| Size limit | you choose a disk size | large | practically none |
| Price per GB | high | high | **low** |
| Typical use | databases, operating systems | shared folders, old software that needs a file path | photos, video, backups, data lakes |

**How to decide.** Does a database need it? Block. Must several machines edit the same files through a normal path? File. Everything else that is written once and read many times: object.

Two properties of object storage surprise beginners. First, there are no real folders: `turbine-88/2026/12/photo-1.jpg` is one long key, and "renaming a folder" means copying every object. Second, it is no longer "eventually consistent" as old books say. After a successful write to Amazon S3, every reader [sees the new object at once](https://docs.aws.amazon.com/AmazonS3/latest/userguide/Welcome.html).

**Don't put large files into the database.** A 5 MB photo in a table makes backups, replication and memory suffer. Store the bytes in object storage, and in the database one row: key, size, type, checksum, owner, status.

## 2. Uploading and downloading large files

The simple design sends the file through your application: laptop → server → storage. For AeroCheck this is 10 TB ÷ 10⁵ s = 100 MB per second on average, 300 MB at peak. The servers would be busy copying bytes, and a connection that breaks at 98 % starts from zero.

The better design: your server only gives *permission*, and the client talks to the storage directly. The permission is a **signed URL** (also "presigned"): an address with an expiry time and a signature, valid for exactly this operation on exactly this key.

```mermaid
sequenceDiagram
    participant L as Laptop
    participant A as API
    participant S as Object storage
    participant W as Worker
    L->>A: I want to upload flight 731, 5 GB
    A->>A: check rights and size, save row "uploading"
    A-->>L: upload ID, signed URLs for the parts
    par several parts at the same time
        L->>S: PUT part 1
        L->>S: PUT part 2
    end
    L->>A: finished, list of parts with checksums
    A->>S: complete the multipart upload
    S-->>W: event "object created"
    W->>W: scan, create previews
    W->>A: status "ready"
```

The details that matter:
- **Multipart upload.** The file is cut into parts that travel in parallel. If one fails, only this part is repeated. With 16 MB parts, 5 GB are 313 parts; on a 50 Mbit/s line a lost part costs under 3 seconds instead of up to 13 minutes. AWS recommends multipart from 100 MB. S3 allows [10,000 parts](https://docs.aws.amazon.com/AmazonS3/latest/userguide/qfacts.html) and, since December 2025, objects of [up to 50 TB](https://aws.amazon.com/about-aws/whats-new/2025/12/amazon-s3-maximum-object-size-50-tb).
- **Checksum.** The client sends one with each part. The storage compares it, so damaged bytes are refused.
- **The row comes first.** "Uploading → processing → ready" lets you find uploads that were never finished. A lifecycle rule deletes incomplete parts after some days; otherwise you pay for them for ever.
- **Never overwrite.** Use a new random key for each version. Then caches can't serve an old photo, and two uploads can't destroy each other.
- **Download** works the same way: check the right, then return a short-lived signed URL, usually through a CDN ([lesson 05](05_cdn_and_edge.md)).

## 3. Durability: copies or arithmetic

**Durability** is the probability that your data still exists. **Availability** is the probability that you can read it *right now*. A disk in a cupboard is durable but not available. S3 is [designed for](https://docs.aws.amazon.com/AmazonS3/latest/userguide/DataDurability.html) 99.999999999 % durability ("eleven nines") and 99.99 % availability per year.

Disks fail every day, so data must be stored redundantly.
- **Replication:** keep three complete copies on different machines. Simple, reads are fast, but it needs three times the space.
- **Erasure coding:** cut the data into *k* pieces and compute *m* additional **parity** pieces. Any *k* of the *k + m* pieces are enough to rebuild everything. The simplest case is k = 2, m = 1: store A, B and A ⊕ B (exclusive or). If A is lost, B ⊕ (A ⊕ B) gives A back.

Compare them for one year of AeroCheck photos. For the last column, assume that each piece is lost with a probability of 1 % before it can be repaired, independently of the others:

| Scheme | Survives the loss of | Space for 3.65 PB | Probability of losing the data |
|---|---|---|---|
| 3 copies | 2 pieces | 11.0 PB (3.0 ×) | 1 in 1,000,000 |
| 6 + 3 pieces | 3 pieces | 5.5 PB (1.5 ×) | 1 in 830,000 |
| 10 + 4 pieces | 4 pieces | 5.1 PB (1.4 ×) | 1 in 5,400,000 |

About the same safety for half the space. That is why large stores use it. Facebook described in 2014 how its [f4 system](https://www.usenix.org/conference/osdi14/technical-sessions/presentation/muralidhar) cut the space for older photos and videos from 3.6 to 2.1 times the original size, with a 10 + 4 code. The price: writing needs computation, and repairing one lost piece means reading *k* others over the network. So hot, small data is often replicated, and large, cool data is erasure-coded. You rarely build this yourself, but you should know why object storage is cheap. [Case study 22](../02-case-studies/22_object_storage.md) calculates the durability, and shows why 10 + 4 doesn't survive the loss of one of three zones, but 10 + 8 does.

**Neither is a backup.** If a program deletes a file by mistake, all copies are deleted, perfectly in sync. Against mistakes and ransomware you need **versioning**, a copy in another account, and a rehearsed restore.

## 4. OLTP and OLAP: two opposite jobs

| | **OLTP** (transaction processing) | **OLAP** (analytical processing) |
|---|---|---|
| Question | "show flight 731" | "average vibration per turbine type, by month" |
| Touches | a few rows, all columns | millions of rows, few columns |
| Writes | many small ones | large batches |
| Target | milliseconds, thousands at once | seconds, a few at once |
| Stored by | **row** | **column** |

Running an analyst's query on the production database is a classic incident: it reads for minutes, pushes the useful pages out of memory, and every technician waits. A read replica helps for small reports. For more, copy the data into a system built for it.

**Why columns?** A row store writes flight 731 completely, then flight 732 completely. To average one column it must read everything. A column store writes all vibration values together, then all wind values together. The query reads only what it needs. And similar values next to each other compress very well.

## 5. Columnar files

[Parquet](https://parquet.apache.org/docs/overview/) is the common open file format. A file consists of **row groups** (for example 128 MB of rows), and inside each group every column is stored separately. The end of the file holds statistics: the smallest and the largest value of each column in each group.

Take the question: *average vibration per turbine in April*. One year has 13.1 billion rows, 2.6 TB. Assume 20 columns of equal size and 4:1 compression.

| Step | Data left to read |
|---|---|
| Read everything as rows | 2,628 GB |
| Only the partition "April" (section 7), 30 days | about 216 GB |
| Only 3 of 20 columns | 32 GB |
| Compressed 4:1 | **8 GB** |

That is **324 times less**. At 500 MB per second, one machine needs 16 seconds instead of 88 minutes. And if the query asks for *one* turbine and the rows are sorted by turbine, the statistics let the reader skip most row groups as well.

**When is Parquet wrong?** When you look for single rows by key, or change single rows often. The file can't be edited; it must be rewritten.

## 6. Warehouse, lake, lakehouse

- A **data warehouse** is a database for analytics (BigQuery, Snowflake, Redshift). You load clean, structured tables. It is fast and comfortable, with transactions and permissions. The classic drawback: the data sits in the vendor's own format.
- A **data lake** is object storage full of files of any kind: raw logs, images, Parquet. Cheap, open, and every tool can read it. The drawback: a folder is not a table. While a job replaces 200 files, a reader sees half old and half new data. Without care, the lake becomes a swamp.
- A **lakehouse** keeps the open files on cheap storage and adds a layer that makes them behave like database tables. The idea is laid out in a [paper from 2021](https://www.cidrdb.org/cidr2021/papers/cidr2021_paper17.pdf).

This layer is an **open table format**: a specification of *metadata files* that say which data files belong to the table right now. The two best-known ones are **Apache Iceberg** and **Delta Lake**. This is Iceberg's structure:

```mermaid
flowchart TD
    K["Catalogue<br/>flights → current metadata"] --> M["Metadata file<br/>schema, partitions, snapshots"]
    M -. "snapshot 41, yesterday" .-> L1["Manifest list 41"]
    M -- "snapshot 42, now" --> L2["Manifest list 42"]
    L1 --> F1["Manifest A<br/>files + statistics"]
    L2 --> F1
    L2 --> F2["Manifest B<br/>files + statistics"]
    F1 --> D1["Data files 1 to 200"]
    F2 --> D2["New data files 201 to 210"]
```

Writing works like this: write the new data files, write new metadata that lists old plus new files, then let the catalogue switch **one pointer** to the new metadata, in which snapshot 42 is the current one. Before the switch nobody sees the new files, afterwards everybody sees all of them. If two writers finish at the same time, only one pointer change succeeds; the other writer checks for conflicts and tries again.

From this single idea follow the features you name in an interview:
- **atomic changes** (transactions) on top of plain files;
- **time travel**: query the table as it was yesterday, or undo a bad load;
- **schema changes** without rewriting: add or rename a column in the metadata;
- **fast planning**: the statistics are in the manifests, so the engine doesn't have to list a million objects;
- **row-level deletes and updates**, by rewriting files or by marking rows as deleted;
- **many engines, one copy**: Spark, Flink, Trino, DuckDB and warehouses read the same table.

Delta Lake reaches the same goals with an ordered transaction log in a folder next to the data. The choice follows your tools more than the features. State of things as of December 2026: Iceberg's [specification](https://iceberg.apache.org/spec/) versions 1 to 3 are adopted and version 4 is in development. Delta tables can publish Iceberg metadata too ([UniForm](https://docs.delta.io/latest/delta-uniform.html)), and warehouses work with open tables (Snowflake supports Iceberg version 3 [since May 2026](https://docs.snowflake.com/en/release-notes/2026/other/2026-05-07-iceberg-v3-ga)). The borders are disappearing.

**What would you choose?**

| Situation | Choice |
|---|---|
| Small team, structured data, reports | a managed warehouse, or even PostgreSQL below some 100 GB |
| Petabytes, several engines, machine learning on raw files | a lakehouse |
| Only an archive of raw files | object storage with good key names; add tables when somebody has a question |

## 7. Partitioning and file sizes

**Partitioning** groups rows into separate sets of files, by day for example, so that a query on March never opens April. (This is not sharding: all files are in the same storage, nothing is spread over servers.) Choose a column that nearly every query filters on, with few distinct values.

AeroCheck's sensor data is 7.2 GB per day raw, 1.8 GB compressed. Partition by day: about four files of 500 MB. Good. Partition by day **and turbine**? With 2,000 flights, each day then has up to 2,000 partitions of about 1 MB. Bad. Sort by turbine *inside* the day instead. The Delta documentation gives a [rule of thumb](https://docs.delta.io/latest/best-practices.html): at least 1 GB per partition.

**The small-files problem.** Opening an object costs tens of milliseconds, no matter how small it is. If every flight writes one file per minute, that is 60,000 files of 30 KB per day, 22 million per year. A query spends its time opening files, and the metadata grows until planning is slow. Aim for files of **100 MB to 1 GB** (Iceberg's default target is 512 MB). The cure is **compaction**: a regular job that rewrites many small files into few large ones.

| Too small | Too large |
|---|---|
| time is lost opening files | one file can't be read well in parallel |
| huge metadata | changing one row rewrites a lot |

**Iceberg's *hidden partitioning*** avoids a common trap. The table knows "partition = day of `flight_time`", so a query that filters on `flight_time` is fast automatically. In older systems the analyst had to remember an additional column, and forgot it.

## 8. ETL or ELT: getting the data in

**ETL** (extract, transform, load) cleans the data *before* loading it. **ELT** loads the raw data first and transforms it *inside* the platform with SQL. Today ELT is the usual choice: storage is cheap, the raw data stays available, and after a bug you repeat the transformation instead of asking the source again. ETL remains right when raw data must not enter the platform at all, for example names that have to be removed first.

Most platforms organise tables in three layers, often called bronze, silver and gold:

```mermaid
flowchart LR
    S["Sources"] --> B["Raw<br/>as delivered, append-only"]
    B --> C["Cleaned<br/>types, no duplicates"]
    C --> G["Business<br/>metrics people use"]
    G --> R["Reports, models"]
```

Rules that save nights:
- **Make every step repeatable** (idempotent). A job that fails halfway and runs again must not count flights twice: replace a whole partition, or merge by key.
- **Take changes from the database's log** (change data capture, [lesson 09 — Message queues and streaming](09_message_queues_and_streaming.md)), not with a nightly `SELECT *`, which misses deleted rows.
- **Test the data**, not only the code: row counts, missing values, "no flight longer than 24 hours". Stop the pipeline when a test fails. Yesterday's correct report is better than today's wrong one.
- **Agree on a data contract** with the team that owns the source: which columns, which meaning, how changes are announced.

How often should it run? Once a day is simplest. Streaming is the topic of [lesson 16](16_batch_and_stream_processing.md).

## 9. Governance and cost

**Governance** answers: what do we have, who may see it, where does it come from, when must it go?
- A **catalogue** lists tables with owner, meaning and quality. **Lineage** shows which report depends on which source.
- **Access** by role, with filters on rows and masks on columns ([lesson 14](14_security_fundamentals.md)). Analysts seldom need names.
- **Deletion** is harder than it looks. Files are immutable and old snapshots still contain the row. "Delete customer 42" means: delete or mark the rows, compact the files, **expire the old snapshots**, and think of the raw layer and the backups. It is easier to keep personal data in one small table and to use a random key everywhere else.

**Cost.** Let's assume $0.02 per GB and month for normal object storage and $0.002 for an archive class. (Look up real prices; the *ratio* is what matters.) One year of photos, 3.65 PB:

| Plan | Per month |
|---|---|
| Everything in the normal class | $73,000 |
| 30 days normal ($6,000), then archive ($6,700) | **$12,700** |

A **lifecycle rule** does this automatically. The catch: archives can take hours to answer (Amazon's coldest class [9 to 48 hours](https://docs.aws.amazon.com/AmazonS3/latest/userguide/glacier-storage-classes.html)), charge for reading, and have a minimum storage time. So keep small previews in the normal class.

For tables, storage is cheap and **computing** is expensive. Typical waste: queries that scan all years, clusters that run all night for nobody, reports that nobody opens. Leaving a cloud provider also costs money: outgoing traffic is charged per GB.

## Visualize it

Where does a new piece of data go? Walk through the questions from the top.

```mermaid
flowchart TD
    A{"Large file, like a photo,<br/>video or backup?"} -- yes --> O["Object storage<br/>+ a row with its key"]
    A -- no --> B{"Single records, read and<br/>changed by key, in ms?"}
    B -- yes --> P["OLTP database<br/>on block storage"]
    B -- no --> C{"Questions over<br/>many rows?"}
    C -- no --> Z["Raw files in object storage,<br/>with an expiry date"]
    C -- yes --> D{"Several engines, raw files<br/>or petabytes?"}
    D -- no --> W["Warehouse"]
    D -- yes --> L["Lakehouse tables<br/>on object storage"]
```

**Reading the diagram:** the first two questions are about *access*, not about size. One data set often goes to two places: a flight record lives in the OLTP database for the technician and, a few minutes later, as a row in a columnar table for the analyst. The copy is intended. The OLTP database stays the source of truth.

## Common mistakes

- **Sending large files through the application servers.** Use signed URLs and multipart uploads.
- **Photos in a relational database.** Store the key, not the bytes.
- **"We have three copies, so we need no backup."** Copies repeat the deletion. Use versioning and a separate copy.
- **Reports on the production database.** One heavy query slows down every user.
- **Partitioning by a column with many values** (user, turbine, second). It creates millions of tiny files.
- **No compaction.** A stream that writes every minute makes the table slower each week.
- **A lake without owners.** Files that nobody can explain are a cost and a legal risk.
- **A big-data platform for 50 GB.** One PostgreSQL server, or DuckDB on a laptop, is faster and almost free.

## Interview corner

**Q1. Block, file or object storage for user photos?**

<details><summary>Answer</summary>

Object storage. Photos are written once, read often and never changed in part. Object storage is cheap, practically unlimited, very durable and reachable over HTTP, so clients can upload and download directly with signed URLs and a CDN can sit in front. The database keeps the key and the metadata. Block storage would tie the photos to one machine, and file storage costs more without a benefit here.
</details>

**Q2. How does a 5 GB upload survive a bad connection?**

<details><summary>Answer</summary>

With a multipart upload. The API checks the rights, creates an upload and returns signed URLs for the parts. The client sends parts of, say, 16 MB in parallel, each with a checksum, and repeats only the ones that failed. It can continue after a restart by asking which parts have arrived. At the end the API completes the upload, and the file becomes visible as one object. A lifecycle rule removes uploads that nobody finished.
</details>

**Q3. Why is erasure coding cheaper than replication, and when would you not use it?**

<details><summary>Answer</summary>

A 6 + 3 code survives the loss of any 3 pieces with 1.5 times the space; three copies survive 2 losses with 3 times the space. But small writes must update parity, and rebuilding one piece reads six others. For small, hot data with many changes, like a database, replication is better: a read needs one machine, and each copy can serve requests.
</details>

**Q4. Why are analytical databases columnar?**

<details><summary>Answer</summary>

Analytical queries read many rows but few columns. In a column layout only these columns are read from disk. Values of one column are similar, so they compress well, and the CPU can process them in batches. Minimum and maximum values per block allow whole blocks to be skipped. The price: reading or changing a single complete row touches many places, so OLTP systems stay with rows.
</details>

**Q5. What does Iceberg or Delta Lake add to Parquet files in a bucket?**

<details><summary>Answer</summary>

A definition of which files *are* the table at this moment. Each change writes new files and new metadata and then switches one pointer atomically. That gives transactions, consistent reads during writes, time travel, schema changes, row-level deletes and quick planning with statistics instead of listing the bucket. And different engines can share the same table. In return somebody must run the maintenance: compaction, expiring snapshots, removing orphaned files.
</details>

**Q6. A query on your lake got ten times slower within half a year, but the data only doubled. What happened?**

<details><summary>Answer</summary>

My first suspect is small files: a streaming job has written files every minute and nobody compacts them. I check the number and size of files per partition and the planning time. Other candidates: a query without a filter on the partition column, data that is no longer sorted, so statistics don't help, and thousands of old snapshots or delete files that must be merged while reading. Compaction, sorting and expiring snapshots fix most of it.
</details>

## Exercises

### Exercise 1 — choose the storage (easy)

Which type of storage do you take for: (a) the data directory of PostgreSQL; (b) 40 million scanned invoices as PDF; (c) a rendering farm in which 50 machines read and write the same project folder; (d) nightly database backups, kept for seven years?

<details><summary>Solution</summary>

- (a) **Block.** Small random writes with low latency from one machine.
- (b) **Object.** Written once, read by key. The key goes into a database row.
- (c) **File.** Many machines, normal paths, partial changes.
- (d) **Object**, archive class after 30 days, in a separate account, with a lock against deletion.
</details>

### Exercise 2 — space and safety (easy)

You store 800 TB. Compare three copies with an 8 + 3 erasure code: how much raw space does each need, and how many lost pieces does each survive? How much data must be read to rebuild one lost piece of 100 MB?

<details><summary>Solution</summary>

- Three copies: 2,400 TB, survives the loss of 2 copies. Rebuild: read 100 MB from one other copy.
- 8 + 3: 800 × 11 ÷ 8 = **1,100 TB**, survives the loss of any 3 pieces. Rebuild: read 8 pieces, **800 MB**.

Less than half the space and more safety, paid for with eight times the repair traffic.
</details>

### Exercise 3 — partition this table (medium)

A web shop collects 500 million page events per day, 300 bytes each, compressed 6:1 in Parquet. Typical question: "clicks on product X in the last 14 days". There are 2 million products. Compare the partitioning by hour, by day, and by day and product. What do you recommend, and what else do you do for the typical question?

<details><summary>Solution</summary>

Per day: 500 M × 300 bytes = 150 GB raw, **25 GB** compressed.
- **Day:** 25 GB, about 50 files of 500 MB. 14 partitions for the question. Good.
- **Hour:** about 1 GB per partition, two files. Possible, useful only if people often ask for single hours.
- **Day and product:** up to 2 million partitions per day of 12.5 KB on average. Impossible.

Recommendation: partition by day, **sort by product** inside each day. Then the statistics show which of the 50 files can contain product X: one or two. The query reads about 14 files instead of 700.
</details>

### Exercise 4 — design it for a radio archive (hard)

A radio station wants to put 60 years of broadcasts online: 500,000 recordings, 200 MB each, plus 100 new ones per day. Editors search by date, topic and speaker. Listeners play about 20,000 recordings per day, mostly new ones and a few famous old ones. Once a month, management asks which topics were heard most. Design storage, upload, playback and analysis, with numbers.

<details><summary>Solution</summary>

- **Volume:** 500,000 × 200 MB = **100 TB** plus 20 GB per day. Object storage. The original goes to the archive class (about 100 TB × $0.002 per GB = $200 per month, with the prices assumed in section 9). A compressed listening copy of about 50 MB stays in the normal class: 25 TB, $500 per month.
- **Upload:** signed multipart URLs, checksum, row with status, a worker that creates the listening copy and a transcript.
- **Search:** metadata (date, speaker, topic) in a relational database. 500,000 rows are small. Full text of the transcripts: [lesson 17](17_search_systems.md) — search systems.
- **Playback:** the API checks the rights and returns a signed CDN URL. The player asks for ranges of the file, so jumping to minute 40 loads only that part. 20,000 × 50 MB = 1 TB per day at most, and the CDN answers most of it.
- **Analysis:** each play is an event, 20,000 per day. That is 7.3 million rows per year. No lakehouse needed: a table in PostgreSQL, or Parquet files with DuckDB. Saying "this is small" is part of the right answer.
- **Safety:** versioning, a second copy in another account, and a yearly test in which 100 recordings are restored.
</details>

## Recap

- Block for databases, file for shared folders, object for everything large that is written once.
- Large files bypass your servers: signed URLs, parts, checksums, a status row.
- Erasure coding gives the safety of three copies for about half the space. Neither replaces a backup.
- Keep OLTP and OLAP apart: rows for single records, columns for questions over many rows.
- A table format turns files into a table by switching one pointer: transactions, time travel, schema changes.
- Partition by a column with few values, aim for files of 100 MB to 1 GB, and compact.
- Load raw data first, transform repeatably, test the data, and give every data set an owner and an expiry date.

## Go deeper

- [Designing Data-Intensive Applications](https://dataintensive.net/) — chapter 3 of the first edition explains row and column storage better than any other text.
- [Lakehouse: A New Generation of Open Platforms that Unify Data Warehousing and Advanced Analytics (CIDR 2021)](https://www.cidrdb.org/cidr2021/papers/cidr2021_paper17.pdf) — the reasons behind the architecture, and what it needs to be as fast as a warehouse.
- [Apache Iceberg — Table spec](https://iceberg.apache.org/spec/) — snapshots, manifests and commits in full detail.
- [Apache Parquet — Overview](https://parquet.apache.org/docs/overview/) — row groups, column chunks, pages and statistics.
- [f4: Facebook's Warm BLOB Storage System (OSDI '14)](https://www.usenix.org/conference/osdi14/technical-sessions/presentation/muralidhar) — erasure coding in a real photo store, with measurements.
- [Amazon S3 — Multipart upload overview](https://docs.aws.amazon.com/AmazonS3/latest/userguide/mpuoverview.html) — how parts, checksums and incomplete uploads work in practice.

**Next:** [lesson 16 — Batch and stream processing](16_batch_and_stream_processing.md).
