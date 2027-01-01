# Transactions and concurrency — keeping data correct when many users act at once

**02 · Core CS › Databases · Lesson 11** · ~100 min · Level: Core · Prerequisites: [lesson 08 — Modifying data and DDL](08_modifying_data_and_ddl.ipynb), [lesson 09 — Normalization](09_normalization.md), [lesson 10 — Indexes and query performance](10_indexes_and_query_performance.ipynb) · updated: 2026-11-12

> **Companion lab:** [`11_transactions_and_concurrency_lab.ipynb`](11_transactions_and_concurrency_lab.ipynb) — two real database connections to one SQLite file: watch commits, rollbacks, locks, a lost update and its three fixes, a write-skew simulation, and what SQLite does *differently* from PostgreSQL.

## What you'll learn

- Define a **transaction** and use `BEGIN`, `COMMIT`, `ROLLBACK` and savepoints.
- Explain **ACID** and which part of a database implements each letter.
- Describe the concurrency anomalies — **dirty read, non-repeatable read, phantom read, lost update, write skew** — with a timeline for each.
- Say which **isolation level** prevents which anomaly, and what the common databases use by default.
- Compare **locking (2PL)** with **MVCC** and explain how SQLite's model differs from PostgreSQL's.
- Explain **deadlocks** and how to avoid them, and choose between **pessimistic** and **optimistic** concurrency control.

## Big picture

You transfer 100 from your savings to your checking account. Two things must happen: savings goes down by 100, checking goes up by 100. If the server crashes after the first and before the second, 100 has vanished. If a statement of your bank's monthly report runs in the middle, it may see the money in neither account — or in both. And if you and your partner each press "withdraw" on the last 100 at the same moment, both withdrawals might succeed.

All of these problems disappear if the database lets you group statements into a **transaction** and promises certain guarantees about it. Think of a transaction as a **sealed envelope** of changes: either the whole envelope is accepted, or none of it is, and while you are writing it nobody sees half of it.

| Problem | Without transactions | With transactions |
|---|---|---|
| crash between two related writes | half the change is stored | all or nothing (atomicity) |
| invalid result (negative balance) | stored | rejected, change undone (consistency) |
| two users at once | they interleave and corrupt data | behave as if one after the other (isolation) |
| power cut after "success" | data may be lost | committed data survives (durability) |

This lesson sits between [lesson 10](10_indexes_and_query_performance.ipynb) (a single query's speed) and [lesson 15](15_replication_sharding_and_scaling.md) (spreading the data over many machines): it is about **correctness under concurrency**, and it is one of the most interview-heavy topics in databases.

## 1. What is a transaction?

A **transaction** is a sequence of statements treated as one indivisible unit of work.

```sql
BEGIN;                                            -- start the transaction
UPDATE accounts SET balance = balance - 100 WHERE id = 1;
UPDATE accounts SET balance = balance + 100 WHERE id = 2;
COMMIT;                                           -- make both changes permanent
```

- **`COMMIT`** makes all the changes permanent and visible to others.
- **`ROLLBACK`** undoes everything since `BEGIN`, as if it never happened.
- If you don't write `BEGIN`, most databases run in **autocommit** mode: every single statement is its own transaction, committed immediately. ([Lesson 08](08_modifying_data_and_ddl.ipynb)'s `do()` helper behaved like this.)
- If a statement fails inside a transaction (a constraint violation, say), you should `ROLLBACK`; PostgreSQL even refuses further statements until you do.
- A **savepoint** marks a point to roll back to *without* abandoning the whole transaction: `SAVEPOINT s1; … ROLLBACK TO s1;`.
- Keep transactions **short**. A transaction that stays open holds locks or old row versions, and blocks others.

Application code usually wraps this in a "unit of work": open a transaction, do the steps, commit if everything succeeded, roll back on any exception.

## 2. ACID — the four promises

| Letter | Promise | How a database keeps it |
|---|---|---|
| **A**tomicity | all statements of the transaction take effect, or none | an **undo** mechanism: rollback restores old values; after a crash, unfinished transactions are rolled back |
| **C**onsistency | a transaction moves the database from one valid state to another | the database enforces **constraints** (keys, `CHECK`, `NOT NULL`, foreign keys); the application defines the business rules |
| **I**solation | concurrent transactions don't see each other's half-finished work | **locks** or **multi-version concurrency control** (sections 5–6) |
| **D**urability | once committed, it stays committed, even after a crash | a **write-ahead log**, flushed to disk before `COMMIT` returns |

Two notes. "Consistency" in ACID is partly the application's job: the database can only enforce the rules you gave it. (The "consistency" of the CAP theorem, covered later, is a different thing.) And isolation is not all-or-nothing: databases offer **levels** (section 4), trading safety for speed.

### Durability and the write-ahead log

Writing every changed data page to disk at each commit would be slow (random writes). So databases use the **write-ahead log (WAL)**: first append a small record describing the change to a sequential log file and `fsync` it to disk; only then report the commit. The big data pages are written back later, in bulk.

```mermaid
flowchart LR
    C["Client sends COMMIT"] --> L["Append change records to the log"]
    L --> F["fsync the log to disk"]
    F --> A["Reply: committed"]
    F -.-> D["Later: write changed pages to the data files"]
    X["Crash"] --> R["Recovery: replay the log, undo unfinished transactions"]
    R --> OK["Database is consistent again"]
```

If the machine crashes before the data pages are written, **recovery** replays the log, redoing committed work and undoing unfinished work — which gives both durability and atomicity from one mechanism. This idea (the ARIES algorithm family) is used by PostgreSQL, MySQL's InnoDB and SQL Server; SQLite offers it as its WAL journal mode.

## 3. Concurrency anomalies

When transactions run at the same time without protection, their steps interleave and several kinds of errors become possible. Names and timelines — read each diagram from top to bottom. The numbers are an account balance.

### Dirty read

Reading data another transaction has **written but not yet committed**.

```mermaid
sequenceDiagram
    participant A as Transaction A
    participant DB as Database
    participant B as Transaction B
    A->>DB: UPDATE balance to 500, not committed
    B->>DB: SELECT balance
    DB-->>B: 500
    A->>DB: ROLLBACK
    Note over B: B used 500, a value that never officially existed
```

### Non-repeatable read

Reading the **same row twice** in one transaction and getting different values, because another transaction committed a change in between.

```mermaid
sequenceDiagram
    participant A as Transaction A
    participant DB as Database
    participant B as Transaction B
    A->>DB: SELECT balance
    DB-->>A: 100
    B->>DB: UPDATE balance to 150 and COMMIT
    A->>DB: SELECT balance
    DB-->>A: 150
    Note over A: Same query twice, two different answers
```

### Phantom read

Running the **same query twice** and getting different *sets of rows*: another transaction inserted or deleted rows that match.

```mermaid
sequenceDiagram
    participant A as Transaction A
    participant DB as Database
    participant B as Transaction B
    A->>DB: SELECT COUNT of orders over 100
    DB-->>A: 12
    B->>DB: INSERT an order of 250 and COMMIT
    A->>DB: SELECT COUNT of orders over 100
    DB-->>A: 13
    Note over A: A new phantom row appeared mid-transaction
```

A non-repeatable read is about a row *changing*; a phantom is about rows *appearing or disappearing* from a result.

### Lost update

Two transactions **read** a value, each computes a new value from it, and each **writes** — the second write silently overwrites the first.

```mermaid
sequenceDiagram
    participant A as Transaction A
    participant DB as Database
    participant B as Transaction B
    A->>DB: SELECT balance
    DB-->>A: 100
    B->>DB: SELECT balance
    DB-->>B: 100
    A->>DB: UPDATE balance to 110, add 10, COMMIT
    B->>DB: UPDATE balance to 120, add 20, COMMIT
    Note over DB: Final balance 120, A's deposit of 10 is lost. Correct would be 130
```

This is the most common concurrency bug in real applications ("read, modify in code, write back").

### Write skew

Two transactions each **read an overlapping set of rows**, decide that a rule holds, and then write to **different** rows — together breaking the rule. The textbook case: a hospital requires at least one doctor on call. Alice and Bob are both on call.

```mermaid
sequenceDiagram
    participant A as Alice's transaction
    participant DB as Database
    participant B as Bob's transaction
    A->>DB: SELECT COUNT on call
    DB-->>A: 2
    B->>DB: SELECT COUNT on call
    DB-->>B: 2
    A->>DB: UPDATE Alice to off duty, COMMIT
    B->>DB: UPDATE Bob to off duty, COMMIT
    Note over DB: Nobody is on call, the rule is broken
```

Neither transaction wrote the row the other wrote, so there is no write conflict for the database to notice — which is what makes it subtle (the lab simulates it).

## 4. Isolation levels

The SQL standard defines four **isolation levels**, each allowing fewer anomalies than the one before:

| Level | Dirty read | Non-repeatable read | Phantom read |
|---|---|---|---|
| **Read Uncommitted** | possible | possible | possible |
| **Read Committed** | prevented | possible | possible |
| **Repeatable Read** | prevented | prevented | possible (in the standard) |
| **Serializable** | prevented | prevented | prevented |

**Serializable** means the outcome equals running the transactions **one after another in some order** — the strongest guarantee, and the only level that always prevents write skew. Stronger levels cost concurrency: more blocking, more transactions aborted with "serialization failure — retry".

The standard's table is a simplification; real systems differ:

| Database | Default level | Notes |
|---|---|---|
| **PostgreSQL** | Read Committed | its "Repeatable Read" is **snapshot isolation**: also prevents phantoms but allows write skew; `Serializable` uses SSI (detects dangerous patterns, aborts one transaction); Read Uncommitted behaves like Read Committed (no dirty reads ever) |
| **MySQL (InnoDB)** | Repeatable Read | uses next-key/gap locks for locking reads; plain reads use a snapshot |
| **Oracle** | Read Committed | its "Serializable" is snapshot isolation |
| **SQL Server** | Read Committed | locking by default; optional snapshot versions |
| **SQLite** | Serializable (by design) | only one writer at a time — see section 5 |

You choose a level per transaction, e.g. in PostgreSQL:

```sql
BEGIN ISOLATION LEVEL REPEATABLE READ;
-- ... statements ...
COMMIT;
```

**Lost updates and write skew are not on the standard's table** because the original definitions focused on reads. In PostgreSQL's Repeatable Read, a lost update attempt fails with `could not serialize access due to concurrent update` and must be retried; at Read Committed you protect yourself with an atomic update, `SELECT … FOR UPDATE`, or a version check (section 7).

## 5. How databases implement isolation

### Locks (two-phase locking)

Before touching a row a transaction takes a **lock**: **shared (S)** for reading — many holders allowed — or **exclusive (X)** for writing — one holder, no readers. **Two-phase locking (2PL)** adds one rule: *a transaction acquires locks during a growing phase and releases none until it ends* (strict 2PL: all at commit or rollback). That gives serializability but readers and writers block each other. Locks can be on a row, a page or a whole table; finer locks allow more concurrency but cost more to manage.

### MVCC (multi-version concurrency control)

Instead of blocking, the database keeps **several versions of each row**. An `UPDATE` writes a *new* version and leaves the old one visible to transactions that started earlier. Each transaction reads from a **snapshot** — the database as of a moment — so **readers never block writers and writers never block readers**. Writers still conflict with each other. Old versions are cleaned up later (PostgreSQL's `VACUUM`, InnoDB's purge). PostgreSQL, Oracle and InnoDB are MVCC systems.

| | Locking (2PL) | MVCC |
|---|---|---|
| readers vs writers | block each other | do not block each other |
| cost | waiting, deadlocks | extra storage for old versions, cleanup |
| typical anomaly left open | none at Serializable | write skew under snapshot isolation |

### SQLite's honest model

SQLite is a library writing to **one file**, and it locks the **whole database**, not rows:

- In the default (rollback-journal) mode, many connections can read at once, but a writer needs exclusive access when it commits: a reader in the middle of a transaction can **block a writer**, and a second writer gets `database is locked` (or waits, if you set a timeout).
- In **WAL mode**, readers read a consistent snapshot while one writer writes — closer to MVCC — but there is still **only one writer at a time**.

Because writes are serialised, SQLite cannot show write skew or phantoms from concurrent writers; what you see instead is **blocking and `database is locked` errors**. Behaviour in PostgreSQL or MySQL differs: many writers run in parallel, with row-level locks and snapshots. So SQLite is perfect for learning ACID and for apps with few writers, but its concurrency behaviour should not be used as a model for a server database. The lab states, at each step, which behaviour is SQLite-specific.

## 6. Locks, deadlocks and how to avoid them

### Explicit locking

Sometimes you must say "I am going to change this row, nobody else touch it": **`SELECT … FOR UPDATE`** (PostgreSQL, MySQL) reads rows and takes row locks until the transaction ends. Others trying to update or lock-read those rows wait. `FOR SHARE` takes a shared lock. This is **pessimistic** concurrency control (section 7). SQLite has no row locks; `BEGIN IMMEDIATE` takes the write lock for the whole database up front.

### Deadlock

Two transactions each hold a lock the other needs, so neither can proceed:

```mermaid
sequenceDiagram
    participant A as Transaction A
    participant DB as Database
    participant B as Transaction B
    A->>DB: UPDATE account 1, lock row 1
    B->>DB: UPDATE account 2, lock row 2
    A->>DB: UPDATE account 2, waits for B
    B->>DB: UPDATE account 1, waits for A
    Note over DB: A waits for B and B waits for A, a cycle
    DB-->>B: ERROR deadlock detected, B is rolled back
    DB-->>A: A continues and can commit
```

Databases detect deadlocks by looking for a cycle in the **wait-for graph** and abort one transaction, the *victim* (PostgreSQL checks after `deadlock_timeout`, 1 second by default; InnoDB checks immediately). The victim's application must **catch the error and retry** the whole transaction. How to prevent them:

1. **Lock in a consistent order** — always touch account 1 before account 2 (say, lowest id first). A cycle then cannot form.
2. **Keep transactions short** and don't wait for a user or an external call while holding locks.
3. **Take the strongest lock you need first** (`SELECT … FOR UPDATE` up front) instead of upgrading a read lock to a write lock later.
4. **Retry** on deadlock and serialization errors — they are normal events, not bugs.

## 7. Pessimistic versus optimistic concurrency

| | Pessimistic | Optimistic |
|---|---|---|
| idea | "conflicts are likely: lock first" | "conflicts are rare: detect them at write time" |
| how | `SELECT … FOR UPDATE`, `BEGIN IMMEDIATE` | a `version` (or timestamp) column checked in the `UPDATE` |
| on conflict | the second transaction waits | the second `UPDATE` affects 0 rows, the app retries or reports |
| good when | high contention, short critical sections | low contention, long think-time (a user editing a form) |
| risk | waiting, deadlocks, locks held too long | wasted work and retries under heavy contention |

The optimistic pattern, in SQL:

```sql
-- read: you get balance = 100 and version = 7
UPDATE accounts
SET    balance = 110, version = version + 1
WHERE  id = 1 AND version = 7;        -- only succeeds if nobody changed the row since you read it
-- if the database reports 0 rows affected, someone else won: re-read and retry
```

And the cheapest fix of all for the lost update: let the **database** do the arithmetic atomically — `UPDATE accounts SET balance = balance + 10 WHERE id = 1` — with no read in application code at all.

A related pattern is a **job queue**: `SELECT … FOR UPDATE SKIP LOCKED LIMIT 1` lets many workers each grab a different unlocked row instead of waiting (PostgreSQL 9.5+, MySQL 8.0+).

Transactions across *several databases or services* (a payment service and an inventory service) can't use one `COMMIT`; they need **two-phase commit** or **sagas** — covered in the system design track ([consistency, CAP and consensus](../../10-system-design/01-fundamentals/08_consistency_cap_and_consensus.md)) and in [lesson 15](15_replication_sharding_and_scaling.md) (replication and sharding).

## Visualize it

Which tool prevents which problem, as a decision path:

```mermaid
flowchart TD
    S["Two sessions change the same data"] --> Q1{"Is it read, compute in code, write back?"}
    Q1 -->|"yes"| F1["Lost update risk"]
    F1 --> Fa["Use one atomic UPDATE with balance = balance + x"]
    F1 --> Fb["Or SELECT FOR UPDATE, or a version column"]
    Q1 -->|"no"| Q2{"Does a rule span several rows?"}
    Q2 -->|"yes"| F2["Write skew or phantom risk"]
    F2 --> Fc["Use SERIALIZABLE and retry, or lock the rows the rule reads"]
    Q2 -->|"no"| Q3{"Same rows locked in different orders?"}
    Q3 -->|"yes"| F3["Deadlock risk"]
    F3 --> Fd["Lock in one fixed order and retry on error"]
    Q3 -->|"no"| OK["Read Committed and short transactions are usually enough"]
```

**Reading the diagram:** start at the top with what your code does, and follow the answers. Most real bugs end at the first branch: a read-modify-write cycle in application code. The cheapest fix is almost always to move the arithmetic into a single `UPDATE`.

## Common mistakes

- **Read-modify-write in application code.** `balance = SELECT …; UPDATE … SET balance = balance_in_python + 10` loses updates. Use `SET balance = balance + 10`, a lock, or a version check.
- **Forgetting that autocommit commits every statement.** Two related statements without `BEGIN … COMMIT` are not atomic.
- **Long-running transactions.** Holding a transaction open while waiting for a user, a slow API or a batch job holds locks or old versions and blocks everyone else.
- **Assuming the default isolation level is Serializable.** It usually isn't (PostgreSQL and Oracle: Read Committed; MySQL: Repeatable Read). Check what your rules actually need.
- **Not retrying.** Deadlocks, serialization failures and lock timeouts are expected under concurrency. Code must catch them and retry the whole transaction.
- **Locking rows in an inconsistent order.** The classic cause of deadlocks. Sort ids before updating many rows.
- **Believing SQLite's concurrency behaviour carries over to a server database.** SQLite serialises writers; PostgreSQL does not.
- **Mixing transactions with side effects.** Sending an e-mail or calling an API inside a transaction that may roll back (or be retried) sends it twice or for nothing. Do side effects after commit, or use an outbox table.
- **Using `SERIALIZABLE` everywhere "to be safe".** It is correct but costs throughput and requires retry logic; use it where invariants span rows.

## Interview corner

**Q1. What is ACID? Explain each property with an example.**

<details><summary>Answer</summary>

Atomicity: a transfer's two updates both happen or neither does. Consistency: a transaction takes the database from one valid state to another — a `CHECK (balance >= 0)` rejects an overdraft. Isolation: concurrent transfers don't see each other's intermediate state. Durability: once `COMMIT` returns, the transfer survives a crash (thanks to the write-ahead log).
</details>

**Q2. What are dirty, non-repeatable and phantom reads?**

<details><summary>Answer</summary>

Dirty read: seeing another transaction's uncommitted change. Non-repeatable read: reading the same row twice and getting different values because another transaction committed an update in between. Phantom read: running the same query twice and getting a different set of rows because another transaction committed inserts or deletes.
</details>

**Q3. Name the isolation levels and what each prevents.**

<details><summary>Answer</summary>

Read Uncommitted — nothing. Read Committed — dirty reads. Repeatable Read — also non-repeatable reads (phantoms depend on the system; PostgreSQL's snapshot-based level prevents them too). Serializable — also phantoms and write skew: the result equals some serial order. Defaults: PostgreSQL and Oracle Read Committed, MySQL InnoDB Repeatable Read.
</details>

**Q4. What is a lost update, and how do you prevent it?**

<details><summary>Answer</summary>

Two transactions read the same value, compute from it, and write; the later write overwrites the earlier one. Prevent it with an atomic update (`SET balance = balance + 10`), pessimistic locking (`SELECT … FOR UPDATE`), optimistic locking (a version column checked in the `WHERE`), or a higher isolation level that aborts the second writer (Repeatable Read in PostgreSQL).
</details>

**Q5. What is MVCC and what are its trade-offs compared with locking?**

<details><summary>Answer</summary>

Multi-version concurrency control keeps several versions of a row so that each transaction reads a consistent snapshot; readers don't block writers and vice versa. Trade-offs: extra storage and a cleanup process (VACUUM / purge) for old versions, and snapshot isolation still allows write skew unless you use Serializable. Pure locking has no old versions but readers and writers block each other and deadlocks are more common.
</details>

**Q6. What is a deadlock? How does a database handle it and how do you avoid it?**

<details><summary>Answer</summary>

A cycle of transactions each waiting for a lock another holds. The database detects the cycle in its wait-for graph and aborts one victim with an error; the application must retry. Avoid by locking in a consistent order, keeping transactions short, acquiring locks up front, and retrying on deadlock errors.
</details>

**Q7. Optimistic versus pessimistic locking — when would you use each?**

<details><summary>Answer</summary>

Pessimistic (`SELECT FOR UPDATE`): take the lock before changing — good under high contention and short critical sections (inventory decrement at checkout). Optimistic (version column, `UPDATE … WHERE version = ?`): check at write time and retry on conflict — good when conflicts are rare or users hold data for a long time (editing a profile form), because no locks are held while they think.
</details>

## Exercises

### Exercise 1 — atomic or not? (easy)

A booking service runs, in autocommit mode, `UPDATE seats SET taken = taken + 1 WHERE flight = 7;` followed by `INSERT INTO bookings (flight, passenger) VALUES (7, 'Ana');`. The process crashes between the two statements. What state is the database in, and how do you fix the code?

<details><summary>Solution</summary>

Each statement was committed on its own, so the seat counter was incremented but there is **no booking row** — a seat is lost. Wrap both statements in one transaction (`BEGIN; …; COMMIT;`): after a crash, recovery rolls back the unfinished transaction and neither change survives.
</details>

### Exercise 2 — name the anomaly (easy)

For each case name the anomaly: (a) a report reads an order total, a customer pays, the report reads the total again and it changed; (b) two cashiers read stock = 5, each sells one and writes stock = 4; (c) a transaction reads an uncommitted price that is then rolled back; (d) two doctors both go off call after each checking "at least 2 on call"; (e) a `COUNT(*)` of open tickets returns 10, then 11 inside the same transaction.

<details><summary>Solution</summary>

(a) **Non-repeatable read** (the same row changed). (b) **Lost update** (final 4, should be 3). (c) **Dirty read**. (d) **Write skew** (different rows written, shared rule broken). (e) **Phantom read** (a new matching row appeared).
</details>

### Exercise 3 — choose the isolation level (medium)

Which minimal level (of the four standard ones) would you pick for: (a) a dashboard that shows approximate live counters; (b) a bank statement that runs several queries and must be internally consistent; (c) a booking rule "no two reservations of the same room may overlap", checked by a query before inserting?

<details><summary>Solution</summary>

(a) **Read Uncommitted** or Read Committed is enough — approximate and read-only (in PostgreSQL both behave the same). (b) **Repeatable Read** (a snapshot): all queries in the transaction see the same data. (c) **Serializable** — the rule spans rows and is checked by reading a range (phantoms and write skew are possible below it). Better still, enforce the rule in the schema where possible (an exclusion constraint in PostgreSQL), and be ready to retry.
</details>

### Exercise 4 — fix the lost update (medium)

`balance = db.query("SELECT balance FROM accounts WHERE id = 1"); db.exec("UPDATE accounts SET balance = ? WHERE id = 1", balance + 10)` Give three corrected versions.

<details><summary>Solution</summary>

1. **Atomic update:** `UPDATE accounts SET balance = balance + 10 WHERE id = 1;` — no read in the app.
2. **Pessimistic:** `BEGIN; SELECT balance FROM accounts WHERE id = 1 FOR UPDATE; UPDATE … ; COMMIT;` — the second session waits at the `SELECT`. (In SQLite use `BEGIN IMMEDIATE`.)
3. **Optimistic:** read `balance` and `version`, then `UPDATE accounts SET balance = ?, version = version + 1 WHERE id = 1 AND version = ?`; if 0 rows are affected, re-read and retry.

Prefer (1) whenever the new value is a simple function of the old one.
</details>

### Exercise 5 — find the deadlock (medium)

Transaction A runs `UPDATE t SET x = 1 WHERE id = 1; UPDATE t SET x = 1 WHERE id = 2;` while Transaction B runs the same two statements in the **opposite** order. Describe the deadlock and fix it without changing isolation levels.

<details><summary>Solution</summary>

A locks row 1 then waits for row 2; B has already locked row 2 and waits for row 1 — a cycle. The database aborts one of them. Fix: make **both** transactions update rows in the same order (ascending `id`), so one simply waits for the other and no cycle can form; also retry if a deadlock error still occurs. If the set of rows is dynamic, sort the ids first, or use one statement (`UPDATE … WHERE id IN (1, 2)`), which lets the database take the locks in its own order.
</details>

### Exercise 6 — design for a ticket shop (hard)

A concert has 100 tickets. 5,000 users click "buy" at the same second; each purchase reduces the available count and inserts an order. Overselling is unacceptable. Propose a design, and explain how you would handle the failures you expect.

<details><summary>Solution</summary>

- **Atomic conditional update** in one transaction: `UPDATE concerts SET available = available - 1 WHERE id = ? AND available > 0;` — check the affected-row count: 1 means success, 0 means sold out. Then `INSERT INTO orders …` in the same transaction; commit. No read-then-write, so no lost update and no overselling. A `CHECK (available >= 0)` is a second safety net.
- All buyers contend for **one hot row**, so they serialise on its lock; keep the transaction tiny (no payment call inside it — reserve first, pay afterwards, release on timeout). The same problem in a shop, with three repairs: [case study 18](../../10-system-design/02-case-studies/18_online_shop_and_flash_sales.md), sections 6.2 to 6.4.
- Expect **deadlocks or lock timeouts** if the transaction touches several rows: lock in a fixed order and **retry** a few times with backoff.
- For huge bursts put a **queue** in front (users enter a waiting room; workers process purchases at a rate the database sustains), or shard the counter into several rows (e.g. 10 rows of 10 tickets) to spread contention.
- Idempotency: give each purchase a unique request id (a unique constraint) so a retried request never creates a second order.
</details>

## Recap

- A **transaction** groups statements; `COMMIT` makes them permanent, `ROLLBACK` undoes them; without `BEGIN`, autocommit makes each statement its own transaction.
- **ACID:** atomicity (undo), consistency (constraints), isolation (locks or MVCC), durability (write-ahead log).
- Anomalies: **dirty read**, **non-repeatable read**, **phantom**, **lost update**, **write skew**. Isolation levels (Read Uncommitted → Read Committed → Repeatable Read → Serializable) forbid progressively more; defaults differ by database.
- **2PL** blocks readers and writers against each other; **MVCC** gives each transaction a snapshot so readers don't block writers, at the price of old-version cleanup and possible write skew.
- **SQLite** locks the whole database and allows one writer: it shows blocking and `database is locked`, not the concurrent-writer anomalies of PostgreSQL.
- **Deadlocks** are lock cycles; prevent with consistent lock order and short transactions, and always **retry** failed transactions.
- Prefer **atomic updates** (`SET x = x + 1`); use `FOR UPDATE` (pessimistic) or a version column (optimistic) when you must read first.

## Go deeper

- [PostgreSQL docs — Transaction isolation](https://www.postgresql.org/docs/current/transaction-iso.html) — exactly which anomalies each PostgreSQL level allows, with worked examples.
- [PostgreSQL docs — MVCC introduction](https://www.postgresql.org/docs/current/mvcc-intro.html) — the official explanation of snapshots and why readers don't block writers.
- [SQLite — Isolation in SQLite](https://www.sqlite.org/isolation.html) — precisely what SQLite guarantees, including how WAL mode and read transactions behave.
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html) — how the WAL works and when readers and the single writer overlap.
- [A Critique of ANSI SQL Isolation Levels](https://arxiv.org/abs/cs/0701157) — the paper that defined snapshot isolation, lost update and write skew.
- [Jepsen — Consistency models](https://jepsen.io/consistency) — an interactive map of isolation and consistency levels and which anomalies each permits.
- [Designing Data-Intensive Applications](https://dataintensive.net/) — chapter 7 (Transactions) is the best long-form treatment of everything in this lesson.

**Next:** [lesson 12 — Database design case study](12_database_design_case_study.md).
