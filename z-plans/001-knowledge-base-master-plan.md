# Master Plan: Data Science Knowledge Base

**Status:** Accepted via PI — implementation in progress  
**Created:** 2026-07-19  
**KB Version target:** `v0.1.0` (scaffold + foundational lessons)  
**Audience:** Data Scientist with CSE background — revision, interview prep, self-assessment, build reference

---

## 1. Research sources (curriculum basis)

Curriculum and interview topics are grounded in:

| Source | What we took |
|--------|----------------|
| [ACM Computing Competencies for Undergrad DS (DSTF)](https://dstf.acm.org/DSTF_Final_Report.pdf) | CCF (OS, networks, architecture), PDA (DSA), databases, software maintenance |
| [Dataquest DS Roadmap 2026–27](https://www.dataquest.io/blog/data-scientist-roadmap-for-beginners/) | SQL → Python → Stats → ML → GenAI paths; interview formats |
| [Coursera DS Interview Prep 2026](https://www.coursera.org/resources/data-science-interview-prep-guide) | Stats, probability, ML judgment, coding + behavioral structure |
| [2026 DS Interview Roadmap (Yadav)](https://medium.com/@aryadav.2810/the-2026-data-science-interview-roadmap-how-i-cracked-10-interviews-56402385b694) | Pandas/SQL depth, core ML algos, evaluation, feature engineering |
| System design / DSA topic maps (engineering deep-dives) | Caching, sharding, replication, load balancing, classic DSA families |
| LLM interview guides 2026 (gitGood, InterviewBit, PapersAdda, etc.) | Transformers, GPT vs BERT, MoE, RAG, LoRA/QLoRA, KV cache, RoPE |
| Python interview guides 2025–26 (DataCamp, Real Python, techinterview) | Mutability, GIL, decorators, generators, async, typing |
| DL roadmaps / interview guides | Backprop, CNN/RNN/LSTM, Transformers, optimization, regularization |

**Design principle:** Prefer *interview-frequency + first-principles depth* over encyclopedic coverage. Every subcategory gets: guide README → lessons (notebook/py) → interview bank → optional visuals.

---

## 2. Goals

1. **Revision hub** — skim READMEs, drill notebooks.
2. **Interview prep** — leveled Q&A (basic → intermediate → advanced → self-check).
3. **Self-assessment** — “knowledge check” sections and progressive difficulty.
4. **Build reference** — reusable `.py` snippets and diagrams when building new projects.
5. **Upgradeable forever** — add/revise without deleting prior knowledge (see §5).

---

## 3. Top-level taxonomy

```
study_materials/
├── README.md                 # Global map + how to use
├── CHANGELOG.md              # Append-only history
├── VERSION                   # Semver of the KB
├── MANIFEST.yaml             # Machine-readable catalog
├── _meta/                    # Schema, templates, upgrade rules
├── z-plans/                  # Plans for future upgrades
├── 01-core-cs/
├── 02-python/
├── 03-data-science/
├── 04-machine-learning/
├── 05-deep-learning/
├── 06-gen-ai/
└── interviews/               # Cross-cutting banks + mock roadmaps
```

Numbered prefixes keep sort order stable when folders are added.

### 3.1 `01-core-cs/`

| Subcategory | Topics (research-aligned) |
|-------------|---------------------------|
| `networking/` | OSI/TCP-IP, HTTP/HTTPS, DNS, sockets, REST vs gRPC, latency vs bandwidth |
| `operating-systems/` | Processes/threads, concurrency, memory, virtual memory, I/O, scheduling |
| `databases/` | Relational model, normalization (1NF–BCNF), SQL, indexing, transactions/ACID, NoSQL families, sharding, replication, CAP |
| `dsa/` | Complexity, arrays/strings, hash maps, stacks/queues, trees, heaps, graphs, sorting, DP, greedy |
| `system-design/` | Requirements, scalability, caching, load balancing, queues, CDN, consistency, ML/LLM system design primers |
| `software-management/` | Agile/Scrum/Kanban, Git workflows, code review, testing pyramid, CI/CD basics, coding practices / clean code |

### 3.2 `02-python/`

| Subcategory | Topics |
|-------------|--------|
| `fundamentals/` | Types, mutability, scoping, OOP, exceptions, comprehensions |
| `advanced/` | Decorators, generators/iterators, context managers, descriptors, metaclasses (light), GIL, async |
| `stdlib-and-tooling/` | pathlib, collections, itertools, typing, dataclasses, packaging, venv/poetry |
| `for-data-science/` | NumPy, pandas, vectorization, performance patterns |

### 3.3 `03-data-science/`

| Subcategory | Topics |
|-------------|--------|
| `math-foundations/` | Linear algebra, calculus for ML, probability, statistics, hypothesis testing, A/B testing |
| `data-extraction/` | APIs, web scraping ethics, files (CSV/JSON/Parquet), SQL extraction, warehouses |
| `preprocessing/` | Missing data, outliers, encoding, scaling, leakage prevention |
| `feature-engineering/` | Creation, selection, dimensionality reduction (PCA overview) |
| `data-wrangling/` | Joins, reshaping, groupby, tidy data |
| `visualization/` | Matplotlib/Seaborn/Plotly, chart choice, storytelling |
| `eda/` | Distributions, correlation, multicollinearity, class imbalance diagnosis |

### 3.4 `04-machine-learning/`

| Subcategory | Topics |
|-------------|--------|
| `supervised/` | Linear/logistic, trees, RF, GBM (XGBoost/LightGBM), SVM overview, kNN |
| `unsupervised/` | k-means, hierarchical, DBSCAN, PCA, anomaly detection |
| `evaluation/` | Metrics, CV, bias-variance, calibration, imbalanced data |
| `pipelines-and-practice/` | sklearn pipelines, hyperparameter tuning, feature stores (intro), ML system design basics |
| `mlops-lite/` | Experiment tracking, model registry concepts, monitoring drift |

### 3.5 `05-deep-learning/`

| Subcategory | Topics |
|-------------|--------|
| `neural-fundamentals/` | Perceptron, activations, loss, backprop, init, regularization |
| `optimization/` | SGD/Adam, LR schedules, batch norm, vanishing/exploding grads |
| `cnns/` | Conv, pooling, ResNet ideas, transfer learning |
| `sequence-models/` | RNN, LSTM/GRU, BPTT |
| `transformers-dl/` | Attention, encoder/decoder (bridge to GenAI) |
| `frameworks/` | PyTorch tensors, autograd, training loops |

### 3.6 `06-gen-ai/`

| Subcategory | Topics |
|-------------|--------|
| `llm-foundations/` | Tokenization, embeddings, next-token prediction, scaling laws (high level) |
| `architectures/` | GPT (decoder-only), BERT (encoder-only), T5 (enc-dec), MoE |
| `training-and-alignment/` | Pretrain → SFT → RLHF/DPO, LoRA/QLoRA/PEFT |
| `rag-and-agents/` | RAG pipeline, chunking, vector DBs, agents/tools overview |
| `inference-and-serving/` | KV cache, quantization, speculative decoding, latency/cost |
| `prompting-and-eval/` | Prompt patterns, CoT, eval metrics, hallucination mitigation |
| `recent-advancements/` | Dated notes (append-only) on frontier trends — 2025/2026 |

### 3.7 `interviews/`

Cross-cutting:

- `roadmaps/` — 4-week / 8-week prep plans
- `by-level/` — junior / mid / senior checklists
- `company-style/` — product sense + ML case + coding mix (generic)
- Per-category banks live under each category’s `interview/` folder; this hub links them.

---

## 4. Content conventions (per subcategory)

```
<subcategory>/
├── README.md                 # Guide: what / why / topic list / links (NOT a duplicate of notebooks)
├── lessons/
│   ├── 01_topic_name.ipynb   # Narrative + viz + exercises
│   ├── 01_topic_name.py      # Runnable reference / interview-style snippets
│   └── ...
├── interview/
│   └── questions.md          # Leveled Q&A with model answers + self-check
├── visuals/                  # Optional mermaid/SVG/png references
└── _archive/                 # Superseded lessons (never delete history)
```

### README role

- Map of topics + links into lessons/interview
- Prerequisites and estimated time
- “When to revise this” (interview signal)
- Avoid re-teaching everything already in notebooks

### Notebook role

- Concept → intuition → math (light) → code → visualization → exercises
- Clear section headers; runnable top-to-bottom

### Interview Q format

```markdown
### Q: ...
**Level:** Basic | Intermediate | Advanced | Stretch
**Tags:** ...
**Answer:** ...
**Self-check:** Can you explain X without looking?
```

---

## 5. Upgradeability (non-negotiable)

### Rules

1. **Append-only CHANGELOG** — every addition/revision logged.
2. **Never delete** — move superseded content to `_archive/` with a pointer in the new file.
3. **Semver `VERSION`**
   - MAJOR: taxonomy restructure
   - MINOR: new subcategory or large lesson packs
   - PATCH: fixes, new Qs, small lesson edits
4. **`MANIFEST.yaml`** — every lesson/Q-bank registered with `id`, `path`, `status` (`active` | `archived` | `draft`), `added`, `updated`.
5. **Frontmatter / header** in Markdown lessons:
   ```
   <!-- kb_id: py-adv-decorators | version: 1.0 | status: active | added: 2026-07-19 -->
   ```
6. **Plans in `z-plans/`** — each upgrade wave gets `NNN-short-name.md` before large content drops.
7. **`_meta/templates/`** — copy templates for new subcategory / lesson / interview pack.
8. **Recent advancements** folders are **dated entries** (`2026-07-moe.md`) so old notes stay as historical context.

### Upgrade workflow

1. Write/update plan in `z-plans/`.
2. Add content under new paths (or version bump lesson filename if breaking rewrite).
3. Update `MANIFEST.yaml` + category README links.
4. Append `CHANGELOG.md`; bump `VERSION` if needed.
5. If replacing: move old → `_archive/`, leave stub note “Superseded by …”.

---

## 6. Implementation phases

### Phase A — Foundation (this PI wave) → `v0.1.0`

- Root README, CHANGELOG, VERSION, MANIFEST, `_meta/`
- Full directory tree + subcategory READMEs
- At least **one solid lesson pack** (notebook + py) per major category
- Interview banks seeded for all major categories (high-frequency Qs)
- Visuals: mermaid diagrams in READMEs + matplotlib in notebooks where useful
- Cross-cutting `interviews/README.md` + short roadmap

### Phase B — Depth (`v0.2.0`) — future plan file

- Expand DSA problem sets, SQL notebook series, full sklearn pipeline lessons
- System design case studies (URL shortener, news feed, feature store, RAG service)
- More GenAI: RAG mini-lab, MoE deep dive notebook

### Phase C — Assessment (`v0.3.0`)

- Self-assessment quizzes (answer keys separate)
- Timed mock interview scripts
- “Build something” project templates linking back to lessons

---

## 7. Phase A deliverable checklist

- [x] Plan document (`z-plans/001-...`)
- [x] Root + meta scaffolding
- [x] All category/subcategory README guides
- [x] Lessons (nb + py) for each major category (seed set)
- [x] Interview question banks (seed set, all levels)
- [x] MANIFEST + CHANGELOG + VERSION
- [x] Interviews hub + upgrade templates
- [x] Phase B/C follow-up plans drafted

---

## 8. Out of scope for v0.1.0

- Full LeetCode dump / hundreds of problems
- Training large models or downloading multi-GB datasets
- Company-specific leaked questions
- Video content

Those can be added later as Phase B+ without breaking structure.

---

## 9. Success criteria

A user can:

1. Open root README and navigate to any topic in ≤2 clicks of links.
2. Revise a concept via notebook with at least one visualization where it helps.
3. Drill interview Qs by level and tag.
4. Add a new lesson next month using `_meta/templates` without deleting anything old.
