<!-- kb_id: dl-fw-interview | version: 1.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Frameworks
Levels: **Basic** · **Intermediate** · **Advanced** · **Stretch**

### Q1. Sketch a PyTorch training step.
**Level:** Intermediate  
**Tags:** pytorch  
**Answer:** zero_grad → forward → loss → backward → optimizer.step; eval + no_grad for inference.

**Self-check:** train vs eval mode differences?
