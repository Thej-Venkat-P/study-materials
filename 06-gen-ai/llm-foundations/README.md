<!-- kb_id: genai-llm-readme | version: 5.0 -->
# LLM Foundations — Curriculum

**Audience:** beginner with Python → interview-ready on how LLMs work  
**Main medium:** `lessons/<module>/lesson.ipynb`

## How this curriculum was designed

Ordering follows common LLM course progressions:

- [CMU LLMs Fall 2025](https://2025.cmu-llms.org/schedule/) — building blocks → transformers → tokenization early  
- [Scaler GenAI syllabus](https://www.scaler.com/blog/generative-ai-course-syllabus-topics-tools-projects/) — foundations before prompting/RAG  
- Industry learning paths: tokens/embeddings/generation **before** agents

## Curriculum map

| # | Module | What you learn | Est. |
|---|--------|----------------|------|
| 01 | [`01_what_is_an_llm`](lessons/01_what_is_an_llm/) | Next-token mental model; capabilities/limits | 45–60m |
| 02 | [`02_tokens_and_tokenizers`](lessons/02_tokens_and_tokenizers/) | Subwords; BPE intuition; billing | 45–60m |
| 03 | [`03_embeddings_and_similarity`](lessons/03_embeddings_and_similarity/) | Vectors; cosine; bridge to RAG | 45–60m |
| 04 | [`04_generation_sampling`](lessons/04_generation_sampling/) | Softmax; temperature; top-p | 60–75m |
| 05 | [`05_context_windows_limits`](lessons/05_context_windows_limits/) | Context as scarce resource | 30–45m |
| 06 | [`06_mental_model_recap`](lessons/06_mental_model_recap/) | End-to-end checklist | 30–45m |

Interview: [`interview/questions.md`](interview/questions.md)

## Outcomes

1. Explain generation as sampling from `P(next|context)`  
2. Distinguish tokens, embeddings, and logits  
3. Tune temperature/top-p with correct expectations  
4. Argue when RAG beats stuffing long context  
