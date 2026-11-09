<!-- kb_id: ml-eval-v3 | version: 3.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Evaluation

**Style:** beginner-detailed · **Count:** 3

Metrics and validation explained simply.

### Q1. Why can accuracy be misleading?
**Level:** Basic  
**Tags:** metrics

**Terms to know:**
- **Class imbalance:** One class appears much more often than another.
- **Accuracy:** Fraction of predictions that are correct.

**Answer:**
If 99% of transactions are not fraud, a model that always says 'not fraud' is 99% accurate and useless. Always check base rates and use metrics aligned with costs: precision/recall/F1, ROC-AUC, PR-AUC, or expected cost.

**Example:**
Always-negative classifier on 1% positive data → 99% accuracy, 0 recall.

**Self-check:** What metric suite would you report for rare disease detection?

### Q2. What is cross-validation?
**Level:** Intermediate  
**Tags:** cv

**Terms to know:**
- **Cross-validation (CV):** Rotating which slice of data is used for validation to get a more stable performance estimate.
- **Fold:** One split of the data into train/validate pieces.

**Answer:**
Instead of a single train/test split, CV repeats training on different subsets and validating on the held-out fold, then averages scores. Stratified CV preserves class proportions. For users, use GroupKFold so the same user doesn't appear in train and test. For time, use forward-chaining splits—not random shuffles.

**Example:**
5-fold CV: five rounds, each time 20% held out.

**Self-check:** Why is random K-fold wrong for forecasting next month's demand?

### Q3. ROC-AUC vs PR-AUC — when each?
**Level:** Intermediate  
**Tags:** curves

**Terms to know:**
- **ROC curve:** Plots true positive rate vs false positive rate across thresholds.
- **PR curve:** Plots precision vs recall across thresholds.
- **AUC:** Area under a curve — summary of ranking quality.

**Answer:**
ROC-AUC measures how well scores rank positives above negatives overall. With rare positives, ROC can look strong even when precision is poor at useful thresholds. PR-AUC focuses on performance among positive predictions and is often more informative for imbalanced problems like fraud.

**Example:**
Fraud at 0.5% rate: report PR-AUC and precision at a fixed recall, not accuracy alone.

**Self-check:** Explain what AUC=0.5 means.

