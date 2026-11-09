<!-- kb_id: ml-sup-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — Supervised Learning

**Style:** beginner-detailed · **Count:** 10

Linear models, trees, boosting.

### Q1. Supervised learning?
**Level:** Basic  
**Tags:** sup

**Terms to know:**
- **Label:** Target y.
- **Feature:** Input x.

**Answer:**
Learn mapping x→y from labeled examples for prediction on new x.

**Example:**
house price regression

**Self-check:** Unsupervised difference?

### Q2. Bias of linear regression?
**Level:** Basic  
**Tags:** linear

**Terms to know:**
- **Linear model:** y ≈ w·x + b.
- **Residual:** y − ŷ.

**Answer:**
Assumes linear relationships (after transforms); sensitive to outliers unless robustified.

**Example:**
OLS fit

**Self-check:** When nonlinear needed?

### Q3. L1 vs L2 regularization?
**Level:** Intermediate  
**Tags:** reg

**Terms to know:**
- **L2/Ridge:** Shrinks weights smoothly.
- **L1/Lasso:** Can zero weights (sparsity).

**Answer:**
L2 default shrink; L1 for feature selection-ish sparsity; Elastic Net mixes.

**Example:**
high-dim text

**Self-check:** Standardize before?

### Q4. Logistic regression?
**Level:** Basic  
**Tags:** logit

**Terms to know:**
- **Logit:** log-odds.
- **Sigmoid:** Maps to probability.

**Answer:**
Linear model for classification probabilities via sigmoid/softmax + log loss.

**Example:**
spam probability

**Self-check:** Linear decision boundary?

### Q5. Decision tree idea?
**Level:** Basic  
**Tags:** tree

**Terms to know:**
- **Split:** Partition by feature threshold.
- **Impurity:** Gini/entropy measure.

**Answer:**
Recursive splits; interpretable; overfit easily alone.

**Example:**
if age>30 ...

**Self-check:** Pruning?

### Q6. Random forest vs boosting?
**Level:** Intermediate  
**Tags:** ensemble

**Terms to know:**
- **Bagging:** Average independent trees.
- **Boosting:** Sequentially fix errors.

**Answer:**
RF: reduce variance, parallel. Boosting (XGBoost/LightGBM): often strongest tabular; tune carefully.

**Example:**
GBM on churn

**Self-check:** Overfit risk which?

### Q7. Class imbalance approaches?
**Level:** Intermediate  
**Tags:** imb

**Terms to know:**
- **class_weight:** Penalize majority errors more.
- **Resampling:** Oversample/undersample train.

**Answer:**
Better metrics + class weights/thresholding first; resample inside CV folds only.

**Example:**
scale_pos_weight

**Self-check:** SMOTE caveat?

### Q8. Feature importance caveats?
**Level:** Advanced  
**Tags:** fi

**Terms to know:**
- **Permutation importance:** Shuffle feature; measure metric drop.
- **Multicollinearity:** Correlated features.

**Answer:**
Impurity importance biased; prefer permutation; correlated features share credit.

**Example:**
drop column test

**Self-check:** Causal?

### Q9. When not use deep learning?
**Level:** Intermediate  
**Tags:** choice

**Terms to know:**
- **Tabular:** Row/column structured data.

**Answer:**
Small tabular often beaten by GBMs; DL needs more data/tuning/compute.

**Example:**
10k rows 30 features

**Self-check:** When DL wins tabular?

### Q10. Train/val/test roles?
**Level:** Basic  
**Tags:** split

**Terms to know:**
- **Validation:** Model selection.
- **Test:** Final unbiased estimate.

**Answer:**
Fit on train; choose on val; report once on test—don't peek repeatedly.

**Example:**
80/10/10

**Self-check:** Nested CV?

