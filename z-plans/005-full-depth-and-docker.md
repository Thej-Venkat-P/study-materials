# Phase — Full-depth all categories + Docker practice stack

**Status:** In progress  
**Target version:** `v0.3.0`  
**Date:** 2026-07-19  
**Depends on:** `004-learn-from-scratch-depth.md` (databases gold standard)

## Goals

1. Bring **every** subcategory to databases-level depth:
   - Landscape / from-scratch study guide(s)
   - Progressive numbered lessons (runnable `.py` / `.ipynb` where code helps)
   - Learning-path README
2. Rewrite interview banks with **beginner-detailed answers** (define terms, then explain, then example, then self-check).
3. After content: **Dockerize**
   - SQL service (Postgres) + seed schema for query practice
   - Python/Jupyter service for `.py` / notebook practice
   - `docker compose up` documented in root README

## Quality bar (per subcategory)

| Artifact | Requirement |
|----------|-------------|
| `02_*` or multi-lesson path | Teach from zero; not a cheat sheet only |
| Interview `questions.md` | ≥20 Qs where topic is interview-relevant; answers explain jargon |
| README | Ordered learn path linking new lessons |

## Docker services (planned)

```
services:
  postgres   # SQL practice; init scripts from databases/sql_sandbox
  jupyter    # notebooks + lessons mounted read/write
  # optional: adminer/pgadmin for SQL UI
```

## Exit criteria

- [x] All major subcategories have deep guides beyond v0.1 primers  
- [x] Interview answers rewritten in pedagogical detail for high-signal banks (Databases, Python, Math, ML, GenAI, Networking, DSA — continue expanding others in same format)  
- [x] `docker compose up` brings SQL + Jupyter usable for practice  
- [x] VERSION 0.3.0 + CHANGELOG
