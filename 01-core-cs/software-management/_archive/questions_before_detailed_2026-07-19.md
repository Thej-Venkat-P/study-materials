<!-- kb_id: cs-sm-interview-v2 | version: 2.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Software Management

**Count:** 25

### Q1. Scrum vs Kanban?
**Level:** Basic  
**Tags:** agile  
**Answer:** Scrum timeboxed sprints; Kanban continuous WIP limits.

**Self-check:** Interrupt-driven team?

### Q2. Scrum ceremonies?
**Level:** Basic  
**Tags:** scrum  
**Answer:** Planning, daily standup, review, retro (+ backlog refinement).

**Self-check:** Standup anti-patterns?

### Q3. Definition of Done?
**Level:** Intermediate  
**Tags:** dod  
**Answer:** Agreed checklist (tests, review, docs, deployed to env) before 'done'.

**Self-check:** Why matters?

### Q4. Feature branch vs trunk-based?
**Level:** Intermediate  
**Tags:** git  
**Answer:** Long branches drift; trunk+short-lived PRs reduce merge hell.

**Self-check:** When release branches?

### Q5. Good PR traits?
**Level:** Intermediate  
**Tags:** pr  
**Answer:** Small, tested, clear why, screenshots/metrics, no secrets, CI green.

**Self-check:** How split large change?

### Q6. Testing pyramid?
**Level:** Intermediate  
**Tags:** test  
**Answer:** Unit heavy, integration medium, e2e light — cost vs confidence.

**Self-check:** What to unit test in ML pipeline?

### Q7. CI vs CD?
**Level:** Advanced  
**Tags:** ci  
**Answer:** CI: integrate/test continuously. CD: automated path to prod with controls.

**Self-check:** Blue/green vs canary?

### Q8. Feature flags?
**Level:** Advanced  
**Tags:** flag  
**Answer:** Decouple deploy from release; targeted rollout; kill switch.

**Self-check:** Flag debt?

### Q9. Code review goals?
**Level:** Intermediate  
**Tags:** review  
**Answer:** Correctness, design, readability, security, knowledge share — not style wars if linters exist.

**Self-check:** How disagree?

### Q10. Good commit message?
**Level:** Basic  
**Tags:** commit  
**Answer:** Imperative summary + why; atomic commits.

**Self-check:** Example?

### Q11. Data contracts?
**Level:** Advanced  
**Tags:** contract  
**Answer:** Schema/SLA between producers & consumers; break detection in CI.

**Self-check:** Why DS cares?

### Q12. Technical debt management?
**Level:** Intermediate  
**Tags:** debt  
**Answer:** Track, prioritize with interest metaphor; allocate capacity.

**Self-check:** When rewrite vs refactor?

### Q13. Incident response basics?
**Level:** Stretch  
**Tags:** incident  
**Answer:** Detect, mitigate, communicate, postmortem blameless, action items.

**Self-check:** SEV levels?

### Q14. Pair programming pros/cons?
**Level:** Intermediate  
**Tags:**  Pair  
**Answer:** Knowledge share & quality vs cost; use for hard designs.

**Self-check:** When mob?

### Q15. Effective standup?
**Level:** Basic  
**Tags:** standup  
**Answer:** Yesterday/today/blockers — short; offline updates for details.

**Self-check:** Status meeting smell?

### Q16. IaC idea?
**Level:** Advanced  
**Tags:** iac  
**Answer:** Infra as versioned code (Terraform) — reviewable, repeatable.

**Self-check:** Drift?

### Q17. Semantic versioning?
**Level:** Intermediate  
**Tags:** semver  
**Answer:** MAJOR breaking, MINOR feature, PATCH fix.

**Self-check:** For ML models?

### Q18. How drive project without authority?
**Level:** Stretch  
**Tags:** ownership  
**Answer:** Align goals, data-backed proposals, stakeholder maps, small wins.

**Self-check:** STAR story?

### Q19. Definition of Ready?
**Level:** Advanced  
**Tags:** quality  
**Answer:** Story clear enough to start — criteria, deps, sizing.

**Self-check:** vs DoD?

### Q20. Monorepo tradeoffs?
**Level:** Intermediate  
**Tags:** monorepo  
**Answer:** Atomic cross-pkg changes vs tooling complexity.

**Self-check:** When polyrepo?

### Q21. Agile anti-patterns?
**Level:** Basic  
**Tags:** agile-anti  
**Answer:** Mini-waterfall sprints, no retro actions, points as performance scores.

**Self-check:** Fix?

### Q22. Error budgets?
**Level:** Advanced  
**Tags:** sre  
**Answer:** SLO allows risk; spend budget on velocity vs reliability.

**Self-check:** Relate to flags?

### Q23. When document?
**Level:** Intermediate  
**Tags:** docs  
**Answer:** APIs, runbooks, ADRs for decisions; avoid stale wikis.

**Self-check:** ADR?

### Q24. Retro formats?
**Level:** Basic  
**Tags:** retro  
**Answer:** Start/stop/continue; 4Ls; always exit with owners/dates.

**Self-check:** Make stick?

### Q25. Responsible ML process?
**Level:** Stretch  
**Tags:** ethics  
**Answer:** Bias checks, privacy reviews, kill switches, human oversight.

**Self-check:** Interview angle?

