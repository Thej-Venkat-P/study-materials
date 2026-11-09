<!-- kb_id: genai-train-interview-v2 | version: 2.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Training & Alignment

**Count:** 25

### Q1. What is pretraining for LLMs?
**Level:** Basic  
**Tags:** pretrain  
**Answer:** Self-supervised next-token (or MLM) on huge corpora to learn general language/world stats.

**Self-check:** Compute scale?

### Q2. What is SFT?
**Level:** Intermediate  
**Tags:** sft  
**Answer:** Supervised fine-tuning on instruction/response pairs to follow formats.

**Self-check:** Data quality?

### Q3. RLHF steps?
**Level:** Intermediate  
**Tags:** rlhf  
**Answer:** SFT model → collect preferences → train reward model → RL optimize policy (PPO-like).

**Self-check:** Reward hacking?

### Q4. DPO vs RLHF?
**Level:** Intermediate  
**Tags:** dpo  
**Answer:** DPO optimizes preference pairs directly without separate RM/RL loop — simpler ops.

**Self-check:** When RLHF still?

### Q5. LoRA math intuition?
**Level:** Advanced  
**Tags:** lora  
**Answer:** Freeze W; learn ΔW≈BA low-rank. Few trainable params.

**Self-check:** Rank tradeoffs?

### Q6. QLoRA?
**Level:** Advanced  
**Tags:** qlora  
**Answer:** 4-bit quant base + LoRA adapters for consumer GPU FT.

**Self-check:** Quality vs LoRA?

### Q7. PEFT catalog?
**Level:** Advanced  
**Tags:** peft  
**Answer:** LoRA, adapters, prefix/prompt tuning, (IA)³ — choose by VRAM & serving.

**Self-check:** Multi-tenant?

### Q8. Catastrophic forgetting?
**Level:** Intermediate  
**Tags:** catastrophic  
**Answer:** FT overwrites prior skills — mitigate with careful data mix, lower LR, PEFT.

**Self-check:** Eval regressions?

### Q9. Constitutional AI idea?
**Level:** Stretch  
**Tags:** const  
**Answer:** Critique/revise with principles — Anthropic-style alignment path awareness.

**Self-check:** vs RLHF?

### Q10. FT data curation?
**Level:** Advanced  
**Tags:** data  
**Answer:** Dedup, PII scrub, diversity, difficulty mix, human review spot checks.

**Self-check:** Synthetic data risks?

### Q11. Eval during FT?
**Level:** Intermediate  
**Tags:** evalft  
**Answer:** Held-out instructions, safety sets, capability suites, qualitative diffs.

**Self-check:** Overfit to eval?

### Q12. Continued pretraining?
**Level:** Stretch  
**Tags:** contpre  
**Answer:** Domain corpus before SFT for specialized jargon (legal/code).

**Self-check:** vs RAG?

### Q13. Model merging?
**Level:** Advanced  
**Tags:** merge  
**Answer:** Weight average/soup of specialists — cheap ensembling-ish.

**Self-check:** Failure modes?

### Q14. Prompting vs FT?
**Level:** Basic  
**Tags:** promptft  
**Answer:** Prompt first; FT when style/reliability needs weights change.

**Self-check:** Cost?

### Q15. FT epochs guidance?
**Level:** Intermediate  
**Tags:** epoch  
**Answer:** Often 1–3; watch val loss; small LR.

**Self-check:** Overfit signs?

### Q16. Full FT risks?
**Level:** Advanced  
**Tags:** full  
**Answer:** Expensive, forgetting, harder rollback vs adapters.

**Self-check:** When justified?

### Q17. RLAIF?
**Level:** Stretch  
**Tags:** rlaif  
**Answer:** AI feedback instead of/in addition to humans for scale.

**Self-check:** Bias amplify?

### Q18. Chat template formats?
**Level:** Intermediate  
**Tags:** chat  
**Answer:** Special tokens for roles — must match training template at infer.

**Self-check:** Mismatch bug?

### Q19. Safety FT?
**Level:** Advanced  
**Tags:** safety  
**Answer:** Refusal datasets, red-team, eval harmful asks without capability collapse.

**Self-check:** Over-refusal?

### Q20. Instruction dataset example?
**Level:** Basic  
**Tags:** instr  
**Answer:** User asks summarize; assistant returns summary — thousands of diverse tasks.

**Self-check:** Diversity why?

### Q21. Preference pair quality?
**Level:** Advanced  
**Tags:** pref  
**Answer:** Clear chosen/rejected; avoid label noise; cover edge cases.

**Self-check:** Annotator disagreement?

### Q22. Online preference learning?
**Level:** Stretch  
**Tags:** online  
**Answer:** Learn from production thumbs — distribution shift & feedback loops.

**Self-check:** Risks?

### Q23. Important FT hyperparameters?
**Level:** Intermediate  
**Tags:** hyper  
**Answer:** LR, rank (LoRA), batch, cutoff len, warmup, epochs.

**Self-check:** Sweep how?

### Q24. Regression testing models?
**Level:** Advanced  
**Tags:** eval-reg  
**Answer:** Golden prompts suite in CI before promote.

**Self-check:** Flaky sampling?

### Q25. Distillation for LLMs?
**Level:** Stretch  
**Tags:** distill  
**Answer:** Train small to mimic large — cost/latency.

**Self-check:** What transfers?

