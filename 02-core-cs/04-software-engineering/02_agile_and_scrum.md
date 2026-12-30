# Agile and Scrum — the manifesto, the Scrum Guide's roles, events and artifacts, and how to run a sprint

**02 · Core CS › Software engineering · Lesson 02** · ~75 min · Level: Core · Prerequisites: [lesson 01 — SDLC models](01_sdlc_models.md) · updated: 2026-11-20

> **Companion lab:** [`02_agile_and_scrum_lab.ipynb`](02_agile_and_scrum_lab.ipynb) — compute velocity from sprint data, draw a sprint burndown, forecast how many sprints a backlog needs as a range, and see why velocity cannot be compared between teams. The velocity and burndown plots are in that lab.

## What you'll learn

- Explain the **four values** of the Agile Manifesto and what a team does differently because of them.
- Describe **Scrum** as defined by the **Scrum Guide (2020 edition)**: its theory, values, the three accountabilities, five events and three artifacts with their commitments.
- Walk through one **sprint** from Sprint Planning to Retrospective, and say what each event is for.
- Write a useful **Definition of Done** and explain how it differs from acceptance criteria.
- Read **velocity** and **burndown** data and say what they can and cannot tell you.
- Recognise common **Scrum anti-patterns** and respond to situations such as a sprint that slips or scope added mid-sprint.

## Big picture

[Lesson 01](01_sdlc_models.md) ended with the idea that a short feedback loop makes mistakes cheap. **Scrum** is the most widely used way to organise such a loop. Its own authors call it "a lightweight framework": it tells you **who** does what, **when** the team meets and **what** to keep visible, and leaves the engineering practices to you.

An analogy: a kitchen working in service shifts. Every evening has a **fixed length**. Before the shift the team decides what to cook (planning); during it the cooks check briefly with each other (the daily meeting); at the end they taste what went out (review) and discuss how to run tomorrow better (retrospective). The shift is the **sprint**; the order tickets on the wall are the **backlog**; "a dish is finished when it is plated, hot and checked" is the **definition of done**.

| Idea | Agile (values, 2001) | Scrum (a framework) |
|---|---|---|
| What it is | A set of values and principles | A concrete set of roles, events and artifacts |
| Prescribes practices? | No | Some (sprints, daily meeting, backlog), not engineering practices |
| Example of an alternative | Kanban ([lesson 03](03_kanban_and_lean.md)), XP | Kanban, Scrumban |
| Interview trap | "Agile" is not a process | "Scrum" is not the same as "agile" |

*All Scrum Guide quotations below come from the Scrum Guide, November 2020 edition (by Ken Schwaber and Jeff Sutherland), at [scrumguides.org](https://scrumguides.org/scrum-guide.html). The guide is short and free: read the original before an interview.*

## 1. The Agile Manifesto and its principles

The manifesto (2001) has four value pairs, each of the form "X over Y". [Lesson 01](01_sdlc_models.md) listed them; here is what each changes in daily work.

| Value | Practical consequence |
|---|---|
| Individuals and interactions over processes and tools | Talk to the person rather than file a ticket and wait; pick tools that fit how the team works |
| Working software over comprehensive documentation | Demonstrate the product, not a slide deck of intentions; document what future readers actually need |
| Customer collaboration over contract negotiation | A product owner and users take part every sprint; the contract does not replace the conversation |
| Responding to change over following a plan | The plan is re-made every sprint; a new insight reorders the backlog |

The manifesto also lists twelve principles. Three that interviewers like: deliver working software **frequently** (weeks rather than months); welcome changing requirements even late; and, at regular intervals, the team reflects on how to become more effective and adjusts its behaviour. The last one is the seed of the **retrospective**.

## 2. Scrum in one paragraph

The Scrum Guide's opening definition: "Scrum is a lightweight framework that helps people, teams and organizations generate value through adaptive solutions for complex problems." Scrum rests on **empiricism** (knowledge comes from experience, so decide from what you observe) and **lean thinking**. The guide names three pillars of empiricism: **transparency** (the work and the progress are visible), **inspection** (look at them often) and **adaptation** (change course if you see a problem). Every Scrum event is a regular chance to inspect and adapt.

The guide names five **values**: Commitment, Focus, Openness, Respect and Courage. They are not decoration: it takes courage to say "we cannot finish all of this", and openness to show a failing build.

## 3. The Scrum Team: three accountabilities

The Scrum Team is **one** team, with no sub-teams or hierarchy. The 2020 guide speaks of **accountabilities** (earlier editions said "roles") and says the team is typically ten or fewer people.

| Accountability | Accountable for | Not their job |
|---|---|---|
| **Product Owner** | Maximising the value of the product: manages the **Product Backlog** (clear, ordered items) and communicates the Product Goal | Telling Developers how to build; being the team's manager |
| **Developers** | Creating a usable **Increment** each sprint: planning the Sprint Backlog, holding themselves to the Definition of Done, adapting daily | Waiting for someone to assign tasks. ("Developers" means everyone who builds the product: coders, testers, designers, data engineers.) |
| **Scrum Master** | The team's effectiveness and the Scrum Guide being understood: coaches, removes impediments, helps events happen and stay useful | Being a project manager or the person who assigns work |

Note the usual interview confusion: the Scrum Master is a **servant-leader for the team and the organisation**, not a boss; the Product Owner decides **what and in which order**; the Developers decide **how and how much** fits in a sprint. A Product Owner is **one person** (not a committee), though they may take input from many.

## 4. The sprint and its events

The **Sprint** is the container for all other events. The guide says sprints "are fixed length events of one month or less to create consistency". A new sprint starts immediately after the previous one ends. During a sprint: no changes are made that would endanger the **Sprint Goal**; quality does not decrease; the Product Backlog is refined as needed; and "scope may be clarified and renegotiated with the Product Owner as more is learned".

```mermaid
flowchart TD
    PB["Product Backlog<br/>ordered by the Product Owner"] --> SP["Sprint Planning"]
    SP --> SB["Sprint Backlog<br/>and Sprint Goal"]
    SB --> W["Developers work<br/>Daily Scrum each day"]
    W --> INC["Increment<br/>meets the Definition of Done"]
    INC --> SR["Sprint Review"]
    SR --> RT["Sprint Retrospective"]
    RT --> SP
    SR -->|"new insights reorder"| PB
```

*Reading the diagram:* the Product Backlog feeds Sprint Planning, which produces a Sprint Backlog and a Sprint Goal. The Developers turn it into an Increment, inspecting daily. The Review inspects the **product**; the Retrospective inspects the **process**; both feed the next loop.

### Sprint Planning

Starts the sprint. The whole Scrum Team answers three topics (from the guide): **why** is this sprint valuable (the Product Owner proposes a Sprint Goal), **what** can be Done this sprint (the Developers select items from the Product Backlog, using past performance as a guide), and **how** will the chosen work get done (the Developers break items into smaller pieces and plan the work). The guide gives a maximum of **eight hours for a one-month sprint**; shorter sprints have shorter planning.

### Daily Scrum

"The Daily Scrum is a 15-minute event for the Developers of the Scrum Team", held at the same time and place every working day. Its purpose is to inspect progress towards the **Sprint Goal** and adapt the Sprint Backlog. The structure is up to the Developers. The guide does **not** require the three questions ("what I did yesterday, what I do today, any blockers") that many teams use, and it is not a status report to the Scrum Master or a manager.

### Sprint Review

At the end of the sprint the Scrum Team presents results to **stakeholders** (people with an interest in the product) and they discuss progress towards the Product Goal. It is a working session, not a presentation; the guide says it is timeboxed to a **maximum of four hours** for a one-month sprint. What happens next is decided here: the Product Backlog may be adjusted.

### Sprint Retrospective

The team inspects **how the last sprint went**: individuals, interactions, processes, tools, and the Definition of Done. It ends the sprint and is timeboxed to a **maximum of three hours** for a one-month sprint. The team identifies the most helpful changes and addresses them as soon as possible, even adding them to the next Sprint Backlog.

| Event | Who | Purpose | Max length, one-month sprint |
|---|---|---|---|
| Sprint | Scrum Team | Container; one month or less | one month |
| Sprint Planning | Scrum Team | Goal and plan for the sprint | 8 hours |
| Daily Scrum | Developers | Progress to the Sprint Goal; adapt the plan | 15 minutes |
| Sprint Review | Scrum Team and stakeholders | Inspect the outcome, adapt the backlog | 4 hours |
| Sprint Retrospective | Scrum Team | Improve the way of working | 3 hours |

## 5. The three artifacts and their commitments

Each artifact contains a **commitment** that gives it focus and transparency. The guide pairs them exactly like this: "For the Product Backlog it is the Product Goal", "For the Sprint Backlog it is the Sprint Goal", "For the Increment it is the Definition of Done".

| Artifact | What it is | Commitment | Example (fictional "Orchard" ticket app) |
|---|---|---|---|
| **Product Backlog** | An ordered list of what is needed to improve the product; the single source of work | **Product Goal**: the long-term objective | Goal: "Customers resolve support questions without calling us". Items: self-service password reset, order-status page, chat hand-off |
| **Sprint Backlog** | The Sprint Goal, the selected Product Backlog items and a plan for delivering them | **Sprint Goal**: the single objective for the sprint | Goal: "A customer can reset a password by email". Items: reset page, email template, rate limiting |
| **Increment** | A concrete, usable step toward the Product Goal; each one is additive to prior ones | **Definition of Done** | The reset flow, tested and deployed to the staging environment, with docs updated |

The **Sprint Goal** is the most undervalued piece. It is the reason the sprint exists; if some items are blocked, the team and Product Owner can adjust the **scope** while still protecting the **goal**.

## 6. The Definition of Done

The guide's wording: "The Definition of Done is a formal description of the state of the Increment when it meets the quality measures required for the product." An item that does not meet the definition "cannot be released or even presented at the Sprint Review" and goes back to the Product Backlog.

A typical Definition of Done for a software team:

- Code reviewed and merged to the main branch.
- Unit and integration tests written and passing; no known defects above an agreed severity.
- Security and static-analysis checks passed.
- Deployed to a staging environment and checked there.
- User-facing documentation or release notes updated.

**Definition of Done versus acceptance criteria.** The **Definition of Done** is the same for **every** item (the quality bar for the team). **Acceptance criteria** belong to **one** item and describe what makes it correct for the user ("given a registered email, a reset link arrives within a minute"). An item needs both: it does the right thing, and it is built to the right standard ([lesson 04](04_requirements_and_estimation.md) covers acceptance criteria). If the Definition of Done is missing, "done" means different things to different people and the final weeks fill with hidden work.

## 7. Velocity and burndown

Scrum itself does not require these. They are widely used **team tools**.

- **Velocity**: the story points of items **completely Done** in a sprint. A team's recent average helps forecast how much to plan and how many sprints a backlog needs. Half-finished items count for nothing.
- **Sprint burndown**: work remaining each day of the sprint against an ideal line. It exposes scope change, stuck work and late batching.
- **Release burndown or burnup**: remaining work across sprints. A **burnup** also shows the scope line rising, so scope growth is visible instead of hiding as "the burndown is not falling".

The [lab](02_agile_and_scrum_lab.ipynb) simulates a fictional team: eight sprints averaging 26.4 points against a plan of about 30, a sprint that ends with 8 points left after scope was added, and a forecast of 6 to 8 sprints for a 180-point backlog. Its lessons: forecast with a **range**, base plans on velocity, not on wishes, and compare a team only with itself.

**Warning.** Velocity measures a team's own sizing, not productivity. If a manager sets a velocity target, estimates inflate and the number loses meaning. Treat it like a gauge for planning, never as a performance score.

## 8. Scrum in real life: situations and responses

**A sprint is slipping (day 6 of 10, half the work not started).** Do not add people or hours by reflex. In the Daily Scrum look at the Sprint Goal: which items are essential to it? Developers and the Product Owner **renegotiate scope** (move the lowest-value item back to the Product Backlog), finish what is nearly done before starting anything new, and the Scrum Master clears blockers. In the Retrospective ask why the plan was off: too much planned, unknown dependencies, items too big, interruptions?

**Scope creep: a stakeholder wants a new feature mid-sprint.** The new request goes to the **Product Owner**, who may place it on the Product Backlog and may even pull it into the sprint **if** it does not endanger the Sprint Goal and the Developers agree to trade something out. If it is truly urgent and the goal becomes obsolete, only the Product Owner may cancel the sprint. Plain rule: scope can flex; the goal and quality stay.

**An item is "99% done" at the end of the sprint.** It is not Done. It does not count in velocity, it is not shown as complete in the Review, and it returns to the Product Backlog with its remaining work re-estimated. Make items smaller so this happens less.

**A key team member is suddenly absent.** Capacity drops; Planning should have used capacity. In the sprint, the team re-plans the Sprint Backlog, keeps the Sprint Goal where possible and shows the trade-off to the Product Owner. Long-term, spread knowledge (pairing, reviews).

**The Product Owner is never available.** Without answers, Developers guess, and the Review becomes a surprise. The Scrum Master raises it as an impediment with the organisation; options include delegating decisions in writing, short fixed times for questions, and making the cost of delay visible.

## Visualize it

The sprint timeline below is a view of **where each event sits** in a two-week sprint. A mermaid `gantt` chart suits it.

```mermaid
gantt
    title A two-week sprint: where the events sit
    dateFormat YYYY-MM-DD
    axisFormat %a %d
    section Events
    Sprint Planning           :m1, 2026-11-02, 1d
    Daily Scrum, every day    :active, d1, 2026-11-03, 9d
    Backlog refinement        :r1, 2026-11-09, 2d
    Sprint Review             :crit, v1, 2026-11-13, 1d
    Sprint Retrospective      :crit, v2, 2026-11-13, 1d
    section Work
    Developers build and test :w1, 2026-11-02, 12d
```

*Reading the chart:* Planning opens the sprint on day 1 and the Review and Retrospective close it on the last day. The Daily Scrum is a thin recurring slot, while the work bar covers the whole sprint: events are short, the sprint is mostly building. The Backlog refinement bar is ongoing work, not an official event: the guide treats refinement as an activity that uses part of the sprint's capacity.

## Common mistakes

- **Treating the Scrum Master as a project manager.** Teams keep their old reporting line under a new name. The role is a coach for the team and organisation; the team manages its own work.
- **Daily Scrum as a status report to a manager.** Everyone talks to the manager instead of the team. Hold it **for the Developers**, about the Sprint Goal, and let the manager read the board.
- **No Sprint Goal.** The sprint is "a bag of tickets", so nobody can decide which item to protect when time runs short. Write one sentence of purpose.
- **Changing the sprint scope daily.** New items enter whenever anyone asks, so nothing finishes. Route requests through the Product Owner and honour the Sprint Goal.
- **No Definition of Done, or one nobody follows.** Quality debt accumulates; "done" turns into "done except testing". Write it, show it on the wall, update it in retrospectives.
- **Skipping Retrospectives when busy.** The cheapest improvement mechanism is removed exactly when it is needed. Keep it short, but hold it, and follow up the actions.
- **Velocity as a target or a cross-team ranking.** Points inflate and the measure stops measuring. Use it for forecasting only.
- **Carrying unfinished items from sprint to sprint ("rolling over") without questions.** It hides that items are too large. Split stories until they fit in a few days.
- **Ritual without feedback.** Reviews with no stakeholders and no real product to show are theatre. If no one outside the team ever sees the Increment, the loop is not closed.

## Interview corner

**Q1. What is the difference between agile and Scrum?**

<details><summary>Answer</summary>

Agile is a set of values and principles (the 2001 manifesto). Scrum is one framework that follows those values, with defined accountabilities, events and artifacts. Other agile approaches include Kanban and Extreme Programming. A team can be agile without Scrum, and can do Scrum rituals without being agile.
</details>

**Q2. Name the Scrum accountabilities, events and artifacts.**

<details><summary>Answer</summary>

Accountabilities: Product Owner, Developers, Scrum Master. Events: the Sprint (container), Sprint Planning, Daily Scrum, Sprint Review and Sprint Retrospective. Artifacts: Product Backlog (commitment: Product Goal), Sprint Backlog (Sprint Goal) and Increment (Definition of Done). This is the Scrum Guide 2020 wording.
</details>

**Q3. What does a Scrum Master actually do?**

<details><summary>Answer</summary>

They are accountable for the team's effectiveness and for Scrum being understood. In practice: coach the team in self-management, remove or escalate impediments, make sure events take place and are useful (and timeboxed), help the Product Owner with backlog techniques, and help the wider organisation adopt Scrum. They do not assign work or manage people.
</details>

**Q4. What is the Definition of Done, and how is it different from acceptance criteria?**

<details><summary>Answer</summary>

The Definition of Done is the team-wide quality standard that every Increment must meet (reviewed, tested, deployed to staging, documented). Acceptance criteria are specific to one backlog item and say what behaviour makes that item correct. An item must satisfy both to be Done.
</details>

**Q5. Your sprint is on track to miss the Sprint Goal. What do you do?**

<details><summary>Answer</summary>

Raise it early, in the Daily Scrum rather than at the Review. Inspect what blocks progress. Developers and the Product Owner renegotiate scope while protecting the Sprint Goal, usually moving the lowest-value items back to the backlog and finishing what is nearly done first. The Scrum Master removes blockers. If the goal itself becomes obsolete, the Product Owner can cancel the sprint. Afterwards, bring it to the Retrospective: was the plan too ambitious, were items too large, were there hidden dependencies or interruptions?
</details>

**Q6. What is velocity, and what are its limits?**

<details><summary>Answer</summary>

Velocity is the number of story points of items completely Done in a sprint. A team uses its recent average to plan and to forecast the number of sprints for a backlog, preferably as a range. Limits: it depends on the team's own sizing, so it cannot be compared between teams; it becomes meaningless when used as a target; part-done work counts for nothing; and it says nothing about value delivered.
</details>

**Q7. A stakeholder demands a new feature in the middle of the sprint. How do you respond?**

<details><summary>Answer</summary>

Thank them and route it to the Product Owner, who owns the ordering of the backlog. The PO weighs its value against the Sprint Goal. If it is urgent, the team can swap it for equivalent work only if the Developers agree it does not endanger the Sprint Goal; otherwise it goes at the top of the Product Backlog for the next Planning. I would not silently absorb it: that is how a sprint is lost.
</details>

## Exercises

Thinking exercises with model answers. The lab has runnable versions of the velocity, burndown and forecast exercises.

### Exercise 1 — name the event (easy)

Which Scrum event is each of these? (a) The Developers spend 15 minutes at 9:30 adjusting who works on what for today. (b) The team and stakeholders look at the working login page and discuss what to build next. (c) The team asks why too many bugs reached staging last sprint and agrees on a change. (d) The Product Owner proposes why this sprint is valuable and the Developers pick items.

<details><summary>Solution</summary>

(a) Daily Scrum. (b) Sprint Review. (c) Sprint Retrospective. (d) Sprint Planning (the "why" topic and selecting "what").
</details>

### Exercise 2 — write a Sprint Goal (easy)

The Product Backlog top items are: "reset password by email", "show order status page", "add dark mode", "fix 404 on invoices page". The team can take about 25 points. Write a one-sentence Sprint Goal and say which item you would drop first if time runs short.

<details><summary>Solution</summary>

A goal states **why**, not a list: "Customers can recover their account and see their orders without contacting support." That ties the first two items together. Dark mode is the least related to the goal, so drop it (or never take it). The invoice 404 may be small but is a defect with user impact: the Product Owner decides. The point is that the goal gives a rule for deciding.
</details>

### Exercise 3 — velocity arithmetic (medium)

Last five sprints' velocities: 18, 22, 20, 26, 24. The backlog holds 130 points. (a) What is the mean of the last three? (b) How many sprints at that mean (round up)? (c) How many in the best and worst case of the five?

<details><summary>Solution</summary>

(a) (20 + 26 + 24) / 3 = 23.3. (b) 130 / 23.3 = 5.6, so **6 sprints**. (c) Best: 130 / 26 = 5, so **5 sprints**. Worst: 130 / 18 = 7.2, so **8 sprints**. Say "5 to 8, most likely 6" and re-forecast every sprint.
</details>

### Exercise 4 — read the burndown (medium)

A burndown stays nearly flat for the first 6 of 10 days, then falls steeply, ending exactly at zero on day 10. Give two plausible explanations and what you would change.

<details><summary>Solution</summary>

(1) Items were too large or testing waited until the end, so many items became Done together near the end (batching). Change: split items so they finish one at a time; test within the sprint. (2) Work started in parallel on many items (too much work in progress), and items finished only when all were nearly ready. Change: limit work in progress and finish items before starting new ones ([lesson 03](03_kanban_and_lean.md)). Another: stand-ups did not surface a blocker that resolved on day 6. Look at the item-level board, not only the chart.
</details>

### Exercise 5 — Product Owner unavailable (hard)

The Product Owner joins one meeting a week and answers questions after two days. Developers wait or guess. List what you would do as Scrum Master, in order.

<details><summary>Solution</summary>

1. Make the cost visible: count items blocked and hours waiting, show it in the Retrospective. 2. Agree a **fixed daily slot** (15 minutes) for questions and a written decision log. 3. Have the PO delegate decisions below an agreed size to a named proxy (for example a business analyst or senior developer), in writing. 4. Strengthen backlog refinement so acceptance criteria are written ahead. 5. If still unresolved, raise it to the PO's manager as an organisational impediment: the guide says the Product Owner is **one person** accountable for the backlog, and the role cannot be done part-time without consequences. Do not quietly take over the PO's decisions.
</details>

### Exercise 6 — repair a broken Scrum (hard)

A team reports: sprint planning takes 5 hours for a two-week sprint with a list of 40 tasks assigned by the manager; the Daily Scrum is a round of status updates to the manager; the Review is a slide deck with no stakeholders; no Definition of Done; velocity is a target of 40. Propose the five most valuable changes in order.

<details><summary>Solution</summary>

1. **Sprint Goal and a Definition of Done** first: they give the team a purpose and a quality bar (workshop one hour). 2. **Developers self-select items** in Planning instead of assignment; plan to a goal and a smaller list; timebox to about four hours for a two-week sprint (the guide's maximum is eight hours for a month, and shorter sprints are shorter). 3. **Daily Scrum for the Developers**, about the goal; the manager reads the board. 4. **Real Review**: demo working software to the actual users or stakeholders; collect feedback into the backlog. 5. **Remove the velocity target** and use velocity only for forecasting. Retrospectives then track whether the changes work.
</details>

## Recap

- Agile is a set of values (2001). Scrum is a framework that implements them (Scrum Guide 2020 edition).
- Scrum has one team with three accountabilities (Product Owner, Developers, Scrum Master), five events (Sprint, Planning, Daily Scrum, Review, Retrospective) and three artifacts with commitments (Product Goal, Sprint Goal, Definition of Done).
- Sprints are fixed length, one month or less; the Sprint Goal is protected, the scope may be renegotiated.
- The Definition of Done is one team-wide quality bar; acceptance criteria belong to one item.
- Velocity helps one team plan and forecast (as a range); it is not a target and cannot rank teams. A burndown reveals stuck work, batching and scope change.
- When a sprint slips: renegotiate scope with the Product Owner, protect the goal, finish nearly-done items first, learn in the Retrospective.
- Most "Scrum failures" are anti-patterns: manager-assigned tasks, status-report Dailies, no Done, no real Review.

## Go deeper

- [The Scrum Guide (2020)](https://scrumguides.org/scrum-guide.html) — the short primary source quoted in this lesson; read it in full.
- [Manifesto for Agile Software Development: the twelve principles](https://agilemanifesto.org/principles.html) — the principles behind the four values.
- [Atlassian Agile Coach: Scrum](https://www.atlassian.com/agile/scrum) — event-by-event walkthroughs and tool-oriented tips.
- [Atlassian: Burndown charts](https://www.atlassian.com/agile/tutorials/burndown-charts) — how to read burndowns in practice.
- [Martin Fowler: The Agile Manifesto and its history](https://martinfowler.com/articles/agileStory.html) — a first-hand account of why the manifesto was written.
- [Software Engineering at Google (free book)](https://abseil.io/resources/swe-book) — how a large company handles planning and process; chapters on teams and leadership.

**Next:** [lesson 03 — Kanban and lean](03_kanban_and_lean.md).
