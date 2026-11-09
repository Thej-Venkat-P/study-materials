<!-- kb_id: genai-arch-interview-v2 | version: 2.0 | status: active | added: 2026-07-19 -->
# Interview Questions — GenAI Architectures

**Count:** 25

### Q1. What is an LLM?
**Level:** Basic  
**Tags:** llm  
**Answer:** Transformer LM predicting next tokens at scale; generates by iterative sampling.

**Self-check:** Token?

### Q2. GPT vs BERT?
**Level:** Basic  
**Tags:** gptbert  
**Answer:** Decoder causal gen vs encoder bidirectional understanding.

**Self-check:** Can BERT freely generate?

### Q3. MoE pros/cons?
**Level:** Intermediate  
**Tags:** moe  
**Answer:** Capacity↑ active FLOPs lower; memory/serving/load-balance hard.

**Self-check:** Example models?

### Q4. RAG pipeline?
**Level:** Intermediate  
**Tags:** rag  
**Answer:** Chunk embed index retrieve (rerank) prompt generate cite eval.

**Self-check:** vs fine-tune?

### Q5. LoRA?
**Level:** Intermediate  
**Tags:** lora  
**Answer:** Low-rank adapters on frozen base — cheap FT. QLoRA quant+LoRA.

**Self-check:** When full FT?

### Q6. KV cache importance?
**Level:** Advanced  
**Tags:** kv  
**Answer:** Makes decode feasible; memory grows with batch×layers×seq×dim.

**Self-check:** PagedAttention idea?

### Q7. SFT vs RLHF vs DPO?
**Level:** Advanced  
**Tags:** align  
**Answer:** Imitate demos; RL from preferences; DPO direct preference optimization without explicit RL loop.

**Self-check:** Failure of SFT-only?

### Q8. LLM agent risks?
**Level:** Advanced  
**Tags:** agent  
**Answer:** Tool loops, cost, unreliable plans, prompt injection.

**Self-check:** Guardrails?

### Q9. Prompting best practices?
**Level:** Intermediate  
**Tags:** prompt  
**Answer:** Clear task, constraints, examples, schema, eval loop.

**Self-check:** CoT when?

### Q10. Design production RAG.
**Level:** Stretch  
**Tags:** sys  
**Answer:** ACL, hybrid retrieve, rerank, citations, eval, cache, cost/latency SLOs, fallback.

**Self-check:** Injection via docs?

### Q11. Embedding model choice?
**Level:** Intermediate  
**Tags:** emb  
**Answer:** Domain, dim, MTEB-ish quality, multilingual, latency/cost.

**Self-check:** Cosine vs dot?

### Q12. Chunk size tradeoffs?
**Level:** Advanced  
**Tags:** chunk  
**Answer:** Too small lose context; too big dilute & burn tokens. Overlap helps boundaries.

**Self-check:** Table/PDF hard?

### Q13. Multimodal LLM idea?
**Level:** Stretch  
**Tags:** multi  
**Answer:** Shared/joint architectures for image/audio+text — different tokenizers/encoders.

**Self-check:** Product use?

### Q14. Continuous batching?
**Level:** Advanced  
**Tags:** serve  
**Answer:** Scheduler packs decode steps across requests for GPU efficiency.

**Self-check:** vs static batch?

### Q15. Mitigate hallucinations?
**Level:** Intermediate  
**Tags:** hall  
**Answer:** RAG, tools, abstain, lower T, citations, verify.

**Self-check:** Measure how?

### Q16. Context window?
**Level:** Basic  
**Tags:** context  
**Answer:** Max tokens model attends; longer ≠ always better quality/cost.

**Self-check:** RAG alternative?

### Q17. Why RoPE popular?
**Level:** Advanced  
**Tags:** rope2  
**Answer:** Relative position via rotations; extrapolate/scale variants for longer context.

**Self-check:** Limits?

### Q18. Load balancing in MoE?
**Level:** Stretch  
**Tags:** moe2  
**Answer:** Aux loss, expert capacity factor, bias updates — prevent expert collapse.

**Self-check:** Collapse symptom?

### Q19. RAGAS-style metrics idea?
**Level:** Intermediate  
**Tags:** eval  
**Answer:** Faithfulness, context relevance, answer relevance — automated proxies + humans.

**Self-check:** Judge bias?

### Q20. Prompt injection?
**Level:** Advanced  
**Tags:** safe  
**Answer:** Malicious instructions in user/docs override policy — sanitize, isolate, least privilege tools.

**Self-check:** Indirect injection?

### Q21. Reduce LLM cost?
**Level:** Stretch  
**Tags:** cost  
**Answer:** Cache, smaller models, RAG vs long context, quant, batching, cascade models.

**Self-check:** Quality guard?

### Q22. Top-p / nucleus sampling?
**Level:** Intermediate  
**Tags:** topp  
**Answer:** Sample from smallest set with cumulative prob ≥ p.

**Self-check:** vs top-k?

### Q23. PEFT methods map?
**Level:** Advanced  
**Tags:** peft  
**Answer:** LoRA, adapters, prefix/prompt tuning — swap adapters multi-tenant.

**Self-check:** Serving many adapters?

### Q24. High temperature effect?
**Level:** Basic  
**Tags:** temp2  
**Answer:** More random creative; risky for facts.

**Self-check:** Code gen setting?

### Q25. 2026 themes to know?
**Level:** Stretch  
**Tags:** frontier  
**Answer:** Decoder-only, MoE, long-context vs RAG, inference econ, preference tuning, agents, eval/safety.

**Self-check:** One paper takeaway?

