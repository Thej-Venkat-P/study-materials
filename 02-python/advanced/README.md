<!-- kb_id: py-adv-readme | version: 5.0 | updated: 2026-07-19 -->

# Advanced Python — Curriculum

**Audience:** after [Python Fundamentals](../fundamentals/)  
**Style:** same as Fundamentals — module folders, notebook-first teaching  
**Version:** 5.0

## How this curriculum was designed

Ordering follows advanced/intermediate Python courses and roadmaps:

- [MPCS 51052 Advanced Python](https://notes.jpt.sh/51052/index.html) — metaprogramming, GIL, asyncio  
- Common industry roadmaps: iterators → generators → decorators → context managers → concurrency  
- Real Python / techstack-style deep dives on async vs threads vs processes

## How to study

```bash
source .venv/bin/activate
jupyter lab 02-python/advanced/lessons/01_iterators_protocol/lesson.ipynb
```

## Curriculum map

| # | Module | Focus | Time |
|---|--------|-------|------|
| 01 | [`01_iterators_protocol`](lessons/01_iterators_protocol/) | Iterable vs iterator; `for` under the hood | 60–75m |
| 02 | [`02_generators_lazy_evaluation`](lessons/02_generators_lazy_evaluation/) | `yield`; lazy pipelines; memory | 60–75m |
| 03 | [`03_decorators`](lessons/03_decorators/) | Wrappers; `wraps`; factories; timing | 75–90m |
| 04 | [`04_context_managers`](lessons/04_context_managers/) | `with`; `__enter__`/`__exit__`; `contextlib` | 45–60m |
| 05 | [`05_gil_and_concurrency_models`](lessons/05_gil_and_concurrency_models/) | GIL; CPU vs I/O; tool choice | 60–75m |
| 06 | [`06_threading_and_multiprocessing`](lessons/06_threading_and_multiprocessing/) | Executors; processes for CPU | 60–75m |
| 07 | [`07_asyncio_basics`](lessons/07_asyncio_basics/) | `async`/`await`; `gather` | 60–75m |
| 08 | [`08_closures_and_functional_tools`](lessons/08_closures_and_functional_tools/) | Closures; `lru_cache`; itertools | 45–60m |

Interview: [`interview/questions.md`](interview/questions.md)

## Next

[Stdlib & tooling](../stdlib-and-tooling/) · [Python for Data Science](../for-data-science/)
