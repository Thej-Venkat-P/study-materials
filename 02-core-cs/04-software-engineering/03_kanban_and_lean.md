# Kanban and lean — limiting work in progress and managing flow

**02 · Core CS › Software engineering · Lesson 03** · ~70 min · Level: Core · Prerequisites: [lesson 02 — Agile and Scrum](02_agile_and_scrum.md) · updated: 2026-11-20

> **Companion lab:** [`03_kanban_and_lean_lab.ipynb`](03_kanban_and_lean_lab.ipynb) — simulate a small board with and without a WIP limit, compute cycle time, throughput and WIP, check Little's law and draw the cumulative flow diagram. The cumulative-flow plot is in that lab.

## What you'll learn

- Explain **lean thinking** and name the kinds of **waste** that appear in software work.
- Describe **Kanban** as defined by *The Kanban Guide* (May 2025 edition): its three practices and four flow metrics.
- Set up a **Kanban board** with columns, **WIP limits** and **pull** rules, and explain why limits shorten delivery times.
- Define and compute **WIP, cycle time, lead time, throughput and work item age**, and state **Little's law**.
- Read a **cumulative flow diagram (CFD)** and spot bottlenecks.
- Compare **Scrum and Kanban**, and describe **Scrumban**; respond to situations such as a growing board, expedite requests and a stuck review column.

## Big picture

Scrum ([lesson 02](02_agile_and_scrum.md)) organises work by **time**: fixed sprints. **Kanban** organises work by **flow**: items move continuously through a process, and the team controls how many are in the process **at once**. The Kanban Guide's own one-line definition: "Kanban is a strategy for optimizing the flow of value through a process."

An analogy: a motorway on-ramp with a **ramp meter**. Cars are let on one at a time, so the motorway keeps moving. With no meter, too many cars enter, traffic slows to a crawl, and everyone arrives later, including the people who entered earlier. The "cars on the road" are **work in progress (WIP)**; the "time to travel" is **cycle time**; the "cars per minute" is **throughput**. Limiting cars on the road does not reduce how many cars get through; it makes each trip shorter.

| | Scrum | Kanban |
|---|---|---|
| Rhythm | Fixed-length sprints | Continuous flow, no required cadence |
| Main control | Commit to a sprint scope | Limit work in progress |
| Roles | Product Owner, Developers, Scrum Master | None prescribed |
| When change comes in | At the next Planning (usually) | Any time, as capacity frees up |
| Main measures | Velocity, burndown (team tools) | Cycle time, throughput, WIP, work item age |

## 1. Lean thinking and waste

**Lean** comes from manufacturing, above all the Toyota Production System: **deliver value to the customer by removing waste** and improving the flow of work. The Japanese word *muda* means waste: any activity that consumes effort or time but adds no value for the customer. Kanban itself (a Japanese word that means a signboard or card) began as the card that told a Toyota station to **make more only when the next station needs it**: a **pull** signal instead of a push from a plan.

Mary and Tom Poppendieck adapted the lean ideas for software in the 2000s. A common translation of manufacturing waste into software waste:

| Waste | In software it looks like |
|---|---|
| Partially done work | Branches never merged, features coded but untested or undeployed (stock that earns nothing) |
| Extra features | Functionality nobody asked for, which still has to be tested and maintained |
| Relearning | Rediscovering what the team already learned once, due to lost knowledge |
| Handoffs | Specs thrown over a wall from analyst to developer to tester, losing context at each step |
| Delays | Waiting for review, approval, an environment or another team |
| Task switching | One person juggling five items; each switch costs concentration |
| Defects | Bugs that cost more the later they are found ([lesson 01](01_sdlc_models.md)) |

The deepest lean idea for software: **work waiting in the system is a cost, not an asset**. A half-built feature earns nothing, hides risk, and gets stale. So prefer **finishing** over **starting**.

## 2. Kanban as the Kanban Guide defines it

*The Kanban Guide* is a short, freely available guide published by the Kanban community, hosted at [kanbanguides.org](https://kanbanguides.org/english/). **Its current edition is May 2025 (v2025.5)**; an earlier 2020 edition exists, so check the edition when quoting. The guide names three **practices** that, together, are "collectively called a Kanban system":

1. **Defining and Visualizing the Workflow**: the team agrees how work flows from **started to finished**, writes that shared understanding down (the guide calls it the *Definition of Workflow*) and makes the work items and their states visible (on a board).
2. **Actively Managing Items in a Workflow**: the team explicitly controls the number of work items in the workflow, from started to finished (WIP control), and watches how long items have been in progress (work item age).
3. **Improving the Workflow**: the team regularly inspects the flow metrics and the board, and changes the way it works to improve flow and forecast reliably.

The guide also defines four **flow metrics** in precise words (quoted):

| Metric | The Kanban Guide's definition |
|---|---|
| **WIP** | "The number of work items started but not finished." |
| **Cycle Time** | "The elapsed time between when a work item started and when a work item finished." |
| **Throughput** | "The number of work items finished per unit of time." |
| **Work Item Age** | "The elapsed time between when a work item started and the current date." |

Two practical notes. First, **"started" and "finished" are your team's definition**, and they should be written down: does "started" mean "someone picked it up" or "it was approved"? Second, the guide uses a **Service Level Expectation (SLE)**: "a forecast of how long it should take a work item to flow from started to finished", expressed as a time and a probability ("85% of items finish in 8 days or less"). An SLE is built from your own cycle-time history, not from guesses.

A related, commonly used term is **lead time**: the time from a **request** (the customer asks) to **delivery**. It includes the waiting time **before** the work starts. The guide defines cycle time, not lead time, so say which one you mean.

```mermaid
flowchart LR
    R["Request arrives"] -->|"waiting in the backlog"| S["Work item started"]
    S -->|"being worked on or waiting"| F["Work item finished"]
    F --> D["Delivered to the customer"]
```

*Reading the diagram:* **lead time** is the whole span from request to delivery; **cycle time** is only the middle part between "started" and "finished"; **work item age** is how far along that middle part an unfinished item currently is.

## 3. The board, WIP limits and pull

A **Kanban board** shows the workflow as columns. Each work item is a card that moves right. A **WIP limit** caps how many cards may be in a column (or in the whole workflow) at once. When a column is full, nobody starts a new item there; the team helps move something forward instead. The **pull** rule: take new work only when you have capacity, **from the left**, never because someone pushes it onto you.

```mermaid
flowchart LR
    B["Backlog<br/>no limit"] --> T["To do<br/>limit 4"]
    T --> I["In progress<br/>limit 3"]
    I --> R["In review<br/>limit 2"]
    R --> D["Done"]
```

*Reading the diagram:* the numbers are WIP limits. If "In review" already holds two cards, a developer who finishes coding cannot move a third card in; they review someone else's card instead. That is the point: the limit turns a hidden pile-up into a **visible, shared problem** and forces the team to fix the **bottleneck** (the slowest step) rather than keep producing more work for it to wait on.

**Why does a WIP limit shorten delivery time?** Because of **Little's law**, a result from queueing theory that holds for any stable system:

**average WIP = average throughput × average cycle time**, or equivalently **cycle time = WIP / throughput**.

If a team finishes 3 items a week and typically has 12 in progress, the average cycle time is 12 / 3 = 4 weeks. Halve the WIP to 6 and, at the same throughput, the average cycle time is 2 weeks. The lab simulates this: the same team and demand with a WIP limit of 12 had an average cycle time of about 15.6 days, but with a limit of 3 it was about 4.6 days, for almost the same throughput. The reason is that when ten items are in progress, each gets a tenth of the team's attention, so **every** item takes ten times as long, and the first ones finish no sooner.

Little's law needs a **stable** system (roughly, items leave at the rate they arrive over a long time) and uses **averages**, so it is a planning insight, not a precise promise for one item.

**How to choose a limit.** There is no formula. A common starting point is around the team size or a bit below ("stop starting, start finishing"), then adjust: if people are often idle because they cannot start anything, the limit is too low; if cards pile up and cycle time rises, it is too high. The Kanban Guide says only that the team must **explicitly control** the number of items between started and finished; the exact number is yours.

## 4. Metrics and how to use them

| Metric | How to compute from card dates | What it tells you | Typical use |
|---|---|---|---|
| WIP | Count cards between "started" and "finished" | How much is in flight | Compare against the limit |
| Cycle time | `finished - started` per card | How long items take once started | Build the SLE (an 85th percentile) |
| Throughput | Cards finished per week | The team's rate of delivery | Forecasting how many items fit in a period |
| Work item age | `today - started` for unfinished cards | Which items are at risk now | Daily check: "what is oldest?" |

Because cycle times are usually **skewed** (most items are quick, a few take very long), averages mislead. Use **percentiles**: "85% of items finish within 8 days" is a better promise than "the average is 4.6 days". For forecasting a batch, Kanban teams use **throughput**: "we finish about 3 to 5 items per week, so 20 items need 4 to 7 weeks" (a range, from the history, as with velocity in [lesson 02](02_agile_and_scrum.md)). Work item age is the early warning: an item whose age is already past your 85th percentile is probably in trouble, so talk about it **today**, not at the end.

*As of November 2026:* these flow metrics are supported by most work-tracking tools in some form, but their names and exact definitions vary between tools. Check how your tool computes "cycle time" (some measure from "created", which is lead time) before reading a chart.

## 5. The cumulative flow diagram

A **cumulative flow diagram (CFD)** plots, for each day, the **cumulative** number of items that have reached each state: requested, started, finished. The coloured bands between the lines are the items in each state.

How to read one (the lab draws two):

- The **vertical** distance between the "started" and "finished" lines on a day is the **WIP** that day.
- The **horizontal** distance between where an item entered "started" and where it appears in "finished" is roughly its **cycle time**.
- The **slope of the "finished" line** is the **throughput**.
- Parallel, evenly spaced bands mean **steady flow**. A band that **widens** over time means items are entering that state faster than leaving it, so a **bottleneck** is forming there. A flat "finished" line means nothing is being finished (a blockage).

The first lab plot shows the surprising picture: a board without a tight limit has a wide in-progress band, yet delivers items no faster than a board with a limit.

## 6. Kanban in real life: situations and responses

**The board has 40 cards "in progress" and nothing finishes.** Count the cards per person; if it is more than one or two, set a WIP limit to a number the team accepts, start finishing from the right (oldest first), and stop pulling new work until the count is under the limit. Show the CFD: a fat band is easier to discuss than a feeling.

**The "In review" column keeps hitting its limit.** That is the bottleneck showing itself. Options in order: make reviews part of everyone's daily routine (review before starting your own work), make items smaller so reviews are quick, pair on the code to remove the review wait, and only then add reviewers. Adding more developers who all feed the same review queue makes it worse.

**An urgent "expedite" request arrives.** Many teams allow **one** expedite lane with its own limit (usually 1) and a clear rule ("production is down or legal deadline"). The expedited item is worked **now**, and the cost is visible: other items age. If everything is urgent, the lane is a sign that priorities are not being managed.

**A stakeholder asks "when will my item be done?"** Do not guess. Use the SLE: "items like this usually finish in 8 days or less in 85% of cases; yours started 3 days ago". For an item not yet started, add the expected wait in the queue (queue length divided by throughput).

**The team's cycle time doubled this month.** Check whether WIP increased (Little's law), whether throughput fell (a person left, a dependency appeared) or whether items got bigger. Look at the CFD and the oldest items by age before blaming individuals.

## 7. Scrum and Kanban together: Scrumban

**Scrumban** is a hybrid name for a team that keeps some Scrum parts (a regular planning and retrospective, perhaps sprints) and adds Kanban practices (a WIP-limited board, flow metrics, pull). Teams use it for support or maintenance work, where requests arrive unpredictably and a sprint commitment is awkward, or to improve an existing Scrum team by limiting WIP **inside** the sprint. There is no single official Scrumban definition; describe what **your** team actually does. (Scrum.org publishes a separate short [Kanban Guide for Scrum Teams](https://www.scrum.org/resources/kanban-guide-scrum-teams), describing how to add flow metrics and WIP control to Scrum. Read it if your team uses Scrum.)

| Choose... | When |
|---|---|
| Scrum | Product development with a team that benefits from a regular rhythm and a clear sprint goal |
| Kanban | Work arrives continuously and unpredictably (support, operations, maintenance, a platform team), or you want to improve an existing process without changing roles |
| Scrumban | You want a rhythm for planning and review, plus WIP limits and flow metrics |

## Visualize it

The picture to carry away: **the same people, the same capacity, different amounts of WIP**.

```mermaid
flowchart TD
    A["Too much WIP"] --> B["Everyone multitasks"]
    B --> C["Each item gets less attention"]
    C --> D["Cycle time grows, work ages"]
    D --> E["Feedback arrives late, more rework"]
    E --> F["Pressure to start more work"]
    F --> A
    G["WIP limit"] -->|"breaks the loop"| B
```

*Reading the diagram:* high WIP is a **vicious circle**: because things are slow, people start more things to look busy, which slows everything further. The WIP limit is the **circuit breaker**. In the lab you can see the effect in numbers: roughly three times shorter cycle times at the same throughput.

## Common mistakes

- **Using a board without WIP limits.** It becomes a to-do list with columns. The limit is the thing that makes it Kanban.
- **Setting the limit and then ignoring it.** Exceptions "just this once" make the limit meaningless. Agree a rule: when over the limit, stop starting and help finish.
- **Measuring only averages.** Cycle times are skewed, so the average hides the long tail. Quote percentiles and watch work item age.
- **Confusing lead time and cycle time.** One includes the wait in the queue, the other starts when work starts. Name which one you report.
- **Reading a CFD without checking the data.** Items that bounce between states, or cards moved in bulk on Friday, distort the chart. Keep the board updated as work moves.
- **Adding a column per step in the process.** Eight columns of 1-card limits create queues and handoffs. Keep a handful of columns that reflect real wait states.
- **Using throughput as a target per person.** It encourages splitting items into trivial pieces or rushing quality. Use it to forecast, not to evaluate.
- **Treating Kanban as "Scrum without the meetings".** It still needs regular reviews of the flow and policy changes (the guide's third practice).

## Interview corner

**Q1. What is Kanban, and what are its core practices?**

<details><summary>Answer</summary>

The Kanban Guide (May 2025) describes Kanban as a strategy for optimizing the flow of value through a process. It names three practices: defining and visualizing the workflow, actively managing items in a workflow (including controlling WIP) and improving the workflow. Teams track flow metrics (WIP, cycle time, throughput, work item age) to see how they are doing.
</details>

**Q2. Why do WIP limits help? Does limiting WIP not slow the team down?**

<details><summary>Answer</summary>

It does not reduce throughput, which is capped by capacity, but it shortens cycle time. By Little's law, cycle time = WIP divided by throughput, so for a fixed throughput, less WIP means a shorter cycle time. It also exposes bottlenecks (a full column), reduces task switching, and moves the team's attention from starting work to finishing it. If people are idle because of the limit, that points to a bottleneck to be fixed, or to a limit set too low.
</details>

**Q3. What is the difference between lead time and cycle time?**

<details><summary>Answer</summary>

Lead time runs from the customer's request to delivery, so it includes the waiting time in the backlog. Cycle time, as the Kanban Guide defines it, is the elapsed time from when a work item started to when it finished. Work item age is the same measure for an item that has started but not finished. Name which one you mean, because tools differ.
</details>

**Q4. State Little's law and use it in an example.**

<details><summary>Answer</summary>

Average WIP = average throughput x average cycle time, in a stable system. Example: 15 items in progress and 5 finished per week gives an average cycle time of 3 weeks; cutting WIP to 5 at the same throughput gives 1 week. It is an average relationship, not a guarantee for each item.
</details>

**Q5. How do you read a cumulative flow diagram?**

<details><summary>Answer</summary>

Bands are states, stacked cumulatively over time. The vertical gap between "started" and "finished" is WIP, the horizontal gap is approximately cycle time, and the slope of "finished" is throughput. Parallel bands mean smooth flow; a widening band signals a bottleneck feeding into that state; a flat "finished" line means delivery has stopped.
</details>

**Q6. How do Scrum and Kanban differ, and when would you use each?**

<details><summary>Answer</summary>

Scrum uses fixed-length sprints, prescribed accountabilities and events, and a sprint commitment. Kanban has no prescribed cadence or roles; it limits WIP and manages flow continuously. Scrum suits product development with a stable team that benefits from a rhythm. Kanban suits continuous, unpredictable work such as support or operations, or improving an existing process. Hybrids (Scrumban) exist; what matters is the team's real policies.
</details>

**Q7. Your manager wants to know when 30 items will be finished. How do you forecast?**

<details><summary>Answer</summary>

From history, not intuition. Take the weekly throughput of the last 10 to 12 weeks, for example 3 to 6 items per week. At the typical rate of 4, 30 items need about 7 to 8 weeks; at the low and high rates, about 5 to 10 weeks. Give the range, state that the scope may change, and re-forecast as the board evolves. A refinement (Monte Carlo simulation over the throughput history) produces probabilities, but the range is already far more honest than one date.
</details>

## Exercises

Thinking and calculation exercises with model answers. The lab has runnable versions of the metric calculations.

### Exercise 1 — Little's law (easy)

A team has 18 items in progress on average and finishes 6 per week. (a) Average cycle time? (b) They cut WIP to 9 with the same throughput. New cycle time?

<details><summary>Solution</summary>

(a) 18 / 6 = **3 weeks**. (b) 9 / 6 = **1.5 weeks**. Same output, half the wait.
</details>

### Exercise 2 — lead time or cycle time? (easy)

A request is logged on 1 March, waits in the backlog, is started on 10 March, finished on 14 March, and goes live on 16 March. Compute lead time, cycle time (started to finished) and say what the 10 March work item age was on 12 March.

<details><summary>Solution</summary>

Lead time (request to delivery): 1 to 16 March = **15 days**. Cycle time (start to finish): 10 to 14 March = **4 days**. Work item age on 12 March: 12 - 10 = **2 days** (it is still in progress). Note that most of the lead time (9 days) was waiting in the backlog, before work started.
</details>

### Exercise 3 — set a WIP limit (medium)

A team of five has a board with the columns To do, Dev, Test, Done. Currently 14 cards are in Dev and 9 in Test; people say they are "busy all day" but little ships. Propose WIP limits and the rules you would agree with the team.

<details><summary>Solution</summary>

A reasonable start: **Dev limit 4, Test limit 3** (about one item per person overall, with a little slack, a "just below team size" rule). Rules: when a column is at its limit, do not start; help move a card forward (review, test, unblock); pull from the right-most column that has capacity; the oldest item first; a card blocked for more than a day is discussed at the daily meeting. Review the limits after two weeks against cycle time and the amount of idle time. It is a hypothesis; the goal is to see flow improve, not to find the perfect number.
</details>

### Exercise 4 — read the CFD (medium)

Describe in words what these CFD features mean: (a) the gap between "started" and "finished" doubles over a month; (b) the "finished" line is flat for a week; (c) all bands are parallel and rising at a steady slope.

<details><summary>Solution</summary>

(a) WIP doubled; by Little's law cycle time will rise unless throughput also doubled. Likely too many items started. (b) Nothing finished that week: a blockage (an environment, a release freeze, everyone reviewing nothing). (c) Smooth flow: arrival, start and finish rates match, so cycle time and WIP are stable. That is the target shape.
</details>

### Exercise 5 — forecast a batch (hard)

Weekly throughput over the last eight weeks: 4, 6, 3, 5, 5, 2, 6, 4. A client wants 30 items. (a) Mean weekly throughput? (b) Weeks needed at the mean, best and worst week? (c) Which would you tell the client?

<details><summary>Solution</summary>

(a) (4+6+3+5+5+2+6+4) / 8 = 35 / 8 = **4.4**. (b) At the mean: 30 / 4.4 = 6.9, so **7 weeks**; best week (6): **5 weeks**; worst week (2): **15 weeks**. The single worst week is an outlier. (c) Give a range with a likelihood, for example: "most likely 6 to 8 weeks; 5 if things go very well; we will confirm after each week." A common refinement is to sample weeks randomly from the history (a simulation) and report the 85th percentile. Always state assumptions: scope stays at 30, the team stays the same, no big dependency appears.
</details>

### Exercise 6 — the review bottleneck (hard)

The CFD shows the "In review" band widening for six weeks while "Done" grows slowly. Two proposals: (A) hire two more developers, (B) set a review WIP limit and a rule that reviews come before new work. Evaluate both with Little's law and recommend.

<details><summary>Solution</summary>

The system's throughput is capped by the slowest step: review. (A) More developers feed more items into the same review queue, so the review band widens even faster, and cycle time rises (WIP up, throughput unchanged). (B) A limit on review, with reviews first, converts developer capacity into review capacity, raising throughput of the bottleneck and keeping WIP low, which shortens cycle time. Recommend B, measure review time and cycle time for a month, and then look at root causes (large changes, few qualified reviewers, slow tooling). Hiring helps only after the bottleneck is no longer review.
</details>

## Recap

- Lean: deliver value by removing waste and improving flow; work waiting in the system is a cost.
- The Kanban Guide (May 2025 edition) names three practices: defining and visualizing the workflow, actively managing items in a workflow, and improving the workflow.
- Four flow metrics: WIP, cycle time, throughput, work item age. Lead time (request to delivery) is a common companion term.
- Little's law: average WIP = throughput x average cycle time. With capacity fixed, **less WIP means shorter cycle time**.
- A WIP limit does not create capacity; it exposes bottlenecks and moves attention to finishing.
- On a CFD, vertical gap is WIP, horizontal gap is about cycle time, slope is throughput, a widening band is a bottleneck.
- Forecast with percentiles and ranges from your own history. Scrum, Kanban and Scrumban are choices of rhythm and policy, not rivals.

## Go deeper

- [The Kanban Guide (May 2025)](https://kanbanguides.org/english/) — the short primary source quoted in this lesson: the three practices and four flow metrics.
- [Atlassian Agile Coach: Kanban](https://www.atlassian.com/agile/kanban) — boards, WIP limits and flow charts explained for teams.
- [Little's law (Wikipedia)](https://en.wikipedia.org/wiki/Little%27s_law) — the statement, the conditions, and the idea that it holds for any stable queue.
- [Kanban (development) (Wikipedia)](https://en.wikipedia.org/wiki/Kanban_%28development%29) — how the Toyota card system was adapted to software, with the history of the method.
- [Software Engineering at Google (free book)](https://abseil.io/resources/swe-book) — how large teams manage work and delivery in practice.
- [Toyota Production System (Wikipedia)](https://en.wikipedia.org/wiki/Toyota_Production_System) — the origin of kanban cards, just-in-time and the idea of waste (muda).

**Next:** [lesson 04 — Requirements and estimation](04_requirements_and_estimation.md).
