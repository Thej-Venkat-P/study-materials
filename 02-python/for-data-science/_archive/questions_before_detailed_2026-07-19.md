<!-- kb_id: py-ds-interview-v2 | version: 2.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Python for Data Science

**Count:** 25

### Q1. Why NumPy faster than lists?
**Level:** Basic  
**Tags:** np  
**Answer:** Typed contiguous memory + vectorized C loops.

**Self-check:** dtype importance?

### Q2. Broadcasting rules?
**Level:** Basic  
**Tags:** broadcast  
**Answer:** Align dims right; size 1 stretches; else error.

**Self-check:** Example add.

### Q3. Series vs DataFrame?
**Level:** Basic  
**Tags:** series  
**Answer:** 1D labeled vs 2D columns of Series.

**Self-check:** Index role?

### Q4. loc vs iloc?
**Level:** Basic  
**Tags:** loc  
**Answer:** Label vs position.

**Self-check:** Slice inclusive differences?

### Q5. groupby mechanics?
**Level:** Intermediate  
**Tags:** groupby  
**Answer:** Split-apply-combine; agg vs transform vs filter.

**Self-check:** transform use?

### Q6. merge how= options?
**Level:** Intermediate  
**Tags:** merge  
**Answer:** inner/left/right/outer; validate 1:1 etc.

**Self-check:** Fanout detect?

### Q7. isna handling?
**Level:** Intermediate  
**Tags:** null  
**Answer:** isna/fillna/dropna/interpolate — method depends.

**Self-check:** groupby dropna?

### Q8. View vs copy warnings?
**Level:** Advanced  
**Tags:** view  
**Answer:** Chained assignment SettingWithCopy; use .loc assign / copy explicitly.

**Self-check:** Fix pattern?

### Q9. Speed up pandas?
**Level:** Advanced  
**Tags:** perf  
**Answer:** Vectorize, categoricals, avoid apply, numba/polars, SQL pushdown.

**Self-check:** Profile?

### Q10. MultiIndex?
**Level:** Intermediate  
**Tags:** multi  
**Answer:** Hierarchical index for panel data; stack/unstack.

**Self-check:** When avoid?

### Q11. read_csv tips?
**Level:** Basic  
**Tags:** read  
**Answer:** dtype, parse_dates, usecols, chunksize, na_values.

**Self-check:** Memory blow?

### Q12. Rolling/expanding?
**Level:** Advanced  
**Tags:** window  
**Answer:** Time/series window stats — align carefully.

**Self-check:** center=True?

### Q13. Categorical dtype benefits?
**Level:** Intermediate  
**Tags:** cat  
**Answer:** Less memory, faster groupby, ordered cats.

**Self-check:** vs string?

### Q14. PyArrow backend?
**Level:** Stretch  
**Tags:** arrow  
**Answer:** Faster I/O & some ops; evolving pandas 2.x.

**Self-check:** When enable?

### Q15. pivot vs pivot_table?
**Level:** Intermediate  
**Tags:** pivot  
**Answer:** pivot no agg; pivot_table aggregates duplicates.

**Self-check:** melt reverse?

### Q16. Time zone handling?
**Level:** Advanced  
**Tags:** time  
**Answer:** Prefer UTC store; localize/convert carefully.

**Self-check:** DST bugs?

### Q17. axis=0 vs 1?
**Level:** Basic  
**Tags:** axis  
**Answer:** 0 index/rows direction for many ops; 1 columns — verify docs.

**Self-check:** drop column?

### Q18. When apply OK?
**Level:** Intermediate  
**Tags:** apply  
**Answer:** Complex row logic last resort; often slower.

**Self-check:** Alternatives?

### Q19. map/applymap/replace?
**Level:** Advanced  
**Tags:** map  
**Answer:** Series map; elementwise frame (map in new pandas); replace values.

**Self-check:** dict map?

### Q20. Why Polars?
**Level:** Stretch  
**Tags:** polars  
**Answer:** Lazy optimized queries, parallelism, less memory sometimes.

**Self-check:** When stick pandas?

### Q21. duplicated/drop_duplicates?
**Level:** Intermediate  
**Tags:** dup  
**Answer:** Detect/remove; subset+keep first/last.

**Self-check:** Near duplicates?

### Q22. DataFrame.eval/query?
**Level:** Advanced  
**Tags:** eval  
**Answer:** Numexpr accelerated expressions sometimes.

**Self-check:** Security?

### Q23. shape/head/info/describe?
**Level:** Basic  
**Tags:** shape  
**Answer:** EDA first looks.

**Self-check:** memory_usage?

### Q24. reindex vs reset_index?
**Level:** Intermediate  
**Tags:** reindex  
**Answer:** Align to new labels vs turn index into column.

**Self-check:** fill?

### Q25. Method chaining style?
**Level:** Advanced  
**Tags:** style  
**Answer:** Readable pipelines with assign/pipe — avoid opaque chains.

**Self-check:** pipe use?

