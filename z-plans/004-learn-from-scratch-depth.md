# Phase B′ — Learn-From-Scratch Depth Expansion

**Status:** In progress (user request 2026-07-19)  
**Target version:** `v0.2.0`  
**Supersedes priority list in:** `002-phase-b-depth-expansion.md` (that file remains as backlog ideas)

## Problem

v0.1.0 primers were too light for **learning from start**. Interview banks (~7–10 Qs) did not cover topic range. User exemplar (databases): SQL/NoSQL types, NoSQL families + pros/cons + situational fit (no NoSQL code), SQL from SELECT → nested/windows, plus many interview Qs.

## Quality bar (all categories)

Each high-signal subcategory must include:

1. **Study guide (Markdown)** — teach from zero: definitions → intuition → worked examples → pitfalls → interview cues  
2. **Progressive lessons** — numbered; SQL/Python/ML with runnable `.py`/`.ipynb` where code helps  
3. **Interview bank ≥25–40 Qs** spanning Basic → Stretch, covering *every* lesson topic  
4. **Updated README** — learning path order, not just topic bullets  

Old thin primers stay as `01_*` (still active) unless wrong; new deep material starts at `02_*`+.

## Research sources (this wave)

- Database fundamentals / SQL roadmaps (SELECT→JOIN→CTE→windows; NoSQL families)  
- OS / networking / DSA / system-design topic maps  
- 2026 ML / DL / GenAI interview curricula (transformers, RAG, MoE, PEFT, serving)

## Delivery order

1. **Databases** (gold-standard depth — user’s exemplar)  
2. **Python + Data Science math/SQL-adjacent**  
3. **Core CS** (networking, OS, DSA, system design, software mgmt)  
4. **ML + Evaluation**  
5. **DL + GenAI**  
6. Manifest / changelog / version bump → `0.2.0`

## Exit criteria

- [x] Databases: multi-lesson SQL path + full NoSQL guide + 40+ interview Qs  
- [x] Every major category has at least one deep study guide and a substantially expanded Q bank  
- [x] Root README notes “learn path” vs “quick revision”
- [x] VERSION → 0.2.0 + CHANGELOG + MANIFEST refresh
