# SDLC models — waterfall, V-model, iterative, spiral and agile, and when each fits

**02 · Core CS › Software engineering · Lesson 01** · ~60 min · Level: Core · Prerequisites: none (a little experience of writing code helps) · updated: 2026-11-20

## What you'll learn

- Name the **phases of the software development life cycle (SDLC)** and say what each one produces.
- Describe **waterfall**, the **V-model**, **iterative and incremental** development, the **spiral model** and **agile** in your own words, with their strengths and weaknesses.
- Explain why the cost of **changing your mind** is the key variable that separates these models.
- Choose a model for a given project using a small set of questions (how stable are the requirements? how costly is a mistake? how fast can users give feedback?).
- Explain how **hybrid** approaches and **DevOps** relate to these models.
- Answer interview questions such as "Waterfall or agile, and why?" with a situation-based argument instead of a slogan.

## Big picture

Building software is not only typing code. Somebody has to decide **what** to build, **how** to structure it, **build** it, **check** that it works and is what people wanted, **release** it and then **keep it running**. The **software development life cycle (SDLC)** is just the name for that whole journey. An **SDLC model** (also called a process model or methodology) is a recipe for how to order and repeat those activities.

An everyday analogy: building a house versus cooking a meal for guests.

- **Building a house** from architectural drawings: you cannot move the foundation after the walls are up, so you plan everything carefully before you start. That is the spirit of **waterfall** and the **V-model**.
- **Cooking for guests you have not met**: you cook a small starter, watch their faces, adjust the seasoning, then cook the next course. That is the spirit of **iterative** and **agile** development.
- **Opening a restaurant in a new city** with an unknown market: you list the biggest risks (will people come? is the kitchen too small?) and test those first. That is the spirit of the **spiral model**.

No model is "the best". Each is a bet about what is most expensive for **this** project: getting the plan wrong, or getting the plan late.

| Model | Core idea | Feedback from users arrives | Typical home |
|---|---|---|---|
| Waterfall | Finish each phase completely, then move on | At the end | Fixed-scope contracts, hardware-adjacent work |
| V-model | Waterfall, plus a matching test level for every design level | At the end, but tests are planned early | Safety-critical and regulated systems |
| Iterative / incremental | Build in slices; each pass refines or adds | After each slice | Most business software |
| Spiral | Repeat cycles, each driven by **risk analysis** | Each loop | Large, risky, expensive projects |
| Agile | Short cycles, working software, change welcome | Every one to four weeks | Products with evolving needs |

All five appear in interviews. As you read, keep one question in mind: **how expensive is it to discover a mistake late?**

## 1. The phases every model shares

Whatever the model, the same activities exist. They differ in **order, size and repetition**.

| Phase | Question it answers | Typical output |
|---|---|---|
| Requirements | What problem are we solving, for whom? | Requirements document, user stories ([lesson 04](04_requirements_and_estimation.md)) |
| Design | How will the system be structured? | Architecture and design documents, interface definitions |
| Implementation | Write the code | Source code, reviewed and merged |
| Verification (testing) | Does it work, and is it what was asked for? | Test results, defect reports |
| Deployment (release) | Get it into users' hands | A running release |
| Maintenance (operations) | Keep it working and evolving | Fixes, upgrades, monitoring |

Two words used all the time and easily confused: **verification** asks "did we build the product **right**?" (does the code match the specification?) and **validation** asks "did we build the **right** product?" (does it solve the user's real problem?). A system can pass verification and fail validation: it does exactly what the document says, and the document was wrong.

**Why the models differ.** There is a well-known observation, popularised by Barry Boehm's work from the 1970s and 1980s, that a defect becomes **more expensive the later it is found**: a wrong requirement discovered during design costs a conversation; discovered after release it costs code, tests, a migration, documentation and customer trust. The exact multipliers vary by study and context (and are debated), so do not quote a number such as "100 times" as a law. Plan-heavy models try to **find mistakes early by thinking harder**. Agile models try to **make mistakes cheap by shortening the loop**. Both attack the same cost.

## 2. Waterfall

**Waterfall** runs the phases in a strict sequence. Each phase ends with a sign-off, and work flows "downhill" to the next.

```mermaid
flowchart TD
    A["Requirements"] --> B["Design"]
    B --> C["Implementation"]
    C --> D["Verification"]
    D --> E["Deployment"]
    E --> F["Maintenance"]
```

*Reading the diagram:* time runs downward. Nothing in the picture goes back up, which is exactly the point and exactly the problem: if testing reveals that a requirement was misunderstood, the process has no built-in way to return to it cheaply.

A historical note worth knowing for interviews: the name is usually traced to a 1970 paper by Winston Royce, but Royce presented the simple sequence as a **risky** approach and went on to propose adding feedback between phases. The strict "no going back" version became popular in spite of the paper, not because of it. If an interviewer says "waterfall was invented as a recommendation", you can politely add that nuance.

**Strengths**

- Easy to explain, plan and manage. A fixed scope, price and date can be written into a contract.
- Heavy on documentation, so knowledge survives staff changes.
- Clear milestones for people who need to see progress (auditors, customers who pay per phase).

**Weaknesses**

- Working software appears **late**, so users first see it when changes are most expensive.
- It assumes requirements are complete and stable up front, which is rarely true for products that people have not used yet.
- Testing is squeezed at the end, when time is gone.

**Fits when:** requirements are well understood and stable (a regulation, a port of an existing system), the technology is familiar, and the cost of change later is truly high (hardware, embedded, construction-like projects).

## 3. The V-model

The **V-model** is waterfall bent into a V. The left arm descends through the specification and design levels; the right arm ascends through the test levels; each design level has a **matching test level** whose test plan is written at the same time as the design.

```mermaid
flowchart LR
    R["Requirements"] --> S["System design"]
    S --> D["Detailed design"]
    D --> C["Coding"]
    C --> U["Unit testing"]
    U --> I["Integration testing"]
    I --> ST["System testing"]
    ST --> AT["Acceptance testing"]
    R -.->|"tests derived from"| AT
    S -.->|"tests derived from"| ST
    D -.->|"tests derived from"| I
    C -.->|"tests derived from"| U
```

*Reading the diagram:* the solid arrows are the order of work. The dotted arrows are the V-model's contribution: acceptance tests are designed from the requirements, system tests from the system design, integration tests from the detailed design, and unit tests from the code-level design. You write each test plan **early**, which also exposes ambiguous requirements ("how would I test this sentence?") before coding starts.

**Strengths:** testing is planned from day one; traceability (every requirement maps to at least one test) is natural. This is why it is common where **auditors** demand evidence, for example in medical devices, automotive and aerospace software (industry standards such as ISO 26262 for road vehicles or DO-178C for airborne software ask for requirement-to-test traceability; the V-model is a convenient way to organise it).

**Weaknesses:** it inherits waterfall's rigidity. Changing requirements late means re-doing both arms of the V.

## 4. Iterative and incremental development

Two words that are often used together but mean different things:

- **Incremental:** build the product **in slices**. Each increment is a working, usable piece, and the product grows slice by slice (first login, then search, then payments).
- **Iterative:** build a **rough version of the whole thing first**, then improve it in repeated passes (a crude search, then a better search, then a fast search).

Real projects do both. The shared idea is to **replace one long cycle with many short ones** so users can react to something real.

```mermaid
flowchart LR
    A["Plan the slice"] --> B["Design and build"]
    B --> C["Test"]
    C --> D["Release to users or review"]
    D --> E["Learn and adjust the plan"]
    E --> A
```

*Reading the diagram:* the loop is the thing. Unlike waterfall, the output of "learn" feeds the next "plan". Each trip round the loop delivers some value and some information.

**Strengths:** early feedback, working software sooner, risk spread across slices, partial delivery is possible if money or time runs out.

**Weaknesses:** harder to give a fixed price and date for the whole; architecture must be considered early or the early slices become a pile of patches ("architecture erosion"); more coordination of releases.

**Fits when:** requirements are partly known and will be refined by use, and you can deliver and get feedback in slices. It is the common ground under almost all modern approaches, including agile.

## 5. The spiral model

Barry Boehm proposed the **spiral model** in the mid-1980s. It is **risk-driven**: it does not mandate an order of phases, it mandates a **risk analysis** at the start of every loop, and the result of that analysis decides what to do next (build a prototype? write a specification? buy a component?).

Each loop of the spiral passes through four kinds of activity:

1. **Determine objectives**, alternatives and constraints for this loop.
2. **Identify and resolve risks** (prototype, simulate, benchmark, survey users).
3. **Develop and verify** the product for this loop (a prototype in early loops, the real system later).
4. **Plan the next loop** and review with stakeholders.

```mermaid
flowchart TD
    A["1. Objectives and constraints"] --> B["2. Risk analysis and prototype"]
    B --> C["3. Develop and verify"]
    C --> D["4. Review and plan next loop"]
    D -->|"risks still high"| A
    D -->|"risks acceptable"| E["Release or final build"]
```

*Reading the diagram:* a circle drawn flat. Early loops are cheap and small (a paper prototype); later loops get bigger and closer to the real thing as risks are retired. The exit condition is "the remaining risk is acceptable".

**Strengths:** spends money to reduce the biggest uncertainty first; good for large, novel, expensive or safety-sensitive work where "we do not know if this is even feasible" is the real danger.

**Weaknesses:** needs people who can do honest risk analysis; the process itself is heavy and hard to explain to a small team; with a fixed contract it can be hard to say when it will end.

**A modern echo:** a **proof of concept (PoC)** or a **spike** (a short, throw-away experiment to answer one technical question) is spiral thinking inside an agile team. "We do not know whether the vendor API can handle 500 requests per second; let us spend two days finding out before we commit the whole plan."

## 6. Agile

**Agile** is not one process; it is a set of values written down by seventeen practitioners in 2001 in the *Manifesto for Agile Software Development*. The manifesto's four value statements are:

- **Individuals and interactions** over processes and tools
- **Working software** over comprehensive documentation
- **Customer collaboration** over contract negotiation
- **Responding to change** over following a plan

It adds: "while there is value in the items on the right, we value the items on the left more". Read that last clause: agile does **not** say "no documentation, no plan". It says "when they conflict, prefer the left".

Agile builds on iterative-incremental development with short cycles (days to a few weeks), a working product at the end of every cycle, and constant reordering of the to-do list based on what has been learned. The frameworks you will meet next are Scrum and Kanban (lessons 02 and 03), and Extreme Programming (XP, which contributed practices such as pair programming and test-first development, covered in the testing lesson).

**Strengths:** quick feedback, high tolerance for change, closer collaboration with users, visible progress.

**Weaknesses and typical failures:** no fixed scope, price and date at the same time (contracts need care); "agile" used as an excuse for no planning or no documentation; teams that adopt the **ceremonies** (meetings) without the **habits** (small slices, real feedback); a product owner who is never available.

**Fits when:** requirements are uncertain or likely to change, users can be reached, the cost of releasing is low, and the team is stable and can self-organise. Most web and mobile products, internal tools and data products qualify.

## 7. A decision guide, and the hybrids that real companies use

Instead of asking "which model is best?", ask these questions:

| Question | Leans plan-driven (waterfall, V) | Leans adaptive (iterative, agile) |
|---|---|---|
| How stable are the requirements? | Fixed by contract or regulation | Evolving, learned from users |
| How costly is a defect in production? | Lives, money or compliance at stake | Fixable by a quick patch |
| Can users give feedback often? | No, or only at the end | Yes, every few weeks |
| How well known is the technology? | Familiar, proven | New, risky (consider spiral-style spikes) |
| Is the contract fixed price, fixed scope? | Yes | Time-and-materials or product-based |
| Team size and spread | Many teams, formal handoffs | A few co-operating teams |

Most organisations end up with a **hybrid**. A hospital-device maker might use V-model **deliverables** (requirements traceability and audits) but develop each module in **two-week sprints**. A bank might do an annual funding plan (plan-driven) and let teams deliver in agile increments. Large-scale frameworks (for example SAFe or LeSS) exist to coordinate many agile teams; in an interview you only need to know they exist and why (aligning dependencies across teams), not the details.

**DevOps** is not another phase model; it widens the loop to include deployment and operations. If development is a loop that ends with "release", DevOps adds automated build, test and deploy pipelines and feedback from running production back into planning. [Lesson 09](09_ci_cd_and_devops.md) of this track covers CI/CD and the DORA metrics.

*As of November 2026:* in surveys of practitioners, agile approaches (Scrum and Kanban in particular) are the most commonly reported way of working, though the exact share varies by survey and respondent group. Treat any single percentage you see quoted with suspicion unless you can read the survey itself.

## Visualize it

The classic picture of the **cost of change** shows why the models exist. The diagram below is a teaching sketch of the two loop shapes.

```mermaid
flowchart LR
    subgraph P["Plan-driven: one big loop"]
        direction LR
        P1["Requirements"] --> P2["Design"] --> P3["Build"] --> P4["Test"] --> P5["First user feedback"]
    end
    subgraph A["Adaptive: many small loops"]
        direction LR
        A1["Slice 1<br/>build and release"] --> A2["Feedback 1"] --> A3["Slice 2<br/>build and release"] --> A4["Feedback 2"] --> A5["Slice 3<br/>build and release"]
    end
```

*Reading the diagram:* in the top row the first contact with real users happens after every phase; any wrong assumption made in "Requirements" is discovered at the far right, after the money is spent. In the bottom row feedback arrives after every slice, so a wrong assumption costs one slice. The price of the bottom row is more frequent coordination and a plan that is deliberately only **partly** fixed. Plan-driven models counter the top row's problem by investing more in requirements and review; adaptive models by shrinking the loop.

## Common mistakes

- **"Agile means no planning or documentation."** It appears in the manifesto's last clause, which says the right-hand items still have value. Agile teams plan continuously and in smaller pieces, and document what is worth keeping.
- **"Waterfall is always wrong."** It is a good fit when requirements are fixed and change is expensive. Choosing it for a regulated device or a fixed-scope migration is sensible; choosing it for an unknown consumer product is the mistake.
- **Calling a team agile because it has a daily meeting.** Meetings are the visible ritual; the substance is short feedback loops and working software. If nothing reaches users for six months, the daily stand-up does not make it agile.
- **Confusing iterative with incremental.** Incremental adds pieces; iterative refines the whole. Say which one you mean (a typical team does both).
- **Treating the V-model as testing at the end.** The point of the V is that test plans are written **early**, against each design level.
- **Quoting "a late defect costs 100 times more" as a fact.** The exact multiplier is contested; the safe claim is that cost generally rises with time-to-discovery and that it depends on the context.
- **Forcing one model on every project in the company.** A firmware release and a marketing website have different change costs. Pick per project, and hybridise where needed.
- **Skipping the retrospective on the process itself.** Every model is a hypothesis about your project. If it does not fit, adjust it and say why.

## Interview corner

**Q1. What is the SDLC, and what are its phases?**

<details><summary>Answer</summary>

The software development life cycle is the set of activities that take software from idea to retirement: requirements, design, implementation, verification, deployment and maintenance. Models differ in how they order and repeat those phases. I would add that verification asks "did we build it right?" and validation asks "did we build the right thing?".
</details>

**Q2. Compare waterfall and agile. When would you pick each?**

<details><summary>Answer</summary>

Waterfall runs phases in sequence with sign-offs; it is predictable and well documented, but users see working software late and change is costly. Agile uses short cycles, delivers working software every one to four weeks and reorders work as it learns; it copes with change but is harder to fix in scope, price and date together. I would choose waterfall (or a V-model) when requirements are stable and a mistake in production is very costly or regulated, and agile when requirements are uncertain and feedback is cheap. Often the answer is a hybrid: plan-driven at the portfolio and compliance level, agile inside the teams.
</details>

**Q3. What is the V-model, and what does it add to waterfall?**

<details><summary>Answer</summary>

It pairs each specification or design level with a test level: requirements with acceptance tests, system design with system tests, detailed design with integration tests, code with unit tests. The test plan for each pair is written early, so ambiguity surfaces before coding, and requirement-to-test traceability is built in. It is common in regulated, safety-critical domains. It is still sequential, so late requirement changes are expensive.
</details>

**Q4. What is the spiral model and what is special about it?**

<details><summary>Answer</summary>

It is a risk-driven model by Barry Boehm. Each loop starts by setting objectives, then identifies and resolves the biggest risks (with a prototype, a simulation or a benchmark), develops and verifies something, and plans the next loop. The risk analysis decides what happens next, so the money goes to the biggest uncertainty first. It suits large, novel, expensive projects. A spike or proof of concept in an agile sprint is the same idea at small scale.
</details>

**Q5. What is the difference between iterative and incremental development?**

<details><summary>Answer</summary>

Incremental means delivering the system in usable slices that add up (login, then search, then payments). Iterative means producing a rough version of the whole and refining it in repeated passes. Most real projects, and agile, combine both.
</details>

**Q6. Your project's requirements keep changing and the client insists on a fixed price and fixed date. What do you do?**

<details><summary>Answer</summary>

A change-heavy project with a fixed price and fixed scope is a conflict, and I would name it openly. Options: (1) fix **time and budget** and let **scope** flex (agree a prioritised backlog with must-haves first and negotiate what falls out of the bottom); (2) split the contract into a small discovery phase followed by fixed-price increments; (3) add a formal change-control path with cost and schedule impact for each change request. I would show the client the trade-off with a small table of "what we can still add, and what moves out", and demonstrate working software early so the discussion is about real features.
</details>

**Q7. A team says it does "agile" but releases twice a year with six weeks of testing at the end. What is your assessment?**

<details><summary>Answer</summary>

It is probably "waterfall with agile vocabulary". Signs: no working release at the end of each sprint, a large stabilisation phase, feedback only after release. I would ask what stops them releasing smaller slices (manual testing? environments? dependencies between teams? fear of failures?) and attack the biggest blocker first, typically test automation, a definition of done that includes testing within the sprint, and smaller batches. The goal is not to be pure; it is to shrink the feedback loop.
</details>

## Exercises

These are thinking exercises; there is no code. Write your own answer first, then open the solution.

### Exercise 1 — pick a model (easy)

For each project, choose the best fit among waterfall, V-model, iterative/incremental, spiral and agile, with one sentence of reasoning: (a) firmware for an insulin pump, with a regulator who audits every requirement; (b) a new consumer mobile app whose features are still guesses; (c) rewriting a payroll module to a new law with a fixed effective date and exact rules; (d) a new satellite ground-control system using a technology nobody on the team has used.

<details><summary>Solution</summary>

(a) **V-model**: traceability between requirements and tests, early test planning, audit evidence. (b) **Agile** (iterative-incremental): the requirements will be learned from users, so release small and often. (c) **Waterfall** (or a light V): rules and date are fixed and well understood, so up-front analysis pays off. (d) **Spiral**: the main danger is technical feasibility, so run risk-driven loops with prototypes and benchmarks before committing.
</details>

### Exercise 2 — verification or validation? (easy)

Classify each as verification or validation: (a) a unit test confirms `tax(100)` returns 20 as the spec says; (b) a usability session shows customers never find the "export" button; (c) a code review checks the design document is followed; (d) the client tries the beta and says "this is not what we meant".

<details><summary>Solution</summary>

(a) Verification (matches the spec). (b) Validation (does it serve users?). (c) Verification. (d) Validation. A useful memory aid: verification checks the product against a **document**; validation checks it against the **need**.
</details>

### Exercise 3 — spot the problem (medium)

A team follows a strict waterfall for a new mobile banking feature. Requirements took three months, coding four, testing two. At user acceptance testing, customers reject the main screen flow. Describe what went wrong in terms of the cost of change, and give two changes (not "become agile" in general) that would reduce the risk next time.

<details><summary>Solution</summary>

The first real user feedback arrived after nine months, so a wrong assumption in requirements was found at the point where fixing it is most expensive. Changes: (1) show clickable prototypes or mockups to real customers during the requirements phase and again during design (cheap validation); (2) deliver the feature in slices (for example the main flow first) to a small beta group so feedback comes after weeks, not months. Also acceptable: add acceptance-test criteria to requirements, and a change-control budget.
</details>

### Exercise 4 — design a hybrid (medium)

A company builds medical imaging software. Regulators require documented requirements, risk analysis and traceable tests, but the product team wants to ship improvements every few weeks. Sketch a hybrid process in five bullets.

<details><summary>Solution</summary>

A reasonable answer: (1) maintain a controlled requirements and risk file (V-model deliverables) but update it per sprint through lightweight change records; (2) develop in two-week sprints with a definition of done that includes unit and integration tests and requirement links; (3) automate regression and traceability reports so evidence is produced as a by-product of the pipeline; (4) hold formal design and risk reviews at agreed milestones or when a change touches a safety-relevant component; (5) release to the regulated market in planned releases (the sprint output is "releasable"; the actual release is gated by verification and sign-off). Expect other reasonable variants; the key is evidence generated continuously instead of in a final documentation push.
</details>

### Exercise 5 — the spiral in an agile team (hard)

Your team must decide whether to adopt a new message broker for a service that will handle ten times today's traffic. Nobody has used it. Using spiral thinking, outline one risk-driven loop of at most one week. State the objective, the risks, the experiment and the decision rule.

<details><summary>Solution</summary>

**Objective:** decide whether the broker meets the throughput and operational needs. **Risks:** it cannot sustain ten times today's rate at acceptable latency; the team cannot operate it (monitoring, failover); client library maturity. **Experiment (a spike):** build a throw-away producer and consumer with realistic message sizes, load test to 10x the current rate, kill a node and watch recovery, read the operations documentation and note what would need to be learned. **Decision rule (agreed up front):** adopt if the 99th-percentile latency stays under the target at 10x, recovery after a node failure completes within the agreed time, and the operational gaps are covered by a plan; otherwise fall back to the incumbent or try the next candidate in another loop. Writing the decision rule **before** the experiment prevents rationalising the result afterwards.
</details>

## Recap

- The SDLC is requirements, design, implementation, verification, deployment and maintenance; models differ in ordering and repetition.
- Verification checks the product against the specification; validation checks it against the real need.
- Waterfall: sequential, predictable, late feedback. V-model: waterfall with a test level planned for each design level; suited to audited domains.
- Iterative and incremental development shortens the loop; the spiral model makes **risk** decide the next step.
- Agile is a set of values (the 2001 manifesto) that favours working software, collaboration and responding to change, while still valuing plans and documents.
- The deciding variable is the **cost of discovering a mistake late** and how quickly you can get real feedback.
- Hybrids are normal. Choose per project with questions, not slogans, and be able to say what you would change if the situation changed.

## Go deeper

- [Manifesto for Agile Software Development](https://agilemanifesto.org/) — the four values and the twelve principles, in the authors' own words; short enough to read in five minutes.
- [Martin Fowler — The New Methodology](https://martinfowler.com/articles/newMethodology.html) — a clear comparison of plan-driven and adaptive methods and why the latter emerged.
- [Software Engineering at Google (free book)](https://abseil.io/resources/swe-book) — how a large organisation actually runs the life cycle, with chapters on testing, deployment and change.
- [Atlassian Agile Coach](https://www.atlassian.com/agile) — practical, readable introductions to agile, Scrum and Kanban and how teams adapt them.
- [Wikipedia — Spiral model](https://en.wikipedia.org/wiki/Spiral_model) — the four quadrants of a loop, with the original references to Boehm's papers.
- [Wikipedia — V-model](https://en.wikipedia.org/wiki/V-model) — the test levels paired with each design level, and where it is used.
- [Wikipedia — Waterfall model](https://en.wikipedia.org/wiki/Waterfall_model) — the history of the name and Royce's 1970 paper.

**Next:** [lesson 02 — Agile and Scrum](02_agile_and_scrum.md).
