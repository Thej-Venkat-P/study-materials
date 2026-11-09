<!-- kb_id: ds-wrangle-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — Data Wrangling

**Style:** beginner-detailed · **Count:** 10

Beginner-detailed bank for Data Wrangling.

### Q1. What is tidy data?
**Level:** Basic  
**Tags:** tidy

**Terms to know:**
- **Tidy data:** Variables in columns, observations in rows.

**Answer:**
Consistent shape makes filtering/grouping/plotting simpler.

**Example:**
one row per order line

**Self-check:** Fix a column holding 'city|zip'.

### Q2. Why check counts after merge?
**Level:** Basic  
**Tags:** joins

**Terms to know:**
- **Fanout:** One-to-many join multiplies rows.

**Answer:**
Duplicate keys explode rows and inflate sums.

**Example:**
customer with 3 orders → 3 rows after join

**Self-check:** How detect unexpected fanout?

### Q3. melt vs pivot?
**Level:** Intermediate  
**Tags:** reshape

**Terms to know:**
- **melt:** Wide to long.
- **pivot_table:** Long to wide with aggregation.

**Answer:**
melt for tidy; pivot_table when you need a matrix and must aggregate duplicates.

**Example:**
years as columns → melt to year,value

**Self-check:** When pivot fails without agg?

### Q4. groupby transform vs agg?
**Level:** Intermediate  
**Tags:** groupby

**Terms to know:**
- **agg:** Reduce to one row per group.
- **transform:** Same shape, group-wise values.

**Answer:**
transform for 'value / group mean' style features.

**Example:**
z-score within country

**Self-check:** Which keeps original row count?

### Q5. How handle time zones?
**Level:** Advanced  
**Tags:** time

**Terms to know:**
- **UTC:** Coordinated Universal Time — good storage default.

**Answer:**
Store UTC; convert for display; beware DST.

**Example:**
ts.tz_localize('UTC')

**Self-check:** Why localize vs convert?

### Q6. Categorical dtype why?
**Level:** Intermediate  
**Tags:** dtypes

**Terms to know:**
- **Categorical:** pandas dtype storing repeated labels efficiently.

**Answer:**
Saves memory and can speed groupbys for low-cardinality strings.

**Example:**
astype('category')

**Self-check:** When not to use?

### Q7. Explode nested lists?
**Level:** Intermediate  
**Tags:** nested

**Terms to know:**
- **explode:** Turn list-like values into multiple rows.

**Answer:**
Useful after parsing JSON arrays into rows for analysis.

**Example:**
tags ['a','b'] → two rows

**Self-check:** How avoid double counting after explode?

### Q8. Dedup strategy?
**Level:** Intermediate  
**Tags:** quality

**Terms to know:**
- **drop_duplicates:** Remove duplicate rows by key.

**Answer:**
Define business key; choose keep first/last; investigate why duplicates exist.

**Example:**
subset=['order_id']

**Self-check:** Hard delete vs quarantine?

### Q9. Null-safe joins?
**Level:** Advanced  
**Tags:** joins

**Terms to know:**
- **NULL:** Unknown; NULL keys don't match in SQL joins.

**Answer:**
Missing keys drop out of inner joins; coalesce carefully.

**Example:**
left join then filter

**Self-check:** How find unmatched keys?

### Q10. Pipeline reproducibility?
**Level:** Advanced  
**Tags:** process

**Terms to know:**
- **Determinism:** Same input → same output.

**Answer:**
Fix seeds, versions, document transforms, test with golden files.

**Example:**
assert frame equals golden

**Self-check:** What breaks determinism?

