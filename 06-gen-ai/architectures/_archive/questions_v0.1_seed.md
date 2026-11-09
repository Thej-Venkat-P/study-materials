<!-- kb_id: genai-arch-interview | version: 1.0 | status: active | added: 2026-07-19 -->
# Interview Questions — LLM Architectures
Levels: **Basic** · **Intermediate** · **Advanced** · **Stretch**

### Q1. GPT vs BERT?
**Level:** Basic  
**Tags:** gpt-bert  
**Answer:** GPT: decoder-only causal LM → generation. BERT: encoder-only bidirectional MLM → understanding/embeddings/classification.

**Self-check:** Can BERT generate text freely?

### Q2. Why are frontier LLMs mostly decoder-only in 2026?
**Level:** Intermediate  
**Tags:** why-decoder  
**Answer:** Simpler to scale/train/serve; causal mask enables KV-cache generation; strong enough for many NLU tasks at scale.

**Self-check:** When still use encoders?

### Q3. What is Mixture of Experts? Tradeoffs?
**Level:** Advanced  
**Tags:** moe  
**Answer:** Router activates top-k expert FFNs per token → more total params with less active compute. Challenges: memory, load balance, serving complexity.

**Self-check:** Name a known MoE-style model family.

### Q4. What is RoPE (rotary embeddings)?
**Level:** Advanced  
**Tags:** rope  
**Answer:** Encodes relative position by rotating Q/K — common in modern LLMs vs absolute sinusoidal embeddings.

**Self-check:** Why relative position helps?

### Q5. State-space models vs transformers?
**Level:** Stretch  
**Tags:** ssm  
**Answer:** SSMs aim for efficient long sequence modeling with different compute/memory tradeoffs; transformers remain dominant generalists — know as landscape awareness.

**Self-check:** When might SSM help?

<!-- superseded -->
