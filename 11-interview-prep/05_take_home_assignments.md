# Take-home assignments — a small project, a deadline, and one clear page at the end

**11 · Interview preparation · Lesson 05** · ~90 min · Level: Core · Prerequisites: [data-science case study, end to end](../04-data-science/16_ds_case_study_end_to_end.ipynb), [leakage and splitting](../04-data-science/14_data_leakage_and_splitting.ipynb) · updated: 2026-12-30

## What you'll learn

- Know what the people who grade a take-home look for, and what they ignore.
- Ask the right questions before you start, and decide whether to accept at all.
- Plan a "four-hour" task, and react when it obviously takes twenty hours.
- Follow a path from reading the task to a one-page summary, with templates to copy.
- See one small task solved from beginning to end.
- Use AI tools honestly, protect confidential data, and present your work in ten minutes.

## Big picture

A restaurant invites a cook for a trial evening. Nobody expects a new menu. The chef watches other things. Does the cook taste the food? Is the kitchen clean afterwards? Does the plate leave on time?

A take-home assignment is such an evening. You get a small task and some data, you work alone, and you send back a result. The graders don't look for the best possible model. They ask: **"Would I like to receive this work from a colleague?"**

| | Live round | Take-home |
|---|---|---|
| Time | 45 to 60 minutes | a few hours, on your own schedule |
| Shows | how you think under pressure | how you work, write and decide |
| Main danger | silence | spending ten times too long |
| Afterwards | nothing | often a talk about your solution |

The technical content is in the other tracks. This guide is about the project around it. All companies, people and data are invented. The results in the worked example come from the printed code.

## 1. Typical tasks

| Kind | Sounds like | What usually counts most | Typical trap | Refresh with |
|---|---|---|---|---|
| **Analysis** | "Here is a CSV. What should we do?" | a clear answer to a business question | twenty charts, no recommendation | [EDA case study](../04-data-science/10_eda_case_study.ipynb) |
| **Model** | "Predict …, and explain your choices." | an honest evaluation against a baseline | leakage, a random split of time data | [ML project end to end](../05-machine-learning/05-practice/06_ml_project_end_to_end.ipynb) |
| **SQL** | "Answer these five questions." | correct joins, readable queries | duplicated rows after a join | [joins](../02-core-cs/01-databases/05_joins.ipynb) |
| **Small service** | "Put this model behind an API." | it starts with one command, has tests, and handles bad input | missing instructions | [testing and quality](../02-core-cs/04-software-engineering/08_testing_and_quality.md) |
| **RAG or prompt task** | "Answer questions from these documents." | a test set, and errors that you have read | a nice demo without a measurement | [RAG evaluation](../07-gen-ai/06-rag/07_rag_evaluation_and_failure_modes.ipynb) |

## 2. What graders look for

Companies rarely publish their forms. This rubric is an **example** for your own practice:

| Criterion | Weight | Full points when … |
|---|---|---|
| **Question and decision** | 25 | the first lines answer the question that was asked, with a recommendation |
| **Method** | 25 | clean data, a fair split, a baseline, a metric that fits the decision, no leakage |
| **Communication** | 20 | a person without technical knowledge understands page one |
| **Code** | 15 | it runs with one command on another computer, and reads easily |
| **Honest limits** | 10 | weak points, open questions and the next step are named |
| **Extras** | 5 | something useful that nobody asked for |
| **Total** | **100** | |

Look at the last two rows. An extra model brings at most 5 points. Three honest sentences about its limits bring 10. Graders often have only a few minutes for the first look. So the most important page is the first one.

## 3. Before you start

### Questions to ask

Read the task twice, and send **one** short message with all your questions:

1. How much time do you expect, and is there a deadline?
2. Who will read it: a technical person, a manager, or both?
3. Which result matters most if I can't finish everything?
4. Which format do you want: notebook, repository, slides?
5. Which tools may I use? Are AI assistants allowed?
6. May I keep my code, and what happens to the data afterwards?

If nobody answers, write your assumptions into the README and go on. "I assumed that late means more than 5 minutes after the promise" is a good sentence.

### When it obviously takes twenty hours

Some tasks say "about four hours" and ask for a cleaned database, three models, an API, a dashboard and slides. Don't work through the weekend in silence. Estimate it, then choose:

```mermaid
flowchart TD
    A["Estimate each part<br/>in hours"] --> B{"Sum is close to<br/>the stated time?"}
    B -- yes --> C["Accept and<br/>plan the hours"]
    B -- no --> D["Ask: which part<br/>matters most?"]
    D --> E{"Clear answer?"}
    E -- yes --> F["Do that part well,<br/>sketch the rest in words"]
    E -- no --> G{"Do you want this job,<br/>and have the time?"}
    G -- yes --> H["Set your own limit<br/>and write it on page one"]
    G -- no --> I["Decline politely or<br/>offer another format"]
```

A message that you can adapt:

> Thank you for the task. I estimate about 20 hours for all parts, and the description says four. I'd suggest that I do the analysis and one model properly, and describe the API and the dashboard in half a page. Would that give you what you need?

This isn't a complaint. Estimating work and offering a smaller version is part of the job.

### When to decline

Saying no is allowed. Good reasons are:

- The task is large, unpaid, and nobody from the company has talked with you yet.
- It looks like real work that the company will use: their live data, their current problem, a finished product.
- You would have to accept rules that you can't keep, for example to give away all rights to your code.
- You don't have the time. A half-hearted solution costs hours and rarely helps.

Offer something instead: "I can't do this next to my job. I'd gladly walk you through a similar project of mine, or solve a smaller task live." Some companies agree. If they don't, you know something about them.

## 4. Four hours, planned

| Minutes | Step | Result |
|---|---|---|
| 15 | read the task, write the question in one sentence | sentence, list of assumptions |
| 40 | look at the data, clean it | a table you trust, a list of repairs |
| 30 | split, metric, baseline | the first honest number |
| 50 | **one** improvement | a comparison |
| 30 | check: errors, limits, does it make sense | what you believe, and what you don't |
| 45 | write the summary and the README | page one |
| 30 | run everything from zero, final check | a clean package |
| **240** | | |

Almost a third of the time, 75 of 240 minutes, goes into writing and the final check. That feels like too much. It isn't, because this is the part that everybody reads.

Two rules protect the plan. **Set a timer for each step.** And **have something that you could send after 90 minutes**: cleaned data, a baseline and three sentences. Everything after that is an improvement and not a rescue.

## 5. The path, step by step

1. **Read the task.** Mark every verb: "analyse", "predict", "recommend". Each one needs an answer in your result. Then write down who decides what with it.
2. **Look at the data.** Number of rows, types, gaps, duplicates, impossible values, time range. Ask of each column: *when is this value known?* Write down every repair, with the number of rows.
3. **Baseline.** What does the company do today? If you don't know, use the simplest rule: the average, last week, or "always no".
4. **One improvement.** Choose the one with the best reason. A second and a third model rarely change the recommendation.
5. **Evaluation.** Use data that the solution hasn't seen, and a metric that fits the decision. Then look at ten errors by hand.
6. **Write-up.** Answer first, then reasons, then limits. Write it as if the reader stops after five lines.

### A folder to copy

```text
take-home/
├── README.md            how to run it, assumptions, where to find what
├── summary.pdf          one page, for a reader without code
├── requirements.txt     exact versions
├── analysis.ipynb       a readable story, run from top to bottom
├── src/
│   ├── prepare.py       cleaning and split
│   └── model.py         baseline, model, evaluation
├── tests/
│   └── test_prepare.py  two or three checks of the cleaning
└── data/                empty; the README says which file goes here
```

For a small analysis, the first four are enough. Folders without content don't impress anybody.

### README template

```markdown
# <Task> — <your name>, <date>

**Answer in two sentences:** …

## Run it
1. Python 3.x, `pip install -r requirements.txt`
2. Put `<file>.csv` into `data/`
3. `python src/model.py` (about 1 minute; prints the table of the summary)

## Assumptions
- "Late" means more than 5 minutes after the promised time.

## What I did, and what I left out
- Done: … · Left out because of the time limit: …

## Time and tools
- About 4 hours. AI tools: <which, for what, and how I checked the result>
```

### Template for the one-page summary

```markdown
# <The answer as a sentence, not the topic>

**Recommendation:** what to do, who does it, from when.

**Why:** the two or three most important numbers, each with a comparison.
<one chart or one small table>

**How sure am I?** What the numbers can't show. The largest assumption.

**Next step:** the first thing I'd do with one more week.
```

## 6. A worked example

**The task (invented).** *"Dinnerwren delivers meals. The app promises a delivery time. Many customers complain about late orders. The file has 8 weeks of orders from 12 kitchens. (1) When and where are we late? (2) Can you make a better promise than our formula, 15 minutes + 4 minutes per km? Please spend about four hours, and send code and one page."*

There is no file here, so we create the data. That also has an advantage: we know the truth that is hidden in them.

```python
import numpy as np
import pandas as pd

rng = np.random.default_rng(42)
n = 12_000
day = pd.Timestamp("2026-09-07") + pd.to_timedelta(rng.integers(0, 56, n), unit="D")    # 8 weeks from a Monday
hour = rng.choice([11, 12, 13, 17, 18, 19, 20, 21], n, p=[.06, .14, .10, .10, .20, .20, .13, .07])
df = pd.DataFrame({"ordered_at": day + pd.to_timedelta(60 * hour + rng.integers(0, 60, n), unit="min"),
                   "kitchen": rng.integers(1, 13, n), "distance_km": rng.gamma(4, 0.7, n).round(1),
                   "items": 1 + rng.poisson(1.8, n)})
rush = df["ordered_at"].dt.hour.isin([18, 19])
overloaded = rush & df["kitchen"].isin([3, 8, 11])                       # the effect we hide in the data
df["courier_wait_min"] = rng.gamma(2, 1 + 1.5 * overloaded).round(1)     # only known after the delivery
df["promised_min"] = (15 + 4 * df["distance_km"]).round()                # the company's formula today
df["delivered_min"] = (6 + 1.3 * df["items"] + 2 * rush + 4 * overloaded + 3.4 * df["distance_km"]
                       + df["courier_wait_min"] + rng.gamma(3, 2.4, n)).round(1)
df.loc[rng.choice(n, 240, replace=False), "distance_km"] = np.nan        # the usual dirt: gaps,
df.loc[rng.choice(n, 30, replace=False), "delivered_min"] = 600          # orders that nobody closed,
df = pd.concat([df, df.sample(150, random_state=1)], ignore_index=True)  # and duplicates
```

**Minutes 0–15: read.** There are two jobs: *find* the late orders, and *improve* the promise. The reader is a manager. The decision: which time does the app show, and what do the kitchens change? The assumption, written down: an order is late if it arrives more than 5 minutes after the promise.

**Minutes 15–85: data, split, baseline.** The baseline exists already: it's the company's formula. The data have a time order, so the last two of the eight weeks are the test. We split *before* we explore. Otherwise, the test weeks would help us to find the pattern that we then "confirm" with them.

```python
clean = df.drop_duplicates().query("delivered_min < 240").copy()
clean["hour"], clean["weekday"] = clean["ordered_at"].dt.hour, clean["ordered_at"].dt.day_of_week
clean["rush"] = np.where(clean["hour"].isin([18, 19]), "18-20 h", "other")
clean["late"] = clean["delivered_min"] > clean["promised_min"] + 5
is_test = clean["ordered_at"] >= "2026-10-19"                            # the last 2 of 8 weeks
train, test = clean[~is_test].copy(), clean[is_test].copy()
print(f"{len(df):,} rows, {len(clean):,} after cleaning: {len(train):,} to learn, {len(test):,} to test")
print(f"late by more than 5 minutes: {train['late'].mean():.1%}")

table = train.pivot_table(index="kitchen", columns="rush", values="late").sort_values("18-20 h", ascending=False)
print((100 * table).round(1).head(5).to_string())
for part in (train, test):
    part["hot"] = part["kitchen"].isin(table.index[:3]) & (part["rush"] == "18-20 h")
share = train.loc[train["hot"], "late"].sum() / train["late"].sum()
print(f"3 kitchens at 18-20 h: {train['hot'].mean():.0%} of the orders, {share:.0%} of the late ones")
```

```text
12,150 rows, 11,970 after cleaning: 9,030 to learn, 2,940 to test
late by more than 5 minutes: 34.9%
rush     18-20 h  other
kitchen                
11          89.3   26.2
3           85.7   26.9
8           84.7   24.9
4           39.7   26.8
9           38.8   23.3
3 kitchens at 18-20 h: 10% of the orders, 26% of the late ones
```

**What just happened:** 150 duplicates and 30 orders with a delivery time of 600 minutes are gone. (600 looks like an order that nobody closed. That is an assumption for the README.) More than a third of the orders are late, so the promise is too short *everywhere*. And three kitchens fail between 18 and 20 h: they have 10 % of the orders and 26 % of the late ones.

The 240 orders without a distance stay in. The company's promise exists for them, and the model can handle gaps.

One column is a trap: `courier_wait_min`, the time that the courier waited in the kitchen. With it, the model's average error falls from 3.6 to 3.3 minutes. But nobody knows this value when the customer orders. It stays out, and the README says why.

**Minutes 85–135: the improvement.** The first look suggests a simple rule: add some minutes for everybody, and more for the three kitchens in the evening. How many? So many that 80 % of the training orders arrive within the promise. Then we compare the rule with a model that aims at the same 80 %.

```python
from sklearn.ensemble import HistGradientBoostingRegressor

known = ["kitchen", "distance_km", "items", "hour", "weekday"]           # known when the order comes in


def predict(columns, quantile):
    model = HistGradientBoostingRegressor(loss="quantile", quantile=quantile, max_iter=150, learning_rate=0.05, random_state=0)
    return model.fit(train[columns], train["delivered_min"]).predict(test[columns])


too_short = (train["delivered_min"] - train["promised_min"]).groupby(train["hot"]).quantile(0.8).round()
promises = {
    "formula today": test["promised_min"],
    f"formula + {too_short[False]:.0f}, or + {too_short[True]:.0f}": test["promised_min"] + test["hot"].map(too_short),
    "model": predict(known, 0.8).round(),
}
for name, minutes in promises.items():
    late = (test["delivered_min"] > minutes + 5).mean()
    print(f"{name:20s} average promise {minutes.mean():.1f} min, late {late:.1%}")
```

```text
formula today        average promise 26.1 min, late 33.9%
formula + 7, or + 16 average promise 34.0 min, late 4.6%
model                average promise 33.2 min, late 5.0%
```

**What just happened:** the rule cuts late orders from 33.9 % to 4.6 %. (Not to 20 %, because an order counts as late only after 5 more minutes.) The model reaches 5.0 % with a promise that is 0.8 minutes shorter on average. The gap between rule and model is small, and it could be chance: −0.4 points, with a 95 % interval from −1.0 to +0.2.

**Minutes 135–165: check.** The rule must also work where the problem is. In the three kitchens in the evening, late orders fall from 88 % to 5 % (293 test orders). Elsewhere they fall from 28 % to 5 %. The price is visible too: the average promise grows from 26 to 34 minutes. Some customers may not order at all when they see "34 minutes". The data can't tell us how many.

**The decision: recommend the rule, not the model.** It's just as good. It's one line in the app, and everybody understands it. The model goes into the appendix. The remaining 75 minutes belong to the page and the final check.

### The finished page

> **Dinnerwren promises too little time. Two extra numbers would cut late orders from 34 % to about 5 %.**
>
> **Recommendation**
> 1. Add **7 minutes** to every promise. For kitchens 3, 8 and 11 between 18 and 20 h, add **16 minutes** instead.
> 2. Find out why these three kitchens are slow in the evening. They have 10 % of the orders and 26 % of the late ones.
>
> **Why.** Tested on the last two weeks (2,940 orders), which I didn't use to find the numbers:
>
> | Promise | Average promise | Late by more than 5 minutes |
> |---|---|---|
> | Formula today | 26 minutes | 33.9 % |
> | **With the extra minutes** | 34 minutes | **4.6 %** |
> | Machine-learning model | 33 minutes | 5.0 % |
>
> The model isn't better than the simple rule, so I wouldn't run one.
>
> **How sure am I?** The improvement is large and also holds in the difficult kitchens. I don't know whether a longer promise costs orders. I removed 30 orders with a time of 600 minutes, because I think that nobody closed them. Please confirm this.
>
> **Next step.** Show the new promise to half of the customers for two weeks. Compare completed orders and complaints.

Why is this page good? The headline is the answer. There are three numbers and not thirty. It admits that the fancy solution wasn't needed. And it names the risk that could turn the recommendation around.

## 7. AI tools and confidential data

### Follow the company's rule

There is no common rule. These companies publish guidance for their candidates (all pages read in December 2026):

| Company | Take-home |
|---|---|
| [Anthropic](https://www.anthropic.com/candidate-ai-guidance) (updated July 2025) | without its AI assistant, unless the company says otherwise |
| [Thumbtack](https://careers.thumbtack.com/ai-interview-guidelines) (no date on the page) | only if the task allows it, and you must be able to explain your work |
| [Datadog](https://careers.datadoghq.com/candidate-experience/interviewing-at-datadog-ai-guidelines/) (updated May 2026) | the work must reflect your own thinking; expect live questions about it |
| [CoderPad](https://coderpad.io/careers/using-ai-in-interviews/) (changed November 2025) | allowed in all interviews, if you are open about it |

Rules change, so read the page of *your* company. If there is no rule, ask. If you can't ask, use AI only as you would tell the interviewer to their face.

**Say what you used.** One honest line in the README is enough:

> AI tools: I used an assistant to draft the plotting code and to correct my English. The analysis, the split and the recommendation are my own. I checked every number by running the code again.

**Be able to explain every line.** In the talk afterwards, somebody may point at a line and ask: "Why this value?" If you don't know, the line harms you more than its absence would. A simple test: delete a function and write it again from memory. If you can't, simplify it until you can.

### Protect what isn't yours

- **Don't paste the company's data or task into a public AI service** unless the company allows it. Work with column names and invented rows instead.
- **Don't publish the task or your solution.** A public repository also spoils the task for others. Use a private one, or send a ZIP file.
- **Don't commit the data.** Put `data/` into `.gitignore`, and delete the file when the process is over.
- **For your portfolio,** build a *similar* project with open or generated data, like the one above. Then you own all of it.

## 8. The talk afterwards

Often you present your work to two or three people. Ten minutes are short:

| Minutes | Content |
|---|---|
| 1 | the question and your answer, in two sentences |
| 1 | the data: what you got, what you repaired |
| 3 | the main result, with **one** chart or table |
| 2 | how you got there: baseline, one improvement, test |
| 1 | what surprised you or went wrong |
| 1 | limits |
| 1 | the next step |

Begin with the answer. "I'll come to the result at the end" works for a crime novel, and not here. Practise twice with a clock.

| Usual question | What they want to know | A good beginning |
|---|---|---|
| "What would you do with two more weeks?" | can you set priorities | "First the test with half of the customers, because the largest risk is there. A better model comes last." |
| "Why this metric?" | does it follow from the decision | "Customers feel lateness, not the average error." |
| "Why didn't you use a neural network?" | do you choose by need | "The rule was as good as the model. I had no reason to go further." |
| "What breaks when this runs every day?" | have you thought about operation | "Kitchens change. I'd recalculate the minutes every month and watch the late share per kitchen." |
| "What if a kitchen is new?" | the edges of your solution | "It gets the general 7 minutes until it has a few hundred orders." |
| "What did the AI do?" | honesty, and understanding | say it plainly, and explain the part |

If they find a mistake, thank them, think aloud, and say what it changes: "You're right, this counts some orders twice. The share of late orders would move, but I don't expect a different recommendation. I'd check it like this …"

## Visualize it

Where the four hours go, and when you could stop:

```mermaid
flowchart LR
    A["Read, look<br/>at the data<br/>55 min"] --> B["Split and<br/>baseline<br/>30 min"]
    B --> S1(["1 h 25 min<br/>you could<br/>send this"])
    S1 --> C["Improve<br/>and check<br/>80 min"]
    C --> D["Write and<br/>final check<br/>75 min"]
    D --> S2(["4 h<br/>send"])
```

**Reading the diagram:** the first milestone comes after 85 minutes. From there on, you always have something to send. If the improvement fails, you still have a baseline and time to write. People who write last, and only if time is left, often send a good model that nobody understands.

## Common mistakes

- **No answer on page one.** You tell the story in the order in which you worked → put the recommendation first and the path after it.
- **Twenty hours for a four-hour task, without saying so.** You want to shine, and set a level that you can't keep → keep to the limit, and list what you left out.
- **No baseline.** A mean error of 3.6 minutes means nothing alone → compare it with today's method.
- **Exploring all data before the split.** The pattern and its proof come from the same rows → split first, especially with time data.
- **Using a column from the future.** It makes the best score of all → ask when each value is known.
- **Code that runs only on your computer.** Absolute paths, missing versions, cells in the wrong order → run it from zero in a new folder.
- **Hiding weak points.** Graders find them anyway → name them, and say how you would check them.

## Interview corner

**Q1. Your model beat the baseline by very little. Did you fail?**

<details><summary>Answer</summary>

No. You found out that the simple solution is good enough, and that saves the company a system to run. Show the comparison with an interval, recommend the simple solution, and say when you would think again: "With live data about how busy each kitchen is, a model could be better. I'd test that next."
</details>

**Q2. The data have an obvious error. Do you ask or decide?**

<details><summary>Answer</summary>

Ask if the answer changes the result, and go on in the meantime with a written assumption. Calculate both versions if that is cheap: "With these 30 orders, the late share is 0.2 points higher." Then the reader sees whether the question matters.
</details>

**Q3. How do you show that your solution can be trusted?**

<details><summary>Answer</summary>

Four things: a test on data that weren't used for the decision; a comparison with today's method; an interval or a second period instead of a single number; and a look at groups where it could fail, such as single kitchens. Then somebody else must be able to run it and get the same numbers: fixed seed, exact versions, one command.
</details>

**Q4. "You didn't build the dashboard that we asked for."**

<details><summary>Answer</summary>

Point to the place where you said so: "Yes. All parts would have taken about 20 hours, so I did the analysis first. That's on page one. The dashboard would show the late share per kitchen and hour. I'd need about half a day for it." It works only if you wrote it down *before* they asked.
</details>

## Exercises

### Exercise 1 — cut it down (easy)

You get this task with the note "about 4 hours": *"Clean our customer table. Predict which customers will leave. Compare at least four models. Build an API with Docker, a dashboard for the sales team and ten slides."* Estimate each part, choose a scope for four hours, and write a message of at most five sentences. Take 20 minutes.

**Give yourself a point for each:** the sum is shown · the question of the company stays at the centre · the message offers something · it's friendly and short · it asks one clear question.

<details><summary>Solution</summary>

One possible estimate in hours: cleaning 3, one honest model with evaluation 3, three more models 3, API with Docker 4, dashboard 4, slides 3. The sum is **20 hours**.

**Scope for four hours:** clean only the columns that you need, one baseline, one model, and one page that says whom the sales team should call. API and dashboard get three sentences each.

> Thank you, the task looks interesting. I estimate about 20 hours for all parts. In four hours, I can clean the most important columns, build one model with an honest test, and write one page for the sales team. I'd describe the API and the dashboard in words and explain them in our talk. Is that the right priority for you, or is the API more important?
</details>

### Exercise 2 — repair a summary (medium)

Rewrite this text in at most 90 words, answer first: *"In this project I analysed the data with pandas and seaborn. First I removed duplicates. Then I made 14 plots. Then I trained a gradient-boosting model with 150 trees and a learning rate of 0.05. The mean absolute error is 3.6 minutes. With more time I would tune the hyperparameters."* Use the facts from section 6.

<details><summary>Solution</summary>

> **The app promises too little time. Seven extra minutes, and 16 for three kitchens in the evening, would cut late orders from 34 % to about 5 %.** I tested this on two weeks that I hadn't used before. A machine-learning model isn't better, so I recommend the simple rule. Open question: do longer promises cost orders? I'd test that with half of the customers for two weeks.

What changed: the answer comes first, and tools and settings are gone, because they belong in the README. The error of 3.6 minutes is gone too, since it had no comparison and doesn't matter for the decision. "Tune the hyperparameters" became a next step with a reason.
</details>

### Exercise 3 — four hours, real conditions (hard)

Dinnerwren sends new data, and the problem is a different one. In the first code block of section 6, change the seed from 42 to 7, and replace the line that starts with `overloaded` by:

```python
secret = np.random.default_rng(99)                                       # don't print it!
overloaded = (df["kitchen"].isin(secret.integers(1, 13, 2))
              & df["ordered_at"].dt.hour.isin(secret.choice([11, 12, 13, 17, 20, 21], 3, replace=False)))
```

Set a timer for four hours. Find out when and where the orders are late, make a better promise, and write one page. Use the templates of section 5. Then give yourself points with the rubric of section 2, and present the page to somebody in ten minutes.

<details><summary>Solution</summary>

**If you copied section 6, you missed it.** The table "18-20 h against other" shows three kitchens a bit above the rest, and no real problem. The right look is kitchen × **hour**. Late orders in the training weeks, in percent:

| Kitchen | 11 h | 12 h | 13 h | 17 h | 18 h | 19 h |
|---|---|---|---|---|---|---|
| **7** | 29 | **68** | **67** | **77** | 34 | 35 |
| **12** | 32 | **77** | **73** | **72** | 40 | 38 |
| 1, for comparison | 32 | 21 | 22 | 29 | 40 | 43 |

**Answer:** kitchens 7 and 12 are overloaded from 12 to 14 h and from 17 to 18 h. That's 5 % of the orders and 12 % of the late ones. As before, the promise is too short everywhere (32 % late).

**A better promise:** + 7 minutes, and + 13 instead in these kitchens and hours. In the test weeks, late orders fall from 30.7 % to **3.9 %**, and the average promise rises from 26.3 to 33.6 minutes. The model with 80 % reaches 5.3 % at 32.7 minutes.

**A careful sentence for the page:** the table has 96 cells, and some hold fewer than 30 orders. A single high cell can be chance. Here, the same three hours are high in both kitchens, and the test weeks confirm it.

**Points:** no recommendation in the first two lines means at most 10 of 25 for "question and decision". A random split instead of a split by time costs half of the "method" points.
</details>

## The last thirty minutes

Copy this list into your notes. Stop improving, and start checking:

- [ ] **0–10 · Run it from zero.** New folder, new environment, only the README's commands. Do the numbers match the summary?
- [ ] **10–15 · Read the task again.** Is every question answered? Is everything that you left out mentioned?
- [ ] **15–20 · Read page one aloud.** Is the first sentence the answer? Does every number have a unit and a comparison?
- [ ] **20–24 · Clean up.** No dead code, no absolute paths, no passwords, no company data. File names make sense.
- [ ] **24–27 · Be honest.** Assumptions, limits, time spent and AI tools are in the README.
- [ ] **27–30 · Send it.** The right file, names spelled correctly, and a message of three sentences. Open your own attachment once.

Then stop. A small typing error matters less than a night without sleep.

## Recap

- A take-home shows how you work. Graders ask whether they would like to get this from a colleague.
- Send one message with all questions. If four hours are twenty, say so and offer a smaller version.
- Order of work: question, data, split, baseline, one improvement, check, one page.
- Have something that you could send early. Reserve almost a third of the time for writing and checking.
- The simple solution may win. Showing that is a result.
- Follow the company's rule about AI, say what you used, and explain every line.
- Don't publish the task or the data.

## Go deeper

- [Cookiecutter Data Science](https://cookiecutter-data-science.drivendata.org/) — a well-known folder structure, with the reasons behind it. Take only what you need.
- [Make a README](https://www.makeareadme.com/) — what belongs in a README, with a template.
- [The Turing Way: guide for reproducible research](https://book.the-turing-way.org/reproducible-research/reproducible-research) — how others can run your work and get the same numbers.
- [Homework assignments in hiring (Holloway guide)](https://www.holloway.com/g/technical-recruiting-hiring/sections/take-homes) — the company's view: what a fair task looks like.
- [Model Cards for Model Reporting](https://arxiv.org/abs/1810.03993) — a short form for saying what a model can and can't do.

**Next:** [lesson 06 — Mock interview sets](06_mock_interview_sets.md).
