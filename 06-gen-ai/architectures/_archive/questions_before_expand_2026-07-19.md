<!-- kb_id: genai-arch-v3 | version: 3.0 | status: active | added: 2026-07-19 -->
# Interview Questions — GenAI Architectures

**Style:** beginner-detailed · **Count:** 5

LLM concepts explained from first principles.

### Q1. What is an LLM, really?
**Level:** Basic  
**Tags:** llm

**Terms to know:**
- **LLM:** Large Language Model — a neural network trained to predict tokens in text at large scale.
- **Token:** A chunk of text (often a subword) that the model reads/writes.
- **Neural network:** A stack of math layers with adjustable weights learned from data.

**Answer:**
An LLM doesn't 'look up answers' like a database. During training it practices predicting the next token over huge text corpora, adjusting millions/billions of weights. At inference, it generates text by repeatedly predicting the next token from what came before. That is why it can sound fluent yet still invent facts (hallucinate)—it's optimizing plausibility, not truth.

**Example:**
Prompt: 'The capital of France is' → high probability for 'Paris'.

**Self-check:** Why can an LLM be wrong even when sounding confident?

### Q2. GPT vs BERT — what's the difference?
**Level:** Basic  
**Tags:** architectures

**Terms to know:**
- **Transformer:** Neural architecture built around attention mechanisms.
- **Causal / decoder-only (GPT-style):** Each token may only attend to previous tokens — good for generation.
- **Bidirectional / encoder-only (BERT-style):** Tokens can attend left and right — good for understanding tasks.

**Answer:**
BERT-style models are trained to understand text with both left and right context (masked language modeling historically). They shine at classification, NER, and embeddings. GPT-style models predict the next token using only past context; that matches left-to-right generation and powers chatbots. Most frontier assistants in 2026 are decoder-only. You generally don't use classic BERT to freely write long essays.

**Example:**
Sentiment classification → BERT-like encoder. Chat assistant → GPT-like decoder.

**Self-check:** Can encoder-only BERT generate an open-ended paragraph naturally? Why?

### Q3. What is RAG?
**Level:** Intermediate  
**Tags:** rag

**Terms to know:**
- **RAG:** Retrieval-Augmented Generation — fetch relevant documents and put them into the prompt before generating.
- **Embedding:** A vector representation of text for similarity search.
- **Vector index / vector DB:** Store that supports fast approximate nearest-neighbor search over embeddings.

**Answer:**
LLMs have knowledge cutoffs and don't know your private docs. RAG retrieves relevant chunks from your knowledge base and feeds them to the model as context so answers can be grounded and citable. Pipeline: ingest → chunk → embed → index → retrieve → (rerank) → generate → cite. Prefer RAG for changing/private knowledge; fine-tune for style/format habits.

**Example:**
Company wiki RAG: retrieve HR policy paragraphs, then answer 'How many vacation days?' with citations.

**Self-check:** Name three ways RAG can still fail.

### Q4. What is Mixture of Experts (MoE)?
**Level:** Advanced  
**Tags:** moe

**Terms to know:**
- **Expert:** A specialized feed-forward subnetwork inside the model.
- **Router / gating network:** Tiny network that chooses which experts handle each token.
- **Sparse activation:** Only some parameters are used for a given token.

**Answer:**
Instead of one dense feed-forward layer used for every token, MoE has many experts. A router picks the top-k experts per token. This increases total parameter capacity without paying full dense compute every time. Tradeoffs: higher memory to store experts, load-balancing problems, more complex serving. Mentioned in systems like Switch Transformer / Mixtral-style designs.

**Example:**
Analogy: a hospital with many specialists; triage (router) sends each patient to 1–2 specialists, not every doctor.

**Self-check:** Why might MoE be memory-heavy even if FLOPs per token are lower?

### Q5. What is a KV cache?
**Level:** Advanced  
**Tags:** inference

**Terms to know:**
- **KV cache:** Stored Key/Value tensors from previous tokens so decoding doesn't recompute them.
- **Prefill:** Processing the prompt.
- **Decode:** Generating new tokens one by one.

**Answer:**
During generation, attention needs information from all previous tokens. Recomputing that from scratch every step is wasteful. The KV cache stores past Keys and Values. This makes decode much faster but uses memory that grows with context length and batch size—often the bottleneck in serving.

**Example:**
Chat with long history: memory rises as the conversation grows unless you truncate/summarize.

**Self-check:** How does quantization help KV-cache-limited serving?

### Q6. What is hallucination and how do you reduce it?
**Level:** Intermediate  
**Tags:** reliability

**Terms to know:**
- **Hallucination:** Model produces fluent text that is not grounded in facts or provided sources.
- **Grounding:** Constraining answers to retrieved evidence or tools.

**Answer:**
Because models predict plausible next tokens, they can invent citations, APIs, or facts. Mitigations: RAG with cite-or-abstain instructions, tool use (search/DB), lower temperature for factual tasks, require structured outputs, evaluation harnesses, and human review for high stakes. You cannot eliminate risk entirely—design the product assuming mistakes happen.

**Example:**
If sources don’t contain the answer, the prompt says “Say you don’t know” instead of guessing.

**Self-check:** Write a prompt rule that reduces unsupported medical advice.

### Q7. LoRA / PEFT in plain English?
**Level:** Intermediate  
**Tags:** finetune

**Terms to know:**
- **Fine-tuning:** Updating model weights on your data.
- **PEFT:** Parameter-Efficient Fine-Tuning — train a small subset/adapters.
- **LoRA:** Low-Rank Adaptation — train small low-rank matrices instead of full weights.

**Answer:**
Full fine-tuning updates billions of parameters—expensive and can overwrite prior skills. LoRA freezes the base model and learns tiny adapter layers that steer behavior. You can swap adapters per task/tenant and use less GPU memory. QLoRA keeps the base quantized (lower memory) while training LoRA adapters.

**Example:**
One base model + separate LoRA adapters for “support tone” vs “legal brief tone.”

**Self-check:** When is full fine-tuning still justified?
