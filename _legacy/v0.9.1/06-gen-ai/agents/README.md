<!-- kb_id: genai-agents-readme | version: 6.0 -->
# Agents — Curriculum

**Audience:** tool-using LLM agents for products & interviews  
**Main medium:** `lessons/<module>/lesson.ipynb`

## How this curriculum was designed

Order follows industry teaching paths:

- Tools / ReAct before frameworks ([CMU LLMs](https://2025.cmu-llms.org/schedule/), Scaler GenAI)  
- Then **LangChain** building blocks → **LangGraph** orchestration ([DeepLearning.AI — AI Agents in LangGraph](https://www.deeplearning.ai/courses/ai-agents-in-langgraph), LangChain Academy)  
- Multi-agent last; eval/safety always

Optional deps (not required for smokes): `pip install langchain langchain-core langgraph`

## Curriculum map

| # | Module | Focus | Est. |
|---|--------|-------|------|
| 01 | [what is an agent](lessons/01_what_is_an_agent/) | Definition & when not to | 45–60m |
| 02 | [tools & schemas](lessons/02_tools_and_schemas/) | Function calling | 60–75m |
| 03 | [ReAct loop](lessons/03_react_loop/) | Thought–Act–Observe | 75–90m |
| 04 | [LangChain](lessons/04_langchain_building_blocks/) | Chains, tools, memory | 75–90m |
| 05 | [LangGraph](lessons/05_langgraph_orchestration/) | StateGraph, HITL | 90–120m |
| 06 | [multi-agent](lessons/06_multi_agent_patterns/) | Supervisor patterns | 60–75m |
| 07 | [eval & safety](lessons/07_eval_safety_production/) | Traces, injection | 60–75m |

Interview: [`interview/questions.md`](interview/questions.md)

**Prior:** [`../rag/`](../rag/)
