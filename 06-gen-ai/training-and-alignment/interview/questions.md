<!-- kb_id: genai-train-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — Training & Alignment

**Style:** beginner-detailed · **Count:** 10

SFT, RLHF, LoRA.

### Q1. Pretrain vs SFT?
**Level:** Basic  
**Tags:** stack

**Terms to know:**
- **Pretrain:** Next-token on huge corpora.
- **SFT:** Supervised fine-tune on instructions.

**Answer:**
Pretrain builds general skills; SFT teaches following instructions/format.

**Example:**
instruction pairs

**Self-check:** SFT-only weakness?

### Q2. RLHF idea?
**Level:** Intermediate  
**Tags:** rlhf

**Terms to know:**
- **Reward model:** Model scoring preferred answers.
- **Policy:** The LLM being optimized.

**Answer:**
Collect preferences → train reward model → optimize policy with RL—aligns to human prefs/safety.

**Example:**
thumbs up/down data

**Self-check:** Reward hacking?

### Q3. DPO vs RLHF?
**Level:** Advanced  
**Tags:** dpo

**Terms to know:**
- **DPO:** Direct Preference Optimization.

**Answer:**
Optimizes on preference pairs more directly without a separate RL loop—often simpler ops.

**Example:**
chosen/rejected pairs

**Self-check:** When RLHF still?

### Q4. LoRA?
**Level:** Intermediate  
**Tags:** lora

**Terms to know:**
- **Adapter:** Small trainable module on frozen base.

**Answer:**
Train low-rank updates instead of all weights—cheap, swappable, less forgetting.

**Example:**
rank r=8

**Self-check:** QLoRA?

### Q5. When fine-tune vs RAG?
**Level:** Intermediate  
**Tags:** choice

**Terms to know:**
- **Fresh knowledge:** Docs that change.

**Answer:**
RAG for knowledge/citations; FT for style/format/tools; often both.

**Example:**
HR wiki → RAG

**Self-check:** CEO wants FT on Confluence—reply?

### Q6. Catastrophic forgetting?
**Level:** Advanced  
**Tags:** forget

**Terms to know:**
- **Forgetting:** New training erases old skills.

**Answer:**
Mitigate with data mix, lower LR, PEFT instead of full FT; regression evals.

**Example:**
math skill drops after FT

**Self-check:** How detect?

### Q7. Preference data quality?
**Level:** Advanced  
**Tags:** data

**Terms to know:**
- **Annotator disagreement:** Humans disagree on better answer.

**Answer:**
Clear guidelines, multiple raters, cover edge cases; noisy prefs hurt alignment.

**Example:**
safety edge cases

**Self-check:** Synthetic prefs risk?

### Q8. Chat templates?
**Level:** Intermediate  
**Tags:** template

**Terms to know:**
- **Special tokens:** Markers for roles/turns.

**Answer:**
Must match training template at inference or quality/safety breaks.

**Example:**
<|user|> ...

**Self-check:** Mismatch bug symptom?

### Q9. Safety fine-tuning?
**Level:** Advanced  
**Tags:** safety

**Terms to know:**
- **Refusal:** Model declines disallowed requests.
- **Over-refusal:** Refuses benign asks.

**Answer:**
Balance helpfulness and harmlessness with eval suites.

**Example:**
red team set

**Self-check:** Metric for over-refusal?

### Q10. Full FT when?
**Level:** Advanced  
**Tags:** full

**Terms to know:**
- **Full fine-tune:** Update all weights.

**Answer:**
When adapters can't reach quality and you can afford compute/risk—still keep evals/rollback.

**Example:**
domain language heavy

**Self-check:** Rollback story?

