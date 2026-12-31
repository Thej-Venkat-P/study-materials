# Interview questions — the index of all 15 banks, and 28 questions that no single bank contains

**11 · Interview preparation › Interview bank** · 28 cross-topic questions, 823 in the other banks · Level: Core · updated: 2026-12-31

**How to use this page.** Choose your banks with the table and the diagram. Go through them with the two-week plan. Then answer the 28 questions at the end: each one connects two or three tracks, as real interviews do. Always answer **aloud** first, and open the answer afterwards.

**Contents:** [All banks](#all-banks) · [Which bank for which interview?](#which-bank-for-which-interview) · [Two weeks through all banks](#two-weeks-through-all-banks) · [When you don't know the answer](#when-you-dont-know-the-answer) · [Cross-topic questions](#cross-topic-questions)

For practice with a clock, use [the mock interview sets](06_mock_interview_sets.md).

---

## All banks

**DS** = Data Scientist, **MLE** = ML Engineer, **AI** = AI/LLM Engineer. **1** = work through it completely. **2** = the basics, and what the job ad mentions. **3** = only if the ad asks for it.

| Bank | Questions | Order and level | Useful for | DS | MLE | AI | One pass |
|---|---|---|---|---|---|---|---|
| [Python](../01-python/interview.md) | 62 | basics → advanced, then data structures and coding tasks | phone screen, live coding | 1 | 1 | 1 | 2 h 40 |
| [Databases](../02-core-cs/01-databases/interview.md) | 58 | easy → hard in each group | SQL round, phone screen | 1 | 2 | 2 | 2 h 20 |
| [Operating systems](../02-core-cs/02-operating-systems/interview.md) | 40 | basics first, later groups build on them | phone screen, questions about running models | 3 | 3 | 3 | 1 h 30 |
| [Networking](../02-core-cs/03-networking/interview.md) | 49 | easy → hard in each group | phone screen, background for design | 3 | 3 | 2 | 1 h 50 |
| [Software engineering](../02-core-cs/04-software-engineering/interview.md) | 44 | by topic, 11 of them about situations at work | hiring manager, teamwork | 2 | 2 | 2 | 1 h 40 |
| [Math and statistics](../03-math/interview.md) | 57 | by topic, from calculus to information theory | statistics and A/B testing | 1 | 2 | 3 | 2 h 10 |
| [Data science](../04-data-science/interview.md) | 51 | by topic, from NumPy to a whole project | data round, case, home assignment | 1 | 2 | 3 | 2 h |
| [Machine learning](../05-machine-learning/interview.md) | 60 | by topic, from foundations to production | ML theory, ML system design | 1 | 1 | 2 | 2 h 20 |
| [Deep learning](../06-deep-learning/interview.md) | 54 | by topic, from a neuron to training in practice | ML theory, deep learning | 2 | 2 | 1 | 2 h 10 |
| [Generative AI](../07-gen-ai/interview.md) | 71 | basic → advanced in each group | Gen AI, LLM system design | 2 | 2 | 1 | 3 h |
| [Data structures and algorithms](../08-dsa/interview.md) | 57 | 18 basic, 23 intermediate, 16 advanced | live coding | 2 | 1 | 2 | 2 h 20 |
| [Rust](../09-rust/interview.md) | 55 | by topic, from ownership to Python interop | coding in Rust, if the ad asks for it | 3 | 3 | 3 | 2 h 10 |
| [Go](../13-go/interview.md) | 60 | by topic, from slices to services; mostly bugs to find | coding in Go, if the ad asks for it | 3 | 3 | 3 | 2 h 50 |
| [System design](../10-system-design/interview.md) | 52 | 19 basic, 20 intermediate, 13 advanced | system design | 3 | 1 | 1 | 2 h 10 |
| [Cybersecurity](../12-cybersecurity/interview.md) | 53 | 13 easy, 30 medium, 10 hard | security questions, AI security | 3 | 3 | 2 | 2 h 30 |
| **All 15** | **823** | | | | | | **33 h 40** |

*One pass* is an estimate: 2 minutes per question to think, speak and mark, plus the time to read the answer (200 words per minute), rounded to 10 minutes. The questions were counted by a script in December 2026.

What this means for your role:

| | DS | MLE | AI |
|---|---|---|---|
| Banks with a 1 | 288 questions, 11 h 30 | 231 questions, 9 h 30 | 239 questions, 10 h |
| Banks with a 2 | 226 questions, 9 h 10 | 335 questions, 13 h 20 | 321 questions, 13 h |
| Banks with a 3 | 309 questions, 13 h | 257 questions, 10 h 50 | 263 questions, 10 h 40 |

Start with the banks marked 1. That is 9 to 12 hours, or two weeks with an hour a day. The numbers are a suggestion: **the job ad wins**. If it says "Rust" or "Go" three times, that language is a 1.

---

## Which bank for which interview?

Ask the recruiter which rounds are planned and what they are about. This is a normal question. Then follow the arrows:

```mermaid
flowchart LR
    A["What does the<br/>invitation say?"] --> B["live coding"]
    A --> C["SQL or<br/>data analysis"]
    A --> D["statistics,<br/>case study"]
    A --> E["ML theory"]
    A --> F["LLM, RAG,<br/>agents"]
    A --> G["system design"]
    A --> H["talk with the<br/>team or manager"]
    B --> B1["DSA, then Python"]
    C --> C1["Databases, then<br/>Data science"]
    D --> D1["Math groups 6 to 11,<br/>Data science"]
    E --> E1["Machine learning,<br/>then Deep learning"]
    F --> F1["Generative AI, then<br/>Cybersecurity: AI"]
    G --> G1["System design,<br/>ML group 8"]
    H --> H1["Software engineering:<br/>the situational ones"]
```

*Reading the diagram:* if the invitation only says "technical interview", prepare the first two rows. For the last row, your own stories count more than any bank. The [behavioural guide](03_behavioral_star.md) shows how to prepare them.

Direct links to the parts named above: [Math, from group 6](../03-math/interview.md#6-descriptive-statistics-and-estimation) · [ML group 8](../05-machine-learning/interview.md#8-mlops-system-design-and-projects-practice-lessons-04-06) · [Security of AI](../12-cybersecurity/interview.md#ai-security).

---

## Two weeks through all banks

This plan is a **repetition**, one hour a day. You need it when you have worked through most lessons already. It isn't enough to learn a topic for the first time.

1. **Sort (about 20 minutes).** Read the questions of the day without the answers. Give each one a mark within 20 seconds: **+** I could say it now, **?** not sure, **−** no idea. 60 questions take 20 minutes, 75 take 25.
2. **Speak (about 35 minutes).** Answer the ones with **?** aloud, about 2.5 minutes each with the comparison. That is 14 questions. If you have more, take the ones that fit your role.
3. **Note (5 minutes).** Write the **−** questions into the [mistakes log](07_progress_tracker_template.md#3-the-mistakes-log), with the lesson that the answer names.

| Day | Week 1: first half of each bank | Questions | Day | Week 2: second half | Questions |
|---|---|---|---|---|---|
| 1 | Python Q1–Q31, Math and statistics Q1–Q29 | 60 | 8 | Python Q32–Q62, Math and statistics Q30–Q57 | 59 |
| 2 | Databases Q1–Q29, Machine learning Q1–Q30 | 59 | 9 | Databases Q30–Q58, Machine learning Q31–Q60 | 59 |
| 3 | Data structures and algorithms Q1–Q29, Data science Q1–Q26 | 55 | 10 | Data structures and algorithms Q30–Q57, Data science Q27–Q51 | 53 |
| 4 | Deep learning Q1–Q27, Generative AI Q1–Q36 | 63 | 11 | Deep learning Q28–Q54, Generative AI Q37–Q71 | 62 |
| 5 | System design Q1–Q26, Software engineering Q1–Q22, Networking Q1–Q25 | 73 | 12 | System design Q27–Q52, Software engineering Q23–Q44, Networking Q26–Q49 | 72 |
| 6 | Operating systems Q1–Q20, Rust Q1–Q28 or Go Q1–Q31, Cybersecurity Q1–Q27 | 75 to 78 | 13 | Operating systems Q21–Q40, Rust Q29–Q55 or Go Q32–Q60, Cybersecurity Q28–Q53 | 73 to 75 |
| 7 | everything marked with −, then cross-topic Q1–Q14 | | 14 | everything still marked with −, then cross-topic Q15–Q28 | |

- **Check your + marks.** Each day, answer two of them aloud. If one fails, you mark too kindly.
- **Rust or Go:** the plan has room for one of them. Take the language from the job ad. If it names neither, leave both out.
- **Shorter for your role:** leave out the banks marked 3. Days 6 and 13 then become free or short. Use them for lessons behind the − questions.
- **An interview in four days?** Take only the banks for the rounds in your invitation, and only step 1 and step 2.

---

## When you don't know the answer

It happens in almost every interview, and interviewers often go on asking until it happens. They want to see what you do then. In a job, "I don't know, but I find out like this" is a daily sentence. Guessing that sounds like knowledge is dangerous there.

**Four steps, together less than a minute:**

1. **Say it** in one sentence, without an apology.
2. **Say what you do know** nearby.
3. **Think aloud** from there, or say how you would find out.
4. **Stop**, and let the interviewer choose.

**Example 1: you have never heard the word.** *"What do you think of the Muon optimiser?"*

> "I haven't used Muon and can't explain how it works. I know Adam well: it keeps two running averages per parameter. I'd first ask what Muon does differently, and whether that costs more memory. Shall I explain Adam, or do you want to tell me the idea, and I say what I would test?"

Why it works: the gap is clear after five seconds, and the rest is true. [Deep learning Q11](../06-deep-learning/interview.md#2-optimisation-and-training-dynamics-lessons-05-06) closes the gap at home.

**Example 2: you know the principle, but not the number.** *"How much memory does an index on 100 million rows need?"*

> "I don't know the exact figure, but I can estimate it. Each entry has a key and a pointer to the row, perhaps 8 bytes each. With some extra space, I'd say 20 to 30 bytes. So 100 million rows need 2 to 3 gigabytes. In a real database, I'd build it on a copy and measure."

Why it works: a rough number with visible steps is worth more than an exact number from memory. If a step is wrong, the interviewer can correct it.

**Example 3: you notice that you said something wrong.** *Ten minutes ago you said that a p-value is the probability that the change does nothing.*

> "May I correct something from before? I explained the p-value the wrong way round. It assumes that the change does nothing, and says how often we'd then see such a large difference. So it isn't the probability that the change is useless. My recommendation stays the same, because the interval is still far away from zero."

Why it works: you check your own work, also under stress. Say as well whether your conclusion changes.

| Instead of … | say … |
|---|---|
| silence for a minute | "Give me half a minute. I'm comparing two ideas." |
| "I think it's something with caching …" | "I don't know this one. My guess would be caching, because the second call is faster." |
| "We never did that at my company." | "I haven't done it myself. I'd start with …" |
| a long speech about a neighbouring topic | "I know the neighbour better: … Does that help?" |

If you say "I don't know" about something that the job ad names in the first line, expect more questions. That isn't a trick, it is the topic of your next study hour.

---

## Cross-topic questions

The banks go through one topic at a time. Real questions don't. Answer in up to two minutes: the decision, the reason, a number, and what it costs.

**Groups:** [Data, databases and Python](#data-databases-and-python) (Q1–Q5) · [Statistics and machine learning](#statistics-and-machine-learning) (Q6–Q9) · [Models in production](#models-in-production) (Q10–Q16) · [Gen AI and the rest](#gen-ai-and-the-rest) (Q17–Q23) · [People and technology](#people-and-technology) (Q24–Q28)

### Data, databases and Python

**Q1. Your notebook loads 40 million orders from the database into pandas, only to show the revenue per month. It runs out of memory. What do you change?**

<details><summary>Answer</summary>

The result has 12 rows per year, so 40 million rows shouldn't travel at all. The database does the work: `GROUP BY` month, and only the sums come back.

The estimate shows why it failed: 40 million rows × 8 number columns × 8 bytes are 2.6 GB. Text columns need much more, and pandas often holds a second copy while it works.

If I really need single rows, I load only the necessary columns, month by month, and save them as Parquet. I don't run the big query on the shop's main database at noon. A replica or a data warehouse is the better place.

My rule: filter, join and add up **in the database**. Models, tests and plots **in Python**. The price is that the logic lives in two places, so the SQL belongs in the repository too.

Lessons: [Aggregation](../02-core-cs/01-databases/04_aggregation_and_grouping.ipynb), [Working with larger data](../04-data-science/15_working_with_larger_data.ipynb)
</details>

**Q2. The same revenue report shows different numbers in SQL and in pandas. Where do you look?**

<details><summary>Answer</summary>

I compare in this order: number of rows, total, then totals per group. The first difference shows the direction. The usual suspects:

| | SQL | pandas |
|---|---|---|
| Group with a missing key | is a group of its own | disappears, unless you write `dropna=False` |
| Join on missing keys | `NULL` never equals `NULL` | missing keys **do** match each other in `merge` |
| Sum of no rows | `NULL` | 0 |
| Join key that isn't unique | rows multiply | rows multiply too, unless `validate=` stops it |
| Day of an order | depends on the time zone of the server | depends on whether the column has a time zone |

If the totals are equal and only the groups differ, it is often the missing key or the time zone. After the repair, I keep one small table with a missing key and a double key as a test for both versions.

Lessons: [Joins](../02-core-cs/01-databases/05_joins.ipynb), [Combining and reshaping](../04-data-science/05_pandas_combining_and_reshaping.ipynb)
</details>

**Q3. An API has 10 database connections, and each query takes 50 ms. 200 requests arrive at once. A colleague wants to rewrite it with `asyncio` to make it faster. Good idea?**

<details><summary>Answer</summary>

Not for this problem. Ten connections with 50 ms each finish 10 / 0.05 = **200 queries per second**. That is the limit, however the Python code waits. The 200 requests are served in 20 rounds, so the last one waits for a full second.

`asyncio` makes waiting cheap: fewer threads, less memory, many open connections to users. It doesn't make the database faster. It can even hurt, because more requests now queue in front of the same ten connections.

What helps, in this order: make the query faster (index, fewer columns), send fewer queries (one instead of N+1), cache what rarely changes, and only then add connections. The last step works only while the database has free CPU and disk. I also set a limit for the waiting time, so that late requests fail quickly.

Lessons: [Asyncio](../01-python/03-advanced/09_asyncio.ipynb), [Indexes](../02-core-cs/01-databases/10_indexes_and_query_performance.ipynb), [Resilience](../10-system-design/01-fundamentals/12_resilience_patterns.md)
</details>

**Q4. Hash map, B-tree index, vector index: three ways to find something. Which one for which question?**

<details><summary>Answer</summary>

| | Question it answers | Cost | What it can't do |
|---|---|---|---|
| **Hash map** | "exactly this key" | O(1) on average | ranges, sorting, "starts with" |
| **B-tree** | "exactly", "from … to …", "the next ten" | O(log n), few disk reads | similarity, search for the middle of a word |
| **Vector index** (HNSW) | "the most similar ones" | about O(log n) in practice, much memory | exactness: it may miss some neighbours |

The important difference: the first two are always right. The vector index is **approximate**, so I measure its recall against an exact search.

They work together. A search for documents uses the B-tree for "only documents of this customer", and the vector index for "similar to this question". Filters are the difficult part. If only a few rows pass the filter, an exact comparison of exactly these rows is simpler, and it misses nothing.

Lessons: [Dict internals](../01-python/04-data-structures/03_dict_and_set_internals.ipynb), [Indexes](../02-core-cs/01-databases/10_indexes_and_query_performance.ipynb), [Vector search](../07-gen-ai/06-rag/03_vector_search_and_ann.ipynb)
</details>

**Q5. You get 50 million product titles from 300 shops. Find the duplicates, also those that are written differently.**

<details><summary>Answer</summary>

**Exact ones first.** Lower case, one space, same units, then a hash: O(n), and it removes the easy part.

**Similar ones:** comparing all pairs would be about 1.25 × 10¹⁵ comparisons, which is impossible. So I build *candidates*: only titles with the same brand or the same rare word, or the ten nearest neighbours of an embedding. Then a stricter check compares each candidate pair: model number, size, colour. "128 GB" and "256 GB" look almost the same as text and are different products.

**Groups:** union–find joins the pairs. The danger is a chain: A is like B, B is like C, but A isn't like C. So I look at very large groups by hand.

**Quality:** I label a few hundred pairs, including difficult ones, and measure precision and recall. Which one matters more depends on the damage: a wrong merge hides a product, a missed one shows it twice.

Lessons: [Hashing](../08-dsa/03_hashing.ipynb), [Union–find](../08-dsa/15_topological_sort_and_union_find.ipynb), [Embeddings](../07-gen-ai/01-llm-foundations/03_embeddings_and_vector_spaces.ipynb)
</details>

### Statistics and machine learning

**Q6. The new model is right in 91.0 % of 1,000 test cases, the old one in 90.0 % of the same cases. Is the new one better?**

<details><summary>Answer</summary>

Not shown yet. Both models saw the **same** cases, so I only look at the cases where they disagree. Say the new one is right and the old one wrong in 40 cases, and the other way round in 30. That gives the difference of 10.

If both were equally good, those 70 cases would split like coin tosses. A split of 40 to 30 or more extreme happens in about 28 % of all tries (exact test, also known as McNemar's test). So this can easily be chance.

What I do: more test cases, or cross-validation with the same folds for both. And I ask whether one percentage point matters at all. If the new model is slower or harder to explain, "perhaps a little better" isn't a reason to switch.

A common mistake is to compare two separate confidence intervals. That ignores that the cases are the same.

Lessons: [Statistical tests](../03-math/04-statistics/05_common_statistical_tests.ipynb), [Evaluating LLMs](../07-gen-ai/05-prompting-and-evaluation/02_evaluating_llms.ipynb) (uses McNemar's test), [Cross-validation](../05-machine-learning/04-evaluation-and-tuning/03_cross_validation.ipynb)
</details>

**Q7. You tried 200 settings on a validation set of 500 examples, and the best one reaches 84.8 %. What do you expect on new data?**

<details><summary>Answer</summary>

Less. It is the same trap as testing 20 metrics: whoever looks often enough finds something good by chance.

An extreme example shows the size of the effect. Suppose that all 200 settings are equally good, with a true accuracy of 80 %. With 500 examples, each measured value varies by about 1.8 points. The **best** of 200 then shows 84.8 % on average, although nothing is better than 80 %. (I checked this with a simulation.) Real settings differ, and their results are related, so the effect is usually smaller, but the direction is the same.

So I keep a **test set** that I use once, after the choice. With little data, nested cross-validation does the same job. And if several settings lie within the noise, I take the simplest one.

Lessons: [Hyperparameter tuning](../05-machine-learning/04-evaluation-and-tuning/04_hyperparameter_tuning.ipynb), [Hypothesis testing](../03-math/04-statistics/04_hypothesis_testing.ipynb)
</details>

**Q8. Your model gives a customer an 8 % risk of leaving. A voucher costs 10 €. It keeps 3 of 10 customers who would otherwise leave, and each of them is worth 120 €. Do you send it?**

<details><summary>Answer</summary>

No. The expected gain is risk × 0.3 × 120 €. At 8 %, that is 2.88 €, and the voucher costs 10 €. So we lose about 7 € per customer. It pays from a risk of 10 / (0.3 × 120) = **28 %**.

Two conditions are hidden in this calculation:

- The 8 % must be a real probability. A model can sort customers well and still give wrong probabilities. So I check the **calibration** first.
- The "3 of 10" must come from an **experiment** with a group that got nothing. Otherwise we count customers who would have stayed anyway.

The better question is then: whom does the voucher *change*? A customer with a risk of 90 % may have decided already. So I'd keep a random control group in every campaign.

Lessons: [Imbalanced data and thresholds](../05-machine-learning/04-evaluation-and-tuning/05_imbalanced_data.ipynb), [Random variables](../03-math/03-probability/03_random_variables.ipynb), [A/B testing](../03-math/04-statistics/06_ab_testing.ipynb)
</details>

**Q9. A shop trains its recommender every night on the clicks of the day. What goes wrong over time, and why can an A/B test hide it?**

<details><summary>Answer</summary>

The model creates its own training data. Whatever it doesn't show gets no clicks, and without clicks it is never shown. The selection gets narrower, and new products have no chance. Offline tests don't notice, because their data also comes from the old model.

**Against it:** a small share of the places, say 1 to 2 %, gets random or uncertain products. For each shown product, I store the probability with which it was shown. With that, I can weight the clicks and test new models more fairly.

**The A/B test:** if both groups feed one common training set, model B learns from the clicks of group A. The groups influence each other, and the difference often looks smaller than it is. So each version trains on its own data, or I at least say that the result is mixed. And two weeks show clicks, but not whether customers get bored after three months.

Lessons: [Recommender basics](../05-machine-learning/05-practice/03_recommender_systems_basics.ipynb), [Recommendation system](../10-system-design/02-case-studies/13_ml_system_recommendations.md)
</details>

### Models in production

**Q10. Your best feature is "number of orders in the last ten minutes". In the training table it was easy. How does it get into the live service?**

<details><summary>Answer</summary>

**Live:** a stream processor counts order events per customer in a sliding window and writes the number into a fast key–value store. The service reads it with one call. The number expires after ten minutes, otherwise a quiet customer keeps an old value.

**Training:** each row must contain the number that was known **at that moment**, not the number at the end of the day. So I join on "last value before the time of the event". In SQL, that is a window or a join with a time condition. This is where most mistakes happen, because the wrong version gives *better* offline results.

**Both must agree.** I write one definition, log the values that the live model has really seen, and compare them with the training calculation every day.

**If the store is late or down:** the model gets a "missing" value that it also knows from training. A 0 would be a lie.

Lessons: [Stream processing](../10-system-design/01-fundamentals/16_batch_and_stream_processing.md), [Leakage and splitting](../04-data-science/14_data_leakage_and_splitting.ipynb), [MLOps](../05-machine-learning/05-practice/04_mlops_essentials.ipynb)
</details>

**Q11. Your model needs 80 ms of one CPU core per request. At peak, 500 requests arrive per second. How many cores do you need, and what do you try before you buy them?**

<details><summary>Answer</summary>

500 × 0.08 s = **40 cores** that are busy without a break. I plan for 60 % load, so about **67**. At 100 %, the queue would grow with every small peak.

Before that, from cheap to expensive:

1. **Don't calculate live.** Scores for known customers can be made at night.
2. **Cache** answers for inputs that repeat, if they may be a few minutes old.
3. **Look into the 80 ms.** Often most of it is preparing the data, not the model.
4. **A smaller model:** fewer trees, fewer features. I measure what the lost quality costs.
5. **Two steps:** a cheap model handles the clear cases, the expensive one only the rest.
6. **Small batches** of requests, if the model uses matrix operations. The price is a few milliseconds of waiting.

Then I measure p99, not the average, with realistic traffic.

Lessons: [Estimation](../10-system-design/01-fundamentals/01_estimation_and_latency_numbers.md), [MLOps](../05-machine-learning/05-practice/04_mlops_essentials.ipynb), [Memory and performance](../01-python/03-advanced/07_memory_and_performance.ipynb)
</details>

**Q12. The nightly training ran without errors, and all lights are green. But the predictions are nonsense: a supplier now sends prices in cents instead of euros. Where should this have been noticed?**

<details><summary>Answer</summary>

"Green" only means that the program finished. Nobody asked whether the result makes sense. There are four places, from early to late:

1. **At the entrance:** rules for the data. A price between 0.10 and 5,000, no more than 1 % missing values. If a rule fails, the job stops.
2. **Before the training:** compare with last week. A median that is 100 times higher needs a person.
3. **Before the release:** the new model must beat the old one on fresh data *and* pass fixed examples with known answers.
4. **In operation:** first only a small share of the traffic, and an alarm for the distribution of the predictions. It needs no labels, so it works on the first day.

Now: go back to the previous model, repair the data, train again. A tree model is especially quiet here. It never crashes, it just puts every price into its last leaf.

And I talk to the supplier: a change of units needs a notice.

Lessons: [Data cleaning](../04-data-science/08_data_cleaning.ipynb), [MLOps](../05-machine-learning/05-practice/04_mlops_essentials.ipynb), [CI/CD](../02-core-cs/04-software-engineering/09_ci_cd_and_devops.md)
</details>

**Q13. An image model trains on an expensive GPU, but the GPU is busy only 30 % of the time. What is going on?**

<details><summary>Answer</summary>

The GPU probably waits for data. An example with numbers: a batch has 256 images, and the GPU needs 100 ms for it. Four loader processes prepare 200 images per second each, together 800. A batch is then ready every 320 ms, so the GPU works 100 of 320 ms, which is **31 %**.

**The test:** I train for a minute with random numbers that are already in GPU memory. If the GPU is now busy, the data is the brake.

**The repair:** the GPU could take 2,560 images per second. That needs 13 such processes, or less work per image: save the pictures in the final size, and read a few large files instead of a million small ones. Pinned memory and loading ahead help with the last step.

If the CPU has only eight cores, more processes don't help. Then I decode on the GPU or prepare the data once in advance.

Lessons: [Practical deep learning](../06-deep-learning/19_practical_deep_learning.ipynb), [OS for ML engineers](../02-core-cs/02-operating-systems/10_os_for_data_and_ml_engineers.md)
</details>

**Q14. Your model service runs in a container. After about six hours it disappears, without a Python error. The exit code is 137. What happened?**

<details><summary>Answer</summary>

137 is 128 + 9: the process was killed with signal 9, so Python had no chance to write an error. The usual reason is the **memory limit** of the container. I confirm it with the container's status ("OOMKilled") or the kernel log.

Six hours sound like slow growth. I draw memory over time:

- **It climbs steadily:** something collects data. Typical are an `lru_cache` without a limit, a global list of requests, or outputs that are kept together with their computation graph in PyTorch. `tracemalloc` shows where Python's part comes from.
- **It is high from the start and jumps:** each worker process has its own copy of the model. Four workers with a 1.5 GB model need 6 GB before the first request. A single large request then does the rest.

The repair fits the cause: limit the cache, fewer workers with small batches, or a limit for the size of a request. A higher memory limit only moves a leak from six hours to twelve.

Lessons: [OS for ML engineers](../02-core-cs/02-operating-systems/10_os_for_data_and_ml_engineers.md), [Memory and performance](../01-python/03-advanced/07_memory_and_performance.ipynb)
</details>

**Q15. A pull request changes one number: "active customer" now means 30 days instead of 90. The tests are green. How do you review it?**

<details><summary>Answer</summary>

One line of code, but a new meaning. I ask four questions:

1. **Who uses it?** Models, dashboards, perhaps a contract with a partner. A model that was trained with 90 days gets different inputs from tomorrow on.
2. **Old and new side by side.** I'd like a new name, `active_30d`, and not a new meaning for the old one. Then everybody can move when they are ready.
3. **The past.** Is the history calculated again? Otherwise the curve has a step in it, and somebody will explain it with the weather.
4. **Does a test check the border?** Day 30 and day 31, and the time zone.

I also want to see the effect in the description: "active customers fall from … to …". And who decided it? That is a business question, not a question of code.

I'd write this kindly. The author has probably done exactly what the ticket said.

Lessons: [Testing and quality](../02-core-cs/04-software-engineering/08_testing_and_quality.md), [Git and collaboration](../02-core-cs/04-software-engineering/07_git_and_collaboration.md), [MLOps](../05-machine-learning/05-practice/04_mlops_essentials.ipynb)
</details>

**Q16. A Python job runs for four hours every night. Somebody suggests a rewrite in Rust. What do you want to know first?**

<details><summary>Answer</summary>

**Where the four hours go.** A profiler tells me in ten minutes. Then:

- **Waiting** for a database or an API: Rust waits just as long. Better queries, or several requests at a time.
- **A loop over rows:** NumPy, pandas or a window function in SQL often makes this ten to a hundred times faster, in the language that the team knows.
- **Independent parts:** several processes, one per region.
- **A loop that can't be written as a table operation**, such as a state per customer that depends on the step before: here Rust is a good choice, as a small function that Python calls.

The rest sets the limit. If this function takes 3 of the 4 hours and becomes 30 times faster, the job still needs 1 hour and 6 minutes.

And the price: a second language, build steps for each platform, and somebody who can repair it on a Sunday. Does anybody need the result earlier? If not, four hours at night are fine.

Lessons: [NumPy essentials](../04-data-science/02_numpy_essentials.ipynb), [Memory and performance](../01-python/03-advanced/07_memory_and_performance.ipynb), [Window functions](../02-core-cs/01-databases/07_window_functions.ipynb), [Rust bank: Python interop](../09-rust/interview.md#python-interop)
</details>

### Gen AI and the rest

**Q17. You want to search 10 million texts by meaning. Each vector has 1,024 numbers. How much memory do you need, and do you need a special vector database?**

<details><summary>Answer</summary>

10 million × 1,024 × 4 bytes = **41 GB**. With one byte per number, it is 10 GB, and I check on test questions how much quality that costs. The search graph (HNSW with 32 links of 4 bytes per vector) adds only about 1.3 GB.

So it fits into one ordinary server. The question isn't size, but what surrounds it:

- **The texts are already in PostgreSQL:** an extension such as pgvector keeps text, permissions and vectors in one place, with one backup. I'd start there.
- **Many searches per second, frequent changes, complex filters:** a separate search system is worth it. The price is a second store that must stay in step with the first.

I also ask whether 1,024 numbers are necessary. Some models allow shorter vectors: 256 numbers need only a quarter of the memory. And names, codes and article numbers need keyword search in addition.

Lessons: [Vector search](../07-gen-ai/06-rag/03_vector_search_and_ann.ipynb), [Hybrid search](../07-gen-ai/06-rag/05_hybrid_search_and_fusion.ipynb), [Databases in system design](../10-system-design/01-fundamentals/06_databases_in_system_design.md)
</details>

**Q18. An intern asks the company assistant about holiday rules and gets an answer that quotes the salary list. Where is the mistake?**

<details><summary>Answer</summary>

In the **search**, not in the model. The salary list should never have reached the prompt.

**Today:** remove the document from the index, clear the caches, look in the log who else has seen it, and inform the person responsible for data protection.

**The repair:** each piece of text carries the permissions of its document. The search filters by the rights of the logged-in user, *before* the ranking. The identity comes from the login session, never from the chat. If somebody loses a right in the source system, the index must learn it within minutes.

A sentence in the prompt such as "don't reveal salaries" is no protection. The model can be talked out of it.

**Easily forgotten:** a common cache. If the boss asks first and the answer is saved for everybody, the filter doesn't help. The test needs two users with different rights and the same question.

Lessons: [LLM application security](../12-cybersecurity/07-ai-security/01_llm_application_security.ipynb), [LLM platform](../10-system-design/02-case-studies/14_llm_application_platform.md)
</details>

**Q19. "Everybody should be able to ask our database questions in plain language. The LLM writes the SQL." What must be true before you switch it on?**

<details><summary>Answer</summary>

**No damage possible.** The account can only read, and only prepared views without personal data. It works on a replica, with a time limit and a maximum number of rows. Rights per user are enforced by the database. "Only write SELECT" in the prompt is a wish, not a limit.

**Wrong answers are the larger problem.** An error message is harmless. A query that runs and counts each order twice, because of a join, looks convincing. So the model gets a description of the tables with clear definitions ("revenue is without cancelled orders"), and ready-made views for the ten most frequent topics.

**Measured before the start:** 100 real questions with known *results*. I compare the results, not the SQL text, because many queries are right.

**Visible for the user:** the query, the definition that was used, and the number of rows. For decisions about money, a person from the data team checks the number.

Lessons: [Tool use](../07-gen-ai/07-agents/02_tool_use_and_function_calling.ipynb), [Injection](../12-cybersecurity/03-web-application-security/02_injection.ipynb), [Joins](../02-core-cs/01-databases/05_joins.ipynb)
</details>

**Q20. You compare two prompts. An LLM judge prefers the new one in 56 of 100 pairs. Do you switch?**

<details><summary>Answer</summary>

Not because of this number. If both prompts were equally good, a result of 56 to 44 or more extreme would appear in about 27 % of all tries. The 95 % interval for the share runs from 46 to 65 %. To see a true 56 % reliably (80 % power), I need about **540 pairs**.

But first I check the judge, because more pairs don't repair a biased one:

- **Order:** many judges prefer the first answer, so each pair runs twice, with the sides swapped.
- **Length:** a longer answer often wins without being better.
- **Agreement with people:** two colleagues label 50 pairs. If the judge disagrees with them often, its votes are worth little.

If the interval still contains 50 %, I take the cheaper or shorter prompt. And I look at the 44 lost pairs. If the new prompt fails at one type of question, an average hides that.

Lessons: [Evaluating LLMs](../07-gen-ai/05-prompting-and-evaluation/02_evaluating_llms.ipynb), [Confidence intervals](../03-math/04-statistics/03_confidence_intervals.ipynb)
</details>

**Q21. Users of your chat always write short messages. Why does each answer cost more than the one before, and what do you do?**

<details><summary>Answer</summary>

The model has no memory, so each call sends the **whole history** again. Say each turn adds 500 tokens. The 20th call then sends about 10,000. All 20 calls together send 500 × (1 + 2 + … + 20) = **105,000** tokens, for a conversation of only 10,000. With 40 turns, it is 410,000: twice as long, four times the price. It is the same sum as in a nested loop, O(n²).

What helps:

- **Prompt caching:** the beginning stays the same, so the provider charges less for it. This only works if I never change the beginning.
- **Summarise old turns.** The price: details get lost, and the cache starts again.
- **Keep facts outside** (order number, name) and send only what the question needs.
- **A clear end:** after a change of topic, a new conversation begins.

I look at the longest 5 % of conversations first. They often cause a large part of the bill.

Lessons: [Cost and latency](../07-gen-ai/04-inference-and-serving/05_cost_and_latency_engineering.ipynb), [Complexity](../08-dsa/01_complexity_analysis.ipynb), [Memory of agents](../07-gen-ai/07-agents/03_memory_planning_and_reflection.ipynb)
</details>

**Q22. The answer of the model should appear word by word. What changes on the way from the model to the browser?**

<details><summary>Answer</summary>

The answer is no longer one package but a connection that stays open for many seconds. Server-sent events (SSE) are enough, because only the server speaks.

What I check on the way:

- **Proxies and balancers** must not collect the answer first, and their time limit must be longer than the longest answer.
- **Errors in the middle:** the status 200 has already been sent. So I need an error message inside the stream, and the page must show that the answer is incomplete.
- **The user closes the page:** the generation must stop. Otherwise we pay for words that nobody reads.
- **Filters:** a check at the end comes too late. I hold back a sentence and check in pieces.
- **Function calls and JSON** are used only when they are complete.

The total time stays the same. What gets better is the time to the first word, so that is the number I measure.

Lessons: [APIs and real-time communication](../02-core-cs/03-networking/07_apis_rest_grpc_graphql_websockets.md), [Inference fundamentals](../07-gen-ai/04-inference-and-serving/01_inference_fundamentals.ipynb)
</details>

**Q23. "Let's send all support tickets to an LLM provider and let it sort them." Which questions do you ask first?**

<details><summary>Answer</summary>

1. **What is in them?** Names, addresses, perhaps health or payment data. I read 50 tickets before I answer.
2. **What do we need?** For sorting, the text without names is usually enough. So we remove or replace personal data on our side. That never catches everything, so it isn't the only measure.
3. **What does the contract say?** Where the data is processed, how long it is kept, whether it is used for training, and who else gets it. The person responsible for data protection decides this, not I. (General information, not legal advice.)
4. **Is there a simpler way?** With 5,000 tickets that have already been sorted, a small classifier in our own house may do the job. An open model on our own server is the way between.

Then a small test: 500 cleaned tickets, compared with the sorting by people. If the gain is small, the discussion about data ends by itself.

Lessons: [Hallucinations, safety and guardrails](../07-gen-ai/05-prompting-and-evaluation/03_hallucinations_safety_and_guardrails.ipynb), [Governance](../12-cybersecurity/05-defensive-operations/05_frameworks_and_governance.md), [Text features](../04-data-science/13_feature_engineering_advanced_and_selection.ipynb)
</details>

### People and technology

**Q24. The A/B test has run for four days, and version B leads by 12 %. The head of sales wants to stop now and switch. What do you say?**

<details><summary>Answer</summary>

I don't start with p-values. About like this:

"I'm happy about the lead too. But in the first days, the numbers jump. If we stop whenever it looks good, we often choose a version that is no better. And we haven't seen a weekend yet, when other customers buy. We agreed on two weeks because we need that many customers. On the 14th, you get a clear answer from me."

Then I offer something: "I check every day that B does no harm. If something breaks, we stop at once."

If the pressure is real, there is an honest way: test methods that allow early looks, with stricter limits. They must be chosen **before** the start.

If they still decide to switch, it is their right. I write down what we know and what we don't. Then I suggest keeping a small group on the old version, so that we can still learn the true effect.

Lessons: [A/B testing](../03-math/04-statistics/06_ab_testing.ipynb), [Project management](../02-core-cs/04-software-engineering/05_project_management_essentials.md)
</details>

**Q25. Your manager asks: "Why do we need a churn model? Can't we just ask a chatbot who will leave?"**

<details><summary>Answer</summary>

It is a fair question, so I answer it without a smile.

"The chatbot has never seen how *our* customers behave before they leave. We have a table with 200,000 customers and know who left. A classic model learns exactly from that. It gives each customer a probability that we can check, it costs almost nothing per customer, and we can see which columns matter."

"But a language model can help with what the classic model can't read: 30,000 complaints. It can turn each of them into a few columns, such as the topic and how angry the text is. And it can draft the letters."

Then I offer a small test: both ways on last year's customers, one week of work, compared by "how many of the 1,000 with the highest risk really left?". A number ends this discussion better than my opinion.

Lessons: [Gradient boosting](../05-machine-learning/02-supervised/06_gradient_boosting.ipynb), [What is generative AI?](../07-gen-ai/01-llm-foundations/01_what_is_generative_ai.ipynb), [Data science workflow](../04-data-science/01_data_science_workflow.ipynb)
</details>

**Q26. On Thursday you notice that your credit model rejects people from one district twice as often. The launch is on Monday. What do you do?**

<details><summary>Answer</summary>

I say it **on Thursday**, to the person who is responsible for the launch, with the numbers and without a verdict.

Then I check, in this order: is it a mistake in the data? Which feature drives it, perhaps the postcode or something that stands for it? And the most important number: among people who *would have* paid back, how many are rejected in each group? A different rejection rate alone doesn't prove unfair treatment, but it needs an explanation.

One trap: the old data only knows the people who got a loan. If the district was treated badly before, the model learns that as truth.

By Friday, I offer choices: a later launch, a launch where people check every rejection, or a launch without this district's feature, tested again. I also say which one I recommend.

The law has rules for credit decisions, so legal and data protection must be involved. If somebody says "launch and don't mention it", I write down my warning and take it one level higher.

Lessons: [Interpretability](../05-machine-learning/04-evaluation-and-tuning/06_model_interpretability.ipynb), [ML project](../05-machine-learning/05-practice/06_ml_project_end_to_end.ipynb)
</details>

**Q27. An experienced colleague proudly presents a model with an AUC of 0.97. You suspect that one feature knows the future. How do you bring it up?**

<details><summary>Answer</summary>

First I check whether I'm right: when is this column filled? Does the score fall without it? Ten minutes of work turn a suspicion into a fact, or save me from being wrong in public.

Then I talk to the colleague **alone**, with a question: "I wanted to understand the column `last_contact_reason`. When does it get its value? It looks to me as if it is only filled after a customer has cancelled. Without it, I get 0.81. Do you see the same?" This leaves room for something that I don't know.

If the decision falls in this very meeting, I can't wait. Then I ask the question there, about the data and not about the person.

If I'm right, we tell the others together, and we add a check to the project: for each feature, the time when its value is known.

**As a story in an interview:** say what you did, how the colleague reacted, and what changed afterwards. Not how clever you were.

Lessons: [Leakage and splitting](../04-data-science/14_data_leakage_and_splitting.ipynb), [Git and collaboration](../02-core-cs/04-software-engineering/07_git_and_collaboration.md)
</details>

**Q28. The management needs the sales forecast at 3 p.m. At noon you see that 12 % of the sales are missing since Tuesday. What do you deliver?**

<details><summary>Answer</summary>

A number, a range and a clear sentence about the gap. Neither silence nor a perfect report tomorrow.

**12:00–13:00:** *which* 12 %? If all missing sales come from three shops, I know the hole. If they are spread by chance, that is a different case. I call the person who runs the system: will the data come back?

**13:00–14:30:** two calculations. One with the gap filled in, for example with the same weekday of the last four weeks for these shops. One without these shops. If both lead to the same decision, the gap doesn't matter today.

**15:00:** "We expect 4.1 to 4.4 million. Since Tuesday, three shops send no data, and I estimated them. The range includes that. An exact number comes on Friday."

I never fill the hole and keep quiet about it. If somebody finds it later, nobody believes the next forecast. Afterwards comes an alarm for missing shops, so that we notice it on Tuesday.

Lessons: [Data cleaning](../04-data-science/08_data_cleaning.ipynb), [Time series](../05-machine-learning/05-practice/02_time_series_forecasting.ipynb)
</details>

---

## Where to go from here

- [Mock interview sets](06_mock_interview_sets.md): 19 rounds with a clock, a scoring sheet and three full loops.
- [Progress tracker](07_progress_tracker_template.md): the mistakes log and the weekly review.
- [System design bank: phrases that help and phrases that hurt](../10-system-design/interview.md#phrases-that-help-and-phrases-that-hurt), useful far beyond system design.
