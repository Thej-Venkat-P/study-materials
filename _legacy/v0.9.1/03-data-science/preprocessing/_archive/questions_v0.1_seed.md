<!-- kb_id: ds-prep-interview | version: 1.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Preprocessing
Levels: **Basic** · **Intermediate** · **Advanced** · **Stretch**

### Q1. How handle missing values?
**Level:** Basic  
**Tags:** missing  
**Answer:** Diagnose mechanism; drop if rare/MCAR-ish; impute (median/mode/model); add missingness indicators; never peek test labels.

**Self-check:** When is mean imputation harmful?

### Q2. What is data leakage?
**Level:** Intermediate  
**Tags:** leakage  
**Answer:** Training with information not available at prediction time — inflates offline metrics, fails in prod.

**Self-check:** Give 3 leakage examples.

### Q3. One-hot vs ordinal vs target encoding?
**Level:** Intermediate  
**Tags:** encoding  
**Answer:** One-hot: low-card nominal. Ordinal: true order. Target: high-card — must CV carefully to avoid leakage.

**Self-check:** Encode 10k zip codes?

<!-- superseded -->
