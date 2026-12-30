# Behavioural interviews — tell true stories well, in two minutes

**11 · Interview preparation · Lesson 03** · ~90 min · Level: Core · Prerequisites: none · updated: 2026-12-30

## What you'll learn

- Explain why companies ask "Tell me about a time when…", and what the interviewer writes down.
- Build an answer with **STAR** (situation, task, action, result) plus one sentence about what you learned.
- Fit an answer into about two minutes.
- Build a **story bank**: seven true stories that cover almost every question.
- Talk honestly about team work, missing numbers, confidential work, gaps and a dismissal.
- Handle follow-up questions, "Why do you want to leave?", "Why us?" and the salary question.

## Big picture

Imagine you need a babysitter for Saturday evening. You can ask "Are you reliable?". Everybody says yes. Or you can ask "When did something go wrong while you were looking after a child, and what did you do?". Now you hear something that you can judge.

A **behavioural question** works the same way. It asks about something that you really did, and the interviewer uses it as a hint about how you will act in the new job.

| Kind of question | Example | What it shows |
|---|---|---|
| Behavioural | "Tell me about a time when a deadline moved." | what you did |
| Hypothetical | "What would you do if a deadline moved?" | what you think you would do |
| Technical | "How do you detect data drift?" | what you know |

Many companies ask every candidate the same questions and score the answers on the same scale. This is called a **structured interview**. There is good evidence for it. A large review from 2022 compared common selection methods. Structured interviews had the highest average link with later job performance, a correlation of 0.42 ([Revisiting Meta-Analytic Estimates of Validity in Personnel Selection](https://www.gwern.net/doc/statistics/meta-analysis/2021-sackett.pdf), Sackett and others). It is still far from perfect: 0.42² is about 0.18, so only about 18 % of the differences in performance go along with the interview score. One bad interview says little about you.

```mermaid
flowchart LR
    Q["Question,<br/>the same for<br/>every candidate"] --> A["Your story,<br/>about two minutes"]
    A --> F["Follow-up<br/>questions"]
    F --> N["Notes: facts<br/>and your words"]
    N --> S["Score per<br/>skill"]
    S --> D["Discussion with<br/>the other<br/>interviewers"]
```

*Reading the diagram:* you aren't in the room for the last two steps. Only the notes are. So your story needs facts that somebody can write down in one line.

## 1. What interviewers write down, and how they score it

Google describes its method in public ([re:Work guide to structured interviewing](https://rework.withgoogle.com/intl/en/guides/a-guide-to-structured-interviewing-for-better-hiring-practices), updated March 2026). Interviewers take detailed notes and score each answer with a fixed guide, a **rubric**. The rubric has four levels: poor, borderline, solid, outstanding.

Look at what remains of an answer in the notes:

| You say | The note says |
|---|---|
| "I'm a real team player." | (nothing) |
| "We improved the model a lot." | "Improved model. Own part? How much?" |
| "I called the depot and found that they had changed the time zone." | "Called the depot, found the root cause: time zone" |
| "I should have added that check a month earlier." | "Owns the mistake, no blame" |

An example scorecard for one skill, "handles disagreement". It is invented, but it has the usual form:

| Score | Level | What the interviewer heard |
|---|---|---|
| 1 | Poor | No example, or the other person is described as stupid |
| 2 | Borderline | A real example, but it stays unclear what the candidate did |
| 3 | Solid | Asked for the other person's reasons, used facts, reached a decision |
| 4 | Outstanding | As in 3, and also changed something so that the same conflict doesn't come back |

Each interviewer usually covers a few skills and needs evidence for each. So answer the question that was asked, and make your own actions easy to find.

## 2. STAR plus what you learned

**STAR** is a simple order for a story. The consulting firm DDI says that it [introduced the method in 1974](https://www.ddi.com/solutions/behavioral-interviewing/star-method).

| Part | Question it answers | Seconds | Typical mistake |
|---|---|---|---|
| **S**ituation | Where were you, and what was going on? | 20 | five minutes of company history |
| **T**ask | What was your job in it? | 10 | left out, so nobody knows your role |
| **A**ction | What did *you* do, step by step, and why? | 65 | "we" in every sentence |
| **R**esult | What happened, and how do you know? | 15 | "it was a success" |
| **Learned** | What do you do differently today? | 10 | "communication is important" |

The seconds add up to 120, and more than half of them belong to the action. The career office of MIT suggests a similar split: [20 % situation, 10 % task, 60 % action, 10 % result](https://capd.mit.edu/resources/the-star-method-for-behavioral-interviews). We take a little time from the action for the last part.

```mermaid
gantt
    title A two-minute answer
    dateFormat mm:ss
    axisFormat %M:%S
    tickInterval 20second
    section Context
    Situation :s, 00:00, 20s
    Task :t, 00:20, 10s
    section Your work
    Action, three or four steps :active, a, 00:30, 65s
    section End
    Result :r, 01:35, 15s
    Learned :l, 01:50, 10s
```

*Reading the picture:* after 30 seconds you must be at your first action. If you are still explaining the company, cut.

Four rules make the order work:

1. **Start with a headline.** "I'd like to tell you about a model that showed wrong delivery times for nine days." The listener now knows where the story goes.
2. **Choose one decision.** A story needs a moment where you could have done something else. Say why you chose your way.
3. **End clearly.** Stop after the lesson. The silence belongs to the interviewer.
4. **Learn keywords, not sentences.** Write five keywords per story. A story learned word by word sounds read, and it breaks when somebody interrupts you.

## 3. The story bank

You can't prepare an answer for every question. You can prepare stories, because most questions belong to a few themes, and a good story fits two or three of them.

Collect first and sort later. Look through your calendar, old pull requests, project reports and thank-you messages. The engineer Julia Evans suggests keeping such a list all year: [Get your work recognized: write a brag document](https://jvns.ca/blog/brag-documents/). University projects, volunteering and other jobs count too.

A template for one story:

```text
Title:            (3-5 words, so that you can find it under stress)
Headline:         I'd like to tell you about ...
Situation:        where, when, who was affected
Task:             my role, the goal, the limit (time, data, people)
Actions:          1. ...   2. ...   3. ...      (verbs with "I")
Decision:         I chose ... over ... because ...
Result:           number or observation, and how I know it
Learned:          since then I ...
Themes:           main theme / other themes
May I tell it?    what is confidential, what I say instead
Hard question:    the follow-up that I fear, and my true answer
```

### The matrix: stories × themes

Robin is an invented data scientist who works for a small consulting firm. This is Robin's bank. ● means "tells this theme best", ○ means "works too".

| Story | Conflict | Failure | Influence without authority | Unclear requirements | Deadline | Mentoring | Disagreement with data | Ethical doubt | Model failed in production |
|---|:--:|:--:|:--:|:--:|:--:|:--:|:--:|:--:|:--:|
| 1 Wrong delivery times | | ● | | | | | | ○ | ● |
| 2 The early winner | ○ | | ● | | | | ● | | |
| 3 A chatbot for technicians | | | ○ | ● | | | | | |
| 4 Three rejected pull requests | ● | | | | ○ | ○ | | | |
| 5 Forecast in two weeks | | ○ | | ○ | ● | | | | ○ |
| 6 A colleague's first project | | | | | | ● | | | |
| 7 Postcode in the credit model | | | ○ | | | | ○ | ● | |

Seven stories cover nine themes. Every column has one ● and at least one ○. The second mark matters, because two interviewers may ask about the same theme on one day.

**How to fill your own matrix.** Write down 12 to 15 events in one line each. Choose the 6 to 8 that cover the most columns. Then look for empty columns and search your memory for exactly these. If a column stays empty, prepare an honest sentence: "I haven't had that situation at work. The closest thing was…"

## 4. Four worked examples

The people, companies and numbers are invented. Use the structure and put in your own true content.

### 4.1 A real failure

**Question:** "Tell me about a model that failed in production."

**Weak:** *"We had some data drift once. Another team changed something, so it wasn't really our fault. We retrained the model, and then everything was fine. I learned that monitoring is important."*

**What is wrong:** there is no "I". Somebody else is guilty. Nobody hears who was harmed. "Monitoring is important" was true before the story, too.

**Better:**

> **Headline.** I'd like to tell you about a model that showed customers wrong delivery times for nine days.
>
> **Situation.** It was for a parcel company. The model predicted the delivery hour that customers saw in the app. It had worked for five months.
>
> **Task.** I was responsible for the model, also after the release.
>
> **Action.** One morning, the support team told me that complaints had doubled. I compared the inputs with the month before, and one time field had moved by an hour or two. I called the depot. They had changed their scanner software, and it now sent another time zone. My input check looked for missing values, but not for shifted values. A drift check was on my list, and I had given it a low priority. That was my mistake. I first switched the app to a simple fallback, the average per route. Then I told the parcel company what was wrong, who was affected and when it would be fixed. After that I corrected the field and compared model and fallback for two days before I switched back.
>
> **Result.** About 14,000 customers had seen a wrong time, and I couldn't undo that. I added a daily check of the input distributions. Two months later, it reported a similar change at another depot on the same day.
>
> **Learned.** Since then, I agree on the checks before the release. No model of mine goes live without a fallback and a person who gets the alarm.

**Why it works:** the failure is real, and the mistake has an owner. The repair has a sensible order: limit the damage, tell people, fix the cause. The technical side is in [MLOps essentials](../05-machine-learning/05-practice/04_mlops_essentials.ipynb).

### 4.2 Disagreement with data

**Question:** "Tell me about a time when you disagreed with somebody more senior."

**Weak:** *"My manager wanted to stop an A/B test early. I explained that this is p-hacking and statistically wrong. In the end they had to admit that I was right."*

**What is wrong:** it is a story about winning. The manager's reason is missing. There is no number, and the lecture sounds unpleasant to work with.

**Better:**

> **Headline.** This is about a test that looked like a winner on day four.
>
> **Situation.** An online shop tested a new checkout page. After four days, 11.4 % of the visitors bought something, compared with 10.0 % on the old page, and the dashboard called it significant. The head of product wanted to launch before the weekend sale.
>
> **Task.** I analysed the test. The plan said 14 days, and I had no power to stop a launch.
>
> **Action.** I asked first why the date mattered. The sale was the most important weekend of the quarter, so the wish made sense. Then I looked for a way to show the risk without a lecture. I simulated tests in which both pages were the same. If you look every day for 14 days and stop at the first "significant" result, about one test in five shows a winner that doesn't exist. I showed that one chart. I also offered a compromise: the test runs on through the sale, so half of the visitors see the new page anyway, and we decide on day 14.
>
> **Result.** On day 14, the numbers were 10.2 % and 10.0 %. The difference could be anything from minus 0.5 to plus 0.9 percentage points. We didn't launch that version. The head of product wasn't happy about the result, but asked me to write the stopping rule into every test plan.
>
> **Learned.** I ask for the reason behind the hurry first. It tells me which compromise is possible.

**Why it works:** the other person is reasonable, and the result is honest: no big win, but a better rule. Read [A/B testing](../03-math/04-statistics/06_ab_testing.ipynb) if you want to tell such a story, because somebody will ask about the statistics.

### 4.3 Unclear requirements

**Question:** "Tell me about a project where the goal wasn't clear."

**Weak:** *"The requirements were very vague, so we had many meetings and worked in an agile way. We built a RAG chatbot with a vector database and a modern LLM. The users loved it."*

**What is wrong:** a list of tools replaces the thinking. How did the vague wish become a task? How does the speaker know that users loved it?

**Better:**

> **Headline.** The order was one sentence: "We need a chatbot for our service technicians."
>
> **Situation.** The customer makes heat pumps. Nobody could say what the chatbot should answer.
>
> **Task.** I had six weeks, and I had to find out what would help.
>
> **Action.** I spent one day with three technicians and wrote down every question they had. Most were about error codes, and the answers were in twelve manuals. So I wrote one page: only error codes, only these manuals, tested with 80 real questions. The customer agreed. I built the search first, without a language model. It found the right page among the first three results for 66 of the 80 questions. Then I added generated answers. Two technicians judged them: 58 correct, 13 times "not in the manuals", 9 wrong. Nine wrong answers were too many to show them alone. So the app always shows the manual page next to the answer.
>
> **Result.** Two of the five service teams use it every day. I can't say how much time it saves, because we didn't measure the time before.
>
> **Learned.** I now measure the old way of working in the first week, before I build anything.

**Why it works:** a vague wish becomes a small, testable task, and the story admits what isn't known. The method is in [RAG evaluation and failure modes](../07-gen-ai/06-rag/07_rag_evaluation_and_failure_modes.ipynb), the project side in [requirements and estimation](../02-core-cs/04-software-engineering/04_requirements_and_estimation.md).

### 4.4 A conflict

**Question:** "Tell me about a conflict with a colleague."

**Weak:** *"A backend engineer kept blocking my release because they didn't understand machine learning. I went to my manager, and then we released on time."*

**What is wrong:** the colleague is the villain. The first step was to go over their head. The interviewer now imagines being that colleague.

**Better:**

> **Headline.** A colleague rejected my pull request three times, and I was annoyed.
>
> **Situation.** I wanted to bring a recommendation model into a shop's backend. The engineer who reviewed it asked for changes again and again, and the release date came closer.
>
> **Task.** I needed the approval, and I would work with this person for another year.
>
> **Action.** After the third round, I stopped answering in comments and asked for 30 minutes. I asked: "What would have to be true for you to feel good about this release?" I learned that the last model service had woken them up at night, twice. I hadn't known that. We wrote down three conditions: a load test, a timeout with a fallback, and a page that says what to do when it breaks. I did the first two. For the third, I asked for help, and we wrote it together. On the same day, I told the product owner that we would be about a week late, and why.
>
> **Result.** We released eight days late. In the six months after that, nobody was called at night because of the service. Two other teams copied the list.
>
> **Learned.** When a review goes back and forth, I ask what the person is worried about before I defend my code.

**Why it works:** the annoyance is admitted, the question is a good one, and the delay isn't hidden.

## 5. Honesty: what to say when the truth isn't shiny

One rule stands above all others: **never invent and never inflate.** It is wrong, and it is also a bad plan. Follow-up questions go into details, companies may check references, and a lie can cost you the job later.

### "We" and "I"

Use "we" for the team's goal and result. Use "I" for your own actions. [Amazon's interview guide](https://www.aboutamazon.com/news/workplace/amazon-interview-guide) (April 2025) and the MIT page from section 2 ask for "I" as well. Saying "I" isn't bragging if it is exact:

> "The team of four reduced the error. My part was the features and the evaluation. The model itself was built by a colleague."

### Other difficult truths

| Situation | An honest sentence | Avoid |
|---|---|---|
| You have no exact number | "We didn't measure it. What I saw was that the support team stopped asking for the manual list." | a precise number that you made up |
| You know the size only roughly | "About a third, estimated from two weeks of logs." | "33.4 %" |
| The work is confidential | "I can't name the customer or the figures. I can explain how we decided." | details with a wink |
| You had a small role | "I was the most junior person. I wrote the data tests." | telling the lead's story as your own |
| There is a gap in your CV | "I took eight months off for family reasons. That is finished. In the last two months I built this project." | wrong dates |
| You were laid off | "The company closed the department, and my role went with it." | a long story about bad management |
| You were dismissed for performance | "It ended by the company's decision. I had taken on a lead role too early and asked for help too late. Now I agree on goals every month." | "I left for new challenges" |

Some notes on this table:

- **Confidential work.** Your contract still counts after you leave. If you aren't sure, leave out names, figures and product plans. If somebody pushes, repeat politely: "I'd keep your secrets in the same way." That is a good answer, too.
- **Gaps.** One sentence about the reason is enough. You don't have to explain an illness or your family life. In many countries, some personal questions aren't allowed. Check the rules where you apply.
- **Dismissal.** You don't have to start with it. When you are asked, tell the truth in three short sentences: what happened, what your part was, what is different now. Then stop. Practise it aloud until your voice stays calm.

## 6. Follow-up questions

Good interviewers dig deeper after your two minutes. This is no sign of distrust. They need details for their notes.

```mermaid
flowchart TD
    A["Your two-minute story"] --> B["Facts<br/>Who else was there? How long did it take?"]
    B --> C["Your part<br/>What exactly did you do yourself?"]
    C --> D["Decision<br/>What else did you consider? Why not that?"]
    D --> E["Evidence<br/>How did you measure the result?"]
    E --> F["Hindsight<br/>What would you do differently?"]
```

*Reading the diagram:* the questions get deeper from top to bottom. A true story survives all five levels. Prepare one sentence per level for every story.

When a question hits a hole, use one of these sentences:

- **You need time:** "Let me think for a moment." Ten seconds of silence are fine.
- **You don't remember:** "I don't remember the exact number. It was closer to ten than to a hundred."
- **You don't know:** "I didn't look at that. Today I would check it like this: …"
- **You said something wrong:** "I have to correct myself. It was nine days, not seven."
- **They disagree with your decision:** "That is a fair point. At that time I didn't know about the second depot. With that knowledge, I would choose your way."

The last sentence is no trick. Use it only if you mean it. If you still think your decision was right, say why, calmly.

## 7. The questions that always come

**"Why do you want to leave?"** Say what you are looking for, and stay with facts about the present. *"I've built reports for three years. I want to bring models into production, and my team has no such projects planned."* Don't complain about people, even if you are right. The listener can't check it and only hears the complaint.

**"Why us?"** Give two reasons that wouldn't fit another company, and one that connects them with you. Read the job advert, the engineering blog, and use the product if you can. *"You publish how you evaluate your search. I've built a small evaluation like that, and I'd like to do it with real users."* If you know little about the company, ask the recruiter before the interview.

**The salary question.** Find out what is usual before the first call: public salary data, unions or professional associations, people in similar jobs. Then ask first: *"Which range is planned for this role?"* If you must name a number, give a range that you'd really accept, and say what it includes. Never invent another offer.

In the European Union, new rules help you. Employers must tell applicants the starting salary or the pay range in the advert or before the interview, and they may no longer ask what you earned before ([European Commission, 5 June 2026](https://commission.europa.eu/news-and-media/news/new-eu-rules-pay-transparency-explained-2026-06-05_en)). But each country has to write this into its own law, and many are late. In September 2026, the broker Lockton listed [five countries that had done so completely](https://global.lockton.com/us/en/news-insights/eu-pay-transparency-directive-implementation-status), and [Spain followed in November](https://iuslaboris.com/insights/eu-pay-transparency-directive-which-countries-have-transposed/). So check what applies where you apply.

**"Do you have questions for us?"** Yes, always. This is your interview, too.

| You talk to | Good questions |
|---|---|
| Recruiter | What are the next steps? Which rounds are there, and in which language? What is the salary range? |
| Future manager | What should this person have reached after six months? What happened to the last model that you released? |
| Future colleagues | How does a change get into production? Who gets the alarm at night? What annoys you most? |
| Somebody senior | Which decision did data change last year? What would make you stop this project? |

Julia Evans keeps a longer list: [Questions I'm asking in interviews](https://jvns.ca/blog/2013/12/30/questions-im-asking-in-interviews/).

## 8. Companies with published principles

Some employers publish the behaviour that they look for. Then you know the themes before the interview. Two public examples, both read in December 2026:

- **Amazon** lists [16 Leadership Principles](https://www.aboutamazon.com/about-us/leadership-principles), for example *Ownership*, *Dive Deep* and *Have Backbone; Disagree and Commit*. Its interview guide from section 5 recommends STAR and answers that connect to the principles.
- **The British civil service** describes [nine behaviours](https://www.gov.uk/government/publications/success-profiles/success-profiles-civil-service-behaviours) (updated in January 2025), for example *Making effective decisions* and *Working together*. It also recommends STAR, and it says that one job never tests all nine.

How to work with such a list:

1. Read it on the company's own pages. Lists on other sites are often old.
2. Write each principle in your own words, as a question. *Dive Deep* could become "When did you look at the raw data yourself, and what did you find?"
3. Add the principles as columns to your matrix, and mark your stories.
4. Look for the tension between two principles, for example speed and quality. Interviewers like to ask about such decisions.
5. In the interview, tell the story. Don't recite the principle.

If a principle doesn't fit you at all, take that seriously. It tells you something about the job.

## 9. Remote interviews and a second language

### Remote

- Test camera, sound and the link one day before, on the same computer. Have a phone number ready in case the line breaks.
- Put the camera at eye level and the light in front of you. Look into the camera at the start and at the end of a story.
- Keep one sheet next to the screen with story titles and keywords. Tell people about it: "I have some notes here." Don't read from it.
- **AI tools: ask what is allowed.** The rules differ. Anthropic's [guidance for candidates](https://www.anthropic.com/candidate-ai-guidance) (July 2025) says no AI help in live interviews unless they tell you otherwise. The press reported in May 2026 that Google would [allow its own assistant in one round](https://finance.yahoo.com/sectors/technology/articles/asking-kid-math-test-without-151500986.html) of some software engineering interviews. Secret help from a tool is a lie about your own skills.

### In a second language

Accents do matter to some listeners, and that is unfair. A review of 27 papers found that candidates with a standard accent were judged as more suitable for a job on average ([University of Queensland, November 2022](https://news.uq.edu.au/2022-11-24-uq-research-reveals-accent-discrimination-hiring)). The effect was strongest against minority groups. It showed for women, but not for men. You can't change the listener's bias. You can make yourself easy to follow:

- **Speak a little slower than feels normal,** and use short sentences. A STAR story is short sentences in a clear order anyway.
- **Say the headline first.** Then a missing word later does no harm.
- **Check the question.** "Do you mean a conflict inside my team, or with a customer?" This is good practice for native speakers, too.
- **Practise numbers and technical words aloud,** for example "eleven point four per cent".
- **Have a sentence for a missing word.** "I don't know the English word. It is the person who plans the routes."

## 10. Practice questions

Answer aloud, with a timer. The text in italics says what the question is after.

**Conflict**

1. Tell me about a disagreement in which the other person had good reasons. *Can you explain a view that isn't yours?*
2. When did a colleague change your mind? *Do facts move you?*

**Failure**

3. Tell me about a mistake that other people had to pay for. *Do you own it and repair it?*
4. Which project of yours was stopped? *Can you stop when more work no longer pays?*

**Influence without authority**

5. How did you convince a team that didn't report to you? *Did you look for their interest?*
6. When did nobody follow your advice? *What do you do after a "no"?*

**Unclear requirements**

7. Tell me about a project that started without a clear goal. *How do you turn a wish into a task?*
8. When did you have to decide with too little data? *Do you name the risk and a way back?*

**Deadline**

9. When did you miss a deadline? *How early did you tell people?*
10. What did you leave out to finish in time? *Can you set priorities, and who agreed?*

**Mentoring and feedback**

11. How did you help a colleague to get better at something? *Did they learn it, or did you do it for them?*
12. Tell me about difficult feedback that you gave. *Are you clear and kind at the same time?*
13. Which feedback hurt, and what did you do with it? *Did anything change?*

**Disagreement with data**

14. Tell me about a result that nobody wanted to hear. *Do you stay with the facts and still find a next step?*
15. When didn't you believe your own result? *Do you check good news as hard as bad news?*

**Ethical doubt**

16. When were you asked to do something that felt wrong? *Did you speak up, and with whom?*
17. When did you protect user data although it cost time? *Is privacy a habit or a form for you?*

**Models in production**

18. Which model was good in the test and bad in real use? *Do you know the difference between a metric and a benefit?*
19. When did you decide against machine learning? *Do you solve the problem or play with the tool?*
20. How did you find out that an LLM feature gave wrong answers? *Did you have an evaluation, or did a user tell you?*

**Motivation**

21. What did you have to learn quickly? *How do you learn, step by step?*
22. Which piece of work are you proud of, and why? *What do you value?*

Mixed sets with a timer, together with coding and machine-learning rounds, come in the [mock interview sets](06_mock_interview_sets.md).

## Visualize it

What happens in your head between the question and the last sentence? Practise this path until you don't need the picture any more.

```mermaid
flowchart TD
    Q["You hear the question"] --> P["Pause. Which theme is it?"]
    P --> U{"Is the question clear?"}
    U -- no --> K["Ask one short question back"]
    K --> P
    U -- yes --> H{"Do I have a story for it?"}
    H -- yes --> T["Headline, then STAR,<br/>then what I learned"]
    H -- almost --> N["Say it openly:<br/>the closest situation was ..."]
    H -- no --> W["Say it openly:<br/>I haven't had that.<br/>I would do it like this ..."]
    N --> T
    T --> S["Stop talking.<br/>Wait for the follow-up."]
    W --> S
```

*Reading the diagram:* there is an honest way out in every case. You never need to invent a story, because "I haven't had that" is a real answer.

## Common mistakes

- **Answering another question.** You were asked about a conflict, and you tell your best success story. Repeat the key word of the question in your headline.
- **A disguised success.** "My failure was that I worked too hard." Everybody knows this trick. Take a real mistake that you have repaired, and one that wouldn't be dangerous in the new job.
- **A long beginning.** The listener needs one sentence about the company. Give details when somebody asks.
- **A result without a source.** "20 % better" leads to "Than what? Measured how?". Prepare the answer or use a softer, true statement.
- **Talking badly about others.** Describe what people did and why it made sense to them.
- **One story for everything.** It gets thin after the second question, and interviewers compare notes. That is why the matrix has a second mark in each column.
- **Practising only in your head.** Thoughts are always fluent. Record yourself, or tell the story to a friend.

## Interview corner

**Q1. "Tell me about yourself."**

<details><summary>Answer</summary>

Take 60 to 90 seconds, in three parts: now, before, next. Choose only what matters for this job.

*"I'm a data scientist at a small consulting firm. I mostly build forecasts for shops and transport companies, from the raw data to a running service. Before that I studied computer science. In my thesis I worked on time series, and that is how I came to this field. I now want to stay with one product for longer and see how a model ages. That is why your role interested me."*

It isn't your CV read aloud. It ends with the reason why you are here.
</details>

**Q2. "What is your greatest weakness?"**

<details><summary>Answer</summary>

Name a real one, its effect, and what you do about it. *"I tend to polish an analysis for too long. Last year a report came two days late because of that. Now I send a rough version after half of the time and ask what is missing."*

Don't choose a hidden strength ("I'm a perfectionist") without an example, and don't choose something that is central to the job.
</details>

**Q3. "You were in your last job for only eight months. What happened?"**

<details><summary>Answer</summary>

Give the true reason in one or two sentences, without blame, and then a sentence about now. *"The role was described as machine learning, but it was almost only reporting. I talked with my manager about it twice, and there were no other projects. This time I ask more questions before I sign."* If the company ended the contract, say so, as in section 5.
</details>

**Q4. "Do you have other offers?"**

<details><summary>Answer</summary>

Tell the truth without details. *"I'm in the last round with another company and expect an answer next week. This role interests me more because of the evaluation work."* Or: *"No, not at the moment."* A made-up offer is a lie, and it can fail quickly: "Then please take it."
</details>

**Q5. "What would your last manager say about you?"**

<details><summary>Answer</summary>

Say something that this person has really said or written: one good point and one thing to improve. *"In my last review it said that I explain results well. It also said that I should ask for help earlier."* The company may ask this person, so the answer has to be true.
</details>

## Exercises

Score each answer with this rubric. Give one point per line, and aim for at least 6 of 8.

| | Point |
|---|---|
| 1 | The first sentence is a headline that fits the question |
| 2 | My first action starts within 30 seconds |
| 3 | At least three sentences with "I" and a verb |
| 4 | One decision with a reason |
| 5 | A result, and how I know it |
| 6 | A lesson that names something I do differently today |
| 7 | Everything is true, and I may tell it |
| 8 | Between 1:45 and 2:15 minutes |

### Exercise 1 — write two stories (medium)

Fill in the template of section 3 for two of your own stories. One of them must be a real failure. Then record each story with a timer, and score it. If it is too long, cut the situation first.

<details><summary>Solution</summary>

Here is Robin's story 7 as an example, theme *ethical doubt*.

```text
Title:         Postcode in the credit model
Headline:      I'd like to tell you about a variable that I didn't want in a model.
Situation:     An online furniture shop wanted a model for "buy now, pay later".
Task:          I built the features. Postcode was one of the strongest.
Actions:       1. I asked what a postcode stands for: often income and origin.
               2. I trained the model with and without it. The AUC fell
                  from 0.74 to 0.73.
               3. I compared approval rates between poorer and richer districts.
                  The difference fell from 11 to 5 percentage points.
               4. I took both numbers to the product lead and the legal team.
Decision:      I recommended the model without postcode, because we would lose
               little accuracy and treat people more fairly.
Result:        They agreed. The model went live without postcode.
Learned:       Since then I check every feature for what it might stand for.
May I tell it? Yes, without the shop's name. The figures are rounded.
Hard question: "What if the AUC had fallen by 0.10?" True answer: "I would
               still have shown both numbers. The decision would have been
               harder, and not mine alone."
```

Score: 8 of 8 if the story stays under 2:15 minutes. The task and the hard question are the lines that are easiest to forget.
</details>

### Exercise 2 — build your matrix (medium)

List at least 12 events in one line each. Choose 6 to 8 stories and draw the matrix with the nine themes. Every column should have two marks. Write down what you will say for a column that stays empty.

<details><summary>Solution</summary>

Robin's matrix in section 3 is a finished example. Robin started with 13 events. Six fell out: three had no decision in them ("we moved to a new cloud"), two were confidential, and one was too old to remember in detail.

After the first draft, *mentoring* had only one mark. Robin remembered that the engineer in story 4 had taught them how to write the emergency page. That is mentoring from the other side, and it became the second mark.

Check yours: no story carries more than three ●, at least one is younger than a year, and at least one isn't about a model.
</details>

### Exercise 3 — repair an inflated answer (easy)

Here are the facts. A team of five people built a churn model. The candidate cleaned three data sources and wrote the nightly data tests. The tests stopped two broken deliveries. Nobody measured the effect of the model. The candidate says:

*"I built a churn model that saved the company millions."*

Write an honest version with two or three sentences that still shows good work.

<details><summary>Solution</summary>

*"I worked in a team of five on a churn model. My part was the data: I cleaned three sources and wrote tests that ran every night. The tests stopped two broken deliveries before they reached the model. The effect on churn wasn't measured. Today I would ask for a comparison group at the start."*

What changed: the team is visible, the own part is exact, the result belongs to this part, and the missing number is named. Every fact in it was in the task. Nothing was added.
</details>

### Exercise 4 — the ladder of follow-ups (hard)

Take your failure story. Ask a friend to go down the five levels of section 6, with two questions per level. If you are alone, write the ten questions first and answer them aloud the next day. Mark each answer: *sure*, *had to guess*, *invented*.

<details><summary>Solution</summary>

Examples for story 1 (wrong delivery times):

- **Facts:** How many depots were there? Who noticed first?
- **Your part:** Who switched to the fallback, you or somebody else? Who told the customer?
- **Decision:** Why did you wait two days before switching back? Why not repair the model directly?
- **Evidence:** How do you know that it was 14,000 customers? Was the fallback really better in these days?
- **Hindsight:** Why did the drift check have a low priority? What stops you from doing the same again?

The aim is **zero** *invented*. For each *had to guess*, look up the fact, or prepare the sentence "I don't remember exactly, but…". If a story has more than three guesses, it is too old or not really yours. Choose another one.
</details>

## Recap

- Interviewers score what is in their notes. Give them facts, your own actions and a result.
- STAR in two minutes: 20 seconds situation, 10 task, 65 action, 15 result, 10 learned.
- Six to eight true stories cover almost all questions. The matrix shows the gaps, and each theme needs a second story.
- "We" for the goal, "I" for your part. Say it when you have no number.
- Never invent and never inflate. "I haven't had that situation" is an allowed answer.
- Prepare the sentences for leaving, salary, gaps and AI tools before the interview, and practise them aloud.

## Go deeper

- [Using the STAR method (MIT Career Advising)](https://capd.mit.edu/resources/the-star-method-for-behavioral-interviews) — a short guide with a worksheet and the time split.
- [A guide to structured interviewing (Google re:Work)](https://rework.withgoogle.com/intl/en/guides/a-guide-to-structured-interviewing-for-better-hiring-practices) — the view from the other side of the table: questions, rubrics, notes.
- [Structured interviews (US Office of Personnel Management)](https://www.opm.gov/policy-data-oversight/assessment-and-selection/structured-interviews/) — how a public employer designs and scores such interviews.
- [Behavioral interviews (Tech Interview Handbook)](https://www.techinterviewhandbook.org/behavioral-interview/) — more questions, with a focus on software companies.
- [Get your work recognized: write a brag document (Julia Evans)](https://jvns.ca/blog/brag-documents/) — how to collect material for stories during the year.
- [Introduction to Machine Learning Interviews (Chip Huyen)](https://huyenchip.com/ml-interviews-book/) — a free book on the whole process, including questions about behaviour and offers.

**Next:** [lesson 04 — ML case interviews](04_ml_case_interviews.md).
