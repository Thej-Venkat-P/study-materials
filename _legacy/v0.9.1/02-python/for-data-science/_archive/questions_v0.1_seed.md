<!-- kb_id: py-ds-interview | version: 1.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Python for DS
Levels: **Basic** · **Intermediate** · **Advanced** · **Stretch**
Cover answers, then use Self-check. Add new Qs at the bottom (append-only preferred).

### Q1. Series vs DataFrame?
**Level:** Basic  
**Tags:** pandas  
**Answer:** Series: 1D labeled array. DataFrame: 2D table of Series sharing an index.

**Self-check:** Create both in 2 lines.

### Q2. `loc` vs `iloc`?
**Level:** Basic  
**Tags:** pandas  
**Answer:** `loc` is label-based; `iloc` is integer position-based.

**Self-check:** Slice rows 0–2 two ways.

### Q3. Why are NumPy arrays faster than Python lists for numeric work?
**Level:** Intermediate  
**Tags:** numpy  
**Answer:** Homogeneous contiguous memory, vectorized C loops, less interpreter overhead, SIMD-friendly.

**Self-check:** Explain broadcasting with an example.

### Q4. Explain groupby.
**Level:** Intermediate  
**Tags:** pandas  
**Answer:** Split-apply-combine: split by keys, apply agg/transform/filter, combine results.

**Self-check:** Compute mean score per country with missing values.

### Q5. How do you speed up slow pandas code?
**Level:** Advanced  
**Tags:** performance  
**Answer:** Avoid row-wise `apply` when vectorized ops exist; categorical dtypes; query engine/PyArrow backend; chunking; push compute to SQL/Polars/Spark when data dwarfs RAM.

**Self-check:** Name a time you profiled and fixed a bottleneck.

<!-- superseded -->
