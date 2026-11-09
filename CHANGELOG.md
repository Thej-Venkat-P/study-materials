# Changelog

## 0.9.1 — 2026-07-29

### GenAI: RAG and Agents as separate tracks
- Split `06-gen-ai/rag-and-agents` into `06-gen-ai/rag/` (8 modules: vector DBs, KNN, BM25, cosine, RRF, DBSF, rerank, eval) and `06-gen-ai/agents/` (7 modules: ReAct, LangChain, LangGraph, multi-agent, safety).
- Removed combined `rag-and-agents` after port.


## 0.9.0 — 2026-07-26

### DSA & System Design promoted to top-level subjects
- Added `07-dsa/` (16 deep modules: KMP, Trie, Segment Tree, Fenwick, DSU/weighted, Dijkstra, heaps, DP, LeetCode walkthroughs, mermaid).
- Added `08-system-design/` (15 deep modules: LB/cache/CDN/sharding/CAP/queues/rate-limit/resilience + URL shortener, rate limiter, Netflix-like, feed/chat cases).
- Removed `01-core-cs/dsa` and `01-core-cs/system-design` after port; Core CS retains databases, networking, OS, software-management.


## 0.8.0 — 2026-07-20

### Gold-template rollout complete (all major categories)
- Rebuilt remaining `01-core-cs/*` (DSA, networking, OS, system-design, software-management).
- Rebuilt all `05-deep-learning/*` (neural fundamentals → CNNs → sequences → transformers → frameworks).
- Plan 006 waves 0–7 marked done. **203** module `lesson.ipynb` files.


## 0.7.0 — 2026-07-20

### Gold-template: Machine Learning complete + Generative AI
- Finished `04-machine-learning` (unsupervised, pipelines-and-practice, mlops-lite) with researched READMEs.
- Rebuilt all `06-gen-ai/*` tracks to module+notebook gold template (foundations → architectures → prompting → RAG/agents → training → inference → recent).
- Research sources cited: CMU LLMs 2025, Scaler GenAI syllabus, sklearn unsupervised docs.


## 0.6.0 — 2026-07-20

### Gold-template wave: Data Science + Databases + ML core
- Rebuilt all `03-data-science/*` tracks (extraction, wrangling, preprocessing, FE, EDA, visualization) with researched curricula and module notebooks.
- Rebuilt `01-core-cs/databases` as 9 SQL modules (SELECT→JOIN→GROUP BY→CTE→windows→indexes/NoSQL) + `sql_sandbox.py`.
- Rebuilt `04-machine-learning/supervised` and `evaluation` (INRIA sklearn-mooc order).
- Plan 006: remaining unsupervised/pipelines/mlops, GenAI, Core CS, DL.


## 0.5.0 — 2026-07-19

### Python category — full gold template rollout
- `fundamentals` remains the reference curriculum (module dirs + teaching notebooks).
- Rebuilt `advanced` (8 modules), `stdlib-and-tooling` (7), `for-data-science` (8) with researched syllabi, rich markdown notebooks, smoke tests.
- Online dataset: seaborn tips CSV in for-data-science Module 07.
- Plan 006 tracks remaining waves (DS, DB, ML, GenAI, Core CS, DL).


## 0.4.1 — 2026-07-19

### Python Fundamentals redesign (module curriculum)
- Research-backed beginner order (CS50P / university-style): print → variables → strings → **if** → **while/for** → collections → functions → references/copying → files → modules → OOP.
- Each module is `lessons/<module>/{README.md, lesson.ipynb, smoke.py}`; notebook is the primary teacher.
- Mutability / shallow vs deepcopy moved to Module 09 (after lists), not lesson 1.


## 0.4.0 — 2026-07-19

### True-depth pilot (Phase 0)
- Rebuilt `02-python/fundamentals` as beginner→advanced pack: 6 long MD chapters (~927 lines), 4 teaching notebooks, 4 `.py` companions, 20 detailed interview Qs.
- Superseded thin lessons deleted after content port (names/types, mutability, control/OOP, BankAccount practice, prior interview topics preserved).
- Plan: `z-plans/006-true-depth-beginner-to-advanced.md`. Awaiting user review before Wave 1.


## [0.3.0] — 2026-07-19

### Added
- Full-depth lesson packs across **all** major categories/subcategories (multi-part `02_*`/`03_*`/`04_*` guides + practices)
- Plan: `z-plans/005-full-depth-and-docker.md`
- Beginner-detailed interview answers (Terms → Answer → Example → Self-check) for Databases, Python, Math, ML, GenAI, Networking, DSA (expanding)
- **Docker practice stack**: Postgres (seeded SQL sandbox) + JupyterLab + Adminer (`docker-compose.yml`, `docker/README.md`)
- SQL drills: `docker/sql-practice/drills.sql` + `pg_connect.py`

### Changed
- Category READMEs updated to ordered learn-from-scratch paths
- VERSION → 0.3.0

All notable changes to this knowledge base are documented here.

## [0.2.0] — 2026-07-19

### Added — Learn-from-scratch depth wave
- Plan: `z-plans/004-learn-from-scratch-depth.md`
- **Databases (gold standard):**
  - Landscape SQL vs NoSQL; NoSQL families (no code) with situational fit
  - SQL path: fundamentals → joins/subqueries → CTEs/windows (guides + runnable SQLite + notebooks)
  - Normalization/indexes/transactions; sharding/replication/CAP
  - Interview bank expanded to **52** questions
- Deep study guides across Python, Networking, OS, DSA, System Design, Software Mgmt, DS math/preprocessing, ML supervised/evaluation, DL, Transformers, GenAI (arch/RAG/LLM/train/prompt/infer)
- Interview banks expanded to ~25 questions each for major subcategories (Basic→Stretch)
- Test harness: `_meta/run_all_python_lessons.py`, `_meta/run_all_notebooks.py` (+ reports under `_meta/test-reports/`)
- Fixed notebook code cells that had escaped `{{`/`}}` from generation

### Changed
- Category READMEs updated toward learning paths (databases fully; others via new `02_*` lessons)
- Prior thin `questions.md` files archived under each subcategory `_archive/questions_v0.1_seed.md` where replaced

## [0.1.0] — 2026-07-19

### Added
- Initial scaffold, primers, seed interview banks, upgrade system
