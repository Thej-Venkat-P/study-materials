# Database design case study — from a vague idea to a schema you can defend

**02 · Core CS › Databases · Lesson 12** · ~100 min · Level: Core · Prerequisites: [lesson 02 — Relational model and keys](02_relational_model_and_keys.ipynb), [lesson 05 — Joins](05_joins.ipynb), [lesson 08 — Modifying data and DDL](08_modifying_data_and_ddl.ipynb), [lesson 09 — Normalization](09_normalization.md), [lesson 10 — Indexes and query performance](10_indexes_and_query_performance.ipynb) · updated: 2026-11-13

> **Companion lab:** [`12_database_design_case_study_lab.ipynb`](12_database_design_case_study_lab.ipynb) — build the library schema from this lesson in SQLite, load seeded sample data, watch the constraints reject bad rows, run the main queries, and extend the design yourself.

## What you'll learn

- Turn a plain-English description of a system into **requirements**: entities, relationships, business rules and the questions the system must answer.
- Draw an **entity–relationship (ER) diagram** and read cardinalities (one-to-many, many-to-many) correctly.
- Translate an ER diagram into **tables, primary keys, foreign keys and junction tables** by a handful of mechanical rules.
- Encode business rules as **constraints** (`NOT NULL`, `UNIQUE`, `CHECK`, foreign keys, a partial unique index) so the database, not the application, enforces them.
- Choose **indexes** by listing the queries first, and write the system's main queries against the schema.
- Review a design with a **checklist** and spot the common modelling mistakes before they reach production.

## Big picture

Lessons 02–11 gave you the parts: tables and keys, SQL, normalization, indexes, transactions. **Design** is the skill of putting them together for a system that does not exist yet. An architect does not start with bricks; she starts by asking who will live in the building and what they will do there. A database designer does the same: *who uses the data, what do they need to ask, and what must never be allowed to happen?*

The shop database used in most lessons was handed to you finished. Here you build a different system from nothing — a **public library** — and the point is the *process*, which you will reuse for a clinic, a ride-booking service or an online course platform:

```mermaid
flowchart TD
    R["1. Requirements<br/>nouns, verbs, rules, questions"] --> E["2. ER model<br/>entities and relationships"]
    E --> T["3. Tables and keys<br/>mechanical translation"]
    T --> C["4. Constraints<br/>rules enforced by the database"]
    C --> I["5. Indexes<br/>chosen from the queries"]
    I --> Q["6. Main queries<br/>prove the design works"]
    Q --> V["7. Review<br/>checklist, then iterate"]
    V -.->|"gaps found"| R
```

Design is iterative: writing the queries (step 6) usually exposes a missing column or relationship, and you go back. A good first design is not perfect, but it is **normalized, constrained and testable**.

## 1. Requirements: what is the system for?

Start with words, not diagrams. A librarian describes the system:

> "We have several branches. Each book title can have many physical copies spread over the branches. Members borrow copies; a loan has a due date three weeks after it starts. A copy can only be out on one loan at a time. A title can have several authors, and an author can write several titles. If every copy of a title is out, a member can reserve the title. We want to know what is overdue, who borrows the most, which titles are popular, and which copies are available right now."

Read it twice, with two highlighters:

- **Nouns** are candidate **entities** (things we store facts about): *branch, book title, copy, member, author, loan, reservation*.
- **Verbs** are candidate **relationships**: a title *has* copies, a member *borrows* a copy, an author *writes* a title.
- **Sentences with "must", "only", "never", "at most"** are **business rules**: "a copy can only be out on one loan at a time".
- **Questions** ("what is overdue?") become the **queries** you must make fast and correct.

Write all four down before touching SQL:

| Kind | From the description |
|---|---|
| Entities | branch, book (title), copy, member, author, loan, reservation |
| Relationships | title has copies; copy sits at a branch; member borrows copy; author writes title (many-to-many); member reserves title |
| Rules | one open loan per copy; due date not before loan date; return date not before loan date; unique ISBN, member email, copy barcode; ratings or statuses only from a fixed list |
| Queries | overdue loans; loans per member; popular titles; availability of each title; titles nobody ever borrowed |

**What just happened:** we produced no SQL, yet three-quarters of the design is already decided. A recurring mistake is to skip this step and start creating tables from the first idea; the table list then reflects the programmer's guess rather than the business.

Two traps to catch while reading the requirements:

1. **"Book" is ambiguous.** The *title* "Dune" (one idea, one ISBN) and the *physical object on shelf 3* (one barcode, one condition, one branch) are different things. A member borrows a copy; a member reserves a title. Merging them into one `books` table forces you to repeat the title and authors on every copy — the update anomalies of [lesson 09](09_normalization.md). Always ask: **"one of what?"**
2. **History versus current state.** "Who has this copy?" is current state; "who has *ever* borrowed it?" is history. If you store only a `borrower` column on the copy, you lose history the moment the copy is lent again. A **loan** is an *event* and deserves its own table.

## 2. The ER model

An **entity–relationship (ER) diagram** shows entities (boxes with attributes) and relationships (lines with **cardinality** at each end: how many of one side relate to one of the other). Mermaid's `erDiagram` uses crow's-foot notation: `||` means exactly one, `o|` zero or one, `}o` zero or many, `}|` one or many.

```mermaid
erDiagram
    BRANCH ||--o{ COPY : "holds"
    BOOK ||--o{ COPY : "has physical"
    BOOK ||--o{ BOOK_AUTHOR : "credits"
    AUTHOR ||--o{ BOOK_AUTHOR : "writes"
    MEMBER ||--o{ LOAN : "borrows"
    COPY ||--o{ LOAN : "lent in"
    MEMBER ||--o{ RESERVATION : "places"
    BOOK ||--o{ RESERVATION : "reserved as"

    BRANCH {
        int branch_id PK
        string name UK
        string city
    }
    BOOK {
        int book_id PK
        string isbn UK
        string title
        int published_year
    }
    AUTHOR {
        int author_id PK
        string name
    }
    BOOK_AUTHOR {
        int book_id PK, FK
        int author_id PK, FK
        int position
    }
    COPY {
        int copy_id PK
        string barcode UK
        int book_id FK
        int branch_id FK
        string condition
    }
    MEMBER {
        int member_id PK
        string name
        string email UK
        string joined_on
        string status
    }
    LOAN {
        int loan_id PK
        int copy_id FK
        int member_id FK
        string loaned_on
        string due_on
        string returned_on
    }
    RESERVATION {
        int reservation_id PK
        int book_id FK
        int member_id FK
        string reserved_on
        string status
    }
```

Reading it: `BOOK ||--o{ COPY` says *each book has zero or more copies, and each copy belongs to exactly one book*. `AUTHOR` and `BOOK` are **many-to-many**, so the diagram shows the junction entity `BOOK_AUTHOR` between them (you met this in [lesson 02](02_relational_model_and_keys.ipynb)). `LOAN` is the many-to-many relationship between `MEMBER` and `COPY` **over time**: a member borrows many copies, a copy is borrowed by many members, and the loan row carries the facts about the event (dates).

Questions to ask of every line in the diagram:

- **Is it really one-to-many, or many-to-many?** "A copy sits at one branch" is 1:N. "An author writes titles" is M:N. When unsure, ask the business for a counter-example ("can a title have two authors?").
- **Is the "one" side mandatory?** A copy without a branch makes no sense (`NOT NULL` foreign key). A copy with no loans is perfectly normal.
- **Does the relationship have attributes of its own?** Author order on a title (first author, second author) belongs to the *pair*, so it lives in the junction table as `position`. Dates belong to the loan.

**What just happened:** the diagram is the shared language between the person who knows the business and the person who writes the SQL. Changing a line here costs a minute; changing a foreign key in a database with ten million rows costs a migration.

## 3. From ER to tables: the mechanical rules

Once the diagram is right, translation is nearly mechanical:

| ER element | Becomes |
|---|---|
| Entity | A table, one row per instance |
| Attribute | A column of the right type, `NOT NULL` unless "unknown" is a real state |
| Entity identifier | A **primary key** — natural if stable and unique (ISBN? tempting, but see below), otherwise a surrogate `INTEGER PRIMARY KEY` |
| One-to-many | A **foreign key on the "many" side** pointing to the "one" side (`copies.book_id`) |
| Many-to-many | A **junction table** with a composite primary key of both foreign keys (`book_authors`) |
| One-to-one | A foreign key with a `UNIQUE` constraint, or merge the tables |
| Relationship with attributes | Put the attributes on the foreign-key table or the junction table |

**Natural versus surrogate keys.** An ISBN looks like a perfect primary key, but ISBNs are re-issued, mistyped, missing on old books, and the same ISBN can appear in several editions of a catalogue. Use a surrogate `book_id` as the primary key (stable, small, meaningless) and enforce the natural identifier with `UNIQUE (isbn)`. The same goes for member email: people change addresses, so it is `UNIQUE`, not the key.

**Dates in SQLite.** SQLite has no date type; the course stores dates as ISO-8601 text (`'2026-11-01'`), which sorts and compares correctly. In PostgreSQL you would use `DATE` and `TIMESTAMPTZ`. **Money** would be integer cents or `NUMERIC`, never floating point.

Here is the full schema as SQLite DDL (the lab runs exactly this):

```sql
CREATE TABLE branches (
    branch_id INTEGER PRIMARY KEY,
    name      TEXT NOT NULL UNIQUE,
    city      TEXT NOT NULL
);
CREATE TABLE books (
    book_id        INTEGER PRIMARY KEY,
    isbn           TEXT NOT NULL UNIQUE,
    title          TEXT NOT NULL,
    published_year INTEGER CHECK (published_year BETWEEN 1400 AND 2100)
);
CREATE TABLE authors (
    author_id INTEGER PRIMARY KEY,
    name      TEXT NOT NULL
);
CREATE TABLE book_authors (
    book_id   INTEGER NOT NULL REFERENCES books(book_id) ON DELETE CASCADE,
    author_id INTEGER NOT NULL REFERENCES authors(author_id),
    position  INTEGER NOT NULL DEFAULT 1 CHECK (position >= 1),
    PRIMARY KEY (book_id, author_id)
);
CREATE TABLE copies (
    copy_id   INTEGER PRIMARY KEY,
    barcode   TEXT NOT NULL UNIQUE,
    book_id   INTEGER NOT NULL REFERENCES books(book_id),
    branch_id INTEGER NOT NULL REFERENCES branches(branch_id),
    condition TEXT NOT NULL DEFAULT 'good' CHECK (condition IN ('new', 'good', 'worn', 'damaged'))
);
CREATE TABLE members (
    member_id INTEGER PRIMARY KEY,
    name      TEXT NOT NULL,
    email     TEXT NOT NULL UNIQUE,
    joined_on TEXT NOT NULL,
    status    TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'suspended', 'closed'))
);
CREATE TABLE loans (
    loan_id     INTEGER PRIMARY KEY,
    copy_id     INTEGER NOT NULL REFERENCES copies(copy_id),
    member_id   INTEGER NOT NULL REFERENCES members(member_id),
    loaned_on   TEXT NOT NULL,
    due_on      TEXT NOT NULL,
    returned_on TEXT,
    CHECK (due_on >= loaned_on),
    CHECK (returned_on IS NULL OR returned_on >= loaned_on)
);
CREATE UNIQUE INDEX one_open_loan_per_copy ON loans (copy_id) WHERE returned_on IS NULL;
CREATE TABLE reservations (
    reservation_id INTEGER PRIMARY KEY,
    book_id        INTEGER NOT NULL REFERENCES books(book_id),
    member_id      INTEGER NOT NULL REFERENCES members(member_id),
    reserved_on    TEXT NOT NULL,
    status         TEXT NOT NULL DEFAULT 'waiting' CHECK (status IN ('waiting', 'fulfilled', 'cancelled'))
);
```

**What just happened:** every box in the diagram is a table; every crow's-foot became a foreign key; the many-to-many link became `book_authors` with a two-column primary key, which also forbids crediting the same author twice on one title. Note `loans.returned_on` is nullable **on purpose**: `NULL` means "not returned yet", which is a real state, not missing data.

## 4. Constraints: let the database say no

An application can have bugs, a second application, a data-import script, an administrator with a SQL prompt. **Constraints are the rules that hold no matter who writes.** Map each business rule to the strongest mechanism that can express it:

| Business rule | Mechanism in the schema |
|---|---|
| Every copy belongs to a title and a branch | `NOT NULL` foreign keys `copies.book_id`, `copies.branch_id` |
| ISBN, member email and barcode are unique | `UNIQUE` |
| Condition and status come from fixed lists | `CHECK (col IN (...))` |
| Due date is not before the loan date | table-level `CHECK (due_on >= loaned_on)` |
| A loan with a return date was returned after it started | `CHECK (returned_on IS NULL OR returned_on >= loaned_on)` |
| **A copy can be out on only one loan at a time** | **partial unique index** `ON loans (copy_id) WHERE returned_on IS NULL` |
| A loan must point to an existing member and copy | foreign keys (enforced because the course turns `PRAGMA foreign_keys = ON`) |
| Deleting a title removes its author credits | `ON DELETE CASCADE` on `book_authors.book_id` |

The partial unique index deserves a pause. A plain `UNIQUE (copy_id)` on `loans` would forbid a copy from *ever* being lent twice. We want "unique among the rows where `returned_on IS NULL`" — open loans only. SQLite and PostgreSQL both support this (`CREATE UNIQUE INDEX … WHERE …`); MySQL does not, so MySQL designs often add an `is_open` column and a unique key on `(copy_id, is_open)` — an example of how a rule's best encoding depends on the product.

**Foreign key actions.** `ON DELETE CASCADE` deletes dependent rows automatically; `RESTRICT` (the default "no action" behaviour) refuses the delete while children exist; `SET NULL` clears the reference. For a library: deleting a *title* cascades its credits (a credit is meaningless without the title) but must **not** cascade to loans — history matters, so a title that has copies with loans cannot be deleted, and the right answer for "retiring" a title is a status column or archiving, not deletion.

**What just happened:** the table of rules shows that most "business logic" can live in the schema as declarations. A rule that cannot be expressed as a constraint (for example "a member may have at most 5 open loans") needs a **transaction with a check** ([lesson 11](11_transactions_and_concurrency.md)) or a trigger; write it down as a known gap rather than hoping the application remembers.

## 5. Indexes: start from the queries

[Lesson 10](10_indexes_and_query_performance.ipynb) taught that indexes speed up reads and cost writes. The design question is *which ones*. Rules of thumb for this schema:

1. **Primary keys and `UNIQUE` columns are already indexed** (`isbn`, `email`, `barcode`).
2. **Foreign-key columns on the "many" side usually need an index**, because you join and filter on them: `copies(book_id)`, `loans(member_id)`, `loans(copy_id)`. PostgreSQL does *not* create these automatically; SQLite does not either. (The partial unique index above already covers `loans(copy_id)` for open loans only.)
3. **Match the index to the `WHERE` and `ORDER BY` of the hot queries.** "Overdue loans" filters on `returned_on IS NULL AND due_on < today` — a partial index `ON loans (due_on) WHERE returned_on IS NULL` is tiny (open loans are a small fraction of all loans) and precisely what the query needs.
4. **Do not index everything.** Each index slows inserts and takes space; a status column with three values is rarely worth an index on its own.

```sql
CREATE INDEX idx_copies_book    ON copies (book_id);
CREATE INDEX idx_loans_member   ON loans (member_id, loaned_on);
CREATE INDEX idx_loans_overdue  ON loans (due_on) WHERE returned_on IS NULL;
CREATE INDEX idx_reservations_book ON reservations (book_id, status);
```

**What just happened:** we listed the queries first (section 1) and each index traces back to one of them. If you cannot name the query an index serves, drop it.

## 6. The main queries

A design is only as good as the questions it can answer. Here are the system's core queries; the lab runs them on sample data.

**Overdue loans as of a date** — copies still out past their due date, with the member:

```sql
SELECT m.name, b.title, l.due_on
FROM loans l
JOIN members m ON m.member_id = l.member_id
JOIN copies c  ON c.copy_id = l.copy_id
JOIN books b   ON b.book_id = c.book_id
WHERE l.returned_on IS NULL AND l.due_on < '2026-11-01'
ORDER BY l.due_on;
```

**Availability of each title** — a copy is *available* when it has no open loan. This is an anti-join, expressed with `NOT EXISTS`:

```sql
SELECT b.title, COUNT(c.copy_id) AS available_copies
FROM books b
LEFT JOIN copies c ON c.book_id = b.book_id
     AND NOT EXISTS (SELECT 1 FROM loans l WHERE l.copy_id = c.copy_id AND l.returned_on IS NULL)
GROUP BY b.book_id, b.title;
```

**Popular titles** (a four-table join and a group): `loans → copies → books`, `COUNT(*)` per title, `ORDER BY … DESC LIMIT n`.

**Titles nobody has ever borrowed** — `LEFT JOIN` through `copies` and `loans`, keep rows where the loan id `IS NULL`, or use `NOT EXISTS`.

**Reading list of a title with its authors in order** — join through the junction table, `ORDER BY position`; `GROUP_CONCAT` turns the author rows into one string.

**What just happened:** notice that nearly every query joins three or four tables. That is the price of normalization ([lesson 09](09_normalization.md)) and exactly why the foreign-key indexes in section 5 matter. If one query dominated the workload and was too slow, you would consider a **deliberate denormalization** — for instance a cached `available_copies` counter on `books` — and accept the duty of keeping it correct ([lesson 14](14_nosql_data_modeling.md) returns to this trade-off for NoSQL).

## 7. Design decisions you will face in every system

Real designs keep running into the same few questions. Having a default answer for each saves hours.

**Soft delete or hard delete?** Deleting a member who has loan history would orphan or destroy the history. Prefer a `status` (`closed`) or a `deleted_at` column, and filter on it in views. (For privacy laws such as the GDPR you may still need real erasure or anonymisation of personal columns — keep personal data in as few places as possible so that is feasible.)

**Store what you can derive?** "Is this loan overdue?" is derivable from `due_on`, `returned_on` and today's date; do not store an `is_overdue` flag — it goes stale at midnight. "The title's author names" is derivable from a join. Store **facts**, compute **conclusions** (views are the right place to name them). Exceptions are measured, documented denormalizations.

**Snapshot or reference?** A loan's `due_on` is stored on the loan rather than computed as `loaned_on + 21 days` because the policy may change: old loans must keep the due date that was promised. Likewise an order must store the *unit price at the time of sale* (you saw `order_items.unit_price` in the shop schema) instead of reading the current product price.

**Enumerations: `CHECK` list or lookup table?** A `CHECK (status IN (...))` is simple and fast to change in development. A **lookup table** (`statuses(code PRIMARY KEY, description)`) with a foreign key is better when the list changes often, needs extra attributes, or is shown in a UI dropdown.

**Time and time zones.** Store timestamps in UTC and convert on display. Keep *dates* (a due date) separate from *instants* (the moment a payment was captured).

**Schema evolution.** Systems change. Adding a nullable column or a new table is cheap and safe. Renaming or splitting a column in a table with live traffic is a staged operation: add the new column, write both, backfill, switch readers, drop the old ([lesson 08](08_modifying_data_and_ddl.ipynb)'s `ALTER TABLE` plus a migration tool such as Flyway, Liquibase or Alembic).

## 8. The design-review checklist

Use this list before calling a design done; it is also a good way to critique someone else's schema in an interview.

1. **Every table has a primary key**, and it is stable (never edited), small and unique.
2. **Every relationship is a foreign key** (or a junction table), and each FK column is `NOT NULL` unless "no parent" is a real state.
3. **Each fact is stored once** (3NF at least): no repeated title text, no column that depends on another non-key column. Any denormalization is deliberate and documented.
4. **Every business rule that can be a constraint is one**: `UNIQUE`, `CHECK`, `NOT NULL`, FK actions chosen consciously (`CASCADE` only for pure dependents).
5. **History is not overwritten**: events (loans, payments, status changes) have rows of their own; prices and policies are snapshotted where they matter.
6. **Types fit the data**: money as integer cents or `NUMERIC`, dates as dates, no numbers stored as text, no comma-separated lists in a column (that is 1NF broken).
7. **NULL is meaningful**: each nullable column has a documented meaning ("not returned yet"); no sentinel values like `'N/A'` or `9999-12-31` unless the engine requires them.
8. **Indexes trace to queries**: every FK used in joins is indexed; every index can name the query it serves; no duplicate or redundant indexes.
9. **The main queries are written and run on realistic data**, including empty and edge cases (a title with no copies, a member with no loans).
10. **Deletion and retention are decided**: what happens when a parent is deleted, what is archived, what must be erased.
11. **Names are consistent**: singular or plural tables chosen once, `snake_case`, `<table>_id` keys, no reserved words as names.
12. **Growth is considered**: which table grows without bound (`loans`), what the partition/archive plan is, which queries will degrade.

**What just happened:** the checklist is the whole course so far compressed into twelve questions — keys (02), SQL (03–08), normalization (09), indexes (10), concurrency (11 — "which rules need a transaction?").

## Visualize it

The same system as a *decision path* for each requirement: where does each business rule end up?

```mermaid
flowchart TD
    Rule["A business rule"] --> Q1{"Can it be stated about<br/>one row or one column?"}
    Q1 -->|yes| CK["CHECK or NOT NULL"]
    Q1 -->|no| Q2{"About uniqueness of<br/>a value or a combination?"}
    Q2 -->|yes| UQ["UNIQUE or a (partial) unique index"]
    Q2 -->|no| Q3{"About existence of a<br/>row in another table?"}
    Q3 -->|yes| FK["FOREIGN KEY with chosen action"]
    Q3 -->|no| Q4{"About counts or sums<br/>across rows?"}
    Q4 -->|yes| TX["Transaction with a check,<br/>or a trigger, and a retry"]
    Q4 -->|no| APP["Application logic and tests"]
```

*Reading the diagram:* the cheaper and more local the rule, the closer to the data it should live. "Due date not before loan date" looks at one row, so it is a `CHECK`. "One open loan per copy" is uniqueness over a subset of rows, so it is a partial unique index. "At most five open loans per member" counts across rows: no declarative constraint exists in standard SQL, so it needs a transaction (read the count, insert, commit, retry on conflict). Pushing a rule down to the left of this diagram makes it impossible to bypass.

A second view — how one **loan** touches the tables when a member borrows a copy:

```mermaid
sequenceDiagram
    participant App as Application
    participant DB as Database
    App->>DB: BEGIN
    App->>DB: INSERT INTO loans (copy_id, member_id, loaned_on, due_on)
    Note over DB: the partial unique index rejects a second open loan for the copy
    DB-->>App: OK or constraint error
    App->>DB: UPDATE reservations SET status fulfilled WHERE book and member
    App->>DB: COMMIT
```

*Reading the diagram:* the application does not need to *check first, then insert*; it inserts, and the database refuses a duplicate open loan atomically. This avoids the check-then-act race you studied in [lesson 11](11_transactions_and_concurrency.md).

## Common mistakes

- **One giant table ("books" with copy, branch and author columns).** It feels simpler, but titles and authors are repeated on every copy and drift apart. Split by "one of what?" and normalize.
- **Using a natural key that changes.** Emails, phone numbers, even ISBNs get corrected. Use a surrogate primary key and a `UNIQUE` natural key.
- **Storing lists in a column (`authors = 'Le Guin, Herbert'`).** You cannot index, join or constrain it. Use a junction table.
- **Overwriting history.** A `borrower_id` on the copy forgets every earlier borrower. Model events as rows.
- **Storing derived values** such as `is_overdue` or `total` without a plan to keep them correct. They go stale; compute them in queries or views.
- **Leaving rules to the application.** Two services, one script and a manual fix later, the rule is broken. Declare constraints.
- **Using `ON DELETE CASCADE` everywhere.** One deleted member silently deletes their entire loan history. Cascade only for rows that are meaningless without the parent.
- **No indexes on foreign keys,** then wondering why joins and parent deletes are slow once tables hold millions of rows.
- **Designing without the queries.** A beautiful schema that needs a six-way join for the most common screen will be denormalized in a panic later. Write the main queries during design.

## Interview corner

**Q1. Walk me through how you would design a database for a ride-booking service.**

<details><summary>Answer</summary>

Ask for requirements first: riders, drivers, vehicles, trips, payments, ratings; the main questions (nearest available driver, trip history, earnings per driver per week). Sketch entities: `riders`, `drivers`, `vehicles` (a driver may have several over time), `trips` (rider, driver, vehicle, pickup, drop-off, status, fare snapshot), `payments`, `ratings` (one per trip per direction). Show keys and foreign keys, constraints (trip status from a list, fare ≥ 0, one active trip per driver via a partial unique index), indexes from the queries (trips by rider and time, by driver and time), and call out what does not fit a relational store well: live driver locations (a geospatial or in-memory store) and high-write location pings (time-series). Mention soft deletion, UTC timestamps and price snapshots.
</details>

**Q2. How do you model a many-to-many relationship, and where do the relationship's own attributes go?**

<details><summary>Answer</summary>

With a junction (association) table holding foreign keys to both sides, whose composite primary key is the pair. Attributes of the relationship — author order, enrolment date, quantity — are columns of the junction table. If the relationship has its own identity or is referenced elsewhere (a loan, an order line), give it a surrogate key and treat it as an entity.
</details>

**Q3. Surrogate or natural primary key?**

<details><summary>Answer</summary>

A surrogate key (integer or UUID) is stable, small and never edited, so foreign keys stay valid; enforce the natural identifier with `UNIQUE`. A natural key is acceptable when it is truly immutable and compact (a country code), or in a junction table where the pair of foreign keys is the key. The cost of a natural key is cascading updates and wider indexes.
</details>

**Q4. How do you enforce "a copy can only be lent to one person at a time" in the database?**

<details><summary>Answer</summary>

With a partial unique index on `loans (copy_id) WHERE returned_on IS NULL` (SQLite, PostgreSQL). A second open loan then violates the index and the insert fails atomically — no check-then-insert race. Where partial indexes are unavailable, use a generated or maintained `is_open` column with a unique key on `(copy_id, is_open)`, or lock the copy row (`SELECT … FOR UPDATE`) in the lending transaction.
</details>

**Q5. When would you denormalize a design?**

<details><summary>Answer</summary>

When a measured, frequent read pays for repeated joins or aggregates (a cached `available_copies` or `order_total`), when data is historical and must not change (price snapshots), or in analytical schemas (star schemas). Do it deliberately: document the redundancy, decide how it is kept correct (transaction, trigger, background job) and keep the normalized tables as the source of truth.
</details>

**Q6. `ON DELETE CASCADE`, `RESTRICT` or `SET NULL`?**

<details><summary>Answer</summary>

`CASCADE` for rows that are meaningless without the parent (credits of a deleted title, line items of a deleted draft order). `RESTRICT` when the child rows are valuable history (loans, invoices) — the delete should fail loudly. `SET NULL` when the reference is optional and the child survives (a task whose assignee left). Prefer soft deletion for records that have audit value.
</details>

**Q7. How do you decide which columns to index?**

<details><summary>Answer</summary>

Start from the queries: columns in frequent `WHERE`, `JOIN` and `ORDER BY` clauses, especially foreign keys. Prefer composite indexes ordered by equality columns first, then range or sort columns ([lesson 10](10_indexes_and_query_performance.ipynb)); consider partial and covering indexes. Verify with `EXPLAIN`, and remove indexes that no query uses because each costs writes and space.
</details>

## Exercises

These are design exercises: think or sketch first, then open the solution. The lab has hands-on versions in SQL.

### Exercise 1 — find the entities (easy)

A clinic says: "Patients book appointments with doctors. Each doctor belongs to a department and has a specialty. An appointment can have several prescribed medicines. A patient can have several phone numbers." List the entities, one relationship of each cardinality (1:N and M:N) and one attribute that is **not** an entity.

<details><summary>Solution</summary>

Entities: `patients`, `doctors`, `departments`, `appointments`, `medicines`, `phone_numbers` (or a repeating attribute of the patient). 1:N: a department has many doctors; a patient has many appointments; a doctor has many appointments. M:N: appointments and medicines — resolved by a `prescriptions` junction table with dose and duration columns. A patient's phone numbers repeat, so they form a child table `patient_phones (patient_id, phone)`, not a comma-separated column. `specialty` can be a simple column (or a lookup table if you need to manage the list). Attributes that are not entities: `date_of_birth`, `appointment_time`, `dose`.
</details>

### Exercise 2 — fix the table (easy)

A student proposes `loans(loan_id, member_name, member_email, book_title, loan_date)`. Name two anomalies it causes and how the library schema avoids them.

<details><summary>Solution</summary>

*Update anomaly:* a member changes email, and it must be updated in every loan row; miss one and the data contradicts itself. *Deletion anomaly:* deleting a member's only loan also loses the fact that the member and the book exist. (An insertion anomaly: you cannot record a member before their first loan.) The library schema stores members and books once, and `loans` keeps only `member_id` and `copy_id` foreign keys plus the event's dates.
</details>

### Exercise 3 — a rule, a mechanism (medium)

For each rule give the mechanism: (a) a member's email is unique ignoring letter case; (b) a reservation may only be `waiting`, `fulfilled` or `cancelled`; (c) a member may have at most 5 open loans; (d) a member can hold at most one `waiting` reservation per title.

<details><summary>Solution</summary>

(a) `UNIQUE` index on `lower(email)` (an expression index in PostgreSQL and SQLite) or a `COLLATE NOCASE` column. (b) `CHECK (status IN ('waiting','fulfilled','cancelled'))`. (c) No declarative constraint: do it in the lending transaction (count open loans, insert, commit, retry on conflict) or with a trigger; document it as an application-level rule. (d) Partial unique index `ON reservations (member_id, book_id) WHERE status = 'waiting'`.
</details>

### Exercise 4 — extend the design: fines (medium)

The library wants to charge 25 cents per day for late returns and remember whether each fine was paid. Add the needed table(s) and columns, say which constraints you use, and name what you must store rather than compute.

<details><summary>Solution</summary>

A table `fines (fine_id PK, loan_id NOT NULL UNIQUE REFERENCES loans, amount_cents INTEGER NOT NULL CHECK (amount_cents > 0), assessed_on TEXT NOT NULL, paid_on TEXT)`. `UNIQUE (loan_id)` allows one fine per loan (or drop it and add a `kind` column if a loan can have several). Money is stored in integer cents. **Store the amount**, because the daily rate is policy that may change: a fine assessed last year must not change when the rate changes. *Compute* "days late" from `due_on` and `returned_on` rather than storing it. "Unpaid" is `paid_on IS NULL`. The lab asks you to build exactly this.
</details>

### Exercise 5 — ride booking, trips and drivers (medium)

In a ride-booking system each driver drives one vehicle at a time but changes vehicles over the years, and a trip must remember which vehicle was used. Sketch the tables and the rule that a driver has at most one *current* vehicle.

<details><summary>Solution</summary>

`drivers(driver_id PK, …)`, `vehicles(vehicle_id PK, plate UNIQUE, …)`, `driver_vehicles(driver_vehicle_id PK, driver_id FK, vehicle_id FK, from_date NOT NULL, to_date)` as the history of assignments, plus a partial unique index `ON driver_vehicles (driver_id) WHERE to_date IS NULL` for "one current vehicle". `trips(trip_id PK, rider_id FK, driver_vehicle_id FK, …)` references the *assignment row* (or stores `driver_id` and `vehicle_id` both), so later reassignments never rewrite the history of old trips.
</details>

### Exercise 6 — review a schema (hard)

Review this design and list at least five problems: `orders(id, customer_name, customer_phone, items TEXT, total FLOAT, status TEXT, created VARCHAR)` where `items` holds `"pen x2, ruler x1"`, `status` is free text and `created` holds values like `13/11/2026` and `Nov 13`.

<details><summary>Solution</summary>

1. `items` is a list in a column (breaks 1NF): create `order_items(order_id, product_id, quantity, unit_price)`. 2. Customer name and phone are repeated per order: create `customers` and reference `customer_id`. 3. `total` as `FLOAT` loses precision and is derived: use integer cents and compute it from the items (or snapshot it deliberately). 4. `status` free text: add `CHECK (status IN (...))` or a lookup table. 5. `created` mixes formats and cannot be sorted or compared: use ISO dates or a native timestamp type in UTC. 6. No unique, `NOT NULL` or foreign-key constraints anywhere. 7. No products table, so prices and names are untraceable; snapshot the price per line.
</details>

## Recap

- Design starts with **requirements**: nouns are entities, verbs are relationships, "must/only/never" sentences are rules, questions are the queries.
- Ask "**one of what?**" to separate a *title* from a *copy*, and model **events** (loans) as rows so history is kept.
- Translate the ER diagram mechanically: entity → table, 1:N → foreign key on the many side, M:N → junction table, attributes of a relationship → junction or event table.
- Prefer **surrogate primary keys** with `UNIQUE` natural keys; store derived values only on purpose.
- Push every rule as close to the data as it can go: `CHECK`/`NOT NULL`, `UNIQUE` or **partial unique index**, foreign keys; rules about counts across rows need a transaction.
- **Choose indexes from the queries**: foreign keys, hot filters, partial indexes for small hot subsets.
- Finish with the **review checklist** and run the main queries on realistic data, including edge cases.

## Go deeper

- [Entity–relationship model (Wikipedia)](https://en.wikipedia.org/wiki/Entity%E2%80%93relationship_model) — the original modelling notation, its history and variants.
- [Mermaid — Entity Relationship Diagrams](https://mermaid.js.org/syntax/entityRelationshipDiagram.html) — the syntax used in this lesson's diagrams, including every cardinality symbol.
- [SQLite — Partial indexes](https://www.sqlite.org/partialindex.html) — the feature behind "one open loan per copy", with rules and examples.
- [SQLite — Foreign key support](https://www.sqlite.org/foreignkeys.html) — how foreign keys and `ON DELETE` actions behave in SQLite, including enabling them.
- [PostgreSQL docs — Constraints](https://www.postgresql.org/docs/current/ddl-constraints.html) — check, not-null, unique, primary and foreign key constraints, and exclusion constraints for richer rules.
- [Use The Index, Luke](https://use-the-index-luke.com/) — free book on choosing and shaping indexes from queries.
- [CMU 15-445 Intro to Database Systems](https://15445.courses.cs.cmu.edu/) — lecture videos with the relational-model and design background.

**Next:** [lesson 13 — NoSQL fundamentals](13_nosql_fundamentals.md).
