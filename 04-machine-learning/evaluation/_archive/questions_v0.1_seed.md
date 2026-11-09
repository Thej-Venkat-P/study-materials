<!-- kb_id: ml-eval-interview | version: 1.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Evaluation
Levels: **Basic** · **Intermediate** · **Advanced** · **Stretch**

### Q1. Precision vs recall?
**Level:** Basic  
**Tags:** metrics  
**Answer:** Precision: TP/(TP+FP). Recall: TP/(TP+FN). Tradeoff depends on cost of FP vs FN.

**Self-check:** Cancer screening lean which way?

### Q2. What is ROC-AUC?
**Level:** Basic  
**Tags:** roc  
**Answer:** Ranking quality across thresholds; area under TPR-FPR curve. Can look optimistic under heavy imbalance → also check PR-AUC.

**Self-check:** AUC 0.5 means?

### Q3. Why cross-validation?
**Level:** Intermediate  
**Tags:** cv  
**Answer:** More stable estimate of generalization; use stratified/grouped/time-aware splits matching production.

**Self-check:** Leakage via preprocessing in CV?

### Q4. Explain bias-variance tradeoff.
**Level:** Advanced  
**Tags:** bias-variance  
**Answer:** Bias: wrong assumptions underfit. Variance: sensitivity to sample overfit. Total error also includes irreducible noise.

**Self-check:** How ensembles affect each?

<!-- superseded -->
