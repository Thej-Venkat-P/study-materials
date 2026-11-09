<!-- kb_id: genai-prompt-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — Prompting & Eval

**Style:** beginner-detailed · **Count:** 10

Prompts and evaluation.

### Q1. What is prompt engineering?
**Level:** Basic  
**Tags:** prompt

**Terms to know:**
- **Prompt:** Input text steering model behavior.

**Answer:**
Specify task, constraints, format, examples; iterate with an eval set like code.

**Example:**
JSON schema output

**Self-check:** Vague prompt problem?

### Q2. Few-shot vs zero-shot?
**Level:** Basic  
**Tags:** shot

**Terms to know:**
- **Zero-shot:** Instructions only, no examples.

**Answer:**
Examples teach format; too many waste context; choose representative ones.

**Example:**
2 demos then ask

**Self-check:** Bad example effect?

### Q3. Chain-of-thought?
**Level:** Intermediate  
**Tags:** cot

**Terms to know:**
- **CoT:** Ask for step-by-step reasoning.

**Answer:**
Helps some reasoning tasks; costs tokens; may not be faithful—verify facts with tools.

**Example:**
show your steps

**Self-check:** When avoid?

### Q4. Hallucination mitigation?
**Level:** Intermediate  
**Tags:** halluc

**Terms to know:**
- **Grounding:** Tie answers to sources/tools.

**Answer:**
RAG, tools, cite-or-abstain, lower T, human review high stakes.

**Example:**
say I don't know

**Self-check:** Measure how?

### Q5. Prompt injection?
**Level:** Advanced  
**Tags:** security

**Terms to know:**
- **Prompt injection:** Malicious text overrides instructions.

**Answer:**
Untrusted user/doc content tries to change policy—isolate data, least privilege tools, detect.

**Example:**
ignore previous instructions...

**Self-check:** Indirect injection via docs?

### Q6. How evaluate prompts?
**Level:** Intermediate  
**Tags:** eval

**Terms to know:**
- **Golden set:** Fixed labeled examples for regression.

**Answer:**
Version prompts; run automatic checks + human rubrics; track regressions.

**Example:**
50 gold Qs

**Self-check:** LLM-as-judge risk?

### Q7. Structured outputs?
**Level:** Intermediate  
**Tags:** json

**Terms to know:**
- **Schema:** Expected fields/types.

**Answer:**
Ask for JSON; validate; use constrained decoding when available.

**Example:**
{"answer":...,"citations":[]}

**Self-check:** Parse failures?

### Q8. System prompt design?
**Level:** Intermediate  
**Tags:** system

**Terms to know:**
- **Policy:** Safety/behavior rules.

**Answer:**
Keep short, tested, explicit about refusals and tool use.

**Example:**
never invent citations

**Self-check:** Conflicts with user?

### Q9. Self-consistency?
**Level:** Advanced  
**Tags:** sc

**Terms to know:**
- **Self-consistency:** Sample multiple rationales; vote.

**Answer:**
Can improve reasoning at higher cost.

**Example:**
k=5 samples

**Self-check:** When not worth?

### Q10. Treat prompts like code?
**Level:** Basic  
**Tags:** process

**Terms to know:**
- **Regression:** Old cases still pass after changes.

**Answer:**
PR review, versioning, tests—don't edit prod prompts casually.

**Example:**
prompt v12 in git

**Self-check:** What belongs in changelog?

