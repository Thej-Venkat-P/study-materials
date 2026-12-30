# Software engineering and project management — interview question bank

**02 · Core CS › 04 Software engineering › Interview bank** · 44 questions · Level: Core · updated: 2026-11-20

**How to use this bank.** Forty-four questions in ten groups, one group per lesson of the track, in lesson order. Cover the answer, say yours out loud as if to an interviewer (aim for 60 to 90 seconds, with one concrete example from a project you know), then open the answer and compare. Every question ends with the lesson that teaches it; go back there when your answer was thin. Questions marked **(situational)** describe a messy real situation: interviewers use them to see your judgement, so state your assumptions, name the trade-offs and give a first step, not only a definition. Process names (Scrum, Kanban, DORA) are quoted as of November 2026; guides are revised from time to time, so check the current edition before an interview.

---

## 1. SDLC models

**Q1. What is the SDLC and what are its phases?**

<details><summary>Answer</summary>

The software development life cycle is the set of activities a team goes through to take software from idea to retirement: planning and requirements, design, implementation, testing, deployment and maintenance. Every model (waterfall, iterative, agile) contains these activities; they differ in the **order**, the **size of the steps** and **how early feedback arrives**.

Lesson: [01 · SDLC models](01_sdlc_models.md)
</details>

**Q2. Compare waterfall and agile. When would you pick each?**

<details><summary>Answer</summary>

Waterfall runs the phases once, in sequence, with documents as hand-offs; it suits stable, well-understood requirements and high cost of change or strict regulation (for example hardware-bound or safety-critical work). Agile works in short iterations that each deliver working software and learn from feedback; it suits uncertain or changing requirements and users who can react quickly. The key variable is the **cost of changing your mind** and how fast you can get real feedback. Real projects often use a hybrid, such as agile delivery inside a fixed regulatory frame.

Lesson: [01 · SDLC models](01_sdlc_models.md)
</details>

**Q3. What does the V-model add to waterfall, and what is the spiral model's distinctive idea?**

<details><summary>Answer</summary>

The **V-model** pairs each development phase with a test phase (requirements with acceptance tests, design with integration tests, code with unit tests), so test planning starts early. The **spiral model** repeats cycles of planning, **risk analysis**, engineering and evaluation, building prototypes to reduce the biggest risks first; it suits large, risky projects where the main question is "can this be done at all?".

Lesson: [01 · SDLC models](01_sdlc_models.md)
</details>

**Q4. (situational) Requirements keep changing but the client insists on a fixed price and a fixed date. What do you do?**

<details><summary>Answer</summary>

Fixed scope, price and date together is the combination that fails. I would explain the triple constraint and propose that one of them flexes: fix the price and date and make the **scope** negotiable by priority (must-haves first, delivered in increments), with a clear change process so new requests trade against old ones. Short iterations with demos give the client visible progress and a say in what goes in. I would write down the agreement so a later "that was always included" argument has an answer.

Lesson: [01 · SDLC models](01_sdlc_models.md), and [05 · Project management essentials](05_project_management_essentials.md)
</details>

---

## 2. Agile and Scrum

**Q5. What is the difference between agile and Scrum?**

<details><summary>Answer</summary>

**Agile** is a set of values and principles (the Manifesto: individuals and interactions, working software, customer collaboration, responding to change). **Scrum** is one specific framework that follows them, with defined accountabilities (Scrum Master, Product Owner, Developers), events (Sprint, Sprint Planning, Daily Scrum, Review, Retrospective) and artifacts (Product Backlog, Sprint Backlog, Increment). You can be agile without Scrum (Kanban, XP), but a team running Scrum events without agile values is only going through the motions.

Lesson: [02 · Agile and Scrum](02_agile_and_scrum.md)
</details>

**Q6. What does a Scrum Master do, and what do they not do?**

<details><summary>Answer</summary>

The Scrum Master is accountable for the team's effectiveness and for Scrum being understood: they coach the team, remove impediments, facilitate events when needed and protect the team from disruption. They are **not** the team's manager, task assigner or the person who owns the scope; the Product Owner owns the backlog and priority, and the developers decide how to do the work.

Lesson: [02 · Agile and Scrum](02_agile_and_scrum.md)
</details>

**Q7. What is the Definition of Done and how does it differ from acceptance criteria?**

<details><summary>Answer</summary>

The **Definition of Done** is a shared quality standard that applies to every backlog item (reviewed, tested, documented, deployed to staging, and so on). **Acceptance criteria** are specific to one story and say what must be true for *that* story to satisfy the user. An item is finished only when it meets both.

Lesson: [02 · Agile and Scrum](02_agile_and_scrum.md), and [04 · Requirements and estimation](04_requirements_and_estimation.md)
</details>

**Q8. (situational) Midway through the sprint, a stakeholder demands a new feature. How do you respond?**

<details><summary>Answer</summary>

Acknowledge the need without committing the team. The Product Owner decides whether it is more valuable than what is in the sprint; if so, it can replace something of similar size in agreement with the developers, if the Sprint Goal stays achievable; otherwise it goes to the top of the Product Backlog for the next planning. If it is a true emergency that defeats the goal, the Product Owner can cancel the sprint, which is rare and costly. The point is protecting the focus while keeping the value conversation open, not saying "no".

Lesson: [02 · Agile and Scrum](02_agile_and_scrum.md)
</details>

---

## 3. Kanban and lean

**Q9. What is Kanban, and what are its core practices?**

<details><summary>Answer</summary>

Kanban is a method for managing the flow of work: you make the work visible on a board, **limit work in progress (WIP)**, define how work flows through states, and measure and improve flow. Unlike Scrum it has no fixed-length sprints; work is **pulled** when capacity exists, and changes can be made at any time.

Lesson: [03 · Kanban and lean](03_kanban_and_lean.md)
</details>

**Q10. Why do WIP limits help? Does limiting WIP not slow a team down?**

<details><summary>Answer</summary>

Starting many things at once causes context switching, hidden queues and everything finishing late. Limiting WIP forces the team to finish before starting, exposes bottlenecks (a full column is a signal to help, not to start more) and shortens lead time. By Little's law, average lead time equals WIP divided by throughput, so for the same throughput less WIP means faster delivery of each item.

Lesson: [03 · Kanban and lean](03_kanban_and_lean.md)
</details>

**Q11. What is the difference between lead time and cycle time, and what does a cumulative flow diagram show?**

<details><summary>Answer</summary>

**Lead time** runs from when work is requested (or enters the backlog) until it is delivered; **cycle time** runs from when work is actually started until it is done (definitions vary slightly by team, so state yours). A **cumulative flow diagram** plots how many items are in each state over time; the vertical gap between bands is WIP, the horizontal gap is roughly lead time, and a widening band shows a bottleneck.

Lesson: [03 · Kanban and lean](03_kanban_and_lean.md)
</details>

**Q12. (situational) Your manager asks when 30 backlog items will be finished. How do you answer?**

<details><summary>Answer</summary>

Use the team's measured throughput, not a guess: if the team has completed between, say, 4 and 8 items per week over the last several weeks, 30 items take roughly 4 to 8 weeks, and I would give the range (and the confidence) rather than one date. Repeating the simulation with the historical throughput (a Monte Carlo forecast) turns this into probabilities ("85% likely within 7 weeks"). I would also ask whether all 30 items are equal in size, and state that new items and blocked work will move the date.

Lesson: [03 · Kanban and lean](03_kanban_and_lean.md)
</details>

---

## 4. Requirements and estimation

**Q13. What makes a good user story? What is INVEST?**

<details><summary>Answer</summary>

A user story states a need from the user's point of view ("As a ..., I want ..., so that ...") and is a prompt for conversation. **INVEST** is a checklist: **I**ndependent, **N**egotiable, **V**aluable, **E**stimable, **S**mall, **T**estable. A story that is too big, has hidden dependencies or cannot be tested is split or refined before it enters a sprint.

Lesson: [04 · Requirements and estimation](04_requirements_and_estimation.md)
</details>

**Q14. Write acceptance criteria in Given/When/Then for a login with a locked account.**

<details><summary>Answer</summary>

*Given* a user whose account is locked after five failed attempts, *when* they enter the correct password, *then* they are not signed in and see a message that the account is locked with a way to unlock it. A second scenario: *given* an unlocked account with the correct password, *when* the user signs in, *then* they reach their dashboard. Each scenario is concrete, testable and about observable behaviour.

Lesson: [04 · Requirements and estimation](04_requirements_and_estimation.md)
</details>

**Q15. Why use story points rather than hours, and how does planning poker work?**

<details><summary>Answer</summary>

Points measure **relative size** (effort, complexity and uncertainty) and avoid the false precision and personal differences of hours; velocity then turns points into a forecast. In planning poker each team member privately picks a card (often a Fibonacci-like scale), all reveal at once to avoid anchoring, and those with the highest and lowest numbers explain their reasoning; the team re-votes until it converges. The value is the **conversation** that exposes hidden assumptions. Limits: points are not comparable across teams, and they must not become a productivity score.

Lesson: [04 · Requirements and estimation](04_requirements_and_estimation.md)
</details>

**Q16. (situational) The team estimated the project at three sprints and, after three, it is half done. What do you do?**

<details><summary>Answer</summary>

Tell stakeholders early and with data: show actual velocity and remaining backlog and give a revised forecast as a range. Then look for causes (scope growth, underestimated unknowns, interruptions, quality problems) and present options: cut or defer lower-priority scope, add time, or (carefully, as adding people late slows teams down) change the team. I would keep the estimate conversation separate from blame, and use the retrospective to fix what produced the error, for example splitting stories smaller and adding a buffer for risk.

Lesson: [04 · Requirements and estimation](04_requirements_and_estimation.md)
</details>

---

## 5. Project management essentials

**Q17. What is the triple constraint?**

<details><summary>Answer</summary>

Scope, time and cost (with quality as the result of how they are balanced): changing one affects the others. If a deadline is fixed and scope grows, either cost rises (more people or overtime), or something is cut, or quality suffers. A good project manager makes the trade-offs explicit and gets the sponsor to choose which constraint flexes.

Lesson: [05 · Project management essentials](05_project_management_essentials.md)
</details>

**Q18. What is the critical path and why does it matter?**

<details><summary>Answer</summary>

It is the longest chain of dependent tasks from start to finish; it determines the minimum project duration. A delay on a critical task delays the whole project, while tasks off the path have **slack (float)**. So you protect and monitor the critical path first, and shortening the project means shortening that path (parallelising, reducing scope, adding resources to those tasks).

Lesson: [05 · Project management essentials](05_project_management_essentials.md)
</details>

**Q19. How do you manage risk? What is in a risk register?**

<details><summary>Answer</summary>

Identify risks early, assess each by **probability and impact**, plan a response (avoid, mitigate, transfer or accept), assign an owner and review regularly. A risk register lists each risk with its description, probability, impact, score, response, owner and status. A risk is something that *might* happen; one that has happened is an issue and is handled in the issue log.

Lesson: [05 · Project management essentials](05_project_management_essentials.md)
</details>

**Q20. (situational) The project is two weeks behind with a fixed launch date. What do you do?**

<details><summary>Answer</summary>

First establish the facts: where exactly is the delay, is it on the critical path, and what is the realistic forecast? Then lay out options for the sponsor: reduce scope (cut or defer lower-priority items, a minimum viable launch), add resources to critical tasks where that actually helps, work on tasks in parallel, accept a reduced-quality launch with a plan (usually the worst choice), or move the date. I would present the options with their costs and risks and ask for a decision quickly, rather than quietly absorbing the delay with overtime.

Lesson: [05 · Project management essentials](05_project_management_essentials.md)
</details>

**Q21. Explain RACI. What is the most common mistake?**

<details><summary>Answer</summary>

RACI assigns for each task who is **R**esponsible (does the work), **A**ccountable (owns the outcome and signs off; exactly one person), **C**onsulted (two-way input before) and **I**nformed (told after). The classic mistakes are no single accountable person, or several, and marking everyone Consulted, which makes decisions slow.

Lesson: [05 · Project management essentials](05_project_management_essentials.md)
</details>

---

## 6. Data science project lifecycle

**Q22. Walk through how you would approach a new data science project.**

<details><summary>Answer</summary>

CRISP-DM style: **business understanding** (the decision to improve, the owner, the metric, a baseline, a one-page brief), **data understanding** and **preparation** (quality, leakage risks, time-based split), a quick **baseline**, time-boxed **modeling** experiments, **evaluation** against the business goal (ideally a live test with a control group), and **deployment** with monitoring and a rollback plan. Expect loops back, and place go/no-go gates after the baseline and after the pilot.

Lesson: [06 · Data science project lifecycle](06_data_science_project_lifecycle.md)
</details>

**Q23. What is the difference between a business metric, a model metric and a guardrail metric?**

<details><summary>Answer</summary>

The **business metric** is the real goal (revenue retained); the **model metric** is an offline proxy (precision at k, AUC); **guardrails** are things that must not get worse (latency, complaints, fairness across groups). A better model metric does not guarantee a better business outcome, so confirm with an experiment and watch the guardrails.

Lesson: [06 · Data science project lifecycle](06_data_science_project_lifecycle.md)
</details>

**Q24. (situational) A model with great offline accuracy did nothing for the business after launch. Why?**

<details><summary>Answer</summary>

Check first for **leakage** (a feature unavailable at prediction time) and **data drift** between training and live data; then ask whether anybody can act on the score in time and whether the model ranks people who would have behaved the same anyway (a prediction is not the same as a causal effect, so test the intervention with a control group); and whether the metric (accuracy on imbalanced data) was a poor proxy.

Lesson: [06 · Data science project lifecycle](06_data_science_project_lifecycle.md)
</details>

**Q25. What does it take to move a model from a notebook to production?**

<details><summary>Answer</summary>

Reproducible training (version control, pinned dependencies, seeds, a data snapshot), tests (feature code, data validation, a check against the baseline), a versioned model artifact with metadata, a serving contract (schemas, latency, errors), monitoring for drift and the business metric, a rollback plan and retraining trigger, and documentation (a model card and a runbook).

Lesson: [06 · Data science project lifecycle](06_data_science_project_lifecycle.md)
</details>

**Q26. (situational) The sponsor wants a launch date for the "churn model" in week one. What do you say?**

<details><summary>Answer</summary>

The software can be scheduled but feasibility cannot yet. I would propose a two-week discovery and baseline with a clear gate, after which I can give a range for the build and the expected impact, or recommend stopping. We agree the decision owner, metric and "good enough" threshold now, so a later date rests on evidence rather than a guess.

Lesson: [06 · Data science project lifecycle](06_data_science_project_lifecycle.md)
</details>

---

## 7. Git and collaboration

**Q27. What is the difference between `git merge` and `git rebase`?**

<details><summary>Answer</summary>

Merge joins two histories with a new commit that has two parents and rewrites nothing. Rebase replays your commits on top of another branch, producing new commits and a linear history. Merge for shared branches and finished work; rebase to tidy your own local branch. Never rebase commits others have already pulled.

Lesson: [07 · Git and collaboration](07_git_and_collaboration.md)
</details>

**Q28. What is a branch in git, and why are branches cheap?**

<details><summary>Answer</summary>

A branch is a named pointer to a commit. Creating one copies nothing, and committing moves the pointer forward, so branching and switching are nearly instant. Commits form a directed acyclic graph, and `HEAD` marks where you are.

Lesson: [07 · Git and collaboration](07_git_and_collaboration.md)
</details>

**Q29. How do you undo a commit that was already pushed to a shared branch, and how do you recover "lost" work?**

<details><summary>Answer</summary>

Use `git revert <hash>`, which adds a new commit reversing the change and keeps history intact. Avoid reset plus force-push on shared branches. To recover work after a bad reset or rebase, look at `git reflog`, which lists where `HEAD` has been; the old commits are normally still reachable there for a while.

Lesson: [07 · Git and collaboration](07_git_and_collaboration.md)
</details>

**Q30. (situational) You committed an API key and pushed it. What do you do?**

<details><summary>Answer</summary>

Treat the key as compromised: revoke or rotate it at the provider immediately. Then remove it from the code and load it from the environment or a secrets manager; rewriting history can remove it from the repository, but copies and forks may exist, so rotation is the essential step. Add a pre-commit secret scanner and a `.gitignore` entry for the file to prevent a repeat.

Lesson: [07 · Git and collaboration](07_git_and_collaboration.md)
</details>

**Q31. Compare Git Flow and trunk-based development.**

<details><summary>Answer</summary>

Git Flow uses long-lived `develop` and release branches, which suits products with explicit supported versions but delays integration and creates large merges. Trunk-based development has everyone merging small changes to one trunk at least daily, protected by automated tests and feature flags; it supports continuous delivery and is associated with better delivery performance in the DORA research. For a web service deployed many times a day, I would choose trunk-based or GitHub flow with very short branches.

Lesson: [07 · Git and collaboration](07_git_and_collaboration.md)
</details>

---

## 8. Testing and quality

**Q32. What is the test pyramid?**

<details><summary>Answer</summary>

Many fast **unit tests** at the base, fewer **integration tests** in the middle and few **end-to-end tests** at the top. Higher levels are more realistic but slower, flakier and harder to diagnose, so each check is pushed down to the cheapest level that can catch the problem. The opposite, the "ice-cream cone", gives slow feedback.

Lesson: [08 · Testing and quality](08_testing_and_quality.md)
</details>

**Q33. Explain TDD, and what 100% coverage does and does not tell you.**

<details><summary>Answer</summary>

TDD is red (write a failing test), green (the simplest code that passes), refactor (clean up with tests green). Coverage shows which lines ran, not whether results were checked or interesting inputs tried; a function can be 100% covered and still crash on an empty list. Use coverage to find untested code, not as a target (Goodhart's law); branch coverage and mutation testing are stronger.

Lesson: [08 · Testing and quality](08_testing_and_quality.md)
</details>

**Q34. What is the difference between a mock, a stub and a fake, and when is mocking harmful?**

<details><summary>Answer</summary>

A stub returns canned data; a fake is a simple working substitute (an in-memory database); a mock also records calls so you can assert on interactions. Mocking is harmful when it couples tests to internals (refactoring breaks them), replaces the behaviour you wanted to test or leaves no test of the real parts together. Mock at the boundaries (network, clock, randomness) and add integration tests.

Lesson: [08 · Testing and quality](08_testing_and_quality.md)
</details>

**Q35. How do you test a machine learning pipeline whose output is probabilistic?**

<details><summary>Answer</summary>

Make what can be deterministic deterministic (seeds, tolerance comparisons), test the pieces (data validation, feature functions on tiny inputs, output shape and range invariants), assert a quality **floor** and a comparison with a baseline on a fixed evaluation set instead of an exact metric, test fairness slices, and monitor drift in production.

Lesson: [08 · Testing and quality](08_testing_and_quality.md)
</details>

**Q36. (situational) Your CI build fails about one run in ten with no code change. What do you do?**

<details><summary>Answer</summary>

That is a flaky test. Identify it, reproduce it (loop runs, random order), find the cause (shared state, time, network, unseeded randomness, fixed sleeps) and fix it at the root. If the fix is not quick, quarantine the test with a ticket so it does not block everyone, and track flake rate. Do not just re-run until green, because the team will learn to ignore red.

Lesson: [08 · Testing and quality](08_testing_and_quality.md)
</details>

---

## 9. CI/CD and DevOps

**Q37. What is the difference between continuous integration, continuous delivery and continuous deployment?**

<details><summary>Answer</summary>

CI: small changes merged often and each one built and tested automatically. Continuous delivery: every passing change is kept releasable, and a human decides when to release. Continuous deployment: every passing change goes to production automatically. Each needs stronger tests and monitoring than the one before.

Lesson: [09 · CI/CD and DevOps](09_ci_cd_and_devops.md)
</details>

**Q38. Compare blue-green and canary deployments, and say what feature flags add.**

<details><summary>Answer</summary>

Blue-green runs two complete environments and switches all traffic at once, giving instant rollback at the price of double capacity. Canary sends a small share of real traffic to the new version and widens it while metrics stay healthy, limiting the number of users affected. Feature flags separate **deploying** code from **releasing** a feature, allowing a gradual rollout or an instant kill switch, but must be cleaned up afterwards.

Lesson: [09 · CI/CD and DevOps](09_ci_cd_and_devops.md)
</details>

**Q39. What are the DORA metrics and how should they be used?**

<details><summary>Answer</summary>

As of the 2024 and later reports DORA lists five software-delivery metrics: **change lead time**, **deployment frequency** and **failed deployment recovery time** (throughput), and **change fail rate** and **deployment rework rate** (instability). The earlier "four keys" were deployment frequency, lead time for changes, change failure rate and time to restore service. Use them to see a team's own trend and find bottlenecks; looking at both groups together matters because the research finds the best teams are good at both, and ranking individuals invites gaming.

Lesson: [09 · CI/CD and DevOps](09_ci_cd_and_devops.md)
</details>

**Q40. (situational) A deployment broke production. What do you do in the first 15 minutes and afterwards?**

<details><summary>Answer</summary>

Stop the damage first: roll back to the last good artifact or switch off the flag, rather than debugging live, and communicate in the incident channel. Confirm recovery in monitoring. Then investigate with logs and metrics and hold a blameless postmortem: timeline, root causes (including why tests and gates did not catch it) and concrete actions such as a new test or a better canary check.

Lesson: [09 · CI/CD and DevOps](09_ci_cd_and_devops.md)
</details>

---

## 10. Clean code and design principles

**Q41. Explain the SOLID principles briefly, and a situation where applying them rigidly is a mistake.**

<details><summary>Answer</summary>

Single responsibility (one reason to change), open/closed (extend by adding code), Liskov substitution (subclasses usable wherever the parent is), interface segregation (small interfaces) and dependency inversion (depend on abstractions, inject dependencies). Applied rigidly to a small script, they produce interfaces with one implementation and layers nobody needs, which is over-engineering; YAGNI says to add structure when a real second variant appears.

Lesson: [10 · Clean code and design principles](10_clean_code_and_design_principles.md)
</details>

**Q42. Describe the strategy and factory patterns and how Python changes them.**

<details><summary>Answer</summary>

**Strategy** puts interchangeable algorithms behind one interface so the caller picks at run time instead of using an `if/elif` chain; in Python a function passed as an argument is the strategy. **Factory** creates objects from a name or config so callers need not know the concrete classes; in Python a dictionary mapping names to classes plus a small function is usually enough. Both support open/closed: new behaviour means new code, not edits to tested code.

Lesson: [10 · Clean code and design principles](10_clean_code_and_design_principles.md)
</details>

**Q43. What is a code smell, and how do you refactor safely?**

<details><summary>Answer</summary>

A smell is a surface symptom (long function, duplication, magic numbers, type-switch chains, god class) that suggests a design problem. Refactor with tests that pin current behaviour (write characterisation tests if none exist), in tiny steps with the tests run after each, without mixing in features or bug fixes, and stop when the code is clean enough for the next change.

Lesson: [10 · Clean code and design principles](10_clean_code_and_design_principles.md)
</details>

**Q44. (situational) A colleague's pull request is one 600-line function that works. How do you review it?**

<details><summary>Answer</summary>

Start with correctness and tests, and credit what is good. Then explain the maintainability risk concretely (where I got lost, which parts change for different reasons) and suggest specific extractions along the function's natural steps, with a test at each seam. Separate what must change before merging from what can follow in a refactoring PR, so style does not block delivery and debt does not go unscheduled.

Lesson: [10 · Clean code and design principles](10_clean_code_and_design_principles.md), and [07 · Git and collaboration](07_git_and_collaboration.md)
</details>
