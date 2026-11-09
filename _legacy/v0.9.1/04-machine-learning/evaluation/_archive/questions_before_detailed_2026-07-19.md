<!-- kb_id: ml-eval-interview-v2 | version: 2.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Evaluation

**Count:** 25

### Q1. Why accuracy fails on imbalance?
**Level:** Basic  
**Tags:** acc  
**Answer:** Predict majority gets high accuracy; misses minority.

**Self-check:** Example 99/1.

### Q2. Precision vs recall?
**Level:** Basic  
**Tags:** pr  
**Answer:** Precision purity of positive preds; recall coverage of actual positives.

**Self-check:** Medical screening?

### Q3. F1 meaning?
**Level:** Basic  
**Tags:** f1  
**Answer:** Harmonic mean of precision & recall — balances both.

**Self-check:** Macro vs micro?

### Q4. ROC-AUC meaning?
**Level:** Intermediate  
**Tags:** roc  
**Answer:** Prob random positive ranks above negative; threshold-free ranking quality.

**Self-check:** AUC 0.5?

### Q5. When PR-AUC over ROC-AUC?
**Level:** Intermediate  
**Tags:** pr-auc  
**Answer:** Heavy imbalance — ROC can look optimistic.

**Self-check:** Fraud?

### Q6. Explain TP/FP/FN/TN with business costs.
**Level:** Intermediate  
**Tags:** cm  
**Answer:** Map each cell to $ cost; optimize expected cost.

**Self-check:** Threshold move effect?

### Q7. Why stratified CV?
**Level:** Intermediate  
**Tags:** cv  
**Answer:** Preserve class rates in folds.

**Self-check:** When group CV?

### Q8. Preprocessing leakage in CV?
**Level:** Advanced  
**Tags:** leak  
**Answer:** Fit scaler/imputer/PCA inside each fold or Pipeline — never fit on full data before split.

**Self-check:** Common bug?

### Q9. Why random split fails for time series?
**Level:** Advanced  
**Tags:** time  
**Answer:** Future leaks into past training. Use forward chaining.

**Self-check:** Embargo/gap?

### Q10. Bias-variance tradeoff?
**Level:** Advanced  
**Tags:** biasvar  
**Answer:** Bias underfit; variance overfit; irreducible noise. Ensembles often cut variance.

**Self-check:** Learning curves?

### Q11. Choose classification threshold?
**Level:** Intermediate  
**Tags:** thresh  
**Answer:** From cost curve / precision-recall needs — not default 0.5.

**Self-check:** Ops constraint?

### Q12. How check calibration?
**Level:** Advanced  
**Tags:** calib-m  
**Answer:** Reliability diagrams; Brier score; calibrate if needed.

**Self-check:** Overconfident model?

### Q13. MAE vs RMSE?
**Level:** Basic  
**Tags:** mae  
**Answer:** RMSE penalizes large errors more; MAE robust-ish.

**Self-check:** When MAE?

### Q14. R² caveats?
**Level:** Intermediate  
**Tags:** r2  
**Answer:** Can be misleading; depends on baseline variance; not for comparing across datasets casually.

**Self-check:** Adjusted R²?

### Q15. Online metrics vs offline?
**Level:** Stretch  
**Tags:** online  
**Answer:** Offline proxy imperfect; A/B online is truth for product.

**Self-check:** Disagreement case?

### Q16. Slice-based evaluation?
**Level:** Advanced  
**Tags:** slice  
**Answer:** Metrics by segment (geo, device) catch hidden failures.

**Self-check:** Fairness angle?

### Q17. Dummy classifiers?
**Level:** Intermediate  
**Tags:** dummy  
**Answer:** Baselines: most frequent, stratified random.

**Self-check:** Beat them first.

### Q18. Nested CV?
**Level:** Advanced  
**Tags:** nested  
**Answer:** Outer estimate generalization; inner select hyperparameters — reduces selection bias.

**Self-check:** Cost?

### Q19. Evaluating uplift models?
**Level:** Stretch  
**Tags:** causal-eval  
**Answer:** Qini/uplift curves; need randomized treatment logs ideally.

**Self-check:** Observational hard?

### Q20. Log loss sensitivity?
**Level:** Intermediate  
**Tags:** logloss  
**Answer:** Punishes confident wrong probs heavily — good for probability quality.

**Self-check:** vs accuracy?

### Q21. Eval under drift?
**Level:** Advanced  
**Tags:** drift-eval  
**Answer:** Continuous monitoring; delayed labels; proxy metrics; champion-challenger.

**Self-check:** Shadow deploy?

### Q22. Train/val/test roles?
**Level:** Basic  
**Tags:** holdout  
**Answer:** Fit / select / final unbiased estimate — touch test rarely.

**Self-check:** When re-split?

### Q23. Pros/cons k-fold?
**Level:** Intermediate  
**Tags:** kfold  
**Answer:** Better use of data; compute cost; still iid assumption.

**Self-check:** k choose?

### Q24. Multiclass metrics?
**Level:** Advanced  
**Tags:** multi  
**Answer:** OVR AUC variants; macro/micro/weighted F1.

**Self-check:** Class imbalance multi?

### Q25. Human eval for GenAI overlap?
**Level:** Stretch  
**Tags:** human  
**Answer:** Rubrics, agreement, LLM-as-judge carefully — ties to ML eval discipline.

**Self-check:** Gold set?

