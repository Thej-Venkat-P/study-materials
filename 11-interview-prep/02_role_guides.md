# Role guides — what each interview round really tests

**11 · Interview preparation · Lesson 02** · ~45 min · Level: Core · Prerequisites: none (use it with [the roadmaps](01_roadmaps.md)) · updated: 2026-12-30

## What you'll learn

- Name the usual rounds of a hiring process, and say what each one tests and how it is scored.
- See which rounds count most for a Data Scientist, an ML Engineer and an AI/LLM Engineer.
- Hear the difference between a junior, a mid-level and a senior answer to the same question.
- Ask questions that help you decide, not only questions that sound good.
- Turn a job advert into a preparation plan in 20 minutes.

## Big picture

A driving test has several parts: the theory test, the emergency stop, parking, the motorway. A perfect parking manoeuvre doesn't help you if you never look in the mirror. Each part looks for something else, and the examiner has a form for it.

A hiring process works the same way. Each round has its own question behind the questions. If you know it, you can show the right thing. Good people can fail simply because they answer a design question like an exam in theory, or a case like a coding task.

| Round | The question behind the questions |
|---|---|
| Recruiter call | Does the frame fit, and is it worth going on? |
| Coding | Can you turn an idea into working code while you explain it? |
| SQL and data | Can you get the right number out of real tables? |
| Statistics | Do you know how sure you may be? |
| ML or LLM theory | Do you understand your tools, or do you only call them? |
| Case | Can you turn a vague wish into a sensible decision? |
| System design | Can you build something that still works when it grows and when it breaks? |
| Take-home assignment | What does your work look like when nobody is watching? |
| Behavioural | What is it like to work with you when things get difficult? |

Everything here is a general pattern. Companies differ, and they change their process. So the most valuable preparation costs nothing: **ask the recruiter** which rounds there are, how long they take and what they are about.

## 1. From the application to the offer

```mermaid
flowchart TD
    A["Application"] --> B["Recruiter call<br/>frame and motivation"]
    B --> C["Technical screen<br/>coding, SQL or your projects"]
    C --> D{"Take-home<br/>assignment?"}
    D -->|"sometimes"| E["Assignment,<br/>then a talk about it"]
    D -->|"often not"| F["Interview day:<br/>several rounds"]
    E --> F
    F --> G["The interviewers<br/>compare their notes"]
    G --> H["Offer or refusal"]
```

**Reading the diagram:** the early steps are cheap for the company, and they filter. The later steps are expensive, and they look for depth. So an early round is lost by basic mistakes, and a late one by missing depth.

How long is it? One recent article describes four to six rounds within two to four weeks as typical for mid-size and large technology companies ([KDnuggets, 4 November 2026](https://www.kdnuggets.com/the-data-science-interview-in-2026-whats-changed-and-how-to-prepare)). That is the estimate of one author, not a statistic. Small companies often need fewer steps.

Some companies publish their process, and that is better than any guide. One example: Deliveroo's [interview guide for ML engineers](https://careers.deliveroo.co.uk/?p=289095) lists a recruiter screen, a technical screen about your projects, a timed assignment of 2.5 hours, and three final interviews: theory, practice and behaviour (read on 30 December 2026). Always search the career pages of the company first.

## 2. The rounds, one by one

### Recruiter call (often 20 to 45 minutes)

- **Tests:** whether level, place, start date and salary fit, and whether you can say in two minutes what you do.
- **Scored by:** a short list of must-haves. The recruiter is usually not a specialist. Unexplained jargon costs points here.
- **Prepare:** two minutes about yourself, one reason for this company, a salary range that you have researched, and your questions about the process. Guide 03 (behavioural) helps with the story.

### Coding

- **Tests:** thinking in steps. The solution counts, and so does the way: questions, a plan, clean code, your own tests.
- **Scored by:** does it run, is the cost right, did you find your own mistakes, could the interviewer follow you?
- **Prepare:** [how to practise](../08-dsa/00_how_to_practice.md), the coding steps in the [roadmaps](01_roadmaps.md#6-the-coding-steps), and the [DSA bank](../08-dsa/interview.md). For data roles, the "algorithm" is often a data task: group, count, join, clean.

### SQL and data

- **Tests:** joins that don't multiply rows, window functions, `NULL`, and whether you check your result.
- **Scored by:** the right number first, then readable steps. Asking "can an order have two payments?" is a strong sign.
- **Prepare:** the [SQL interview playbook](../02-core-cs/01-databases/17_sql_interview_playbook.ipynb), then the groups [joins](../02-core-cs/01-databases/interview.md#2-joins-and-subqueries) and [window functions](../02-core-cs/01-databases/interview.md#3-window-functions-and-analytics) in the bank.

### Statistics and experiments

- **Tests:** whether you know what a number does *not* say. Typical subjects are p-values, intervals, power, peeking and conditional probability.
- **Scored by:** a correct idea in plain words. A formula without its meaning is worth little. The meaning without the formula is often enough.
- **Prepare:** [A/B testing](../03-math/04-statistics/06_ab_testing.ipynb), then the bank from [hypothesis testing](../03-math/interview.md#8-hypothesis-testing) to [A/B testing](../03-math/interview.md#10-ab-testing).

### ML theory and LLM theory

- **Tests:** why a method works, when it fails, and what you would check. It often starts from your own project: "Why did you choose this model?"
- **Scored by:** how many times you can answer "and why?". One level can be learned by heart. Three levels show that you understand it.
- **Prepare:** the [ML bank](../05-machine-learning/interview.md), the [deep-learning bank](../06-deep-learning/interview.md), the [Gen AI bank](../07-gen-ai/interview.md). After every answer, ask yourself one more "why?".

### Case

- **Tests:** the way from "our customers are leaving" to a goal, a metric, a plan and a decision.
- **Scored by:** structure, sensible assumptions, a link to money or users, and a clear recommendation at the end.
- **Prepare:** [ML case interviews](04_ml_case_interviews.md), the [data-science workflow](../04-data-science/01_data_science_workflow.ipynb), and [vague requests, Q1 to Q4](../04-data-science/interview.md#1-the-workflow-and-numpy-lessons-01-02).

### System design

- **Tests:** a complete path from the data to the user, with numbers, failures and trade-offs. For ML roles that includes training data, serving, monitoring and evaluation.
- **Scored by:** finding the real problem, a design that works, depth in one or two places, and good decisions. See [what interviewers assess](../10-system-design/01-fundamentals/00_how_to_approach_system_design.md#2-what-interviewers-assess).
- **Prepare:** [ML system design](../05-machine-learning/05-practice/05_ml_system_design.ipynb), the cases on [recommendations](../10-system-design/02-case-studies/13_ml_system_recommendations.md) and the [LLM platform](../10-system-design/02-case-studies/14_llm_application_platform.md), and the [mock plan](../10-system-design/interview.md#mock-interview-plan).

### Take-home assignment

- **Tests:** your normal work: structure, honesty, readable code, a short text for others.
- **Scored by:** whether it runs, whether the question is answered, whether you name the limits. Extra models rarely help.
- **Prepare:** [take-home assignments](05_take_home_assignments.md), [testing and quality](../02-core-cs/04-software-engineering/08_testing_and_quality.md), and [leakage and splitting](../04-data-science/14_data_leakage_and_splitting.ipynb). Ask how much time you should spend, and respect the answer.

### Behavioural

- **Tests:** what you did in the past, because many companies trust that more than a promise. Conflict, failure, influence and priorities come up most.
- **Scored by:** a concrete situation, *your* part in it, the result, and what you learned.
- **Prepare:** the [behavioural guide](03_behavioral_star.md). Six to eight stories cover most questions.

**You can't do everything.** Which rounds deserve your time depends on the role. That comes in section 4.

## 3. How a decision is made

Many organisations use **structured interviews**: every candidate gets the same questions, and every answer is judged on the same scale. The personnel office of the US government describes the method [in its guidance](https://www.opm.gov/policy-data-oversight/assessment-and-selection/structured-interviews/). Many companies work in a similar way, some strictly and some loosely.

In practice, an interviewer writes notes during the talk and fills in a form afterwards. The form asks for evidence, not for a feeling. "Seemed smart" is not evidence. "Asked for the group sizes before looking at the p-value" is.

What follows from that:

- **Say it aloud.** What stays in your head can't be written down.
- **Give the interviewer sentences to write down.** "I choose the simpler model, because we have only 3,000 examples" is such a sentence.
- **One weak round isn't the end.** Notes from other rounds can balance it. So never carry a bad round into the next one.
- **You can do well and still get a refusal.** Another person may fit better, or the position may disappear. Ask for feedback, note the topics, go on.

### May you use AI tools?

There is no common rule, and the rules are moving. Three dated examples show how wide the range is:

| Company | What was reported or published | Source and date |
|---|---|---|
| Meta | planned to let some candidates for coding roles use an AI assistant in the interview | [404 Media, 29 July 2025](https://www.404media.co/meta-is-going-to-let-job-candidates-use-ai-during-coding-tests/) |
| Google | its CEO announced at least one round in person, to make sure that candidates have the fundamentals. Nine months later: a plan to allow its own assistant in one round of some software engineering interviews | [Entrepreneur, 18 August 2025](https://www.entrepreneur.com/business-news/google-mckinsey-reintroduce-in-person-interviews-due-to-ai/496041); [Yahoo Finance, May 2026](https://finance.yahoo.com/sectors/technology/articles/asking-kid-math-test-without-151500986.html) |
| Anthropic | no AI in live interviews and take-home tasks unless they say otherwise; AI may polish an application that you drafted yourself | [its guidance for candidates, updated 10 July 2025](https://www.anthropic.com/candidate-ai-guidance) |

So ask before **each** round: "Are AI tools allowed here, and which ones?" If the answer is no, don't use them. If the answer is yes, the test has changed: now you are judged on how you give instructions, how you check the result, and whether you can explain every line. Practise both ways.

## 4. Which round counts how much

The table is an estimate. It is based on the sources on this page and on the daily tasks of each role, and nobody has measured it. ●●● = often decides · ●● = common · ● = sometimes, or as a small part.

| Round | Data Scientist | ML Engineer | AI/LLM Engineer |
|---|---|---|---|
| Coding | ● | ●●● | ●● |
| SQL and data | ●●● | ● | ● |
| Statistics and experiments | ●●● | ● | ● |
| ML theory | ●● | ●●● | ●● |
| LLM theory and practice | ● | ●● | ●●● |
| Case | ●●● | ●● | ●● |
| System design | ● | ●●● | ●●● |
| Take-home assignment | ●● | ● | ●● |
| Behavioural | ●● | ●● | ●● |

Two things change the table. **The company:** a "Data Scientist" in one company is an analyst with experiments, and in the next one an ML engineer. The title says little, the tasks say a lot. **The level:** with more experience, design and behavioural rounds get heavier, and pure coding gets lighter.

What do the levels mean? Titles differ, but the pattern is similar:

| | Junior | Mid-level | Senior |
|---|---|---|---|
| **You get** | a task | a problem | a goal, or only a complaint |
| **You show** | correct basics, honest limits, learning | independent work, a reasoned choice of method, checks | the right problem, trade-offs, consequences for others |
| **Help in the interview** | hints are normal, and using them is a plus | a few hints | you lead the talk |
| **A risk** | hiding a gap | listing methods without choosing | talking about strategy without any depth |

For system design, the site Hello Interview describes the same change as [less breadth, more depth and more initiative](https://www.hellointerview.com/blog/the-system-design-interview-what-is-expected-at-each-level).

## 5. Data Scientist

**The job.** You answer questions with data, and you change decisions. The free book by Chip Huyen puts it as a contrast: data science aims at insights for the business, ML engineering turns data into products ([section 1.1.3.3](https://huyenchip.com/ml-interviews-book/contents/1.1.3.3-machine-learning-engineer-vs.-data-scientist.html)). In real life the two overlap.

**Typical rounds.** SQL, statistics with experiments, a case, a talk about your projects, behavioural. Coding is often a pandas task. Some companies add a take-home assignment with a presentation.

**One question, three answers.** *"A test had 20,000 users per version. Conversion rose from 5.0 % to 5.3 %. Do we launch?"*

| Level | A good answer at this level |
|---|---|
| **Junior** | "The p-value is about 0.17, so the difference isn't significant at 5 %. That doesn't prove that there is no effect. I wouldn't call it a success." |
| **Mid-level** | "The 95 % interval goes from about −0.1 to +0.7 percentage points. So a useful gain is possible, and so is a small loss. The test was too small: to find 0.3 points with 80 % power, you need about 85,000 users per version. I also check the group sizes and the guardrail metrics. I wouldn't just let it run until it is significant; I would plan a new test." |
| **Senior** | "What did we agree before the test, and what does each mistake cost? If the new page is cheap to run and easy to take back, a possible small loss may be acceptable. If it means three months of work, it isn't. I recommend one of the two, with a reason. And I would ask why we started a test that had about one chance in four to find this effect." |

The senior answer isn't "more statistics". It connects the same numbers with the decision. All three are honest about uncertainty.

**Typical mistakes**

- Starting with a model when a count would answer the question.
- Naming a metric without saying what goes wrong when people optimise it.
- Reporting a p-value and stopping there.
- Telling a project as a list of methods. Nobody learns what changed because of it.

**Ask them**

- "Tell me about a decision in the last months that was changed by an analysis."
- "Who defines the metrics, and what happens when a result is unwelcome?"
- "How much of the week is reporting, analysis and modelling?"
- "Who takes a model to production here?"

**Your plan:** the [Data Scientist cards](01_roadmaps.md#3-the-plans). With only four weeks: [SQL](01_roadmaps.md#s1--sql-under-time-pressure), [experiments](01_roadmaps.md#t1--tests-and-experiments), [ML core](01_roadmaps.md#m1--the-core-of-machine-learning).

## 6. ML Engineer

**The job.** You build and run software that contains models. The model is one part. Data pipelines, tests, releases, monitoring and costs are the rest. You are closer to software engineering than a Data Scientist.

**Typical rounds.** One or two coding rounds, ML theory, ML system design, a talk about a project in production, behavioural.

**One question, three answers.** *"Our fraud model was good in the test. In production it is bad. What do you do?"*

| Level | A good answer at this level |
|---|---|
| **Junior** | "I ask which metric is bad, and since when. Then I compare the input data in production with the training data. A feature could be missing or calculated differently. I'd also check if the test data contained information from the future." |
| **Mid-level** | "I order the causes by how fast I can check them. First I take a few hundred real transactions and calculate their features again offline. If the values differ, it is training/serving skew. If they are equal, I look at the split: was it by time? Then drift, then the threshold. And I remember that fraud labels arrive weeks later, so the 'bad' number itself may be incomplete." |
| **Senior** | "First I limit the damage: back to the old model or to rules, today. Then the search, as described. Afterwards I want it to be impossible to surprise us again: one definition of features for training and serving, a new model runs silently next to the old one before it decides, and an alarm on the inputs, because the labels are late. I'd also ask what a false alarm costs, since that decides how careful we must be." |

**Typical mistakes**

- Designing the model for 30 minutes, and never saying where the training data comes from.
- Forgetting the time: features that didn't exist yet at the moment of the prediction.
- Answering "retrain it" to every problem.
- Preparing only theory, and failing in the coding round.

**Ask them**

- "How does a model get from an idea to production, and how long did the last one take?"
- "Who is called when a model fails at night?"
- "How do you notice that a model has become worse?"
- "What would you build differently if you started again?"

**Your plan:** the [ML Engineer cards](01_roadmaps.md#3-the-plans). With only four weeks: [coding patterns](01_roadmaps.md#p1--coding-patterns-1-arrays-and-strings), [ML core](01_roadmaps.md#m1--the-core-of-machine-learning), [production](01_roadmaps.md#e1--machine-learning-in-production).

## 7. AI/LLM Engineer

**The job.** You build products on top of existing models: retrieval, prompts, tools, agents, evaluation, limits. The name spread after the essay [The Rise of the AI Engineer](https://www.latent.space/p/ai-engineer) (Latent Space, 30 June 2023). It describes a software engineer who specialises in applications of AI, and leaves the training of the base models to others. The title is still young, so the differences between companies are large. Some mean product work with an API, others mean fine-tuning and running models on their own hardware. **Clarify that in the first call.**

**Typical rounds.** Coding (often a practical task, not a puzzle), LLM knowledge, system design with retrieval or agents, a take-home assignment or a live build, behavioural. Evaluation comes up in almost every one of them.

**One question, three answers.** *"Our support assistant answers one question in five wrongly. How do you improve it?"*

| Level | A good answer at this level |
|---|---|
| **Junior** | "I read the wrong answers first, maybe twenty. Was the right document found? Was it in the prompt? Then I change the part that fails most often, and I test it again with the same questions." |
| **Mid-level** | "One in five out of how many? With 10 wrong answers out of 50, the true rate could be anywhere between 11 and 33 %. So I need more test questions. I measure retrieval and answer separately, and I sort the errors: not found, found but ignored, outdated document, question can't be answered. I change one thing at a time." |
| **Senior** | "Which wrong answers hurt? A wrong opening hour is annoying, a wrong promise about a refund costs money. For the second group I want sources, a refusal, or a person. Then I fix a target per group, with a test that blocks a release. I check cost and response time with every improvement. And I'd say openly which questions the assistant shouldn't answer at all." |

**Typical mistakes**

- Naming tools and frameworks instead of explaining what they do.
- Choosing an agent for something that three fixed steps can do.
- Saying "we tested it and it looked good". How many questions, chosen by whom, judged how?
- Forgetting prompt injection as soon as the assistant reads foreign text or uses tools.
- Treating classic basics as unnecessary. Coding and simple statistics are still asked.

**Ask them**

- "How do you decide today that a new version is better than the old one?"
- "Do you build on an API, on open models, or on both? Why?"
- "What happens when the model says something wrong to a customer?"
- "Which AI idea did you stop, and what was the reason?"

**Your plan:** the [AI/LLM Engineer cards](01_roadmaps.md#3-the-plans). With only four weeks: [LLM basics](01_roadmaps.md#g1--how-a-language-model-answers), [RAG](01_roadmaps.md#g2--rag-that-you-can-defend), [evaluation and design](01_roadmaps.md#g3--evaluate-use-tools-design).

## 8. Two neighbours in short

| | Data Analyst | Security Engineer |
|---|---|---|
| **The job** | explains what happened and why; reports, dashboards, questions from departments | protects systems: finds weak points, builds defences, reacts to incidents |
| **Compared with a Data Scientist** | more SQL and communication, less modelling, simple statistics | a different core: networks, web, operating systems |
| **Heavy rounds** | SQL, a case with a chart, behavioural | security knowledge, a scenario ("this alarm goes off, what now?"), threat modelling, some coding |
| **What to take from this course** | cards [S1](01_roadmaps.md#s1--sql-under-time-pressure), [S2](01_roadmaps.md#s2--analytics-sql-and-slow-queries), [D1](01_roadmaps.md#d1--data-work-with-pandas), [T1](01_roadmaps.md#t1--tests-and-experiments), and [visualization](../04-data-science/11_data_visualization_principles.ipynb) | the [security track](../12-cybersecurity/README.md), its [practice roadmap](../12-cybersecurity/practice-roadmap.md) and its [scenarios](../12-cybersecurity/interview.md#scenarios) |

For AI roles with a security part, one card is enough to start: [X1](01_roadmaps.md#x1--security-add-on).

## 9. From the advert to your plan

An advert is a wish list, written by several people. You need 20 minutes and four steps:

1. **Mark** each requirement: *must* (first in the list, repeated, or part of the daily tasks), *plus* ("nice to have"), or *noise* ("team player").
2. **Translate** it into a round. Who will ask about it, and how?
3. **Rate yourself** from 0 to 3, with an example from your work.
4. **Choose cards.** Must with 0 or 1: a full card. Must with 2: repeat with the question bank. Plus: one evening at most.

**A worked example.** Company and advert are invented:

> **Fernhollow Foods — Data Scientist, Demand Planning.** You forecast the demand of our 120 shops. You plan experiments together with the purchasing team, and you explain your results to colleagues without a technical background. You bring two years of experience with Python and SQL, solid statistics, and first experience with models in production. Knowledge of LLMs is a plus. *Our process: a call, a technical talk (60 minutes), a case study with a presentation, meeting the team.*

Robin has 2.5 years of experience and eight weeks of time. This is Robin's sheet:

| Phrase | Type | Round | Robin's rating | Card |
|---|---|---|---|---|
| "forecast the demand of our 120 shops" | must, the main task | technical talk, case | 1 | [M4](01_roadmaps.md#m4--no-labels-and-time) |
| "plan experiments" | must | technical talk, case | 1 | [T1](01_roadmaps.md#t1--tests-and-experiments) |
| "explain to colleagues without a technical background" | must | case, team | 2 | [D2](01_roadmaps.md#d2--projects-and-vague-questions) |
| "Python and SQL" | must | technical talk | 2 | [S1](01_roadmaps.md#s1--sql-under-time-pressure), because it is a core card |
| "solid statistics" | must | technical talk | 2 | question bank |
| "models in production" | must, but only "first experience" | technical talk | 0 | [E1](01_roadmaps.md#e1--machine-learning-in-production) |
| "LLMs are a plus" | plus | perhaps one question | 1 | one evening: [Why RAG](../07-gen-ai/06-rag/01_why_rag.ipynb) |

**The plan.** The 8-week plan for a Data Scientist is S1, T2, T1, M1, M2, S2, D2 and F. Two things are missing in it: M4 (forecasting) and E1 (production). Robin has 2 points in probability and in SQL, so T2 and S2 go out. The new order is **S1, T1, M1, M2, M4, E1, D2, F**. That is 43:10 hours of lessons instead of 41:40, and still 12 hours a week, because each card fits into a week.

The process has no algorithm round. So Robin stops the coding steps after step 4 and uses the time for SQL assignments. The case with a presentation is the heaviest round. That is why D2 comes right before the last week, together with the guide to [ML case interviews](04_ml_case_interviews.md).

**What stays open** goes to the recruiter: "How long do I have for the case? Do I get data? Are AI tools allowed? What does a model in production look like at your company?" Four short questions, and each one can change the plan.

**Not every "must" is a must.** If you cover the main tasks and most of the requirements, apply. The advert describes a person that they may never find.

## Visualize it

What grows with the level? The question stays the same, the frame gets wider:

```mermaid
flowchart LR
    A["Junior<br/>Solves the task<br/>and knows the limits"] --> B["Mid-level<br/>Chooses the method<br/>and checks the result"]
    B --> C["Senior<br/>Questions the task,<br/>weighs costs,<br/>prevents a repeat"]
```

**Reading the diagram:** each level *contains* the one before. A senior answer without correct basics isn't senior, it is only vague. Practise in this order: first the correct answer, then the check, then the consequence. For most questions, one extra sentence per level is enough.

## Common mistakes

- **Preparing by title.** Two adverts with the same title can need different plans. Read the tasks.
- **Not asking about the process.** Recruiters expect the question. It isn't a weakness.
- **Preparing the round you like.** Look at the table in section 4, and start with the heaviest round where you are weakest.
- **Playing a level that isn't yours.** Big words without a base break at the first "why?". A clean mid-level answer beats a hollow senior one.
- **Silence.** Nobody can write down what you only think.
- **Defending the first idea.** A hint is a gift. Say "good point, that changes this part", and go on.
- **Having no questions at the end.** It looks like missing interest, and you lose your only chance to test *them*.
- **Using an AI tool without asking.** It can end the process, even if your answer was right.

## Interview corner

**Q1. "Why do you want to be an ML Engineer and not a Data Scientist?" (or the other way round)**

<details><summary>Answer</summary>

Describe the work you enjoy, with an example, and don't talk the other role down. "In my last project the analysis was finished after three weeks. The part I remember is the two months after it: making the features identical in training and in production, and building the alarm. I want more of that. I still like analysis, and I think it helps me to ask what a model is for." It is fine to say that the two overlap.
</details>

**Q2. "At which level do you see yourself?"**

<details><summary>Answer</summary>

Answer with evidence, not with years. "I plan and deliver projects alone, and I choose the methods. I haven't led a project with several teams yet. From what I know, that is mid-level at your company. How do you define the step to senior?" The question back is useful: levels differ, and the answer tells you what they will look for.
</details>

**Q3. "What are your salary expectations?"**

<details><summary>Answer</summary>

Look up ranges for role, level and place before the first call. Then give a range that you would really accept, or ask for theirs first: "Which range have you planned for this position?" In some places the employer must publish it, so check the advert. Don't invent an offer from somebody else.
</details>

**Q4. "Tell me about a model you built. Why this one?"**

<details><summary>Answer</summary>

Start with the decision that the model supported, then the baseline, then the reason for your choice, then the result, and one thing you would do differently. "A simple rule found half of the cases. Gradient boosting found two thirds with the same number of false alarms, and it needed little preparation of the data. A neural network was slightly better in the test, but we couldn't have run it with our team." Prepare three levels of "why?" for each step. Use your own project and your real numbers.
</details>

**Q5. You don't know the answer to a theory question. What do you say?**

<details><summary>Answer</summary>

Say where your knowledge ends, and think from there. "I haven't used this method. The name suggests that it reduces the number of parameters. If that is right, I'd expect less overfitting and a loss of detail. I would check it like this …" That is honest, and it still shows how you think. Guessing with a confident voice is the worst choice, because the next question will show it.
</details>

## Exercises

### Exercise 1 — your round table (easy)

Take the role you want. Write down the five heaviest rounds from section 4. Add two numbers for each: when did you last practise it aloud (in weeks), and how sure are you (0 to 3)? Which round comes first in your plan?

**Rate yourself:** 1 point for five rounds, 1 for honest numbers, 1 for a date in your calendar for the first practice.

<details><summary>Solution</summary>

Example for an invented AI Engineer candidate: LLM practice (2 weeks, 2), system design (never, 0), coding (30 weeks, 1), case (never, 1), take-home assignment (10 weeks, 2). System design comes first: it often decides, and it has never been practised. The first appointment is Saturday, 10:00, with the task "assistant for a support team" from card G3. LLM practice feels more pleasant, but it already has a 2.
</details>

### Exercise 2 — one question, three levels (medium)

Answer this question three times, as a junior, a mid-level and a senior: *"Our model for customers who are about to leave has an AUC of 0.85. Is that good?"* Take four minutes for all three.

**Rate yourself:** 1 point if the junior answer explains AUC correctly, 1 if the mid-level answer names a comparison or a check, 1 if the senior answer names a decision and a cost.

<details><summary>Solution</summary>

- **Junior:** "An AUC of 0.85 means: if I take one customer who leaves and one who stays, the model gives the higher risk to the right one in 85 % of the cases. 0.5 would be chance. So it ranks well, but the number doesn't tell me how many alarms are false."
- **Mid-level:** "Good compared with what? I want the AUC of a simple rule, for example 'no order for 60 days'. And I check the split by time and possible leakage, because a feature like 'called to cancel' would make it easy. If few customers leave, I also look at precision among the top names on the list."
- **Senior:** "It depends on what we do with it. If the team can call 500 customers a month, only the first 500 names count, not the whole curve. The bigger question is whether a call changes anything. Some customers leave anyway, and some would have stayed. I'd test the calls with a control group before we improve the model."
</details>

### Exercise 3 — read an advert (medium)

The company is invented: *"**Tidewell Clinics — AI Engineer.** You build an assistant that helps our staff to find answers in 40,000 internal documents. You care about quality and measure it. You write clean Python and work closely with our data protection officer. Experience with agents is a plus. Process: call, live coding (60 min), system design (60 min), team."* Mark, translate and choose cards for a 4-week plan. Which three questions do you ask?

<details><summary>Solution</summary>

- **Must:** retrieval over documents, measuring quality, clean Python, data protection. **Plus:** agents.
- **Rounds:** live coding is probably practical Python, but ask. System design will almost surely be "an assistant for internal documents", with access rights and evaluation.
- **Cards:** G1, G2, G3 and F, so the normal 4-week plan. G2 and G3 are the heart of it. If you already know the basics of LLMs, exchange G1 for P1 (coding patterns), because there is a full coding round and the self-test gave you 3 points for G1. This is the exception to the rule "don't touch the core".
- **For the data protection part:** the lesson on [LLM application security](../12-cybersecurity/07-ai-security/01_llm_application_security.ipynb), and the section on [retrieval that respects permissions](../10-system-design/02-case-studies/14_llm_application_platform.md#61-retrieval-that-respects-permissions).
- **Agents:** the recap of one lesson, no more.
- **Questions:** "Is the live coding an algorithm or a practical task? Do the models run in your own data centre or at a provider? How do you measure the quality of answers today?"
</details>

### Exercise 4 — be the interviewer (hard)

The question was: *"How would you predict which deliveries arrive late?"* Here is an answer of a candidate for an ML Engineer position at mid-level:

> "I'd use gradient boosting, because it works well on tables. I'd take all the data, split it randomly 80 to 20, and tune with cross-validation. Features are distance, driver, weather and the actual arrival time. If the accuracy is above 90 %, I'd put it behind an API and retrain it every month."

Write down two pieces of evidence *for* the candidate and four *against*. What would you ask next, to give a fair chance?

<details><summary>Solution</summary>

**For:** a sensible choice of model with a short reason; thinks as far as serving and retraining.

**Against:** the actual arrival time isn't known at the moment of the prediction (leakage); a random split for data with a time order; accuracy, although late deliveries may be rare (if 5 % are late, "always on time" reaches 95 %); no question about the purpose: who does what with the prediction, and how early? Monitoring is missing too.

**Next question:** "When exactly do you make the prediction, and what do you know at that moment?" A good candidate finds the leakage alone, and corrects the split as well. That would change the picture, and it belongs into the notes. An interviewer who only writes "leakage, no" has missed the more interesting half.
</details>

## Recap

- Each round has one question behind it. Answer that one.
- Structured processes collect evidence. Say your reasons aloud.
- Data Scientist: SQL, statistics, case. ML Engineer: coding, ML theory, system design. AI/LLM Engineer: LLM practice, system design, evaluation everywhere.
- Junior solves, mid-level chooses and checks, senior questions the task and prevents a repeat.
- An advert becomes a plan in four steps: mark, translate, rate, choose cards.
- Ask before every round whether AI tools are allowed.

## Go deeper

- [Machine Learning Interviews Book (Chip Huyen)](https://huyenchip.com/ml-interviews-book/) — free; roles, the process from both sides of the table, and many questions.
- [Interview guide for ML engineers (Deliveroo)](https://careers.deliveroo.co.uk/?p=289095) — a real process, described by the company itself.
- [Structured interviews (US Office of Personnel Management)](https://www.opm.gov/policy-data-oversight/assessment-and-selection/structured-interviews/) — how a fair interview is planned and scored. Useful to see the other side.
- [System design: what is expected at each level (Hello Interview)](https://www.hellointerview.com/blog/the-system-design-interview-what-is-expected-at-each-level) — breadth, depth and initiative from mid-level to staff.
- [The Rise of the AI Engineer (Latent Space)](https://www.latent.space/p/ai-engineer) — the essay from June 2023 that helped to spread the job title.
- [Questions to ask your interviewers (Chip Huyen)](https://huyenchip.com/ml-interviews-book/contents/2.3.2-questions-to-ask-your-interviewers.html) — a longer list, sorted by topic.

**Next:** [lesson 03 — Behavioural interviews](03_behavioral_star.md).
