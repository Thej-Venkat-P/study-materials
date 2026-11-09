<!-- kb_id: dl-opt-interview | version: 1.0 | status: active | added: 2026-07-19 -->
# Interview Questions — DL Optimization
Levels: **Basic** · **Intermediate** · **Advanced** · **Stretch**

### Q1. SGD vs Adam?
**Level:** Intermediate  
**Tags:** adam  
**Answer:** SGD(+momentum) can generalize well; Adam adaptive & often faster to decent loss — start with Adam, tune LR.

**Self-check:** What is warmup?

### Q2. Exploding gradients — fixes?
**Level:** Advanced  
**Tags:** grads  
**Answer:** Clipping, residual connections, better init, lower LR, gated architectures historically.

**Self-check:** How diagnose?
