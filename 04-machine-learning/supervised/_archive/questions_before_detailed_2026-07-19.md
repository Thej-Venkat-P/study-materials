<!-- kb_id: ml-sup-interview-v2 | version: 2.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Supervised ML

**Count:** 25

### Q1. Supervised vs unsupervised?
**Level:** Basic  
**Tags:** sup  
**Answer:** Labeled targets vs structure without labels.

**Self-check:** Semi-supervised?

### Q2. Linear regression intuition?
**Level:** Basic  
**Tags:** lin  
**Answer:** Fit hyperplane minimizing squared error.

**Self-check:** Closed form vs GD?

### Q3. Why logistic not linear regression for classification?
**Level:** Basic  
**Tags:** log  
**Answer:** Linear can leave 0-1; logistic maps to probabilities with log loss.

**Self-check:** Decision boundary shape?

### Q4. L1 vs L2?
**Level:** Intermediate  
**Tags:** reg  
**Answer:** L1 sparsity; L2 shrinkage; elastic net both.

**Self-check:** Multicollinearity?

### Q5. How trees split?
**Level:** Intermediate  
**Tags:** tree  
**Answer:** Maximize impurity reduction (Gini/entropy) / variance reduction.

**Self-check:** Why overfit?

### Q6. Random forest mechanism?
**Level:** Intermediate  
**Tags:** rf  
**Answer:** Bagging + random feature subsets at splits → decorrelated trees average.

**Self-check:** OOB error?

### Q7. Gradient boosting idea?
**Level:** Intermediate  
**Tags:** gbm  
**Answer:** Add models that fit pseudo-residuals/gradients of loss.

**Self-check:** vs AdaBoost light?

### Q8. Why XGBoost popular?
**Level:** Advanced  
**Tags:** xgb  
**Answer:** Strong defaults, regularization, missing handling, speed, tabular dominance historically.

**Self-check:** LightGBM difference?

### Q9. When logistic > GBM?
**Level:** Advanced  
**Tags:** trade  
**Answer:** Need interpretability, calibrated probs, small data, strict latency, linear signal, regulation.

**Self-check:** Story?

### Q10. kNN pros/cons?
**Level:** Intermediate  
**Tags:** knn  
**Answer:** Simple, nonparametric; slow predict, curse of dimensionality, needs scaling.

**Self-check:** Choose k?

### Q11. SVM margin idea?
**Level:** Intermediate  
**Tags:** svm  
**Answer:** Max-margin separator; kernels for nonlinear. Soft margin C.

**Self-check:** When use today?

### Q12. Probability calibration?
**Level:** Advanced  
**Tags:** calib  
**Answer:** Platt/isotonic so scores match empirical frequencies — critical for thresholding/risk.

**Self-check:** When needed?

### Q13. Log loss vs hinge vs squared?
**Level:** Basic  
**Tags:** loss  
**Answer:** Log loss probabilistic classif; hinge SVM; squared regression.

**Self-check:** Robust alternatives?

### Q14. Handle class imbalance?
**Level:** Advanced  
**Tags:** imbalance  
**Answer:** Correct metric, class weight, resampling carefully, threshold, collect data.

**Self-check:** SMOTE leakage risk?

### Q15. Learning to rank overview?
**Level:** Stretch  
**Tags:** ranking  
**Answer:** Pointwise/pairwise/listwise losses for search/recs.

**Self-check:** Metric NDCG?

### Q16. Why feature scaling for linear/kNN/SVM not trees?
**Level:** Intermediate  
**Tags:** feature  
**Answer:** Distance/gradient methods sensitive to scale; split rules invariant to monotone scaling.

**Self-check:** Standard vs minmax?

### Q17. How trees capture interactions?
**Level:** Advanced  
**Tags:** interact  
**Answer:** Hierarchical splits; linear models need explicit products.

**Self-check:** When engineer interactions?

### Q18. Why always ship a baseline?
**Level:** Intermediate  
**Tags:** baseline  
**Answer:** Sanity, ROI bar, debugging. Dummy/most-freq/logreg.

**Self-check:** What beats baseline?

### Q19. Uplift vs response models?
**Level:** Stretch  
**Tags:** causal-ml  
**Answer:** Uplift estimates treatment effect heterogeneity — not P(y).

**Self-check:** When marketing?

### Q20. Stacking vs blending?
**Level:** Advanced  
**Tags:** stack  
**Answer:** Meta-model on OOF preds; careful leakage.

**Self-check:** When worth complexity?

### Q21. High-cardinality categoricals?
**Level:** Intermediate  
**Tags:** onehot  
**Answer:** Target encoding with CV, embeddings, hashing, category grouping.

**Self-check:** Leakage in target enc?

### Q22. Signs of overfitting?
**Level:** Basic  
**Tags:** overfit  
**Answer:** Train>>val metrics; complex model; learning curves diverge.

**Self-check:** Fixes?

### Q23. Monotonic constraints use?
**Level:** Advanced  
**Tags:** monotonic  
**Answer:** Force directionality for domain/regulation (credit risk).

**Self-check:** GBM support?

### Q24. Early stopping?
**Level:** Intermediate  
**Tags:** early  
**Answer:** Stop boosting rounds when val metric stalls — reduces overfit.

**Self-check:** Watch leakage via val reuse?

### Q25. AutoML pros/cons?
**Level:** Stretch  
**Tags:** automl  
**Answer:** Speed baselines; may hide leakage & cost; still need judgment.

**Self-check:** When allow?

