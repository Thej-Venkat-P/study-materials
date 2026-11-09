<!-- kb_id: genai-infer-interview | version: 1.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Inference & Serving
Levels: **Basic** · **Intermediate** · **Advanced** · **Stretch**

### Q1. What is the KV cache?
**Level:** Intermediate  
**Tags:** kv  
**Answer:** Stores past key/value tensors so decoding doesn't recompute full attention history; decode often memory-bandwidth bound.

**Self-check:** How does cache scale with context?

### Q2. Why quantize LLMs?
**Level:** Intermediate  
**Tags:** quant  
**Answer:** Shrink weights/KV → less memory, lower cost/latency; watch quality drop. GPTQ/AWQ/GGUF are common toolchains.

**Self-check:** When not to quantize?

### Q3. Speculative decoding?
**Level:** Advanced  
**Tags:** specdec  
**Answer:** Small draft model proposes tokens; large model verifies in parallel → higher tokens/sec when acceptance is high.

**Self-check:** Failure case?

### Q4. PagedAttention idea?
**Level:** Stretch  
**Tags:** paged  
**Answer:** Manage KV memory in blocks to reduce fragmentation & enable sharing — improves batching efficiency in serving systems.

**Self-check:** Relate to OS virtual memory.

<!-- superseded -->
