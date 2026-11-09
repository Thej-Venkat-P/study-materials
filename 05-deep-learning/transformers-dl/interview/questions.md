<!-- kb_id: dl-xf-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — Transformers

**Style:** beginner-detailed · **Count:** 10

Attention & encoder/decoder.

### Q1. Self-attention in plain English?
**Level:** Intermediate  
**Tags:** attn

**Terms to know:**
- **Query/Key/Value:** Projections used to compute attention.
- **Attention weight:** How much to mix each token.

**Answer:**
Each token asks which others matter (Q·K), then mixes their Values—captures relationships at any distance.

**Example:**
pronoun resolving 'it'

**Self-check:** Why scale by √d?

### Q2. Causal vs bidirectional attention?
**Level:** Intermediate  
**Tags:** mask

**Terms to know:**
- **Causal mask:** Forbid attending to future tokens.

**Answer:**
Bidirectional (BERT) sees both sides for understanding; causal (GPT) only past for generation.

**Example:**
triangle mask matrix

**Self-check:** Which for chat generation?

### Q3. Multi-head attention?
**Level:** Intermediate  
**Tags:** mha

**Terms to know:**
- **Head:** One attention subspace.

**Answer:**
Multiple heads learn different relation types in parallel; outputs combine.

**Example:**
8 heads

**Self-check:** Tradeoff with head dim?

### Q4. Why positional encodings?
**Level:** Intermediate  
**Tags:** pos

**Terms to know:**
- **Positional encoding:** Inject order info.
- **RoPE:** Rotary position embeddings.

**Answer:**
Plain attention is permutation-invariant—positions needed. Modern LLMs often use RoPE.

**Example:**
sin/cos or RoPE

**Self-check:** Absolute vs relative?

### Q5. Encoder vs decoder vs enc-dec?
**Level:** Basic  
**Tags:** arch

**Terms to know:**
- **Encoder-only:** Bidirectional understanding.
- **Decoder-only:** Causal generation.

**Answer:**
BERT understand; GPT generate; T5 seq2seq. Frontier chat mostly decoder-only.

**Example:**
classify with encoder

**Self-check:** Can BERT freely write essays?

### Q6. FFN in a Transformer block?
**Level:** Intermediate  
**Tags:** ffn

**Terms to know:**
- **FFN:** Position-wise feed-forward MLP.

**Answer:**
After attention, each token passes through the same MLP; MoE replaces this sparsely.

**Example:**
expand then project

**Self-check:** MoE relation?

### Q7. Why Transformers beat RNNs for NLP training?
**Level:** Intermediate  
**Tags:** parallel

**Terms to know:**
- **Parallelism:** Compute many positions at once.

**Answer:**
Attention trains with parallelism over sequence; RNNs are serial in time.

**Example:**
GPU utilization

**Self-check:** Decode still serial why?

### Q8. KV cache link?
**Level:** Advanced  
**Tags:** infer

**Terms to know:**
- **KV cache:** Store past K/V for fast decode.

**Answer:**
Causal generation reuses past Keys/Values—critical for serving.

**Example:**
chat history grows memory

**Self-check:** Memory scales with?

### Q9. Cross-attention?
**Level:** Advanced  
**Tags:** cross

**Terms to know:**
- **Cross-attention:** Queries from one sequence, K/V from another.

**Answer:**
Used in encoder-decoder so decoder attends to encoder outputs (translation).

**Example:**
T5/BART

**Self-check:** In decoder-only?

### Q10. Quadratic cost?
**Level:** Advanced  
**Tags:** complexity

**Terms to know:**
- **O(T²):** Attention cost vs sequence length T.

**Answer:**
Vanilla attention memory/compute grows with T²—motivates efficient variants and RAG.

**Example:**
long document

**Self-check:** Mitigations?

