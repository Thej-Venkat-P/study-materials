# Phase 006 — True Beginner→Advanced Depth (updated)

**Status:** Rolling out using `02-python/fundamentals` as the **gold template**  
**User directive (2026-07-19):** Same curriculum quality, module layout, and notebook teaching depth across every subcategory — research each area’s curriculum on the internet when building it.

## Gold template (locked)

Reference: [`02-python/fundamentals/`](../02-python/fundamentals/)

| Rule | Detail |
|------|--------|
| Curriculum README | Research sources cited; ordered module map; times; outcomes |
| Module folder | `lessons/0N_topic/{README.md, lesson.ipynb, smoke.py}` |
| Notebook style | Markdown teaches **what / why / how** before every code block; “what just happened”; Try this |
| Delete old flats | After porting content |
| Data | Online public datasets when relevant; local tiny schema for SQL-like drills |
| Interview | Keep/expand beginner-detailed bank aligned to modules |

## Rollout waves

| Wave | Targets | Research basis (examples) | Status |
|------|---------|---------------------------|--------|
| 0 | Python fundamentals | CS50P, uni intros | **Done** |
| 1 | Python advanced, stdlib, for-data-science | MPCS Adv Python, Real Python stdlib, NumPy→pandas syllabi | **Done** |
| 2 | All `03-data-science/*` | DS course units (stats→extract→wrangle→EDA→viz) | **Done** |
| 3 | Databases polish to module+nb bar | DataCamp/Scaler SQL order | **Done** |
| 4 | All `04-machine-learning/*` | sklearn MOOC / CS109B unsup | **Done** |
| 5 | All `06-gen-ai/*` | CMU LLMs / Scaler GenAI | **Done** |
| 6 | Remaining `01-core-cs/*` | Scaler DSA + classic OS/net/SD | **Done** |
| 7 | All `05-deep-learning/*` | CMU 11-785 / GT CS7643 / CU DL | **Done** |

## Per-subcategory exit criteria

- [x] Research note in subcategory README  
- [x] ≥5 modules (adjust for narrow topics) with rich `lesson.ipynb`  
- [x] Smoke scripts pass (per-wave); full notebook suite optional  
- [ ] Interview Qs map to modules (banks exist; remap optional)  
- [x] Old thin lessons removed after port  


## Follow-on

- [007 — DSA & SD top-level](007-dsa-sd-top-level.md) — **Done** (v0.9.0)
