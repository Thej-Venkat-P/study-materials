<!-- kb_id: cs-db-readme | version: 5.0 -->

# Databases — Curriculum

**Style:** gold template (module folders + teaching notebooks)  
**Sandbox:** [`lessons/sql_sandbox.py`](lessons/sql_sandbox.py) (SQLite). Docker Postgres: see [`docker/README.md`](../../docker/README.md).

## Research basis

Common SQL teaching order (SQLBolt / Mode Analytics / uni DB intros):  
concepts & relational model → **SELECT** → **JOIN** → **GROUP BY** → subqueries/**CTE** → **window functions** → indexes/transactions → SQL vs NoSQL landscape.

## Curriculum map

| # | Module | Focus |
|---|--------|-------|
| 01 | [`01_what_is_a_database`](lessons/01_what_is_a_database/) | DBMS why |
| 02 | [`02_relational_model_and_keys`](lessons/02_relational_model_and_keys/) | PK/FK schema |
| 03 | [`03_select_where_order_limit`](lessons/03_select_where_order_limit/) | SELECT basics |
| 04 | [`04_joins`](lessons/04_joins/) | INNER/LEFT |
| 05 | [`05_aggregations_groupby`](lessons/05_aggregations_groupby/) | Aggregates |
| 06 | [`06_subqueries_ctes`](lessons/06_subqueries_ctes/) | Subqueries & CTE |
| 07 | [`07_window_functions`](lessons/07_window_functions/) | Windows |
| 08 | [`08_indexes_transactions_intro`](lessons/08_indexes_transactions_intro/) | Indexes & ACID |
| 09 | [`09_sql_vs_nosql_landscape`](lessons/09_sql_vs_nosql_landscape/) | Landscape |

Interview: [`interview/questions.md`](interview/questions.md)
