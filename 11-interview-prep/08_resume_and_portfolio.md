# CV and portfolio — get invited, and have something to show

**11 · Interview preparation · Lesson 08** · ~75 min · Level: Stretch · Prerequisites: [behavioural interviews](03_behavioral_star.md) · updated: 2026-12-30

## What you'll learn

- Write a one-page CV that a reader understands in a few seconds.
- Turn "responsible for…" into lines that say what you did, how, and with which result.
- Describe results honestly when you have no exact number.
- Explain what an applicant tracking system does, and which stories about it have no source.
- Choose one portfolio project that fits your target role, and finish it.
- Check a repository for secrets, personal data and licences before you publish it.
- Ask for a referral without being pushy.

## Big picture

Think of a book in a shop. The cover makes somebody pick it up. The text on the back makes them open it. Only the pages inside make them buy it. Your CV is the cover and the back. Your portfolio gives a few pages to read. The interview is the book.

So each part has one job:

| Part | Its only job | Time you can hope for |
|---|---|---|
| CV | get you into a conversation | seconds at first, minutes later |
| Portfolio project | prove one or two lines of the CV | a few minutes |
| Message or referral | make somebody open the CV | half a minute |

```mermaid
flowchart TD
    V["Job advert"] --> A["You apply<br/>on the website"]
    V --> B["Somebody<br/>refers you"]
    A --> T["Applicant tracking system:<br/>stores the CV,<br/>asks yes-or-no questions"]
    B --> T
    T --> R["Recruiter:<br/>do the main points fit?"]
    R --> M["Hiring manager:<br/>is this work real<br/>and relevant?"]
    M --> I["First interview"]
```

*Reading the diagram:* three readers follow each other. The system needs readable text. The recruiter looks for the main points of the advert. The hiring manager looks for real work. One page has to serve all three.

## 1. The one-page CV

### What a reader sees first

In 2018, the job site Ladders measured how long recruiters look at a CV in the first round. The average was [7.4 seconds](https://www.hrdive.com/news/eye-tracking-study-shows-recruiters-look-at-resumes-for-7-seconds/541582/). Simple layouts with clear section titles did well. Several columns, long sentences and crowded pages did badly. Take the number as a hint only: a company with its own interest published it, and the news report behind the link doesn't say how many recruiters took part.

The advice is still sensible. Try this: show your CV to a friend for ten seconds, take it away, and ask "What do I do, and what am I good at?".

### The order

```text
NAME                                     city · e-mail · phone · GitHub · LinkedIn
Data scientist: forecasting and experiments          <- the job you want, if it is true

SUMMARY (2 lines)      who you are, your strongest proof, what you look for
EXPERIENCE             newest first; 3-5 bullets for the latest job, 1-3 for older ones
PROJECTS               1-3, each with one result and a link
SKILLS                 grouped; only things that you can talk about for five minutes
EDUCATION              degree, university, year; early in your career it moves up
```

Is one page a law? No. The British [National Careers Service](https://nationalcareers.service.gov.uk/careers-advice/cv-sections), for example, says two pages or fewer. But one page forces you to choose, and choosing is most of the work. Use a second page when the first one is full of relevant things.

**Fit it to the advert.** Mark the five most important requirements in the advert. For each one, find the line in your CV that proves it. If the line exists, move it up. Use the same word as the advert, if it is true for you ("A/B tests" instead of "online experiments"). If there is no such line, leave the requirement open. Don't write down a skill that you don't have.

### The bullet formula

```text
Verb + what you built or changed + how (the one important tool or method) + result (and how you know it)
```

Eight examples. The facts are invented.

| | Before | After |
|---|---|---|
| 1 | Responsible for churn model | Built a churn model for 40,000 customers with gradient boosting; the sales team calls the 200 with the highest risk every week |
| 2 | Improved accuracy by 20 % | Cut the average forecast error from 12.0 to 9.6 parcels per hour against the old rule, measured on eight weeks of new data |
| 3 | Used Python, SQL and pandas for reporting | Replaced a manual weekly report with a tested SQL and pandas job; it now takes 5 minutes instead of about 4 hours |
| 4 | Worked with LLMs and RAG | Built a search over 12 service manuals; the right page was among the top three for 66 of 80 real questions |
| 5 | Deployed models to production | Moved a delivery-time model from a notebook to a service with a fallback and daily drift checks |
| 6 | Did A/B testing | Planned and analysed three A/B tests; one new page was not launched, because 14 days of data showed no clear effect |
| 7 | Data cleaning | Found that a join counted 8 % of the orders twice, fixed it and added a test; sales reports now match the accounts |
| 8 | Team player, mentored juniors | Guided a new colleague through their first project for three months; they now own the weekly forecast |

*Reading the table:* the "after" lines are longer, but not because of adjectives. They name a thing, a method and a consequence. Number 6 has no big success, and it still shows good work. Every line is also the title of a story for the interview, so prepare that story ([behavioural interviews](03_behavioral_star.md#3-the-story-bank)).

### A result without an exact number

Often nobody measured the effect, or you may not publish it. Never invent a figure. One of these usually works:

| You know… | Write… |
|---|---|
| who uses it | "used every day by two service teams" |
| how often it runs | "runs every night without manual steps since March" |
| which decision it changed | "the team stopped the project because of this analysis" |
| the rough size | "cut the run time from hours to minutes" |
| only a relative change, and you may tell it | "reduced the error by about a fifth" |
| nothing about the effect | what you built and tested, without a claim |

If a team did it, say so: "In a team of four, I built the evaluation." If a figure belongs to the whole team, don't write it as your own.

### What to leave out

- Skill bars and stars ("Python ●●●●○"). Nobody knows what four of five means.
- Long lists of tools. Each one is an invitation for a question.
- "References available on request", hobbies without a point, school details after your degree.
- Every private detail that the job doesn't need. The British service from above says to leave out age, date of birth, marital status and nationality. In other countries, a photo or a birth date may still be common. Check what is usual where you apply.
- Names of customers, and figures that your employer hasn't made public. Your contract probably covers them. A rounded or relative figure is often fine; ask if you aren't sure.

**Gaps** are normal. Give correct dates and one neutral line if it helps: "2025: parental leave". Never stretch the dates of a job to hide a gap.

**Language models** can help you to shorten and correct. But write the first version yourself. A model likes to add achievements that sound good and never happened, and you'll be asked about every line.

## 2. How applicant tracking systems really work

An **applicant tracking system** (ATS) is a database with a workflow. It stores applications, reads text from the CV into fields, and shows people the next step. Many job seekers fear it. Here is what the sources say:

| Claim | What we know |
|---|---|
| "An ATS can reject people automatically." | **Yes, by rules that the employer writes.** In Greenhouse, a common system, an employer can [reject automatically based on the answers to its own questions](https://support.greenhouse.io/hc/en-us/articles/203105595-Application-Rules-Overview) (help page of March 2026), for example "Do you have a work permit?". |
| "A wrong layout means rejection." | **Not in the sources that we read.** Tables, columns, text boxes, headers, footers and images [can stop the system from reading a CV correctly](https://support.greenhouse.io/hc/en-us/articles/200989175-Unsuccessful-resume-parse) (help page of November 2026). The file stays attached, and somebody has to type in the details. That is annoying, so avoid it. |
| "Software rates my CV." | **Sometimes.** In [interviews with 25 US recruiters](https://enhancv.com/blog/does-ats-reject-resumes/) in autumn 2025, 11 had a score in their system, and 2 used rules that reject because of the content. The sample is small, and the publisher sells a CV tool. |
| "Good people get lost in filters." | **Yes.** In a survey of 2,275 executives in the US, the UK and Germany, a majority said that their systems [filter out qualified people](https://www.library.hbs.edu/working-knowledge/how-to-tap-the-talent-automated-hr-platforms-miss) (Harvard Business School, November 2021). Some filters look for gaps of six months. |
| "75 % of all CVs are rejected by robots." | **No source.** The sentence is on many websites. We looked for the study behind it in December 2026 and found none. "ATS scores" from CV tools are calculated by the tool, not by the employer. |

What follows from this:

1. **Answer the yes-or-no questions carefully and truthfully.** This is where automatic rejection really happens.
2. **Use one column, normal section titles and real text.** Send a PDF or DOCX, as the advert asks. Test: select all, copy, and paste into a plain text editor. Is the order right? Then software can probably read it, too.
3. **Use the words of the advert where they are true.** Recruiters can search for them. Hidden white text and copied adverts are tricks, and a human reader notices them.
4. **Don't take silence personally.** You often can't know if it was a filter, the number of applications, or an internal candidate.

## 3. A portfolio that somebody reads

Do you need one? With years of relevant work, often not: you have stories. A portfolio helps most when your CV doesn't yet show the thing that you want to do next. We found no reliable figures on how many hiring managers open a repository. So build a project that also pays off if nobody clicks: you learn from it, and you can talk about it.

One finished project beats five beginnings. *Finished* means that a stranger understands the question, sees the result and can run the code.

```mermaid
flowchart TD
    S{"Which role do<br/>you apply for?"}
    S -- Data Scientist --> P1["Project A<br/>one business question,<br/>one decision"]
    S -- ML Engineer --> P2["Project B<br/>forecast as a<br/>running service"]
    S -- AI or LLM Engineer --> P3["Project C<br/>RAG with a real<br/>evaluation"]
    P2 --> P4["Second project: D<br/>systems work in Rust"]
    P3 --> P5["Second project: E<br/>security write-up<br/>about your own app"]
```

*Reading the diagram:* start with the project that belongs to your role. Add a second one only when the first is finished.

### Project A — what brings customers back? (data science)

- **Goal:** answer one question for an online shop, for example "Which first purchase leads to a second one?", and recommend one action.
- **Data:** [Online Retail II](https://archive.ics.uci.edu/dataset/502/online+retail+ii), about 1.07 million rows from a British online shop, December 2009 to December 2011, licence CC BY 4.0.
- **Smallest useful version:** a clean table, one chart of returning customers by month of first purchase, one page of text with a recommendation.
- **What makes it stand out:** you say what the data can't show. You give the uncertainty. You suggest the experiment that would test your advice.
- **Traps:** missing customer numbers; invoices that start with "c" are cancellations; many customers are wholesalers. A dashboard without a question isn't a result.
- **Builds on:** [data cleaning](../04-data-science/08_data_cleaning.ipynb), [EDA case study](../04-data-science/10_eda_case_study.ipynb), [case study end to end](../04-data-science/16_ds_case_study_end_to_end.ipynb), [SQL for analytics](../02-core-cs/01-databases/16_sql_for_analytics_patterns.ipynb).

### Project B — bike demand for tomorrow (machine learning with a service)

- **Goal:** predict the hourly demand for rental bikes, and offer the forecast through an API.
- **Data:** [Bike Sharing](https://archive.ics.uci.edu/dataset/275/bike+sharing+dataset), hourly data of 2011 and 2012 with weather, licence CC BY 4.0. For live weather: [Open-Meteo](https://open-meteo.com/en/terms). As of December 2026, its free API is for non-commercial use, with fewer than 10,000 calls a day.
- **Smallest useful version:** a baseline ("same hour last week"), one model, a split by time, one `/predict` endpoint, a container, and a log of all inputs.
- **What makes it stand out:** a drift check, a fallback, a test that runs on every push, and a table "model against baseline" in the README.
- **Traps:** a random split lets the model see the future. The columns `casual` and `registered` add up to the target `cnt`, so they leak the answer. The temperatures in the file are scaled, so live weather needs the same scaling. A demo that is offline when somebody clicks looks bad: add a screenshot and one command to run it locally.
- **Builds on:** [time series forecasting](../05-machine-learning/05-practice/02_time_series_forecasting.ipynb), [data leakage](../04-data-science/14_data_leakage_and_splitting.ipynb), [MLOps essentials](../05-machine-learning/05-practice/04_mlops_essentials.ipynb), [ML project end to end](../05-machine-learning/05-practice/06_ml_project_end_to_end.ipynb).

### Project C — answers from documentation, with an evaluation (RAG or agent)

- **Goal:** answer questions about a technical manual, with the source, and measure how often the answer is right.
- **Data:** documentation with a clear licence, for example the [Kubernetes documentation](https://github.com/kubernetes/website) (CC BY 4.0) or [The Rust Programming Language](https://github.com/rust-lang/book) (MIT or Apache 2.0).
- **Smallest useful version:** 50 questions that you wrote yourself, each with the right page; keyword search as the baseline; one better search; a table with both results. The chat window comes last.
- **What makes it stand out:** you publish the questions and the failures, sorted by cause. The system can say "I don't know". You show the cost per question. For an agent: a set of tasks with automatic checks, and limits for each tool.
- **Traps:** a nice interface without any measurement; test questions written by the same model that answers them; an API key in the repository.
- **Builds on:** [hybrid search](../07-gen-ai/06-rag/05_hybrid_search_and_fusion.ipynb), [RAG evaluation](../07-gen-ai/06-rag/07_rag_evaluation_and_failure_modes.ipynb), [evaluating LLMs](../07-gen-ai/05-prompting-and-evaluation/02_evaluating_llms.ipynb), [agent evaluation and safety](../07-gen-ai/07-agents/08_agent_evaluation_and_safety.ipynb).

### Project D — a small storage engine (systems, in Rust)

- **Goal:** build a key-value store that survives a crash, or one data structure that you can use from Python.
- **Data:** none. You generate the load yourself, with a fixed random seed.
- **Smallest useful version:** set, get, delete, a log on disk, and a test that cuts the file in the middle of a record.
- **What makes it stand out:** one design decision explained with a measurement, for example "What does it cost to write to disk after every change?".
- **Traps:** publishing the course project unchanged. Take one of its stretch goals and go your own way, and name the course as the starting point. Also: benchmarks without `--release`, or a comparison with a database that does much more.
- **Builds on:** [key-value store in Rust](../09-rust/04-projects/02_key_value_store.md), [Rust and Python interop](../09-rust/03-advanced/08_rust_and_python_interop.md), [the big version of the same idea](../10-system-design/02-case-studies/03_distributed_key_value_store_and_cache.md).

### Project E — attack your own app, then repair it (security write-up)

- **Goal:** find one weakness in an application that you own, fix it, and explain both. Project C is a good target: hide an instruction in a document and see what the model does.
- **Data:** your own app, running on your own computer. Nothing else.
- **Smallest useful version:** two pages: what the app does, the attack step by step, the fix, and a test that fails without the fix.
- **What makes it stand out:** the risk in words for people without a technical background, and an honest list of what the fix doesn't cover.
- **Traps:** testing a system without written permission is often a crime. Some practice sites don't allow published solutions, so read their rules first.
- **Builds on:** [LLM application security](../12-cybersecurity/07-ai-security/01_llm_application_security.ipynb), [ethics, law and rules of engagement](../12-cybersecurity/06-offensive-security-and-ctf/01_ethics_law_and_rules_of_engagement.md), [a write-up template](../12-cybersecurity/06-offensive-security-and-ctf/06_ctf_playbook.md#5-a-write-up-template-and-a-filled-example).

### Three traps for every project

- **The famous dataset.** [Titanic](https://www.kaggle.com/competitions/titanic) is Kaggle's competition for beginners. It is good for learning. But there are so many public solutions that nobody can see what *you* thought.
- **The copied notebook.** Two questions reveal it. If you build on somebody's work, say so and link to it.
- **The project without an end.** Set a limit, for example four weekends. Then write the README, even if ideas are left. They go under "What I would do next".

## 4. The README

Visitors start with the README, and some stop there. Put the result at the top.

```text
# Bike demand for tomorrow

Predicts hourly bike rentals for the next day.
Mean error on eight unseen weeks: <model> bikes per hour (baseline "same hour last week": <baseline>).

![Forecast and real demand for one week](docs/forecast.png)

## The question          who needs this, and which decision depends on it
## Result                table: model against baseline, with the test period
## Run it                three commands at most, from clone to result
## How it works          five sentences or one diagram
## Data                  source, licence, date of download, what is missing
## What I decided        two or three decisions, and what I didn't choose
## Limits                where it fails; what nobody should use it for
## What I would do next  three points
## Licence and credits   your licence; code and ideas from others
```

Two things are worth more than another model: the section **Limits**, because it shows judgement, and **What I decided**, because it gives the interviewer good questions. The idea of writing down limits for a model is known as a model card; the [ML project lesson](../05-machine-learning/05-practice/06_ml_project_end_to_end.ipynb) builds one.

## 5. Before you press "publish"

- [ ] **Secrets.** No keys, passwords or tokens, also not in old commits or notebook outputs. If one was ever committed, [revoke it first](https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/removing-sensitive-data-from-a-repository), because deleting isn't enough. GitHub blocks many known kinds of keys when you push to a public repository ([push protection](https://docs.github.com/en/code-security/secret-scanning/introduction/about-push-protection)), but not every password. The course shows how to search the history: [secrets in repositories](../12-cybersecurity/03-web-application-security/06_secure_development_and_supply_chain.md#5-secrets-in-repositories).
- [ ] **Personal data.** No real names, e-mail addresses, locations or messages. Look at example rows, log files and screenshots, too.
- [ ] **Your employer.** No code, data or ideas from work. Read your contract: some contracts also cover what you build in your free time.
- [ ] **Licence of the data.** You may use it, and you may publish it. If you may not publish it, share a download script. Name the source in the way that the licence asks for.
- [ ] **Licence of your code.** Without one, [nobody else may use your code](https://choosealicense.com/no-permission/), although everybody can read it.
- [ ] **A fresh run.** Clone the repository into an empty folder and follow your own README. Versions are pinned, and random seeds are set.
- [ ] **A cold reader.** Somebody who doesn't know the project explains to you what it does, after two minutes with the README.

## 6. Your profile, and talking about a project

**Profile.** Titles and dates on LinkedIn, on GitHub and in the CV must be the same. On GitHub, you can pin [up to six repositories](https://docs.github.com/en/account-and-profile/setting-up-and-managing-your-github-profile/customizing-your-profile/pinning-items-to-your-profile). Pin the two good ones. Give each a one-line description.

**In two minutes,** use STAR from the [behavioural guide](03_behavioral_star.md#2-star-plus-what-you-learned): the question, your task, two or three decisions, the result with its baseline, what you learned. Show no code.

**In ten minutes,** the listener wants depth:

| Minutes | Content |
|---|---|
| 0–2 | the two-minute version |
| 2–5 | one hard problem: what you tried, what failed, what worked |
| 5–7 | how you know that it works: split, metric, examples of errors |
| 7–9 | limits, and what would change with a hundred times more users or data |
| 9–10 | what you would do differently, then stop for questions |

Practise with the finished repository open. You must be able to explain every line, also the lines that a tool wrote for you.

## 7. Referrals and messages

In a **referral**, an employee recommends you inside the company. A study of one large US company found that referred people were 6 % of the applicants but 29 % of the people hired ([Do Informal Referrals Lead to Better Matches?](https://www.newyorkfed.org/medialibrary/media/research/staff_reports/sr568.pdf), New York Fed, 2013). It is only one company, and referred people may also simply fit better. Still, it is worth asking the people who know your work.

**To somebody who knows your work:**

```text
Hi Noor,

I'm applying for the ML engineer role in your search team: <link>.
We worked together on the forecast service in 2024.

Would you be comfortable referring me? If not, no problem at all,
a short "no" is completely fine.

My CV is attached, and these are the two points that fit best:
- moved the delivery-time model from a notebook to a service
- built the evaluation for a search over 12 manuals

Thank you, Robin
```

**To somebody you don't know:**

```text
Hello Ira,

I read your article about testing search quality without click data.
I built a small evaluation with 50 questions and had one problem:
two people often disagreed about the right page.

How did your team handle that? Two sentences would help me a lot.

Best regards, Robin
```

*Why they work:* the first makes "no" easy and gives the person everything they need. The second asks one real question that can be answered in two minutes. It doesn't ask for a job. If no answer comes, write once more after a week or so, and then stop. Never ask a stranger for a referral: they can't say anything about your work.

## Visualize it

A visitor goes through your project in three steps and can leave after each one. Build the steps in this order.

```mermaid
flowchart LR
    A["10 seconds<br/>title, one sentence,<br/>one picture,<br/>one number"] --> B["2 minutes<br/>question, result<br/>against baseline,<br/>limits"]
    B --> C["10 minutes<br/>code structure,<br/>tests, decisions,<br/>fresh run"]
    C --> D["Interview<br/>you explain what<br/>you didn't choose"]
```

*Reading the diagram:* many projects are built from right to left. The code is excellent, and the first sentence is missing. Then nobody gets to the code.

## Common mistakes

- **One CV for all jobs.** For half of the adverts, your best line is in the wrong place. Keep a long master version, and cut a one-page version from it for each kind of role.
- **Duties instead of results.** "Responsible for" describes the job advert of your old company. Start with a verb for what you did.
- **Percentages without a base.** "Improved by 20 %" leads to "Of what?". Write the start value, the end value and the period.
- **Believing CV myths.** Hours go into hidden keywords and scores. The same hours in better bullets help with every reader.
- **Only notebooks.** For an engineering role, somebody will look for functions, tests and a way to run it.
- **No baseline.** Without it, nobody can tell if 0.87 is good.

## Interview corner

**Q1. "Walk me through this project."**

<details><summary>Answer</summary>

Give the two-minute version: question, own part, two decisions, result against the baseline, lesson. Then offer a choice: "I can go deeper into the data, the model or the service. What interests you most?" That keeps it a conversation.
</details>

**Q2. "Your CV says that you cut the error by a fifth. How did you measure that?"**

<details><summary>Answer</summary>

Name the metric, the comparison, the data and the limit. *"Mean absolute error, 12.0 parcels per hour with the old rule and 9.6 with the model. I used eight weeks that came after the training period. There was no holiday in it, so I don't know how it behaves then."* If you can't answer this for a line in your CV, change the line today.
</details>

**Q3. "Did you write this yourself, or was it an AI tool?"**

<details><summary>Answer</summary>

Say exactly how you worked. *"I designed the evaluation and wrote the 50 questions. An assistant wrote most of the API code. I reviewed it and added tests, and I found that it ignored timeouts."* Using a tool is normal in many teams. Hiding it, or not understanding the code, is the problem.
</details>

**Q4. "Why did you choose such a simple model?"**

<details><summary>Answer</summary>

Because it was good enough for the decision, and you can prove it. *"The boosted trees were 2 % better than the linear model, but they needed more care in operation. For this question the difference changed nothing."* Have both numbers ready. If you simply ran out of time, say that.
</details>

**Q5. "What would you do with two more weeks?"**

<details><summary>Answer</summary>

Name the biggest known weakness first, not the most exciting technology. *"The evaluation has only 50 questions. The uncertainty is large, so I'd first go to 200. Only then I'd compare another embedding model."*
</details>

## Exercises

### Exercise 1 — rewrite five bullets (easy)

Take five lines of your CV. Give each one point for: a verb at the start, a concrete thing, a method, a result or a user, and "I can prove it". Rewrite every line with fewer than four points.

<details><summary>Solution</summary>

*Before:* "Responsible for the maintenance of various dashboards (Tableau, SQL)". Points: a concrete thing, a method. Score 2.

*After:* "Reduced 14 dashboards to 5 after asking 20 users which ones they open; the 5 load in seconds, because the SQL now runs at night". Score 5, if all of it is true.

*When there is no result:* "Maintained 14 dashboards for the sales team and answered their questions every week". Score 4. It is honest, and it still says for whom.
</details>

### Exercise 2 — compare your CV with an advert (medium)

Choose a real advert. Write down its five most important requirements. For each one, note your proof and its place in the CV. Then decide what moves, what changes and what you leave open.

<details><summary>Solution</summary>

An example for an ML engineer role:

| Requirement | My proof | Decision |
|---|---|---|
| Python in production | delivery-time service | move to the first bullet |
| Docker, CI | portfolio project B | link it, name the test pipeline |
| Monitoring | drift check | write "monitoring", the word of the advert |
| Cloud experience | one course, no real use | don't claim it; prepare "I haven't used it at work. I have deployed a container on a small server." |
| Works with product teams | A/B test story | add half a line, prepare the story |

Four of five are covered. That is enough to apply. An advert describes a wish.
</details>

### Exercise 3 — plan one project on one page (medium)

Choose project A to E, or your own idea. Write: the question, the data with its licence, the baseline, the smallest useful version, one thing that makes it stand out, the time limit, and what you will *not* do.

<details><summary>Solution</summary>

Project C, planned by Robin:

- **Question:** Does a combined search find the right page of the Rust book more often than keyword search alone?
- **Data:** The Rust Programming Language, MIT or Apache 2.0, one fixed commit.
- **Baseline:** BM25 keyword search, right page among the first three results.
- **Smallest version:** 50 own questions, two searches, one table, a README.
- **Stands out:** all failures published, sorted into four causes.
- **Limit:** four weekends. After weekend two, the table must exist.
- **Not included:** a chat interface, fine-tuning, a comparison of ten models.

The last line is the most useful one. It protects the finish.
</details>

### Exercise 4 — check a repository (hard)

Go through the checklist of section 5 for one of your public repositories. If you have none, use this invented one and find at least five problems: *"My-LLM-App: a notebook with outputs; `config.py` with an API key, removed in the last commit; `data/chat_export.csv` with support chats from my job; README: 'just run it'; no licence."*

<details><summary>Solution</summary>

1. **The key is still in the history.** Revoke it now. Cleaning the history comes second.
2. **The chats belong to the employer and contain personal data.** Take the repository offline at once and tell the employer. This is an incident, and deleting the file quietly isn't enough.
3. **Notebook outputs** may show parts of the chats, too.
4. **"Just run it"** is no instruction: versions, commands and data are missing.
5. **No licence:** nobody may use the code.
6. **No question and no result** in the README. A visitor doesn't know why they should read on.

Order: 1 and 2 today, then rebuild the project with open data. For 4 to 6, the README template helps.
</details>

## Recap

- A CV has one job: to get you into a conversation. The most important proof stands at the top.
- A bullet says what you did, how, and with which result. Without a number, name the user, the frequency or the decision.
- An ATS stores and sorts. Rejections come from people, or from rules that people write. The "75 %" claim has no source.
- One finished project with a question, a baseline and an honest list of limits beats five beginnings.
- Before publishing: secrets, personal data, your employer, licences, a fresh run.
- A good message makes it easy to say no, and it asks for one small thing.

## Go deeper

- [CV sections (National Careers Service, UK)](https://nationalcareers.service.gov.uk/careers-advice/cv-sections) — what belongs where, in plain words, from a public service.
- [Resume guide (Tech Interview Handbook)](https://www.techinterviewhandbook.org/resume/) — detailed advice for software roles; check the claims about ATS against section 2.
- [Cookiecutter Data Science](https://cookiecutter-data-science.drivendata.org/) — a folder structure for data projects, with reasons.
- [About READMEs (GitHub documentation)](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-readmes) — what a README should contain, and where GitHub looks for it.
- [Model Cards for Model Reporting](https://arxiv.org/abs/1810.03993) — the paper behind the idea of publishing a model's limits.
- [Choose a License](https://choosealicense.com/) — picks a licence for your code in a few minutes.

**Next:** the [interview bank of this track](interview.md), with all 15 banks and 28 questions across topics.
