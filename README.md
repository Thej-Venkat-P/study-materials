# Study Materials — DS / ML / GenAI Knowledge Base

**Version:** [`VERSION`](VERSION) (**v0.9.1** — GenAI RAG + Agents split; DSA/SD top-level) · **Changelog:** [`CHANGELOG.md`](CHANGELOG.md) · **Plan:** [`z-plans/006-true-depth-beginner-to-advanced.md`](z-plans/006-true-depth-beginner-to-advanced.md)

Curriculum researched against ACM DS competencies, 2026 DS interview roadmaps (Dataquest, Coursera, practitioner guides), and 2026 LLM/Python interview banks. Built for a CSE-background data scientist: **revision**, **interview prep**, **self-assessment**, and **build reference**.

## How to use

| Goal | Path |
|------|------|
| Navigate topics | This file → category README → subcategory README |
| Learn / revise | `lessons/*.ipynb` (concepts + viz) and companion `*.py` |
| Interview drill | Each subcategory `interview/questions.md` + [`interviews/`](interviews/) |
| Upgrade safely | [`_meta/upgrade_guide.md`](_meta/upgrade_guide.md) |

### Run lessons locally

```bash
python3 -m venv .venv
source .venv/bin/activate
pip install -r requirements.txt
python 02-python/fundamentals/lessons/01_mutability_and_types.py
jupyter notebook   # optional, for .ipynb lessons
```

### Test all Python lessons

```bash
source .venv/bin/activate
python _meta/run_all_python_lessons.py
# include library/template modules:
python _meta/run_all_python_lessons.py --include-libs
# execute all Jupyter notebooks:
python _meta/run_all_notebooks.py
```

Reports land in `_meta/test-reports/`.

### Docker practice (SQL + Jupyter)

```bash
docker compose up --build
# Jupyter http://localhost:8888 · Adminer http://localhost:8080 · Postgres :5432
```

Details: [`docker/README.md`](docker/README.md)


## Categories

| # | Category | Focus |
|---|----------|--------|
| 01 | [Core CS](01-core-cs/README.md) | Networking, OS, databases, software management |
| 02 | [Python](02-python/README.md) | Fundamentals → advanced → DS libraries |
| 03 | [Data Science](03-data-science/README.md) | Math, extraction, prep, features, wrangling, viz, EDA |
| 04 | [Machine Learning](04-machine-learning/README.md) | Supervised, unsupervised, evaluation, pipelines, MLOps lite |
| 05 | [Deep Learning](05-deep-learning/README.md) | NN fundamentals, CNN/RNN, transformers bridge, PyTorch |
| 06 | [Gen AI](06-gen-ai/README.md) | LLMs, architectures, prompting, **RAG**, **Agents** (LangChain/LangGraph), serving |
| 07 | [DSA](07-dsa/README.md) | Complexity → advanced structures (Trie, SegTree, DSU, KMP, Dijkstra) + LC walkthroughs |
| 08 | [System Design](08-system-design/README.md) | Building blocks + Netflix/AWS-style case studies |
| — | [Interviews hub](interviews/README.md) | Roadmaps, level checklists, cross-links |

## Upgradeability

- **Never delete** old lessons — move to `_archive/` and mark archived in `MANIFEST.yaml`.
- Bump [`VERSION`](VERSION) and append [`CHANGELOG.md`](CHANGELOG.md) on every meaningful change.
- New waves: add a plan under `z-plans/` first (see master plan §5–6).

## Suggested revision order (interview-weighted)

1. Python fundamentals + pandas/SQL (Core CS → databases)  
2. Stats + A/B + ML evaluation  
3. Core supervised ML (linear, trees, GBM)  
4. [DSA](07-dsa/README.md) + [System Design](08-system-design/README.md) (first-class tracks)  
5. DL foundations → Transformers → GenAI (RAG / MoE / serving)

---

**Depth note:** Gold teaching template = [`02-python/fundamentals`](02-python/fundamentals/). First-class deep tracks also include [`07-dsa`](07-dsa/) and [`08-system-design`](08-system-design/) (v0.9.0).
