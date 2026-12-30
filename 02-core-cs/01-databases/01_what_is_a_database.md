# What is a database — and why not just use files?

**02 · Core CS › Databases · Lesson 01** · ~60 min · Level: Core · Prerequisites: [Python basics](../../01-python/README.md) (you only need to be able to read a little Python) · updated: 2026-11-12

> **Next steps in this track:** this lesson is pure concepts. From [lesson 02](02_relational_model_and_keys.ipynb) on you will run real SQL on a small shop database inside notebooks.

## What you'll learn

- Explain the difference between **data** and **information**, and why storing data is the easy half of the problem.
- List the problems that plain files cause as soon as several people or programs share them — and which of those a **database management system (DBMS)** solves.
- Describe the three guarantees a DBMS gives you — **concurrency control, integrity and recovery** — and name the four letters of **ACID**.
- Tell **OLTP** (running the business) from **OLAP** (analysing the business) and say why they are built differently.
- Place the main database families (relational, key-value, document, wide-column, graph, search, time-series, vector) on one map and pick a sensible one for a given job.
- Follow a query on its journey through a DBMS, and say where **SQLite**, **PostgreSQL** and **MySQL** fit.

## Big picture

Imagine a small online shop. On day one the owner keeps orders in a spreadsheet. On day thirty two employees edit it at the same time and one overwrites the other's work. On day ninety someone types "Bengaluru" in one row and "Bangalore" in another, so a report of sales per city is quietly wrong. On day two hundred the laptop dies half-way through saving. And on day three hundred somebody asks "which customers who bought a phone also bought a case?" and the spreadsheet cannot answer without an afternoon of manual work.

Every one of those failures has a name — **lost update, inconsistent data, crash during write, slow ad-hoc question** — and a **database** is the machinery invented to prevent them. A database is an *organised collection of data*; a **database management system (DBMS)** is the software that stores it, protects it and answers questions about it. People say "database" for both. (We follow that habit but will say "DBMS" when the distinction matters.)

An everyday analogy: a **library**. A pile of books on the floor is "data stored". A library adds a catalogue (so you can find things quickly), rules (one copy cannot be lent to two people at once), a librarian (so nobody tears out pages) and a procedure for what to do after a flood (backups). The books are the same; the *system around them* is what makes the library useful and trustworthy. That system is the DBMS.

Where this shows up later: lessons 02–08 teach the relational model and SQL; [lesson 09](09_normalization.md) (normalization) is about arranging data so it contains no contradictions; lessons 10–11 (indexes and transactions) open up the engine; lessons 13–15 cover NoSQL and scaling; and the [system design track](../../10-system-design/README.md) uses databases in every design.

## 1. Data, information and knowledge

**Data** is raw recorded facts: `"Asha Rao"`, `699.0`, `2025-03-02`. Alone they mean little. **Information** is data in a context that answers a question: *"Asha Rao bought a 699.0 phone on 2 March 2025"*. **Knowledge** is what you conclude from many pieces of information: *"customers in Bengaluru re-order within 6 weeks"*.

| Level | Example | Who produces it |
|---|---|---|
| Data | `699.0`, `2025-03-02`, `"Asha Rao"` | an application writing to storage |
| Information | "Order 101 was placed by Asha Rao on 2025-03-02 and totalled 738.0" | a query that connects facts |
| Knowledge | "Delivered orders in 2025 average about 6 % higher in Q4" | analysis built on many queries |

A database stores data **plus the description of its structure** (that this number is a *price*, in the *products* table, and must be positive). That description is called **metadata** — "data about data" — and it is what lets a DBMS turn data into information without a human re-explaining the layout every time.

## 2. Why not just use files?

Files are the natural first choice: a CSV, a JSON file, a pickle. For one person and one program they are excellent. Python makes this easy:

```python
import csv

def add_order(path, order_id, customer, total):
    with open(path, "a", newline="") as f:
        csv.writer(f).writerow([order_id, customer, total])
```

The trouble starts when the file becomes **shared, large or important**. Here is the list that motivated the invention of DBMSs in the 1960s and 1970s:

| Problem with plain files | What goes wrong | What a DBMS does instead |
|---|---|---|
| **Searching** | to find order 4,213,877 the program reads the file from the top | keeps **indexes** ([lesson 10](10_indexes_and_query_performance.ipynb)) and finds it in a handful of disk reads |
| **Redundancy and inconsistency** | the customer's address is copied into every order row; one copy is updated, the rest are not | stores each fact once, and uses **keys** to refer to it (lessons 02 and 09) |
| **Integrity** | nothing stops `price = -5` or an order for a customer who does not exist | **constraints** the DBMS enforces on every write ([lesson 02](02_relational_model_and_keys.ipynb)) |
| **Concurrent access** | two programs read the file, both change it, the second save erases the first | **concurrency control**: locks or versioning, so users do not step on each other ([lesson 11](11_transactions_and_concurrency.md)) |
| **Atomicity** | the program crashes after writing the order line but before the payment line | **transactions**: a group of changes happens completely or not at all |
| **Durability** | a power cut during a write leaves a half-written, corrupt file | a **write-ahead log** lets the DBMS recover to a clean state |
| **Security** | anyone who can open the file can read and change everything | users, roles and per-table permissions |
| **Data independence** | every program that reads the file knows its exact byte layout; change a column and all of them break | programs ask for data **by name**, not by position or byte offset |
| **Ad-hoc questions** | each new question needs a new program | one query language, **SQL**, for all of them |

The last two rows are the most important idea of the whole subject: **separating what you want from how it is stored.** In a file-based program *you* write the loops. In a database you *declare* the result — "the total per customer, highest first" — and the DBMS chooses the loops. Section 5 shows how.

Let us feel the difference with a tiny experiment you can run: two "users" append to the same list stored as text, naively.

```python
import json, tempfile, os

path = os.path.join(tempfile.mkdtemp(), "stock.json")
json.dump({"widgets": 10}, open(path, "w"))

# user A and user B both read the stock...
a = json.load(open(path))
b = json.load(open(path))
# ...A sells 3, B sells 4, each writes back what *they* think the new value is
a["widgets"] -= 3
b["widgets"] -= 4
json.dump(a, open(path, "w"))
json.dump(b, open(path, "w"))
print(json.load(open(path)))      # {'widgets': 6}
```

Ten widgets minus three minus four should be **3**. The file says **6**: A's sale vanished. This is the **lost update** anomaly. Nothing crashed and no error was raised — the data is simply wrong. A DBMS prevents it by making each of those read-modify-write sequences either run one at a time or detect the conflict (lesson 11 shows how).

**What just happened:** both programs read the same starting value (10), computed their own result independently, and the last writer won. Files have no notion of "someone else is working on this". That missing notion — *coordination between users* — is exactly what concurrency control adds.

## 3. What a DBMS actually guarantees

Think of the guarantees as three promises.

### 3.1 Concurrency — many users at once, as if one at a time

A DBMS lets thousands of sessions read and write simultaneously, yet each one gets a consistent view. The mechanisms (locking, multiversioning) are [lesson 11](11_transactions_and_concurrency.md). For now remember the contract: *the outcome should be as if the operations had run one after another.*

### 3.2 Integrity — only valid data gets in

You declare the rules once, in the schema, and the DBMS refuses writes that break them: a price must be positive, an email must be unique, an order must belong to an existing customer. Rules enforced **in the data layer** hold no matter which application, script or intern touches the data. [Lesson 02](02_relational_model_and_keys.ipynb) demonstrates each kind on the shop database.

### 3.3 Recovery — survive crashes

Before changing the actual data pages, a DBMS first appends a description of the change to a **log** on disk (the *write-ahead log*). After a crash it replays or undoes the log so that every finished change is present and every unfinished one is gone. You never see a half-applied change.

### 3.4 ACID — the four letters

The promises above are usually bundled as **transactions** with the **ACID** properties. A *transaction* is a group of operations treated as one unit, such as "subtract stock, create the order, record the payment".

| Letter | Property | One-line meaning | Everyday example |
|---|---|---|---|
| **A** | Atomicity | all or nothing | a money transfer either moves the money or does nothing — never "debited but not credited" |
| **C** | Consistency | a transaction takes the database from one valid state to another, respecting every rule | after the transfer the total money is unchanged and no balance breaks a rule |
| **I** | Isolation | concurrent transactions don't see each other's half-done work | two people booking the last seat: one wins, the other is told it is gone |
| **D** | Durability | once committed, it stays committed — even after a crash | the "order confirmed" screen means the order survives a power cut |

This is a preview; lesson 11 digs into isolation levels and what can still go wrong. For now: *ACID is a package of promises about transactions, and it is the main reason people trust relational databases with money.*

## 4. OLTP and OLAP — two very different workloads

Not all database work looks alike.

| | **OLTP** — online transaction processing | **OLAP** — online analytical processing |
|---|---|---|
| Purpose | run the business: place an order, update a profile | understand the business: revenue per region per month |
| Typical query | touch **a few rows**: "order 4213" | scan **millions of rows**, aggregate a few columns |
| Operations | many small reads **and writes** | mostly big reads; data is loaded in batches |
| Users | customers and applications — thousands at once | analysts and dashboards — few at once |
| Latency goal | milliseconds | seconds to minutes is fine |
| Storage layout | **row-oriented**: all columns of a row stored together | **column-oriented**: each column stored together, compresses well |
| Schema style | normalised ([lesson 09](09_normalization.md)) to avoid duplication | often denormalised **star schemas** |
| Examples | PostgreSQL, MySQL, SQLite, Oracle | BigQuery, Snowflake, Redshift, ClickHouse, DuckDB |

Why two layouts? Suppose a table has 20 columns and 100 million rows, and you ask for the average of one column. A row store must read all 20 columns of every row off disk to get that one. A column store reads just the one column (and it compresses well, because the values are all alike). In the other direction, to load *one customer's entire row* a row store reads one contiguous chunk, while a column store gathers 20 separate pieces.

```mermaid
flowchart LR
    APP["Web and mobile apps"] --> OLTP[("OLTP database<br/>PostgreSQL or MySQL")]
    OLTP -- "nightly or streaming copy (ETL / CDC)" --> WH[("Data warehouse<br/>columnar")]
    WH --> BI["Dashboards and reports"]
    WH --> ML["Analysts and ML models"]
```

Real companies run both and **copy data from the first to the second** (the copy process is called ETL — extract, transform, load — or CDC, change data capture), so that heavy analytical queries never slow down customers. The SQL you learn in this track works on both; [lesson 16](16_sql_for_analytics_patterns.ipynb) covers analytics patterns.

## 5. How a query travels through a DBMS

You write `SELECT name FROM customers WHERE city = 'London'`. You never say *how* to find London customers. Inside the DBMS, several components cooperate:

```mermaid
flowchart TD
    C["Client sends SQL text"] --> P["Parser<br/>checks the syntax"]
    P --> A["Analyzer<br/>do the tables and columns exist?"]
    A --> O["Optimizer<br/>chooses a plan using statistics"]
    O --> E["Executor<br/>runs the plan step by step"]
    E --> S["Storage engine<br/>pages, buffer cache, indexes"]
    S --> D[("Disk files")]
    E --> R["Result rows back to the client"]
    S -. "changes are logged first" .-> L[("Write-ahead log")]
```

1. The **parser** turns the text into a tree and rejects syntax errors.
2. The **analyzer** checks that `customers` and `city` exist and that you are allowed to read them.
3. The **optimizer** is the clever part. For one query there are many correct *plans* — scan the whole table, or use an index on `city`; join A then B, or B then A. It estimates the cost of each from **statistics** (how many rows, how many distinct cities) and picks the cheapest. This is why SQL is called **declarative**: you state the result, it finds the method.
4. The **executor** runs the plan, asking the **storage engine** for pages of data. Recently used pages stay in a memory **buffer cache**, so repeated work is fast.
5. Changes (INSERT/UPDATE/DELETE) are written to the **write-ahead log** before the data pages, which is what makes recovery possible.

You will watch the optimizer's decisions yourself in [lesson 10](10_indexes_and_query_performance.ipynb) (`EXPLAIN`).

## 6. The landscape at a glance

"Database" covers several families built for different jobs. Don't memorise products yet; learn the **shapes of data** each family is good at.

```mermaid
flowchart LR
    DB["Databases"] --> REL["Relational (SQL)<br/>tables, keys, joins"]
    DB --> NOSQL["NoSQL<br/>'not only SQL'"]
    NOSQL --> KV["Key-value<br/>Redis, DynamoDB"]
    NOSQL --> DOC["Document<br/>MongoDB, Firestore"]
    NOSQL --> WC["Wide-column<br/>Cassandra, HBase"]
    NOSQL --> GR["Graph<br/>Neo4j"]
    DB --> SPEC["Specialised engines"]
    SPEC --> SE["Search<br/>Elasticsearch, OpenSearch"]
    SPEC --> TS["Time-series<br/>InfluxDB, TimescaleDB"]
    SPEC --> VEC["Vector<br/>pgvector, Milvus"]
    REL --> OLTPX["OLTP engines<br/>PostgreSQL, MySQL, SQLite"]
    REL --> OLAPX["Analytical engines<br/>BigQuery, Snowflake, DuckDB"]
```

| Family | Data shape | Strength | Typical use | Watch out for |
|---|---|---|---|---|
| **Relational** | tables with rows and columns, linked by keys | flexible queries (joins), strong integrity, ACID | orders, accounts, inventory, most business data | scaling writes across many machines is harder |
| **Key-value** | one key → one opaque value | extremely fast lookups, simple to scale | caches, sessions, rate limiters, shopping carts | you can only ask by key |
| **Document** | self-contained JSON-like documents | flexible, nested data that is read as a whole | product catalogues, content, user profiles | joins and cross-document consistency are weaker |
| **Wide-column** | rows grouped by a partition key, huge and sparse | massive write throughput, horizontal scale | event logs, messaging, IoT | you must design tables around your queries |
| **Graph** | nodes and edges | queries that follow relationships many hops deep | social networks, fraud rings, recommendations | not for bulk number crunching |
| **Search** | inverted index over text | full-text search and relevance ranking | site search, log search | not the primary store of truth |
| **Time-series** | (timestamp, value) streams | fast ingest, compression, time-window queries | metrics, sensors, finance ticks | general-purpose queries are limited |
| **Vector** | embeddings (lists of numbers) | "find the most similar" queries | semantic search, retrieval for LLMs | approximate answers by design |

Two things to take away. First, the default for business data is relational: **start with PostgreSQL unless you can say why not**. Second, most real systems use **several stores together** (*polyglot persistence*): orders in PostgreSQL, sessions in Redis, search in Elasticsearch. Lessons 13–15 develop this. (The product examples above are as of November 2026; the families are older and more stable than the products.)

## 7. SQLite, PostgreSQL and MySQL — where they fit

Three relational systems you will meet constantly:

| | **SQLite** | **PostgreSQL** | **MySQL** |
|---|---|---|---|
| Runs as | a **library** inside your program; the whole database is one file | a **server** process that clients connect to over the network | a **server** process |
| Setup | none — Python ships with it | install and administer a server | install and administer a server |
| Strengths | zero configuration, tiny, extremely reliable; used in phones, browsers, apps | richest SQL (window functions, JSON, extensions), strict standards, strong integrity | very widely deployed, fast simple reads, huge ecosystem |
| Concurrency | many readers, **one writer at a time** | many readers and writers (MVCC) | many readers and writers |
| Best for | local apps, prototypes, tests, learning, small sites | the default for serious applications | web applications, especially legacy stacks |

This course runs everything on **SQLite** because it needs nothing installed and the SQL you write is 90 % the same elsewhere. Wherever behaviour differs — string concatenation, `LIMIT`, integer division, date functions — the lessons add a short "In PostgreSQL / MySQL" note. SQLite's own documentation has an honest page on [when to use it](https://www.sqlite.org/whentouse.html) and when not to.

Python can talk to SQLite directly:

```python
import sqlite3

conn = sqlite3.connect(":memory:")            # a throwaway database that lives in RAM
conn.execute("CREATE TABLE t (id INTEGER PRIMARY KEY, name TEXT)")
conn.execute("INSERT INTO t (name) VALUES ('hello')")
print(conn.execute("SELECT id, name FROM t").fetchall())   # [(1, 'hello')]
```

From [lesson 02](02_relational_model_and_keys.ipynb) on, the course's helper `run_sql(conn, "SELECT …")` wraps this and shows results as tables.

## Visualize it

One picture to keep: where each concern lives when you use files versus a DBMS.

```mermaid
flowchart LR
    subgraph FILES["With plain files: every application re-implements it"]
        A1["App 1<br/>parsing, locking, search, validation"] --> F[("data file")]
        A2["App 2<br/>parsing, locking, search, validation"] --> F
    end
    subgraph DBMSX["With a DBMS: the engine does it once"]
        B1["App 1<br/>sends SQL"] --> E["DBMS<br/>locking, indexes, constraints, recovery"]
        B2["App 2<br/>sends SQL"] --> E
        E --> D[("data files")]
    end
```

**Reading the diagram:** on the left, every program contains its own copy of the hard parts, and any one of them that forgets a rule corrupts the file for all. On the right, the hard parts live in one place and are written (and tested) by specialists; applications only say *what* they want. That shift is called **data independence**, and it is the reason databases won.

## Common mistakes

- **"A database is just a fancy spreadsheet."** A spreadsheet is a single-user tool where structure is a habit; a database *enforces* structure, handles concurrent users and recovers from crashes. Use the right one for shared, important data.
- **"NoSQL means no schema, so no design needed."** The schema just moves into your application code, where it is less visible and easier to violate. Document and key-value stores still need careful design ([lesson 14](14_nosql_data_modeling.md)).
- **"NoSQL is faster than SQL."** Speed depends on the access pattern, not the label. A key lookup in Redis beats a join, but a PostgreSQL index lookup is also microseconds. Pick by data shape and guarantees, not by fashion.
- **Putting validation only in the application.** Another script, a future colleague or a bug will bypass it. Keep the essential rules (not-null, unique, foreign keys, checks) in the database as well.
- **Using one database for transactions and heavy analytics.** A long report query can slow every customer. Copy data to a replica or warehouse for analysis.
- **Confusing the database with the DBMS** and "SQL" with "a database". SQL is a *language*; PostgreSQL is a *DBMS*; the data it manages is the *database*.
- **Assuming ACID is free.** Guarantees cost performance; some systems relax them on purpose ([lesson 13](13_nosql_fundamentals.md)). Know which guarantee you are giving up.
- **Treating SQLite as a toy.** It is among the most widely deployed software in the world and perfectly good for many production uses — but it has one writer at a time and no network server.

## Interview corner

**Q1. What is a DBMS and why not store data in files?**

<details><summary>Answer</summary>

A DBMS is software that stores data, enforces rules on it, lets many users use it at once, recovers it after crashes and answers questions through a query language. Plain files leave all of that to every application: you get slow searches, duplicated and inconsistent data, lost updates when two programs write at once, corrupt files after a crash, and a new program for every new question. A DBMS centralises those solutions once and separates *what* you want from *how* it is stored.
</details>

**Q2. Explain ACID with an example.**

<details><summary>Answer</summary>

In a bank transfer: *Atomicity* — the debit and credit both happen or neither does. *Consistency* — the transaction moves the database between valid states (total money unchanged, no rule violated). *Isolation* — a concurrent transaction never sees the money "in flight". *Durability* — once the transfer is confirmed, it survives a crash. Consistency is the odd one: the database enforces declared constraints, while the application is responsible for the rest of the business rules.
</details>

**Q3. OLTP vs OLAP?**

<details><summary>Answer</summary>

OLTP handles many small, fast read-write transactions touching a few rows (checkout, profile update) and uses normalised, row-oriented storage. OLAP runs few, large, read-heavy queries that scan and aggregate millions of rows (monthly revenue by region) and often uses column-oriented storage and denormalised star schemas. Companies keep them apart and feed the warehouse from the OLTP database so reports do not slow customers down.
</details>

**Q4. What does it mean that SQL is declarative?**

<details><summary>Answer</summary>

You describe the result you want, not the steps to compute it. The optimizer picks the plan — which index to use, in which order to join — from statistics about the data. The same query can therefore get faster when an index is added or data grows, without being rewritten.
</details>

**Q5. When would you choose a document or key-value store over a relational database?**

<details><summary>Answer</summary>

Key-value for very fast lookups by a single key where you never query by other fields — sessions, caches, counters. Document when an entity is naturally a self-contained nested object read and written as a whole and the shape varies between records — product catalogues, content. If you need flexible ad-hoc queries, joins and multi-row transactions, relational remains the safer default. Many systems use both.
</details>

**Q6. SQLite vs PostgreSQL — when is each appropriate?**

<details><summary>Answer</summary>

SQLite is an embedded library with a single-file database: perfect for mobile and desktop apps, tests, prototypes and low-write-volume sites, with no administration. It allows only one writer at a time and has no network access. PostgreSQL is a client-server system with concurrent writers, richer SQL features, roles and replication — the default for multi-user server applications.
</details>

**Q7. What is a transaction?**

<details><summary>Answer</summary>

A group of database operations treated as one logical unit that is atomic, isolated from other sessions while running, and durable once committed. If any step fails you roll back and the database looks as if none of them ran.
</details>

## Exercises

These are thinking questions: answer in your own words first, then open the solution.

### Exercise 1 — name the failure (easy)

For each story, name the file-based problem from the table in section 2: (a) two cashiers each record a sale; only one sale appears at the end of the day. (b) Customer "Priya" appears with three different spellings of her email, and a marketing campaign mails her three times. (c) The server lost power in the middle of saving; the file will not open.

<details><summary>Solution</summary>

- (a) **Concurrent access / lost update** — both read the old state, each wrote back its own result, the last write won.
- (b) **Redundancy and inconsistency** — the same fact is stored in several places and the copies drifted apart. One customer row referenced by key, with a UNIQUE email, prevents it.
- (c) **Durability / atomicity** — a write was interrupted with no log to roll forward or back.
</details>

### Exercise 2 — OLTP or OLAP? (easy)

Classify each workload and justify in one sentence: (a) "mark order 4213 as shipped"; (b) "average basket size per country for the last three years"; (c) "show the 10 most recent messages in this chat"; (d) "which product categories lost revenue year over year?"

<details><summary>Solution</summary>

(a) OLTP — a single-row write. (b) OLAP — scans years of orders and aggregates. (c) OLTP — a small indexed read, latency-critical. (d) OLAP — a multi-year aggregate with comparison. The test: *how many rows are touched, and how fast must the answer come back?*
</details>

### Exercise 3 — choose a store (medium)

Pick a sensible primary store for each and say what extra store (if any) you would add: (a) a bank's account ledger; (b) a login-session service handling 200,000 requests per second; (c) a "people you may know" feature on a social network; (d) a search box over 5 million product descriptions.

<details><summary>Solution</summary>

(a) Relational with full ACID (PostgreSQL), no compromise on integrity. (b) Key-value store (Redis) with expiry; sessions are looked up only by id. (c) A graph database, or relational tables traversed with recursive queries at smaller scale; friends-of-friends is a multi-hop traversal. (d) A search engine (Elasticsearch or OpenSearch) fed from the primary relational store, which remains the source of truth.
</details>

### Exercise 4 — spot the missing guarantee (medium)

A developer stores a shopping cart as a JSON file per user and says "we don't need a database". List three concrete things that will eventually break, and which DBMS feature each needs.

<details><summary>Solution</summary>

1. Two browser tabs update the cart simultaneously → lost update → concurrency control. 2. A crash while rewriting the file leaves it half-written → atomic writes and a log (recovery). 3. "Which carts contain product 7?" for a flash-sale alert requires opening every file → indexes and a query language. Also acceptable: no integrity (a cart can reference a deleted product), no access control.
</details>

### Exercise 5 — trace the query (medium)

For `SELECT name FROM customers WHERE city = 'London' ORDER BY name`, state in order which components touch the query and what each decides. Then explain how adding an index on `city` changes the outcome without changing the SQL.

<details><summary>Solution</summary>

Parser (valid syntax?) → analyzer (does `customers.city` exist, are you permitted?) → optimizer (estimates cost of a full scan versus an index lookup on `city`, and of sorting by `name`) → executor (runs the chosen plan against the storage engine and buffer cache) → rows returned. Adding the index gives the optimizer a cheaper plan — jump straight to the London entries instead of reading every row — so the same SQL runs faster. That is data independence in action.
</details>

### Exercise 6 — design the architecture (hard)

An online store sees 500 checkouts per minute and wants a dashboard of revenue by hour that refreshes every minute. A manager's proposal: run the dashboard query directly on the orders database. Argue for or against, and sketch an alternative.

<details><summary>Solution</summary>

Against, if the dashboard scans large ranges: its read-heavy aggregate competes with checkout transactions for CPU, disk and locks, and customers see slowness. Alternatives, from simple to heavy: (1) point the dashboard at a **read replica** of the database; (2) maintain a small pre-aggregated **summary table** updated on each order or every minute, so the dashboard reads a few rows; (3) stream changes (CDC) to a **warehouse** such as BigQuery or ClickHouse for all analytics. At 500 checkouts a minute option 1 or 2 is enough; option 3 is for when analytics grow.
</details>

## Recap

- **Data** becomes **information** when put in context; a database stores both the data and the metadata that describes it.
- Plain files break on search speed, duplication, validation, concurrency, crashes and ad-hoc questions; a **DBMS** solves these once, centrally.
- A DBMS promises **concurrency control, integrity and recovery**, packaged as transactions with **ACID**.
- **OLTP** = many small transactions on few rows (row stores); **OLAP** = few big scans and aggregates (column stores, warehouses).
- SQL is **declarative**: the parser, analyzer, optimizer and executor decide *how*; you say *what*.
- Families: relational, key-value, document, wide-column, graph, search, time-series, vector. Default to relational; combine stores when needs differ.
- **SQLite** is an embedded single-file engine (used in this course); **PostgreSQL** and **MySQL** are client-server systems.

## Go deeper

- [CMU 15-445 — Introduction to Database Systems](https://15445.courses.cs.cmu.edu/) — Andy Pavlo's university course with free lectures; the best next step for how engines really work.
- [SQLite — Appropriate uses for SQLite](https://www.sqlite.org/whentouse.html) — an honest official page on where an embedded database fits and where it does not.
- [PostgreSQL documentation — Tutorial: Introduction](https://www.postgresql.org/docs/current/tutorial.html) — the official, readable start for the most popular open-source relational database.
- [Designing Data-Intensive Applications (Martin Kleppmann)](https://dataintensive.net/) — the standard book on storage, replication, transactions and the NoSQL landscape.
- [Martin Fowler — Polyglot Persistence](https://martinfowler.com/bliki/PolyglotPersistence.html) — the short essay behind using several kinds of database in one system.
- [SQLBolt](https://sqlbolt.com/) — short interactive SQL lessons you can start right after [lesson 03](03_sql_basics_select.ipynb).

**Next:** [lesson 02 — The relational model and keys](02_relational_model_and_keys.ipynb).
