<!-- kb_id: cs-db-interview-v2 | version: 2.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Databases (Deep Bank)

**Count:** 52 · Levels: Basic → Stretch  
**Covers:** SQL↔NoSQL landscape, SQL fundamentals→windows, normalization, indexes, transactions, NoSQL families, replication/sharding/CAP.

> Tip: answer aloud in 60–90s, then write SQL on paper for practice tags.

### Q1. What is a DBMS? How is it different from a database?
**Level:** Basic  
**Tags:** concepts  
**Answer:** A database is the organized data; a DBMS is the software that stores, retrieves, secures, and manages concurrent access to that data (e.g., PostgreSQL).

**Self-check:** Name 3 responsibilities of a DBMS.

### Q2. SQL vs NoSQL — high-level differences?
**Level:** Basic  
**Tags:** sql-vs-nosql  
**Answer:** SQL/relational: tables, fixed schema, SQL joins, strong ACID focus. NoSQL: specialized models (doc/KV/column/graph), flexible schemas, often built for horizontal scale and specific access patterns. Modern systems blur lines (JSONB, transactions in document DBs).

**Self-check:** Give one workload for each.

### Q3. OLTP vs OLAP?
**Level:** Basic  
**Tags:** oltp-olap  
**Answer:** OLTP runs the product with many small transactions (normalized). OLAP/warehouses analyze with large scans/aggregations (often denormalized star schemas).

**Self-check:** Where do DS interviews live more?

### Q4. How do you choose a database technology?
**Level:** Intermediate  
**Tags:** choice  
**Answer:** Start from access patterns, consistency needs, scale/write rate, schema volatility, analytics needs, team ops skill. Prefer polyglot: system of record + cache + search + warehouse as needed.

**Self-check:** Walk through choosing for an e-commerce checkout.

### Q5. What are DDL, DML, DCL, TCL?
**Level:** Basic  
**Tags:** sql  
**Answer:** DDL: schema (CREATE/ALTER/DROP). DML: data (SELECT/INSERT/UPDATE/DELETE). DCL: permissions (GRANT/REVOKE). TCL: transactions (BEGIN/COMMIT/ROLLBACK).

**Self-check:** Classify CREATE INDEX and COMMIT.

### Q6. Explain SELECT ... FROM ... WHERE ... ORDER BY ... LIMIT.
**Level:** Basic  
**Tags:** select  
**Answer:** Project columns, choose table, filter rows, sort, cap rows. Logical order differs: WHERE before SELECT aliases; ORDER BY after.

**Self-check:** Why can’t WHERE use a SELECT alias in most engines?

### Q7. How do NULLs work in SQL?
**Level:** Basic  
**Tags:** null  
**Answer:** NULL means unknown/missing. Comparisons with = yield UNKNOWN. Use IS NULL / IS NOT NULL. Aggregates usually ignore NULL except COUNT(*).

**Self-check:** What does COUNT(email) vs COUNT(*) differ?

### Q8. IN vs BETWEEN vs LIKE?
**Level:** Basic  
**Tags:** where  
**Answer:** IN: membership in a list. BETWEEN: inclusive range. LIKE: pattern with % and _. Leading % prevents normal B-tree index use.

**Self-check:** Write a LIKE that uses an index prefix.

### Q9. GROUP BY vs HAVING?
**Level:** Basic  
**Tags:** groupby  
**Answer:** GROUP BY aggregates rows into groups. HAVING filters groups after aggregation; WHERE filters rows before.

**Self-check:** Filter categories with AVG(price)>100.

### Q10. What is CASE?
**Level:** Basic  
**Tags:** case  
**Answer:** Conditional expression returning values per row/group — like if/else in SELECT list or elsewhere.

**Self-check:** Bucket prices into premium/mid/budget.

### Q11. When is DISTINCT a smell?
**Level:** Intermediate  
**Tags:** distinct  
**Answer:** Sometimes needed; often hides a bad JOIN that duplicated rows. Prefer fixing join keys / using EXISTS.

**Self-check:** How can an INNER JOIN inflate counts?

### Q12. INNER vs LEFT JOIN?
**Level:** Basic  
**Tags:** join  
**Answer:** INNER returns matches only. LEFT returns all left rows plus matches; NULLs on right when missing.

**Self-check:** Find customers with no orders.

### Q13. What is an anti-join?
**Level:** Intermediate  
**Tags:** join  
**Answer:** Pattern returning rows in A with no match in B — typically LEFT JOIN ... WHERE B.key IS NULL or NOT EXISTS.

**Self-check:** Write both forms.

### Q14. Why can filtering a LEFT JOINed table in WHERE turn it into an INNER JOIN?
**Level:** Intermediate  
**Tags:** join  
**Answer:** Predicates on right columns reject NULL-extended rows, removing non-matches. Put filters in ON or handle NULLs.

**Self-check:** Show a broken vs fixed example.

### Q15. CROSS JOIN use cases?
**Level:** Intermediate  
**Tags:** join  
**Answer:** Cartesian product — generate combinations, calendar spines, parameter grids. Dangerous if unintentional.

**Self-check:** When is CROSS JOIN OK?

### Q16. Self join example?
**Level:** Intermediate  
**Tags:** join  
**Answer:** Join a table to itself — employee/manager, consecutive events, bill-of-materials.

**Self-check:** Write employee with manager name.

### Q17. How do you avoid double-counting with 1:many joins?
**Level:** Advanced  
**Tags:** join  
**Answer:** Aggregate in a subquery/CTE first, use EXISTS instead of JOIN when checking existence, or carefully GROUP BY grain.

**Self-check:** Revenue by customer without item-level duplication mistakes.

### Q18. Scalar vs correlated subquery?
**Level:** Intermediate  
**Tags:** subquery  
**Answer:** Scalar returns one value. Correlated references outer row and logically re-executes per outer row. Can be rewritten as joins/windows sometimes.

**Self-check:** Customers whose order count > overall average.

### Q19. EXISTS vs IN?
**Level:** Intermediate  
**Tags:** subquery  
**Answer:** EXISTS tests for presence of any row (short-circuit friendly). IN compares to a set. NOT IN + NULLs is a classic trap → prefer NOT EXISTS.

**Self-check:** Explain the NOT IN NULL trap.

### Q20. What is a CTE? Pros?
**Level:** Intermediate  
**Tags:** cte  
**Answer:** WITH name AS (query) defines a readable named result for the main query. Improves clarity; may be inlined by optimizer. Recursive CTEs walk hierarchies.

**Self-check:** When prefer CTE vs temp table?

### Q21. Explain recursive CTE structure.
**Level:** Advanced  
**Tags:** cte  
**Answer:** Anchor member UNION ALL recursive member selecting from the CTE until empty/limit. Used for org charts, graphs, date generation.

**Self-check:** Sketch org-chart query.

### Q22. What is a window function?
**Level:** Intermediate  
**Tags:** window  
**Answer:** Calculates across related rows defined by OVER(PARTITION BY ... ORDER BY ... frame) without collapsing rows like GROUP BY.

**Self-check:** Running total example.

### Q23. ROW_NUMBER vs RANK vs DENSE_RANK?
**Level:** Intermediate  
**Tags:** window  
**Answer:** ROW_NUMBER unique sequence. RANK skips numbers after ties. DENSE_RANK no gaps after ties.

**Self-check:** Top-N per group pattern.

### Q24. Name 3 interview problems solved with windows.
**Level:** Advanced  
**Tags:** window  
**Answer:** Running totals; top-N per group; dedupe keep latest; lag/lead deltas; sessionization by time gaps.

**Self-check:** Write dedupe SQL sketch.

### Q25. ROWS vs RANGE frames?
**Level:** Advanced  
**Tags:** window  
**Answer:** ROWS: physical peer row counts. RANGE: logical value peer groups (ties). Default frame often RANGE UNBOUNDED PRECEDING → CURRENT ROW with ORDER BY — know engine defaults.

**Self-check:** Why does SUM OVER sometimes surprise?

### Q26. What is 1NF?
**Level:** Basic  
**Tags:** normalization  
**Answer:** Atomic columns; no repeating groups/arrays-as-cells; consistent row grain.

**Self-check:** Fix a table with phone1/phone2.

### Q27. 2NF vs 3NF?
**Level:** Intermediate  
**Tags:** normalization  
**Answer:** 2NF: no partial dependency on composite key. 3NF: no transitive dependency of non-keys on non-keys.

**Self-check:** Normalize an invoice spreadsheet aloud.

### Q28. When denormalize?
**Level:** Intermediate  
**Tags:** normalization  
**Answer:** Read-heavy analytics, avoiding expensive joins, materializing aggregates — with clear update anomaly ownership (ETL).

**Self-check:** Star schema fact/dim.

### Q29. What does an index do? Tradeoffs?
**Level:** Basic  
**Tags:** index  
**Answer:** Speeds lookups/range/joins via side structure (B-tree/hash). Costs storage + slower writes + maintenance.

**Self-check:** When does an index hurt?

### Q30. Composite index column order?
**Level:** Intermediate  
**Tags:** index  
**Answer:** Leftmost prefix rule: (a,b,c) helps a; a,b; a,b,c — not b alone typically.

**Self-check:** Design index for WHERE country=? AND city=?.

### Q31. Why LIKE '%x' won’t use B-tree well?
**Level:** Intermediate  
**Tags:** index  
**Answer:** Leading wildcard prevents ordered prefix match. Prefer trailing wildcard, full-text search, or trigram indexes.

**Self-check:** Alternative for search?

### Q32. How do you diagnose a slow SQL query?
**Level:** Advanced  
**Tags:** index  
**Answer:** Reproduce, EXPLAIN/ANALYZE, check row estimates vs actual, missing indexes, implicit casts, SELECT *, N+1 app patterns, lock waits, outdated stats.

**Self-check:** Walk a case study.

### Q33. Explain ACID.
**Level:** Basic  
**Tags:** acid  
**Answer:** Atomicity, Consistency (constraints), Isolation, Durability of transactions.

**Self-check:** Map each letter to a failure it prevents.

### Q34. Dirty read vs phantom read?
**Level:** Intermediate  
**Tags:** isolation  
**Answer:** Dirty: read uncommitted. Phantom: new rows appear matching prior predicate under concurrency.

**Self-check:** Which isolation prevents dirty reads?

### Q35. Read Committed vs Serializable tradeoff?
**Level:** Advanced  
**Tags:** isolation  
**Answer:** RC: fewer locks/aborts, anomalies possible. Serializable: correctness under concurrency, more retries/latency.

**Self-check:** When must you use serializable?

### Q36. Name four NoSQL types with one example product each.
**Level:** Basic  
**Tags:** nosql  
**Answer:** Document MongoDB; Key-value Redis; Wide-column Cassandra; Graph Neo4j.

**Self-check:** One use case each.

### Q37. Document DB advantages & disadvantages?
**Level:** Intermediate  
**Tags:** nosql  
**Answer:** + nested flexible docs, fast load-by-id aggregates; − analytics joins awkward, denormalization consistency risk, governance needed.

**Self-check:** When avoid MongoDB?

### Q38. When Redis vs Postgres?
**Level:** Intermediate  
**Tags:** nosql  
**Answer:** Redis: ephemeral/hot path cache, sessions, rate limits, TTL. Postgres: system of record, joins, constraints. Often both.

**Self-check:** Is Redis alone OK for payments? Why/why not?

### Q39. Cassandra-style wide-column: when?
**Level:** Intermediate  
**Tags:** nosql  
**Answer:** Huge write throughput, query-known access by partition key, multi-DC availability. Bad for ad-hoc joins and wrong shard keys.

**Self-check:** Hot partition problem?

### Q40. Graph DB: when?
**Level:** Intermediate  
**Tags:** nosql  
**Answer:** Deep relationship traversal (fraud, social, knowledge graphs). Overkill for shallow FK joins.

**Self-check:** Fraud 3-hop example.

### Q41. What is polyglot persistence?
**Level:** Advanced  
**Tags:** nosql  
**Answer:** Using multiple specialized stores in one architecture (SQL + cache + search + vector). Match tool to access pattern.

**Self-check:** Sketch e-commerce polyglot.

### Q42. ACID vs BASE — useful framing?
**Level:** Advanced  
**Tags:** nosql  
**Answer:** ACID for transactional correctness. BASE historical NoSQL slogan (availability + eventual consistency). Prefer speaking tunable consistency & failure modes.

**Self-check:** Likes counter vs bank transfer.

### Q43. Replication vs sharding?
**Level:** Intermediate  
**Tags:** replication  
**Answer:** Replication copies data for HA/read scale. Sharding splits data across nodes for write/storage scale.

**Self-check:** Can you use both?

### Q44. What is replica lag? Product impact?
**Level:** Intermediate  
**Tags:** replication  
**Answer:** Follower behind primary → stale reads. Breaks read-your-writes unless sticky sessions or read-from-primary after write.

**Self-check:** Checkout example.

### Q45. How choose a shard key?
**Level:** Advanced  
**Tags:** sharding  
**Answer:** High cardinality, even access, aligns with query filters, avoids hot keys, minimizes cross-shard transactions.

**Self-check:** Multi-tenant SaaS key?

### Q46. Explain CAP practically.
**Level:** Advanced  
**Tags:** cap  
**Answer:** Under partition, trade consistency vs availability while remaining partition-tolerant. Real systems soften with quorums/tunable consistency.

**Self-check:** Where would you choose C over A?

### Q47. Design storage for a Twitter-like feed.
**Level:** Stretch  
**Tags:** design  
**Answer:** Discuss fan-out on write vs read, shard by user_id, cache timelines, eventual consistency for likes, SQL for users, wide-column/KV for feed, search separate — state tradeoffs.

**Self-check:** Bottleneck when a celebrity posts?

### Q48. Would you store RAG chunks in Postgres or a vector DB?
**Level:** Stretch  
**Tags:** design  
**Answer:** Either/hybrid: Postgres+pgvector for moderate scale & transactional metadata; dedicated vector DB for huge ANN search. Always keep source-of-truth docs + ACLs.

**Self-check:** What metadata must accompany vectors?

### Q49. Write SQL: total shipped revenue by country.
**Level:** Intermediate  
**Tags:** sql-practice  
**Answer:** Join customers→orders→items; filter shipped; GROUP BY country; SUM(qty*unit_price).

**Self-check:** Done without looking at sandbox?

### Q50. Write SQL: products never ordered.
**Level:** Intermediate  
**Tags:** sql-practice  
**Answer:** LEFT JOIN order_items WHERE order_id IS NULL, or NOT EXISTS.

**Self-check:** Both forms.

### Q51. Write SQL: for each customer, their latest shipped order total.
**Level:** Advanced  
**Tags:** sql-practice  
**Answer:** Compute order totals CTE; ROW_NUMBER partition by customer order by date desc; filter rn=1; or DISTINCT ON (Postgres).

**Self-check:** Explain window approach.

### Q52. Detect duplicate emails keeping lowest customer_id.
**Level:** Advanced  
**Tags:** sql-practice  
**Answer:** GROUP BY email HAVING COUNT(*)>1; or window rn and delete rn>1 pattern.

**Self-check:** Production-safe dedupe steps?
