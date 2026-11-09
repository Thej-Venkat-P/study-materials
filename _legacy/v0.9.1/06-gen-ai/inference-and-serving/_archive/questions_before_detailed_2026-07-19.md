<!-- kb_id: genai-infer-interview-v2 | version: 2.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Inference & Serving

**Count:** 25

### Q1. KV cache?
**Level:** Intermediate  
**Tags:** kv  
**Answer:** Cache past keys/values for decode efficiency; memory scales with context.

**Self-check:** Batch impact?

### Q2. Why quantize?
**Level:** Intermediate  
**Tags:** quant  
**Answer:** Shrink memory/bandwidth; possible quality loss — choose bits by eval.

**Self-check:** KV quant too?

### Q3. Speculative decoding?
**Level:** Advanced  
**Tags:** spec  
**Answer:** Draft proposes, target verifies parallel.

**Self-check:** Low accept rate?

### Q4. Continuous batching?
**Level:** Advanced  
**Tags:** batch  
**Answer:** Serve many requests by scheduling decode steps together.

**Self-check:** Fairness?

### Q5. PagedAttention idea?
**Level:** Stretch  
**Tags:** paged  
**Answer:** Block-manage KV like virtual memory — less fragmentation, more sharing.

**Self-check:** Prefix sharing?

### Q6. TTFT vs TPOT?
**Level:** Intermediate  
**Tags:** lat  
**Answer:** Time to first token vs time per output token — UX both matter.

**Self-check:** Optimize each?

### Q7. Model cascade?
**Level:** Advanced  
**Tags:** cascade  
**Answer:** Small model first; escalate hard queries to large — save cost.

**Self-check:** Routing?

### Q8. Why GPUs for LLMs?
**Level:** Basic  
**Tags:** gpu  
**Answer:** Massive parallel matmuls for attention/FFN.

**Self-check:** Memory bound decode?

### Q9. Tensor vs pipeline vs data parallel?
**Level:** Advanced  
**Tags:** dist  
**Answer:** Split weights / layers / batches across devices for training/serving.

**Self-check:** MoE expert parallel?

### Q10. Cost per 1M tokens levers?
**Level:** Stretch  
**Tags:** cost  
**Answer:** Model size, quant, batching, caching, prompt length, output length, provider mix.

**Self-check:** Measure?

### Q11. Streaming tokens?
**Level:** Intermediate  
**Tags:** stream  
**Answer:** Send partial output for UX; still billed for full generation.

**Self-check:** Cancel mid-way?

### Q12. Serving guardrails?
**Level:** Advanced  
**Tags:** safety  
**Answer:** Input/output filters, policy models, rate limits, tool allowlists.

**Self-check:** Bypass risks?

### Q13. Long context cost?
**Level:** Basic  
**Tags:** context2  
**Answer:** Attention/KV memory grow with tokens — $ and latency.

**Self-check:** RAG cheaper when?

### Q14. Prefix caching?
**Level:** Advanced  
**Tags:** prefix  
**Answer:** Reuse KV for shared system prompts across requests.

**Self-check:** Hit rate?

### Q15. Medusa / multi-head draft ideas?
**Level:** Stretch  
**Tags:** spec2  
**Answer:** Parallel draft heads for speculative tokens — research/serving frontier awareness.

**Self-check:** Tradeoff?

### Q16. GGUF awareness?
**Level:** Intermediate  
**Tags:** gguf  
**Answer:** Popular quantized format for local llama.cpp-style inference.

**Self-check:** When use?

### Q17. AWQ/GPTQ high level?
**Level:** Advanced  
**Tags:** awq  
**Answer:** Post-training weight quantization methods with calibration.

**Self-check:** Activation-aware?

### Q18. Why larger batches help GPUs?
**Level:** Basic  
**Tags:** batch2  
**Answer:** Higher utilization until memory limits.

**Self-check:** Decode batching harder?

### Q19. Serve many LoRAs?
**Level:** Stretch  
**Tags:** multi-lora  
**Answer:** Base shared + swap adapters; or merge; memory scheduling.

**Self-check:** Isolation?

### Q20. What to monitor in LLM service?
**Level:** Advanced  
**Tags:** observ  
**Answer:** Latency, tokens/s, error/refusal rates, groundedness, cost, GPU mem, queue depth.

**Self-check:** Alerting?

### Q21. Timeouts & cancellations?
**Level:** Intermediate  
**Tags:** timeout  
**Answer:** Bound generation; cancel frees GPU; client disconnect handling.

**Self-check:** Stuck requests?

### Q22. Noisy neighbor in multi-tenant inference?
**Level:** Advanced  
**Tags:** fair  
**Answer:** Quotas, separate pools, priority queues.

**Self-check:** SLO tiers?

### Q23. CPU inference when?
**Level:** Basic  
**Tags:** cpu  
**Answer:** Small models, batch offline, edge — otherwise GPU/accelerator.

**Self-check:** Quant on CPU?

### Q24. Disaggregated prefill/decode?
**Level:** Stretch  
**Tags:** disagg  
**Answer:** Separate hardware pools for prefill vs decode stages — advanced serving.

**Self-check:** Why?

### Q25. Why sampling over beam for chat?
**Level:** Intermediate  
**Tags:** beam2  
**Answer:** Beam often dull/repetitive; sampling more natural dialogue.

**Self-check:** Code exceptions?

