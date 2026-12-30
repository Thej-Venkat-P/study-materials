# NoSQL data modelling — designing from the questions, not from the entities

**02 · Core CS › Databases · Lesson 14** · ~100 min · Level: Core · Prerequisites: [lesson 09 — Normalization](09_normalization.md), [lesson 12 — Database design case study](12_database_design_case_study.md), [lesson 13 — NoSQL fundamentals](13_nosql_fundamentals.md) · updated: 2026-11-13

> **Companion lab:** [`14_nosql_data_modeling_lab.ipynb`](14_nosql_data_modeling_lab.ipynb) — converts the course's shop database into documents and into a DynamoDB-style single table with plain Python, runs the access patterns against both, measures the cost of duplicated data, and simulates a hot partition.

## What you'll learn

- Explain why NoSQL design starts from **access patterns**, and write an access-pattern list for a system.
- Choose between **embedding** and **referencing** with a decision rule, and name the limits that force the choice.
- Describe **denormalisation** honestly: what it buys, and the update, consistency and storage costs it creates.
- Design **partition keys and sort keys**, and lay out a **single table** (DynamoDB style) that answers several queries with one request each.
- Model for a **wide-column** store (Cassandra style): one table per query, clustering order, bounded partitions.
- Recognise **hot partitions** and other anti-patterns, and compare the NoSQL designs of the course's shop with its relational schema.

## Big picture

In a relational database you model the **data** (entities, relationships, normalised tables, [lesson 12](12_database_design_case_study.md)) and then write whatever queries you need; the engine's joins and indexes make most of them work. In NoSQL you do the opposite: you first write down **the questions the application will ask** and then **shape the data so each question is answered by one cheap lookup**. The model serves the queries.

An analogy: a relational database is a well-organised library catalogue that lets you search any way you like, slowly if necessary. A NoSQL design is a **set of prepared reference cards** — one stack sorted by author, one by subject, one by shelf — each answering exactly one kind of question instantly, and each needing to be updated when a book arrives.

```mermaid
flowchart LR
    A["1. Entities and<br/>relationships"] --> B["2. Access patterns<br/>every query and write,<br/>with rates"]
    B --> C["3. Choose keys<br/>partition key + sort key"]
    C --> D["4. Shape the items<br/>embed or reference,<br/>duplicate on purpose"]
    D --> E["5. Check each pattern<br/>one request? bounded size?<br/>even load?"]
    E -->|"gaps"| B
    E --> F["6. Plan the writes<br/>how copies stay consistent"]
```

| | Relational design | NoSQL design |
|---|---|---|
| Starting point | Entities and their relationships | The list of access patterns |
| Normalisation | Default (3NF) | Deliberately relaxed (duplicate to avoid reads that join) |
| New query later | Usually just write it | May need a new table, index or a data migration |
| Joins | The database does them | You pre-join at write time or in application code |
| Cost of a wrong model | A slower query | A rewrite, because the keys decide the physical layout |

Because the physical layout is fixed by the keys, **changing your mind is expensive** — all the more reason to make the access-pattern list first and to review it with the people who will build the screens.

## 1. Access patterns first

An **access pattern** is one specific way the application reads or writes data: *who asks, with which input, what must come back, how often, how fast*. For the course's shop ([lesson 02](02_relational_model_and_keys.ipynb)'s schema) a first list might be:

| # | Access pattern | Input | Output | Frequency |
|---|---|---|---|---|
| AP1 | Show a customer's profile | customer id | one customer | high |
| AP2 | List a customer's orders, newest first | customer id | order summaries | high |
| AP3 | Show one order with its line items | order id | order and items | high |
| AP4 | Browse products of a category | category id | product cards | very high |
| AP5 | Show a product with its latest reviews | product id | product, 10 reviews | very high |
| AP6 | Find orders awaiting shipment | status = pending | oldest first | low (back office) |
| AP7 | Place an order | customer, items | new order, stock change | medium |

Three things to write beside each pattern: **frequency** (decides what to optimise), **consistency need** (can a list be a few seconds old?), and **cardinality** (how many items come back — five orders or five million?). A pattern you did not list will *not* be fast; that is the contract.

**What just happened:** the list is a specification. Each row will end up as "one `GetItem`/`find` by key" or "one `Query` on a partition" in the final design. If a pattern can only be answered by scanning everything, the design has a gap — either add a key or index for it, or accept that it belongs to an analytics job instead (OLAP, [lesson 01](01_what_is_a_database.md)).

## 2. Embedding versus referencing

In a document store the central modelling decision is whether related data lives **inside** the parent document (**embedding**) or in its own document joined by an id (**referencing**).

```mermaid
flowchart TD
    subgraph EMB["Embedded: one document"]
        O1["order 101"] --> I1["item: pen x2"]
        O1 --> I2["item: ruler x1"]
    end
    subgraph REF["Referenced: separate documents"]
        O2["order 102<br/>item_ids: 7, 8"] -.->|"id"| I3["item 7"]
        O2 -.->|"id"| I4["item 8"]
    end
```

| Choose to **embed** when | Choose to **reference** when |
|---|---|
| The child is read together with the parent (order and its items) | The child is read on its own, often without the parent |
| The relationship is **one-to-few** and bounded (an order has 1–50 items) | The relationship is **one-to-many without a bound** (a product can collect millions of reviews) |
| The child belongs to one parent only (a line item) | The child is **shared** by many parents (a product is in many orders) |
| The child changes rarely or only with the parent | The child changes often and independently |
| You want one atomic write for parent and child | The embedded array would grow without limit |

Two hard limits push you towards referencing: documents have a **maximum size** (MongoDB: 16 MiB; DynamoDB items: 400 KB — both as of November 2026, from the vendors' documentation), and a document that grows forever forces ever-larger rewrites and reads. The classic mistake is embedding an unbounded array (comments on a viral post).

**A snapshot is not a duplicate.** The order's line items embed the product's `name` and `unit_price` **as they were when the customer bought**. That copy is *meant* to be frozen: if the catalogue price changes tomorrow, yesterday's order must still show yesterday's price. This is the same idea as `order_items.unit_price` in the relational shop ([lesson 12](12_database_design_case_study.md), section 7), and it is the most legitimate kind of denormalisation — no update problem, because the data should never be updated.

**Hybrid ("subset") pattern.** For a product page you want the ten latest reviews on the product document for one-read page loads, while *all* reviews live in a separate collection. Embed the **small, hot subset**; reference the long tail.

**What just happened:** the rule of thumb is "embed what is read together and bounded; reference what is shared, unbounded or independently changing". Many-to-many relationships are *always* referenced (or duplicated as snapshots), because embedding a shared item in every parent turns each update into a multi-document write.

## 3. Denormalisation and its costs

Denormalisation means storing the same fact in more than one place so a read needs fewer lookups. It is a trade, and every copy is a **promise to keep it correct**.

| Benefit | Cost |
|---|---|
| Reads touch one document or partition | Every write to the original must also update the copies |
| No joins, predictable latency | Copies can **drift** if one update fails or is delayed |
| Fits the store's strength (key lookups) | More storage; bigger documents to read and write |
| Isolates screens from each other | Harder to change: a renamed field must be migrated everywhere |

A worked example: the product name appears in `products` (the source), in every `order_items` snapshot, and in the "top products" card on the home page.

- **Snapshot copies** (order items): never updated. No cost.
- **Live copies** (home-page card, a category listing that shows each product's name and price): *must* follow the source. Decide how: **update in the same transaction** if the store supports multi-item transactions; **update asynchronously** from a change stream or queue (the copy is briefly stale — eventual consistency, [lesson 13](13_nosql_fundamentals.md)); or **store only the id and look the rest up** (referencing: one more read, but no copy to maintain).

**Write amplification.** If a product is shown in a million order summaries as a *live* copy, renaming it touches a million documents. That is the signal to reference instead, or to accept stale display names on old orders. Ask for each duplicated field: **how often does it change, and how many copies exist?** Many copies of a rarely changing field are fine (a country name); few copies of a hot field are fine; many copies of a hot field are the trap. The lab measures exactly this on the shop data.

## 4. Keys: partition key and sort key

Distributed stores split data into **partitions** placed on different machines ([lesson 15](15_replication_sharding_and_scaling.md) explains how). The **partition key** is hashed to choose the partition, so:

- all items with the same partition key live **together**, and one request for that key hits **one** machine;
- the **sort key** (also called clustering key) orders the items **within** the partition, so you can read a **range** cheaply: "orders of customer 42 between two dates", "the newest 10".

A good key pair turns an access pattern into an **exact key lookup plus an optional range**. A bad one forces a scan.

```mermaid
flowchart LR
    subgraph P1["Partition key = CUSTOMER#1"]
        direction TB
        a1["sort: PROFILE"]
        a2["sort: ORDER#2025-03-02#101"]
        a3["sort: ORDER#2025-04-18#102"]
    end
    subgraph P2["Partition key = CUSTOMER#2"]
        direction TB
        b1["sort: PROFILE"]
        b2["sort: ORDER#2025-04-20#103"]
    end
    Q["Query: PK = CUSTOMER#1<br/>SK begins with ORDER#"] --> P1
```

**Choosing a partition key** — three tests:

1. **Is it known at query time?** You can only fetch by a key you can supply (a customer id yes; "the busiest customer" no).
2. **Does it spread the load?** High cardinality (many distinct values) and even traffic. `customer_id` is good; `order_date` or `status` are bad (all of today's writes hit the one partition for today; "pending" is a tiny set of keys receiving all the activity).
3. **Is the partition bounded?** A partition that gains rows forever (all events of a device for ten years) grows too large; add a **time bucket** to the key (`device#7#2026-11`).

**Sort-key tricks.** A sort key is a string; building it with a **prefix and ISO date** gives you type filtering and chronological order at once: `ORDER#2025-04-18#102` sorts by date, and `begins_with(SK, "ORDER#")` selects only orders. Reversing the scan direction gives newest-first.

## 5. Single-table design (DynamoDB style)

In DynamoDB a **table** is just a key-value structure with a (partition key, sort key) primary key. Because there are no joins, and each request reads one partition, the idiomatic design puts **several entity types in one table** with generic key names (`PK`, `SK`) so that related items are neighbours and one `Query` returns them together. This is called **single-table design** (popularised by Alex DeBrie's book and talks, see Go deeper).

The shop in one table:

| PK | SK | Item type | Data (attributes) |
|---|---|---|---|
| `CUSTOMER#1` | `PROFILE` | customer | name, email, city |
| `CUSTOMER#1` | `ORDER#2025-03-02#101` | order summary | status, total |
| `CUSTOMER#1` | `ORDER#2025-04-18#102` | order summary | status, total |
| `ORDER#101` | `META` | order | customer_id, date, status |
| `ORDER#101` | `ITEM#1` | order line | name, qty, unit_price (snapshot) |
| `ORDER#101` | `ITEM#9` | order line | name, qty, unit_price (snapshot) |
| `PRODUCT#1` | `META` | product | name, price, category |
| `PRODUCT#1` | `REVIEW#2025-06-01#5` | review | rating, customer name |

| Access pattern | Request |
|---|---|
| AP1 profile | `GetItem(PK=CUSTOMER#1, SK=PROFILE)` |
| AP2 customer's orders, newest first | `Query(PK=CUSTOMER#1, SK begins_with ORDER#, ScanIndexForward=false)` |
| AP3 order with items | `Query(PK=ORDER#101)` — returns `META` and all `ITEM#` rows in one request |
| AP5 product with reviews | `Query(PK=PRODUCT#1)` limited to the newest 10 `REVIEW#` rows (plus `GetItem` for `META`) |

The order is stored **twice**: as a summary under the customer (for AP2) and as the full order under `ORDER#id` (for AP3). That duplication is the whole point: each pattern reads one partition.

**Secondary indexes** cover patterns whose key differs. A **global secondary index (GSI)** is a second copy of the table with different keys, maintained by the database (asynchronously, so it is eventually consistent). To answer AP4 "products of a category" add `GSI1PK = CATEGORY#2`, `GSI1SK = PRODUCT#1` to each product item; to answer AP6 "pending orders" add `GSI2PK = STATUS#pending`, `GSI2SK = <order date>` — and note that a low-cardinality GSI key like `STATUS#pending` is itself a potential hot partition (section 7), so real systems shard it (`STATUS#pending#3`).

```text
// DynamoDB-style requests, shown as pseudocode — not run here, needs AWS
Query  TableName=shop  KeyCondition: PK = "CUSTOMER#1" AND begins_with(SK, "ORDER#")  ScanIndexForward=false  Limit=10
Query  TableName=shop  IndexName=GSI1  KeyCondition: GSI1PK = "CATEGORY#2"
```

**What just happened:** one physical table holds customers, orders, items, products and reviews; the generic `PK`/`SK` columns and the `TYPE#id` string prefixes keep the entity types apart. Every access pattern in section 1 (except a pure analytics scan) became one request. In return the schema is hard to read, every new pattern needs thought about keys, and ad-hoc questions ("revenue by city last quarter") belong in an analytics pipeline, not here. Single-table design is a **DynamoDB-specific** idiom; MongoDB and Cassandra users model differently.

## 6. Wide-column modelling (Cassandra style)

In Cassandra the rule is **one table per query**. The primary key is `((partition key), clustering columns)`; the query must name the partition key and may restrict clustering columns in order. You do not join; you **write the same fact into several tables**, one shaped for each query.

```mermaid
flowchart LR
    W["Application write:<br/>place order 101"] --> T1["orders_by_customer<br/>partition customer_id<br/>clustering order_date DESC"]
    W --> T2["items_by_order<br/>partition order_id<br/>clustering product_id"]
    W --> T3["orders_by_status<br/>partition status + day bucket<br/>clustering order_date"]
```

```sql
-- CQL — not run here, needs a Cassandra cluster
CREATE TABLE orders_by_customer (
    customer_id int, order_date date, order_id int, status text, total decimal,
    PRIMARY KEY ((customer_id), order_date, order_id)
) WITH CLUSTERING ORDER BY (order_date DESC, order_id DESC);

CREATE TABLE items_by_order (
    order_id int, product_id int, name text, quantity int, unit_price decimal,
    PRIMARY KEY ((order_id), product_id)
);

SELECT * FROM orders_by_customer WHERE customer_id = 1 LIMIT 10;    -- AP2: newest ten orders
SELECT * FROM items_by_order WHERE order_id = 101;                    -- AP3: items of one order
```

A **batch write** (or a logged batch) writes to all tables on each order, so the application — not the database — keeps the copies consistent. Two practical limits: keep partitions **bounded** (rule of thumb from Cassandra's documentation and community: tens of megabytes to low hundreds of megabytes per partition; use time buckets for unbounded series), and avoid **secondary indexes on high-cardinality columns** — design a table instead.

**What just happened:** AP2 and AP3 each have their own table, so each is a single-partition read, and the date ordering is baked into the storage via `CLUSTERING ORDER BY`. The cost is write-time work (three writes per order) and the discipline of updating all tables together.

## 7. Hot partitions and other anti-patterns

A **hot partition** (or **hot key**) is a partition that receives a disproportionate share of traffic, so one machine saturates while the others idle. Adding nodes does not help, because the hot key still maps to one node.

```mermaid
flowchart TD
    subgraph BAD["Partition key = today's date"]
        Writes1["All writes of the day"] --> HotNode["Node 3 saturated"]
        N1["Node 1 idle"]
        N2["Node 2 idle"]
    end
    subgraph GOOD["Partition key = date + shard 0..9"]
        Writes2["Writes of the day"] --> S0["shard 0"]
        Writes2 --> S1["shard 1"]
        Writes2 --> S9["shard 9"]
    end
```

Typical causes and fixes:

| Cause | Fix |
|---|---|
| Key is a low-cardinality value (status, date, country) | Add a high-cardinality component |
| One celebrity key (the most popular product, a viral post) | **Write sharding**: append a random or hashed suffix (`PRODUCT#1#0..9`) and read all suffixes; or cache the hot reads |
| Monotonically increasing key (timestamp or auto-increment as the partition key) | Spread with a prefix or bucket; keep time in the **sort** key |
| Time-series for one device forever | Time-bucketed partition keys |

**More anti-patterns:**

- **Modelling like SQL.** Normalised collections with references everywhere, joined in the application with several round trips. If the data is truly that relational, use a relational database.
- **Unbounded embedded arrays.** A "followers" list inside a user document; fine for a hundred, fatal for a million.
- **Scans as the main access path.** A full-table `Scan`/`find` over everything is a sign of a missing key or index.
- **Not planning the writes.** Duplicated data with no mechanism to keep it consistent.
- **Over-using one giant document** as a mini-database with many independently changing parts, so every update rewrites everything and concurrent updates collide.
- **Schema anarchy.** "Flexible" without a documented shape or a version field; readers break when an old item appears.

## 8. The shop, modelled three ways

The same business, three models. Reading the table is the best summary of this lesson.

| | Relational ([lesson 12](12_database_design_case_study.md) style) | Document (MongoDB style) | Key-value or wide-column (DynamoDB or Cassandra style) |
|---|---|---|---|
| Orders and items | `orders` + `order_items`, joined | One `orders` document with embedded `items[]` (snapshots) | `ORDER#id` partition with `META` and `ITEM#` rows; also `CUSTOMER#id` order summaries |
| Customer's order list (AP2) | `WHERE customer_id = ? ORDER BY order_date DESC` using an index | `find({customer_id: 1}).sort({order_date: -1})` using an index | One `Query` on `CUSTOMER#1`, sort key `ORDER#date#id`, reverse scan |
| Product page with reviews | Join `products` and a limited `reviews` query | Product document with embedded last 10 reviews, rest in `reviews` | One partition `PRODUCT#id` (`META` plus newest `REVIEW#` items) |
| Products by category (AP4) | `WHERE category_id = ?` | `find({category_id: 2})` with an index | GSI on `CATEGORY#id` or table `products_by_category` |
| Rename a product | Update 1 row | Update 1 product doc; order snapshots stay (by design); live copies to patch | Update the `META` item; patch live copies; snapshots stay |
| New ad-hoc report | Write SQL | Aggregation pipeline | Export to an analytics store |
| Consistency for "place order" | One ACID transaction | Multi-document transaction, or order doc as the unit | Transaction API on a few items, or design so one item changes |
| Main risk | Slow joins at huge scale | Unbounded arrays; stale copies | Wrong keys; hot partitions; many copies to maintain |

**What just happened:** no model is "better". The relational one is the most flexible and the safest for the unknown future; the document one fits an object-per-screen API; the key-based one buys predictable, scalable latency for a fixed list of patterns and costs you flexibility. A mature shop keeps **orders and payments relational**, and may put the **catalogue** in a document store, **sessions/carts** in key-value and **search** in a search engine (polyglot persistence, [lesson 13](13_nosql_fundamentals.md)).

## Visualize it

How the cost of one write grows with the number of copies, against the cost of one read, as the design moves from referencing towards denormalisation:

```mermaid
flowchart LR
    R0["Fully normalised<br/>reads: many lookups<br/>writes: 1 place"] --> R1["Embed bounded children<br/>reads: 1 lookup<br/>writes: 1 document"]
    R1 --> R2["Duplicate live fields<br/>reads: 1 lookup<br/>writes: 1 + number of copies"]
    R2 --> R3["Table per query<br/>reads: 1 lookup each<br/>writes: one per table, kept in sync by you"]
```

*Reading the diagram:* moving right makes reads cheaper and simpler and makes writes more expensive and more error-prone. The right place on this line depends on the **read-to-write ratio** and on **how often the duplicated field changes**: a product page viewed a million times a day and edited once a month justifies many copies; a field edited every minute does not.

## Common mistakes

- **Starting from entities instead of access patterns.** The entity diagram of [lesson 12](12_database_design_case_study.md) is the *first* step here, not the last. List the queries before choosing keys.
- **Embedding unbounded or shared data.** Reviews, comments, followers and shared products must be referenced or bucketed, not embedded.
- **Choosing a low-cardinality or monotonic partition key** (status, country, date, auto-increment) and creating a hot partition.
- **Duplicating data with no plan for updates.** Every live copy needs a mechanism (transaction, change stream, background job) and an acceptable staleness window.
- **Confusing snapshots with copies.** Prices, names and addresses on an order are *meant* to stay frozen; do not "fix" them by joining to the live product.
- **Relying on scans and filters.** `Scan` with a filter reads (and bills) the whole table; add a key or an index instead.
- **Forgetting limits.** Item/document size caps, per-partition throughput caps and partition-size guidance shape the model; check the product's current documentation.
- **Single-table design everywhere.** It is a DynamoDB optimisation for a *stable, known* pattern list; for a fast-changing product it can slow the team down.
- **No migration story.** A flexible schema still evolves; add a `schema_version` attribute and write readers that tolerate old shapes.

## Interview corner

**Q1. How does data modelling in NoSQL differ from relational modelling?**

<details><summary>Answer</summary>

Relational modelling starts with entities and normalises them; any query can be added later and the engine joins. NoSQL modelling starts from the **access patterns**: you choose partition and sort keys, embed or duplicate data so each pattern is a single-partition or single-document read, and accept the extra write work and consistency duty. Changing patterns later may require new tables or indexes and data migration.
</details>

**Q2. When do you embed and when do you reference in a document database?**

<details><summary>Answer</summary>

Embed data that is read together with its parent, is bounded in size (one-to-few) and belongs to one parent — order line items. Reference when the data is shared by many parents (products), unbounded (reviews, comments), changes independently, or must be queried on its own. Many-to-many is referenced. A hybrid keeps a small hot subset embedded (latest 10 reviews) and the rest referenced.
</details>

**Q3. What is a hot partition and how do you prevent it?**

<details><summary>Answer</summary>

One partition receiving much more traffic than others, so a single node saturates and scaling out does not help. It comes from low-cardinality keys (status, date), celebrity keys, or monotonically increasing keys. Prevent it with high-cardinality partition keys, adding a shard suffix (write sharding) or time bucket, moving time into the sort key, and caching hot reads.
</details>

**Q4. Explain single-table design in DynamoDB.**

<details><summary>Answer</summary>

Several entity types share one table with generic `PK` and `SK` attributes and type-prefixed values (`CUSTOMER#1`, `ORDER#101`). Items that are read together share a partition key and are distinguished by the sort key, so one `Query` returns, say, an order and its items, and `begins_with` on the sort key filters by type. Extra patterns use global secondary indexes. It minimises round trips and cost for known patterns, at the price of readability and flexibility.
</details>

**Q5. How do you model "one table per query" in Cassandra, and what is the cost?**

<details><summary>Answer</summary>

For each query define a table whose partition key is the input the query supplies and whose clustering columns give the required order and range (`orders_by_customer` with `order_date DESC`). The application writes every fact to all relevant tables. Reads are single-partition and fast; the costs are write amplification, more storage, and the responsibility to keep the copies consistent (and to keep partitions bounded).
</details>

**Q6. What are the costs of denormalisation and how do you manage them?**

<details><summary>Answer</summary>

More work per write, risk that copies diverge, more storage, harder schema changes. Manage by freezing intentional snapshots (they are never updated), referencing instead of copying fields that change often, updating live copies in a transaction or via change events with an accepted staleness window, and periodically reconciling or rebuilding derived tables from the source of truth.
</details>

**Q7. Design a store for a chat application: send messages, show a conversation, list a user's conversations.**

<details><summary>Answer</summary>

Access patterns: append a message; read the latest N messages of a conversation (with paging back); list a user's conversations by last activity. Key design: `messages` with partition key `(conversation_id, month_bucket)` and clustering `message_id` (time-ordered, e.g. a time-based UUID or ULID) descending — bounded partitions and a range read for "latest N"; `conversations_by_user` with partition `user_id` and clustering `last_activity DESC`, updated on every message (denormalised write). Very large group chats may need sharded keys to avoid hot partitions; unread counts live in a key-value store.
</details>

## Exercises

Design exercises; the lab implements the shop versions in code.

### Exercise 1 — embed or reference? (easy)

For each relationship choose embed or reference: (a) an order and its line items; (b) a blog post and its comments (a post may have thousands); (c) a user and their shipping addresses (at most five); (d) a product and the categories it belongs to (many-to-many).

<details><summary>Solution</summary>

(a) Embed — read together, bounded, owned by one order. (b) Reference (or hybrid: embed the latest few) — unbounded. (c) Embed — few, owned by the user, read together. (d) Reference ids (or duplicate the category name as a snapshot) — many-to-many.
</details>

### Exercise 2 — pick the partition key (easy)

For an IoT system with 1 million devices each sending a reading every 10 seconds, queried as "readings of device X in the last hour", choose the partition key and sort key and say what you would add if devices run for years.

<details><summary>Solution</summary>

Partition key `device_id`; sort key `timestamp`. A device's partition grows forever (about 8,600 rows a day), so add a time bucket: partition key `(device_id, month)` (or day), and a query for the last hour touches one or two buckets. Avoid `timestamp` or date alone as the partition key — all writes would hit one partition.
</details>

### Exercise 3 — spot the hot key (medium)

A ticketing site uses `event_id` as the partition key for bookings. A mega-concert goes on sale and one partition is throttled while the rest idle. Give two fixes and the cost of each.

<details><summary>Solution</summary>

(1) **Write sharding:** partition key `event_id#shard` with a random `shard` 0–N−1; reads for the whole event query all N shards and merge (read cost × N, and counting seats needs aggregation). (2) **Move the contended resource out:** hold the remaining-seat counter in an in-memory store or a single serialised queue (waiting room) so the table receives paced writes; cost is an extra component and consistency between it and the table. Possibly also cache the read-heavy event page.
</details>

### Exercise 4 — design the access-pattern table (medium)

A library app needs: show a member's current loans, show the history of a copy, find overdue loans, and look up a book by ISBN. Write the access patterns as (input → output) and sketch keys for a DynamoDB-style table.

<details><summary>Solution</summary>

Patterns: member → open loans; copy → all loans, newest first; (all) → overdue loans; ISBN → book. Keys: `PK=MEMBER#id`, `SK=LOAN#<due-date>#<loan-id>` (open loans only, or filter on a status attribute); `PK=COPY#id`, `SK=LOAN#<start-date>#<loan-id>` (a second item per loan — the duplicate that gives the copy history); `PK=BOOK#isbn`, `SK=META`. Overdue loans: a GSI with `GSI1PK=OVERDUE#<shard>` and `GSI1SK=<due-date>` that is populated only while a loan is open (a *sparse index*: items without the attribute are not indexed), sharded to avoid a hot partition.
</details>

### Exercise 5 — count the writes (medium)

A product name is copied into 40,000 order-item snapshots, 3 live category cards and 1 search document. The marketing team renames the product. How many items must be updated and which should not be?

<details><summary>Solution</summary>

Update the source product item (1), the 3 live cards and the search document (1) = 5 writes. Do **not** update the 40,000 snapshots: they record what the customer bought at the time. If someone proposes updating them, the real question is whether order history should show the current name (it shouldn't, for invoices).
</details>

### Exercise 6 — migrate a relational schema (hard)

Take the library schema of [lesson 12](12_database_design_case_study.md) (members, books, copies, loans, reservations) and sketch a document-store design for the screens "book detail" and "my account". State what you embed, what you reference, and what you duplicate.

<details><summary>Solution</summary>

`books` document: isbn, title, year, `authors: [{id, name}]` (small, bounded, names duplicated live — rarely change), `copy_count` and `available_count` (live counters, updated by lending transactions, or computed lazily), plus `copies` referenced (many, changing). `members` document: profile, `current_loans: [{loan_id, title, due_on}]` (bounded by the loan limit; title and due date are *snapshots*), `reservations: [{book_id, title, status}]`. `loans` collection: one document per loan, referencing `member_id` and `copy_id`, kept for history and queries (overdue, per copy). The copy-level "one open loan per copy" rule now needs a unique partial index or a transaction in the lending code; **availability counters** are denormalised and require careful updates — an honest weakness compared to the relational design.
</details>

## Recap

- NoSQL modelling is **access-pattern first**: list every read and write with its input, output, frequency and consistency need before choosing keys.
- **Embed** bounded data read together and owned by one parent; **reference** shared, unbounded or independently changing data; use a **hybrid** for a small hot subset.
- **Denormalisation** trades cheaper reads for costlier, riskier writes; snapshots (never updated) are free, live copies need an update plan.
- The **partition key** (high cardinality, even load, known at query time, bounded) picks the machine; the **sort key** orders items inside it so ranges are cheap.
- **Single-table design** (DynamoDB) stores several entity types under generic `PK`/`SK` keys so each pattern is one request; GSIs add other key shapes.
- In **Cassandra** write one table per query and keep partitions bounded.
- **Hot partitions** come from low-cardinality, celebrity or monotonic keys; fix with sharded keys, time buckets and caching.

## Go deeper

- [MongoDB — Data modeling](https://www.mongodb.com/docs/manual/data-modeling/) — the official guide to embedding versus referencing, with named design patterns (subset, bucket and more).
- [DynamoDB — Best practices for designing and architecting with DynamoDB](https://docs.aws.amazon.com/amazondynamodb/latest/developerguide/best-practices.html) — partition-key design, hot keys, secondary indexes and single-table guidance from the vendor.
- [The DynamoDB Book (Alex DeBrie)](https://www.dynamodbbook.com/) — the long-form treatment of access-pattern-first and single-table design.
- [Cassandra — Data modeling](https://cassandra.apache.org/doc/latest/cassandra/developing/data-modeling/index.html) — query-first modelling, partition design and the one-table-per-query approach.
- [AWS re:Invent 2019 — Amazon DynamoDB deep dive: advanced design patterns (Rick Houlihan, DAT403)](https://www.youtube.com/watch?v=6yqfmXiZTlM) — the talk that made single-table design widely known.
- [Designing Data-Intensive Applications](https://dataintensive.net/) — chapters 2 and 6 cover data models and partitioning with the reasoning behind every rule above.

**Next:** [lesson 15 — Replication, sharding and scaling](15_replication_sharding_and_scaling.md).
