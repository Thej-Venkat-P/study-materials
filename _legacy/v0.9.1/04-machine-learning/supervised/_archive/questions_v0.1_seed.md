<!-- kb_id: ml-sup-interview | version: 1.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Supervised ML
Levels: **Basic** · **Intermediate** · **Advanced** · **Stretch**

### Q1. Supervised vs unsupervised?
**Level:** Basic  
**Tags:** types  
**Answer:** Supervised learns from labeled targets; unsupervised finds structure without labels.

**Self-check:** Semi-supervised?

### Q2. Assumptions of linear regression?
**Level:** Basic  
**Tags:** linear  
**Answer:** Linearity in params, independent errors, homoscedasticity (for classical inference), etc. For prediction, still useful as baseline even when assumptions imperfect.

**Self-check:** Multicollinearity effect?

### Q3. L1 vs L2?
**Level:** Intermediate  
**Tags:** regularization  
**Answer:** L2 shrinks weights smoothly; L1 encourages sparsity/feature selection. Elastic net mixes both.

**Self-check:** When prefer L1?

### Q4. How does a decision tree choose splits?
**Level:** Intermediate  
**Tags:** trees  
**Answer:** Maximize impurity reduction (Gini/entropy) / variance reduction for regression. Deep trees overfit → prune or ensemble.

**Self-check:** Why trees don't need scaling?

### Q5. Bagging vs boosting?
**Level:** Intermediate  
**Tags:** ensembles  
**Answer:** Bagging (RF): parallel variance reduction. Boosting (GBM): sequential bias reduction on residuals — usually stronger but more sensitive.

**Self-check:** Why is XGBoost popular?

### Q6. When is logistic regression better than a GBM?
**Level:** Advanced  
**Tags:** tradeoffs  
**Answer:** Need calibrated probs + interpretability, small data, strict latency, linear signal, regulatory explainability.

**Self-check:** Tell a story from experience.

<!-- superseded -->
