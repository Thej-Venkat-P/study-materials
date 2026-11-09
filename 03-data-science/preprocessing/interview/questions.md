<!-- kb_id: ds-prep-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — Preprocessing

**Style:** beginner-detailed · **Count:** 10

Cleaning & leakage.

### Q1. Missing data strategies?
**Level:** Basic  
**Tags:** missing

**Terms to know:**
- **Imputation:** Filling missing values.

**Answer:**
Diagnose mechanism; drop/impute/indicator based on rate and meaning.

**Example:**
median impute numeric

**Self-check:** When mean imputation hurts?

### Q2. What is leakage?
**Level:** Intermediate  
**Tags:** leakage

**Terms to know:**
- **Leakage:** Training with info not available at predict time.

**Answer:**
Inflates offline metrics; fails in prod. Fit transforms on train only.

**Example:**
scaler.fit(X_all)

**Self-check:** List 3 examples.

### Q3. One-hot vs ordinal?
**Level:** Intermediate  
**Tags:** encode

**Terms to know:**
- **One-hot:** Binary columns per category.
- **Ordinal:** Integer codes preserving order.

**Answer:**
One-hot for nominal; ordinal only if true order exists.

**Example:**
color → one-hot; size S<M<L ordinal

**Self-check:** Zip codes?

### Q4. When scale features?
**Level:** Basic  
**Tags:** scale

**Terms to know:**
- **Standardize:** Zero mean unit variance.

**Answer:**
Needed for distance/linear/NN; trees usually indifferent.

**Example:**
StandardScaler before SVM

**Self-check:** RobustScaler when?

### Q5. Outliers handling?
**Level:** Intermediate  
**Tags:** outliers

**Terms to know:**
- **Winsorize:** Clip extreme percentiles.

**Answer:**
Investigate errors first; sometimes outliers are the target signal.

**Example:**
fraud amounts

**Self-check:** When delete?

### Q6. Order of split vs preprocess?
**Level:** Basic  
**Tags:** process

**Terms to know:**
- **Holdout:** Reserved evaluation data.

**Answer:**
Split first (or CV); fit on train only; apply to val/test.

**Example:**
Pipeline pattern

**Self-check:** Golden rule one sentence.

### Q7. Target encoding safely?
**Level:** Advanced  
**Tags:** targetenc

**Terms to know:**
- **Out-of-fold:** Compute using other folds only.

**Answer:**
Average target per category leaks if fit on all rows—use OOF + smoothing.

**Example:**
city mean churn OOF

**Self-check:** Why smoothing?

### Q8. Class imbalance resampling timing?
**Level:** Advanced  
**Tags:** imbalance

**Terms to know:**
- **SMOTE:** Synthetic minority oversampling.

**Answer:**
Resample only inside training folds; evaluate on natural distribution.

**Example:**
oversample train fold

**Self-check:** Why oversample before split is wrong?

### Q9. Train/serve skew in preprocess?
**Level:** Advanced  
**Tags:** skew

**Terms to know:**
- **Parity:** Same transforms online/offline.

**Answer:**
Share code; monitor feature distributions; version transforms.

**Example:**
different string cleaning

**Self-check:** Symptom?

### Q10. Rare categories?
**Level:** Intermediate  
**Tags:** rare

**Terms to know:**
- **Bucketing:** Group rare levels as OTHER.

**Answer:**
Avoid huge sparse one-hots; handle unseen levels at serve.

**Example:**
handle_unknown='ignore'

**Self-check:** Unseen city in prod?

