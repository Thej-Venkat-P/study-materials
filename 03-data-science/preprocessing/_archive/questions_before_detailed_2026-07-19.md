<!-- kb_id: ds-prep-interview-v2 | version: 2.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Preprocessing

**Count:** 25

### Q1. Missing data strategies?
**Level:** Basic  
**Tags:** miss  
**Answer:** Drop, impute, indicator, model — based on mechanism & rate.

**Self-check:** Median vs mean?

### Q2. MCAR vs MAR vs MNAR?
**Level:** Intermediate  
**Tags:** mcar  
**Answer:** MCAR random; MAR depends on observed; MNAR depends on missing value itself.

**Self-check:** MNAR hard why?

### Q3. Give 5 leakage examples.
**Level:** Intermediate  
**Tags:** leak  
**Answer:** Target encode full data; scale all rows; random split time series; duplicate IDs; post-outcome features.

**Self-check:** How catch?

### Q4. High cardinality encoding?
**Level:** Intermediate  
**Tags:** enc  
**Answer:** Hash, target+CV, embeddings, group rare.

**Self-check:** One-hot blowup?

### Q5. Target encoding safely?
**Level:** Advanced  
**Tags:** targetenc  
**Answer:** Out-of-fold encodings; smoothing; never use test labels.

**Self-check:** Why leakagey?

### Q6. When scale features?
**Level:** Basic  
**Tags:** scale  
**Answer:** Linear/SVM/kNN/NN distances/gradients; trees usually no.

**Self-check:** RobustScaler?

### Q7. Outlier handling?
**Level:** Intermediate  
**Tags:** outlier  
**Answer:** Investigate first; robust methods; transforms; don’t delete blindly.

**Self-check:** Fraud is outlier?

### Q8. Multivariate imputation idea?
**Level:** Advanced  
**Tags:** impute  
**Answer:** Model each feature from others (MICE-like) — still careful with leakage.

**Self-check:** Simple alternative?

### Q9. Why Pipeline?
**Level:** Intermediate  
**Tags:** pipe  
**Answer:** Bundle steps; CV-safe; cleaner deploy.

**Self-check:** ColumnTransformer?

### Q10. Train/serve skew in preprocess?
**Level:** Stretch  
**Tags:** trainserve  
**Answer:** Different code paths produce different features — share library + monitoring.

**Self-check:** Example?

### Q11. Ordinal vs nominal?
**Level:** Basic  
**Tags:** cat  
**Answer:** Ordered categories vs not — encoding differs.

**Self-check:** Education level?

### Q12. Text preprocessing for classical ML?
**Level:** Advanced  
**Tags:** text  
**Answer:** Tokenize, n-grams, TF-IDF; leakage in vocab fit.

**Self-check:** vs embeddings?

### Q13. Time features?
**Level:** Intermediate  
**Tags:** time  
**Answer:** dow, hour, lags, rolling stats — respect time order.

**Self-check:** Holiday flags?

### Q14. Resample timing?
**Level:** Advanced  
**Tags:** balance  
**Answer:** Only on train folds after split; validate on natural distribution.

**Self-check:** SMOTE caveats?

### Q15. Preprocess for LLM features?
**Level:** Stretch  
**Tags:** llm  
**Answer:** PII redaction, truncation strategy, structured→text templates.

**Self-check:** Leak PII?

### Q16. Duplicate rows?
**Level:** Intermediate  
**Tags:** dup  
**Answer:** Detect keys; decide keep/agg; can inflate CV.

**Self-check:** Near-dupes?

### Q17. Why fix dtypes early?
**Level:** Basic  
**Tags:** dtype  
**Answer:**  categoricals memory; parse dates; numeric coercion errors.

**Self-check:** Silent string nums?

### Q18. Feature store role?
**Level:** Advanced  
**Tags:** featstore  
**Answer:** Consistent offline/online features, point-in-time correct joins.

**Self-check:** Training skew?

### Q19. Normalize vs standardize?
**Level:** Intermediate  
**Tags:** norm  
**Answer:** Minmax to range vs z-score; different assumptions.

**Self-check:** Sparse data?

### Q20. Auto preprocessing risks?
**Level:** Stretch  
**Tags:** auto  
**Answer:** Hidden leakage, opaque steps, brittle prod.

**Self-check:** When allow?

### Q21. Order of split vs preprocess?
**Level:** Basic  
**Tags:** split  
**Answer:** Split first (or CV), fit on train only.

**Self-check:** Golden rule?

### Q22. Is the target leaked via proxy?
**Level:** Advanced  
**Tags:** target  
**Answer:** Post-decision fields, IDs encoding outcome, future aggregates.

**Self-check:** Audit method?

### Q23. Rare categories?
**Level:** Intermediate  
**Tags:** rare  
**Answer:** Bucket as OTHER; frequency encode; domain hierarchy.

**Self-check:** Unseen at serve?

### Q24. Does preprocess affect calibration?
**Level:** Advanced  
**Tags:** calib2  
**Answer:** Yes indirectly via features/imbalance handling — recalibrate final scores.

**Self-check:** When?

### Q25. NaN vs None in pandas?
**Level:** Basic  
**Tags:** nan  
**Answer:** Both missing-ish; dtypes differ (float NaN vs object None).

**Self-check:** fillna pitfalls?

