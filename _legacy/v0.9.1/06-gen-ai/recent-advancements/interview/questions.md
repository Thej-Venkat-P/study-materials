<!-- kb_id: genai-adv-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — Recent Advancements

**Style:** beginner-detailed · **Count:** 10

Beginner-detailed bank for Recent Advancements.

### Q1. How do you stay current without drowning?
**Level:** Intermediate  
**Tags:** habits

**Terms to know:**
- **Theme tracking:** Follow problem patterns, not every launch.

**Answer:**
Weekly: 1–2 reputable summaries → half-page note → link to core lessons (RAG/MoE/serving).

**Example:**
dated markdown note

**Self-check:** What not to do?

### Q2. Why decoder-only dominance?
**Level:** Intermediate  
**Tags:** arch

**Terms to know:**
- **Decoder-only:** Causal LM architecture used by most assistants.

**Answer:**
Simpler to scale/train/serve; generation-native; strong enough for many tasks at scale.

**Example:**
GPT-style stack

**Self-check:** When encoders still win?

### Q3. Long context vs RAG tradeoff?
**Level:** Advanced  
**Tags:** context

**Terms to know:**
- **Context window:** Max tokens model can attend.

**Answer:**
Long context is costly and can still miss facts; RAG retrieves evidence cheaper/citeable for private/changing knowledge.

**Example:**
1M context marketing vs enterprise wiki RAG

**Self-check:** When long context helps?

### Q4. Inference economics themes?
**Level:** Advanced  
**Tags:** serving

**Terms to know:**
- **TTFT:** Time to first token.

**Answer:**
KV cache memory, quantization, speculative decoding, continuous batching, cascading models—cost/latency product work.

**Example:**
INT4 weights

**Self-check:** What metric for UX?

### Q5. Alignment stack today?
**Level:** Intermediate  
**Tags:** align

**Terms to know:**
- **SFT:** Supervised fine-tuning.
- **DPO/RLHF:** Preference optimization methods.

**Answer:**
Pretrain → SFT → preference methods; safety evals matter for shipping.

**Example:**
refusal datasets

**Self-check:** Failure of SFT-only?

### Q6. Agents hype vs reality?
**Level:** Advanced  
**Tags:** agents

**Terms to know:**
- **Tool use:** Model calls functions/APIs.

**Answer:**
Powerful but unreliable loops—need budgets, allowlists, evals, human oversight.

**Example:**
ReAct-style loop

**Self-check:** Main failure modes?

### Q7. Eval contamination?
**Level:** Advanced  
**Tags:** eval

**Terms to know:**
- **Contamination:** Test data seen in training.

**Answer:**
Public benchmarks may leak into train corpora—prefer fresh internal evals + humans.

**Example:**
private gold set

**Self-check:** Why leaderboard chasing fails?

### Q8. Multimodal trend?
**Level:** Intermediate  
**Tags:** mm

**Terms to know:**
- **Multimodal:** Text+image/audio/video models.

**Answer:**
Products accept screenshots/docs; architectures share/fuse modalities—still need grounding.

**Example:**
image + question → answer

**Self-check:** RAG for PDFs with tables?

### Q9. What to say in interviews about 'latest model X'?
**Level:** Basic  
**Tags:** comms

**Terms to know:**
- **Tradeoff thinking:** Latency/cost/quality/risk.

**Answer:**
Admit names change fast; discuss how you'd evaluate for the use case and operationalize.

**Example:**
bake-off on golden set

**Self-check:** Red flag answer?

### Q10. Append-only notes why?
**Level:** Basic  
**Tags:** kb

**Terms to know:**
- **Append-only:** Add dated files; don't erase history.

**Answer:**
Field changes; old notes remain context for what was believed when.

**Example:**
2026-07-*.md

**Self-check:** Where put new note in this repo?

