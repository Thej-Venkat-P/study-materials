<!-- kb_id: genai-llm-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — LLM Foundations

**Style:** beginner-detailed · **Count:** 10

Tokens & generation.

### Q1. What is a token?
**Level:** Basic  
**Tags:** token

**Terms to know:**
- **Token:** Subword/text piece models read/write.
- **Tokenizer:** Algorithm mapping text↔token ids.

**Answer:**
Models don't see raw characters as 'words'; they see tokens. Limits and pricing count tokens.

**Example:**
BPE pieces

**Self-check:** Why tokens ≠ words?

### Q2. Next-token prediction?
**Level:** Basic  
**Tags:** lm

**Terms to know:**
- **Logits:** Raw scores before softmax.
- **Autoregressive:** Generate by repeating next-token steps.

**Answer:**
Train to predict next token; infer by sampling repeatedly.

**Example:**
'The capital of France is' → Paris

**Self-check:** Why hallucinations happen?

### Q3. Embeddings?
**Level:** Basic  
**Tags:** emb

**Terms to know:**
- **Embedding:** Dense vector for a token/text.

**Answer:**
Similar meanings → nearby vectors; used for search/RAG/classification features.

**Example:**
cosine similarity

**Self-check:** Static vs contextual?

### Q4. Temperature?
**Level:** Intermediate  
**Tags:** sample

**Terms to know:**
- **Temperature:** Softmax sharpness control.

**Answer:**
Higher → more random; lower → more peaked/deterministic-ish.

**Example:**
T=0.2 factual

**Self-check:** top-p?

### Q5. Context window?
**Level:** Intermediate  
**Tags:** ctx

**Terms to know:**
- **Context window:** Max tokens attended.

**Answer:**
Longer costs memory/$; quality can degrade; RAG often better for knowledge.

**Example:**
8k/128k/1M marketing

**Self-check:** Tradeoff vs retrieval?

### Q6. BPE idea?
**Level:** Intermediate  
**Tags:** bpe

**Terms to know:**
- **BPE:** Byte Pair Encoding merge algorithm.

**Answer:**
Start from chars/bytes; merge frequent pairs into vocab—handles rare words via pieces.

**Example:**
unhappiness → pieces

**Self-check:** OOVs?

### Q7. System vs user prompt?
**Level:** Intermediate  
**Tags:** prompt

**Terms to know:**
- **System prompt:** High-level policy/persona instructions.

**Answer:**
System sets rules; user gives task; hierarchy matters for safety.

**Example:**
You are a tutor...

**Self-check:** Jailbreak?

### Q8. Perplexity?
**Level:** Advanced  
**Tags:** ppl

**Terms to know:**
- **Perplexity:** exp(average negative log-likelihood).

**Answer:**
Lower means model finds test text more predictable—not the same as task quality.

**Example:**
compare LMs

**Self-check:** Why not enough alone?

### Q9. Few-shot prompting?
**Level:** Intermediate  
**Tags:** few

**Terms to know:**
- **Few-shot:** Provide examples in the prompt.

**Answer:**
Teaches format/task without weight updates—limited by context and brittleness.

**Example:**
2 examples then query

**Self-check:** When FT better?

### Q10. Determinism myths?
**Level:** Advanced  
**Tags:** det

**Terms to know:**
- **Non-determinism:** Same input may vary across runs/backends.

**Answer:**
Even T=0 can vary with batching/kernels—don't assume perfect reproducibility.

**Example:**
seed + still drifts

**Self-check:** How evaluate reliably?

