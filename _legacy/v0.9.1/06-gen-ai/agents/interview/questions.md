<!-- kb_id: genai-rag-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — Agents

**Style:** beginner-detailed · **Count:** 10

Retrieval, grounding, tools.

### Q1. What is RAG?
**Level:** Basic  
**Tags:** rag

**Terms to know:**
- **Retrieve:** Fetch relevant docs.
- **Augment:** Put docs in the prompt.
- **Generate:** LLM answers grounded on them.

**Answer:**
Gives fresh/private knowledge and citations without always fine-tuning.

**Example:**
company wiki Q&A

**Self-check:** When FT instead?

### Q2. Chunking why hard?
**Level:** Intermediate  
**Tags:** chunk

**Terms to know:**
- **Chunk:** Passage unit embedded/indexed.
- **Overlap:** Shared tokens between neighbors.

**Answer:**
Too small → missing context; too big → noisy retrieval. Overlap and structure-aware splits help.

**Example:**
512-token chunks + 50 overlap

**Self-check:** Tables/code?

### Q3. Embedding search vs keyword?
**Level:** Intermediate  
**Tags:** retr

**Terms to know:**
- **Dense retrieval:** Vector similarity.
- **BM25:** Sparse lexical ranking.

**Answer:**
Hybrid often best: keywords for exact IDs; vectors for paraphrase.

**Example:**
invoice number vs 'refund policy'

**Self-check:** Reranker?

### Q4. Failure modes of RAG?
**Level:** Advanced  
**Tags:** fail

**Terms to know:**
- **Miss:** Retriever didn't find the fact.
- **Conflict:** Docs disagree.
- **Ignore:** Model ignores context.

**Answer:**
Measure retrieval recall and groundedness separately; cite-or-abstain; ACLs.

**Example:**
wrong top-k

**Self-check:** How eval?

### Q5. Agent vs single prompt?
**Level:** Intermediate  
**Tags:** agent

**Terms to know:**
- **Tool:** External action/API the model can call.
- **Loop:** Plan→act→observe.

**Answer:**
Agents use tools iteratively; more power and more failure modes (loops, unsafe calls).

**Example:**
search then calculate

**Self-check:** Guardrails?

### Q6. When not use an agent?
**Level:** Basic  
**Tags:** scope

**Terms to know:**
- **Deterministic pipeline:** Fixed steps without LLM control.

**Answer:**
If steps are known, a pipeline is cheaper/safer than an open-ended agent.

**Example:**
ETL then summarize

**Self-check:** Complexity tax?

### Q7. Citations requirements?
**Level:** Intermediate  
**Tags:** cite

**Terms to know:**
- **Grounded span:** Text supporting the claim.

**Answer:**
Force quotes/IDs; verify spans exist; don't trust model-invented citations.

**Example:**
answer + doc_id

**Self-check:** Hallucinated citation?

### Q8. ACL in RAG?
**Level:** Advanced  
**Tags:** security

**Terms to know:**
- **ACL:** Access control list.

**Answer:**
Retrieve only docs the user may see—filter at index/query time; never leak via prompt.

**Example:**
per-tenant indexes

**Self-check:** Prompt injection via docs?

### Q9. Memory for agents?
**Level:** Advanced  
**Tags:** memory

**Terms to know:**
- **Short-term:** Current dialogue/scratchpad.
- **Long-term:** Stored facts/vector memory.

**Answer:**
Persist summaries carefully; privacy and staleness matter.

**Example:**
user prefs store

**Self-check:** What not to store?

### Q10. Eval for RAG systems?
**Level:** Advanced  
**Tags:** eval

**Terms to know:**
- **Faithfulness:** Answer supported by context.
- **Answer relevance:** Addresses the question.

**Answer:**
Golden Qs, retrieval metrics, human rubrics, online feedback—version the whole stack.

**Example:**
50 gold pairs

**Self-check:** LLM-as-judge caveat?

<!-- module_map: see ../README.md | split from rag-and-agents 2026-07-29 -->
