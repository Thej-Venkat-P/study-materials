# Databases — interview question bank

**02 · Core CS › 01 Databases › Interview bank** · 58 questions · Level: Core · updated: 2026-11-13

**How to use this bank.** Fifty-eight questions in eight groups, each group running from easy to hard. Cover the answer, say yours out loud as if to an interviewer (aim for 60–90 seconds, with one concrete example), then open the answer and compare. Every question ends with the lesson that teaches it — go back there when your answer was thin. For SQL writing practice (as opposed to explaining), use the exercises in the lessons and the practice list in [lesson 17](17_sql_interview_playbook.ipynb). Product-specific details (defaults, syntax) differ between PostgreSQL, MySQL, SQL Server and SQLite; the answers say "in PostgreSQL" where it matters.

---

## 1. Relational model and SQL basics

**Q1. What is the difference between a database and a database management system (DBMS)?**

<details><summary>Answer</summary>

The **database** is the organised collection of data; the **DBMS** is the software that stores it and gives you controlled access: a query language, concurrency control so many users can work at once, integrity rules, crash recovery and security. A folder of files is also "data", but it has none of those guarantees — two programs writing the same file at once can corrupt it, and nothing stops a half-finished write.

Lesson: [01 · What is a database](01_what_is_a_database.md)
</details>

**Q2. What do "relation", "tuple" and "attribute" mean, and how do they map to tables?**

<details><summary>Answer</summary>

A relation is a table, a tuple is a row and an attribute is a column. In the relational model a relation is a **set** of tuples: there is no inherent row order and, in theory, no duplicate rows. SQL tables relax this (they are bags, and `ORDER BY` is the only way to get an order), which is why you never rely on "the order the rows come back".

Lesson: [02 · The relational model and keys](02_relational_model_and_keys.ipynb)
</details>

**Q3. Explain primary key, candidate key, foreign key and surrogate key.**

<details><summary>Answer</summary>

A **candidate key** is a minimal set of columns that identifies a row uniquely; the **primary key** is the candidate you choose (it cannot be NULL). A **foreign key** is a column whose values must exist as a key in another table — it enforces referential integrity. A **surrogate key** is an artificial identifier (auto-increment number or UUID) with no business meaning, used when natural keys such as e-mail addresses can change. Mention that a key can be composite (several columns).

Lesson: [02 · The relational model and keys](02_relational_model_and_keys.ipynb)
</details>

**Q4. What is NULL, and why is `WHERE x = NULL` wrong?**

<details><summary>Answer</summary>

`NULL` means "unknown or missing", not zero and not an empty string. SQL uses three-valued logic (true, false, unknown): any comparison with `NULL`, even `NULL = NULL`, is *unknown*, and `WHERE` keeps only rows that are *true*. Use `IS NULL` / `IS NOT NULL`. Aggregates (`SUM`, `AVG`, `COUNT(col)`) skip NULLs, and `COALESCE(x, default)` replaces them.

Lesson: [03 · SQL basics: SELECT](03_sql_basics_select.ipynb)
</details>

**Q5. What is the logical order in which a SELECT query is evaluated?**

<details><summary>Answer</summary>

`FROM` (and joins) → `WHERE` → `GROUP BY` → `HAVING` → window functions → `SELECT` (including aliases) → `DISTINCT` → `ORDER BY` → `LIMIT`. It explains why you cannot use a `SELECT` alias in `WHERE`, why `HAVING` can use aggregates and `WHERE` cannot, and why window functions cannot appear in `WHERE`. The optimiser may execute differently, but the result must be as if it followed this order.

Lesson: [04 · Aggregation and grouping](04_aggregation_and_grouping.ipynb)
</details>

**Q6. What is the difference between `WHERE` and `HAVING`?**

<details><summary>Answer</summary>

`WHERE` filters individual rows before grouping; `HAVING` filters groups after aggregation, so only `HAVING` can test aggregates such as `COUNT(*) > 5`. Put every condition that does not need an aggregate in `WHERE` — it reduces the rows before the expensive grouping.

Lesson: [04 · Aggregation and grouping](04_aggregation_and_grouping.ipynb)
</details>

**Q7. What is the difference between `COUNT(*)`, `COUNT(col)` and `COUNT(DISTINCT col)`?**

<details><summary>Answer</summary>

`COUNT(*)` counts rows; `COUNT(col)` counts rows where `col` is not NULL; `COUNT(DISTINCT col)` counts distinct non-NULL values. After a `LEFT JOIN`, count a column of the right-hand table, otherwise the NULL-padded rows of unmatched left rows are counted as 1.

Lesson: [04 · Aggregation and grouping](04_aggregation_and_grouping.ipynb)
</details>

**Q8. What is the difference between `DELETE`, `TRUNCATE` and `DROP`?**

<details><summary>Answer</summary>

`DELETE` removes the rows you select (with `WHERE`), fires row triggers and is logged row by row. `TRUNCATE` empties the whole table quickly, with no `WHERE`; it is treated as a DDL command (and in some products cannot be rolled back — PostgreSQL can, MySQL cannot). `DROP TABLE` removes the table itself — data, structure, indexes. Also mention that `UPDATE`/`DELETE` without a `WHERE` is the classic production accident.

Lesson: [08 · Modifying data and DDL](08_modifying_data_and_ddl.ipynb)
</details>

**Q9. What is the difference between `UNION` and `UNION ALL`, and between a view and a materialized view?**

<details><summary>Answer</summary>

`UNION` appends two result sets and removes duplicates (which costs a sort or hash); `UNION ALL` just appends and is faster — use it when duplicates are impossible or wanted. A **view** is a saved query: nothing is stored, it runs every time. A **materialized view** stores the result physically and must be refreshed, trading freshness for speed (PostgreSQL has them natively; SQLite does not).

Lesson: [08 · Modifying data and DDL](08_modifying_data_and_ddl.ipynb)
</details>

---

## 2. Joins and subqueries

**Q10. Explain `INNER JOIN` versus `LEFT JOIN` with an example.**

<details><summary>Answer</summary>

`INNER JOIN` keeps only rows that have a partner on both sides: customers *with* orders. `LEFT JOIN` keeps every left row and fills the right columns with `NULL` when there is no partner: all customers, including those without orders. Use the left join for "including those with none" questions and for anti-joins (`WHERE right.key IS NULL`).

Lesson: [05 · JOINs](05_joins.ipynb)
</details>

**Q11. What are `CROSS JOIN`, `FULL OUTER JOIN` and a self-join used for?**

<details><summary>Answer</summary>

A `CROSS JOIN` pairs every row with every row (m × n) — useful for generating combinations or a calendar grid, a bug when forgotten. A `FULL OUTER JOIN` keeps unmatched rows from both sides (reconciling two lists). A **self-join** joins a table to itself under two aliases, for hierarchies such as employee → manager or for comparing rows of the same table.

Lesson: [05 · JOINs](05_joins.ipynb)
</details>

**Q12. A query joins orders to items and then to payments, and the revenue is too high. Why?**

<details><summary>Answer</summary>

Joining a parent to two independent one-to-many tables multiplies rows: an item row is repeated once per payment row, and `SUM` counts each repeat. Aggregate each child table in its own CTE to one row per order and join those, or use `EXISTS` when you only need to know that a payment exists. Check by comparing the total with a query on a single table.

Lesson: [17 · SQL interview playbook](17_sql_interview_playbook.ipynb)
</details>

**Q13. What is the difference between a condition in `ON` and in `WHERE` for a `LEFT JOIN`?**

<details><summary>Answer</summary>

A condition on the right-hand table in `ON` decides which rows *match*; unmatched left rows survive with NULLs. The same condition in `WHERE` is applied after the join and removes those NULL-padded rows, silently turning the left join into an inner join. Conditions on the preserved (left) table behave the same in both places.

Lesson: [05 · JOINs](05_joins.ipynb)
</details>

**Q14. `IN` versus `EXISTS` — when do you use which?**

<details><summary>Answer</summary>

Both test membership. `IN (subquery)` compares against a list of values; `EXISTS (correlated subquery)` asks whether any matching row exists and stops at the first. Modern optimisers often plan them identically, so choose for correctness: `NOT EXISTS` is safe with NULLs, while `NOT IN` returns nothing if the subquery contains a NULL.

Lesson: [06 · Subqueries and CTEs](06_subqueries_and_ctes.ipynb)
</details>

**Q15. What is a correlated subquery, and what does it cost?**

<details><summary>Answer</summary>

A subquery that references a column of the outer query, so conceptually it runs once per outer row (for example, "orders above the average of *this customer's* orders"). That can be slow on large tables; often it can be rewritten as a join to a pre-aggregated subquery or with a window function. Optimisers sometimes "decorrelate" it automatically.

Lesson: [06 · Subqueries and CTEs](06_subqueries_and_ctes.ipynb)
</details>

**Q16. What is a CTE, and when would you use a recursive one?**

<details><summary>Answer</summary>

A common table expression (`WITH name AS (…)`) is a named subquery that makes a long query readable and lets you reuse it within the statement. A **recursive** CTE has an anchor query and a step that references the CTE itself; it repeats until no new rows appear. It walks hierarchies (org charts, category trees, bills of materials), generates series and traverses graphs. Guard against cycles and runaway recursion.

Lesson: [06 · Subqueries and CTEs](06_subqueries_and_ctes.ipynb)
</details>

**Q17. Why does `WHERE id NOT IN (SELECT …)` sometimes return no rows?**

<details><summary>Answer</summary>

If the subquery returns even one `NULL`, `x NOT IN (…, NULL)` is never true — it is unknown for every `x`. Fix it with `NOT EXISTS`, a `LEFT JOIN … WHERE right.key IS NULL`, or by excluding NULLs in the subquery. This is one of the most common SQL interview traps.

Lesson: [17 · SQL interview playbook](17_sql_interview_playbook.ipynb)
</details>

---

## 3. Window functions and analytics

**Q18. How is a window function different from `GROUP BY`?**

<details><summary>Answer</summary>

`GROUP BY` collapses rows into one per group. A window function (`… OVER (PARTITION BY … ORDER BY …)`) computes a value from a set of related rows but **keeps every row**, so you can show each order next to its customer's total or its rank. Windows are evaluated after `WHERE`, `GROUP BY` and `HAVING`, which is why you filter on them in an outer query.

Lesson: [07 · Window functions](07_window_functions.ipynb)
</details>

**Q19. Compare `ROW_NUMBER`, `RANK` and `DENSE_RANK`.**

<details><summary>Answer</summary>

For scores 90, 90, 80: `ROW_NUMBER` gives 1, 2, 3 (ties broken arbitrarily unless you add a tie-breaker); `RANK` gives 1, 1, 3 (ties share a rank, then a gap); `DENSE_RANK` gives 1, 1, 2 (no gap). Use `DENSE_RANK` for "Nth highest value", `ROW_NUMBER` when you need exactly one row per group.

Lesson: [07 · Window functions](07_window_functions.ipynb)
</details>

**Q20. How do you get the top 3 products per category?**

<details><summary>Answer</summary>

Aggregate sales per product in a CTE, number the products within each category with `ROW_NUMBER() OVER (PARTITION BY category ORDER BY revenue DESC, product_id)`, and keep `rn <= 3` in the outer query. State the tie rule: `DENSE_RANK` keeps all tied products, `ROW_NUMBER` cuts at exactly three.

Lesson: [16 · SQL for analytics patterns](16_sql_for_analytics_patterns.ipynb)
</details>

**Q21. What do `LAG` and `LEAD` do? Give a use.**

<details><summary>Answer</summary>

They read a column from the previous (`LAG`) or next (`LEAD`) row within the window's order, optionally with an offset and a default. Uses: time since the customer's previous order, month-over-month change, detecting a status change, finding the next event. The first (or last) row of a partition gets `NULL` unless you give a default.

Lesson: [07 · Window functions](07_window_functions.ipynb)
</details>

**Q22. How do you compute a running total, and what is the difference between `ROWS` and `RANGE` frames?**

<details><summary>Answer</summary>

`SUM(x) OVER (ORDER BY date)`. With an `ORDER BY`, the default frame runs from the first row to the current row. `ROWS` counts physical rows ("the 6 rows before this one"); `RANGE` works on values, so rows that tie on the `ORDER BY` value are all included together — which is why two payments on the same date get the same running total unless you add a unique tie-breaker to the `ORDER BY`.

Lesson: [07 · Window functions](07_window_functions.ipynb)
</details>

**Q23. Find the second highest salary. What if there is none?**

<details><summary>Answer</summary>

`DENSE_RANK() OVER (ORDER BY salary DESC)` and keep rank 2, or `SELECT MAX(salary) FROM t WHERE salary < (SELECT MAX(salary) FROM t)`. The aggregate form returns `NULL` when there is no second value, which usually is what the problem wants; `LIMIT 1 OFFSET 1` returns no row at all.

Lesson: [17 · SQL interview playbook](17_sql_interview_playbook.ipynb)
</details>

**Q24. How do you remove duplicate rows but keep one?**

<details><summary>Answer</summary>

Define the duplicate key (for example, the lower-cased, trimmed e-mail) and which row survives (newest, lowest id). Number rows per key with `ROW_NUMBER() OVER (PARTITION BY key ORDER BY updated_at DESC, id DESC)` and delete the rows where the number is greater than 1. Add a `UNIQUE` constraint afterwards so duplicates cannot come back.

Lesson: [16 · SQL for analytics patterns](16_sql_for_analytics_patterns.ipynb)
</details>

**Q25. How would you build a cohort retention table?**

<details><summary>Answer</summary>

Give each user a cohort (their signup month), convert each activity to "months since signup", count **distinct** active users per (cohort, month number), and divide by the cohort size. Present it as a triangle or heatmap. Say that "active" must be defined, future cells are blank rather than zero, and that cohorts are compared by age, not calendar date.

Lesson: [16 · SQL for analytics patterns](16_sql_for_analytics_patterns.ipynb)
</details>

**Q26. How do you find the longest streak of consecutive login days (gaps and islands)?**

<details><summary>Answer</summary>

Keep one row per user per day, number the rows per user in date order with `ROW_NUMBER`, and subtract that number (as days) from the date. Inside an unbroken run the result is constant; after a gap it changes. `GROUP BY user, that value`, `COUNT(*)` is the streak length, and `MAX` of it is the answer. The same idea finds ranges of consecutive ids or sessions.

Lesson: [16 · SQL for analytics patterns](16_sql_for_analytics_patterns.ipynb)
</details>

**Q27. How do you compute a median or a percentile in SQL?**

<details><summary>Answer</summary>

PostgreSQL and SQL Server: `PERCENTILE_CONT(0.5) WITHIN GROUP (ORDER BY x)` (SQL Server uses it as a window function). Without it: number the sorted rows and count them, then take the row at `(n+1)/2` (odd `n`) or average rows `n/2` and `n/2+1` (even `n`). The median resists outliers, the mean does not.

Lesson: [16 · SQL for analytics patterns](16_sql_for_analytics_patterns.ipynb)
</details>

**Q28. What is sessionization and how do you do it?**

<details><summary>Answer</summary>

Deriving "sessions" from timestamped events: use `LAG` to get each user's previous event time, flag an event as a new session when there is no previous event or the gap exceeds a threshold (say 30 minutes), then take a running `SUM` of the flags to number the sessions, and `GROUP BY user, session_no`. State the boundary rule (`>` or `>=`).

Lesson: [16 · SQL for analytics patterns](16_sql_for_analytics_patterns.ipynb)
</details>

---

## 4. Design and normalization

**Q29. What problem does normalization solve?**

<details><summary>Answer</summary>

Redundancy and the **anomalies** it causes: *update* anomalies (changing a customer's address in one place but not another), *insert* anomalies (you cannot record a product until someone orders it) and *delete* anomalies (deleting the last order erases the customer). Normalization splits tables so that each fact is stored once and every non-key column depends on the key.

Lesson: [09 · Normalization](09_normalization.md)
</details>

**Q30. Explain 1NF, 2NF and 3NF with one example.**

<details><summary>Answer</summary>

**1NF:** every cell holds one atomic value, no repeating groups. **2NF:** (1NF and) no column depends on only *part* of a composite key — in `order_items(order_id, product_id, product_name, qty)` the product name depends on `product_id` alone, so move it to `products`. **3NF:** no non-key column depends on another non-key column (`zip → city`), so move that dependency to its own table. Memory aid: every non-key column depends on "the key, the whole key and nothing but the key".

Lesson: [09 · Normalization](09_normalization.md)
</details>

**Q31. What is a functional dependency, and what is BCNF?**

<details><summary>Answer</summary>

`A → B` means that a value of A determines exactly one value of B. **BCNF** requires that for every non-trivial dependency `A → B`, A is a superkey. It is a stricter 3NF that removes the remaining anomalies when a table has overlapping candidate keys; the price is that some dependencies can no longer be enforced by a key alone.

Lesson: [09 · Normalization](09_normalization.md)
</details>

**Q32. When would you deliberately denormalize?**

<details><summary>Answer</summary>

When reads dominate and the joins are the bottleneck — reporting tables, dashboards, search results, caching a computed total on the parent row. You accept duplicated data and the risk of inconsistency, and must keep copies in sync (triggers, application code, rebuild jobs). Normalize first, measure, then denormalize specific hot paths.

Lesson: [09 · Normalization](09_normalization.md)
</details>

**Q33. What is a star schema?**

<details><summary>Answer</summary>

A warehouse design with a central **fact table** (events or measurements such as sales, with numeric measures and foreign keys) surrounded by **dimension tables** (customer, product, date) holding descriptive attributes. Queries join the fact table to a few small dimensions and aggregate. A **snowflake** schema normalizes the dimensions further, saving space at the cost of more joins.

Lesson: [09 · Normalization](09_normalization.md)
</details>

**Q34. OLTP versus OLAP?**

<details><summary>Answer</summary>

OLTP systems handle many short transactions on current data (orders, payments): normalized schemas, row storage, indexes, low latency. OLAP systems run heavy analytical queries over large history: denormalized or star schemas, often column storage, scans and aggregations over millions of rows. Separate them so that reports do not slow the shop.

Lesson: [01 · What is a database](01_what_is_a_database.md)
</details>

**Q35. How do you model a many-to-many relationship?**

<details><summary>Answer</summary>

With a **junction (association) table** holding the two foreign keys, usually as a composite primary key — `order_items(order_id, product_id, quantity)` for orders and products. Attributes of the relationship itself (quantity, price at the time) live in the junction table. Both foreign keys get an index, since the table is joined from both sides.

Lesson: [12 · Database design case study](12_database_design_case_study.md)
</details>

---

## 5. Indexes and performance

**Q36. What is an index and how does it speed up queries?**

<details><summary>Answer</summary>

An index is a separate, sorted structure (usually a B-tree) that maps column values to row locations, so the database can jump to matching rows in a few page reads instead of scanning the whole table — like a book's index. The cost: extra disk space and slower writes, because every `INSERT`/`UPDATE`/`DELETE` must also maintain the index.

Lesson: [10 · Indexes and query performance](10_indexes_and_query_performance.ipynb)
</details>

**Q37. Clustered versus secondary (non-clustered) index?**

<details><summary>Answer</summary>

A **clustered** index defines the physical order of the table rows, so there is only one per table (InnoDB's primary key, SQL Server's clustered index); the leaf level *is* the data. A **secondary** index stores the indexed columns plus a pointer — the primary key or a row id — so a lookup may need a second hop to fetch the row. PostgreSQL tables are heaps and all its ordinary indexes are secondary.

Lesson: [10 · Indexes and query performance](10_indexes_and_query_performance.ipynb)
</details>

**Q38. What is the leftmost-prefix rule for a composite index?**

<details><summary>Answer</summary>

An index on `(a, b, c)` is sorted by `a`, then `b` within `a`, then `c`. It can serve filters on `a`, on `a, b` and on `a, b, c`, but not on `b` or `c` alone, because those values are scattered. Put equality columns first and the range column last, and order columns by how the common queries filter.

Lesson: [10 · Indexes and query performance](10_indexes_and_query_performance.ipynb)
</details>

**Q39. What is a covering index?**

<details><summary>Answer</summary>

An index that contains every column a query needs, so the database answers from the index alone without touching the table ("index-only scan"). It saves the extra lookup per row, at the price of a bigger index. Some products add non-key `INCLUDE` columns for this.

Lesson: [10 · Indexes and query performance](10_indexes_and_query_performance.ipynb)
</details>

**Q40. When do indexes not help, or even hurt?**

<details><summary>Answer</summary>

Low-selectivity columns (a boolean, where half the rows match) — a scan is cheaper; tiny tables; queries that wrap the column in a function (`WHERE LOWER(email) = …`, unless there is a functional index) or compare mismatched types; leading-wildcard `LIKE '%abc'`; and write-heavy tables where each extra index slows every write. Too many indexes also waste memory and disk.

Lesson: [10 · Indexes and query performance](10_indexes_and_query_performance.ipynb)
</details>

**Q41. A query is slow. How do you investigate?**

<details><summary>Answer</summary>

Run `EXPLAIN` (or `EXPLAIN ANALYZE` to execute and time it). Look for full table scans on big tables, a join order or method that looks wrong, row estimates far from actual counts (stale statistics), sorts spilling to disk. Then fix: add or adjust an index, rewrite the predicate so it can use one, select fewer columns, filter earlier, update statistics. Re-measure with realistic data volume.

Lesson: [10 · Indexes and query performance](10_indexes_and_query_performance.ipynb)
</details>

**Q42. What is the N+1 query problem?**

<details><summary>Answer</summary>

Fetching a list with one query and then issuing one extra query per item (typically from an ORM that lazily loads a relation) — 1 + N round trips instead of one join or one `WHERE id IN (…)` query. Fix it with a join, eager loading or batching; look for it when a page makes hundreds of tiny queries.

Lesson: [10 · Indexes and query performance](10_indexes_and_query_performance.ipynb)
</details>

---

## 6. Transactions and concurrency

**Q43. What does ACID stand for?**

<details><summary>Answer</summary>

**Atomicity:** all of a transaction's changes happen or none do. **Consistency:** a transaction moves the database from one valid state to another (constraints hold). **Isolation:** concurrent transactions do not see each other's half-finished work (to a degree set by the isolation level). **Durability:** once committed, the data survives a crash (via the write-ahead log). Example: a bank transfer must debit and credit together.

Lesson: [11 · Transactions and concurrency](11_transactions_and_concurrency.md)
</details>

**Q44. Name the isolation levels and the anomalies they prevent.**

<details><summary>Answer</summary>

`READ UNCOMMITTED` allows dirty reads; `READ COMMITTED` prevents them but allows non-repeatable reads; `REPEATABLE READ` also keeps a row stable within a transaction (phantoms are possible in the standard, though some products prevent them); `SERIALIZABLE` behaves as if the transactions ran one after another. Higher isolation means more blocking or retries. Defaults: `READ COMMITTED` in PostgreSQL and SQL Server, `REPEATABLE READ` in MySQL InnoDB (from memory — confirm in the product docs).

Lesson: [11 · Transactions and concurrency](11_transactions_and_concurrency.md)
</details>

**Q45. What are a dirty read, a non-repeatable read and a phantom read?**

<details><summary>Answer</summary>

**Dirty read:** reading another transaction's uncommitted change, which may then be rolled back. **Non-repeatable read:** reading the same row twice in one transaction and getting different values because someone committed in between. **Phantom read:** running the same range query twice and getting additional (or fewer) rows because another transaction inserted or deleted matching rows.

Lesson: [11 · Transactions and concurrency](11_transactions_and_concurrency.md)
</details>

**Q46. What is a lost update, and what is write skew?**

<details><summary>Answer</summary>

A **lost update**: two transactions read the same value, both compute a new one and write — the later write silently overwrites the earlier (two clerks both add 1 to a stock count). Prevent with an atomic `UPDATE x = x + 1`, `SELECT … FOR UPDATE`, a version column, or serializable isolation. **Write skew**: two transactions read overlapping data, each updates a *different* row, and together they break a rule (two doctors both go off call, leaving none on duty). It needs serializable isolation or explicit locking of the checked rows.

Lesson: [11 · Transactions and concurrency](11_transactions_and_concurrency.md)
</details>

**Q47. Locking versus MVCC?**

<details><summary>Answer</summary>

With **two-phase locking**, readers and writers take locks and block each other. With **MVCC** (multi-version concurrency control, used by PostgreSQL, MySQL InnoDB, Oracle) each write creates a new version of a row and each transaction reads a consistent snapshot, so readers do not block writers and writers do not block readers. The cost: old versions must be cleaned up (vacuum / purge), and write conflicts are still detected.

Lesson: [11 · Transactions and concurrency](11_transactions_and_concurrency.md)
</details>

**Q48. What is a deadlock and how do you handle it?**

<details><summary>Answer</summary>

Two transactions each hold a lock the other needs and wait forever (T1 locks row A then wants B; T2 locks B then wants A). The database detects the cycle and aborts one transaction as the victim; the application should **retry** it. Reduce deadlocks by taking locks in a consistent order, keeping transactions short and avoiding user interaction inside them.

Lesson: [11 · Transactions and concurrency](11_transactions_and_concurrency.md)
</details>

**Q49. Optimistic versus pessimistic locking?**

<details><summary>Answer</summary>

**Pessimistic:** lock the data when you read it (`SELECT … FOR UPDATE`) so nobody else can change it — safe when conflicts are likely, but it blocks. **Optimistic:** do not lock; read a version number, and on write use `UPDATE … WHERE id = ? AND version = ?` and check that one row changed; if not, someone else won — retry. Optimistic locking suits mostly-read workloads with rare conflicts.

Lesson: [11 · Transactions and concurrency](11_transactions_and_concurrency.md)
</details>

---

## 7. NoSQL

**Q50. When would you choose a NoSQL database over a relational one?**

<details><summary>Answer</summary>

When the access pattern or scale is a poor fit for relational: very high write volume or horizontal scaling (wide-column, key-value), flexible or nested records (document), highly connected data (graph), full-text search, time series, embeddings. Not because "SQL doesn't scale" — a single PostgreSQL handles a great deal. Answer with the workload: access patterns, consistency needs, data shape, scale.

Lesson: [13 · NoSQL fundamentals](13_nosql_fundamentals.md)
</details>

**Q51. Explain the CAP theorem and BASE.**

<details><summary>Answer</summary>

During a **network partition** a distributed store must choose between **consistency** (every read sees the latest write, so some requests are refused) and **availability** (every request gets a response, possibly stale). Partition tolerance is not optional in practice, so the real choice is C or A *when a partition happens*. **BASE** (basically available, soft state, eventually consistent) describes systems that favour availability and let replicas converge over time, as opposed to ACID's strict guarantees.

Lesson: [13 · NoSQL fundamentals](13_nosql_fundamentals.md)
</details>

**Q52. Name the main NoSQL families and a use case for each.**

<details><summary>Answer</summary>

**Key-value** (Redis, DynamoDB): caches, sessions, counters. **Document** (MongoDB): catalogues and content with nested, varying fields. **Wide-column** (Cassandra): huge write-heavy time-ordered data. **Graph** (Neo4j): relationships, recommendations, fraud rings. **Search** (Elasticsearch/OpenSearch): full-text and faceted search. **Time-series**: metrics. **Vector** (pgvector, Milvus): similarity search over embeddings.

Lesson: [13 · NoSQL fundamentals](13_nosql_fundamentals.md)
</details>

**Q53. Embedding versus referencing in a document database?**

<details><summary>Answer</summary>

**Embed** related data inside the parent document (an order with its line items) when it is read together, is bounded in size and belongs to the parent — one read, atomic update. **Reference** (store ids) when the data is shared, large, unbounded or changes independently (users referenced from many posts). Duplicated embedded data speeds reads but must be updated in many places.

Lesson: [14 · NoSQL data modelling](14_nosql_data_modeling.md)
</details>

**Q54. How do you choose a partition key, and what is a hot partition?**

<details><summary>Answer</summary>

Design from the **access patterns**: pick a key that every common query supplies and that spreads data and traffic evenly (high cardinality, such as `user_id`). A **hot partition** is one key that receives disproportionate traffic (a celebrity account, or a timestamp key where all writes hit "today"); fix it by choosing a better key, adding a salt/bucket suffix, or spreading writes.

Lesson: [14 · NoSQL data modelling](14_nosql_data_modeling.md)
</details>

---

## 8. Scaling and distribution

**Q55. Explain leader–follower replication and replication lag.**

<details><summary>Answer</summary>

Writes go to a **leader**, which streams changes to **followers**; reads can be spread over followers, and one can be promoted if the leader fails. Followers apply changes slightly later (asynchronously), so a read from a follower may be stale: **replication lag**. Synchronous replication removes the lag but makes writes slower and less available. Other models: multi-leader and leaderless (quorum) replication.

Lesson: [15 · Replication, sharding and scaling](15_replication_sharding_and_scaling.md)
</details>

**Q56. What is read-your-writes consistency and how do you provide it?**

<details><summary>Answer</summary>

A user who has just saved something must see it in the next read, even though reads are served by lagging followers. Options: read your own recent writes from the leader (for a short time or for data the user owns), track the write's position and only read from a follower that has caught up, or stick the user's session to one replica.

Lesson: [15 · Replication, sharding and scaling](15_replication_sharding_and_scaling.md)
</details>

**Q57. Replication versus sharding — what is the difference?**

<details><summary>Answer</summary>

**Replication** keeps *copies of the same data* on several nodes: it scales reads and gives fault tolerance, but not write capacity. **Sharding** (partitioning) splits the data so each node holds a *different slice*: it scales storage and writes, but cross-shard queries, joins and transactions get hard, and resharding is painful. Large systems use both: shards, each replicated.

Lesson: [15 · Replication, sharding and scaling](15_replication_sharding_and_scaling.md)
</details>

**Q58. Range, hash and consistent-hash partitioning — compare them.**

<details><summary>Answer</summary>

**Range** partitioning keeps neighbouring keys together (good for range scans, risks hot spots such as "latest date"). **Hash** partitioning (`hash(key) mod N`) spreads load evenly but loses range queries and, with a plain `mod N`, moves almost every key when N changes. **Consistent hashing** places nodes and keys on a ring so adding or removing a node moves only about 1/N of the keys; virtual nodes even out the load.

Lesson: [15 · Replication, sharding and scaling](15_replication_sharding_and_scaling.md)
</details>
