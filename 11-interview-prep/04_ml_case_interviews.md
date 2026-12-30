# ML case interviews — open questions, a clear path, and a decision at the end

**11 · Interview preparation · Lesson 04** · ~150 min · Level: Core · Prerequisites: [A/B testing](../03-math/04-statistics/06_ab_testing.ipynb), [classification metrics](../05-machine-learning/04-evaluation-and-tuning/02_classification_metrics.ipynb), [ML system design](../05-machine-learning/05-practice/05_ml_system_design.ipynb) · updated: 2026-12-30

## What you'll learn

- Recognise the four kinds of case within the first minute, and know what each one tests.
- Use one short framework per kind, with minutes for a round of 35 to 45 minutes.
- Say your thinking aloud, and ask for data so that the answer helps you.
- Follow five cases from the first question to the decision: a metric drop, a metric design, an A/B test, an ML design and an assistant that answers from documents.
- Score yourself with a scorecard, and recover when you are stuck or wrong.

## Big picture

You go to a doctor and say: "I'm tired." A good doctor doesn't prescribe something at once, and doesn't order every test either. They ask a few questions, form a suspicion, choose the test that can confirm or reject it, and then decide.

A case interview works the same way. The question is open on purpose: "Bookings fell by 10 %. What do you do?" There is no single right answer. The interviewer watches **how** you get from a vague sentence to a decision that you can defend.

| | Technical question | Case |
|---|---|---|
| Example | "What is a p-value?" | "We changed the button. Is it better?" |
| Right answer | usually one | several, with reasons |
| Information | complete | missing on purpose; you have to ask |
| Typical failure | you don't know it | you know a lot, but never decide |

The knowledge comes from the other tracks. This guide teaches how to *use* it under time pressure. All companies, people and numbers below are invented. The results are calculated or simulated with code.

## 1. Four kinds of case

```mermaid
flowchart TD
    Q["The interviewer asks<br/>an open question"] --> A{"Did a number change,<br/>and nobody knows why?"}
    A -- yes --> D["METRIC DROP<br/>find the cause"]
    A -- no --> B{"Do they ask<br/>how to measure<br/>success?"}
    B -- yes --> M["METRIC DESIGN<br/>choose the number"]
    B -- no --> C{"Did we change<br/>something, or do we<br/>want to?"}
    C -- yes --> E["EXPERIMENT<br/>prove the effect"]
    C -- no --> F["ML DESIGN<br/>build a system that<br/>predicts or answers"]
```

| Kind | Sounds like | What it tests |
|---|---|---|
| **Metric drop** | "Bookings fell by 10 % since Monday." | splitting a problem, and testing your own ideas |
| **Metric design** | "How do you measure the success of …?" | understanding the product, and seeing side effects |
| **Experiment** | "We changed the button. Is it better?" | statistics that lead to a decision |
| **ML design** | "Build a model that …" | the way from a business goal to a system that runs |

Real questions mix the kinds. An ML design ends with an experiment, and every experiment needs a metric. Name the kind you start with: "I read this as a question about the cause. Later I'd like to talk about how to prevent it."

Where the course teaches the content:

| Kind | Lessons | Questions to practise |
|---|---|---|
| Metric drop | [EDA case study](../04-data-science/10_eda_case_study.ipynb), [groupby](../04-data-science/04_pandas_groupby_and_aggregation.ipynb) | [exploratory analysis](../04-data-science/interview.md#5-exploratory-analysis-and-visualization-lessons-09-11) |
| Metric design | [data science workflow](../04-data-science/01_data_science_workflow.ipynb) | [workflow](../04-data-science/interview.md#1-the-workflow-and-numpy-lessons-01-02) |
| Experiment | [A/B testing](../03-math/04-statistics/06_ab_testing.ipynb) | [A/B testing](../03-math/interview.md#10-ab-testing) |
| ML design | [ML system design](../05-machine-learning/05-practice/05_ml_system_design.ipynb), [recommendations](../10-system-design/02-case-studies/13_ml_system_recommendations.md) | [MLOps and system design](../05-machine-learning/interview.md#8-mlops-system-design-and-projects-practice-lessons-04-06) |
| ML design with an LLM | [RAG evaluation](../07-gen-ai/06-rag/07_rag_evaluation_and_failure_modes.ipynb), [LLM platform](../10-system-design/02-case-studies/14_llm_application_platform.md) | [RAG](../07-gen-ai/interview.md#6-retrieval-augmented-generation-06-rag) |

## 2. One framework per kind

All four kinds share a skeleton: **clarify, structure, go deep, decide, name the risks**. What you do in each step depends on the kind. Remember one short line for each:

- **Metric drop:** Is it real? Where? Why? What now?
- **Metric design:** Goal, behaviour, metric, guardrail.
- **Experiment:** Plan, trust, read, decide.
- **ML design:** Decision, label, baseline, test, operation.

A **guardrail** is a number that must not get worse while you improve another one.

| Step | Minutes | Metric drop | Metric design | Experiment | ML design |
|---|---|---|---|---|---|
| Clarify | 5 | which number, how big, since when, compared with what | what is the goal, and for whom | what changes, and why should it help | which decision; what does an error cost |
| Structure | 5 | a tree of possible causes | the way from goal to behaviour | hypothesis, unit of randomisation, metrics | data, label, baseline, model, test |
| Go deep | 20 | split until one branch explains most of it, then test the cause | compare three or four candidates, add guardrails | sample size; then trust check, effect, interval | label and leakage, baseline, offline metric, online test |
| Decide | 5 | stop the damage, repair, confirm | one main metric and a rule | ship, don't ship, or test again | what to build first, when to stop |
| Name the risks | 5 | what else could explain it | how could people game it | peeking, novelty, influence between groups | drift, feedback loops, harm to people |

The minutes add up to 40. In a shorter round, cut the deep part to 15. In a longer one, give it 25. Never cut the decision. If ten minutes are left, say so yourself: "I have ten minutes. I'll come to a recommendation now."

### What to say aloud

Silence tells the interviewer nothing. These sentences help:

| Moment | Sentence |
|---|---|
| Start | "Let me repeat the question in my own words, to be sure." |
| Before thinking | "I'll take a minute to sort my thoughts." |
| After the structure | "I see three branches. I'd start with the second, because it's the quickest to check. Is that fine for you?" |
| An assumption | "I assume 20,000 visitors a day. Please stop me if that's far off." |
| A result | "Cards are fine, so I rule out this branch." |
| The end | "I recommend X. The strongest reason is Y. I'd change my mind if Z." |

### How to ask for data

"Can I see some data?" is too vague. Name three things: **the table you want, the split, and what each result would mean**.

> "Could I see the bookings by platform, for Monday to Wednesday of this week and last week? If only one platform fell, I suspect a release. If all of them fell, I suspect demand or the tracking."

Now even a "we don't have that" shows your thinking. Ask for one split at a time.

## 3. Case 1: the metric drop

**Haltwell** rents out holiday flats online. It's Thursday morning. *"Bookings have fallen by 10 % since Monday. What do you do?"*

**Minutes 0–5: is it real?**

**You:** Is it the number of bookings or their value? And compared with what?

**Interviewer:** The number. 27,000 from Monday to Wednesday. Last week, the same three days brought 30,000.

**You:** How much do these three days normally vary? And did the definition or the tracking change?

**Interviewer:** The last five weeks were 29,700, 30,400, 29,900, 30,200 and 30,000. The definition is the same. The payment provider sees the same fall.

**You:** Normal weeks stay within about 1 % of their average. So 10 % isn't noise. And the payment provider, a separate system, agrees. I treat the fall as real.

**Minutes 5–10: structure**

**You:** Bookings are visits times the share of visits that end in a booking. First I check which of the two fell. Then I split by platform, country and payment method. If everything fell equally, I think of demand, season or prices. If one platform fell, I think of a release. Could I see visits, bookings and the payment step by platform?

| Last week → this week | Web | iOS | Android |
|---|---|---|---|
| Visits | 200,000 → 199,000 | 120,000 → 119,400 | 110,000 → 109,600 |
| Bookings | 13,500 → 13,440 | 9,100 → 9,060 | 7,400 → 4,500 |
| Payments that succeed | 90.0 % → 90.0 % | 91.9 % → 92.0 % | 88.1 % → 53.8 % |

**Minutes 10–25: where, and why?**

A few lines show how much each platform contributes to the drop:

```python
last = {"Web": 13_500, "iOS": 9_100, "Android": 7_400}
now = {"Web": 13_440, "iOS": 9_060, "Android": 4_500}

drop = sum(now.values()) - sum(last.values())
print(f"total {drop:+,d} ({drop / sum(last.values()):+.1%})")
for name in last:
    change = now[name] - last[name]
    print(f"{name:8s}{change:+7,d} ({change / last[name]:+6.1%})  {change / drop:4.0%} of the drop")
```

```text
total -3,000 (-10.0%)
Web         -60 ( -0.4%)    2% of the drop
iOS         -40 ( -0.4%)    1% of the drop
Android  -2,900 (-39.2%)   97% of the drop
```

**You:** Visits fell by only 0.5 %, so demand isn't the reason. Android explains 97 % of the drop, and the broken step is the payment. What changed there, and which payment methods are affected?

**Interviewer:** Version 8.4 of the Android app came out on Sunday evening. Cards: 4,360 of 4,900 attempts were paid last week, and 4,330 of 4,870 this week. Wallet: 3,040 of 3,500 last week, and 170 of 3,500 this week.

**You:** Cards are stable at 89 %. The wallet fell from 87 % to 5 %. My hypothesis is that version 8.4 breaks the wallet. If I'm right, the wallet still works in the old version. Can we split this week's wallet payments by version?

**Interviewer:** Version 8.3: 170 of 196 paid. Version 8.4: 0 of 3,304.

**You:** That fits. Same days, same payment method, and only the version differs.

```mermaid
flowchart TD
    R["Bookings<br/>-3,000"] --> V["Visits -0.5 %<br/>ruled out"]
    R --> P["Share that books<br/>fell"]
    P --> W["Web and iOS<br/>-100, ruled out"]
    P --> A["Android<br/>-2,900"]
    A --> C["Cards 89 % to 89 %<br/>ruled out"]
    A --> L["Wallet<br/>87 % to 5 %"]
    L --> O["Version 8.3<br/>170 of 196 paid"]
    L --> N["Version 8.4<br/>0 of 3,304 paid"]
```

**Minutes 25–40: decide, and name the risks**

**You:** Today, we hide the wallet button in version 8.4 with a remote switch. If there is none, we stop the rollout and release a repaired version. The fault costs about 957 bookings a day: 3,500 × 86.9 % − 170, divided by three days. Tomorrow, the Android payment step should be back near 88 %. If it isn't, my explanation is incomplete.

**You:** Two risks. Some of these customers may still book by card or on the web, so the true loss is smaller. And our alarm looked only at the total. I'd add an alarm per platform and payment method, and release new versions to 5 % of the users first.

**Why this works:** each split removes a branch. The hypothesis was tested with data that could have *disproved* it. And the answer ends with an action and a number that will show whether the action worked.

## 4. Case 2: the metric design

**Lingofern** teaches languages. It plans spoken conversations with a voice assistant. *"How do you measure whether this is a success?"*

**Minutes 0–5: goal.** Ask why the feature exists. The interviewer says: "Many learners stop after a month. They can read, but they don't dare to speak." So the goal isn't "people use the voice assistant". The goal is that **people keep learning, because they make progress in speaking**. The business goal behind it is subscriptions at €9.99 a month.

**Minutes 5–10: behaviour.** Draw the chain: tries a conversation → finishes it → speaks more often → still learns after four weeks → subscribes. Early links react fast but say little. Late links matter but react slowly.

**Minutes 10–20: candidates.** Success will be tested on new learners, half with the feature and half without. Each group gets 20,000 new learners a week. The sample sizes are for a significance level of 5 % and a power of 80 %.

| Candidate | Change to detect | Learners per group | Weeks to collect them | Judgement |
|---|---|---|---|---|
| Conversations started | – | – | – | the group without the feature can't start one, so there is no comparison |
| **Learned on 3 or more days in week 4** | 24 % → 25 % | 29,034 | 1.5 | close to the goal, and fast enough |
| Subscribed within 30 days | 3.0 % → 3.15 % | 207,936 | 10.4 | what the company wants, but slow |
| Revenue per learner | €0.90 + 5 %, standard deviation €8 | 496,127 | 24.8 | very noisy |

(Add the four weeks of waiting until the last learner reaches the end of week 4.)

**Say it:** "I choose the learning habit in week 4 as the main metric. I'd check in old data whether learners with this habit subscribe more often. That is only a correlation, so subscriptions remain my slow second check."

**Minutes 20–30: guardrails and gaming.**

| Guardrail | Why |
|---|---|
| Normal lessons finished per learner | the voice feature shouldn't just replace them |
| Voice cost per speaking learner, at most €1.50 a month | 3 conversations × 9 minutes a week at an assumed €0.012 per minute is €1.40 a month, 14 % of the price |
| Reports of wrong or offensive replies | a language teacher must be correct and polite |
| Failed speech recognition, by first language | an average can hide that the feature fails for one accent |

How could a team game the main metric without helping anybody? If "learned" means "opened the app", a daily push message is enough. So a learning day counts only with a **finished exercise**.

**Minutes 30–40: the rule, before the data arrive.** "We ship if the habit rises by at least 1 point, its interval stays above zero, and no guardrail crosses its limit. If only the number of conversations looks good, it isn't a success." The risk to name: week 4 is still early. The first curiosity may last that long, so I'd look again after three months.

**Why this works:** the metric comes from the goal and not from the feature. It has a price in weeks. And the rule exists before anybody can fall in love with a result.

## 5. Case 3: the A/B test

**Kettlecart** sells kitchen tools online. *"We have a new product page with a large buy button that stays on the screen. Is it better?"*

**Minutes 0–12: plan**

**You:** How many people see a product page, how many of them order, and which gain would be worth the work?

**Interviewer:** 22,000 visitors a day, and 4.0 % of them order. A gain of 5 % more orders would be worth it.

**You:** So I must be able to see a change from 4.0 % to 4.2 %. I assign visitors at random, not page views, so that everybody sees one version and counts once. In other words, the visitor is my **unit of randomisation**. The main metric is the share of visitors who order. Guardrails are returned orders, basket value and loading time. For 5 % significance and 80 % power I need 154,302 visitors per group. That is 14 days, which covers two weekends.

**Minute 12: the temptation**

**Interviewer:** It's day 4. The product manager writes: "44,000 visitors per group, 1,760 orders against 1,885. That's +7 % with p = 0.034. Can we stop?"

**You:** No. The plan was one look after 14 days. If we look every day and stop at the first p below 0.05, we find "winners" where there is nothing. I simulated 20,000 tests **without any effect**: with one look, 5 % were significant. With 14 daily looks, 22 % were. Before day 14 I only stop for damage, such as errors or a crash in orders.

This is **peeking**. If a team wants to look early, it needs a plan with stricter limits; see the [peeking section](../03-math/04-statistics/06_ab_testing.ipynb).

**Minutes 15–22: trust**

**Interviewer:** Day 14. The old page had 154,300 visitors, the new one 151,900. Orders are up by 7 %.

**You:** I don't read the orders yet. We planned equal groups, and 2,400 visitors are missing. Could that be chance?

```python
from math import ceil

from scipy import stats

p1, p2 = 0.040, 0.042                                        # today, and the smallest gain worth it
z = stats.norm.ppf(0.975) + stats.norm.ppf(0.80)             # 5 % significance, 80 % power
n = ceil(z**2 * (p1 * (1 - p1) + p2 * (1 - p2)) / (p2 - p1) ** 2)
print(f"visitors per group: {n:,}, days: {2 * n / 22_000:.1f}")

for name, groups in {"first run": [154_300, 151_900], "second run": [154_300, 153_700]}.items():
    print(f"{name}: p-value for equal groups = {stats.chisquare(groups).pvalue:.6f}")
```

```text
visitors per group: 154,302, days: 14.0
first run: p-value for equal groups = 0.000014
second run: p-value for equal groups = 0.279642
```

**You:** Hardly. This is a **sample ratio mismatch**. Visitors disappear from one group, and probably not at random. The result can't be used, however nice it looks. I'd look for redirects, bots and errors that happen before the visit is logged.

**Interviewer:** The new page crashed on old phones before the visit was logged.

**You:** People with old phones may order less often. Without them, the new group looks better than it is. We repair the page and repeat the test with a new random split. We don't correct the old numbers.

**Minutes 22–32: read**

**Interviewer:** The second run has 154,300 and 153,700 visitors. The guardrails didn't move.

| Visitors | Old page | New page | Relative change | 95 % interval | p-value |
|---|---|---|---|---|---|
| All | 4.02 % | 4.27 % | **+6.3 %** | +2.8 % to +9.8 % | 0.0004 |
| New to the shop | 3.53 % | 3.63 % | +3.0 % | −1.8 % to +7.8 % | 0.21 |
| Returning | 4.76 % | 5.23 % | +9.9 % | +4.8 % to +15.0 % | 0.0001 |

**You:** The groups are balanced, and the gain is clear. But most of it comes from returning visitors. They know the old page, so part of their reaction may be curiosity. This is the **novelty effect**, and it fades. New visitors can't be surprised by a change. Their +3 % may be closer to the lasting effect. I'm careful here: the difference between the two groups has p = 0.055. It's a hint, not a proof.

**Minutes 32–40: decide**

**You:** I'd ship it to 90 % and keep the old page for 10 % of the visitors for eight weeks. In the business case I'd use +3 %, not +6.3 %. That is about 27 extra orders a day. At a margin of €11, it's roughly €106,000 a year instead of €224,000. If that is still worth the work, the decision doesn't depend on the open question.

**You:** One limit: with 10 % on the old page, we can only detect a lasting change of about 4 %. If the truth is +3 %, we may not be able to prove it.

**Why this works:** plan, trust, read, decide, in this order. The candidate rejects two attractive results before they accept a smaller one.

## 6. Case 4: the ML design

**Brightmolar** runs dental clinics. *"Build a model that reduces missed appointments."*

**Minutes 0–7: decision and cost.** A model alone reduces nothing. Ask what happens with the prediction. The answers: a member of staff calls the patient the day before. There is time for 50 calls a day. There are 334 appointments a day, and 11.4 % are missed. Today, staff call people who have missed an appointment before. A call costs about €3. An empty slot costs €60. The clinics *believe* that a call prevents 35 % of the misses.

So a call is worth it if risk × 35 % × €60 is more than €3:

```python
cost, saved = 3, 60
for effect in (0.35, 0.20):
    limit = cost / (effect * saved)
    per_day = 50 * (0.257 * effect * saved - cost)       # 25.7 % of the 50 people called would miss
    print(f"a call prevents {effect:.0%}: call above {limit:.1%} risk, gain {per_day:.0f} euros a day")
```

```text
a call prevents 35%: call above 14.3% risk, gain 120 euros a day
a call prevents 20%: call above 25.0% risk, gain 4 euros a day
```

(The 25.7 % comes from the model below.) Keep the second line in mind. It decides the case.

**Minutes 7–15: label and leakage.** The label is "didn't come, and didn't cancel at least 24 hours before". It's known on the same evening, which is a gift. Three traps:

- **Leakage.** The column `notes` looks great. But staff write many notes *after* a missed appointment. With it, the ROC-AUC jumps from 0.69 to 0.89, and none of that survives in reality. The rule: use only what is known at the moment of the call list, the evening before.
- **The old calls change the label.** Patients who were called came *because* of the call, so they look harmless in the data. Store every call as its own column.
- **Time.** Train on the first 240 days, leave a gap of 10 days, and test on the last 50 days. A random split would mix the future into the training.

**Minutes 15–25: baseline first.** All methods choose 50 people a day on the test days:

| Method | Precision (would really miss) | Recall (share of all misses) | Gain per day |
|---|---|---|---|
| Today's rule: missed before | 15.6 % | 20.6 % | €14 |
| **Logistic regression** | 25.7 % | 33.8 % | **€120** |
| Gradient boosting | 25.0 % | 32.9 % | €112 |
| Gradient boosting with `notes` | 51.8 % | 68.1 % | €394, a fantasy |

**Say it:** "I take the logistic regression. It's as good as boosting here, and the clinic can understand it. The probabilities are honest too: in the riskiest tenth it predicts 28.0 %, and 28.6 % really missed. I need that, because my limit is a probability."

**Minutes 25–33: online test.** The obvious test compares today's rule with the model, and looks at *all* appointments. The missed share would be 10.6 % with the rule and 10.1 % with the model. To see that, we need 51,763 appointments per group, or **310 days**. Too long.

The better question is: *what are we least sure about?* Not the order of the list, because the offline test showed it. It's the effect of the call. So take the 50 riskiest patients each day, and decide at random who is called. The miss rate should fall from 25.7 % to 16.7 %. To see whether calls help at all, we need 321 people per group, or **13 days**. That isn't the whole answer, because a call must prevent at least 3 ÷ (0.257 × 60) = 19.5 % of the misses to pay for itself. To show that it's above this limit, we need about 1,624 people per group, or 65 days. That is still far less than 310. If the effect is near 20 %, we stop.

**Minutes 33–40: operation and risks.** A job each evening writes the call list. If it fails, staff use the old rule. We watch the miss rate, the probabilities against reality, and the share of calls really made. We keep a small random group without calls, or the model slowly learns from its own effect.

Money: €120 × 250 working days is about €30,000 a year. A small job is fine, a new platform isn't. And one limit for people: the score is for *helping* (a call, another time). It must not be used to double-book patients or to refuse them. Risk often follows age, money or illness.

**Why this works:** the cost of errors comes first and returns in every step. The candidate finds the weakest assumption and designs the cheapest test for it.

## 7. Case 5: the assistant that answers from documents

**Quillbrook** is an insurance company. *"Our 900 support agents search 14,000 pages of rules. Build an assistant that answers their questions."*

**Minutes 0–7: decision and cost**

**You:** Who reads the answer: the agent, or the customer? And what does a wrong answer cost?

**Interviewer:** Start with the agents. There are 12,000 questions a day. An agent needs about three minutes less when the answer is there. A wrong answer that reaches a customer costs us about €30 on average.

**You:** At €0.60 per minute, a right answer saves €1.80. The unnoticed wrong answer costs €30. One mistake eats the gain of almost 17 right answers. So "I didn't find it" must be a normal answer, and it costs us nothing extra.

**Minutes 7–12: baseline.** Search plus a language model that may use only the passages found, with a link to each source. (That's RAG; the [RAG section](../07-gen-ai/06-rag/01_why_rag.ipynb) explains it.) Agents see the passage next to the answer.

**Minutes 12–25: evaluation**

**You:** I'd collect 400 real questions from support, with answers checked by experts. For 40 of them the documents contain *no* answer. That part is often forgotten.

| Result on 400 questions | Version 1 | Version 2 |
|---|---|---|
| Right answer | 300 | 318 |
| Wrong answer | 32 | 14 |
| "Not found", although it's there | 28 | 28 |
| No answer exists, and it says so | 22 | 36 |
| No answer exists, and it invents one | 18 | 4 |
| **Right among the answers given** | 300 of 350 = **85.7 %** | 318 of 336 = **94.6 %** |
| 95 % interval | 81.7 % to 89.0 % | 91.7 % to 96.6 % |

**You:** I read all 50 bad answers of version 1 before I change anything. In 27, the search found the wrong passage. In 18, no answer existed. Only in 5 did the model misread the right passage. So a bigger model isn't the first step. Version 2 gets keyword search next to the vector search, a filter for outdated rules, and a check that every sentence has support in a passage.

**You:** Both versions got the same questions, so I compare them in pairs: 45 results got better and 13 got worse. McNemar's test asks whether 45 against 13 could be a coin toss. The answer is p = 0.00003, so the gain is real.

**Minutes 25–33: is it good enough?**

```python
def right_share_needed(gain, loss):
    return loss / (loss + gain)

gain = 3 * 0.60                         # minutes saved x cost per minute
direct = 30                             # the wrong answer goes straight to the customer
checked = 0.2 * 30 + 0.8 * 2 * 0.60     # the agent notices 80 % of the errors and loses 2 minutes
print(f"straight to the customer: {right_share_needed(gain, direct):.1%} must be right")
print(f"checked by an agent:      {right_share_needed(gain, checked):.1%} must be right")
```

```text
straight to the customer: 94.3% must be right
checked by an agent:      79.5% must be right
```

**You:** For agents, version 2 is good enough. Even the lower end of the interval, 91.7 %, is above 79.5 %. For customers it isn't: 94.6 % is just above the limit, but the interval goes well below it. If the true value were 97 %, I'd need about 500 *answered* test questions to show that it's above 94.3 %. And the 80 % is an assumption, so I'd measure it in the pilot.

**Minutes 33–40: cost, operation, decision**

**You:** One question needs about 4,500 tokens of input and 250 of output. With *assumed* prices of €3 and €15 per million tokens, that's 1.7 cents, or €207 a day. The agents' time is worth far more: 84 % of the questions get an answer, and each answer brings about €1.33 after errors. That's about €13,400 a day. So quality comes first here, and cheaper models can wait.

**You:** I'd start with 50 agents for four weeks. Every week, experts check 200 random answers. We also watch the share of "not found", the clicks on sources, and the age of the documents. My biggest risk is habit: after a month of good answers, agents stop checking. Then the 80 % falls, and the whole calculation with it.

**Why this works:** "good enough" gets a number that comes from money. The errors are read and counted before anything is improved. And the first launch goes to people who can catch mistakes.

## 8. How interviewers score a case

Companies use their own forms. This one is an **example**, made for this course. Use it for your practice cases.

| | 1 · Not yet | 2 · Partly | 3 · Solid | 4 · Strong |
|---|---|---|---|---|
| **Clarify** | starts to solve at once | asks many questions without a plan | asks for goal, size and definition | finds the unclear point that changes the task |
| **Structure** | jumps between ideas | has a list, but forgets it | names branches and follows them | orders them by effect and effort, and rules out branches aloud |
| **Depth** | terms without meaning | right method, gaps when asked | correct method and correct numbers | finds the weakest assumption and tests it |
| **Decision** | "it depends" | decides only when asked | recommends, with a reason | recommends, with a number and with what would change it |
| **Communication** | hard to follow | clear, but a monologue | thinks aloud, checks in | takes hints up at once, and corrects mistakes openly |

Add the points: 5 to 20. A useful goal for practice is **15, with no 1**. A brilliant model doesn't replace a decision.

**Typical follow-ups:**

- "The number is only half as big. Does your recommendation change?"
- "You get one engineer and two weeks. What do you build?"
- "Your test shows no effect. What now?"
- "Who could be harmed by this?"

### When you are stuck

1. **Say where you are.** "I've excluded demand and tracking. I'm not sure how to split further."
2. **Go one level up.** Return to your tree and take the next branch.
3. **Try an extreme.** What if the effect were zero? What if there were a single customer?
4. **Ask for one thing,** and say what you would do with it.

A hint isn't a punishment. Take it, use it, and go on.

### When you were wrong

Correct yourself at once and in one sentence: "I said 97 % of the users are affected. That's wrong: it's 97 % *of the drop*. So the next step changes." Noticing your own mistake is a good sign, not a bad one. Don't defend a wrong number, and don't apologise for five minutes.

## Visualize it

The order in which to read any finished experiment. Each question can end the reading:

```mermaid
flowchart TD
    A["The planned end<br/>is reached"] --> B{"Are the group sizes<br/>as planned?"}
    B -- no --> X["Stop. Find the fault,<br/>repeat the test"]
    B -- yes --> C{"Is the interval of the<br/>main metric above zero?"}
    C -- no --> Y["Don't claim a win.<br/>Is the interval still wide?"]
    C -- yes --> D{"Are all guardrails<br/>inside their limits?"}
    D -- no --> Z["The product owner decides<br/>about the trade-off"]
    D -- yes --> E{"Is the gain similar for new<br/>and returning users?"}
    E -- no --> F["Ship, plan with the smaller<br/>number, keep a small group<br/>on the old version"]
    E -- yes --> G["Ship"]
```

**Reading the diagram:** the exciting question, "did it win?", comes second. Kettlecart's first test ended at the first question. Its second test went down to the last one.

## Common mistakes

- **Solving before clarifying.** You feel pressure to be fast → repeat the question and ask for goal, size and definition first.
- **Reciting a framework.** Five headings without content sound learned by heart → use the short line, and fill it with *this* company.
- **Explaining without testing.** The release on Sunday is a suspicion, not a cause → ask which data would prove you wrong.
- **Starting with the biggest model.** It sounds impressive → start with today's rule and a simple baseline. Then show what more effort brings.
- **Forgetting the action.** A good AUC doesn't fill an empty slot → say who does what with the prediction, and what an error costs.
- **Numbers without a unit or an origin.** "It's about 5 percent" → 5 % of what, and measured or assumed?
- **Ending with "it depends".** It does → so choose the more likely case, decide for it, and say what would change your mind.

## Interview corner

**Q1. You know nothing about the industry in the case. What do you do?**

<details><summary>Answer</summary>

Say it, and ask for the one thing you need: "I don't know the insurance business. How does the company earn money with this product?" Then use what is the same everywhere: a number of people, a share that does something, and a value per action. Many interviewers want to see how you learn something new. Pretending is the only bad answer.
</details>

**Q2. The interviewer says: "Just assume something." How do you choose a number?**

<details><summary>Answer</summary>

Take a round number, say where it comes from, and say how much depends on it. "I assume that 3 % of the visitors buy. If it were 1 %, I'd need about three times as many visitors for the same relative gain." Write assumptions in a corner of the board. At the end, name the one that you would check first.
</details>

**Q3. The result of a test is p = 0.06. Do you ship?**

<details><summary>Answer</summary>

Don't change the rule after the fact. By the rule, the effect isn't proven. Then look at the interval: does it contain gains that matter, and losses that hurt? If the change is cheap and easy to undo, and the losses inside the interval are small, shipping can be a reasonable *business* decision. Call it that, and not "almost significant". If much depends on it, plan a new and larger test.
</details>

**Q4. The interviewer disagrees with you. Do you give in?**

<details><summary>Answer</summary>

First find out what the objection is: a new fact, or a different judgement? A new fact changes the answer, so use it: "Then my second branch becomes more likely." With a different judgement, repeat your reason once and name what would convince you. Giving in without a reason looks as weak as being stubborn.
</details>

## Exercises

Six more cases. For each one: set a timer for **35 minutes**, speak aloud, and record yourself. Read the hint only when you are stuck. Then compare with the outline, and give yourself points with the scorecard of section 8. The outlines are one good way, not the only one.

### Exercise 1 — a rising number (easy)

*"Our average order value rose by 9 % this month. The team is celebrating. Should we?"*

**Hint:** an average is a fraction. What happened to the bottom of the fraction?

<details><summary>Solution</summary>

**Kind:** a metric drop in disguise. **Clarify:** average = revenue ÷ orders. Ask for both.

Example numbers: 6,000 small orders at €20 and 4,000 large ones at €70 last month. This month there are only 4,500 small orders, and the large ones are unchanged.

| | Orders | Revenue | Average |
|---|---|---|---|
| Last month | 10,000 | €400,000 | €40.00 |
| This month | 8,500 | €370,000 | €43.53 |

The average rose by 8.8 %, and the revenue **fell** by 7.5 %. Nobody buys more. Small orders disappeared. **Go deep:** why? A new minimum order value, higher delivery fees, a campaign that ended? Split by order size, by channel and by new or returning customers. **Decide:** report revenue and number of orders next to every average. **Risk:** small orders may be first orders of future regular customers.
</details>

### Exercise 2 — better everywhere, worse in total (medium)

*"Conversion went up in both of our countries. But the total went down. Is the dashboard broken?"*

**Hint:** ask for the number of visitors, not only for the rates.

<details><summary>Solution</summary>

**Kind:** metric drop. The dashboard can be right.

| | Country A | Country B | Total |
|---|---|---|---|
| Before | 80,000 visitors, 5.0 % | 20,000 visitors, 2.0 % | 4,400 of 100,000 = 4.40 % |
| After | 80,000 visitors, 5.1 % | 60,000 visitors, 2.2 % | 5,400 of 140,000 = 3.86 % |

Country B converts less, and its share of the visitors rose from 20 % to 43 %. The **mix** changed, and the total rate follows the mix. This is [Simpson's paradox](../03-math/interview.md#11-regression). **Decide:** nothing is broken, and there are 1,000 more orders. Report rates per country, and a total with a fixed mix. **Next question:** where do the 40,000 new visitors come from, what did they cost, and are they worth it?
</details>

### Exercise 3 — the help pages (medium)

*"How do you measure whether the search on our help pages is good?"*

**Hint:** a person who leaves after one page may be very happy or very angry.

<details><summary>Solution</summary>

**Kind:** metric design. **Goal:** people solve their problem without waiting for support. **Behaviour:** search → open a page → problem solved → no contact with support.

**Candidates:** clicks per search are ambiguous, because many clicks can mean that nothing fits. Time on the page is ambiguous too. **Main metric:** the share of searches that are *not* followed by a second search on the same topic or by a contact with support within 24 hours. **Check it** with a small question, "Did this solve your problem?", for a random 2 % of the searches.

**Guardrails:** satisfaction, share of searches with no result, loading time, and the visibility of the contact button. **Gaming:** hide the contact button, and the metric looks wonderful. That's why the button is a guardrail. **Rule:** ship if the share rises by at least 1 point and the satisfaction doesn't fall.
</details>

### Exercise 4 — a bonus for couriers (hard)

*"We want to pay couriers a bonus when it rains. Does it make deliveries faster? How do you test it?"*

**Hint:** couriers with and without a bonus work in the same streets.

<details><summary>Solution</summary>

**Kind:** experiment. **The trap:** assigning each courier at random doesn't work. Couriers with a bonus take orders away from those without. The groups influence each other, and the measured effect is too large.

**Plan:** a **switchback** test. The whole city gets the bonus or not, and chance decides for each time slot. With 6 cities, 14 rainy days and 12 slots of two hours, that's 1,008 units. Analyse *slots*, not orders. Neighbouring slots are similar, so the real information is smaller than 1,008. Leave out the first minutes of each slot, because the old rule still has an effect. **Main metric:** share of orders delivered on time. **Guardrails:** cost per order, accidents (a bonus in the rain can make people drive too fast), and pay of the couriers.

**Decide** with money: the bonus per slot against the value of more punctual orders. **Risk:** couriers may wait for rain and work less on dry days. A longer test per city would show it. More about such designs is in the [A/B testing lesson](../03-math/04-statistics/06_ab_testing.ipynb).
</details>

### Exercise 5 — how many loaves? (hard)

*"We have 80 bakeries. Build a model that says how many loaves each of them should bake."* A loaf sells for €2.40 and costs €0.70. What is left in the evening brings €0.10.

**Hint:** is a loaf too many as bad as a loaf too few?

<details><summary>Solution</summary>

**Kind:** ML design. **Cost of errors:** one loaf too few loses 2.40 − 0.70 = €1.70. One too many loses 0.70 − 0.10 = €0.60. So bake until the chance of selling the next loaf falls to 0.60 ÷ (1.70 + 0.60). In other words, choose the amount that covers the demand on 1.70 ÷ 2.30 = **73.9 %** of the days. That is a **quantile** of the demand, not its average.

Example: demand is 120 on average, with a standard deviation of 25, roughly normal. The best amount is about **136**. In a simulation it earns €185.35 a day, against €181.07 with 120.

**Label trap:** on days when the bread was sold out, the sales show less than the demand. Mark these days, and use the time of the last sale. **Baseline:** the same weekday of last week, or the mean of the last four. **Model:** gradient boosting with a quantile loss; features are weekday, holidays, weather *forecast* (not the measured weather) and shop. **Offline:** walk forward in time, and measure euros per day. **Online:** 40 shops with the model, 40 without. **Risks:** more bread thrown away is also a question of values.
</details>

### Exercise 6 — 40,000 invoices (hard)

*"People type 40,000 invoices a month into our system. Can a language model do this?"* A person needs 4 minutes at €0.60. A wrong booking costs about €25.

**Hint:** the choice isn't "all or nothing". Which invoices would you let through?

<details><summary>Solution</summary>

**Kind:** ML design with an LLM. **Decision:** for each invoice, book automatically or show it to a person. **Today:** 40,000 × €2.40 = **€96,000** a month (ignoring people's own errors, which you should measure too).

| Automatic | Errors among them | Cost per month |
|---|---|---|
| 100 % | 6 % | €60,000 |
| 90 % | 3 % | €36,600 |
| 70 % | 1 % | **€35,800** |

(The error rates are an example. Cost = manual part × €2.40 + automatic part × errors × €25. The model's price is left out.) Automating *more* isn't cheaper from some point on.

**How to choose the invoices:** checks that need no AI. Does the sum of the lines equal the total? Is the supplier known? Is the bank account the same as last time? A model's own "I'm sure" is a weak signal until you have compared it with real errors. **Evaluation:** 1,000 invoices with known values, measured per field, because a wrong amount is worse than a wrong date. **Risk:** a changed bank account may be fraud, so a person always checks it. Text inside an invoice is data, never an instruction to the model ([prompt injection](../07-gen-ai/05-prompting-and-evaluation/03_hallucinations_safety_and_guardrails.ipynb)). **Start:** two weeks in which the model only suggests, and people decide.
</details>

## Recap

- Four kinds: metric drop, metric design, experiment, ML design. Name the kind aloud.
- One skeleton: clarify, structure, go deep, decide, name the risks. Protect the last ten minutes.
- Ask for data with a purpose: which table, which split, and what each result would mean.
- A cause is found when you tested it with data that could have disproved it.
- Experiments: plan, trust, read, decide. Check the group sizes before you look at the result.
- ML design starts with the cost of an error, and ends with an action by a person or a system.
- "Good enough" is a number. Calculate it from gain and loss.
- Finish with a recommendation, its strongest reason, and what would change your mind.

## Go deeper

- [Introduction to Machine Learning Interviews (Chip Huyen)](https://huyenchip.com/ml-interviews-book/) — a free book about the roles, the process and many questions.
- [Rules of Machine Learning (Martin Zinkevich, Google)](https://developers.google.com/machine-learning/guides/rules-of-ml) — 43 rules; the first ones explain why you start without ML.
- [Trustworthy Online Controlled Experiments (Kohavi, Tang, Xu)](https://experimentguide.com/) — the site of the standard book on A/B tests.
- [Sample ratio mismatch: a taxonomy of causes (Lukas Vermeer)](https://www.lukasvermeer.nl/srm/docs/causes/) — where visitors get lost, from the authors of the KDD 2019 paper.
- [Measuring the User Experience on a Large Scale (Google, 2010)](https://research.google/pubs/measuring-the-user-experience-on-a-large-scale-user-centered-metrics-for-web-applications/) — the HEART framework, for the way from goals to metrics.
- [Ragas: Automated Evaluation of Retrieval Augmented Generation](https://arxiv.org/abs/2309.15217) — ideas for measuring answers from documents.

**Next:** [lesson 05 — Take-home assignments](05_take_home_assignments.md).
