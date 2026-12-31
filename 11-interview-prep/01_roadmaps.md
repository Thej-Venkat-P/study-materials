# Roadmaps — a study plan that fits into your real weeks

**11 · Interview preparation · Lesson 01** · ~50 min · Level: Core · Prerequisites: none · updated: 2026-12-30

> **How to use this page:** do the self-test in section 1, find your table in section 3, and start with the Monday line in section 4. Everything else you read when you need it.

## What you'll learn

- Find out in one hour which plan fits you, and where you start.
- Follow a plan of 4, 8 or 12 weeks for a Data Scientist, an ML Engineer or an AI/LLM Engineer.
- Say why something is *not* in your plan, and feel fine about it.
- Exchange parts when a job advert asks for something else.
- Rescue a plan after a bad week, and keep the last seven days calm.

## Big picture

Think of packing for a trip. You own a full wardrobe, but the suitcase has a fixed size. Nobody packs the whole wardrobe. You look at the weather and the plans, and you choose.

This course is the wardrobe. Its lessons add up to about 650 hours. If you study 12 hours a week, that is more than a year. The longest plan on this page has 144 hours, and only 62 to 66 of them are lessons. So every plan here is a **selection**: about 3 % of the lesson time in 4 weeks, 6 % in 8 weeks, 10 % in 12 weeks.

That sounds little. But an interview doesn't test how much you have read. It tests what you can explain, write and decide in 45 minutes, while somebody is watching. That is why more than half of each plan is something other than new lessons.

| Plan | Fits when | What you can expect |
|---|---|---|
| **4 weeks** | you did most of this before, and it has become rusty | the core rounds of one role are solid, with gaps at the edges |
| **8 weeks** | you know the basics, but whole topics are missing | each typical round of the role is prepared once |
| **12 weeks** | you start almost from zero in interview topics, or you change roles | the same, plus depth, plus time to forget and repeat |

A 4-week plan is a repair, not a course. If the self-test says 12 weeks and the interview is in four, take the 4-week plan anyway. Just know that it is a compromise.

## 1. Self-test: one hour, six tasks

Find the six tasks with a mark in the column of your role. Work with paper and a timer. Take 6 minutes per task, and 25 minutes for the coding problem. Speak aloud. Then open the answer in the question bank and give yourself points.

| # | Task | Compare with | DS | MLE | AI | Weak? Start with |
|---|---|---|---|---|---|---|
| 1 | Write the SQL for the top 3 products per category. | [SQL bank, Q20](../02-core-cs/01-databases/interview.md#3-window-functions-and-analytics) | ● | | | [S1](#s1--sql-under-time-pressure) |
| 2 | Plan an A/B test for a new checkout page. | [Math bank, Q41](../03-math/interview.md#10-ab-testing) | ● | | | [T1](#t1--tests-and-experiments) |
| 3 | 1 in 1,000 people is ill, the test is 99 % right in both directions, and your result is positive. How worried are you? | [Math bank, Q10](../03-math/interview.md#3-probability-and-bayes-rule) | ● | | | [T2](#t2--probability) |
| 4 | Bagging or boosting: what is the difference, and when do you take which? | [ML bank, Q17](../05-machine-learning/interview.md#3-trees-ensembles-and-boosting-supervised-lessons-04-06) | ● | ● | | [M1](#m1--the-core-of-machine-learning), [M2](#m2--trees-and-honest-validation) |
| 5 | When is accuracy a bad metric? ROC-AUC or PR-AUC? | [ML bank, Q34 and Q35](../05-machine-learning/interview.md#6-evaluation-and-tuning-evaluation-and-tuning-lessons-01-06) | ● | ● | ● | [M1](#m1--the-core-of-machine-learning) |
| 6 | Solve [LC 209](https://leetcode.com/problems/minimum-size-subarray-sum/) (Medium) in 25 minutes, and state the cost. | [Sliding window](../08-dsa/05_sliding_window.ipynb) | ● | ● | ● | [P1](#p1--coding-patterns-1-arrays-and-strings) |
| 7 | Write the formula of scaled dot-product attention. Why the division? | [Deep learning bank, Q37](../06-deep-learning/interview.md#7-attention-and-transformers-lessons-14-15) | | ● | ● | [N2](#n2--attention-and-transformers), [G1](#g1--how-a-language-model-answers) |
| 8 | Design a fraud detection: which decisions matter most? | [ML bank, Q58](../05-machine-learning/interview.md#8-mlops-system-design-and-projects-practice-lessons-04-06) | | ● | | [E1](#e1--machine-learning-in-production) |
| 9 | Data drift or concept drift: how do you notice each one? | [ML bank, Q54](../05-machine-learning/interview.md#8-mlops-system-design-and-projects-practice-lessons-04-06) | | ● | | [E1](#e1--machine-learning-in-production) |
| 10 | A RAG assistant gives a wrong answer. How do you find the cause? | [Gen AI bank, Q50](../07-gen-ai/interview.md#6-retrieval-augmented-generation-06-rag) | | | ● | [G2](#g2--rag-that-you-can-defend) |
| 11 | How does function calling work from end to end? | [Gen AI bank, Q54](../07-gen-ai/interview.md#7-agents-07-agents) | | | ● | [G3](#g3--evaluate-use-tools-design) |
| 12 | Define TTFT and TPOT. Which one matters most? | [Gen AI bank, Q31](../07-gen-ai/interview.md#4-inference-and-serving-04-inference-and-serving) | | | ● | [G5](#g5--speed-and-cost) |

**Points:** 0 = no idea · 1 = I understood the answer when I read it · 2 = my answer was right in the main points · 3 = right, and I could also answer "and what if …?". This is the scale of the [progress tracker](07_progress_tracker_template.md#2-one-number-per-lesson), so you can copy the numbers.

```mermaid
flowchart TD
    A["Self-test: 6 tasks,<br/>0 to 18 points"] --> B{"Can you read a Python<br/>function and a SQL join?"}
    B -->|"no"| C["Foundations first,<br/>then test again"]
    B -->|"yes"| D{"How many points?"}
    D -->|"13 to 18"| E["4-week plan"]
    D -->|"7 to 12"| F["8-week plan"]
    D -->|"0 to 6"| G["12-week plan"]
```

**Reading the diagram:** the first question is a gate. Without basic Python and SQL, every plan here will hurt. The limits 7 and 13 are a rule of thumb for this course, not a measured fact. If you are at a limit, take the longer plan.

**Where do you start?** With week 1 of your plan. One exception: if you got 3 points for the topic of that week, begin with the first card in your plan that belongs to a task with 0 or 1, and do week 1 later in one evening as repetition.

**Foundations first?** Take these before the plan: [Python basics](../01-python/README.md) (16:45 h), [SQL lessons 02 to 04](../02-core-cs/01-databases/README.md) (4:30 h), [NumPy](../04-data-science/02_numpy_essentials.ipynb) and [pandas basics](../04-data-science/03_pandas_basics.ipynb) (2:45 h), and [what machine learning is](../05-machine-learning/01-foundations/01_what_is_machine_learning.ipynb) with its [workflow](../05-machine-learning/01-foundations/02_ml_workflow_and_generalization.ipynb) (2:35 h). The attention and transformer lessons also expect the first four [deep-learning lessons](../06-deep-learning/README.md) and the two on PyTorch (8:15 h).

## 2. How a week is built

All plans assume **12 hours a week next to a job**: four evenings of about 90 minutes, a longer Saturday, and a shorter Sunday. Friday is free. Each week has the same five parts:

| Part | Time | What it is |
|---|---|---|
| **Lessons** | 4:45 to 6:20 h | three or four lessons *with* their exercises; the times come from the lesson headers |
| **Coding** | 2:20 h | 20 minutes for the recap of the pattern, 2 hours for three or four problems (section 6) |
| **Question bank** | 0:45 h | 15 questions aloud, 3 minutes each. If the card has fewer new ones, fill up with old ones from your mistakes log |
| **Spoken task** | 1:00 h | 45 minutes for the task of the card, 15 minutes to prepare and tell one story from your work |
| **Repetition** | the rest | at least a quarter of the lesson time, including 20 minutes for the [weekly review](07_progress_tracker_template.md#4-the-weekly-review-20-minutes) |

```mermaid
pie showData
    title Minutes in week 1 of the Data Scientist plans
    "Lessons" : 380
    "Coding" : 140
    "Repetition" : 95
    "Spoken task and story" : 60
    "Question bank" : 45
```

**Reading the chart:** lessons take a little more than half of the week, and this is one of the heaviest weeks. The rest is practice without the page in front of you. If you use the "spare" time for another lesson, you remove the part that makes you ready.

**Mock sets.** The [mock interview sets](06_mock_interview_sets.md) are timed rounds of about 90 minutes with review. One set takes the place of the question bank and the spoken task of a week. A second set in the same week takes the place of the lesson with ✂.

**The other guides of this folder** aren't in the lesson hours. Read the [role guides](02_role_guides.md) before you start. Use the [behavioural guide](03_behavioral_star.md) for the story of the week. As a Data Scientist, expect a case round: read [ML case interviews](04_ml_case_interviews.md) (2:30 h) instead of the lessons with ✂ in the cards T1 and M1, which free exactly that time. In the other roles, read it only if your process has such a round. The same is true for [take-home assignments](05_take_home_assignments.md) (1:30 h).

**Fewer hours?** Keep the content and stretch the calendar. With 8 hours a week, 4 weeks become 6, 8 become 12, and 12 become 18. **More hours?** Do two cards in one week, but not more. The breaks between repetitions are part of the learning.

**Missing prerequisites.** Sometimes a lesson expects another one that isn't in your plan. Read only its *Recap* section (about five minutes) and go on. If that isn't enough, exchange a lesson.

## 3. The plans

A week is a **card** plus the coding step with the number of the week. The short plan is always inside the longer one, so you can change from 8 to 12 weeks without losing work. The cards are in section 5.

**DS — Data Scientist**

| Week | 4 weeks | 8 weeks | 12 weeks |
|---|---|---|---|
| 1 | [S1](#s1--sql-under-time-pressure) SQL | [S1](#s1--sql-under-time-pressure) SQL | [S1](#s1--sql-under-time-pressure) SQL |
| 2 | [T1](#t1--tests-and-experiments) Experiments | [T2](#t2--probability) Probability | [D1](#d1--data-work-with-pandas) pandas |
| 3 | [M1](#m1--the-core-of-machine-learning) ML core | [T1](#t1--tests-and-experiments) Experiments | [T2](#t2--probability) Probability |
| 4 | [F](#f--the-last-week) Last week | [M1](#m1--the-core-of-machine-learning) ML core | [T1](#t1--tests-and-experiments) Experiments |
| 5 |  | [M2](#m2--trees-and-honest-validation) Validation | [T3](#t3--the-right-test-and-regression) Tests, regression |
| 6 |  | [S2](#s2--analytics-sql-and-slow-queries) Analytics SQL | [S2](#s2--analytics-sql-and-slow-queries) Analytics SQL |
| 7 |  | [D2](#d2--projects-and-vague-questions) Projects | [M1](#m1--the-core-of-machine-learning) ML core |
| 8 |  | [F](#f--the-last-week) Last week | [M2](#m2--trees-and-honest-validation) Validation |
| 9 |  |  | [M3](#m3--linear-models-rare-classes-explanations) Linear models |
| 10 |  |  | [M4](#m4--no-labels-and-time) Clusters, forecasts |
| 11 |  |  | [D2](#d2--projects-and-vague-questions) Projects |
| 12 |  |  | [F](#f--the-last-week) Last week |
| **Lessons** | **18:35 h** | **41:40 h** | **64:40 h** |

**MLE — ML Engineer**

| Week | 4 weeks | 8 weeks | 12 weeks |
|---|---|---|---|
| 1 | [P1](#p1--coding-patterns-1-arrays-and-strings) Coding 1 | [P1](#p1--coding-patterns-1-arrays-and-strings) Coding 1 | [P1](#p1--coding-patterns-1-arrays-and-strings) Coding 1 |
| 2 | [M1](#m1--the-core-of-machine-learning) ML core | [M1](#m1--the-core-of-machine-learning) ML core | [M1](#m1--the-core-of-machine-learning) ML core |
| 3 | [E1](#e1--machine-learning-in-production) Production | [M2](#m2--trees-and-honest-validation) Validation | [M2](#m2--trees-and-honest-validation) Validation |
| 4 | [F](#f--the-last-week) Last week | [N1](#n1--training-neural-networks) Training | [S1](#s1--sql-under-time-pressure) SQL |
| 5 |  | [P2](#p2--coding-patterns-2-trees-heaps-graphs) Coding 2 | [N1](#n1--training-neural-networks) Training |
| 6 |  | [E1](#e1--machine-learning-in-production) Production | [P2](#p2--coding-patterns-2-trees-heaps-graphs) Coding 2 |
| 7 |  | [E2](#e2--the-building-blocks-of-a-system) Systems | [N2](#n2--attention-and-transformers) Transformers |
| 8 |  | [F](#f--the-last-week) Last week | [E1](#e1--machine-learning-in-production) Production |
| 9 |  |  | [E2](#e2--the-building-blocks-of-a-system) Systems |
| 10 |  |  | [Y1](#y1--engineering-habits) Engineering |
| 11 |  |  | [E3](#e3--recommendations-from-end-to-end) Ranking |
| 12 |  |  | [F](#f--the-last-week) Last week |
| **Lessons** | **18:30 h** | **41:20 h** | **65:55 h** |

**AI — AI/LLM Engineer**

| Week | 4 weeks | 8 weeks | 12 weeks |
|---|---|---|---|
| 1 | [G1](#g1--how-a-language-model-answers) LLM basics | [G1](#g1--how-a-language-model-answers) LLM basics | [G1](#g1--how-a-language-model-answers) LLM basics |
| 2 | [G2](#g2--rag-that-you-can-defend) RAG | [P1](#p1--coding-patterns-1-arrays-and-strings) Coding 1 | [P1](#p1--coding-patterns-1-arrays-and-strings) Coding 1 |
| 3 | [G3](#g3--evaluate-use-tools-design) Evaluation, design | [G2](#g2--rag-that-you-can-defend) RAG | [G7](#g7--inside-the-transformer) Transformer inside |
| 4 | [F](#f--the-last-week) Last week | [G6](#g6--the-search-engine-room) Search | [G2](#g2--rag-that-you-can-defend) RAG |
| 5 |  | [G3](#g3--evaluate-use-tools-design) Evaluation, design | [G6](#g6--the-search-engine-room) Search |
| 6 |  | [G4](#g4--agents-with-limits) Agents | [G3](#g3--evaluate-use-tools-design) Evaluation, design |
| 7 |  | [G5](#g5--speed-and-cost) Speed, cost | [G4](#g4--agents-with-limits) Agents |
| 8 |  | [F](#f--the-last-week) Last week | [G5](#g5--speed-and-cost) Speed, cost |
| 9 |  |  | [G8](#g8--fine-tuning) Fine-tuning |
| 10 |  |  | [E2](#e2--the-building-blocks-of-a-system) Systems |
| 11 |  |  | [Y1](#y1--engineering-habits) Engineering |
| 12 |  |  | [F](#f--the-last-week) Last week |
| **Lessons** | **17:25 h** | **40:25 h** | **62:00 h** |

**The sums.** Each week has 12 hours, so the totals are 48, 96 and 144 hours. The times are in hours and minutes:

| Role | Weeks | Lessons | Coding | Question bank | Spoken, mocks, stories | Repetition | **Total** | New LeetCode problems |
|---|---|---|---|---|---|---|---|---|
| Data Scientist | 4 | 18:35 | 9:20 | 3:45 | 8:30 | 7:50 | **48:00** | 12 |
| Data Scientist | 8 | 41:40 | 18:40 | 6:45 | 12:30 | 16:25 | **96:00** | 27 |
| Data Scientist | 12 | 64:40 | 28:00 | 9:45 | 16:30 | 25:05 | **144:00** | 40 |
| ML Engineer | 4 | 18:30 | 9:20 | 3:45 | 8:30 | 7:55 | **48:00** | 12 |
| ML Engineer | 8 | 41:20 | 18:40 | 6:45 | 12:30 | 16:45 | **96:00** | 27 |
| ML Engineer | 12 | 65:55 | 28:00 | 9:45 | 16:30 | 23:50 | **144:00** | 40 |
| AI/LLM Engineer | 4 | 17:25 | 9:20 | 3:45 | 8:30 | 9:00 | **48:00** | 12 |
| AI/LLM Engineer | 8 | 40:25 | 18:40 | 6:45 | 12:30 | 17:40 | **96:00** | 27 |
| AI/LLM Engineer | 12 | 62:00 | 28:00 | 9:45 | 16:30 | 27:45 | **144:00** | 40 |

## 4. Week 1, day by day

Your first week, with everything you need to click. Numbers behind a link are minutes. The bank questions and the spoken task are on the card.

| Day | Data Scientist, card [S1](#s1--sql-under-time-pressure) | ML Engineer, card [P1](#p1--coding-patterns-1-arrays-and-strings) | AI/LLM Engineer, card [G1](#g1--how-a-language-model-answers) |
|---|---|---|---|
| Monday | [Joins](../02-core-cs/01-databases/05_joins.ipynb) 90 **= 1:30** | [Hashing](../08-dsa/03_hashing.ipynb) 100 **= 1:40** | [Attention mechanism](../06-deep-learning/14_attention_mechanism.ipynb) 90 **= 1:30** |
| Tuesday | [Subqueries and CTEs](../02-core-cs/01-databases/06_subqueries_and_ctes.ipynb) 90 **= 1:30** | [Two pointers](../08-dsa/04_two_pointers.ipynb) 100 **= 1:40** | [Tokenization](../07-gen-ai/01-llm-foundations/02_tokenization.ipynb) 90 **= 1:30** |
| Wednesday | [Window functions](../02-core-cs/01-databases/07_window_functions.ipynb) 100 **= 1:40** | [Sliding window](../08-dsa/05_sliding_window.ipynb) 90 **= 1:30** | [Decoding and sampling](../07-gen-ai/01-llm-foundations/05_decoding_and_sampling.ipynb) 90 **= 1:30** |
| Thursday | recap of [Hashing](../08-dsa/03_hashing.ipynb) 20 · LC [217](https://leetcode.com/problems/contains-duplicate/) 20 · LC [49](https://leetcode.com/problems/group-anagrams/) 40 **= 1:20** | recap of [Hashing](../08-dsa/03_hashing.ipynb) 20 · LC [217](https://leetcode.com/problems/contains-duplicate/) 20 · LC [49](https://leetcode.com/problems/group-anagrams/) 40 **= 1:20** | recap of [Hashing](../08-dsa/03_hashing.ipynb) 20 · LC [217](https://leetcode.com/problems/contains-duplicate/) 20 · LC [49](https://leetcode.com/problems/group-anagrams/) 40 **= 1:20** |
| Saturday | [SQL interview playbook](../02-core-cs/01-databases/17_sql_interview_playbook.ipynb) 100 · LC [242](https://leetcode.com/problems/valid-anagram/) 20 · LC [347](https://leetcode.com/problems/top-k-frequent-elements/) 40 · repetition 50 **= 3:30** | [Binary search](../08-dsa/06_binary_search.ipynb) 90 · LC [242](https://leetcode.com/problems/valid-anagram/) 20 · LC [347](https://leetcode.com/problems/top-k-frequent-elements/) 40 · repetition 50 **= 3:20** | [Prompt engineering](../07-gen-ai/05-prompting-and-evaluation/01_prompt_engineering.ipynb) 90 · LC [242](https://leetcode.com/problems/valid-anagram/) 20 · LC [347](https://leetcode.com/problems/top-k-frequent-elements/) 40 · repetition 65 **= 3:35** |
| Sunday | question bank 45 · spoken task 45 · story 15 · repetition and weekly review 45 **= 2:30** | question bank 45 · spoken task 45 · story 15 · repetition and weekly review 45 **= 2:30** | question bank 45 · spoken task 45 · story 15 · repetition and weekly review 50 **= 2:35** |
| **Week** | **12:00 h** | **12:00 h** | **12:00 h** |

After week 1, build the days yourself in the same way: lessons from Monday to Wednesday, coding on Thursday, the rest at the weekend.

## 5. The cards

✂ marks the lesson that you cut first when the week goes wrong. The question numbers lead to the right section of the bank.

### SQL, data and statistics

### S1 — SQL under time pressure

**Goal:** you write joins, CTEs and window functions without looking anything up.

- **Lessons, 6:20 h**, and 1:35 h of repetition: [Joins](../02-core-cs/01-databases/05_joins.ipynb) 90 ✂ · [Subqueries and CTEs](../02-core-cs/01-databases/06_subqueries_and_ctes.ipynb) 90 · [Window functions](../02-core-cs/01-databases/07_window_functions.ipynb) 100 · [SQL interview playbook](../02-core-cs/01-databases/17_sql_interview_playbook.ipynb) 100
- **Question bank, 15 new:** SQL [Q5–Q7](../02-core-cs/01-databases/interview.md#1-relational-model-and-sql-basics), [Q10–Q17](../02-core-cs/01-databases/interview.md#2-joins-and-subqueries), [Q18–Q21](../02-core-cs/01-databases/interview.md#3-window-functions-and-analytics)
- **Spoken task:** on paper, without running anything: the top 3 products per category, the second highest salary, and duplicates removed but one kept (SQL Q20, Q23, Q24). Then type them in and count your errors.

### S2 — Analytics SQL and slow queries

**Goal:** you build a retention table, and you can say why a query is slow.

- **Lessons, 5:20 h**, and 2:35 h of repetition: [SQL for analytics patterns](../02-core-cs/01-databases/16_sql_for_analytics_patterns.ipynb) 100 · [Indexes and query performance](../02-core-cs/01-databases/10_indexes_and_query_performance.ipynb) 100 · [Analytics capstone](../02-core-cs/01-databases/assignments/A9_analytics_capstone.ipynb) 120 ✂
- **Question bank, 15 new:** SQL [Q22–Q28](../02-core-cs/01-databases/interview.md#3-window-functions-and-analytics), [Q36–Q42](../02-core-cs/01-databases/interview.md#5-indexes-and-performance), [Q43](../02-core-cs/01-databases/interview.md#6-transactions-and-concurrency)
- **Spoken task:** "The revenue in this report is too high." Search for the cause aloud (SQL Q12), and then write a cohort retention table from an empty page.

### D1 — Data work with pandas

**Goal:** you get from a messy table to three sentences that somebody can use.

- **Lessons, 5:50 h**, and 2:05 h of repetition: [Pandas groupby and aggregation](../04-data-science/04_pandas_groupby_and_aggregation.ipynb) 85 · [Pandas combining and reshaping](../04-data-science/05_pandas_combining_and_reshaping.ipynb) 85 ✂ · [Data cleaning](../04-data-science/08_data_cleaning.ipynb) 90 · [EDA case study](../04-data-science/10_eda_case_study.ipynb) 90
- **Question bank, 15 new:** Data science [Q8–Q18](../04-data-science/interview.md#2-pandas-selection-groups-joins-and-time-lessons-03-06), [Q22–Q25](../04-data-science/interview.md#4-data-cleaning-lesson-08)
- **Spoken task:** 30 minutes with a data set you don't know, for example `load_diabetes` from scikit-learn. Say aloud what you check. Finish with one chart and three sentences.

### D2 — Projects and vague questions

**Goal:** you tell a project in two, five and ten minutes, and you turn a vague wish into a task.

- **Lessons, 6:15 h**, and 1:40 h of repetition: [Data science project lifecycle](../02-core-cs/04-software-engineering/06_data_science_project_lifecycle.md) 75 · [Data-science case study](../04-data-science/16_ds_case_study_end_to_end.ipynb) 90 · [Pipelines and column transformers](../05-machine-learning/05-practice/01_pipelines_and_column_transformers.ipynb) 90 · [ML project end to end](../05-machine-learning/05-practice/06_ml_project_end_to_end.ipynb) 120 ✂
- **Question bank, 15 new:** Data science [Q1–Q4](../04-data-science/interview.md#1-the-workflow-and-numpy-lessons-01-02), [Q26–Q31](../04-data-science/interview.md#5-exploratory-analysis-and-visualization-lessons-09-11), [Q38](../04-data-science/interview.md#6-feature-engineering-lessons-12-13), [Q49–Q51](../04-data-science/interview.md#9-putting-it-together-lesson-16) · ML [Q60](../05-machine-learning/interview.md#8-mlops-system-design-and-projects-practice-lessons-04-06)
- **Spoken task:** one real project of yours in three lengths. Listen to the recording: did you say what *you* decided, and what changed because of it?

### T1 — Tests and experiments

**Goal:** you plan an A/B test, and you explain its result to somebody without statistics.

- **Lessons, 6:15 h**, and 1:40 h of repetition: [Confidence intervals](../03-math/04-statistics/03_confidence_intervals.ipynb) 90 · [Hypothesis testing](../03-math/04-statistics/04_hypothesis_testing.ipynb) 95 · [A/B testing](../03-math/04-statistics/06_ab_testing.ipynb) 120 · [Data science workflow](../04-data-science/01_data_science_workflow.ipynb) 70 ✂
- **Question bank, 15 new:** Math [Q28–Q31](../03-math/interview.md#7-confidence-intervals), [Q32–Q36](../03-math/interview.md#8-hypothesis-testing), [Q41–Q46](../03-math/interview.md#10-ab-testing)
- **Spoken task:** plan the test for a new checkout page in 25 minutes: goal metric, guardrails, unit, sample size, duration. Then give the result to a product manager in two minutes.

### T2 — Probability

**Goal:** you solve the classic puzzles step by step, and you know what a standard error is.

- **Lessons, 5:30 h**, and 2:25 h of repetition: [Conditional probability and Bayes](../03-math/03-probability/02_conditional_probability_and_bayes.ipynb) 80 · [Common distributions](../03-math/03-probability/04_common_distributions.ipynb) 85 · [Law of large numbers and CLT](../03-math/03-probability/06_lln_and_clt.ipynb) 80 · [Sampling and estimation](../03-math/04-statistics/02_sampling_and_estimation.ipynb) 85 ✂
- **Question bank, 15 new:** Math [Q10–Q14](../03-math/interview.md#3-probability-and-bayes-rule), [Q15–Q19](../03-math/interview.md#4-distributions-and-dependence), [Q20–Q21](../03-math/interview.md#5-limit-theorems-and-likelihood), [Q24–Q26](../03-math/interview.md#6-descriptive-statistics-and-estimation)
- **Spoken task:** four puzzles aloud, eight minutes each: the medical test, Monty Hall, birthdays, hats (Math Q10, Q12–Q14). Draw first, calculate second.

### T3 — The right test, and regression

**Goal:** you choose a test for a situation, and you read a regression table without overclaiming.

- **Lessons, 5:10 h**, and 2:45 h of repetition: [Common statistical tests](../03-math/04-statistics/05_common_statistical_tests.ipynb) 100 · [Regression statistics](../03-math/04-statistics/07_regression_and_correlation_statistics.ipynb) 110 · [Bayesian thinking](../03-math/04-statistics/08_bayesian_thinking.ipynb) 100 ✂
- **Question bank, 15 new:** Math [Q22–Q23](../03-math/interview.md#5-limit-theorems-and-likelihood), [Q37–Q40](../03-math/interview.md#9-choosing-a-test), [Q47–Q48](../03-math/interview.md#10-ab-testing), [Q49–Q52](../03-math/interview.md#11-regression), [Q53–Q55](../03-math/interview.md#12-bayesian-thinking)
- **Spoken task:** invent five situations (two groups, before and after, counts, skewed amounts, three groups). Name the test, its assumption, and what you do when the assumption fails.

### Machine learning and deep learning

### M1 — The core of machine learning

**Goal:** you explain two models and two metrics, and you say when each one fails.

- **Lessons, 6:00 h**, and 1:55 h of repetition: [Bias–variance trade-off](../05-machine-learning/01-foundations/03_bias_variance_tradeoff.ipynb) 80 ✂ · [Logistic regression](../05-machine-learning/02-supervised/03_logistic_regression.ipynb) 90 · [Gradient boosting](../05-machine-learning/02-supervised/06_gradient_boosting.ipynb) 100 · [Classification metrics](../05-machine-learning/04-evaluation-and-tuning/02_classification_metrics.ipynb) 90
- **Question bank, 15 new:** ML [Q1–Q7](../05-machine-learning/interview.md#1-foundations-foundations-lessons-01-04), [Q11](../05-machine-learning/interview.md#2-linear-models-and-regularisation-supervised-lessons-01-03), [Q17–Q20](../05-machine-learning/interview.md#3-trees-ensembles-and-boosting-supervised-lessons-04-06), [Q33–Q35](../05-machine-learning/interview.md#6-evaluation-and-tuning-evaluation-and-tuning-lessons-01-06)
- **Spoken task:** explain overfitting, boosting and PR-AUC twice, three minutes each: once for an engineer, once for a manager.

### M2 — Trees and honest validation

**Goal:** you design a validation that doesn't lie.

- **Lessons, 6:00 h**, and 1:55 h of repetition: [Decision trees](../05-machine-learning/02-supervised/04_decision_trees.ipynb) 90 ✂ · [Random forests](../05-machine-learning/02-supervised/05_ensembles_bagging_random_forests.ipynb) 90 · [Cross-validation](../05-machine-learning/04-evaluation-and-tuning/03_cross_validation.ipynb) 90 · [Leakage and splitting](../04-data-science/14_data_leakage_and_splitting.ipynb) 90
- **Question bank, 15 new:** ML [Q13–Q16](../05-machine-learning/interview.md#3-trees-ensembles-and-boosting-supervised-lessons-04-06), [Q36–Q38, Q40, Q42](../05-machine-learning/interview.md#6-evaluation-and-tuning-evaluation-and-tuning-lessons-01-06) · Data science [Q39–Q44](../04-data-science/interview.md#7-leakage-and-splitting-lesson-14)
- **Spoken task:** "Your model scores 99 % AUC." Investigate aloud for 20 minutes. Write a list of suspects, and a check for each one.

### M3 — Linear models, rare classes, explanations

**Goal:** you defend a simple model, and you explain a single prediction.

- **Lessons, 5:50 h**, and 2:05 h of repetition: [Linear regression](../05-machine-learning/02-supervised/01_linear_regression.ipynb) 85 · [Regularization](../05-machine-learning/02-supervised/02_regularization.ipynb) 85 ✂ · [Imbalanced data](../05-machine-learning/04-evaluation-and-tuning/05_imbalanced_data.ipynb) 90 · [Model interpretability](../05-machine-learning/04-evaluation-and-tuning/06_model_interpretability.ipynb) 90
- **Question bank, 15 new:** ML [Q8–Q10, Q12](../05-machine-learning/interview.md#2-linear-models-and-regularisation-supervised-lessons-01-03), [Q39, Q41](../05-machine-learning/interview.md#6-evaluation-and-tuning-evaluation-and-tuning-lessons-01-06), [Q43–Q45](../05-machine-learning/interview.md#7-pipelines-time-series-and-recommenders-practice-lessons-01-03) · Data science [Q32–Q37](../04-data-science/interview.md#6-feature-engineering-lessons-12-13)
- **Spoken task:** a customer was refused by a model and calls. Explain the decision to the head of customer service, and say what the explanation doesn't prove.

### M4 — No labels, and time

**Goal:** you find structure without labels, and you validate a forecast.

- **Lessons, 6:10 h**, and 1:45 h of repetition: [K-means](../05-machine-learning/03-unsupervised/01_kmeans_clustering.ipynb) 85 · [Dimensionality reduction](../05-machine-learning/03-unsupervised/04_dimensionality_reduction.ipynb) 85 · [Time series forecasting](../05-machine-learning/05-practice/02_time_series_forecasting.ipynb) 110 · [Anomaly detection](../05-machine-learning/03-unsupervised/05_anomaly_detection.ipynb) 90 ✂
- **Question bank, 15 new:** ML [Q25–Q32](../05-machine-learning/interview.md#5-unsupervised-learning-unsupervised-lessons-01-05), [Q46–Q52](../05-machine-learning/interview.md#7-pipelines-time-series-and-recommenders-practice-lessons-01-03)
- **Spoken task:** a bakery chain wants a daily forecast per shop. Outline baseline, features, validation, metric and the cost of errors in 30 minutes.

### N1 — Training neural networks

**Goal:** you explain backpropagation, and you debug a loss that doesn't fall.

- **Lessons, 6:00 h**, and 1:55 h of repetition: [Backpropagation from scratch](../06-deep-learning/04_backpropagation_from_scratch.ipynb) 90 · [Optimizers](../06-deep-learning/05_optimizers.ipynb) 90 · [Training dynamics](../06-deep-learning/06_training_dynamics.ipynb) 90 ✂ · [PyTorch training loop](../06-deep-learning/09_pytorch_training_loop.ipynb) 90
- **Question bank, 15 new:** Deep learning [Q5–Q8](../06-deep-learning/interview.md#1-neural-network-foundations-lessons-01-04), [Q9–Q15](../06-deep-learning/interview.md#2-optimisation-and-training-dynamics-lessons-05-06), [Q21–Q24](../06-deep-learning/interview.md#4-pytorch-in-practice-lessons-08-09)
- **Spoken task:** "The loss doesn't go down." Ask for plots, name causes and checks in a sensible order (Deep learning Q52).

### N2 — Attention and transformers

**Goal:** you write attention from memory, and you explain each part of a block.

- **Lessons, 6:10 h**, and 1:45 h of repetition: [Regularization and normalization](../06-deep-learning/07_regularization_and_normalization.ipynb) 90 · [Attention mechanism](../06-deep-learning/14_attention_mechanism.ipynb) 90 · [Transformers from scratch](../06-deep-learning/15_transformers_from_scratch.ipynb) 100 · [Embeddings and representation learning](../06-deep-learning/16_embeddings_and_representation_learning.ipynb) 90 ✂
- **Question bank, 15 new:** Deep learning [Q17–Q18](../06-deep-learning/interview.md#3-regularisation-and-normalisation-lesson-07), [Q36–Q44](../06-deep-learning/interview.md#7-attention-and-transformers-lessons-14-15), [Q45–Q48](../06-deep-learning/interview.md#8-representation-learning-and-generative-models-lessons-16-18)
- **Spoken task:** write scaled dot-product attention with a mask in 15 minutes, from memory. Then explain the shapes line by line.

### Coding, systems and engineering

### P1 — Coding patterns 1: arrays and strings

**Goal:** you recognise four patterns from the wording of a problem.

- **Lessons, 6:20 h**, and 1:35 h of repetition: [Hashing](../08-dsa/03_hashing.ipynb) 100 · [Two pointers](../08-dsa/04_two_pointers.ipynb) 100 · [Sliding window](../08-dsa/05_sliding_window.ipynb) 90 · [Binary search](../08-dsa/06_binary_search.ipynb) 90 ✂
- **Question bank, 15 new:** DSA [Q1–Q10, Q16–Q17](../08-dsa/interview.md#basic), [Q22–Q24](../08-dsa/interview.md#intermediate)
- **Spoken task:** one new Medium as a mock: [LC 424](https://leetcode.com/problems/longest-repeating-character-replacement/). Talk all the time, stop after 35 minutes, and listen to ten minutes of the recording.

### P2 — Coding patterns 2: trees, heaps, graphs

**Goal:** you walk through trees and graphs without a template in front of you.

- **Lessons, 5:00 h**, and 2:55 h of repetition: [Trees and traversals](../08-dsa/11_trees_and_traversals.ipynb) 100 · [Heaps and priority queues](../08-dsa/13_heaps_and_priority_queues.ipynb) 100 ✂ · [Graphs fundamentals](../08-dsa/14_graphs_fundamentals.ipynb) 100
- **Question bank, 15 new:** DSA [Q11–Q15, Q18](../08-dsa/interview.md#basic), [Q25–Q28, Q31–Q35](../08-dsa/interview.md#intermediate)
- **Spoken task:** one new Medium as a mock: [LC 133](https://leetcode.com/problems/clone-graph/). Say the cost before you write code.

### P3 — Coding patterns 3: recursion, DP, intervals

**Goal:** you get from a slow recursion to a table.

- **Lessons, 5:05 h**, and 2:50 h of repetition: [Recursion and backtracking](../08-dsa/10_recursion_and_backtracking.ipynb) 100 · [Dynamic programming fundamentals](../08-dsa/20_dynamic_programming_fundamentals.ipynb) 110 · [Intervals and sweep line](../08-dsa/18_intervals_and_sweep_line.ipynb) 95 ✂
- **Question bank, 15 new:** DSA [Q19–Q21, Q29–Q30](../08-dsa/interview.md#intermediate), [Q42–Q51](../08-dsa/interview.md#advanced)
- **Spoken task:** one new Medium as a mock: [LC 57](https://leetcode.com/problems/insert-interval/). Explain why your order of processing is correct.

### E1 — Machine learning in production

**Goal:** you take a model from a notebook to a service that is watched.

- **Lessons, 6:10 h**, and 1:45 h of repetition: [MLOps essentials](../05-machine-learning/05-practice/04_mlops_essentials.ipynb) 110 · [ML system design](../05-machine-learning/05-practice/05_ml_system_design.ipynb) 110 · [How to approach system design](../10-system-design/01-fundamentals/00_how_to_approach_system_design.md) 75 · [Caching](../10-system-design/01-fundamentals/04_caching.md) 75 ✂
- **Question bank, 15 new:** ML [Q53–Q60](../05-machine-learning/interview.md#8-mlops-system-design-and-projects-practice-lessons-04-06) · System design [Q1–Q4, Q12–Q13, Q18](../10-system-design/interview.md#basic)
- **Spoken task:** design a fraud detection in 35 minutes (ML Q58). Start with the costs of the two errors, not with the model.

### E2 — The building blocks of a system

**Goal:** you estimate a load, and you know what each building block costs.

- **Lessons, 5:50 h**, and 2:05 h of repetition: [Estimation and latency numbers](../10-system-design/01-fundamentals/01_estimation_and_latency_numbers.md) 90 · [Load balancing and proxies](../10-system-design/01-fundamentals/03_load_balancing_and_proxies.md) 90 ✂ · [Databases in system design](../10-system-design/01-fundamentals/06_databases_in_system_design.md) 80 · [Message queues and streaming](../10-system-design/01-fundamentals/09_message_queues_and_streaming.md) 90
- **Question bank, 15 new:** System design [Q5–Q11, Q14–Q17](../10-system-design/interview.md#basic), [Q20–Q23](../10-system-design/interview.md#intermediate)
- **Spoken task:** design problem [DP-01 Pastebin](../10-system-design/03-assignments/DP-01_pastebin.md), and score yourself with the [scoring sheet](../10-system-design/interview.md#mock-interview-plan).

### E3 — Recommendations from end to end

**Goal:** you design a ranking system with candidates, features, a feedback loop and monitoring.

- **Lessons, 6:05 h**, and 1:50 h of repetition: [Recommender systems basics](../05-machine-learning/05-practice/03_recommender_systems_basics.ipynb) 110 · [ML system: recommendations](../10-system-design/02-case-studies/13_ml_system_recommendations.md) 90 · [Observability](../10-system-design/01-fundamentals/13_observability.md) 80 · [Storage and data platforms](../10-system-design/01-fundamentals/15_storage_and_data_platforms.md) 85 ✂
- **Question bank, 15 new:** System design [Q24–Q35](../10-system-design/interview.md#intermediate), [Q40–Q42](../10-system-design/interview.md#advanced)
- **Spoken task:** the case study again, but for news articles that are old after one day. What must change?

### Y1 — Engineering habits

**Goal:** you talk about tests, releases and slow Python like somebody who has done it.

- **Lessons, 6:00 h**, and 1:55 h of repetition: [Testing and quality](../02-core-cs/04-software-engineering/08_testing_and_quality.md) 90 · [CI/CD and DevOps](../02-core-cs/04-software-engineering/09_ci_cd_and_devops.md) 80 ✂ · [Memory and performance](../01-python/03-advanced/07_memory_and_performance.ipynb) 90 · [Threads, processes and the GIL](../01-python/03-advanced/08_concurrency_threads_processes_gil.ipynb) 100
- **Question bank, 15 new:** Python [Q35, Q37, Q40–Q43](../01-python/interview.md#advanced), [Q47, Q50–Q52](../01-python/interview.md#data-structures--performance) · Software engineering [Q32–Q36](../02-core-cs/04-software-engineering/interview.md#8-testing-and-quality)
- **Spoken task:** review an old script of your own aloud, as if a colleague had written it. Name the three changes that matter, and write one test.

### LLMs, RAG and agents

### G1 — How a language model answers

**Goal:** you follow a prompt from text to tokens to an answer.

- **Lessons, 6:00 h**, and 1:55 h of repetition: [Attention mechanism](../06-deep-learning/14_attention_mechanism.ipynb) 90 · [Tokenization](../07-gen-ai/01-llm-foundations/02_tokenization.ipynb) 90 ✂ · [Decoding and sampling](../07-gen-ai/01-llm-foundations/05_decoding_and_sampling.ipynb) 90 · [Prompt engineering](../07-gen-ai/05-prompting-and-evaluation/01_prompt_engineering.ipynb) 90
- **Question bank, 15 new:** Gen AI [Q1–Q7](../07-gen-ai/interview.md#1-llm-foundations-01-llm-foundations), [Q12–Q13](../07-gen-ai/interview.md#2-architectures-02-architectures), [Q38–Q39](../07-gen-ai/interview.md#5-prompting-and-evaluation-05-prompting-and-evaluation) · Deep learning [Q36–Q39](../06-deep-learning/interview.md#7-attention-and-transformers-lessons-14-15)
- **Spoken task:** "What happens between my question and the answer?" Five minutes for an engineer, two minutes for a customer.

### G2 — RAG that you can defend

**Goal:** you build retrieval, and you prove with numbers that it works.

- **Lessons, 5:30 h**, and 2:25 h of repetition: [Chunking and embeddings](../07-gen-ai/06-rag/02_chunking_and_embeddings.ipynb) 110 · [Reranking and generation](../07-gen-ai/06-rag/06_reranking_and_generation.ipynb) 110 ✂ · [RAG evaluation and failure modes](../07-gen-ai/06-rag/07_rag_evaluation_and_failure_modes.ipynb) 110
- **Question bank, 8 new:** Gen AI [Q44–Q51](../07-gen-ai/interview.md#6-retrieval-augmented-generation-06-rag)
- **Spoken task:** the right document exists, but the answer is wrong. Draw the tree of causes, with one measurement per branch.

### G3 — Evaluate, use tools, design

**Goal:** you design an assistant, and you say how you will know that it is good.

- **Lessons, 5:55 h**, and 2:00 h of repetition: [Evaluating LLMs](../07-gen-ai/05-prompting-and-evaluation/02_evaluating_llms.ipynb) 100 · [Tool use and function calling](../07-gen-ai/07-agents/02_tool_use_and_function_calling.ipynb) 90 ✂ · [How to approach system design](../10-system-design/01-fundamentals/00_how_to_approach_system_design.md) 75 · [LLM application platform](../10-system-design/02-case-studies/14_llm_application_platform.md) 90
- **Question bank, 11 new:** Gen AI [Q37](../07-gen-ai/interview.md#4-inference-and-serving-04-inference-and-serving), [Q40–Q43](../07-gen-ai/interview.md#5-prompting-and-evaluation-05-prompting-and-evaluation), [Q54](../07-gen-ai/interview.md#7-agents-07-agents) · System design [Q1–Q4](../10-system-design/interview.md#basic), [Q50](../10-system-design/interview.md#advanced)
- **Spoken task:** design an assistant for the support team of a furniture shop in 35 minutes. Spend ten of them on evaluation and failure.

### G4 — Agents with limits

**Goal:** you say when an agent is the wrong answer, and you limit what it may do.

- **Lessons, 6:20 h**, and 1:35 h of repetition: [What are agents](../07-gen-ai/07-agents/01_what_are_agents.ipynb) 90 · [MCP and A2A](../07-gen-ai/07-agents/07_protocols_mcp_and_a2a.ipynb) 90 ✂ · [Agent evaluation and safety](../07-gen-ai/07-agents/08_agent_evaluation_and_safety.ipynb) 100 · [Hallucinations, safety and guardrails](../07-gen-ai/05-prompting-and-evaluation/03_hallucinations_safety_and_guardrails.ipynb) 100
- **Question bank, 7 new:** Gen AI [Q52–Q53, Q55–Q59](../07-gen-ai/interview.md#7-agents-07-agents)
- **Spoken task:** three wishes: sort invoices, answer questions about holidays, book business trips. Rule, single call, workflow or agent? Decide and defend.

### G5 — Speed and cost

**Goal:** you explain why an answer is slow, and you calculate a bill.

- **Lessons, 4:50 h**, and 3:05 h of repetition: [Inference fundamentals](../07-gen-ai/04-inference-and-serving/01_inference_fundamentals.ipynb) 90 · [Serving systems](../07-gen-ai/04-inference-and-serving/03_serving_systems.ipynb) 100 ✂ · [Cost and latency engineering](../07-gen-ai/04-inference-and-serving/05_cost_and_latency_engineering.ipynb) 100
- **Question bank, 9 new:** Gen AI [Q30–Q36](../07-gen-ai/interview.md#4-inference-and-serving-04-inference-and-serving) · System design [Q31, Q35](../10-system-design/interview.md#intermediate)
- **Spoken task:** invent a product with 50,000 questions a day. Estimate tokens and cost with prices you look up that day, and then cut the bill in three steps.

### G6 — The search engine room

**Goal:** you compare vector search, keyword search and a mix of both.

- **Lessons, 5:30 h**, and 2:25 h of repetition: [Vector search and ANN](../07-gen-ai/06-rag/03_vector_search_and_ann.ipynb) 120 · [BM25](../07-gen-ai/06-rag/04_sparse_retrieval_bm25.ipynb) 110 ✂ · [Hybrid search and fusion](../07-gen-ai/06-rag/05_hybrid_search_and_fusion.ipynb) 100
- **Question bank, 9 new:** SQL [Q36–Q42](../02-core-cs/01-databases/interview.md#5-indexes-and-performance) · Data science [Q36](../04-data-science/interview.md#6-feature-engineering-lessons-12-13) · Math [Q5](../03-math/interview.md#2-linear-algebra)
- **Spoken task:** explain an HNSW index with a pencil. Then choose an index for one million vectors, and for one billion.

### G7 — Inside the transformer

**Goal:** you draw a modern block, and you calculate the size of its KV cache.

- **Lessons, 5:00 h**, and 2:55 h of repetition: [Transformers from scratch](../06-deep-learning/15_transformers_from_scratch.ipynb) 100 · [Modern decoder transformer](../07-gen-ai/02-architectures/01_modern_decoder_transformer.ipynb) 100 · [Attention variants and efficiency](../07-gen-ai/02-architectures/06_attention_variants_and_efficiency.ipynb) 100 ✂
- **Question bank, 11 new:** Gen AI [Q10–Q11, Q14–Q17](../07-gen-ai/interview.md#2-architectures-02-architectures) · Deep learning [Q40–Q44](../06-deep-learning/interview.md#7-attention-and-transformers-lessons-14-15)
- **Spoken task:** calculate the KV cache of an invented model on paper, and halve it in two different ways.

### G8 — Fine-tuning

**Goal:** you decide between a prompt, retrieval and fine-tuning, with reasons.

- **Lessons, 4:45 h**, and 3:10 h of repetition: [Supervised fine-tuning](../07-gen-ai/03-training-and-alignment/02_supervised_fine_tuning.ipynb) 90 · [LoRA and QLoRA](../07-gen-ai/03-training-and-alignment/03_peft_lora_qlora.ipynb) 95 · [Preference optimization](../07-gen-ai/03-training-and-alignment/05_preference_optimization.ipynb) 100 ✂
- **Question bank, 11 new:** Gen AI [Q20–Q29](../07-gen-ai/interview.md#3-training-and-alignment-03-training-and-alignment) · Deep learning [Q29](../06-deep-learning/interview.md#5-convolutional-networks-lessons-10-11)
- **Spoken task:** a fixed tone, new facts every day, a rare output format. Prompt, retrieval or fine-tuning? Say what data you need and what it costs.

### F — The last week

**Goal:** nothing new. You show yourself that you can do it. The days are in section 8.

- **Coding, 2:20 h:** the recap of two patterns, and six old problems from your log.
- **Question bank, 1:30 h:** 30 questions that you have marked with `1`.
- **Mocks, 4:00 h:** one coding round, the two most important rounds of your role, one behavioural round. Each has 45 minutes and 15 minutes for notes. The tasks are in the [mock interview sets](06_mock_interview_sets.md). If you prefer its full loop of almost 8 hours, it takes the place of the mocks, the question bank and the repetition of this week (8:10 h). Then do it at the start of the week, not at the end.
- **Stories and questions, 1:30 h:** see the [behavioural guide](03_behavioral_star.md).
- **Repetition, 2:40 h.**

## 6. The coding steps

Every role uses the same eleven steps, because the easy patterns come first in all of them. Step 1 belongs to week 1, step 2 to week 2, and so on. The last week has no new step. So you solve 12 new problems in 4 weeks, 27 in 8 weeks and 40 in 12 weeks.

| Step | Recap of | Problems (E = Easy, M = Medium) |
|---|---|---|
| 1 | [Hashing](../08-dsa/03_hashing.ipynb) | [217](https://leetcode.com/problems/contains-duplicate/) Contains Duplicate (E) · [242](https://leetcode.com/problems/valid-anagram/) Valid Anagram (E) · [49](https://leetcode.com/problems/group-anagrams/) Group Anagrams (M) · [347](https://leetcode.com/problems/top-k-frequent-elements/) Top K Frequent Elements (M) |
| 2 | [Two pointers](../08-dsa/04_two_pointers.ipynb), [Sliding window](../08-dsa/05_sliding_window.ipynb) | [125](https://leetcode.com/problems/valid-palindrome/) Valid Palindrome (E) · [121](https://leetcode.com/problems/best-time-to-buy-and-sell-stock/) Best Time to Buy and Sell Stock (E) · [15](https://leetcode.com/problems/3sum/) 3Sum (M) · [3](https://leetcode.com/problems/longest-substring-without-repeating-characters/) Longest Substring Without Repeating Characters (M) |
| 3 | [Binary search](../08-dsa/06_binary_search.ipynb), [Stacks, queues and monotonic structures](../08-dsa/09_stacks_queues_and_monotonic_structures.ipynb) | [704](https://leetcode.com/problems/binary-search/) Binary Search (E) · [20](https://leetcode.com/problems/valid-parentheses/) Valid Parentheses (E) · [33](https://leetcode.com/problems/search-in-rotated-sorted-array/) Search in Rotated Sorted Array (M) · [739](https://leetcode.com/problems/daily-temperatures/) Daily Temperatures (M) |
| 4 | [Trees and traversals](../08-dsa/11_trees_and_traversals.ipynb), [Binary search trees](../08-dsa/12_binary_search_trees.ipynb) | [104](https://leetcode.com/problems/maximum-depth-of-binary-tree/) Maximum Depth of Binary Tree (E) · [226](https://leetcode.com/problems/invert-binary-tree/) Invert Binary Tree (E) · [102](https://leetcode.com/problems/binary-tree-level-order-traversal/) Binary Tree Level Order Traversal (M) · [98](https://leetcode.com/problems/validate-binary-search-tree/) Validate Binary Search Tree (M) |
| 5 | [Heaps and priority queues](../08-dsa/13_heaps_and_priority_queues.ipynb), [Intervals and sweep line](../08-dsa/18_intervals_and_sweep_line.ipynb) | [215](https://leetcode.com/problems/kth-largest-element-in-an-array/) Kth Largest Element in an Array (M) · [973](https://leetcode.com/problems/k-closest-points-to-origin/) K Closest Points to Origin (M) · [56](https://leetcode.com/problems/merge-intervals/) Merge Intervals (M) |
| 6 | [Graphs fundamentals](../08-dsa/14_graphs_fundamentals.ipynb), [Topological sort and union–find](../08-dsa/15_topological_sort_and_union_find.ipynb) | [733](https://leetcode.com/problems/flood-fill/) Flood Fill (E) · [1971](https://leetcode.com/problems/find-if-path-exists-in-graph/) Find if Path Exists in Graph (E) · [200](https://leetcode.com/problems/number-of-islands/) Number of Islands (M) · [207](https://leetcode.com/problems/course-schedule/) Course Schedule (M) |
| 7 | [Linked lists](../08-dsa/08_linked_lists.ipynb) | [206](https://leetcode.com/problems/reverse-linked-list/) Reverse Linked List (E) · [141](https://leetcode.com/problems/linked-list-cycle/) Linked List Cycle (E) · [19](https://leetcode.com/problems/remove-nth-node-from-end-of-list/) Remove Nth Node From End of List (M) · [146](https://leetcode.com/problems/lru-cache/) LRU Cache (M) |
| 8 | [Arrays and prefix sums](../08-dsa/02_arrays_and_prefix_sums.ipynb), [Greedy algorithms](../08-dsa/19_greedy_algorithms.ipynb) | [238](https://leetcode.com/problems/product-of-array-except-self/) Product of Array Except Self (M) · [560](https://leetcode.com/problems/subarray-sum-equals-k/) Subarray Sum Equals K (M) · [53](https://leetcode.com/problems/maximum-subarray/) Maximum Subarray (M) |
| 9 | [Dynamic programming fundamentals](../08-dsa/20_dynamic_programming_fundamentals.ipynb) | [70](https://leetcode.com/problems/climbing-stairs/) Climbing Stairs (E) · [746](https://leetcode.com/problems/min-cost-climbing-stairs/) Min Cost Climbing Stairs (E) · [198](https://leetcode.com/problems/house-robber/) House Robber (M) · [322](https://leetcode.com/problems/coin-change/) Coin Change (M) |
| 10 | [Recursion and backtracking](../08-dsa/10_recursion_and_backtracking.ipynb) | [78](https://leetcode.com/problems/subsets/) Subsets (M) · [46](https://leetcode.com/problems/permutations/) Permutations (M) · [39](https://leetcode.com/problems/combination-sum/) Combination Sum (M) |
| 11 | [Dynamic programming fundamentals](../08-dsa/20_dynamic_programming_fundamentals.ipynb), [Dynamic programming patterns](../08-dsa/21_dynamic_programming_patterns.ipynb) | [139](https://leetcode.com/problems/word-break/) Word Break (M) · [300](https://leetcode.com/problems/longest-increasing-subsequence/) Longest Increasing Subsequence (M) · [1143](https://leetcode.com/problems/longest-common-subsequence/) Longest Common Subsequence (M) |

Each step has two hours: 20 minutes for an Easy and 40 for a Medium, as an average with a short note afterwards. Stop at the limits from [how to practise](../08-dsa/00_how_to_practice.md#5-time-boxing-when-to-look-at-the-solution), read the idea, and solve the problem again the next day. The full list with 296 problems is in the [problem tracker](../08-dsa/problems.md). Even the well-known "Blind 75" selection takes about 46 hours at this speed, which is almost a complete 4-week plan. That is why it isn't in here.

**Only SQL in your adverts?** Some data-science jobs don't test algorithms at all. Then stop after step 4, and use the coding time for the [SQL assignments](../02-core-cs/01-databases/README.md) A2, A3 and A5. **Two coding rounds?** Then exchange a card for P3.

## 7. Exchange cards, and know what is missing

Each card fits into a 12-hour week, so you can exchange one for another without new arithmetic. Don't exchange the cards of the 4-week plan. They are the core of the role. The table is for the 12-week plans. In an 8-week plan, take out the last card before F.

| The advert or the recruiter says … | Take out | Put in |
|---|---|---|
| Data Scientist, "experience with LLMs" | [M4](#m4--no-labels-and-time) | [G2](#g2--rag-that-you-can-defend) |
| Data Scientist, "deploy your own models" | [T3](#t3--the-right-test-and-regression) | [E1](#e1--machine-learning-in-production) |
| ML Engineer, "two coding rounds" | [Y1](#y1--engineering-habits) | [P3](#p3--coding-patterns-3-recursion-dp-intervals) |
| ML Engineer, "LLM platform" | [E3](#e3--recommendations-from-end-to-end) | [G5](#g5--speed-and-cost) |
| AI Engineer, "solid ML fundamentals" | [G8](#g8--fine-tuning) | [M1](#m1--the-core-of-machine-learning) |
| any role, "security" | the last card before F (8 or 12 weeks) | [X1](#x1--security-add-on) |

**What is left out, and why.** The table shows the lesson hours of the 12-week plans next to the whole course:

| Track | Whole course | Data Scientist | ML Engineer | AI/LLM Engineer | Why the rest is left out |
|---|---|---|---|---|---|
| 01 · Python | 67:40 | – | 3:10 | 3:10 | you use it daily; fill single holes only |
| 02.1 · Databases | 47:10 | 11:40 | 6:20 | – | transactions, NoSQL, scaling: more for backend roles |
| 02.2 · Operating systems | 20:20 | – | – | – | asked in general software interviews |
| 02.3 · Networking | 17:45 | – | – | – | the same; add HTTP and APIs if you build services |
| 02.4 · Software engineering and project management | 15:30 | 1:15 | 2:50 | 2:50 | you can answer from experience |
| 03 · Math for data science | 40:50 | 15:45 | – | – | calculus and algebra help you understand, but few questions need them |
| 04 · Data science | 22:35 | 10:00 | 1:30 | – | more useful at work than in interviews |
| 05 · Machine learning | 43:20 | 26:00 | 16:00 | – | special models come up less often |
| 06 · Deep learning | 27:45 | – | 12:10 | 3:10 | images, recurrent networks, GANs: only if the advert names them |
| 07 · Generative AI | 87:50 | – | – | 37:55 | image generation, world models: special subjects |
| 08 · Data structures and algorithms | 40:05 | – | 11:20 | 6:20 | the coding steps cover the common patterns |
| 09 · Rust | 60:55 | – | – | – | only for adverts that ask for it |
| 10 · System design | 52:30 | – | 12:35 | 8:35 | big product designs belong to backend interviews |
| 12 · Cybersecurity | 50:20 | – | – | – | see the add-on in section 9 |
| 13 · Go | 55:45 | – | – | – | only for adverts that ask for it |
| **Sum** | **650:20** | **64:40** | **65:55** | **62:00** | |

Leaving something out is a decision, not a failure. If somebody asks about a topic that you skipped, say what you know, say where it ends, and say how you would find out.

## 8. When a week goes wrong, and the last seven days

```mermaid
flowchart TD
    A["The week is broken"] --> B{"How many hours<br/>are left?"}
    B -->|"10 or more"| C["Use the cut list,<br/>first the lesson with ✂"]
    B -->|"4 to 10"| D["Minimum week, and a<br/>second lesson if it fits"]
    B -->|"fewer than 4"| E["Only the review<br/>and one old problem"]
    C --> F["Next week:<br/>next card"]
    D --> F
    E --> G{"Is the interview<br/>date fixed?"}
    G -->|"no"| H["Move the plan<br/>by one week"]
    G -->|"yes"| I["Drop a card that isn't<br/>in the 4-week plan"]
```

**Reading the diagram:** you never "catch up" by doubling the next week. That is how one bad week becomes three. You cut, or you move the plan.

**The cut list.** Cut in this order: optional reading, the lesson with ✂, half of the question bank, one coding problem. Never cut the weekly review and the spoken task. They are short, and they are what an interview looks like.

**The minimum week (4:00 h).** One lesson (1:30), one Easy and one Medium (1:00), ten questions aloud (0:30), one short spoken task (0:40), the review (0:20). It keeps the habit alive.

**The last seven days** are week F. New material now costs more than it brings, because it pushes out sleep and repetition.

| Day | What you do (minutes) | Time |
|---|---|---|
| 7 days before | Mock 1: coding (60) · two old problems again (40) · repetition (40) | 2:20 |
| 6 days before | Mock 2: the most important round of your role (60) · question bank (30) · repetition (40) | 2:10 |
| 5 days before | Recap of two coding patterns (20) · two old problems again (40) · question bank (30) | 1:30 |
| 4 days before | Mock 3: the second most important round (60) · repetition (30) | 1:30 |
| 3 days before | Your stories aloud, "tell me about yourself", and your questions for the interviewers (90) | 1:30 |
| 2 days before | Mock 4: behavioural (60) · two old problems again (40) | 1:40 |
| The day before | Question bank, easy ones only (30) · read your mistakes log (50) · stop | 1:20 |
| **Sum** | | **12:00 h** |

**The day before.** Check the time, the time zone, the link or the route, and the name of each interviewer. Test camera and microphone. Lay out paper, a pen and water. Print or open your CV and the advert. Then stop studying in the early evening. An hour of sleep is worth more than one more lesson.

**The day itself.**

- Eat something, and move for ten minutes.
- Solve one Easy problem that you know well. It is a warm-up, not a test.
- Read your three best stories and your questions for them.
- Be ready ten minutes early, with other programs closed.
- If you don't know something, say so, and think aloud from what you do know.
- Afterwards, write down the topics within the hour. The table is in the [tracker](07_progress_tracker_template.md#5-mock-interviews-and-applications). Then do something else.

## 9. A short add-on for security-minded roles

Some data and AI roles want somebody who also thinks about attacks: fraud teams, health data, or companies that let an LLM use tools. You don't need a security career for that. One card is enough to talk sensibly.

### X1 — Security add-on

**Goal:** you see an application, or a model, with the eyes of an attacker, and you name a defence.

- **Lessons, 6:05 h**, and 1:50 h of repetition: [Threat modeling](../12-cybersecurity/01-foundations/02_threat_modeling.md) 85 · [Injection](../12-cybersecurity/03-web-application-security/02_injection.ipynb) 90 ✂ · [Access control, SSRF and API security](../12-cybersecurity/03-web-application-security/05_access_control_ssrf_and_api_security.ipynb) 90 · [LLM application security](../12-cybersecurity/07-ai-security/01_llm_application_security.ipynb) 100
- **Question bank, 15 new:** Security [Q1–Q4](../12-cybersecurity/interview.md#foundations), [Q13, Q15, Q17–Q19](../12-cybersecurity/interview.md#web-application-security), [Q21](../12-cybersecurity/interview.md#systems-and-networks), [Q32](../12-cybersecurity/interview.md#defensive-operations), [Q41–Q43](../12-cybersecurity/interview.md#ai-security), [Q45](../12-cybersecurity/interview.md#scenarios)
- **Spoken task:** threat model for the support assistant of a furniture shop: what can go wrong, who would do it, what do you do first?

Put it in as the last card before week F. In a 4-week plan there is no room for a whole card; read only the lesson on LLM application security, or the one on threat modeling. If you want more afterwards, the [practice roadmap](../12-cybersecurity/practice-roadmap.md) has twelve weeks at about 5 hours, and the [security track](../12-cybersecurity/README.md) starts from zero. Practise only on systems that are made for it.

## Visualize it

The three plans of a role are nested. Here is the ML Engineer as an example:

```mermaid
flowchart LR
    subgraph A["4 weeks: the core"]
        A1["P1<br/>Coding 1"] --> A2["M1<br/>ML core"] --> A3["E1<br/>Production"]
    end
    subgraph B["8 weeks: adds"]
        B1["M2<br/>Validation"] --> B2["N1<br/>Training"] --> B3["P2<br/>Coding 2"] --> B4["E2<br/>Systems"]
    end
    subgraph C["12 weeks: adds"]
        C1["S1<br/>SQL"] --> C2["N2<br/>Transformers"] --> C3["Y1<br/>Engineering"] --> C4["E3<br/>Ranking"]
    end
    A --> B --> C
    C --> F["F<br/>Last week"]
```

**Reading the diagram:** from left to right the cards become less essential. That is also the order in which you give things up: first from the right box, then from the middle, never from the left. In the real calendar the cards are mixed, as section 3 shows, because a topic needs others before it. Week F closes every plan, also the short ones.

## Common mistakes

- **Choosing the plan by the date you wish for.** The self-test takes an hour. A plan that is too short costs weeks.
- **Starting with the favourite topic.** It feels productive, and it moves nothing. Start where the test gave you a 0 or 1.
- **Reading instead of speaking.** Silent reading makes texts familiar. Only speaking shows the holes.
- **Doing only LeetCode.** Forty more problems don't help in a statistics round. Look at [your rounds](02_role_guides.md#4-which-round-counts-how-much) first.
- **Adding a book, a video course and a second problem list.** Three sources mean three half-finished plans. Finish this one.
- **Doubling the next week after a bad one.** Cut or move, as in section 8.
- **Applying only when you feel ready.** That day doesn't come. Apply in the middle of the plan, and start with companies that aren't your first choice.
- **Learning new things in the last week.** You will remember the panic, not the content.

## Interview corner

**Q1. "How did you prepare for this interview?"**

<details><summary>Answer</summary>

Tell the truth in three sentences: what the advert asked for, where you had a gap, and what you did. "Your advert talks about experiments, and my last tests were two years ago. So I repeated sample sizes and guardrail metrics, and I planned a test for your sign-up page as an exercise. I have a question about it, if you like." This shows judgement and interest. A list of course titles doesn't.
</details>

**Q2. "You have never used our tool X. How long will you need?"**

<details><summary>Answer</summary>

Name the nearest thing that you know, what is the same, what is different, and how you would close the gap. "I haven't used Spark. I know partitioning and joins from databases, and I have worked with files that didn't fit into memory. I would expect the join strategies and the costs of a shuffle to be new. I would begin with one real job of yours and read its query plan." Don't promise a number of days that you can't justify.
</details>

**Q3. "How do you decide what to learn, and what to ignore?"**

<details><summary>Answer</summary>

Describe a rule and one example. "I look at the decisions I have to make in the next months, and I learn what changes them. Last year that was evaluation, not another framework. I keep a list of things that I know only by name, and I look at it every quarter." It also helps to name one thing that you left out on purpose.
</details>

## Exercises

### Exercise 1 — choose your plan (easy)

Do the self-test. Write down three things: your points, your plan with the date of week F, and the two tasks with the lowest points.

**Rate yourself:** 1 point for each of the three, and 1 point if another person knows the date.

<details><summary>Solution</summary>

A worked example for an invented person: Noor wants to be a Data Scientist and gets 2, 1, 0, 2, 2 and 1 points. That is 8 points, so it is the 8-week plan. The weakest tasks are the medical test (0), the A/B test (1) and the coding problem (1). Week 1 stays S1, because SQL got a 2 and not a 3. Probability follows in week 2 and experiments in week 3, so both weak topics come early. If week 1 starts on 11 January 2027, week F starts on 1 March.
</details>

### Exercise 2 — squeeze a week (medium)

Your first Data Scientist week has only 8 hours. Plan it so that the spoken hour stays complete, and repetition is still at least a quarter of the lesson time.

<details><summary>Solution</summary>

One possible answer: lessons 3:20 (window functions and the SQL playbook), coding 1:40 (recap, two Easy and one Medium), question bank 0:30, spoken task and story 1:00, repetition 1:30. The sum is 8:00. A quarter of 3:20 is 0:50, so the rule holds with room to spare. For joins and subqueries you read the recap and do one exercise each, inside the repetition time. If you can't do those exercises, the honest answer is to stretch the card over two weeks.
</details>

### Exercise 3 — adapt a plan to an advert (medium)

Take a real advert that you like. Mark each requirement with the card that covers it. Which requirement has no card, and which card has no requirement? Exchange at most two cards.

<details><summary>Solution</summary>

Example: an advert for a Data Scientist asks for SQL, experiments, forecasting and "first experience with LLM applications". S1, T1 and M4 (forecasting) are covered. The LLM point has no card, so G2 has to come in. The table in section 7 would take out M4, but this advert needs it. T3 has no requirement in the advert, so T3 goes out. The table is a suggestion; the advert decides. The [role guides](02_role_guides.md#9-from-the-advert-to-your-plan) show this method with a complete example.
</details>

### Exercise 4 — rescue a plan (hard)

You follow the 8-week Data Scientist plan. Weeks 1 and 2 went well. In week 3 you were ill and did nothing. Now a company offers an interview in exactly three weeks. What is your new plan?

<details><summary>Solution</summary>

Three weeks are two cards and week F. Done are S1 and T2. The core of the role is S1, T1 and M1, so the two cards are **T1** and **M1**, and then **F**. M2, S2 and D2 fall away. That isn't a disaster, because this is the 4-week plan plus probability. The coding steps go on where they stopped: steps 3 and 4. If the week with M1 goes well, take the lesson on leakage as an extra, because its question ("your model is too good, what do you check?") is popular. What you must not do is put M2 into the last week.
</details>

## Recap

- A plan is a selection: 48, 96 or 144 hours out of a course with about 650 hours of lessons.
- One hour of self-test decides the plan and the starting point.
- Every week has the same five parts. Lessons are only about half of it.
- Cards can be exchanged, but the cards of the 4-week plan are the core.
- After a bad week you cut or move. You never double.
- The last week contains nothing new.

## Go deeper

- [Improving Students' Learning With Effective Learning Techniques (Dunlosky et al., 2013)](https://pubmed.ncbi.nlm.nih.gov/26173288/) — a review of ten study techniques. Testing yourself and spreading practice over time come out best; re-reading and highlighting don't.
- [Tech Interview Handbook: coding interview study plan](https://www.techinterviewhandbook.org/coding-interview-study-plan/) — a longer plan for the coding part, if a role has several coding rounds.
- [Grind 75](https://www.techinterviewhandbook.org/grind75/) — builds a problem list for your hours and weeks.
- [Machine Learning Interviews Book (Chip Huyen)](https://huyenchip.com/ml-interviews-book/) — free; the first part describes roles and processes, the second part has questions.
- [DataLemur](https://datalemur.com/) — SQL questions in the browser, when the assignments of this course are used up.

**Next:** [lesson 02 — Role guides](02_role_guides.md).
