# 02.4 · Software engineering and project management

> **Status: complete (2026-11-20).** All 10 lessons, their 3 labs and the interview bank (44 questions) are written and checked; every lesson follows the [lesson format](../../README.md#how-lessons-work) and links to the next one.

How teams build software: SDLC models, Agile/Scrum/Kanban, requirements and estimation, project management, the data-science project lifecycle, git, testing, CI/CD and clean code.

**Prerequisites:** [Python basics](../../01-python/README.md) for the labs.
**Format:** Markdown lessons with mermaid diagrams, plus notebook labs where a simulation helps.

## Curriculum

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [SDLC models](01_sdlc_models.md) | Core | markdown | waterfall, V-model, iterative, spiral, agile; when each fits | ready |
| 02 | [Agile and Scrum](02_agile_and_scrum.md) · [lab](02_agile_and_scrum_lab.ipynb) | Core | markdown + lab | manifesto; roles, events and artifacts; sprint flow (mermaid); DoD; velocity and burndown (plot); anti-patterns | ready |
| 03 | [Kanban and lean](03_kanban_and_lean.md) · [lab](03_kanban_and_lean_lab.ipynb) | Core | markdown + lab | WIP limits; lead/cycle time; throughput; cumulative-flow diagram (plot); Scrumban | ready |
| 04 | [Requirements and estimation](04_requirements_and_estimation.md) | Core | markdown | user stories; Given/When/Then; INVEST; story points vs hours; planning poker; MoSCoW | ready |
| 05 | [Project management essentials](05_project_management_essentials.md) · [lab](05_project_management_essentials_lab.ipynb) | Core | markdown + lab | triple constraint; WBS; risk register; stakeholder map; RACI; Gantt chart and critical path (plot); status reporting; OKRs/KPIs | ready |
| 06 | [Data science project lifecycle](06_data_science_project_lifecycle.md) | Core | markdown | CRISP-DM/TDSP; problem framing; success metrics; managing DS uncertainty; handoff to production; communicating results | ready |
| 07 | [Git and collaboration](07_git_and_collaboration.md) | Core | markdown | the commit DAG (visual); everyday commands; merge vs rebase; Git Flow vs trunk-based; PRs and code review; resolving conflicts | ready |
| 08 | [Testing and quality](08_testing_and_quality.md) | Core | markdown | test pyramid; unit/integration/e2e; TDD; mocking; coverage; property-based testing; testing data and ML code | ready |
| 09 | [CI CD and DevOps](09_ci_cd_and_devops.md) | Core | markdown | pipelines; artifacts; environments; blue-green/canary/rolling deploys; feature flags; IaC idea; DORA metrics | ready |
| 10 | [Clean code and design principles](10_clean_code_and_design_principles.md) | Core | markdown | naming; functions; SOLID; DRY/KISS/YAGNI; key design patterns in Python (factory, strategy, observer, adapter); code smells; refactoring | ready |

## Track files

- [`interview.md`](interview.md) — 44 interview questions with collapsible answers, in ten groups (one per lesson), including situational and project-management questions

## Sources and further study

Links are checked online before the track is marked complete.

- [Scrum Guide](https://scrumguides.org/)
- [Atlassian Agile Coach](https://www.atlassian.com/agile)
- [Software Engineering at Google (free)](https://abseil.io/resources/swe-book)
- [Pro Git](https://git-scm.com/book/en/v2)
- [Google SRE books](https://sre.google/books/)
- [Martin Fowler](https://martinfowler.com/)
- [Refactoring Guru — design patterns](https://refactoring.guru/design-patterns)
