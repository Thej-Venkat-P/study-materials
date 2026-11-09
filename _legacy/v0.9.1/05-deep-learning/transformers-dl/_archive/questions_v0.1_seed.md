<!-- kb_id: dl-xf-interview | version: 1.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Transformers DL
Levels: **Basic** · **Intermediate** · **Advanced** · **Stretch**

### Q1. What is self-attention?
**Level:** Intermediate  
**Tags:** attention  
**Answer:** Each token builds weighted combination of value vectors using query-key similarities (scaled softmax).

**Self-check:** Why divide by √d_k?

### Q2. Encoder-only vs decoder-only vs encoder-decoder?
**Level:** Advanced  
**Tags:** arch  
**Answer:** BERT bidirectional understanding; GPT causal generation; T5 seq2seq. 2026 frontier chat models mostly decoder-only.

**Self-check:** Draw causal mask.

<!-- superseded -->
