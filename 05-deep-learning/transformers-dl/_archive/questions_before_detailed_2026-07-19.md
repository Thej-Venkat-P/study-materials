<!-- kb_id: dl-xf-interview-v2 | version: 2.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Transformers

**Count:** 20

### Q1. Scaled dot-product attention steps?
**Level:** Intermediate  
**Tags:** attn  
**Answer:** Project QKV, matmul scores, scale, mask, softmax, mix V.

**Self-check:** Numeric overflow?

### Q2. BERT vs GPT objectives?
**Level:** Intermediate  
**Tags:** bertgpt  
**Answer:** MLM bidirectional vs causal LM.

**Self-check:** Tasks each excel?

### Q3. RoPE?
**Level:** Advanced  
**Tags:** rope  
**Answer:** Rotate Q/K by position — relative position bias via geometry.

**Self-check:** vs absolute?

### Q4. MHA vs GQA/MQA?
**Level:** Advanced  
**Tags:** gqa  
**Answer:** Grouped/multi-query share K/V across heads — faster decode, less KV memory.

**Self-check:** Serving impact?

### Q5. KV cache?
**Level:** Advanced  
**Tags:** kv  
**Answer:** Store past K/V so decode doesn’t recompute history — memory bandwidth bound.

**Self-check:** Scale with T?

### Q6. MoE routing?
**Level:** Stretch  
**Tags:** moe  
**Answer:** Gate picks top-k experts per token; load balance critical.

**Self-check:** Fail mode?

### Q7. BPE idea?
**Level:** Intermediate  
**Tags:** tok  
**Answer:** Merge frequent pairs into vocab subwords.

**Self-check:** OOVs?

### Q8. When encoder-decoder?
**Level:** Advanced  
**Tags:** encdec  
**Answer:** Explicit seq2seq (translate); many tasks now decoder-only with prompts.

**Self-check:** T5?

### Q9. Long context techniques?
**Level:** Stretch  
**Tags:** long  
**Answer:** Efficient attention, RoPE scale, memory, RAG instead of raw long context.

**Self-check:** Quality drop?

### Q10. Why transformers train parallel vs RNN?
**Level:** Advanced  
**Tags:** parallel  
**Answer:** Attention over all positions simultaneously (with mask); no time-step serial BPTT.

**Self-check:** Decode still serial?

### Q11. What paper introduced transformers?
**Level:** Basic  
**Tags:** transformer  
**Answer:** Attention Is All You Need (Vaswani et al. 2017).

**Self-check:** What did it replace?

### Q12. Role of FFN in block?
**Level:** Intermediate  
**Tags:** ffn  
**Answer:** Position-wise MLP expands/contracts features after attention.

**Self-check:** MoE replaces this?

### Q13. Pretrain vs finetune?
**Level:** Advanced  
**Tags:** pretrain  
**Answer:** Self-supervised on huge corpora then adapt to tasks.

**Self-check:** Catastrophic forgetting?

### Q14. Greedy vs beam vs sampling?
**Level:** Intermediate  
**Tags:** beam  
**Answer:** Greedy argmax; beam search candidates; sampling (temp/top-p) for diversity.

**Self-check:** Chat default?

### Q15. Temperature effect?
**Level:** Advanced  
**Tags:** temp  
**Answer:** Scales logits before softmax — higher ⇒ flatter ⇒ more random.

**Self-check:** Factual QA setting?

### Q16. Speculative decoding?
**Level:** Stretch  
**Tags:** spec  
**Answer:** Draft model proposes; large verifies — speedup if accept rate high.

**Self-check:** Reject cost?

### Q17. Quantization?
**Level:** Advanced  
**Tags:** quant  
**Answer:** Lower bit widths for weights/KV — memory/latency win, quality trade.

**Self-check:** GPTQ/AWQ/GGUF awareness.

### Q18. Why hallucinations?
**Level:** Intermediate  
**Tags:** halluc  
**Answer:** Next-token modeling isn’t truth grounding; distributional mimicry.

**Self-check:** Mitigations?

### Q19. RLHF pipeline?
**Level:** Advanced  
**Tags:** rlhf  
**Answer:** SFT → reward model on preferences → RL optimize policy; alternatives DPO.

**Self-check:** Reward hacking?

### Q20. LLM eval challenges?
**Level:** Stretch  
**Tags:** eval  
**Answer:** Contamination, judge bias, non-determinism, multi-skill — need suites + humans.

**Self-check:** Online eval?

