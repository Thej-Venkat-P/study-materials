# Requirements and estimation — user stories, acceptance criteria, story points and prioritisation

**02 · Core CS › Software engineering · Lesson 04** · ~75 min · Level: Core · Prerequisites: [lesson 02 — Agile and Scrum](02_agile_and_scrum.md), [lesson 03 — Kanban and lean](03_kanban_and_lean.md) · updated: 2026-11-20

## What you'll learn

- Tell **functional** from **non-functional** requirements and say how a team finds them out.
- Write a **user story** and attach **acceptance criteria** in **Given / When / Then** form.
- Check a story against **INVEST** and split one that is too big.
- Explain **story points** versus **hours**, and run a **planning poker** session.
- Prioritise a backlog with **MoSCoW** (and know its limits).
- Respond when an estimate is badly off, scope creeps, or a requirement is vague.

## Big picture

Two questions decide whether a project goes well: **"what exactly are we building?"** (requirements) and **"how much will it take?"** (estimation). Most failures are not coding failures. They are a feature that nobody wanted, a requirement that two people read differently, or a promised date that came from hope.

An analogy: ordering a custom cake. **Requirements** are the order: size, flavour, allergies, date. A vague order ("something chocolatey") gets you a surprise; an over-detailed order (a 40-page specification) is out of date by the time it is read. **Estimation** is the baker's answer to "how long?". A fair baker compares it with cakes already made ("about like the last wedding cake") and says "two to three days", not "47 hours and 12 minutes".

| Topic | The question | Output | Risk if done badly |
|---|---|---|---|
| Requirements | What must the system do, and how well? | Backlog of stories with acceptance criteria | Building the wrong thing, or things people read differently |
| Estimation | How big is it, and when can we deliver? | A size per item and a forecast range | False precision, missed dates, mistrust |
| Prioritisation | What comes first? | An ordered backlog | Everything is "top priority" and nothing ships |

## 1. Requirements: what, and how well

A **requirement** is a statement of something the system must do or be. Two families:

- **Functional requirements** say **what** the system does: "a customer can reset a password by email", "the report lists unpaid invoices older than 30 days".
- **Non-functional requirements (NFRs)**, also called quality attributes, say **how well** it does it: performance ("a search returns within 300 ms for 95% of requests"), security ("passwords are stored hashed"), availability, usability, accessibility, privacy, maintainability. NFRs are often forgotten at first and cause the most expensive rework later.

Requirements come from **elicitation**: interviews with users, observing real work, reading support tickets, looking at analytics, workshops, prototypes. Keep two ideas apart: the **stakeholder's stated solution** ("add a dropdown") and the **underlying need** ("I need to filter by team quickly"). Asking "what are you trying to achieve?" often uncovers a cheaper solution.

Traditional projects write a long requirements document; agile teams keep a living **backlog** and refine items continuously (Scrum calls this refinement). Either way a good requirement is **clear** (one reading), **testable** (you can say when it is met), **necessary** and **traceable** (you know who needs it and why).

| Poor requirement | Why it fails | Better |
|---|---|---|
| "The system should be fast." | Not testable | "95% of search requests return in under 300 ms with 100 concurrent users" |
| "The user can upload files." | Which files? how large? | "A user can upload a PDF or PNG up to 10 MB; larger files show an error message" |
| "Easy to use." | Opinion | "A new user completes checkout without help in under 3 minutes in a usability test of 5 people" |

## 2. User stories

A **user story** is a short description of a feature from the point of view of the person who wants it. The usual template:

> **As a** *type of user*, **I want** *a goal*, **so that** *a benefit*.

Example (the fictional "Orchard" support app): "As a customer, I want to reset my password by email, so that I can regain access without calling support."

The "so that" clause matters most: it carries the **why**, which lets the team propose alternatives. Ron Jeffries described a story as three Cs: the **Card** (a short written reminder), the **Conversation** (the details are worked out in discussion) and the **Confirmation** (the acceptance criteria that say it is done). A story is a **promise to talk**, not a full specification.

Stories sit in a hierarchy. A large goal is an **epic** (for example "self-service account management"); it is split into **stories**, which can be split into **tasks** (the technical steps, such as "add the reset endpoint"). Stories describe user-visible value; tasks describe work.

```mermaid
flowchart TD
    E["Epic: self-service account management"] --> S1["Story: reset password by email"]
    E --> S2["Story: update profile details"]
    E --> S3["Story: close my account"]
    S1 --> T1["Task: reset endpoint"]
    S1 --> T2["Task: email template"]
    S1 --> T3["Task: rate limiting"]
```

*Reading the diagram:* the left-to-right depth is detail. Value is delivered at the **story** level; tasks are the team's plan for building one story. A task on its own ("add the endpoint") is not shippable.

## 3. Acceptance criteria and Given / When / Then

**Acceptance criteria** are the conditions that must hold for **this** story to count as done (compare the team-wide Definition of Done in [lesson 02](02_agile_and_scrum.md)). They are best written as **examples**, which is why many teams use the **Given / When / Then** format from behaviour-driven development (BDD):

- **Given** a starting situation (the context),
- **When** something happens (an action by a user or the system),
- **Then** a result you can observe.

Martin Fowler describes the format as a way to structure a test as a **specification by example**. In the Gherkin language used by tools like Cucumber, a scenario looks like this (a readable text format; nothing to run here):

```gherkin
Feature: Reset password

  Scenario: A registered customer requests a reset link
    Given a registered customer with the email "mina@example.com"
    When she requests a password reset for "mina@example.com"
    Then a reset email is sent to "mina@example.com"
    And the link in the email expires after 30 minutes

  Scenario: An unknown email address
    Given no account exists for "ghost@example.com"
    When someone requests a password reset for "ghost@example.com"
    Then the page shows the same confirmation message as for a known address
    And no email is sent
```

**What to notice:** each scenario is one concrete example with exact values. The second one captures a **security decision** (do not reveal which addresses are registered) that is easy to miss in a sentence-style requirement. Writing examples forces the team to find edge cases before coding. Typical scenarios cover the **happy path**, **error cases**, **boundaries** (empty, maximum, just over the limit) and **permissions**.

A story with five to eight short scenarios is usually enough. If you need twenty, the story is too big.

## 4. INVEST: a checklist for good stories

Bill Wake coined the **INVEST** mnemonic. A good story is:

| Letter | Meaning | A failing example | The fix |
|---|---|---|---|
| **I**ndependent | Can be built and delivered in any order | Story B cannot start until story A ships | Reorder, merge, or split along a different line |
| **N**egotiable | Details are agreed in conversation, not fixed in contract text | A 3-page specification for a button | Keep the card short and discuss |
| **V**aluable | Delivers value to a user or the business | "Create the database tables" | Slice vertically: the thinnest working path from UI to data |
| **E**stimable | The team knows enough to size it | "Integrate with the legacy system" (unknown) | Do a spike (a short investigation) first |
| **S**mall | Fits comfortably within one sprint, ideally a few days | "Build the whole checkout" | Split it |
| **T**estable | You can say when it is done | "The page should feel modern" | Add acceptance criteria |

The most common failure is **horizontal slicing**: splitting work by technical layer ("database story", "API story", "UI story"). None of them delivers value alone, and the integration surprises appear at the end. **Vertical slicing** instead delivers a thin version of the whole stack: "a customer can reset a password with an email link", then later "with SMS", "with rate limiting".

**Ways to split a big story:** by workflow step; by business rule or variation; by data type; by user type; by happy path first and exceptions later; by performance (make it work, then make it fast); and by the **spike** (investigate first).

## 5. Estimation: why it is hard, and what it is for

An **estimate** is a forecast, not a promise. It is hard because software work is new each time. A widely used picture is the **cone of uncertainty**: early in a project the real effort can differ from the estimate by a large factor in either direction (studies by Boehm and later McConnell describe ranges of several times at the start, narrowing as decisions are made and work is done). The consequence: **early estimates should be ranges**, and they must be **re-made** as you learn.

Estimates serve decisions: what fits in a sprint, whether a project is worth doing, whether a deadline is realistic. They are not a measure of a person's worth or a contract.

**Hours versus story points.** Absolute estimates ("this takes 6 hours") are easy to misread: they depend on who does the work, they invite the person to be held to the number, and people systematically underestimate (**planning fallacy**: we imagine the best case and forget interruptions, reviews and rework). Humans are better at **comparing** than at predicting absolute time: you can tell that a task is about twice as hard as another more reliably than you can say how many hours it takes.

**Story points** are a relative size unit, with no fixed meaning outside the team. A team picks a **reference story** (say, "reset password" = 3) and sizes new items against it: bigger, smaller or about the same. Many teams use the **modified Fibonacci** scale 1, 2, 3, 5, 8, 13, 20. The gaps grow with the size on purpose, because the larger the item, the larger the uncertainty: debating whether a story is 12 or 13 is pointless precision.

| | Hours (ideal time) | Story points |
|---|---|---|
| Unit | Time | Relative size (complexity, effort, uncertainty) |
| Depends on who does it | Yes | Less so: it is the team's shared scale |
| Risk | Treated as a commitment or a deadline | Treated as hours in disguise, or as a productivity score |
| Works well with | Fixed-skill tasks, per-person plans | Team-level forecasting with velocity ([lesson 02](02_agile_and_scrum.md)) |
| Common alternative | | **Counting items** (all items are roughly one size after splitting) |

A **caution that matters in interviews**: story points are a means, not the goal. Many strong teams skip them and simply **count stories** (after splitting to a similar size) and forecast with throughput ([lesson 03](03_kanban_and_lean.md)). The key skill is keeping items small, which is also what makes estimates better. Do not claim that points are "required by Scrum": the Scrum Guide does not mention story points.

### Planning poker

**Planning poker** is a technique for team estimation that avoids **anchoring** (the first number spoken biases everyone). The steps:

```mermaid
flowchart TD
    A["Product Owner reads the story<br/>and answers questions"] --> B["Each person privately picks a card"]
    B --> C["Everyone reveals at once"]
    C --> D{"Do estimates agree?"}
    D -->|"yes"| E["Record the number"]
    D -->|"no"| F["Highest and lowest explain their reasoning"]
    F --> G["Short discussion"]
    G --> B
```

*Reading the diagram:* the value is in the **disagreement**. If one developer says 3 and another says 13, they are probably imagining different work (one forgot the migration; the other assumed a new service). The discussion removes the misunderstanding, which is more valuable than the number. Limit the rounds (two or three), and if the group cannot agree, the story is probably too vague: split it or schedule a spike.

Related quick techniques: **T-shirt sizes** (S, M, L, XL) for early, rough sizing of many items; **affinity estimation** (sort cards from smallest to largest on a wall, then assign points) for a big backlog; and the **three-point estimate** (best, likely, worst case; a common weighted mean is (best + 4 x likely + worst) / 6) for a single larger task.

### From estimates to dates

Do not convert points into hours. Use **velocity** (the points finished per sprint, from lesson 02) or **throughput** (items per week, lesson 03) to forecast: "the remaining 120 points at 20 to 30 points per sprint means 4 to 6 sprints." The forecast is a **range** and it is revised every sprint.

## 6. Prioritising: MoSCoW and its relatives

When more is requested than fits, you must choose. **MoSCoW** (from the DSDM agile method) sorts requirements into four classes:

| Class | Meaning | Test question |
|---|---|---|
| **Must have** | Without it the release is a failure or illegal or unsafe | "If this is missing, is it still worth releasing?" (No: it is a Must) |
| **Should have** | Important and painful to omit, but a workaround exists | "Can we ship and add it soon after?" |
| **Could have** | Nice to have, little impact if left out | "Do it if time is left" |
| **Won't have (this time)** | Agreed not to be delivered in this period | "Explicitly out, to be reconsidered later" |

(The lowercase "o"s are only to make the word pronounceable.) A well-known rule of thumb in DSDM is to keep **Must haves to about 60% of the planned effort**, leaving room for Shoulds and Coulds, so that if estimates are wrong the team still ships all the Musts. A backlog where 90% is "Must" has not been prioritised.

**Other tools** (be able to name two): **value versus effort** (a 2x2 grid: do high value, low effort first); **cost of delay** (what do we lose for each week we wait?); **weighted shortest job first (WSJF)**, which divides cost of delay by job size; **RICE** scoring (reach, impact, confidence, effort); the **Kano model** (basic needs, performance needs and delighters). All of them are aids to a conversation, not an answer; the Product Owner decides the order.

## 7. Situations and responses

**An estimate was badly off: a "3-point" story took the whole sprint.** First, learn rather than blame. Ask what was unknown (hidden dependency, unclear requirement, legacy code, a person absent) and whether it could have been spotted at refinement. Fix by splitting more, by asking "what could make this bigger?" in estimation, by using a spike for unknowns, and by keeping a **range** for the stakeholder. Re-forecast the rest of the work with the new data.

**Scope creep: "just one more small thing" keeps arriving.** Make each addition visible: write it as a story, estimate it, and show what it displaces ("we can add this; the export feature moves out of the release"). Use a **change-control** path appropriate to the project (the Product Owner decides in an agile team; a change board in a contract project). Scope creep is not caused by change itself, but by change **without cost being visible**. Trade-offs in the open usually settle it.

**The stakeholder gives a requirement that is vague ("make it intuitive").** Ask for an **example** or a recent situation ("what happened last time you used it?"), propose a testable criterion and have them confirm. If no one can define it, prototype something small and react to real use.

**Two stakeholders want conflicting things.** Go back to the goal and the value, show the conflict explicitly with data, and escalate the **decision** to whoever owns the priority (the Product Owner, a sponsor). Do not silently pick one.

**A manager asks for an exact date on day one of a new project.** Give a **range** and the assumptions, name the biggest unknowns, and agree when the estimate will be refined (after the first sprints, after the spike). Offer the options that move the date (cut scope, add time, add people only where it helps).

**"Why did you say 5 points last month and now it takes 8?"** Points are relative to the team's reference, and the understanding changed. Explain what you learned, and avoid re-estimating **finished** work (velocity should stay a measurement).

## Visualize it

How the pieces fit together, from an idea to a forecast:

```mermaid
flowchart TD
    N["Stakeholder need"] --> S["User stories<br/>with acceptance criteria"]
    S --> R["Refinement<br/>INVEST and splitting"]
    R --> P["Estimate<br/>points or counts"]
    P --> O["Prioritise<br/>MoSCoW, value vs effort"]
    O --> F["Forecast with velocity<br/>or throughput"]
    F --> D["Deliver a slice"]
    D --> L["Learn and re-plan"]
    L --> N
```

*Reading the diagram:* every arrow is a conversation. Requirements are not "gathered once"; they are re-examined as the team learns, and the forecast changes whenever the backlog or the data change. The loop from "Deliver" back to "Need" is the same feedback loop as in [lesson 01](01_sdlc_models.md).

## Common mistakes

- **Writing a story that is a task.** "Create the user table" delivers no value to a user. Slice vertically and write the user-visible goal.
- **Leaving out the "so that".** Without the reason, the team cannot find a cheaper way to meet the need. Always ask "why do you want this?".
- **Forgetting non-functional requirements.** Performance, security and accessibility are discovered at the end. Put them into stories and the Definition of Done.
- **Acceptance criteria that restate the title.** "The password reset works" cannot be tested. Write concrete examples with values.
- **Turning story points into hours** ("1 point = 4 hours"). The point of relative sizing is lost, and points become a deadline. Forecast with velocity.
- **Using velocity as a performance measure or comparing teams.** Points inflate. See the lab of [lesson 02](02_agile_and_scrum.md).
- **Estimating huge items precisely.** A 40-point "story" is a guess. Split it or do a spike.
- **Anchoring: the senior person speaks first.** Others adjust to their number. Reveal estimates simultaneously.
- **Everything is a Must.** If nothing can be dropped, a single slip breaks the release. Cap Musts, name Won't haves.
- **Treating an estimate as a promise.** Say "range, assumptions, re-forecast". Promises come from scope you control, not from numbers you guessed.

## Interview corner

**Q1. What is a user story, and what makes a good one?**

<details><summary>Answer</summary>

A short description of a feature from a user's point of view: "As a ..., I want ..., so that ...". A good one passes INVEST: independent, negotiable, valuable, estimable, small and testable. It is a placeholder for conversation, with acceptance criteria that say what done means.
</details>

**Q2. What is the difference between acceptance criteria and the Definition of Done?**

<details><summary>Answer</summary>

Acceptance criteria are specific to one story ("a reset link expires after 30 minutes"). The Definition of Done is the same for every item (code reviewed, tests passing, deployed to staging, documented). A story must satisfy both.
</details>

**Q3. Write acceptance criteria in Given/When/Then for a login with a locked account.**

<details><summary>Answer</summary>

Given a user whose account is locked after five failed attempts, when the user enters the correct password, then access is refused and a message explains how to unlock the account. A second scenario: given a locked account, when 30 minutes have passed, then the user can log in again. Good answers use concrete values, cover an error path and a boundary, and keep each scenario to one behaviour.
</details>

**Q4. Why use story points rather than hours? What are their downsides?**

<details><summary>Answer</summary>

Points are a relative measure: people compare sizes more reliably than they predict absolute time, and the scale belongs to the team, so it does not depend on who picks up the item. With velocity they give a forecast without blaming individuals. Downsides: they are misread as hours or a productivity score, cannot be compared across teams, and add little for teams whose items are all about the same size. Counting items is a valid alternative.
</details>

**Q5. How does planning poker work, and why is it useful?**

<details><summary>Answer</summary>

The Product Owner explains an item, everyone chooses a card privately, all reveal at once, the highest and lowest estimators explain, the team discusses and re-votes until the numbers converge. Simultaneous reveal avoids anchoring, and the discussion exposes different assumptions, which is the real benefit.
</details>

**Q6. Explain MoSCoW. What is the risk of too many Musts?**

<details><summary>Answer</summary>

Must, Should, Could, Won't have this time. Musts are the requirements without which the release fails. If most of the backlog is Must, there is no buffer: any underestimate causes a missed release, and the prioritisation has told the team nothing. A guideline from the DSDM method is to keep Musts around 60% of the effort.
</details>

**Q7. A client keeps adding small requests to the sprint. How do you handle it without damaging the relationship?**

<details><summary>Answer</summary>

Welcome the input and make the trade-off visible. Write each request as a story, estimate it, and show what moves out to fit it in. Agree a change path (requests go through the Product Owner, who decides what enters the next sprint). Show the effect on the forecast with data, offer to reprioritise, and give small fast wins in the Review so that the client feels heard.
</details>

**Q8. The team estimated three sprints, and after three it is only half done. What do you do?**

<details><summary>Answer</summary>

Tell the stakeholders early with data: the actual velocity, the remaining backlog, a new forecast as a range. Diagnose: was scope added, were estimates optimistic, were there unplanned interruptions, hidden dependencies, quality debt? Offer options: reduce scope (cut Coulds and Shoulds), extend the date, or add capacity where it helps (carefully; adding people late can slow a project down because of onboarding and coordination). Then fix the cause (smaller items, spikes, better refinement) and keep reporting.
</details>

## Exercises

Thinking exercises with model answers.

### Exercise 1 — fix the story (easy)

Rewrite as a proper user story with a benefit: "Add a CSV export button to the reports page."

<details><summary>Solution</summary>

"As a finance analyst, I want to export the report table as CSV, so that I can analyse it in a spreadsheet and send it to the auditors." Note the user type and the reason; with the reason, the team can ask whether a scheduled email would serve better, or whether Excel format is required.
</details>

### Exercise 2 — write acceptance criteria (medium)

For the story "As a shopper, I want to apply a discount code at checkout, so that I pay less", write three Given/When/Then scenarios: a happy path, an error case and a boundary.

<details><summary>Solution</summary>

1) Given a basket of 50.00 and a valid 10% code "SAVE10", when the shopper applies it, then the total shows 45.00 and the code appears on the order. 2) Given an expired code, when the shopper applies it, then the total does not change and the message says the code has expired. 3) Boundary: given a code that requires a minimum basket of 30.00 and a basket of 29.99, when applied, then it is rejected with the minimum shown; at 30.00 it is accepted. Other good scenarios: code used twice, code in lower case, two codes at once.
</details>

### Exercise 3 — apply INVEST (medium)

Which INVEST letters does this story fail, and how would you split it? "As a manager, I want a dashboard with all the company's metrics, so that I can see everything."

<details><summary>Solution</summary>

It fails **Small** (it is an epic), **Estimable** (what is "all"?), **Testable** (no way to say done) and arguably **Valuable** (vague benefit). Split by metric or by user: "as a sales manager I can see this week's revenue per region", then "pipeline value", then "a date filter". Start with the one decision the manager actually makes weekly. Ask: which three numbers do you look at every Monday?
</details>

### Exercise 4 — planning poker outcome (medium)

Five developers vote on a story: 3, 3, 5, 5, 20. What do you do, and what might the 20 mean?

<details><summary>Solution</summary>

The outlier is worth the most: ask the person who voted 20 to explain first. They may know something the others do not (a hidden dependency, a data migration, a security implication), or they may have misunderstood the scope. If the information is real, re-vote; the story may become 8 or 13, or need splitting. If it was a misunderstanding, clarify the story and re-vote. Do not average the votes to 7.2: averaging hides the conversation.
</details>

### Exercise 5 — MoSCoW for a release (medium)

A release for a ticket-booking site has these candidate items: pay by card; email confirmation; seat map; loyalty points; dark mode; GDPR cookie banner (legal requirement in the market). Classify them and justify two.

<details><summary>Solution</summary>

Must: pay by card (no sales without it), the cookie banner (legal), email confirmation (customers need proof). Should: seat map (very valuable, but a simple "choose a section" is a workaround). Could: dark mode. Won't (this time): loyalty points. Justify: the cookie banner is a Must because shipping without it is **illegal**, regardless of how little users care; loyalty points are valuable but need pricing and legal decisions and can follow a first release. Check that the Musts are about 60% of the effort, or you have no buffer.
</details>

### Exercise 6 — the estimate that was far off (hard)

A team estimated a "payment provider migration" story at 8 points; after four days they find that the old provider's webhooks carry data the new one does not. Describe your steps over the next two days as the Scrum Master or team lead, including what you tell the Product Owner.

<details><summary>Solution</summary>

1. **Stop and size the unknown**: a one-day spike to list the differences and the options (map the data, store it ourselves, drop a feature). 2. **Tell the Product Owner immediately**, with facts and options: "The migration will take longer than estimated. We found missing webhook data. Options: (a) add a lookup service, about 5 more points; (b) drop the loyalty feature temporarily; (c) postpone the migration." Provide the cost and risk of each, not only the problem. 3. **Split** the story: the part that is certain (the basic payment flow) can be finished and demonstrated; the uncertain part is a new story. 4. **Re-forecast** the sprint and the release. 5. In the Retrospective ask how the unknown could have been discovered earlier (a spike before estimating; asking "what could make this bigger?").
</details>

## Recap

- Requirements say **what** (functional) and **how well** (non-functional); good ones are clear, testable and necessary.
- A user story is "As a..., I want..., so that..."; it is a promise to talk. Acceptance criteria turn it into examples, often as Given/When/Then.
- INVEST checks a story: independent, negotiable, valuable, estimable, small, testable. Slice vertically and split big stories.
- Estimates are ranges that improve as you learn (cone of uncertainty). Story points are relative sizes; hours are not safe commitments; counting items is a legitimate alternative.
- Planning poker uses simultaneous reveal to avoid anchoring; the discussion matters more than the number.
- MoSCoW sorts into Must, Should, Could, Won't (this time); keep Musts limited so a slip does not break the release.
- Make the cost of every change visible, give ranges and assumptions, and re-forecast with real data.

## Go deeper

- [Atlassian Agile Coach: User stories](https://www.atlassian.com/agile/project-management/user-stories) — templates, examples and how stories relate to epics and initiatives.
- [Martin Fowler: Given When Then](https://martinfowler.com/bliki/GivenWhenThen.html) — the origin and purpose of the format as specification by example.
- [Cucumber: Gherkin reference](https://cucumber.io/docs/gherkin/reference/) — the full syntax for writing scenarios that tools can run.
- [Bill Wake: INVEST in Good Stories, and SMART Tasks](https://xp123.com/invest-in-good-stories-and-smart-tasks/) — the original article on the INVEST criteria.
- [Mountain Goat Software: Planning Poker](https://www.mountaingoatsoftware.com/agile/planning-poker) — how the technique works, by a leading agile author.
- [MoSCoW method (Wikipedia)](https://en.wikipedia.org/wiki/MoSCoW_method) — the four categories, the history in DSDM and the criticisms.
- [Software Engineering at Google (free book)](https://abseil.io/resources/swe-book) — how large teams think about requirements, design documents and the cost of change.

**Next:** [Project management essentials — scope, schedule, risk, people and reporting](05_project_management_essentials.md).
