<!-- kb_id: py-ds-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — Python for DS

**Style:** beginner-detailed · **Count:** 10

NumPy/pandas.

### Q1. Why NumPy faster than lists?
**Level:** Basic  
**Tags:** numpy

**Terms to know:**
- **ndarray:** Typed contiguous N-D array.

**Answer:**
Homogeneous typed memory + vectorized C loops beat Python object lists for numeric work.

**Example:**
a*2 on array

**Self-check:** What is broadcasting?

### Q2. Series vs DataFrame?
**Level:** Basic  
**Tags:** pandas

**Terms to know:**
- **Series:** 1D labeled array.
- **DataFrame:** 2D table of Series.

**Answer:**
Series one column; DataFrame many columns sharing an index.

**Example:**
df['age'] is Series

**Self-check:** What is an Index?

### Q3. loc vs iloc?
**Level:** Basic  
**Tags:** select

**Terms to know:**
- **loc:** Label-based selection.
- **iloc:** Integer position-based.

**Answer:**
loc uses labels; iloc uses positions—mixing them causes bugs.

**Example:**
df.loc[0,'a'] vs df.iloc[0,0]

**Self-check:** Inclusive slice difference?

### Q4. groupby meaning?
**Level:** Intermediate  
**Tags:** groupby

**Terms to know:**
- **Split-apply-combine:** Groupby mental model.

**Answer:**
Split by keys, apply agg/transform/filter, combine results.

**Example:**
mean score by country

**Self-check:** transform vs agg?

### Q5. merge fanout?
**Level:** Intermediate  
**Tags:** merge

**Terms to know:**
- **Fanout:** Row multiplication from 1:many join.

**Answer:**
Always count before/after; use validate=; duplicates inflate sums.

**Example:**
one customer three orders

**Self-check:** How detect?

### Q6. Handling NaNs?
**Level:** Intermediate  
**Tags:** missing

**Terms to know:**
- **NaN:** Not a Number missing marker in floats.

**Answer:**
isna/fillna/dropna depending on meaning; don't impute blindly.

**Example:**
fillna median

**Self-check:** groupby dropna default?

### Q7. Avoid apply when?
**Level:** Advanced  
**Tags:** perf

**Terms to know:**
- **Vectorization:** Operate on whole arrays/columns.

**Answer:**
Row-wise Python apply is slow; prefer vectorized ops or numba/polars/SQL.

**Example:**
df['c']=df['a']+df['b']

**Self-check:** When apply OK?

### Q8. Categorical dtype?
**Level:** Intermediate  
**Tags:** dtype

**Terms to know:**
- **Categorical:** Efficient dtype for repeated labels.

**Answer:**
Less memory, faster groupby for low-cardinality strings.

**Example:**
astype('category')

**Self-check:** High cardinality problem?

### Q9. SettingWithCopy warning?
**Level:** Advanced  
**Tags:** gotcha

**Terms to know:**
- **Chained assignment:** df[][] = value patterns.

**Answer:**
May modify a copy not the original—use .loc assignment.

**Example:**
df.loc[mask,'col']=1

**Self-check:** How verify change stuck?

### Q10. Push compute to SQL when?
**Level:** Advanced  
**Tags:** arch

**Terms to know:**
- **Pushdown:** Filter/aggregate in DB.

**Answer:**
Data bigger than RAM or already in warehouse—don't pull everything to pandas.

**Example:**
GROUP BY in warehouse

**Self-check:** When pandas still wins?

