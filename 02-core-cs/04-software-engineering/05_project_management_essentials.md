# Project management essentials — scope, schedule, risk, people and reporting

**02 · Core CS › Software engineering · Lesson 05** · ~80 min · Level: Core · Prerequisites: [lesson 01 — SDLC models](01_sdlc_models.md), [lesson 04 — Requirements and estimation](04_requirements_and_estimation.md) · updated: 2026-11-20

> **Companion lab:** [`05_project_management_essentials_lab.ipynb`](05_project_management_essentials_lab.ipynb) — describe a small invented project as tasks and dependencies, compute the critical path and float with a forward and backward pass, draw the Gantt chart and test what-if changes. The Gantt plot with the critical path is in that lab.

## What you'll learn

- Explain the **triple constraint** (scope, time, cost, with quality as the result) and use it to discuss trade-offs.
- Break a project down with a **work breakdown structure (WBS)**.
- Build a **Gantt chart**, find the **critical path** and say what **float** means and why it matters.
- Keep a **risk register**: score risks and choose a response (avoid, mitigate, transfer, accept).
- Map **stakeholders** (power/interest) and assign responsibilities with a **RACI** matrix.
- Write a clear **status report** and set sensible **OKRs** and **KPIs**.
- Answer situational interview questions (a slipping project, scope creep, a risk that happens, a stakeholder conflict).

## Big picture

A **project** is a temporary effort with a defined result, as opposed to ongoing **operations** or a continuing **product**. **Project management** is the set of habits that makes a team deliver the intended result with the time, money and people available: agree what "done" is, break it into pieces, order the pieces, watch the risks, keep the right people informed, and adjust when reality differs from the plan.

An analogy: organising a family trip. You decide the destination and what must happen (scope), the dates (time), and the budget (cost). You list the tasks (book flights, passports, hotel). Some must happen in order (passports before flights), others can run in parallel. You think about what could go wrong (a flight is cancelled), tell the people affected (grandparents who need to know the plan), and agree who does what (you book the hotel, your sibling arranges the car). When something changes, you adjust the plan and tell everyone.

This lesson covers the toolbox. Agile teams ([lesson 02](02_agile_and_scrum.md)) use many of these tools in a lighter form: a backlog instead of a full WBS, a roadmap instead of a full Gantt chart, but still risks, stakeholders and reporting. A **predictive** (plan-driven) approach fixes scope early and manages change; an **adaptive** (agile) approach fixes time and cost and lets scope flex. Real organisations mix them, and you should be able to use both.

| Tool | Question it answers | Output |
|---|---|---|
| Triple constraint | What can we trade? | A shared understanding of priorities |
| WBS | What exactly has to be done? | A tree of deliverables and work packages |
| Gantt chart, critical path | In what order, and how long? | A schedule; the tasks that set the end date |
| Risk register | What could go wrong? | A ranked list with owners and responses |
| Stakeholder map, RACI | Who cares, and who does what? | Communication plan; clear responsibility |
| Status report | How are we doing? | A short, honest update |
| OKRs, KPIs | Are we achieving what matters? | Measurable goals and indicators |

## 1. The triple constraint

The **triple constraint** (the "project management triangle", or "iron triangle") says every project is bound by three linked variables:

- **Scope**: what will be delivered (features, deliverables).
- **Time**: when it will be delivered (the schedule).
- **Cost**: the money and people (the budget).

They are **linked**: change one and at least one of the others must change or **quality** will pay. Quality is often drawn in the middle of the triangle, as the thing that suffers when the constraints are squeezed. Some modern frameworks add **risk** or **resources** as further dimensions.

```mermaid
flowchart TD
    Q["Quality<br/>(the result of the trade-offs)"]
    S["Scope"] --- T["Time"]
    T --- C["Cost"]
    C --- S
    S --> Q
    T --> Q
    C --> Q
```

*Reading the diagram:* each constraint is connected to the others; pushing on one moves the others, and quality is what gets squeezed when you push on all three at once.

How different approaches use it:

| Approach | Fixed | Flexible |
|---|---|---|
| Traditional (predictive) | Scope | Time and cost (change requests extend them) |
| Agile ([lesson 02](02_agile_and_scrum.md)) | Time (sprint length) and cost (team size) | Scope (reprioritised each sprint) |

The practical value of the triangle is a **conversation**: when a stakeholder says "we need everything by the original date with the same team", you ask "which of the three can move?" and show what each choice costs.

## 2. The work breakdown structure (WBS)

A **WBS** is a hierarchical decomposition of the **total scope** into smaller and smaller **deliverables** until you reach **work packages**: pieces small enough to estimate, assign and track. The key rule is the **100% rule**: the WBS must include 100% of the work in scope, and nothing outside it. It is organised by **deliverables (nouns)**, not activities (verbs), at least at the upper levels.

```mermaid
flowchart TD
    P["Orchard self-service launch"] --> A["1 Requirements and design"]
    P --> B["2 Product build"]
    P --> C["3 Quality and release"]
    P --> D["4 Project management"]
    B --> B1["2.1 Backend API"]
    B --> B2["2.2 Frontend"]
    B --> B3["2.3 Data migration"]
    C --> C1["3.1 Integration and testing"]
    C --> C2["3.2 Documentation"]
    C --> C3["3.3 Release"]
```

*Reading the diagram:* the level-1 boxes split the whole project; the level-2 boxes are the work packages that the team estimates and assigns. If a task on someone's list does not appear in any box, either the WBS is incomplete or the task is out of scope, and you should find out which. A WBS has **no times and no order**: those come next.

A WBS is what lets you answer "what is in the project?" and "have we forgotten anything?" It is the base for estimates ([lesson 04](04_requirements_and_estimation.md)), the schedule, the cost and the risk analysis. In an agile team the **backlog** plays a similar role, as an ordered, evolving list of stories under epics.

## 3. Schedule: Gantt chart, dependencies and the critical path

A **Gantt chart** draws each task as a horizontal bar on a time axis, so you can see the order, the overlaps and the end date. To build one you need, for each task, a **duration** (an estimate) and its **dependencies** (the tasks that must finish first; the most common type is *finish-to-start*).

The same invented project as in the lab (nine tasks; dates are used as calendar days for the picture):

```mermaid
gantt
    title Orchard launch: critical path in red
    dateFormat YYYY-MM-DD
    axisFormat %d %b
    section Critical path
    Requirements    :crit, req, 2026-12-01, 3d
    Design          :crit, des, 2026-12-04, 4d
    Backend API     :crit, api, 2026-12-08, 8d
    Integration     :crit, int, 2026-12-16, 3d
    Testing         :crit, tst, 2026-12-19, 4d
    Release         :crit, rel, 2026-12-23, 1d
    section Other tasks
    Frontend        :fe, 2026-12-08, 6d
    Data migration  :dm, 2026-12-08, 5d
    Documentation   :doc, 2026-12-14, 3d
```

*Reading the chart:* the highlighted tasks follow each other with no gaps. The other three tasks have room to slip.

**The critical path** is the **longest chain of dependent tasks** through the project. Its length is the **shortest possible project duration**. Tasks on it have **zero float** (slack): any delay moves the end date. Tasks off it have **float**: they can slip by that many days without delaying the project.

How to find it (the **critical path method, CPM**), in four steps that the lab implements and that interviewers like you to describe:

1. **Forward pass:** for each task in order, **earliest start (ES)** = the largest earliest finish of its predecessors (0 for the first), **earliest finish (EF)** = ES + duration. The largest EF is the project duration.
2. **Backward pass:** from the project duration, going backwards, **latest finish (LF)** = the smallest latest start of its successors, **latest start (LS)** = LF - duration.
3. **Float** = LS - ES (equivalently LF - EF).
4. The **critical path** = tasks with float 0.

In the lab's data the total effort is 37 days of work, but the project takes **23 days** because tasks run in parallel; the critical path is Requirements, Design, Backend API, Integration, Testing, Release. Frontend has 2 days of float; Data migration and Documentation each have 6.

What the critical path tells you to do:

- **Watch the critical tasks closely**: a day lost here is a day lost on the project.
- **Put effort where it helps**: speeding up a non-critical task saves nothing for the deadline. Shortening a critical task helps only until another path becomes critical.
- **Ways to compress the schedule**: **crashing** (adding resources to critical tasks, which costs money and has diminishing returns) and **fast-tracking** (running tasks in parallel that were planned in sequence, which adds risk and rework). Cutting scope is often the cheapest option.
- **Remember the limits**: the plan is only as good as the estimates ([lesson 04](04_requirements_and_estimation.md)), the dependency list and the resource availability (the classic CPM ignores that one person cannot do two tasks at once).

Adaptive teams replace the detailed Gantt chart with a **roadmap** (themes by quarter) and a **release forecast** based on velocity or throughput (lessons 02 and 03). The reasons are the same: a detailed long-range schedule becomes false precision when requirements move. Still, the dependency thinking (what blocks what, what is the long pole?) is valuable in any approach, for example across teams.

## 4. The risk register

A **risk** is an uncertain event that, if it happens, affects an objective. (An **issue** is a risk that has already happened. A risk can be positive, an **opportunity**, but most registers focus on threats.) A **risk register** is a living table of the risks, reviewed regularly.

| Field | What goes in it | Example |
|---|---|---|
| ID and description | A clear statement: cause, event, effect | "If the payment provider changes its API (cause), the integration may break (event), delaying release by two weeks (effect)" |
| Probability | Likelihood (low/medium/high or a percentage) | Medium (30%) |
| Impact | Severity if it happens (cost, time, quality) | High |
| Score (exposure) | Probability x impact; used to rank | 3 x 3 = 9 on a 1 to 5 scale gives priority |
| Response | What we will do | Mitigate: agree a contract clause and abstract the provider behind an interface |
| Owner | One named person | A named lead |
| Trigger and status | The early warning sign; open, closed, occurred | "Provider announces a new version" |

**Responses to a threat (four classic options):**

| Response | Meaning | Example |
|---|---|---|
| **Avoid** | Remove the cause: change the plan | Drop the risky feature or choose a proven library |
| **Mitigate** | Reduce the probability or impact | Prototype early; add automated tests; train a second person |
| **Transfer** | Shift the impact to someone else | Insurance, a fixed-price contract for that part, a vendor service level agreement |
| **Accept** | Do nothing now (**passive**), or set aside a **contingency** (time, money) | Small risk; keep a buffer of two days |

Good habits: write risks **specifically** (not "the schedule might slip"), assign **one owner** each, review the top risks at every status meeting, and keep a **contingency** (a reserve for known risks) separate from **management reserve** (for unknown ones). Retire risks that have passed and add new ones as the project learns. Agile projects keep the same register, often reviewed in the Retrospective or in planning, with the **spike** as a favourite mitigation ([lesson 01](01_sdlc_models.md)).

## 5. Stakeholders and the RACI matrix

A **stakeholder** is anyone affected by the project or able to affect it: the sponsor who pays, users, customers, the operations team that will run the result, legal, other teams who depend on you. Projects fail through ignored stakeholders more often than through technology.

A common tool is the **power/interest grid**:

| | Low interest | High interest |
|---|---|---|
| **High power** | **Keep satisfied**: brief them on key decisions and check for objections (a senior executive) | **Manage closely**: involve them in decisions, regular one-to-one updates (the sponsor, the product owner) |
| **Low power** | **Monitor**: minimal effort, general updates (other departments) | **Keep informed**: regular updates and a feedback channel (end users) |

A **communication plan** follows: who gets what information, how often and in what form (a weekly e-mail, a monthly steering meeting, a demo every sprint).

A **RACI matrix** assigns responsibility for each task or deliverable:

- **R**esponsible: does the work (can be several).
- **A**ccountable: owns the outcome and signs it off. **Exactly one** per item.
- **C**onsulted: gives input before (two-way communication).
- **I**nformed: told afterwards (one-way).

| Deliverable | Product Owner | Tech lead | Developers | Security | Support lead |
|---|---|---|---|---|---|
| Requirements | A | C | C | C | C |
| Backend API | I | A | R | C | I |
| Security review | I | C | R | A | I |
| Release | A | R | R | I | I |

*Reading the table:* each row has **one A**. If a row has no A, nobody owns it; two As means nobody does. Too many Cs slows decisions; too many Is is spam.

## 6. Status reporting

A status report answers three questions: **where are we against the plan, what is at risk, and what do you need from me?** A good one is short, honest and early. A typical shape:

| Section | Content |
|---|---|
| Overall status | **RAG** (red, amber, green) for schedule, scope/quality, budget, with one line each |
| Progress since last report | What was finished (deliverables, not hours spent) |
| Next period | The main things planned |
| Risks and issues | Top three, with owner and response |
| Decisions or help needed | A clear ask, with a date |
| Metrics | A small chart: burnup, milestone trend, or throughput and cycle time (lessons 02 and 03) |

**RAG rules that work:** define them in advance (for example green: on track; amber: at risk, with a recovery plan; red: will miss without a decision). Report **trends**, not just snapshots. The **watermelon problem**: a project that is green on the outside (the report) and red on the inside (reality) because nobody wants to deliver bad news. Prevent it by treating early bad news as good behaviour, and by reporting facts (the actual burndown, the date of the last working demo) rather than feelings.

Adjust the report to the audience: executives want the outcome, the date and the money, in three lines; the team wants the details. Never surprise a stakeholder in a meeting: share bad news one-to-one beforehand.

## 7. Goals and measures: OKRs and KPIs

**OKRs (Objectives and Key Results)** are a goal-setting method popularised by Andy Grove at Intel and by John Doerr's book *Measure What Matters*, and used at Google. An **Objective** is a qualitative, ambitious, inspiring goal. **Key Results** are 2 to 5 measurable outcomes that show whether it has been reached. OKRs are typically set for a quarter. They are **outcomes** ("customers resolve problems without calling us"), not tasks ("build the reset page").

Example (fictional, for the Orchard team):

- **Objective:** Customers solve most problems themselves.
- KR1: Increase the share of support questions solved without an agent from 35% to 60%.
- KR2: Reduce average time to reset an account from 12 minutes to under 2 minutes.
- KR3: Keep the customer satisfaction score for self-service at 4.2 out of 5 or higher.

Some organisations score key results from 0 to 1 and treat 0.6 to 0.7 on a "stretch" goal as success; others expect a full 1.0 on "committed" ones. Know which convention your organisation uses.

**KPIs (Key Performance Indicators)** are **ongoing health measures** of something you want to keep an eye on, usually with a target or a threshold: uptime, defect rate, lead time, customer churn, cost per ticket. A **KPI** monitors; an **OKR** changes something.

| | OKR | KPI |
|---|---|---|
| Purpose | Drive change toward an ambitious goal | Monitor the health of something that exists |
| Period | A quarter, then replaced | Continuous |
| Nature | Often a stretch | Often a threshold or target |
| Example | "Reduce support calls by 40%" | "Support first-response time under 1 hour" |

Pitfalls (a recurring theme of this course): when a measure becomes a target, people optimise the measure rather than the goal (lines of code, number of tickets closed, velocity). Prefer **outcomes** over **outputs**, pair a measure with a counter-measure (speed with quality), and use measures to learn, not to punish. In engineering organisations a well-known set of delivery measures is the **DORA metrics** ([lesson 09](09_ci_cd_and_devops.md)).

## 8. Situations and responses

**The project is behind schedule.** 1) Find the **real** status (what is finished and working, not "90% done"). 2) Check the critical path: is the delay on it? If not, use the float. 3) Diagnose the cause: estimates, scope added, dependencies, quality, availability. 4) Offer options with costs: cut or defer scope (usually the best), move the date, add resources where it helps (with onboarding cost; adding people to a late project often makes it later, a point made by Fred Brooks in *The Mythical Man-Month*), reduce risk by fast-tracking with care. 5) Tell the sponsor **early**, with the options, and ask for a decision. Do not quietly work overtime to hide it.

**Scope creep.** Name it neutrally ("this is new work"), write it down, estimate it, and show the effect on time and cost. Decide through an agreed **change control** path: in a plan-driven project a change request goes to a sponsor or change board; in an agile team the Product Owner reorders the backlog and something moves out. The principle: **change is allowed; invisible change is not.**

**A risk becomes an issue.** Follow the planned response first (the trigger and owner were written for this moment), then assess the real impact, update the schedule and the register, communicate quickly and honestly, and hold a short review afterwards on whether the risk had been scored correctly.

**Two senior stakeholders want opposite things.** Do not choose silently. Bring them to the shared goal, show the trade-off on the triple constraint, make the decision owner explicit (the sponsor), and record the decision. If it is political, escalate with a clear question and a recommendation.

**A team member is overloaded or blocked.** Check whether they are on the critical path, rebalance work, remove the blocker (that is the manager's or Scrum Master's job), and look at WIP ([lesson 03](03_kanban_and_lean.md)): doing five things at once makes all of them late.

**Someone asks "are we on track?" and you do not know.** That is the signal that the plan lacks small measurable milestones. Define the next three checkpoints with observable evidence (a working demo, a passed test, a signed-off deliverable) and report against those.

## Visualize it

How the tools in this lesson relate through the life of a project:

```mermaid
flowchart LR
    G["Goals<br/>OKRs"] --> S["Scope<br/>WBS"]
    S --> SC["Schedule<br/>Gantt and critical path"]
    SC --> R["Risks<br/>register"]
    R --> P["People<br/>RACI and stakeholders"]
    P --> X["Execute and track"]
    X --> RP["Status report<br/>RAG and KPIs"]
    RP -->|"re-plan"| SC
    RP -->|"change request"| S
```

*Reading the diagram:* planning moves left to right, but the loop at the end is what makes a project managed rather than merely planned: the status report triggers **re-planning** (schedule) or a **change request** (scope). The same loop appears in agile frameworks as the sprint review.

## Common mistakes

- **Planning to the last detail far into the future.** Long-range detail is false precision. Plan in detail for the near term and in outline beyond.
- **A WBS by activities with no deliverables.** "Do testing" cannot be checked for completeness. Decompose into deliverables.
- **Ignoring the critical path.** Effort spent on tasks with float does not move the date. Check float first.
- **A risk register nobody reads.** It is written at the start and never again. Review the top risks in every status meeting and assign owners.
- **Vague risks** ("things may go wrong"). Write cause, event and effect so the response is clear.
- **Two accountable people, or none, in a RACI.** One A per item.
- **Reporting green until the day it turns red** (the watermelon). Define the colours and reward early warnings.
- **Treating scope, time and cost as independent.** "Same scope, same date, same cost" with an unchanged team is a wish. Ask which of the three can move.
- **OKRs that are task lists, or KPIs used as targets for individuals.** Use outcomes and pair measures to avoid gaming.
- **Skipping stakeholders who are "low interest".** An ignored operations team that must run the result can stop the release at the last moment.

## Interview corner

**Q1. What is the triple constraint, and how do you use it?**

<details><summary>Answer</summary>

Scope, time and cost are linked: changing one changes at least one other, or quality suffers. I use it to make trade-offs explicit with stakeholders: "you can have the full scope at the original date if we add budget; or the original budget and date with a reduced scope". Traditional projects fix scope and flex time and cost; agile projects fix time and cost and flex scope.
</details>

**Q2. What is a WBS?**

<details><summary>Answer</summary>

A hierarchical breakdown of the total scope into deliverables and then into work packages that can be estimated and assigned. It follows the 100% rule: it contains all the work in scope and nothing else. It gives the basis for the schedule, cost and risk analysis and helps find forgotten work.
</details>

**Q3. What is the critical path, and why does it matter?**

<details><summary>Answer</summary>

The longest chain of dependent tasks; its length is the shortest possible project duration. Tasks on it have zero float, so a delay to any of them delays the project. Tasks off it have float. It matters because it tells where to focus attention and where extra resources help: speeding up a task off the critical path saves nothing. To find it: forward pass for earliest times, backward pass for latest times, float = LS - ES, critical tasks have float 0.
</details>

**Q4. How do you manage risk on a project?**

<details><summary>Answer</summary>

Identify risks early (workshops, past projects, checklists), write each as cause-event-effect, score probability and impact, rank by exposure, pick a response (avoid, mitigate, transfer or accept), name an owner and a trigger, keep a contingency, and review the register regularly. When a risk happens, follow the planned response and update the plan. Agile teams use spikes and early demos to retire the biggest risks first.
</details>

**Q5. Explain RACI. What is the most common error?**

<details><summary>Answer</summary>

Responsible (does the work), Accountable (owns the outcome and approves; exactly one), Consulted (gives input beforehand), Informed (told afterwards). Common errors are missing or multiple Accountable, too many Consulted, and treating it as a one-off document instead of a tool to settle ambiguity at the start.
</details>

**Q6. Your project is two weeks behind with a fixed launch date. What do you do?**

<details><summary>Answer</summary>

Establish the true status and the cause, check whether the delay is on the critical path, then give the sponsor options with costs: reduce or defer scope (usually the cheapest), compress the critical path by fast-tracking or adding resources where they help, or move the date. Recommend one, ask for a decision early, update the plan and the risk register, and increase the frequency of status updates. I would warn against heroics and adding people blindly, since late additions can slow a project down.
</details>

**Q7. What is the difference between OKRs and KPIs?**

<details><summary>Answer</summary>

OKRs are goals for change: an ambitious Objective with 2 to 5 measurable Key Results, reviewed each quarter. KPIs are ongoing indicators of health with a target or threshold, such as uptime. OKRs drive improvement; KPIs monitor. Both should be outcome-based, and neither should be used as an individual performance target, because a measure that becomes a target gets gamed.
</details>

**Q8. How do you keep stakeholders informed without overloading them?**

<details><summary>Answer</summary>

Map them on a power/interest grid and write a communication plan: sponsors and high-power, high-interest stakeholders get close involvement and regular one-to-ones; high power, low interest get brief updates on key decisions; low power, high interest get regular summaries and a feedback channel. Keep status reports short with a RAG, risks and clear asks, and share bad news early and in person.
</details>

## Exercises

Thinking and calculation exercises with model answers. The lab has runnable versions of the critical-path exercises.

### Exercise 1 — find the critical path by hand (easy)

Tasks: A (2 days, no predecessors), B (4, after A), C (3, after A), D (2, after B and C). What is the project duration, the critical path and the float of C?

<details><summary>Solution</summary>

Paths: A-B-D = 2 + 4 + 2 = 8; A-C-D = 2 + 3 + 2 = 7. The duration is **8 days**; the critical path is **A, B, D**. C finishes on day 5 but D cannot start until B finishes on day 6, so C has **1 day of float**.
</details>

### Exercise 2 — risk exposure (easy)

Three risks scored on probability (1 to 5) and impact (1 to 5): (a) key developer leaves: 2 and 5; (b) vendor API changes: 3 and 4; (c) a stakeholder wants a late redesign: 4 and 2. Rank them and propose a response for the top one.

<details><summary>Solution</summary>

Exposure = probability x impact: (a) 10, (b) 12, (c) 8. Ranking: **(b), (a), (c)**. For (b), mitigate: isolate the vendor behind an interface, read the vendor's change policy, add contract tests that fail when the API changes, and set a trigger (the vendor's announcement). Note that (a) has the highest impact; some teams also treat any impact 5 as needing a plan regardless of score (for example documenting and pairing to spread knowledge).
</details>

### Exercise 3 — fill in a RACI (medium)

For "approve the production release", the roles are Product Owner, Tech lead, Developers, Security, Support lead, CEO. Propose a RACI and justify the Accountable.

<details><summary>Solution</summary>

A: **Product Owner** (owns the decision to ship value) or the release manager if one exists (exactly one). R: Tech lead and Developers (prepare and execute the release). C: Security (sign-off on open vulnerabilities) and Support lead (readiness to handle calls). I: CEO. The key points: one A, the people who do the work are R, people with a veto or required input are C, and the CEO is informed rather than consulted unless the release has strategic risk.
</details>

### Exercise 4 — what is the stakeholder strategy? (medium)

Place these on the power/interest grid and say how you would engage each: the CFO who funds the project but rarely reads emails; the end users; the operations team who will run it; a vendor.

<details><summary>Solution</summary>

CFO: high power, lower interest: **keep satisfied**, with a short monthly summary and early notice of budget decisions. End users: low power, high interest: **keep informed**, involve them in demos and feedback. Operations team: moderate power (they can block go-live) and high interest: **manage closely**, involve them early in readiness and runbooks. Vendor: depends on dependence; for a critical vendor, **manage closely** with regular contact and an agreed escalation route. State the assumption: the grid depends on the context.
</details>

### Exercise 5 — good or bad OKR? (medium)

Judge and rewrite these: (a) "Objective: Build the reset page. KR: Ship by March." (b) "Objective: Improve quality. KR: Fewer bugs."

<details><summary>Solution</summary>

(a) A task and a date, not an outcome. Rewrite: "Objective: Customers can recover their own accounts. KR1: 80% of resets completed without contacting support. KR2: median reset time under 2 minutes." (b) Vague. Rewrite with numbers and a counter-measure: "KR1: Reduce customer-reported defects per release from 14 to under 5. KR2: Keep release frequency at least weekly" (so quality is not bought by releasing less).
</details>

### Exercise 6 — scope change on a fixed date (hard)

Six weeks into a 12-week project, the sponsor asks for a new reporting dashboard (estimated 4 weeks of work for the full team). The date is fixed by a trade show. The critical path currently has no slack. Describe your response in steps, with the options you would offer.

<details><summary>Solution</summary>

1. **Do not say no or yes reflexively**; clarify the need behind the dashboard (what decision does it support, for whom, by when). 2. Estimate the real impact: 4 weeks of full-team work on a path with no slack means a four-week slip or removed scope. 3. Offer options with consequences: (a) **swap**: drop equal-value scope (list the candidates, such as a lower-priority export feature and a secondary report); (b) **reduce**: a first, minimal dashboard (two numbers on one page, perhaps 1 week) for the trade show, the rest later; (c) **add**: extra resources, noting onboarding and coordination cost and that only some work parallelises; (d) **move the date**: not possible here, so state that explicitly. 4. Recommend (b) plus (a) with reasons, and ask the sponsor to **decide in writing** (a change request). 5. Update the plan, the risk register (a new dependency and risk), and the status report. 6. Re-check the critical path after the change.
</details>

## Recap

- The triple constraint links scope, time and cost; quality pays when all three are squeezed. Use it to make trade-offs explicit.
- A WBS decomposes all of the scope into deliverables and work packages (the 100% rule).
- A Gantt chart shows order and overlap; the critical path (zero float) is the longest chain of dependent tasks and sets the end date. Speeding up non-critical tasks saves no time.
- A risk register lists specific risks with probability, impact, response (avoid, mitigate, transfer, accept), owner and trigger, and is reviewed regularly.
- Map stakeholders by power and interest; use a RACI with exactly one Accountable per item.
- Status reports are short, honest and early: RAG, progress, risks, decisions needed. Beware the watermelon.
- OKRs drive change with outcomes; KPIs monitor health. Measures that become targets get gamed.
- Change is allowed, invisible change is not: make every change's cost visible and decide it explicitly.

## Go deeper

- [Atlassian: Project management guide](https://www.atlassian.com/work-management/project-management) — introductions to scope, schedule, risk and reporting for modern teams.
- [Project management triangle (Wikipedia)](https://en.wikipedia.org/wiki/Project_management_triangle) — the triple constraint, its variants and its criticisms.
- [Work breakdown structure (Wikipedia)](https://en.wikipedia.org/wiki/Work_breakdown_structure) — the 100% rule, levels and examples.
- [Critical path method (Wikipedia)](https://en.wikipedia.org/wiki/Critical_path_method) — the algorithm, float and the history of CPM.
- [RACI matrix (Wikipedia)](https://en.wikipedia.org/wiki/Responsibility_assignment_matrix) — the variants (RACI, RASCI) and how to build one.
- [Google re:Work: Set goals with OKRs](https://rework.withgoogle.com/guides/set-goals-with-okrs/steps/introduction/) — a practical guide from a company that uses them.
- [Software Engineering at Google (free book)](https://abseil.io/resources/swe-book) — chapters on leading teams and how large organisations plan and decide.

**Next:** [lesson 06 — Data science project lifecycle](06_data_science_project_lifecycle.md).
