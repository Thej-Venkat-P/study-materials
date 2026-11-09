<!-- kb_id: genai-prompt-interview-v2 | version: 2.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Prompting & Eval

**Count:** 25

### Q1. What is prompt engineering?
**Level:** Basic  
**Tags:** prompt  
**Answer:** Crafting inputs to reliably elicit desired behavior from a model.

**Self-check:** Iterate how?

### Q2. Few-shot prompting?
**Level:** Intermediate  
**Tags:** few  
**Answer:** Provide exemplars of input→output in the prompt.

**Self-check:** Example selection?

### Q3. CoT prompting?
**Level:** Intermediate  
**Tags:** cot  
**Answer:** Request step-by-step reasoning before answer.

**Self-check:** Faithfulness?

### Q4. Least-to-most / decomposition?
**Level:** Advanced  
**Tags:** decomp  
**Answer:** Break hard tasks into subproblems.

**Self-check:** Agent overlap?

### Q5. Structured outputs?
**Level:** Advanced  
**Tags:** schema  
**Answer:** Ask for JSON/schema; use constrained decoding when available.

**Self-check:** Validate?

### Q6. Role prompting?
**Level:** Intermediate  
**Tags:** role  
**Answer:** Assign persona/expertise — mild effect; clearer instructions stronger.

**Self-check:** Safety?

### Q7. Prompt eval harness?
**Level:** Advanced  
**Tags:** evalp  
**Answer:** Golden set, automatic checks, pairwise comparisons, version prompts.

**Self-check:** Drift?

### Q8. Automatic prompt optimization?
**Level:** Stretch  
**Tags:** opt  
**Answer:** Search/optimize prompts with algorithms — still need human review.

**Self-check:** Overfit prompts?

### Q9. System prompt design?
**Level:** Intermediate  
**Tags:** sys2  
**Answer:** Policy, tone, tool rules, refusal style — keep short & tested.

**Self-check:** Conflicts?

### Q10. Prompt injection defenses?
**Level:** Advanced  
**Tags:** inject  
**Answer:** Separate untrusted data, remind policy, tool least privilege, detect.

**Self-check:** User vs data?

### Q11. Clarity tips?
**Level:** Basic  
**Tags:** clear  
**Answer:** Specify format, constraints, audience, success criteria, examples.

**Self-check:** Ambiguity?

### Q12. Self-consistency?
**Level:** Intermediate  
**Tags:** self  
**Answer:** Sample multiple CoTs; majority vote.

**Self-check:** Cost?

### Q13. Prompting with retrieved context?
**Level:** Advanced  
**Tags:** ragp  
**Answer:** Instruct to use only sources; cite; say insufficient if missing.

**Self-check:** Ignore context fail?

### Q14. Multi-agent prompting?
**Level:** Stretch  
**Tags:** multi  
**Answer:** Debate/critic agents — complexity & cost rise.

**Self-check:** When worth?

### Q15. Decoding params for prompts?
**Level:** Intermediate  
**Tags:** temp3  
**Answer:** Facts: low T; creative: higher; cap max tokens.

**Self-check:** Stop seq?

### Q16. Jailbreak awareness?
**Level:** Advanced  
**Tags:** jail  
**Answer:** Adversarial prompts bypass policies — layered defenses + monitoring.

**Self-check:** Red team?

### Q17. Iterate prompts how?
**Level:** Basic  
**Tags:** iter  
**Answer:** Fail cases → revise → retest suite — treat like code.

**Self-check:** Versioning?

### Q18. Multilingual prompts?
**Level:** Intermediate  
**Tags:** lang  
**Answer:** Match user language; watch token costs; verify quality.

**Self-check:** Translate pivot?

### Q19. Tool-calling prompts?
**Level:** Advanced  
**Tags:** toolp  
**Answer:** Define tools clearly; require args schema; handle errors.

**Self-check:** Hallucinated tools?

### Q20. Latent CoT / scratchpads?
**Level:** Stretch  
**Tags:** latent  
**Answer:** Hidden reasoning channels in some systems — product implications.

**Self-check:** Transparency?

### Q21. Negative instructions?
**Level:** Intermediate  
**Tags:** neg  
**Answer:** Say what not to do — sometimes helps; positive specs often better.

**Self-check:** Example?

### Q22. Batch prompting?
**Level:** Advanced  
**Tags:** batchp  
**Answer:** Multiple items per call for cost — careful contamination between items.

**Self-check:** Delimiter?

### Q23. Specify output format?
**Level:** Basic  
**Tags:** out  
**Answer:** Bullets, JSON keys, length limits — reduces ambiguity.

**Self-check:** Post-parse?

### Q24. Prompt memory patterns?
**Level:** Intermediate  
**Tags:** memory  
**Answer:** Summarize history; store facts externally — don’t rely on infinite context.

**Self-check:** Privacy?

### Q25. Human vs auto eval for prompts?
**Level:** Stretch  
**Tags:** eval2  
**Answer:** Autos for regression; humans for nuance/safety.

**Self-check:** Agreement?

