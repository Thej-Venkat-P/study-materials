<!-- kb_id: ds-feat-interview | version: 1.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Feature Engineering
Levels: **Basic** · **Intermediate** · **Advanced** · **Stretch**

### Q1. Examples of good feature engineering?
**Level:** Intermediate  
**Tags:** features  
**Answer:** Ratios, time parts, lags, aggregates by entity, domain flags — always check inference availability.

**Self-check:** Feature you'd build for churn?

### Q2. Feature selection methods?
**Level:** Intermediate  
**Tags:** selection  
**Answer:** Filter, wrapper, embedded (L1/trees). Prefer domain + stable validation over chasing tiny offline gains.

**Self-check:** Why remove correlated features?

### Q3. When use PCA?
**Level:** Advanced  
**Tags:** PCA  
**Answer:** Compression/viz/noise reduction on numeric correlated features after scaling. Not a substitute for target-aware selection; hurts interpretability.

**Self-check:** Why scale before PCA?
