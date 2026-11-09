<!-- kb_id: genai-prompt-interview | version: 1.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Prompting & Eval
Levels: **Basic** · **Intermediate** · **Advanced** · **Stretch**

### Q1. Prompt engineering best practices?
**Level:** Basic  
**Tags:** prompt  
**Answer:** Clear role/task, constraints, examples, output schema, relevant context; iterate with eval set.

**Self-check:** JSON mode use case?

### Q2. Chain-of-thought?
**Level:** Intermediate  
**Tags:** cot  
**Answer:** Ask model to reason step-by-step — helps some reasoning tasks; may increase tokens/cost; verify with tools for facts.

**Self-check:** When avoid CoT?

### Q3. Mitigate hallucinations?
**Level:** Intermediate  
**Tags:** hallucination  
**Answer:** RAG/citations, tool checks, lower T for factual tasks, self-critique, refuse when unsure, human review high stakes.

**Self-check:** How measure?

### Q4. How evaluate an LLM feature?
**Level:** Advanced  
**Tags:** eval  
**Answer:** Offline gold sets + rubrics, task metrics, LLM-as-judge carefully calibrated, online A/B, safety evals, cost/latency SLOs.

**Self-check:** Why LLM-as-judge can fail?

<!-- superseded -->
