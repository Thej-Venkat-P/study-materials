# 02.1 · Databases — SQL, NoSQL and design

> **Status: being rebuilt.** Lessons marked *planned* aren't written yet. Progress is tracked in the [root README](../../README.md), and every lesson follows the [lesson format](../../README.md#how-lessons-work).

The relational model, SQL from SELECT to window functions, normalization, indexes, transactions and concurrency, database design, NoSQL families and data modelling, replication and sharding, and SQL patterns for analytics. Assignments check your answers automatically, and the playbook links to more practice.

**Prerequisites:** [Python basics](../../01-python/README.md) for the notebooks (SQL itself is taught from zero).
**Format:** Notebooks run SQL on SQLite (bundled with Python); theory lessons are markdown with diagrams. Optional Postgres via Docker.

## Curriculum

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | What is a database | Core | markdown | data vs information; files vs DBMS; concurrency, integrity, recovery; OLTP vs OLAP; landscape of database types with use cases | planned |
| 02 | Relational model and keys | Core | notebook | tables/rows/columns; schema; NULL; super/candidate/primary/alternate/foreign/composite/surrogate keys; constraints (NOT NULL, UNIQUE, CHECK, FK actions); 1:1, 1:N and M:N (junction tables) | planned |
| 03 | SQL basics select | Core | notebook | SELECT/FROM/WHERE; IN, BETWEEN, LIKE; IS NULL and three-valued logic; ORDER BY, LIMIT/OFFSET, DISTINCT; aliases; CASE; string/date/math functions | planned |
| 04 | Aggregation and grouping | Core | notebook | aggregates; GROUP BY; HAVING vs WHERE; COUNT(*) vs COUNT(col); logical query processing order; grouping pitfalls; ROLLUP/CUBE (Postgres note) | planned |
| 05 | [Joins](05_joins.ipynb) | Core | notebook | inner/left/right/full/cross/self joins; ON vs WHERE with LEFT JOIN; anti- and semi-joins; many-to-many row multiplication | ready |
| 06 | Subqueries and CTEs | Core | notebook | scalar/row/table subqueries; IN vs EXISTS; correlated subqueries; derived tables; WITH; recursive CTEs (org chart, category tree, series) | planned |
| 07 | Window functions | Core | notebook | OVER/PARTITION BY/ORDER BY; ROW_NUMBER/RANK/DENSE_RANK/NTILE; LAG/LEAD; running totals; moving averages; ROWS vs RANGE frames; FIRST/LAST_VALUE; top-N per group | planned |
| 08 | Modifying data and DDL | Core | notebook | INSERT (multi-row, INSERT…SELECT); UPDATE/DELETE with subqueries; UPSERT (ON CONFLICT); CREATE/ALTER/DROP; types; views and materialized views (Postgres) | planned |
| 09 | Normalization | Core | markdown + lab | insert/update/delete anomalies; functional dependencies; 1NF→2NF→3NF→BCNF decomposition of one messy table step by step; 4NF/5NF overview; denormalization; star/snowflake schemas | planned |
| 10 | Indexes and query performance | Core | notebook | how B-trees work; clustered vs secondary indexes; composite indexes and the leftmost prefix; covering indexes; selectivity; EXPLAIN QUERY PLAN / EXPLAIN ANALYZE; when indexes hurt; N+1 queries | planned |
| 11 | Transactions and concurrency | Core | markdown + lab | ACID; commit/rollback; isolation levels; dirty read, non-repeatable read, phantom, lost update, write skew; 2PL vs MVCC; deadlocks; optimistic vs pessimistic locking | planned |
| 12 | Database design case study | Core | markdown + lab | requirements → ERD → normalized schema → constraints → sample queries (e-commerce or library); design-review checklist | planned |
| 13 | NoSQL fundamentals | Core | markdown | why NoSQL; BASE vs ACID; CAP recap; key-value (Redis), document (MongoDB), wide-column (Cassandra), graph (Neo4j), search (Elasticsearch), time-series, vector (pgvector/Milvus); situational-fit table; polyglot persistence | planned |
| 14 | NoSQL data modeling | Core | markdown + lab | access-pattern-first design; embedding vs referencing; partition and clustering keys; single-table design basics; duplication trade-offs; hot partitions | planned |
| 15 | Replication sharding and scaling | Core | markdown | read replicas; leader–follower, multi-leader, leaderless (quorums); replication lag and read-your-writes; range/hash/consistent-hash partitioning; rebalancing; connection pooling; caching in front of the DB → links to `10-system-design` | planned |
| 16 | SQL for analytics patterns | Core | notebook | top-N per group; dedupe; gaps and islands; rolling metrics; retention and cohorts; funnels; sessionization; pivots with CASE; median/percentiles; date spines; "never" questions via anti-joins | planned |
| 17 | SQL interview playbook | Core | markdown | approach; traps (NULLs, duplicates, ties, integer division); study plan with external practice sets and a checklist | planned |

### assignments

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| A1 | Select filter sort | Core | notebook (assignment) | practice set with automatic answer checks | planned |
| A2 | Aggregation | Core | notebook (assignment) | practice set with automatic answer checks | planned |
| A3 | [Joins](assignments/A3_joins.ipynb) | Core | notebook (assignment) | join practice with automatic answer checks | ready |
| A4 | Subqueries CTEs | Core | notebook (assignment) | practice set with automatic answer checks | planned |
| A5 | Window functions | Core | notebook (assignment) | practice set with automatic answer checks | planned |
| A6 | DDL constraints upsert | Core | notebook (assignment) | practice set with automatic answer checks | planned |
| A7 | Design and normalization | Core | notebook (written) | written practice with a model answer | planned |
| A8 | Indexes and transactions scenarios | Core | notebook (assignment) | practice set with automatic answer checks | planned |
| A9 | Analytics capstone | Core | notebook (assignment) | practice set with automatic answer checks | planned |
| A10 | NoSQL modeling | Core | notebook (written) | written practice with a model answer | planned |

## Track files

- `interview.md` — interview questions with collapsible answers *(planned)*
- `data/build_shop_db.py` — builds the sample shop database used by lessons and assignments *(planned)*

## Sources and further study

Links are checked online before the track is marked complete.

- [CMU 15-445 Intro to Database Systems](https://15445.courses.cs.cmu.edu/)
- [SQLBolt](https://sqlbolt.com/)
- [SQLZoo](https://sqlzoo.net/)
- [PostgreSQL Exercises](https://pgexercises.com/)
- [LeetCode Top SQL 50](https://leetcode.com/studyplan/top-sql-50/)
- [DataLemur SQL](https://datalemur.com/)
- [StrataScratch](https://www.stratascratch.com/)
- [HackerRank SQL](https://www.hackerrank.com/domains/sql)
- [Use The Index, Luke](https://use-the-index-luke.com/)
- [PostgreSQL docs](https://www.postgresql.org/docs/current/)
- [SQLite docs](https://www.sqlite.org/docs.html)
- [Mode SQL tutorial](https://mode.com/sql-tutorial/)
- [MongoDB data modeling](https://www.mongodb.com/docs/manual/data-modeling/)
- [DynamoDB single-table design (DeBrie)](https://www.alexdebrie.com/posts/dynamodb-single-table/)
- [Designing Data-Intensive Applications](https://dataintensive.net/)
