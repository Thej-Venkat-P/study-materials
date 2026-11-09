<!-- kb_id: genai-infer-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — Inference & Serving

**Style:** beginner-detailed · **Count:** 10

KV cache, quant, serving.

### Q1. KV cache?
**Level:** Intermediate  
**Tags:** kv

**Terms to know:**
- **KV cache:** Stored past Keys/Values for decode.

**Answer:**
Avoids recomputing attention history each new token; memory grows with context×layers×batch.

**Example:**
long chat uses more GPU RAM

**Self-check:** Prefill vs decode?

### Q2. Why quantize?
**Level:** Intermediate  
**Tags:** quant

**Terms to know:**
- **Quantization:** Use fewer bits for weights/activations.

**Answer:**
Smaller memory/faster; possible quality loss—validate on evals.

**Example:**
INT4/INT8

**Self-check:** When not?

### Q3. TTFT vs tokens/sec?
**Level:** Intermediate  
**Tags:** ux

**Terms to know:**
- **TTFT:** Time to first token.

**Answer:**
Users feel waiting for first token and then streaming speed—optimize both.

**Example:**
speculative decoding helps throughput

**Self-check:** Which hurts chat UX more?

### Q4. Continuous batching?
**Level:** Advanced  
**Tags:** batch

**Terms to know:**
- **Continuous batching:** Scheduler packs decode steps across requests.

**Answer:**
Improves GPU utilization vs naive one-request-at-a-time.

**Example:**
vLLM-style serving

**Self-check:** Fairness issue?

### Q5. Speculative decoding?
**Level:** Advanced  
**Tags:** spec

**Terms to know:**
- **Draft model:** Smaller model proposing tokens.

**Answer:**
Draft proposes; large verifies—speedup if acceptance high.

**Example:**
2–3× claims

**Self-check:** Low accept rate effect?

### Q6. Model cascade?
**Level:** Advanced  
**Tags:** cascade

**Terms to know:**
- **Cascade:** Route easy queries to small models.

**Answer:**
Save cost by escalating only hard cases to large models.

**Example:**
classifier router

**Self-check:** Risk?

### Q7. GPU memory bound decode?
**Level:** Advanced  
**Tags:** hw

**Terms to know:**
- **Memory bandwidth:** How fast data moves to compute units.

**Answer:**
Decode often limited by reading KV/weights more than raw FLOPs.

**Example:**
idle FLOPs still slow

**Self-check:** Quant helps how?

### Q8. Streaming tokens?
**Level:** Basic  
**Tags:** stream

**Terms to know:**
- **Streaming:** Send partial output as generated.

**Answer:**
Better UX; still pay for full generation; handle cancel.

**Example:**
chat UI typing

**Self-check:** Client disconnect?

### Q9. Multi-tenant isolation?
**Level:** Advanced  
**Tags:** multi

**Terms to know:**
- **Noisy neighbor:** One tenant hurts others' latency.

**Answer:**
Quotas, pools, priorities, separate deployments for strict SLOs.

**Example:**
rate limits per API key

**Self-check:** SLO tiers?

### Q10. What to monitor?
**Level:** Intermediate  
**Tags:** obs

**Terms to know:**
- **Observability:** Metrics/logs/traces for health.

**Answer:**
Latency, tokens/s, errors/refusals, cost, GPU mem, queue depth, quality samples.

**Example:**
p99 TTFT alert

**Self-check:** Offline vs online quality?

