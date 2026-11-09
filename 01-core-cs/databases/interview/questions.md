<!-- kb_id: cs-db-interview-v3 | version: 3.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Databases

**Style:** beginner-detailed answers (define terms → explain → example)  
**Count:** 13

Covers SQL from zero, joins/subqueries/windows, normalization, indexes, transactions, NoSQL families, and scale-out.

### Q1. What is a database, and what is a DBMS?
**Level:** Basic  
**Tags:** concepts

**Terms to know:**
- **Database:** An organized collection of data stored for easy access and management.
- **DBMS:** Database Management System — software that stores, retrieves, updates, secures, and coordinates access to the database (examples: PostgreSQL, MySQL, MongoDB).

**Answer:**
A database is the data itself (customers, orders, events). A DBMS is the program that manages that data safely when many users query it at once. Without a DBMS you might keep CSV files, but you would lack strong concurrency control, indexes for fast search, transactions, backups, and access control. In interviews, saying 'Postgres is a DBMS managing relational databases' shows you know the distinction.

**Example:**
Your phone contacts app shows a database of people; SQLite on the phone is often the DBMS behind it.

**Self-check:** Name three jobs a DBMS does that a folder of CSV files does not.

### Q2. What is the difference between SQL and NoSQL databases?
**Level:** Basic  
**Tags:** sql-vs-nosql

**Terms to know:**
- **SQL / relational database:** Stores data in tables (rows/columns) and is queried with SQL. Relationships use keys.
- **NoSQL:** Umbrella term for non-tabular or specialized stores: document, key-value, wide-column, graph, etc.
- **Schema:** The agreed structure of data (columns/types). Relational DBs usually enforce schema; many NoSQL systems are more flexible.

**Answer:**
Relational/SQL databases organize data into tables with a defined schema and let you join related tables with SQL. They traditionally emphasize ACID transactions and consistency. NoSQL systems optimize for particular access patterns and often scale horizontally more naturally, sometimes with more flexible documents or simpler key lookups. In 2026 the line is blurry (Postgres has JSON; MongoDB has transactions), so choose based on access patterns and consistency needs—not buzzwords.

**Example:**
Bank transfers → usually relational SQL for strong consistency. Session cache → Redis key-value. Product catalog with varying attributes → document store can fit.

**Self-check:** Give one workload that fits SQL and one that fits a document DB, and say why.

### Q3. Explain SELECT, FROM, WHERE, ORDER BY, and LIMIT as if to a beginner.
**Level:** Basic  
**Tags:** sql

**Terms to know:**
- **SELECT:** Which columns (or expressions) you want back.
- **FROM:** Which table those columns come from.
- **WHERE:** Which rows to keep (filter before grouping).
- **ORDER BY:** How to sort the result.
- **LIMIT:** Maximum number of rows to return.

**Answer:**
SQL is declarative: you describe the result you want. Start FROM a table, keep only rows matching WHERE, choose columns with SELECT, sort with ORDER BY, and optionally LIMIT how many rows you see. Important detail: WHERE cannot use column aliases defined in SELECT in most engines, because logically filtering happens before the final select list is built.

**Example:**
```sql
SELECT name, price
FROM products
WHERE price > 100
ORDER BY price DESC
LIMIT 5;
```
Means: from products, keep expensive ones, show name/price, highest first, only top 5.

**Self-check:** Write a query for the 3 cheapest Furniture products.

### Q4. What is NULL in SQL, and why is `= NULL` wrong?
**Level:** Basic  
**Tags:** null

**Terms to know:**
- **NULL:** Marker for missing/unknown value — not the same as 0 or empty string.
- **Three-valued logic:** SQL expressions can be TRUE, FALSE, or UNKNOWN.

**Answer:**
NULL means 'unknown/missing'. Comparing with `=` yields UNKNOWN, not TRUE, so `WHERE col = NULL` filters nothing useful. Use `IS NULL` / `IS NOT NULL`. Aggregates usually ignore NULLs, except `COUNT(*)` counts rows regardless of NULLs while `COUNT(col)` counts non-NULL values of col.

**Example:**
`COUNT(*)` on 5 rows with 2 NULL emails is 5; `COUNT(email)` is 3.

**Self-check:** Explain COUNT(*) vs COUNT(email) with an example table.

### Q5. What is GROUP BY and how is HAVING different from WHERE?
**Level:** Basic  
**Tags:** groupby

**Terms to know:**
- **Aggregate function:** Summarizes many rows into one value: COUNT, SUM, AVG, MIN, MAX.
- **GROUP BY:** Splits rows into groups (e.g., per category) and aggregates each group.
- **HAVING:** Filter applied to groups after aggregation.

**Answer:**
WHERE filters individual rows before they are grouped. GROUP BY forms groups and computes aggregates per group. HAVING filters those group results. So 'categories whose average price > 100' must use HAVING AVG(price) > 100, not WHERE AVG(price) > 100 (illegal in standard SQL).

**Example:**
```sql
SELECT category, AVG(price) AS avg_price
FROM products
GROUP BY category
HAVING AVG(price) > 100;
```

**Self-check:** Filter to categories with at least 2 products.

### Q6. Explain INNER JOIN vs LEFT JOIN with a business example.
**Level:** Basic  
**Tags:** join

**Terms to know:**
- **JOIN:** Combine rows from two tables based on a related column (usually keys).
- **INNER JOIN:** Only keep rows that match in both tables.
- **LEFT JOIN:** Keep all rows from the left table; fill right-side columns with NULL when no match.
- **Primary key / Foreign key:** PK uniquely identifies a row; FK points to a PK in another table.

**Answer:**
Joins stitch related tables. INNER JOIN customers↔orders returns only customers who have orders. LEFT JOIN customers↔orders returns every customer; those without orders show NULL order fields—perfect for finding inactive customers (`WHERE order_id IS NULL`).

**Example:**
Customer 'Newbie' with no orders appears in LEFT JOIN with NULL order_id, but disappears from INNER JOIN.

**Self-check:** Write SQL to list customers who never ordered (anti-join).

### Q7. What is a subquery? What is a correlated subquery?
**Level:** Intermediate  
**Tags:** subquery

**Terms to know:**
- **Subquery:** A query nested inside another query.
- **Scalar subquery:** Subquery that returns a single value.
- **Correlated subquery:** Inner query that references columns from the outer query; conceptually runs per outer row.

**Answer:**
Subqueries let you break logic into nested steps: e.g., compare each product price to (SELECT AVG(price) FROM products). A correlated subquery depends on the current outer row—like 'orders whose total is above that same customer's average'. They can be powerful but sometimes slower; often rewriteable with joins or window functions.

**Example:**
`WHERE customer_id IN (SELECT customer_id FROM orders WHERE status='shipped')` is a non-correlated IN subquery.

**Self-check:** Rewrite an IN subquery using EXISTS and explain why NOT IN + NULL is dangerous.

### Q8. What are CTEs and window functions, and why do DS interviews love them?
**Level:** Intermediate  
**Tags:** cte,window

**Terms to know:**
- **CTE:** Common Table Expression — a named temporary result defined with WITH, readable for multi-step SQL.
- **Window function:** Calculation across related rows that does NOT collapse rows the way GROUP BY does.
- **PARTITION BY:** Defines groups inside a window (like groupby keys) while keeping detail rows.

**Answer:**
CTEs make complex SQL readable: WITH step1 AS (...), step2 AS (...) SELECT ... Window functions like ROW_NUMBER, RANK, SUM() OVER (...) compute rankings, running totals, and 'top N per group' while keeping each row visible. GROUP BY would smash rows into one per group; windows add analytic columns beside the details. These patterns dominate analytics interview SQL.

**Example:**
Running revenue per customer: `SUM(amount) OVER (PARTITION BY customer_id ORDER BY order_date)`.

**Self-check:** Explain ROW_NUMBER vs RANK vs DENSE_RANK with a tied-price example.

### Q9. Explain normalization (1NF–3NF) and when you denormalize.
**Level:** Intermediate  
**Tags:** normalization

**Terms to know:**
- **Normalization:** Designing table structures to reduce redundancy and update anomalies.
- **1NF:** Atomic values; no repeating groups in a cell.
- **2NF:** No partial dependency on part of a composite key.
- **3NF:** No transitive dependency of non-key columns on other non-key columns.
- **Denormalization:** Intentionally adding redundancy for read speed.

**Answer:**
Normalization splits messy spreadsheets into clean related tables so you update a fact once. 1NF forbids lists-in-cells. 2NF/3NF remove bad dependencies that cause anomalies. Analytical warehouses often denormalize into star schemas because they prioritize fast scans over write elegance. OLTP apps usually stay more normalized.

**Example:**
Storing city with every order duplicates data; a customers table stores city once.

**Self-check:** Normalize an invoice with customer address repeated on every line item.

### Q10. What is an index? What are the tradeoffs?
**Level:** Intermediate  
**Tags:** index

**Terms to know:**
- **Index:** A side data structure (often a B-tree) that helps the DBMS find rows faster without scanning the whole table.
- **Full table scan:** Reading every row — fine for small tables, expensive for large ones.
- **EXPLAIN:** Command showing the planned query execution strategy.

**Answer:**
Indexes speed lookups and joins on columns you filter/sort by, at the cost of extra storage and slower writes (indexes must update). Composite index column order matters (leftmost prefix). Leading-wildcard LIKE '%x' usually cannot use a normal B-tree efficiently. Use EXPLAIN to verify the optimizer uses your index.

**Example:**
Index on `orders(customer_id, order_date)` helps 'orders for customer 7 in January'.

**Self-check:** When would adding an index make a write-heavy system worse?

### Q11. Explain ACID and name isolation anomalies.
**Level:** Intermediate  
**Tags:** acid

**Terms to know:**
- **Transaction:** A group of operations that should succeed or fail as one unit.
- **ACID:** Atomicity, Consistency, Isolation, Durability — reliability properties of transactions.
- **Dirty read:** Reading data from another transaction that has not committed yet.
- **Phantom read:** Re-running a query returns new rows matching the same predicate because another transaction inserted them.

**Answer:**
Atomicity: all-or-nothing. Consistency: constraints remain valid. Isolation: concurrent transactions don’t interfere unchecked. Durability: committed data survives crashes. Isolation levels trade strictness for performance. Know dirty vs non-repeatable vs phantom reads and that stronger isolation can mean more locks/retries.

**Example:**
Transfer $100: debit A and credit B must both commit or both roll back (atomicity).

**Self-check:** Which anomaly does Read Committed still allow?

### Q12. Compare document, key-value, wide-column, and graph databases.
**Level:** Intermediate  
**Tags:** nosql

**Terms to know:**
- **Document DB:** Stores JSON-like documents (e.g., MongoDB).
- **Key-value DB:** GET/SET by key (e.g., Redis).
- **Wide-column DB:** Partitioned wide rows optimized for huge scale writes (e.g., Cassandra).
- **Graph DB:** Nodes and relationships as first-class (e.g., Neo4j).

**Answer:**
Document stores fit nested evolving objects loaded by id. Key-value fits ultra-fast simple lookups/caching/sessions. Wide-column fits massive write throughput with query-known access patterns. Graph fits deep relationship traversals (fraud, social). Most real systems are polyglot: SQL for system of record + Redis cache + search + warehouse.

**Example:**
Rate limiting counters in Redis; payment ledger in Postgres; friend-of-friend in a graph DB.

**Self-check:** Pick a store for IoT telemetry write firehose and justify.

### Q13. Replication vs sharding? What is CAP in practice?
**Level:** Advanced  
**Tags:** scale

**Terms to know:**
- **Replication:** Copying the same data to multiple nodes for availability and read scale.
- **Sharding:** Splitting data across nodes by a shard key for write/storage scale.
- **CAP theorem:** Under network partition, you cannot simultaneously have perfect Consistency and Availability while remaining Partition-tolerant.
- **Replica lag:** Follower/replica is behind the primary — reads may be stale.

**Answer:**
Replication copies; sharding splits. You often do both. CAP is a reminder that during network splits, distributed systems must degrade either consistency or availability. Real databases offer tunable consistency (quorums). For product design: choose strong consistency for money movement; eventual may be OK for like counts.

**Example:**
Primary-replica Postgres for reads; shard multi-tenant data by tenant_id.

**Self-check:** What goes wrong if you shard by a hot celebrity user_id?

### Q14. What is OLTP vs OLAP?
**Level:** Intermediate  
**Tags:** architecture

**Terms to know:**
- **OLTP:** Online Transaction Processing — running the live product (orders, payments) with many small reads/writes.
- **OLAP:** Online Analytical Processing — analyzing large amounts of historical data (dashboards, warehouses).

**Answer:**
OLTP systems keep the business running day-to-day and usually prefer normalized schemas and fast point lookups/transactions. OLAP/warehouse systems answer analytical questions with big scans and aggregations; they often use denormalized star schemas and columnar formats. Data scientists spend a lot of time in OLAP SQL even when application databases are OLTP.

**Example:**
Postgres taking checkout payments (OLTP) → nightly sync into BigQuery/Snowflake for weekly retention analysis (OLAP).

**Self-check:** Where would window functions show up more—OLTP or OLAP workloads?

### Q15. Explain EXISTS vs IN for beginners.
**Level:** Intermediate  
**Tags:** subquery

**Terms to know:**
- **EXISTS:** Returns true if a subquery produces any row.
- **IN:** Checks whether a value appears in a list/set of values from a subquery.

**Answer:**
Both can express “customers who have shipped orders.” EXISTS stops when it finds one matching row and is often clearer for correlated “has any” checks. IN compares membership in a set. A famous trap: `NOT IN` with NULLs in the subquery can make the whole condition unknown, filtering out everything unexpectedly—prefer `NOT EXISTS` for anti-joins.

**Example:**
`WHERE EXISTS (SELECT 1 FROM orders o WHERE o.customer_id=c.customer_id AND o.status='pending')`

**Self-check:** Write customers with no orders using NOT EXISTS.

### Q16. What is a star schema?
**Level:** Intermediate  
**Tags:** warehouse

**Terms to know:**
- **Fact table:** Central table of measurable events (sales lines) with foreign keys and metrics.
- **Dimension table:** Descriptive attributes (customer, product, date).

**Answer:**
A star schema is a warehouse design: a large fact table in the center pointing to dimension tables. It is intentionally denormalized for analytic speed and simpler mental joins (fact ↔ dims) compared to highly normalized OLTP schemas.

**Example:**
`fact_sales(date_key, customer_key, product_key, qty, amount)` + `dim_product(product_key, category, brand)`.

**Self-check:** Why might analysts prefer star schemas over 3NF for dashboards?

### Q17. How do you debug a slow SQL query?
**Level:** Advanced  
**Tags:** performance

**Terms to know:**
- **Query plan:** The DBMS strategy for executing SQL (scan vs index, join order).
- **Cardinality estimate:** Optimizer’s guess of how many rows each step returns.

**Answer:**
Reproduce the slowness, then inspect the plan (`EXPLAIN`/`EXPLAIN ANALYZE`). Check for sequential scans on huge tables, missing indexes, wrong join types, selective filters applied late, implicit type casts preventing index use, and outdated statistics. Also check application issues (N+1 queries). Fix with indexes, query rewrites, better filters, or materialized summaries—measure after each change.

**Example:**
`WHERE YEAR(order_date)=2024` may block index use; prefer a range on `order_date`.

**Self-check:** Name three plan red flags.

### Q18. What is BASE vs ACID (without slogans only)?
**Level:** Advanced  
**Tags:** consistency

**Terms to know:**
- **ACID:** Transaction reliability properties common in classic RDBMS.
- **BASE:** Older NoSQL slogan: Basically Available, Soft state, Eventual consistency.

**Answer:**
ACID emphasizes correctness of multi-step updates. Many distributed NoSQL systems historically relaxed immediate consistency to stay available under partitions, converging later (eventual consistency). Modern systems often provide tunable consistency instead of a hard binary. In interviews, prefer concrete statements: “This counter can be briefly stale” vs “This transfer must be atomic.”

**Example:**
Like counts can be eventually consistent; ledger balances usually cannot.

**Self-check:** Pick consistency for password reset tokens vs Instagram like counts.
