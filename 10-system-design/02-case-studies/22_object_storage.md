# Object storage — build your own S3, in which a broken disk is nothing special

**10 · System design › Case studies · Lesson 22** · ~120 min · Level: Stretch · Prerequisites: [storage and data platforms](../01-fundamentals/15_storage_and_data_platforms.md), [replication and partitioning](../01-fundamentals/07_replication_partitioning_consistent_hashing.md), [key–value store](03_distributed_key_value_store_and_cache.md), [distributed message queue](21_distributed_message_queue.md) · updated: 2027-01-02

> **Before you read:** take 45 minutes and design a service with four calls: put, get, delete, list. It must keep 100 PB, and nobody may ever lose a file. Where does each byte go, and how do you find it again?

## What you'll learn

- Separate the **metadata** ("where is it?") from the **data** ("what is in it?"), and explain why every large store does this.
- Pack millions of small objects into large **containers**, so that disks can follow.
- Calculate **parity** by hand, and choose an **erasure code** that survives the loss of a data centre.
- Estimate **durability**, and say honestly what such a number doesn't contain.
- Build multipart uploads, listing by prefix, versions and **delete markers**.
- Delete safely: why a **garbage collector** can destroy living data, and how to prevent it.
- Plan **repair** and **scrubbing**, the work that really keeps the data alive.

## Big picture

Think of the cloakroom of a large theatre. You give your coat and get a number. You don't know where the coat hangs, and you don't need to. The staff may move it to another rail as long as the book behind the counter says where it is. The book is small and must always be right. The rails are large and simple.

An object store works in the same way. The book is the **metadata store**: a database with one row per object. The rails are the **data nodes**: servers full of disks that store blocks of bytes and know nothing about file names, users or folders.

[Lesson 15](../01-fundamentals/15_storage_and_data_platforms.md) showed how to *use* object storage and named the two ways to protect data, copies and erasure coding. Here we build the inside. Amazon doesn't publish the full design of S3. Where it has published something, we link it; the rest is our own design, which follows the same principles.

What makes this system special:

| Property | Consequence |
|---|---|
| An object is written once and never changed | no locks on data, copies can't disagree, caches are easy |
| There are far more objects than disks | disks fail every few days, so repair is normal operation, not an emergency |
| A disk has 20 TB, but makes only about 120 random reads per second | the number of disk movements is more precious than the space |
| The promise is "never lost" | the rare errors matter: damaged bits, bugs, a wrong delete |

## 1. Requirements

**Questions you would ask first,** with the answers we assume:

| Question | Answer |
|---|---|
| How much data, and how large are the objects? | 100 PB after about three years; 1 MB on average, from 1 KB to 50 TB |
| How often is something read? | ten reads per write |
| What must survive? | the loss of a whole data centre (a **zone**) and of two more disks at the same time |
| After a successful upload, may a reader see the old state? | no, never |
| Can an object be changed in the middle? | no, only replaced as a whole |
| One region or several? | one region with three zones |

**Functional requirements**

1. `PUT`, `GET` (also a part of the object), `DELETE`, `LIST` by prefix.
2. Upload large objects in parts.
3. Optional per bucket: keep old versions.
4. Rules that move or delete objects after some days (**lifecycle**).
5. Signed addresses for users without an account.

**Non-functional requirements**

- **Durability:** designed for a loss of less than one object in 100 billion per year.
- **Consistency:** a `GET` or `LIST` after a successful `PUT` shows the new object.
- **Latency:** first byte in less than 100 ms at p99 for small objects.
- **Cost:** less than two bytes on disk for each byte of the user.

**Out of scope:** bills, user accounts and rights in detail, queries inside of files, copies in other regions ([lesson 20](../01-fundamentals/20_multi_region_systems.md)).

## 2. Estimates

One day ≈ 10⁵ s, peak = 3 × average, decimal units.

| Quantity | Calculation | Result |
|---|---|---|
| New data | 100 TB per day ÷ 10⁵ s | 1 GB/s, 3 GB/s at peak |
| `PUT` | 1 GB/s ÷ 1 MB | 1,000/s, **3,000/s at peak** |
| `GET` | ten times as many | 10,000/s, **30,000/s at peak**, 240 Gbit/s |
| Data after 1,000 days | 100 TB × 1,000 | **100 PB** |
| Objects after 1,000 days | 1,000/s × 10⁵ × 1,000 | **100 billion** |
| Metadata | 100 billion × 500 bytes | **50 TB**, 150 TB with three copies |

How many disks? Assume disks of 20 TB, filled to 80 %, so 16 TB each, and 36 disks per server.

| Protection | Bytes on disk per user byte | On disk | Disks | Servers |
|---|---|---|---|---|
| three copies | 3.0 | 300 PB | 18,750 | 521 |
| 10 + 4 (explained in 6.3) | 1.4 | 140 PB | 8,750 | 244 |
| 10 + 8 (our choice) | 1.8 | 180 PB | **11,250** | **313** |

**What the numbers decide**

- **The metadata is a large database of its own.** 50 TB with 100 billion rows don't fit on one machine. And `LIST` needs the rows in the order of their names.
- **7,500 disks fewer** than with three copies. This pays for a lot of complicated software.
- **A disk fails every three days.** With a failure rate of 1 % per year, 11,250 disks give 112 failures. Nobody should get up at night for this.
- **The average object is 1 MB, but most objects are smaller.** Writing a file of 20 KB in 18 pieces would move 18 disk heads for almost nothing. So small objects must be packed.

## 3. API

```text
PUT    /{bucket}/{key}                     body; x-checksum: …      → 200 { version_id, etag }
         If-None-Match: *                  only if the key doesn't exist yet, otherwise 412
         If-Match: "etag"                  only if nobody has changed it meanwhile
GET    /{bucket}/{key}?version_id=…        Range: bytes=0-1048575   → 206, a part of the object
HEAD   /{bucket}/{key}                     only size, checksum, time
DELETE /{bucket}/{key}?version_id=…
GET    /{bucket}?prefix=photos/2026/&delimiter=/&after=…            → at most 1,000 entries

POST   /{bucket}/{key}?uploads             → { upload_id }          multipart: start
PUT    /{bucket}/{key}?upload_id=…&part=7  body                     → { etag }
POST   /{bucket}/{key}?upload_id=…         [ { part, etag }, … ]    → 200, the object exists now
DELETE /{bucket}/{key}?upload_id=…         give up
```

Three details:

- **Nothing is visible before the last byte is safe.** A reader sees the old object or the new one, never a mixture.
- **The conditions are small locks.** Two programs write the same key: with `If-None-Match: *` exactly one wins. S3 has offered [conditional writes](https://docs.aws.amazon.com/AmazonS3/latest/userguide/conditional-writes.html) since 2024. Many programs that used an extra database only as a lock don't need it any more.
- **There are no folders.** `photos/2026/a.jpg` is one name that contains two slashes.

## 4. Data model

Three tables in the metadata store:

| Table | Key | Content | Size |
|---|---|---|---|
| `objects` | (bucket, key, version, newest first) | size, checksum, class, state, list of **pieces** (container, position, length) | 100 billion rows, 50 TB |
| `containers` | container ID | code (three copies or 10 + 8), state, the disks with its shards, number of living bytes | 100 million rows, 30 GB |
| `uploads` | (bucket, key, upload ID, part number) | pieces, checksum | small, lives for days |

A **container** is a large file of 1 GB with the bytes of many objects, one after the other. On average it holds 1,000 objects. A **shard** is a part of a container that lies on one disk.

**Why two steps, object → container → disks?** When a disk dies, its shards get new homes. With the addresses of disks in each object row, we would have to change the rows of all objects on this disk: about 9 million (16 TB, 10 of 18 shards contain data, 1 MB per object). With the middle step we change one row per container, 160,000 for a disk with shards of 100 MB. The container table fits into memory.

**How is `objects` partitioned?** By *ranges* of the key, not by a hash. Then `LIST` with a prefix reads one short part of one partition. With 50 GB per range we have 1,000 ranges. Each range has three copies in three zones that agree by Raft ([lesson 08](../01-fundamentals/08_consistency_cap_and_consensus.md)). The price of ranges is the danger of hot spots; section 6.5 comes back to this.

**Why not put the small objects directly into the metadata store?** For a few hundred bytes you may do this. But the metadata lies on fast, expensive disks with three copies, and it must stay small enough to be moved and repaired quickly.

## 5. High-level design

```mermaid
flowchart TD
    C["Client"] --> F["Front servers<br/>signature, rights,<br/>checksum"]
    F -->|"where is it?<br/>commit"| M[("Metadata store<br/>1,000 ranges,<br/>3 copies each")]
    F -->|"bytes"| D["Data nodes<br/>313 servers,<br/>three zones"]
    P["Placement service<br/>containers and disks"] -->|"open containers"| F
    P -->|"repair, move"| D
    D -->|"heartbeat,<br/>bad checksums"| P
    G["Background jobs:<br/>encode, collect garbage,<br/>scrub, lifecycle"] --> D
    G --> M
```

*Reading the diagram:* the upper half works for the user and must be fast. The lower half works for the data and must be right. More than half of the code of such a system belongs to the lower half, and interviewers like to hear that you know it.

**Write path**

1. A front server checks the signature and the rights.
2. It streams the bytes to three data nodes in three zones, which append them to an *open container*, and it calculates the checksum.
3. All three nodes have written the bytes to disk and report the same checksum.
4. The front server writes one row to `objects`. **This is the moment in which the object begins to exist.**
5. It answers `200`.

If anything fails before step 4, there are some bytes in a container that no row points to. That is garbage, not an error.

**Read path**

1. Find the newest version in `objects`: container 88,213, position 437,000,000, length 1,000,000.
2. Find the disks of this container in memory.
3. Read the bytes from one data node, check them, send them.

**Where is the consistency?** In step 4 and step 1. The bytes never change, so a copy can't be old. Only the row can. Each range has a leader, which knows the newest committed row. So strong consistency here is a question for a small database, not for 100 PB.

Until [December 2020](https://aws.amazon.com/blogs/aws/amazon-s3-update-strong-read-after-write-consistency/), S3 promised less: after an overwrite, a reader could get the old object for a while. The reason was a cache in front of the metadata. Amazon [solved it](https://www.allthingsdistributed.com/2021/04/s3-strong-consistency.html) with a **witness**: a small service in memory that is told about every write. Before the cache gives an answer, it asks the witness whether its entry may be old. The witness needs to know only "something has changed", so it is small and fast. Today [all reads, writes and lists](https://docs.aws.amazon.com/AmazonS3/latest/userguide/Welcome.html) are strongly consistent.

## 6. Deep dives

### 6.1 Small objects: pack them

Take an object of 20 KB. If we cut it into 10 pieces and add 8 for safety, each piece has 2 KB, and 18 disks have to move their heads. A disk manages [about 120 random operations per second](https://www.allthingsdistributed.com/2023/07/building-and-operating-a-pretty-big-storage-system.html). This number has hardly changed since 2006, while disks became many times larger.

**The solution has two stages:**

```mermaid
flowchart LR
    S["Small objects"] -->|"append"| O["Open container<br/>3 copies in 3 zones"]
    O -->|"1 GB reached"| E["Encode:<br/>10 data shards,<br/>8 parity shards"]
    E --> D["18 disks,<br/>6 per zone"]
    E -->|"then delete"| X["the 3 copies"]
```

- **Stage 1, three copies.** New objects are appended to an open container, one after the other. One disk head writes a long line, as in the [log of case 21](21_distributed_message_queue.md). The upload is confirmed after this.
- **Stage 2, erasure coding.** When the container is full, it's closed. A job cuts it into 10 shards of 100 MB, calculates 8 parity shards, writes all 18 and checks them. Then it changes the row of the container and deletes the three copies. No object row changes.

Each byte is written 3 + 1.8 = 4.8 times. At peak that is 14.4 GB/s, or 1.3 MB/s per disk. That's no problem, because the writes are sequential.

**Where is my object in an encoded container?** The object starts at position 437,000,000. Shard number = 437,000,000 ÷ 100,000,000 = **4**, and the position in the shard is **37,000,000**. So one read from one disk is enough. This works because the first 10 shards contain the original bytes, unchanged. Such a code is called **systematic**.

**If this disk is dead or slow,** we read the same area (37,000,000 to 38,000,000) from *ten other* shards and calculate the missing part. We move 10 MB to get 1 MB. This is a **degraded read**.

### 6.2 Parity by hand

**One parity piece: XOR.** The operation XOR (⊕) compares two bits: equal gives 0, different gives 1. Take two bytes:

```text
A      = 1011 0010   (178)
B      = 0110 1100   (108)
P=A⊕B  = 1101 1110   (222)     store A, B and P on three disks

A is lost:   P ⊕ B = 1101 1110 ⊕ 0110 1100 = 1011 0010 = A
```

Three pieces instead of two (1.5 times the space), and any one may be lost. But only one.

**Two parity pieces: points on a line.** Here is the idea behind the code of **Reed and Solomon**. Two data numbers, 7 and 10. Draw them as points: at x = 1 the value 7, at x = 2 the value 10. Exactly one straight line goes through two points: y = 4 + 3x. Now take two *more* points of the same line as parity:

| x | 1 | 2 | 3 | 4 |
|---|---|---|---|---|
| y | **7** | **10** | 13 | 16 |
| | data | data | parity | parity |

Now lose any two, for example *both* data pieces. We still have (3, 13) and (4, 16). The line through them rises by 3 per step, so y = 4 + 3x again, and we read y(1) = 7 and y(2) = 10.

**What just happened:** two points determine a line, no matter which two. In the same way, ten numbers determine a curve of degree 9. Calculate 18 points of this curve, store them on 18 disks, and **any ten of them** bring back everything.

One problem remains: 13 and 16 are larger than the data, and with real bytes the results wouldn't fit into a byte. So the real codes calculate in a *finite field* with 256 elements, where each result is a byte again. Addition is XOR there, and multiplication uses a small table. The idea stays the same.

### 6.3 Which code? Think of the zones

Popular examples use **10 + 4**: 10 data shards, 4 parity shards, 1.4 times the space. Facebook's [f4](https://www.usenix.org/conference/osdi14/technical-sessions/presentation/muralidhar) used it *inside one data centre*. Let us put 14 shards into three zones: 5 + 5 + 4. If a zone burns, five shards are gone. Four may be missing. **The data is lost**, or at least unreadable until the zone comes back.

So first count the shards in the largest zone, then compare:

| Code | Space | Shards per zone | Missing after the loss of a zone | Reserve then |
|---|---|---|---|---|
| three copies | 3.0 | 1, 1, 1 | 1 of 2 allowed | 1 |
| 10 + 4 | 1.4 | 5, 5, 4 | 5 of 4 allowed | **none, data not readable** |
| 6 + 3 | 1.5 | 3, 3, 3 | 3 of 3 allowed | 0 |
| 10 + 5 | 1.5 | 5, 5, 5 | 5 of 5 allowed | 0 |
| **10 + 8** | **1.8** | 6, 6, 6 | 6 of 8 allowed | **2** |

Reserve 0 means: the data is complete, but the next broken disk destroys something, and with 7,500 remaining disks one breaks every five days. Our requirement is "a zone and two more disks", so **10 + 8** is the smallest code with ten data shards that fulfils it.

f4 found another way for several data centres. Each data centre uses 10 + 4. A third one stores the XOR of the blocks of two others, which costs 1.5. Together 1.4 × 1.5 = **2.1**. That needs more space, but after the loss of a *disk* everything is repaired inside one building.

**Inside a zone** the six shards lie on six servers in six different racks, because a rack has one power line and one network switch. The placement service knows this map. It never counts "18 disks", it counts "18 disks that don't fail together".

### 6.4 Durability: a number and its limits

How do you get "eleven nines"? Here is the calculation, for a disk that fails with a probability of 1 % per year, and a repair that takes one day.

1. Probability that one particular disk fails on one particular day: 0.01 ÷ 365 = 2.7 × 10⁻⁵.
2. Three copies are lost if all three disks fail on the same day: (2.7 × 10⁻⁵)³ = 2.1 × 10⁻¹⁴.
3. A year has 365 days: **7.5 × 10⁻¹²**. That is eleven nines.

With the same method, and the number of ways to choose the failed shards:

| Scheme | Repair in 1 day | Repair in 7 days |
|---|---|---|
| three copies | 7.5 × 10⁻¹² | 3.7 × 10⁻¹⁰ |
| 10 + 4 | 1.1 × 10⁻¹⁷ | 2.7 × 10⁻¹⁴ |
| 10 + 8 | 1.5 × 10⁻³⁴ | 8.9 × 10⁻²⁸ |

Probability per year that one object is lost.

**What you can learn from it**

- *Repair speed counts as much as copies.* Seven days instead of one make three copies 49 times worse and 10 + 4 about 2,400 times worse, because four *more* disks must fail in the same window.
- *Small probabilities and large numbers.* With three copies and 100 billion objects, we'd expect to lose 0.75 objects **per year**. Eleven nines is a promise about one object, not about all.

**What you must not believe.** 10⁻³⁴ is absurd. The universe is about 10¹⁰ years old. The calculation assumes that disks fail *independently*, and this is the weak point. Real losses have other causes:

- a faulty series of disks that fail in the same month;
- a new software version that writes wrong bytes to all shards;
- a job that deletes what it shouldn't;
- a fire, a flood, a person with too many rights.

Backblaze, a storage company, calculated its own eleven nines in 2018 and added that the number [doesn't matter](https://www.backblaze.com/blog/cloud-storage-durability/): it is more likely that the customer's credit card expires, the mails about it end in the spam folder, and the account is deleted.

So in an interview, give the calculation *and* this paragraph. Then say what helps against the real causes: a new version goes to one zone first and then waits; deletion is delayed (section 6.7); checksums are checked from end to end. And S3 itself says that it is *[designed for](https://docs.aws.amazon.com/AmazonS3/latest/userguide/DataDurability.html)* eleven nines. That is a statement about the design, not a measurement.

### 6.5 Listing: a phone book, not a tree

The rows are sorted by name:

```text
photos/2025/a.jpg
photos/2026/11/b.jpg
photos/2026/12/c.jpg
photos/2026/12/d.jpg
photos/2026/index.html
photos/readme.txt
```

Somebody opens the "folder" `photos/2026/`, so the request is `prefix=photos/2026/` and `delimiter=/`. The server wants to show two folders and one file, without reading a million photos:

1. Jump to the first name that starts with the prefix: `photos/2026/11/b.jpg`.
2. After the prefix comes `11/b.jpg`. It contains a slash. So report the folder `11/`.
3. Skip the whole folder: jump to the first name *after* everything that starts with `photos/2026/11/`. That is the position of `photos/2026/110`, because the character `0` comes directly after `/` in the alphabet of computers.
4. We land on `12/c.jpg`. Report `12/`, and jump to `photos/2026/120`.
5. We land on `index.html`. No slash: report a file.
6. The next name doesn't start with the prefix. Finished.

**What just happened:** three jumps, although the folders may contain millions of files. Each page has at most 1,000 entries, and the next one starts after the last name. So listing a million objects needs 1,000 requests, about 50 seconds at 50 ms each. If you need this every day, don't list. Keep your own table, or use a daily report such as S3 Inventory.

**The hot range.** A program writes `logs/2027-01-02/…`. All new names are neighbours, so all writes hit one range, and tomorrow the next one. The metadata store splits a range that gets too much load, but this takes some minutes. As of January 2027, S3 documents [at least 3,500 writes or 11,000 reads per second](https://docs.aws.amazon.com/AmazonS3/latest/userguide/optimizing-performance.html) for each partitioned prefix (older texts say 5,500 reads), and grows automatically. If you need more from the first second, put something that varies at the front: `a7/logs/…`. The price: a list by day must now ask all the beginnings.

### 6.6 Multipart upload

A file of 100 GB in one request would need hours, and one broken connection would destroy it.

```mermaid
flowchart LR
    A(["POST uploads"]) --> S["Started<br/>parts arrive in any order,<br/>each may be repeated"]
    S -->|"POST with the<br/>list of parts"| C["Completed<br/>one new row in objects"]
    S -->|"DELETE, or<br/>7 days old"| X["Aborted<br/>parts become garbage"]
```

*Reading the diagram:* each part is stored like a small object, in containers, with its own checksum. Only the last request creates the object, and it moves no data. It writes *one row* with the list of all pieces. So completing an upload of 50 TB is a small write to the database, and a reader sees all or nothing.

- **Repeating a part** replaces its row in `uploads`. The old bytes are garbage.
- **Two people complete different uploads to the same key.** The second row is newer and wins. With `If-None-Match` the second one gets an error.
- **The limits fit together.** S3 allows [10,000 parts of at most 5 GiB](https://docs.aws.amazon.com/AmazonS3/latest/userguide/qfacts.html), which gives 48.8 TiB, its largest object.
- **Forgotten uploads cost money.** Parts of unfinished uploads are stored and [billed](https://docs.aws.amazon.com/AmazonS3/latest/userguide/mpuoverview.html), and no normal list shows them. Set a lifecycle rule that aborts them after seven days. Look into your own buckets.

**The checksum of the whole** is difficult: nobody has read the file from beginning to end. So many stores calculate a checksum *of the checksums of the parts*. This is why the ETag of such an object is not its MD5. Some types, such as CRC, can be combined mathematically into the value for the whole file, and S3 uses [CRC-64 as its default](https://docs.aws.amazon.com/AmazonS3/latest/userguide/checking-object-integrity.html).

### 6.7 Versions, deletion, and the dangerous broom

**Versioning.** With versioning switched on, each `PUT` adds a row, and nothing is overwritten. A simple `DELETE` adds a row too, a **delete marker**:

| Time | Request | Versions of `report.pdf`, newest first | `GET` shows |
|---|---|---|---|
| 10:00 | `PUT` | v1 | v1 |
| 11:00 | `PUT` | v2, v1 | v2 |
| 12:00 | `DELETE` | **marker v3**, v2, v1 | 404 |
| 12:05 | `GET ?version_id=v1` | unchanged | v1 |
| 12:10 | `DELETE ?version_id=v3` | v2, v1 | **v2 again** |
| 12:20 | `DELETE ?version_id=v2` | v1 | v1, and v2 is gone for ever |

So a mistake can be undone, at the price of space. Combine it with a rule such as "delete old versions after 30 days".

**Where do the bytes go?** Deleting a row takes a millisecond. The bytes stay in the middle of a container with 1,000 others. We can't cut them out. Instead the counter "living bytes" of the container goes down. When only 60 % of it is alive, a job copies the living objects to a new container, changes their rows, and deletes the old container. To free 0.4 GB we write 0.6 GB. Starting later saves writes and wastes space. This is the same trade-off as in the LSM tree of [case 03](03_distributed_key_value_store_and_cache.md).

**The dangerous broom.** A **garbage collector** looks for bytes that no row points to, and deletes them. Look at this sequence:

| Time | Upload | Garbage collector |
|---|---|---|
| 1 | bytes written to container 7 | |
| 2 | | reads all rows: nobody points to these bytes |
| 3 | row written, user gets `200` | |
| 4 | | deletes the bytes |

The object exists, and its data is gone. All copies are deleted, in perfect agreement. No erasure code helps. Three rules prevent it:

1. **Age.** Only what has been without a row for a long time may go, longer than any upload can last. Take 7 days.
2. **Mark, wait, check again, delete.** A container first gets the state "to be deleted" and can't be read any more. If somebody tries, an alarm rings. After some more days the bytes disappear.
3. **A limit.** If the job wants to delete more than usual, for example 1 % of all data, it stops and asks a person.

Mention rule 3 in an interview. It costs a few lines of code and limits the damage of the worst possible mistake.

**Lifecycle classes.** After 30 days most objects are hardly read. A rule moves them to a cheaper class. In our design, "moving" means copying into containers on other disks: larger ones that are switched off most of the time, or tape. The price for the user changes its form, as of January 2027 [in S3](https://docs.aws.amazon.com/AmazonS3/latest/userguide/storage-class-intro.html):

| Class | Access | You pay for at least |
|---|---|---|
| Standard | milliseconds | – |
| Standard-IA (infrequent access) | milliseconds, plus a fee per GB read | 30 days, 128 KB |
| Glacier Instant Retrieval | milliseconds, higher fee | 90 days, 128 KB |
| Glacier Flexible Retrieval | minutes to hours | 90 days |
| Glacier Deep Archive | hours | 180 days |

The third column has traps: ten million files of 5 KB in the class IA are billed like files of 128 KB, 25 times more. Pack them first.

### 6.8 Repair and scrubbing

**A disk dies.** It had 16 TB, in 160,000 shards of 100 MB. To calculate one lost shard, we need ten others. So the repair reads **160 TB** over the network to bring back 16 TB.

*The naive plan:* put in a new disk and fill it. A disk writes 200 MB/s, so this takes 22 hours. *The better plan:* the 160,000 containers have their other shards on nearly all disks of the cluster. So let all 313 servers work at the same time, and write each new shard to another disk. To finish in one hour, the cluster reads 44 GB/s, 142 MB/s per server. To finish in a day, 6 MB/s per server, which nobody notices.

**Don't start at once.** Most dead servers aren't dead; they restart. Wait 30 minutes before repairing a container that has lost one of 18 shards. But a container that has lost *five* goes to the front of the queue immediately. The order of repair is the reserve that is left, not the time.

**Cheaper repair.** Microsoft's Azure storage [described in 2012](https://www.usenix.org/conference/atc12/technical-sessions/presentation/huang) codes with *local* parity: 12 data shards in two groups of six, one parity shard per group, and two for all. That is 1.33 times the space. A single lost shard is calculated from the 6 others of its group instead of 12. As most repairs concern a single shard, this halves the traffic.

**Scrubbing: look for silent damage.** A disk can return wrong bytes without an error, and sectors become unreadable while nobody looks. Manufacturers of server disks promise at most about one unreadable sector per 10¹⁵ bits. We have 180 PB = 1.44 × 10¹⁸ bits, so one complete pass over all disks can find about **1,440 errors**. If nobody looks, they collect, and one day a container has nine of them.

So a slow job reads every shard once per month and compares it with its checksum. That costs 6 MB/s per disk, 3 % of its speed. A bad shard is treated like a lost one. Without scrubbing, the durability in section 6.4 is fiction, because the calculation assumes that we *notice* each loss within a day.

**Checksums from end to end.** The client calculates a checksum before the upload, each data node stores it, and it is checked again when the object is read. This also finds errors in network cards, memory and our own software. And one rule for stage 2 of section 6.1: after the encoding, read the new shards, calculate the object back, and compare. Only then delete the three copies.

### 6.9 One object that everybody wants

30,000 reads per second over 11,250 disks are fewer than three per disk, far below 120. The average is no problem. But if one photo gets 5,000 reads per second, its disk fails at 120. The options, in the order in which I'd use them:

1. **CDN** in front: the store sees the object once per region and hour ([lesson 05](../01-fundamentals/05_cdn_and_edge.md)).
2. **Cache** of hot objects in memory and on SSD at the front servers.
3. **Use the code.** Any 10 of 18 shards are enough, so a reader can avoid the busy disk. Amazon's engineers describe this as a [tool for spreading the load](https://www.allthingsdistributed.com/2023/07/building-and-operating-a-pretty-big-storage-system.html), not only for safety.
4. **More copies** for a while, for objects that stay hot.

They also describe why size helps: each customer has peaks, but the sum of millions of customers is smooth. If the data of one customer is spread over a million disks, they can use the power of all these disks for a minute. A small store doesn't have this advantage.

### 6.10 Signed addresses

A user without an account wants to upload one file. The application has a secret key that only it and the store know:

1. The application writes a text: method, bucket, key, end time, allowed size, checksum.
2. It calculates `HMAC(secret, text)`, a kind of seal that nobody can make without the secret.
3. The address contains the text in the clear, plus the seal.
4. The front server calculates the seal again. If one letter was changed, for example the end time, it doesn't match.

The store doesn't have to remember the address, and needs no lookup except for the secret. It checks the rights of the *signer* at the moment of use. So if these rights are removed, all their addresses stop working. [Case 15, section 6.1](15_photo_sharing_instagram.md) shows what can go wrong when strangers hold such an address.

### 6.11 What this explains about your S3

| What you see at work | Why |
|---|---|
| "renaming a folder" takes hours | each object needs a copy and a delete; there is no folder |
| copying a large object is a job for many requests | the bytes really move into new containers |
| a Lambda function gets the same event twice | the message is sent after the commit, [at least once](https://docs.aws.amazon.com/AmazonS3/latest/userguide/NotificationHowTo.html); use key and version as the ID |
| a function that writes to the bucket that starts it runs for ever | each `PUT` is an event; use two buckets or a prefix filter |
| many tiny files are slow and expensive | one request, one row and one disk movement each; pack them |
| `GET` with a range is fast at any position | the position leads directly to a shard |

## 7. Failure modes and operations

| What breaks | What users see | How you notice | What the system does |
|---|---|---|---|
| One disk | nothing; some reads are calculated | heartbeat, read errors | repair by many servers, sorted by reserve |
| One zone | slower reads, a third less power | everything in one zone silent | new containers in two zones with a code that fits; **no** mass repair in the first hours |
| A range of the metadata has no majority | its keys can't be written or read | errors for some prefixes | a new copy from the log; the bytes are safe |
| The metadata is lost | 100 PB of bytes without names | – | restore from the backup, plus the log of changes. Each container also stores the names of its objects as a second way |
| A new version writes damaged parity | nothing, for months | the check after encoding | stop the rollout; the first stage runs in one zone only |
| The garbage collector goes wild | nothing at first | amount deleted per hour | the limit stops it; containers can be restored for 7 days |
| A user deletes a bucket by mistake | everything is gone | the user calls | versions, or a copy in another account |
| The cluster is 90 % full | writes fail when a zone is lost | forecast of free space | order disks months before; deleting frees space only after days |

**Watch:** number of containers per reserve (18 of 18, 17, 16 …), age of the oldest repair job, errors found by scrubbing per week, share of degraded reads, space in containers that is dead, and p99 of the first byte. Test the repair each week: switch off one server at noon.

**The metadata is the most valuable part.** If you lose a disk, you lose nothing. If you lose the book behind the counter, you lose everything. Back it up, and practise the restore.

## 8. Trade-offs

| Decision | Alternative | Why this one | When you'd switch |
|---|---|---|---|
| metadata apart from data | one system for both | each part can grow and be repaired in its own way | small stores below some TB |
| erasure code 10 + 8 | three copies | 7,500 disks fewer, more safety | objects that are tiny or read very often |
| first copies, then code | encode at the upload | one fast append per small object | only large objects: encode at once and save the copies |
| containers of 1 GB | one file per object | a disk can't manage billions of small files | – |
| ranges by key | hash of the key | `LIST` is a short read | no listing needed, as in a pure key–value store |
| row = moment of truth | two-phase commit over nodes | one small transaction | – |
| garbage for 7 days | delete at once | protects running uploads and mistakes | a law demands fast deletion: encrypt each object and delete its key |
| repair by all servers | one spare disk | 1 hour instead of 22 | tiny clusters |

## Visualize it

The life of one container, from the first byte to its end:

```mermaid
stateDiagram-v2
    [*] --> Open: three copies
    Open --> Closed: 1 GB reached
    Closed --> Encoded: 18 shards written and checked
    Encoded --> Degraded: shard lost or damaged
    Degraded --> Encoded: repaired
    Degraded --> Lost: fewer than 10 left
    Encoded --> Emptied: only 60 % alive, rest copied
    Emptied --> ToDelete: no row points here
    ToDelete --> [*]: 7 days later
```

*Reading the diagram:* the small circle between `Encoded` and `Degraded` is the daily work. Everything we built, repair, scrubbing, placement, has one goal: a container must return to `Encoded` faster than it loses more shards. The state `Lost` has no arrow back. The whole design exists so that nobody ever sees it.

## Common mistakes

- **"We use three copies, so the data is safe."** Against disks, yes. → Against a wrong delete, no copy helps. Versions, delayed deletion, a limit for jobs.
- **Choosing 10 + 4 over three zones.** One zone holds five shards. → Count the shards in the largest zone first.
- **Storing the disk addresses in the object row.** → An extra step over containers; repairs change few rows.
- **One file per object on the data node.** → Pack small objects; a disk has 120 movements per second.
- **Quoting eleven nines without the assumptions.** → Say "if failures are independent and repaired within a day".
- **Forgetting the scrubbing.** Damage that nobody has seen isn't repaired. → Read everything once per month.
- **Starting a mass repair when a zone is only offline for an hour.** It floods the network. → Wait; read the data from the other shards.
- **Thinking of the listing as a tree.** → It is a sorted list with jumps.

## Interview corner

**Q1. How does a `GET` directly after a `PUT` always see the new object?**

<details><summary>Answer</summary>

The `PUT` is confirmed only after the metadata row is committed by a majority of the three copies of its range. The `GET` asks the leader of this range, which knows all committed rows. The bytes themselves can't be old, because they never change: a new version is written to a new place. If I add a cache in front of the metadata for speed, I need a check that the entry isn't old, such as a small service that hears about every write. That was the problem S3 solved in 2020.
</details>

**Q2. Why not simply use HDFS or a distributed file system?**

<details><summary>Answer</summary>

A file system promises more: folders that can be renamed in one step, changes in the middle of a file, locks. These promises need coordination between servers. Object storage gives them up, and so a large number of independent ranges and containers is possible. HDFS keeps the names of all files in the memory of one server, which limits it to a few hundred million files. We have 100 billion objects.
</details>

**Q3. What happens if the process dies between writing the bytes and writing the row?**

<details><summary>Answer</summary>

The client gets no answer and repeats the upload. The first bytes lie in a container without a row. Nobody can see them, and the garbage collector removes them after seven days. The opposite order would be wrong: a row that points to bytes that don't exist. So the rule is: first the thing, then the pointer to it. Deleting goes the other way: first the pointer, then the thing.
</details>

**Q4. Users complain that 1 % of the reads take a second. Where do you look?**

<details><summary>Answer</summary>

At p99, the slow disk is the usual suspect. I compare the latency per disk: one that is overloaded or about to die shows up. Then I use what the code offers: if the disk hasn't answered after, say, 50 ms, I start reading ten other shards and take what comes first. That costs more reads, so I limit it to a few percent. Other suspects: a container that is being moved, a range of the metadata that is being split, and very large objects that are measured to the last byte instead of the first.
</details>

**Q5. A customer demands that deleted data is really gone within 24 hours. Our garbage waits 7 days.**

<details><summary>Answer</summary>

I encrypt each object with its own key and store the key in the metadata, itself encrypted. Deleting the object deletes the key, and the bytes become useless at once, in all shards, and also in copies that I've forgotten. The waiting time of the garbage collector can stay. The backups of the metadata need care: they still contain the keys, so they must expire within the promised time, or hold the keys in a separate store that isn't kept so long.
</details>

**Q6. We have 50 TB and ten servers. Would you build this?**

<details><summary>Answer</summary>

No. I'd take a managed service, or an existing open-source store if the data has to stay in the house. This design becomes cheaper only when the savings on thousands of disks pay a team that runs it for years. With ten servers a code such as 10 + 8 doesn't even fit, because 18 shards need 18 servers. I'd use 4 + 2 or three copies.
</details>

## Exercises

### Exercise 1 — choose a code (easy)

You have *four* zones. Compare 8 + 4 and 6 + 6, with the shards spread evenly. For each: the space, the number of shards per zone, and the reserve after the loss of one zone. Which one survives the loss of two zones?

<details><summary>Solution</summary>

| | 8 + 4 | 6 + 6 |
|---|---|---|
| Space | 12 ÷ 8 = **1.5** | 12 ÷ 6 = **2.0** |
| Shards per zone | 3 | 3 |
| Loss of one zone | 3 of 4 allowed: reserve **1** | 3 of 6: reserve **3** |
| Loss of two zones | 6 of 4: **not readable** | 6 of 6: readable, reserve 0 |

With more zones, each one holds a smaller part, so the same safety becomes cheaper: 8 + 4 over four zones needs 1.5 and has a reserve, while over three zones it would have 4 shards per zone and a reserve of 0.
</details>

### Exercise 2 — recover the data (easy)

The line code of section 6.2 stores two numbers at x = 1 and x = 2, and parity at x = 3 and x = 4. The disks with x = 1 and x = 3 are dead. The others return 9 at x = 2 and 19 at x = 4. What were the lost values? What could you say if also the disk with x = 4 were dead?

<details><summary>Solution</summary>

From x = 2 to x = 4 the value rises by 10, so by 5 per step. y(1) = 9 − 5 = **4**, and y(3) = 9 + 5 = **14**. The data was 4 and 9. With only one point left, infinitely many lines are possible: you know that the second number was 9, and nothing about the first. Fewer than *k* pieces give back only those data pieces that you still have.
</details>

### Exercise 3 — the cheap archive (medium)

Ten million small files of 5 KB each are to be moved to a class that bills at least 128 KB per object. Calculate the billed amount with and without packing into archives of 1 GB. What do you need to read one file from such an archive?

<details><summary>Solution</summary>

Without packing: 10 million × 128 KB = **1,280 GB** billed for 50 GB of data, about 26 times too much. Packed: 50 archives of 1 GB, **50 GB** billed, and 50 requests instead of 10 million.

To read one file, you need an index: name → (archive, position, length). Then a `GET` with a range reads 5 KB from the middle. Keep the index in a database, or as an object next to the archive. It's the same construction as our containers, built once more on top of the store. What you lose: a single file can't be deleted, only marked; to really remove it, you write the archive again.
</details>

### Exercise 4 — find the race (medium)

To save space, a colleague stores identical files only once: the front server calculates the SHA-256 of the upload; if a blob with this hash exists, it only adds a row. A counter per blob says how many rows point to it, and at 0 the blob is deleted. Find a sequence that loses data, and repair the design.

<details><summary>Solution</summary>

1. The blob has one row, counter = 1.
2. Upload B checks: "the hash exists".
3. The last row is deleted, counter = 0, the blob is deleted.
4. Upload B writes its row and gets `200`. It points to nothing.

Repair: make "counter + 1, if it is greater than 0" one atomic step *before* the row is written; if it fails, store the bytes. At 0 the blob is only marked and waits for 7 days, as with all garbage. A new upload that finds a marked blob writes its bytes again and doesn't try to save the old one. A nightly job recounts the rows, because counters drift after crashes.

There is also a question of privacy: if an upload of an existing file is noticeably faster, a stranger can test whether somebody else has stored this file. So share only inside of one account.
</details>

### Exercise 5 — copy to a second region (hard)

Each new object is to be copied to another region within 15 minutes. Design it. What do you do about deletions, and which number do you show to the customer?

<details><summary>Solution</summary>

- **Source of truth:** the log of changes of each metadata range. A job reads it in order and creates tasks: (bucket, key, version). Not the event notifications, because they are for users and can be late.
- **Copy:** a worker reads the object, sends it to the other region with the same version ID, and the checksum is compared there. Repeating is harmless, because the version ID is the identity. Order per key doesn't matter for the same reason: the newest version wins by its ID and not by its arrival.
- **Large objects** are copied in parts, in parallel. 50 TB in 15 minutes isn't possible; tell the customer so.
- **Deletions:** copy delete markers only if the customer wants it. Never copy the deletion of a *single version*. Otherwise somebody who has stolen a password deletes both regions. S3 behaves in the same careful way.
- **Number:** the age of the oldest change that isn't copied yet, and the amount of data that is waiting. An average would hide a stuck range. This age is the data loss (RPO) if the first region disappears now.
- **Capacity:** on average 1 GB/s, at peak 3 GB/s = 24 Gbit/s between the regions. With a line for only 1 GB/s, one hour at peak leaves a backlog of 7.2 TB, which breaks the 15 minutes.
</details>

## Recap

- An object store is a small, exact database that points to large, simple containers. The object exists when its row is committed.
- Disks give much space and few movements. So small objects are packed and written one after the other.
- Parity is arithmetic: two points determine a line, ten numbers a curve. **Any k of k + m shards are enough.**
- Count the shards per zone. 10 + 4 doesn't survive the loss of one of three zones; 10 + 8 does, with two in reserve.
- Durability is calculated from the failure rate, the code and the **repair time**. It says nothing about bugs, fires and people.
- First the bytes, then the row. When deleting, first the row, then, much later, the bytes.
- Repair uses all servers at once and starts with the containers that have the least reserve. Scrubbing finds the damage that nobody reports.
- Listing is a walk through sorted names with jumps. Folders are an illusion.

## Go deeper

- [Building and operating a pretty big storage system called S3 (Andy Warfield, 2023)](https://www.allthingsdistributed.com/2023/07/building-and-operating-a-pretty-big-storage-system.html) — disks, heat and people, told by one of its engineers. If you read one text, read this.
- [Diving deep on S3 consistency (Werner Vogels, 2021)](https://www.allthingsdistributed.com/2021/04/s3-strong-consistency.html) — the witness for the metadata cache.
- [Using lightweight formal methods to validate a key-value storage node in Amazon S3 (2021)](https://www.amazon.science/publications/using-lightweight-formal-methods-to-validate-a-key-value-storage-node-in-amazon-s3) — how a team tests software that must not lose anything.
- [f4: Facebook's Warm BLOB Storage System (2014)](https://www.usenix.org/conference/osdi14/technical-sessions/presentation/muralidhar) — from three copies to codes, with measured reasons.
- [Erasure Coding in Windows Azure Storage (2012)](https://www.usenix.org/conference/atc12/technical-sessions/presentation/huang) — local parity and cheaper repair.
- [Finding a Needle in Haystack: Facebook's Photo Storage (2010)](https://www.usenix.org/conference/osdi10/finding-needle-haystack-facebooks-photo-storage) — the clearest text about packing small files.
- [Cloud storage durability (Backblaze, 2018)](https://www.backblaze.com/blog/cloud-storage-durability/) — a durability calculation with all its steps, and why the authors don't trust it too much.

**Next:** [04-low-level-design · lesson 01 — Low-level design: method and class diagrams](../04-low-level-design/01_method_and_class_diagrams.ipynb). Or test yourself with the [design problems](../03-assignments/assignments.md#design-problems) first, starting with [DP-01 — Pastebin](../03-assignments/DP-01_pastebin.md).
