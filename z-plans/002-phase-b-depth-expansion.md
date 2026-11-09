# Phase B Plan — Depth Expansion

**Status:** Draft (execute after v0.1.0 is in active use)  
**Target version:** `v0.2.0`  
**Depends on:** [`001-knowledge-base-master-plan.md`](001-knowledge-base-master-plan.md)

## Goals

Expand thin primer lessons into deeper, interview-grade packs without archiving unless content is wrong.

## Candidates (prioritized)

1. **SQL notebook series** — joins, windows, CTEs, query plans, interview drills with sample tables  
2. **DSA problem sets** — arrays/strings/trees/graphs/DP with complexity notes (not a full LeetCode mirror)  
3. **System design cases** — URL shortener, news feed, feature store, RAG service writeups  
4. **GBM deep dive** — XGBoost/LightGBM intuition + tuning checklist notebook  
5. **RAG mini-lab** — tiny local embedding + retrieve + answer sketch (no large model weights required)  
6. **MoE deep dive** — routing, load balance, serving memory math  

## Rules

- New files get next numeric prefixes; update subcategory READMEs + `MANIFEST.yaml` + `CHANGELOG.md`
- Prefer append; archive only when replacing with a breaking rewrite
- Add dated notes under `06-gen-ai/recent-advancements/lessons/` instead of rewriting the July snapshot

## Exit criteria

- Each major category has ≥3 substantive notebooks (not just primers)
- Interview banks grow with ≥10 new Qs per high-signal subcategory (SQL, Python advanced, ML eval, GenAI arch)
