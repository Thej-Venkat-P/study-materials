<!-- kb_id: ml-eval-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — Evaluation

**Style:** beginner-detailed · **Count:** 10

Metrics, CV, leakage-aware eval.

### Q1. Accuracy when fails?
**Level:** Basic  
**Tags:** metrics

**Terms to know:**
- **Accuracy:** Fraction correct.
- **Class imbalance:** Rare positive class.

**Answer:**
99% accuracy on 1% fraud can mean never catching fraud—use precision/recall/PR-AUC.

**Example:**
always predict majority

**Self-check:** Better metrics?

### Q2. Precision vs recall?
**Level:** Basic  
**Tags:** pr

**Terms to know:**
- **Precision:** Of predicted positives, how many true.
- **Recall:** Of actual positives, how many found.

**Answer:**
High precision → few false alarms; high recall → few misses. Trade via threshold.

**Example:**
spam filter

**Self-check:** F1?

### Q3. ROC-AUC vs PR-AUC?
**Level:** Intermediate  
**Tags:** auc

**Terms to know:**
- **ROC-AUC:** Ranking quality across thresholds; TPR vs FPR.
- **PR-AUC:** Precision-recall curve area.

**Answer:**
Imbalance → PR-AUC often more informative; ROC can look rosy.

**Example:**
fraud model

**Self-check:** When ROC OK?

### Q4. Why cross-validation?
**Level:** Intermediate  
**Tags:** cv

**Terms to know:**
- **k-fold:** Rotate validation folds.
- **Holdout:** Single split.

**Answer:**
More stable estimate of generalization; still respect time/group leakage.

**Example:**
5-fold CV

**Self-check:** When holdout enough?

### Q5. Time-series split?
**Level:** Intermediate  
**Tags:** ts

**Terms to know:**
- **Temporal leakage:** Using future to predict past.

**Answer:**
Train on past, validate on future; never random shuffle across time.

**Example:**
walk-forward validation

**Self-check:** Feature lag rule?

### Q6. Calibration?
**Level:** Advanced  
**Tags:** calib

**Terms to know:**
- **Calibration:** Predicted probs match empirical frequencies.

**Answer:**
Good ranking ≠ good probabilities; use reliability diagrams / Platt/isotonic carefully.

**Example:**
0.7 means ~70% yes

**Self-check:** When needed?

### Q7. Business metric vs ML metric?
**Level:** Intermediate  
**Tags:** biz

**Terms to know:**
- **Proxy metric:** Offline stand-in for business goal.

**Answer:**
Optimize offline proxies aligned to business; validate online with A/B when possible.

**Example:**
AUC up, revenue flat

**Self-check:** Guardrail metrics?

### Q8. Group leakage in CV?
**Level:** Advanced  
**Tags:** group

**Terms to know:**
- **GroupKFold:** Keep related rows together across folds.

**Answer:**
Same user/device in train and val leaks—use group-aware splits.

**Example:**
multiple rows per user

**Self-check:** Symptom?

### Q9. Threshold selection?
**Level:** Intermediate  
**Tags:** thresh

**Terms to know:**
- **Operating point:** Chosen score cutoff.

**Answer:**
Pick on validation using cost of FP/FN—not default 0.5.

**Example:**
recall≥0.9 minimize FP

**Self-check:** Never tune on test?

### Q10. Offline vs online eval?
**Level:** Advanced  
**Tags:** online

**Terms to know:**
- **Online eval:** Live A/B or shadow traffic.

**Answer:**
Offline imperfect; confirm with online experiments and monitoring for drift.

**Example:**
shadow mode week

**Self-check:** Train/serve skew?

