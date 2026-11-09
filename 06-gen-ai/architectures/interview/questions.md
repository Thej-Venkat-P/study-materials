<!-- kb_id: genai-arch-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — LLM Architectures

**Style:** beginner-detailed · **Count:** 10

GPT/BERT/MoE families.

### Q1. Decoder-only vs encoder-only?
**Level:** Basic  
**Tags:** arch

**Terms to know:**
- **Decoder-only:** Causal LM for generation (GPT).
- **Encoder-only:** Bidirectional understanding (BERT).

**Answer:**
Chat/generation → decoder-only; classic NLU classification → encoder-only (or modern decoder with prompts).

**Example:**
BERT CLS vs GPT generate

**Self-check:** Enc-dec example?

### Q2. What is MoE?
**Level:** Intermediate  
**Tags:** moe

**Terms to know:**
- **Mixture of Experts:** Sparse layers routing tokens to expert FFNs.
- **Router:** Chooses which experts run.

**Answer:**
Activates a few experts per token—more parameters without full compute every step; load balancing matters.

**Example:**
Mixtral-style

**Self-check:** Failure mode?

### Q3. Why multi-head attention?
**Level:** Intermediate  
**Tags:** mha

**Terms to know:**
- **Head:** Separate attention subspace.

**Answer:**
Different heads learn different relations; concatenated then projected.

**Example:**
8–64 heads

**Self-check:** Head dim tradeoff?

### Q4. Positional encoding families?
**Level:** Intermediate  
**Tags:** pos

**Terms to know:**
- **RoPE:** Rotary embeddings used in many modern LMs.
- **ALiBi:** Bias based on distance.

**Answer:**
Inject order; RoPE common; length extrapolation is researchy—validate long-context claims.

**Example:**
RoPE in LLaMA

**Self-check:** Absolute sin/cos?

### Q5. What changed from Transformers paper to GPT-3 era?
**Level:** Advanced  
**Tags:** hist

**Terms to know:**
- **Scaling laws:** Predictable gains from scale.
- **In-context learning:** Few-shot via prompt.

**Answer:**
Scale + data + decoder-only recipe unlocked emergent prompting behaviors.

**Example:**
GPT-3 few-shot

**Self-check:** Is it magic?

### Q6. Encoder-decoder use cases?
**Level:** Intermediate  
**Tags:** t5

**Terms to know:**
- **Seq2seq:** Map input sequence to output sequence.

**Answer:**
Translation, summarization, some FLAN/T5 instruction models—still useful; chat often decoder-only.

**Example:**
T5 translate

**Self-check:** Cross-attention role?

### Q7. Sparse attention idea?
**Level:** Advanced  
**Tags:** sparse

**Terms to know:**
- **Sparse attention:** Attend to subset of tokens to cut cost.

**Answer:**
Trade exact full attention for long-context efficiency—quality depends on pattern.

**Example:**
local+global windows

**Self-check:** When full attention needed?

### Q8. Tokenizer coupling?
**Level:** Basic  
**Tags:** tok

**Terms to know:**
- **Vocab:** Set of tokens.

**Answer:**
Architecture assumes a tokenizer; mismatch breaks models. Don't mix tokenizers across checkpoints.

**Example:**
same BPE as training

**Self-check:** Byte-level tokenizers?

### Q9. State-space / hybrid models?
**Level:** Advanced  
**Tags:** ssm

**Terms to know:**
- **SSM:** State space models for long sequences.
- **Hybrid:** Attention + SSM blocks.

**Answer:**
Aim for long context with better scaling than T² attention; evaluate carefully vs Transformers.

**Example:**
Mamba-like

**Self-check:** What to check in evals?

### Q10. Practical pick for RAG backend LM?
**Level:** Intermediate  
**Tags:** choice

**Terms to know:**
- **Instruction-tuned:** Follows prompts better than base.

**Answer:**
Prefer instruction/chat models with tool/JSON reliability; size vs latency/cost; cite-or-abstain behavior.

**Example:**
7B instruct vs 70B

**Self-check:** When smaller wins?

