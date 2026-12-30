# Data science project lifecycle — from a vague question to a model that earns its keep

**02 · Core CS › Software engineering · Lesson 06** · ~75 min · Level: Core · Prerequisites: [lesson 01 — SDLC models](01_sdlc_models.md), lessons 02 to 05 of this track (agile, requirements, project management; plain text until you reach them) · updated: 2026-11-20

## What you'll learn

- Describe the phases of **CRISP-DM** and Microsoft's **Team Data Science Process (TDSP)**, and say what each phase produces.
- Turn a vague business wish into a **well-framed problem**: a decision, a prediction target, a metric, a baseline and a definition of "good enough".
- Separate **business metrics**, **model metrics** and **guardrail metrics**, and explain why a better model metric can still be a worse product.
- Explain why data science projects are **uncertain** in a way ordinary software is not, and manage that uncertainty with time-boxed experiments, baselines and go/no-go checkpoints.
- Describe what a clean **handoff to production** needs (reproducible code, a model artifact, a serving contract, monitoring) and name the most common reasons models never ship.
- **Communicate results** to non-technical people: lead with the decision, show uncertainty honestly, and state limits.

## Big picture

Ordinary software projects have an unknown *schedule* but a mostly known *answer*: you know what a login page must do. Data science projects have an unknown answer too. Nobody can tell you in week one whether the data contains enough signal to predict churn, whether the prediction will arrive early enough to act on, or whether acting on it will actually help. The project is an **experiment** wrapped in a software project.

An analogy: **prospecting for gold**. You survey (understand the business), take soil samples (explore the data), decide where to dig (frame the problem), dig a test pit before building a mine (baseline and prototype), and only then build the mine (production). Most test pits come up empty. A good prospector plans for that: cheap pits first, a rule for when to stop, and an honest report. A bad one buys the drilling rig before the first sample.

| Ordinary software project | Data science project |
|---|---|
| Requirements are mostly knowable up front | The feasibility of the requirement is itself unknown |
| Done = the spec is met | Done = the metric is good enough *and* the decision improves |
| Effort scales with features | Effort is dominated by data work (often the majority) and by iteration |
| Bugs are deterministic | A model can be "wrong" without any bug (noisy data, drift, bad labels) |
| Ships once, then maintenance | Must be **monitored**: the world changes and the model silently decays |

This lesson is the map; later tracks fill in the details. The data work itself is in the data science track, model training in machine learning, and the packaging and testing practices in lessons 07 to 10 of this track.

## 1. Two standard process models

Teams keep re-inventing the same loop, so two documented ones are worth knowing by name. Both are **iterative**, in the spirit of the iterative and spiral models from [lesson 01](01_sdlc_models.md): you cycle, you do not march in a line.

### CRISP-DM

**CRISP-DM** (Cross-Industry Standard Process for Data Mining) was published in 1999 by an industry consortium and is still the process most often quoted in interviews and surveys. It has six phases, with arrows that go back as well as forward:

```mermaid
flowchart TD
    BU["1. Business understanding"] --> DU["2. Data understanding"]
    DU --> DP["3. Data preparation"]
    DP --> MO["4. Modeling"]
    MO --> EV["5. Evaluation"]
    EV --> DE["6. Deployment"]
    DU --> BU
    MO --> DP
    EV --> BU
    DE --> BU
```

| Phase | The question it answers | Typical outputs |
|---|---|---|
| **Business understanding** | What decision are we trying to improve, and how will we know? | problem statement, success criteria, constraints, a plan |
| **Data understanding** | What data exists, how good is it, and can it possibly answer the question? | data inventory, quality report, first plots, hypotheses |
| **Data preparation** | How do we turn raw data into a clean table the model can use? | cleaning code, features, train/validation/test split |
| **Modeling** | Which techniques and settings work best? | baselines, candidate models, experiment log |
| **Evaluation** | Does the model meet the *business* goal, not only the model metric? | evaluation report, go/no-go decision, review of the process |
| **Deployment** | How do people and systems actually use it, and keep using it? | serving code, monitoring, documentation, handover |

*Reading the diagram:* the straight arrows are the "textbook" order; the loop-back arrows are what really happens. Modeling often sends you back to data preparation (a feature is leaking the label, a column needs another cleaning rule). Evaluation often sends you back to business understanding ("the model is accurate, but the sales team cannot act on its score in time"). The cycle around the outside means a deployed model produces new questions.

### TDSP

Microsoft's **Team Data Science Process** keeps the same loop but adds what CRISP-DM leaves out: **roles, a standard project folder structure, and lifecycle stages named for modern teams**. Its stages are: *Business Understanding*, *Data Acquisition and Understanding*, *Modeling*, *Deployment* and *Customer Acceptance*. The last stage is the useful addition: a handover is a formal step with sign-off by the people who will operate and use the result, not something that "just happens". TDSP also prescribes a project template (a fixed layout for data, code, reports and documentation) so a new team member can find things on day one.

You do not need to follow either one to the letter. What matters is the shared vocabulary and the habit they teach: **start with the business, expect to loop, and treat deployment as a phase, not an afterthought**. The Microsoft documentation is linked under "Go deeper"; check its current status there, as Microsoft has moved and reorganised its docs over the years.

## 2. Framing the problem

The most expensive mistakes are made in the first week. A good framing turns "we want AI for churn" into something a team can build, measure and reject. Answer these questions in writing, with the stakeholder in the room:

1. **What decision will change?** "Customer success will call the 200 customers most likely to leave each month." No decision, no value. If nobody will act on the output, stop.
2. **What is the unit of prediction and the target?** "For each active customer on the first of the month, will they cancel within 60 days?" Define the unit (customer-month), the label window (60 days) and the as-of time (what is known on the first of the month).
3. **What is the baseline?** What happens today, and what would a trivial rule do? ("Call customers whose usage fell by half", or "predict the majority class".) If a model cannot beat the rule, you are done early.
4. **What is the metric, and what is "good enough"?** Agree on a number *before* modeling, so nobody can move the goalposts afterwards.
5. **What does an error cost?** A missed churner and a wasted phone call have different prices. This decides the threshold and, often, the metric.
6. **What data is available at prediction time, and is it allowed?** Features must exist *when the prediction is made* (see leakage below), and privacy rules may forbid some columns.
7. **How will it be used?** Batch scores in a spreadsheet, a real-time API, a dashboard? This sets latency, cost and the handoff plan.
8. **Is machine learning even the right tool?** A rule, a SQL query or a better report is often enough. Saying so is a sign of seniority, not of failure.

A one-page **problem brief** with these answers is the project's most valuable artifact: it is the contract that evaluation will be judged against.

### A worked framing

Raw request from a manager: *"Use AI to reduce churn."*

| Question | Framed answer |
|---|---|
| Decision | Which customers get a retention call or discount offer each month |
| Unit and target | One row per active customer per month; label = cancelled within the next 60 days |
| Baseline | Today: call customers with zero logins in 30 days. Trivial model: predict nobody churns (92% accuracy, 0% use) |
| Metric | Precision at top 200 (of the 200 called, how many would have churned), plus overall recall |
| "Good enough" | Beat the current rule by at least 25% in precision at top 200 on a held-out recent month |
| Cost of errors | A call costs 6 USD; a lost customer costs about 400 USD of yearly revenue; calls are limited to 200 per month |
| Data allowed | Usage, billing, support tickets; no sensitive attributes; as of the first of the month |
| Use | Monthly batch list delivered to the customer-success tool |

**What just happened:** a vague wish became a *testable* statement. Notice the trivial baseline: always predicting "no churn" scores 92% accuracy on this made-up data and helps nobody, which is why accuracy is the wrong headline metric and the team chose precision at the call capacity. (The numbers in this table are illustrative, not from a real project.)

## 3. Metrics: business, model and guardrails

A project needs three kinds of numbers, and confusing them causes most "the model is great but nothing improved" stories.

| Kind | What it measures | Example (churn) | Who cares |
|---|---|---|---|
| **Business metric** (the goal) | The outcome the company wants | Monthly churn rate; revenue retained | Executives, product |
| **Model metric** (the proxy) | How good the predictions are offline | Precision at 200, recall, AUC | The data team |
| **Guardrail metrics** | Things that must **not** get worse | Call-centre workload, complaint rate, fairness across groups, latency | Everyone, especially operations and legal |

A model metric is a **proxy** for the business metric, and proxies break. A model can improve AUC by learning to rank customers who were going to leave *anyway* (no call would have saved them): the offline metric rises, the business metric does not move. The honest test is an **experiment**: an A/B test where one group gets the model-driven action and a control group does not (see the statistics track). Offline metrics tell you whether the model is *worth testing*; only the experiment tells you whether it *works*.

Two traps to name:

- **Goodhart's law**: when a measure becomes a target, it stops being a good measure. If a team is rewarded for model accuracy, it will find ways to raise accuracy that do not help users.
- **Data leakage**: a feature that contains information from the future, or from the label itself ("number of retention calls received", when calls are made *because* someone looks likely to churn). The model looks brilliant offline and fails in production. The cure is to build every feature **as of the prediction time** and to split train and test **by time**, not at random, whenever the data is a time series.

## 4. Managing uncertainty

You cannot remove the uncertainty, but you can make it cheap and visible. Five habits do most of the work.

1. **Baseline first.** Build the dumbest thing that could work (a rule, a majority-class guess, last month's value) in the first days. It gives you the number to beat and a working end-to-end pipeline. Google's *Rules of Machine Learning* makes the same point: launch a simple model first and get the pipeline right before chasing accuracy.
2. **Time-box experiments.** "We will spend two weeks on churn features; at the end we decide go, change or stop." An open-ended "research" phase is how projects burn a year.
3. **Use stage gates.** Each gate has a question and an owner:

   | Gate | Question | If no |
   |---|---|---|
   | Problem gate | Is there a decision, an owner and data? | do not start |
   | Feasibility gate | Does a quick baseline show signal above the trivial rule? | stop, or change the question or data |
   | Value gate | In an offline test and then a small live test, does the decision improve by enough to repay the cost? | stop or iterate |
   | Production gate | Can we run, monitor and maintain it? | fix the handoff gaps before launch |

4. **Report ranges, not points.** "Precision will be 35% to 50%" is honest and survives contact with reality; "42%" invites a promise you cannot keep.
5. **Keep an experiment log** (what you tried, with which data version and code version, and what happened). It prevents repeated work and makes results reproducible. Tools exist for this (as of November 2026, MLflow and Weights & Biases are widely used), but a shared table is a valid start.

### Where the time goes

Practitioners often report that most project effort goes to getting, cleaning and understanding data rather than to model fitting. Rough shares vary by project; the picture below shows the *shape* that is typical, not a measurement.

```mermaid
pie showData
    title Illustrative effort split in a data project (not measured data)
    "Framing and data access" : 20
    "Cleaning and features" : 35
    "Modeling and evaluation" : 15
    "Deployment and monitoring" : 20
    "Communication and handoff" : 10
```

*Reading the chart:* the modeling slice, the part most courses teach, is the smallest. Plan the calendar accordingly: if your schedule is "two weeks of modeling, one week of everything else", it is wrong.

## 5. From notebook to production: the handoff

A notebook that produces a good number is a **prototype**, not a product. The gap between them is where many models die: the paper *Hidden Technical Debt in Machine Learning Systems* (Sculley et al., 2015) points out that the model code is a small box surrounded by much larger boxes: data collection, feature extraction, configuration, serving, monitoring and process management.

```mermaid
flowchart TD
    DS["Data sources"] --> PIPE["Data and feature pipeline"]
    PIPE --> TRAIN["Training job"]
    TRAIN --> REG["Model registry: versioned artifact"]
    REG --> SERVE["Serving: batch job or API"]
    SERVE --> APP["Product or business process"]
    SERVE --> MON["Monitoring: data drift, quality, business metric"]
    MON -->|"alert or schedule"| TRAIN
    APP --> FB["Feedback and labels"]
    FB --> PIPE
```

*Reading the diagram:* the model is the *Training job* box; everything else is engineering. Monitoring feeds back into retraining, and the product's own outcomes become tomorrow's labels. This loop is what **MLOps** (the DevOps ideas of [lesson 09](09_ci_cd_and_devops.md) applied to models) automates.

### A handoff checklist

A model is ready to hand over when a stranger could rebuild and run it. Concretely:

- **Reproducible training.** Code in version control ([lesson 07](07_git_and_collaboration.md)), pinned dependencies, fixed random seeds, a recorded data snapshot or query, and a single command that retrains.
- **Tests.** Unit tests for feature code, data validation checks, and a test that the model beats the baseline on a fixed evaluation set ([lesson 08](08_testing_and_quality.md)).
- **A model artifact with metadata.** The saved model plus the code version, data version, metrics and training date, stored in a registry or at least a naming convention.
- **A serving contract.** Input schema (names, types, allowed ranges), output schema, latency target, how errors are handled, who calls it and how often.
- **Monitoring.** Input drift (do today's inputs look like training data?), prediction drift, data-quality checks, and the *business* metric, with named owners and thresholds that page someone.
- **A rollback plan and a retraining trigger.** How to return to the previous model or to the baseline rule, and when the model is retrained (schedule, drift alert, or both).
- **Documentation.** A **model card** (what the model is for, how it was evaluated, known limits and fairness checks; see Mitchell et al., 2019) and a runbook for the on-call person.

### Why models never ship

| Reason | Early warning sign | Prevention |
|---|---|---|
| No one owns the decision | The sponsor "would like to see results first" | Problem gate: name the decision owner |
| Offline-only success | Great AUC, nobody can act on the score in time | Frame latency and action in the brief |
| Data unavailable in production | Training used a column the live system lacks | List features with their production source early |
| No ops capacity | "Data science will keep running it from the notebook" | Handoff plan and owner agreed before modeling |
| Trust gap | Users override or ignore the score | Involve users early, explain predictions, pilot first |
| Silent decay | Metric slowly falls after launch | Monitoring and a retraining trigger |

## 6. Communicating results

You will present to people who do not care about AUC. Their question is always some version of "what should we do?". A reliable structure:

1. **Start with the answer and the decision**, in one or two sentences: "We can identify about 4 in 10 customers who would have left; calling them is projected to retain 25 more customers a month."
2. **Show the evidence that matters**, in one or two charts: a comparison with the baseline, not a wall of metrics. Label axes in business units.
3. **Show uncertainty.** Intervals, scenarios (pessimistic, expected, optimistic), and what you do not know.
4. **State assumptions and limits**: data period, groups where the model is weaker, anything that would invalidate it.
5. **Ask for a decision and name the next step**: approve a four-week live pilot with a control group; or stop.
6. **Keep details in an appendix** for those who want them.

Avoid jargon without translation ("precision at 200" becomes "of the 200 customers we would call, about 70 would have left"), avoid a single scary or glowing number with no baseline, and never hide a negative result: "the data does not support the use case" is a valuable finding that saves a year.

## Visualize it

Where a typical project's confidence and cost sit across the lifecycle, as a gated funnel:

```mermaid
flowchart TD
    IDEAS["Many ideas"] --> G1{"Problem gate: decision, owner, data?"}
    G1 -->|"no"| X1["Stop cheaply"]
    G1 -->|"yes"| BASE["Baseline and quick prototype: days"]
    BASE --> G2{"Feasibility gate: signal beyond the trivial rule?"}
    G2 -->|"no"| X2["Stop or reframe"]
    G2 -->|"yes"| PILOT["Offline evaluation, then small live test: weeks"]
    PILOT --> G3{"Value gate: decision improves enough?"}
    G3 -->|"no"| X3["Iterate or stop"]
    G3 -->|"yes"| PROD["Production build, monitoring, handoff: months"]
    PROD --> G4{"Production gate: can we run it?"}
    G4 -->|"no"| FIX["Close the gaps"]
    G4 -->|"yes"| RUN["Operate, monitor, retrain"]
```

*Reading the diagram:* cost grows to the right and downward; so does commitment. The point of the gates is to place the cheapest possible "no" as early as possible. Many ideas should die at the first two gates; that is the process working, not failing.

## Common mistakes

- **Starting with the model instead of the decision.** The team is excited about a technique and goes looking for a problem. Write the one-page problem brief first, including who acts on the output.
- **Skipping the baseline.** Without a trivial rule to compare against, "AUC 0.81" means nothing. Build the simplest approach in the first days and keep it as the permanent benchmark.
- **Choosing a metric after seeing the results.** It is tempting to pick whichever number looks best. Fix the metric and the "good enough" threshold in the brief, before modeling.
- **Leaking the future into training.** A feature built from data that did not exist at prediction time inflates offline scores. Build features as of the prediction time and split by time.
- **Treating accuracy as the goal on imbalanced data.** A model that never predicts the rare event scores high. Use metrics tied to the action (precision at capacity, recall, cost).
- **Calling a notebook "done".** A notebook is a prototype. Without tests, pinned dependencies, a serving contract and monitoring, nobody can run it next month.
- **Launching without monitoring.** Models decay silently as data changes. Ship the dashboard and the alert with the model.
- **Open-ended research phases.** "Let us explore the data" with no end date. Time-box and end each box with a decision.
- **Reporting a single number with false precision.** Give ranges and the comparison with the baseline.
- **Hiding negative results.** Stopping a doomed project early is a success. Report it clearly and say what you learned.

## Interview corner

**Q1. Walk me through how you would approach a new data science project.**

<details><summary>Answer</summary>

I would use a CRISP-DM-style loop. First **business understanding**: find the decision to improve, who acts on the output, the success metric and a baseline, and write a one-page brief. Then **data understanding** and **preparation**: what data exists, its quality, leakage risks, and a time-based split. Then a quick **baseline**, then **modeling** in time-boxed experiments, then **evaluation** against the business goal (ideally a live test with a control group), then **deployment** with monitoring, a rollback plan and documentation. I would expect to loop back, and I would put go/no-go gates after the baseline and after the pilot.
</details>

**Q2. What is the difference between a business metric, a model metric and a guardrail metric?**

<details><summary>Answer</summary>

The **business metric** is the real goal (revenue retained, churn rate). The **model metric** is an offline proxy for it (precision at k, AUC). **Guardrail metrics** are things that must not get worse (latency, complaints, fairness across groups, operating cost). Model metrics can improve without the business metric moving, so you confirm with an experiment, and you watch guardrails so you do not "win" by harming something else.
</details>

**Q3. Your model has great offline accuracy, but it did nothing for the business after launch. What might have gone wrong?**

<details><summary>Answer</summary>

Common causes: **leakage** (a feature unavailable at prediction time, so live performance is far lower); **no actionable decision** (the score arrives too late or nobody acts on it); the model ranks customers who would have behaved the same *anyway* (a prediction is not the same as a causal effect, so test the intervention with a control group); **distribution shift** between training and live data; a metric that was a poor proxy (accuracy on imbalanced data); or a **trust gap** where users ignore the score. I would check leakage and data drift first, then run a controlled test.
</details>

**Q4. How do you handle the uncertainty of a project where you do not know if the data can answer the question?**

<details><summary>Answer</summary>

Make the uncertainty cheap and visible: a quick baseline to test feasibility within days, time-boxed experiments that end in a go, change or stop decision, stage gates with named owners, results reported as ranges, and stakeholders told up front that a "no, the data does not support this" is a legitimate outcome. Do not promise a metric value before the feasibility gate.
</details>

**Q5. What does it take to move a model from a notebook to production?**

<details><summary>Answer</summary>

Reproducible training (version control, pinned dependencies, seeds, a data snapshot, one command), tests (feature code, data validation, a check against the baseline), a versioned model artifact with metadata, a serving contract (schemas, latency, error handling), monitoring for data drift and the business metric, a rollback plan and retraining trigger, and documentation (a model card and a runbook). The model code is a small part of the whole system, which is the central message of the "Hidden Technical Debt" paper.
</details>

**Q6. How do you explain a model's results to a non-technical executive?**

<details><summary>Answer</summary>

Lead with the decision and the expected business impact, compare against the current approach (not against nothing), show one or two clear charts in business units, give a range or scenarios rather than a single number, state assumptions and limits, and finish with a concrete ask (for example approve a four-week pilot with a control group). Put the technical detail in an appendix.
</details>

**Q7. Situational: the sponsor wants a launch date for "the churn model" in week one. What do you say?**

<details><summary>Answer</summary>

I would explain that the *software* can be scheduled but the *feasibility* cannot yet, and propose a plan: a two-week discovery and baseline with a clear gate, after which I can give a range for the build and the expected impact, or recommend stopping. I would agree the decision owner, the metric and the "good enough" threshold now, so a later date is tied to evidence rather than a guess. This is the honest way to give a date.
</details>

## Exercises

Thinking and writing exercises; each has a model answer.

### Exercise 1 — match the phase (easy)

Name the CRISP-DM phase for each: (a) "we discover that 30% of the `signup_date` values are in the future"; (b) "the sales director says a score that arrives after Friday is useless"; (c) "we try gradient boosting and a logistic regression and log both"; (d) "we write the nightly job that publishes scores"; (e) "we remove a column that leaks the label".

<details><summary>Solution</summary>

(a) Data understanding. (b) Business understanding (a constraint on the use). (c) Modeling. (d) Deployment. (e) Data preparation (found during modeling or evaluation, which is the loop-back arrow in the diagram).
</details>

### Exercise 2 — frame the problem (easy)

A hospital says: "Use AI to reduce missed appointments." Write the framing: decision, unit and target, baseline, metric, cost of errors and one data-availability question.

<details><summary>Solution</summary>

Decision: which patients get an extra reminder call or an overbooked slot. Unit and target: one row per scheduled appointment, label = patient did not attend, with features known two days before the visit. Baseline: send everyone the same text message (and a trivial "nobody misses" model). Metric: recall of no-shows among the top N patients the staff can phone, plus precision so the staff do not waste calls. Costs: an empty slot wastes clinic time; an unnecessary call costs staff time; overbooking a patient who does attend costs a long wait, which is a guardrail. Data question: is appointment-time data (such as the weather or a cancellation the day before) available two days earlier? If not, it must not be a feature.
</details>

### Exercise 3 — spot the leak (medium)

A model to predict loan default uses these features: income, loan amount, number of previous defaults, "collections calls made this month", and "days late on the current loan". The target is "defaults within 12 months of the loan being issued". Which features are suspect, and what would you do?

<details><summary>Solution</summary>

"Collections calls made this month" and "days late on the current loan" are measured *after* the loan is issued and are caused by (or part of) the default process, so they leak the label. Only features known **at the time of the decision** (at loan issue) are valid: income, loan amount, previous defaults before that date. Rebuild the features as of the issue date and split by issue date (train on older loans, test on newer), then re-evaluate: the score will drop, to an honest value.
</details>

### Exercise 4 — design the gates (medium)

You are asked to build a demand-forecasting model for a retailer, 12 weeks, one data scientist. Propose three stage gates with the question each answers and the evidence you would bring.

<details><summary>Solution</summary>

Gate 1 (end of week 2, feasibility): does a naive forecast (same week last year, or last week) have an error we can beat? Evidence: baseline error by product group and a data-quality report. Gate 2 (end of week 6, value): does the model beat the baseline by the agreed margin on the most recent unseen weeks, and does the improvement translate into fewer stockouts and less waste in a simulation? Evidence: backtest by time, cost simulation. Gate 3 (end of week 10, production): can the planning team consume the forecast on time, and is monitoring in place? Evidence: a dry run of the weekly batch, a dashboard, and a rollback to the baseline forecast. A stop decision at any gate is a valid outcome.
</details>

### Exercise 5 — read the metrics (hard)

Fraud detection: 1 in 1,000 transactions is fraud. Model A is 99.9% accurate. A reviewer can check 500 transactions a day out of 100,000. Why is accuracy useless here, and what would you report instead?

<details><summary>Solution</summary>

Predicting "not fraud" for everything gives 99.9% accuracy and catches nothing. With a fixed review capacity, the relevant numbers are **precision among the 500 flagged** (what share of reviewed transactions are fraud) and **recall of fraud overall** (how much of the roughly 100 daily fraud cases are caught within that capacity), plus the money saved. Report those against the baseline rule currently used, and add a guardrail for customer friction (genuine transactions blocked). The capacity constraint should have been written into the problem brief as the "k" in precision at k.
</details>

### Exercise 6 — handoff review (hard)

A colleague says "the model is done, here is the notebook, run it daily". List five specific questions you ask before accepting the handoff, and one thing that would make you refuse.

<details><summary>Solution</summary>

Questions: (1) Can I retrain from a clean checkout with one command, and are dependencies and seeds pinned? (2) What data does it read in production, and does every training feature exist there at the same freshness? (3) What are the input and output schemas, and what happens on bad input? (4) What is monitored, who is alerted, and what is the rollback? (5) What are the model's known weaknesses and who signed off the evaluation? A reason to refuse: the model uses a feature that is not available at prediction time in production, or there is no owner for the business decision, since either guarantees failure after launch.
</details>

## Recap

- Data science projects are experiments wrapped in software projects: the feasibility of the answer is unknown, so plan for **loops, baselines and stage gates**.
- **CRISP-DM** (business understanding, data understanding, data preparation, modeling, evaluation, deployment) and **TDSP** give shared vocabulary; deployment and customer acceptance are phases, not afterthoughts.
- Frame the problem in writing: **decision, unit and target, baseline, metric, error costs, data available at prediction time, how it will be used**.
- Keep **business, model and guardrail metrics** apart; a better proxy is not proof of a better outcome; confirm with an experiment.
- Beware **leakage** (build features as of prediction time, split by time) and **Goodhart's law**.
- **Baseline first, time-box experiments, report ranges, log experiments.**
- A handoff needs reproducible training, tests, a versioned artifact, a serving contract, monitoring, a rollback plan and documentation.
- Communicate by leading with the decision, showing the baseline comparison and uncertainty, and asking for a concrete next step.

## Go deeper

- [Microsoft — What is the Team Data Science Process?](https://learn.microsoft.com/en-us/azure/architecture/data-science-process/overview) — the lifecycle stages, roles and project template of TDSP.
- [Google — Rules of Machine Learning: Best Practices for ML Engineering](https://developers.google.com/machine-learning/guides/rules-of-ml) — practical rules on baselines, launching simple first and avoiding skew.
- [Hidden Technical Debt in Machine Learning Systems (Sculley et al., NeurIPS 2015)](https://papers.nips.cc/paper_files/paper/2015/hash/86df7dcfd896fcaf2674f757a2463eba-Abstract.html) — why the model is the small part of an ML system.
- [Model Cards for Model Reporting](https://arxiv.org/abs/1810.03993) — the paper that proposed model cards for documenting models.
- [Google Cloud — MLOps: Continuous delivery and automation pipelines in machine learning](https://cloud.google.com/architecture/mlops-continuous-delivery-and-automation-pipelines-in-machine-learning) — maturity levels of ML pipelines, linking this lesson to CI/CD.
- [CRISP-DM — Wikipedia](https://en.wikipedia.org/wiki/Cross-industry_standard_process_for_data_mining) — the phases, history and criticisms of the process model.

**Next:** [lesson 07 — Git and collaboration](07_git_and_collaboration.md).
