<!-- kb_id: genai-llm-interview | version: 1.0 | status: active | added: 2026-07-19 -->
# Interview Questions — LLM Foundations
Levels: **Basic** · **Intermediate** · **Advanced** · **Stretch**

### Q1. What is an LLM?
**Level:** Basic  
**Tags:** llm  
**Answer:** Large neural language model (usually transformer) trained to predict tokens; generates by iterative sampling.

**Self-check:** What is a token?

### Q2. What are embeddings?
**Level:** Basic  
**Tags:** embeddings  
**Answer:** Dense vectors representing meaning; similar items nearby; used for search/RAG/classification features.

**Self-check:** Cosine vs dot product?

### Q3. BPE idea?
**Level:** Intermediate  
**Tags:** tokenize  
**Answer:** Build vocab by merging frequent pairs — balances vocab size vs sequence length; handles rare words via pieces.

**Self-check:** WordPiece vs SentencePiece high level?

### Q4. What limits context length?
**Level:** Intermediate  
**Tags:** context  
**Answer:** Attention memory/compute ~ sequence length (arch dependent), positional schemes, quality degradation — RAG often cheaper than ultra-long context.

**Self-check:** Tradeoff vs retrieval?

<!-- superseded -->
