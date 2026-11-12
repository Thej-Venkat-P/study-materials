# 02.1 · Databases — SQL, NoSQL and design

> **Status: complete (2026-11-13).** All 17 lessons (6 with a companion lab), the 10 assignments and the interview bank are written, executed and checked; every lesson follows the [lesson format](../../README.md#how-lessons-work) and links to the next one.

The relational model, SQL from SELECT to window functions, normalization, indexes, transactions and concurrency, database design, NoSQL families and data modelling, replication and sharding, and SQL patterns for analytics. Assignments check your answers automatically, and the playbook links to more practice.

**Prerequisites:** [Python basics](../../01-python/README.md) for the notebooks (SQL itself is taught from zero).
**Format:** Notebooks run SQL on SQLite (bundled with Python); theory lessons are markdown with diagrams. Optional Postgres via Docker.

## How to work through this track

1. **SQL core (lessons 01–08).** Do each assignment right after its lesson: [A1](assignments/A1_select_filter_sort.ipynb) after 03, [A2](assignments/A2_aggregation.ipynb) after 04, [A3](assignments/A3_joins.ipynb) after 05, [A4](assignments/A4_subqueries_ctes.ipynb) after 06, [A5](assignments/A5_window_functions.ipynb) after 07, [A6](assignments/A6_ddl_constraints_upsert.ipynb) after 08.
2. **Design and internals (lessons 09–12).** [A7](assignments/A7_design_and_normalization.ipynb) after 09 and 12; [A8](assignments/A8_indexes_and_transactions_scenarios.ipynb) after 10 and 11.
3. **Beyond one SQL server (lessons 13–15).** [A10](assignments/A10_nosql_modeling.ipynb) after 13 and 14; lesson 15 leads into [system design](../../10-system-design/README.md).
4. **Analytics and interviews (lessons 16–17).** [A9](assignments/A9_analytics_capstone.ipynb) (the capstone) after 16; then lesson 17 and the [interview bank](interview.md).

**External practice plan.** After A6, start the pattern-based list in [lesson 17 § 5](17_sql_interview_playbook.ipynb) — three or four problems per pattern, a few per day. Warm up on [SQLBolt](https://sqlbolt.com/) or [SQLZoo](https://sqlzoo.net/) if the syntax still feels slow; use [PostgreSQL Exercises](https://pgexercises.com/) to practise the PostgreSQL dialect; finish with [LeetCode Top SQL 50](https://leetcode.com/studyplan/top-sql-50/) and [DataLemur](https://datalemur.com/) under a timer before interviews.

## Curriculum

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [What is a database](01_what_is_a_database.md) | Core | markdown | data vs information; files vs DBMS; concurrency, integrity, recovery; OLTP vs OLAP; landscape of database types with use cases | ready |
| 02 | [Relational model and keys](02_relational_model_and_keys.ipynb) | Core | notebook | tables/rows/columns; schema; NULL; super/candidate/primary/alternate/foreign/composite/surrogate keys; constraints (NOT NULL, UNIQUE, CHECK, FK actions); 1:1, 1:N and M:N (junction tables) | ready |
| 03 | [SQL basics select](03_sql_basics_select.ipynb) | Core | notebook | SELECT/FROM/WHERE; IN, BETWEEN, LIKE; IS NULL and three-valued logic; ORDER BY, LIMIT/OFFSET, DISTINCT; aliases; CASE; string/date/math functions | ready |
| 04 | [Aggregation and grouping](04_aggregation_and_grouping.ipynb) | Core | notebook | aggregates; GROUP BY; HAVING vs WHERE; COUNT(*) vs COUNT(col); logical query processing order; grouping pitfalls; ROLLUP/CUBE (Postgres note) | ready |
| 05 | [Joins](05_joins.ipynb) | Core | notebook | inner/left/right/full/cross/self joins; ON vs WHERE with LEFT JOIN; anti- and semi-joins; many-to-many row multiplication | ready |
| 06 | [Subqueries and CTEs](06_subqueries_and_ctes.ipynb) | Core | notebook | scalar/row/table subqueries; IN vs EXISTS; correlated subqueries; derived tables; WITH; recursive CTEs (org chart, category tree, series) | ready |
| 07 | [Window functions](07_window_functions.ipynb) | Core | notebook | OVER/PARTITION BY/ORDER BY; ROW_NUMBER/RANK/DENSE_RANK/NTILE; LAG/LEAD; running totals; moving averages; ROWS vs RANGE frames; FIRST/LAST_VALUE; top-N per group | ready |
| 08 | [Modifying data and DDL](08_modifying_data_and_ddl.ipynb) | Core | notebook | INSERT (multi-row, INSERT…SELECT); UPDATE/DELETE with subqueries; UPSERT (ON CONFLICT); CREATE/ALTER/DROP; types; views and materialized views (Postgres) | ready |
| 09 | [Normalization](09_normalization.md) · [lab](09_normalization_lab.ipynb) | Core | markdown + lab | insert/update/delete anomalies; functional dependencies; 1NF→2NF→3NF→BCNF decomposition of one messy table step by step; 4NF/5NF overview; denormalization; star/snowflake schemas | ready |
| 10 | [Indexes and query performance](10_indexes_and_query_performance.ipynb) | Core | notebook | how B-trees work; clustered vs secondary indexes; composite indexes and the leftmost prefix; covering indexes; selectivity; EXPLAIN QUERY PLAN / EXPLAIN ANALYZE; when indexes hurt; N+1 queries | ready |
| 11 | [Transactions and concurrency](11_transactions_and_concurrency.md) · [lab](11_transactions_and_concurrency_lab.ipynb) | Core | markdown + lab | ACID; commit/rollback; isolation levels; dirty read, non-repeatable read, phantom, lost update, write skew; 2PL vs MVCC; deadlocks; optimistic vs pessimistic locking | ready |
| 12 | [Database design case study](12_database_design_case_study.md) · [lab](12_database_design_case_study_lab.ipynb) | Core | markdown + lab | requirements → ERD → normalized schema → constraints → sample queries (e-commerce or library); design-review checklist | ready |
| 13 | [NoSQL fundamentals](13_nosql_fundamentals.md) · [lab](13_nosql_fundamentals_lab.ipynb) | Core | markdown + lab | why NoSQL; BASE vs ACID; CAP recap; key-value (Redis), document (MongoDB), wide-column (Cassandra), graph (Neo4j), search (Elasticsearch), time-series, vector (pgvector/Milvus); situational-fit table; polyglot persistence | ready |
| 14 | [NoSQL data modeling](14_nosql_data_modeling.md) · [lab](14_nosql_data_modeling_lab.ipynb) | Core | markdown + lab | access-pattern-first design; embedding vs referencing; partition and clustering keys; single-table design basics; duplication trade-offs; hot partitions | ready |
| 15 | [Replication sharding and scaling](15_replication_sharding_and_scaling.md) · [lab](15_replication_sharding_and_scaling_lab.ipynb) | Core | markdown + lab | read replicas; leader–follower, multi-leader, leaderless (quorums); replication lag and read-your-writes; range/hash/consistent-hash partitioning; rebalancing; connection pooling; caching in front of the DB → links to `10-system-design` | ready |
| 16 | [SQL for analytics patterns](16_sql_for_analytics_patterns.ipynb) | Core | notebook | top-N per group; dedupe; gaps and islands; rolling metrics; retention and cohorts; funnels; sessionization; pivots with CASE; median/percentiles; date spines; "never" questions via anti-joins | ready |
| 17 | [SQL interview playbook](17_sql_interview_playbook.ipynb) | Core | notebook | approach; traps (NULLs, duplicates, ties, integer division); study plan with external practice sets and a checklist | ready |

### assignments

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| A1 | [Select filter sort](assignments/A1_select_filter_sort.ipynb) | Core | notebook (assignment) | practice set with automatic answer checks | ready |
| A2 | [Aggregation](assignments/A2_aggregation.ipynb) | Core | notebook (assignment) | practice set with automatic answer checks | ready |
| A3 | [Joins](assignments/A3_joins.ipynb) | Core | notebook (assignment) | join practice with automatic answer checks | ready |
| A4 | [Subqueries CTEs](assignments/A4_subqueries_ctes.ipynb) | Core | notebook (assignment) | practice set with automatic answer checks | ready |
| A5 | [Window functions](assignments/A5_window_functions.ipynb) | Core | notebook (assignment) | practice set with automatic answer checks | ready |
| A6 | [DDL constraints upsert](assignments/A6_ddl_constraints_upsert.ipynb) | Core | notebook (assignment) | practice set with automatic answer checks | ready |
| A7 | [Design and normalization](assignments/A7_design_and_normalization.ipynb) | Core | notebook (written) | written practice with a model answer | ready |
| A8 | [Indexes and transactions scenarios](assignments/A8_indexes_and_transactions_scenarios.ipynb) | Core | notebook (assignment) | practice set with automatic answer checks | ready |
| A9 | [Analytics capstone](assignments/A9_analytics_capstone.ipynb) | Core | notebook (assignment) | practice set with automatic answer checks | ready |
| A10 | [NoSQL modeling](assignments/A10_nosql_modeling.ipynb) | Core | notebook (written) | written practice with a model answer | ready |

## Track files

- [`interview.md`](interview.md) — 58 interview questions in 8 groups (relational model → NoSQL and scaling) with collapsible answers, each linked to the lesson that teaches it
- [`data/build_shop_db.py`](data/build_shop_db.py) — builds the sample shop database used by lessons and assignments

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
