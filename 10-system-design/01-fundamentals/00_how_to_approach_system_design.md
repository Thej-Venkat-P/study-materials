# How to approach system design — a method that works for every question

**10 · System design › Fundamentals · Lesson 00** · ~75 min · Level: Core · Prerequisites: [databases](../../02-core-cs/01-databases/README.md) and [networking](../../02-core-cs/03-networking/README.md) at the level of their Core lessons · updated: 2026-12-26

> **Assignment:** [SD-00 · Run the framework on a meeting-room booking service](../03-assignments/SD-00_how_to_approach_system_design.md).

## What you'll learn

- Work through any design question in seven steps: **requirements → estimates → API → data model → high-level design → deep dives → trade-offs**.
- Turn a vague sentence such as "it should be fast" into a requirement you can check.
- Explain what interviewers assess, and how expectations differ by level.
- Plan your minutes in a 45-minute and in a 60-minute interview, and recover when you fall behind.
- Communicate a design: think aloud, state assumptions, react to a challenge.
- Follow one small design (a parcel-tracking service) from the first question to the last trade-off.
- Use the lessons, assignments and case studies of this track so that they train the method.

## Big picture

Suppose friends ask you: "Please build us a house." You would not start laying bricks. You would ask how many people will live there, what it may cost, and whether the ground is solid. Then you would draw a floor plan, discuss it, and only then talk about the one difficult part, say the cellar on wet ground.

**System design** is the same activity for software: deciding which parts a system has, what each part is responsible for, how the parts talk to each other, and what happens when one of them fails. In an interview you do this in 45 to 60 minutes, on a whiteboard or a shared drawing. (If the task is about classes and code instead, such as "design a parking lot", use the seven steps of [low-level design](../04-low-level-design/01_method_and_class_diagrams.ipynb).)

The question is short on purpose: "Design a parcel-tracking service." There is no single correct answer. The interviewer watches **how you get** from one vague sentence to a reasonable design, so you need a route that you can follow while you are nervous. That route is this lesson.

The same steps work outside interviews: a design document at work has nearly the same headings.

## 1. The seven steps

```mermaid
flowchart TD
    R["1 · Requirements<br/>what must it do, and how well?"] --> E["2 · Estimates<br/>how big is it?"]
    E --> A["3 · API<br/>how do clients talk to it?"]
    A --> D["4 · Data model<br/>what do we store, how do we find it?"]
    D --> H["5 · High-level design<br/>boxes, arrows, one write, one read"]
    H --> X["6 · Deep dives<br/>the two or three hard parts"]
    X --> T["7 · Trade-offs<br/>what we gave up, when we would switch"]
    X -. "a deep dive may change the design" .-> H
```

Each step produces something that the next step needs:

| Step | Question it answers | What you write down |
|---|---|---|
| **Requirements** | what are we building, and for whom? | 3–5 functions, 3–4 quality targets with numbers, what is out of scope |
| **Estimates** | is this small, large or huge? | requests per second, storage, sometimes bandwidth and memory |
| **API** | what can a client ask for? | 3–5 operations with their main fields |
| **Data model** | what is stored, and by which key do we read it? | the main tables or keys, and the frequent queries |
| **High-level design** | which parts are needed so that every function works? | one diagram, then one write path and one read path spoken aloud |
| **Deep dives** | where could this design break? | alternatives and a decision for two or three hard problems |
| **Trade-offs** | what did we pay for our choices? | decisions with a reason and a condition for changing them |

Some guides put the data model before the API. Both orders work, as long as both exist **before** you draw the boxes. The dotted arrow is normal: in a deep dive you find out that a box is missing, you add it, and you say why.

### Requirements: functional and non-functional

A **functional requirement** says *what* the system does: "a customer can see where a parcel is". A **non-functional requirement** says *how well* it does it: fast, always available, correct, cheap, secure. The non-functional ones shape the architecture, and they are useless without a number.

| Vague wish | A requirement you can check |
|---|---|
| "it must be fast" | the tracking page answers within 500 ms for 99 % of requests |
| "always online" | 99.9 % of requests succeed, measured per month |
| "up to date" | a scan is visible to customers within one minute |
| "never lose anything" | once the server has confirmed a scan, one failing machine cannot lose it |

"For 99 % of requests" is written **p99** (the 99th percentile): 99 out of 100 requests are at least that fast. Averages hide the slow requests that users complain about.

Good questions are questions whose **answer would change your design**. "How fresh must the data be?" is one: with "one minute" you may read from a copy, with "immediately" you may not. "Which programming language do you use?" is not.

A checklist for the first five minutes:

1. **Users and functions:** who uses it, and what are the three things they do most?
2. **Scale:** how many users, how many of the central object (parcels, bookings, messages) per day? Growth?
3. **Reads and writes:** which is more frequent?
4. **Quality:** how fast, how available, how fresh, how exact?
5. **Limits:** one country or the world? Existing systems, legal rules, a small team?
6. **Out of scope:** say what you leave out, and ask whether that is fine.

If the interviewer answers "you decide", decide: "I'll assume 5 million parcels a day; tell me if that is far off." An assumption you say aloud is as good as a fact.

## 2. What interviewers assess

Nobody ticks off "used a cache: yes". Most companies grade a small number of skills. The names differ; the content is similar to this:

| Skill | A strong signal | A weak signal |
|---|---|---|
| **Finding the problem** | asks about scale and freshness, writes down the scope, notices what makes this system difficult | starts drawing after 30 seconds |
| **A design that works** | every requirement can be traced through the diagram | impressive boxes, but no path for a simple write |
| **Technical depth** | explains how a part works, where it stops working, and with which numbers | product names without reasons |
| **Judgement and communication** | compares two options, picks one, says when to switch; reacts to hints | "best practice", silence, or defending the first idea at any price |

### Expectations by level

The question can be the same for a junior and a staff engineer; the expected answer is not. The interview-preparation site Hello Interview describes the shift as [breadth, depth and proactivity](https://www.hellointerview.com/blog/the-system-design-interview-what-is-expected-at-each-level). As a rough guide:

| Level | What the interviewer hopes to see |
|---|---|
| **Junior / mid-level** | a complete, simple design that works; correct use of the building blocks; the interviewer may lead the second half |
| **Senior** | finds the hard parts without help; goes deep in about two areas, with failure cases and numbers; compares alternatives |
| **Staff and above** | leads the whole conversation; questions the requirements themselves; thinks about cost, operation, migration and several teams; often says "we don't need that yet" |

Companies differ, so ask the recruiter how the interview is graded. The practical advice: at mid-level, finish the complete design first; at senior level, protect the time for the deep dives.

## 3. Managing the time

A typical slot of 45 minutes contains only about 38 minutes of design, because introductions and your own questions need time too.

| Step | 45-minute slot | 60-minute slot |
|---|---|---|
| Introductions, and your questions at the end | 7 | 7 |
| Requirements | 5 | 7 |
| Estimates | 3 | 4 |
| API | 3 | 4 |
| Data model | 4 | 6 |
| High-level design | 10 | 13 |
| Deep dives | 10 | 15 |
| Trade-offs and summary | 3 | 4 |
| **Sum** | **45** | **60** |

Three checkpoints are easier to remember than eight numbers:

- **Minute 10:** requirements and scope are written down, and you have started to estimate.
- **Minute 25:** a complete diagram exists, and you walk through one write and one read.
- **Minute 40:** the deep dives are over, and you start to summarise.

**When you are late,** cut breadth, not the ending. Say it openly: "I have used more time than planned on the data model. I'll describe the API in one sentence and draw the complete picture first." A simple complete design beats half of a brilliant one.

**When you are early,** do not add boxes. Ask: "Which part would you like me to go deeper into? I would suggest the duplicate scans."

**Estimates may come later.** Some interviewers want numbers at the start, others find them a waste of time. If you are told to skip them, do the arithmetic at the moment a decision depends on it.

## 4. Communication

These habits help, and they can be practised:

- **Announce the step.** "The requirements are clear; next I'll estimate the load."
- **Think aloud, but in results.** Not "hmm, maybe, no…", but: "I see two options, a queue or a direct write. Let me compare them."
- **Say assumptions as assumptions.** "I assume eight scans per parcel."
- **Explain every box when you draw it:** what it does, and which requirement needs it. If you cannot name the requirement, do not draw the box.
- **Check in at the end of a step:** "Does this scope match what you had in mind?"
- **Treat a question as a hint.** "What happens if this server dies?" usually means that there is a gap. Look for it instead of defending the drawing.
- **Say when you do not know.** "I haven't operated Kafka. I know it as a durable log that several consumers can read, and that is the property I need here." A bluff is easy to detect with one more question.

When your mind goes blank, say: "Let me follow one request through the system and see where it gets difficult." It always gives you a next sentence, and it often finds the weak spot.

## 5. A worked example: tracking parcels

Now all steps once, on a small problem: **"Design a parcel-tracking service for a delivery company."** The [case studies of this track](../README.md#02-case-studies) go much deeper; here the aim is to see the method at work.

### Step 1 — requirements (5 minutes)

You ask, the interviewer answers, and you write:

- **Functions:** (1) couriers and depots scan a parcel at every stop; (2) a customer enters a tracking number and sees the current status and the history.
- **Scale:** 5 million new parcels a day in one country, about 8 scans per parcel. A parcel is looked up about 6 times.
- **Quality:** the tracking page is fast (p99 under 500 ms); a scan is visible within one minute; no confirmed scan is lost; 99.9 % availability.
- **Out of scope:** route planning, prices, notifications, billing.
- **Kept:** history is visible for 90 days.

One more question pays off: *"Do the scanners always have a connection?"* The answer is no: vans drive through areas without a signal, so a scanner stores its scans and sends them later. This fact becomes the most interesting part of the design.

### Step 2 — estimates (3 minutes)

For estimates, one day is about 100,000 seconds (10⁵; the exact number is 86,400), and peak traffic is about three times the average. The next lesson explains these rules.

| Quantity | Calculation | Result |
|---|---|---|
| scans per day | 5 M × 8 | 40 million |
| scans per second | 40 M ÷ 10⁵ | 400 on average, **1,200 at peak** |
| page views per second | 5 M × 6 ÷ 10⁵ | 300 on average, **900 at peak** |
| storage | 40 M × 200 bytes | 8 GB per day, **720 GB for 90 days** (without indexes) |

What do the numbers **decide**? As a rule of thumb, one relational database server handles a few thousand writes per second and around 10,000 simple indexed reads per second. So 1,200 scans and 900 page views per second fit on **one** database server, with some room to spare, though not for ten times as much. No sharding, no cache cluster: an estimate that lets you leave things out is the most valuable kind.

### Step 3 — API (3 minutes)

```text
POST /v1/scans
     { scan_id, tracking_no, event_time, location_id, status }
     → 201 stored   (200 if this scan_id was already stored)

GET  /v1/parcels/{tracking_no}
     → { status, last_update, history: [ { time, place, status }, … ] }
```

`scan_id` is created **by the scanner**, not by the server, so that a repeated upload can be recognised. We will need this in a moment.

### Step 4 — data model (4 minutes)

There are two frequent queries: "add a scan" and "show everything about one tracking number". Two tables serve them:

```mermaid
erDiagram
    PARCEL ||--o{ SCAN : "is scanned"
    PARCEL {
        string tracking_no PK
        string destination
        string current_status
        datetime last_event_time
    }
    SCAN {
        string tracking_no PK
        datetime event_time PK
        string scan_id PK
        datetime received_at
        string location_id
        string status
    }
```

*Reading the diagram:* one parcel has many scans. The three `PK` columns of `SCAN` form one combined primary key. It starts with `tracking_no`, so all scans of a parcel are found with one index lookup, already sorted by time. The status is stored twice: in the newest scan and in `PARCEL.current_status`. This is a deliberate copy (**denormalisation**) that makes the most frequent question cheap.

**Why a relational database?** The data is structured, the two writes of a scan (new row, new status) belong in one transaction, and the load fits on one server. The [NoSQL fundamentals lesson](../../02-core-cs/01-databases/13_nosql_fundamentals.md) shows when that reasoning tips over.

### Step 5 — high-level design (10 minutes)

```mermaid
flowchart TD
    S["Scanners<br/>depots and vans"] -->|"POST scans"| LB["Load balancer"]
    C["Customers<br/>tracking page"] -->|"GET parcel"| LB
    LB --> A["App servers<br/>five equal copies"]
    A -->|"writes"| P[("Primary database")]
    A -->|"reads"| R[("Standby<br/>also serves reads")]
    P -. "synchronous copy" .-> R
    P -->|"older than 90 days"| O[("Object storage<br/>archive")]
```

- **Write path:** a scanner sends a scan to the load balancer, which passes it to any app server. The app server stores the scan and updates the parcel's status in one transaction on the primary database. The primary confirms only after the standby has received the change too (**synchronous replication**), so one failing machine cannot lose a confirmed scan. Then the app server answers `201`, and only now does the scanner delete its own copy.
- **Read path:** the tracking page calls `GET /v1/parcels/{tracking_no}`. The app server reads the parcel and its scans from the standby. It has received every change, but may show it a moment later. That is fine: we promised one minute.
- **Servers:** together 2,100 requests per second at peak. One app server handles about 1,000 requests per second; planned at 60 % utilisation, that is 600, so the load needs four servers. Run five, so that a failure or an update does not hurt.

Every box has a requirement behind it: the spare app servers and the standby come from "99.9 %", the archive from "90 days".

### Step 6 — deep dives (10 minutes)

**Deep dive 1: repeated and late scans.** A van uploads 60 scans and loses the signal before the answer arrives. The scanner cannot know whether the server stored them, so it sends them again. Now two problems appear: the same scan arrives twice, and old scans arrive after newer ones.

```mermaid
sequenceDiagram
    participant S as Scanner in a van
    participant A as App server
    participant D as Database
    S->>A: scan s-17, event_time 10:05
    A->>D: insert scan s-17, set status
    D-->>A: stored
    A--xS: 201 is lost, no signal
    Note over S: no answer, keep the scan and retry
    S->>A: scan s-17, event_time 10:05
    A->>D: insert scan s-17
    D-->>A: primary key exists already
    A-->>S: 200 already stored
```

- **Duplicates:** the repeated scan has the same key, so the database refuses the second row, and the server answers "already stored". An operation that can be repeated without changing the result again is called **idempotent**.
- **Late scans:** the history is sorted by `event_time` (when it happened), not by `received_at` (when we heard of it). The status changes only if the scan is newer than what we have (a new parcel row starts with its registration time, so the first scan always counts):

```sql
UPDATE parcels
SET    current_status = 'in delivery van', last_event_time = '2026-12-26 10:05'
WHERE  tracking_no = 'P-4711' AND last_event_time < '2026-12-26 10:05';
```

*The alternative*, accepting scans in order of arrival, is simpler, but it would show "arrived at depot" after "delivered".

**Deep dive 2: peak season with ten times the scans.** Then 12,000 scans per second arrive at peak, more than one database server can write. Options:

| Option | Effect | Cost |
|---|---|---|
| a bigger database server | buys perhaps a factor of 2 to 4 | money; there is an upper limit |
| a **queue** between app servers and database, workers write in batches | flattens the peak; confirmed scans wait safely | one more system; a status may appear later |
| **sharding**: several databases, each with a part of the tracking numbers | writes grow with the number of servers | routing, rebalancing, harder reports |

*Decision:* start with the queue, because the peak is short and one minute of delay is allowed. Watch how long scans wait in it. If the *average* load outgrows one server, shard by `tracking_no`, since both queries contain it. (Queues are [lesson 09](09_message_queues_and_streaming.md), sharding is [lesson 07](07_replication_partitioning_consistent_hashing.md) of this track.)

**Deep dive 3, if time is left: privacy.** Anybody can type in a tracking number. So numbers must not be consecutive, the public page shows the city but not the name and the street, and the number of attempts per client is limited.

### Step 7 — trade-offs (3 minutes)

| Decision | Alternative | Why | When I would switch |
|---|---|---|---|
| one relational database with a standby | a sharded key–value store | the load fits, transactions are simple | average load above about half of what one server can write |
| reads from the standby | reads from the primary | protects the writes, one minute of delay is allowed | if "delivered" must be visible at once |
| status stored twice | compute it from the scans on every read | one row answers the most frequent question | if the rules for the status change often |

Then a summary of thirty seconds: *"The system stores 40 million scans a day in one relational database with a standby. Scans are idempotent, so scanners may retry. The first bottleneck is the write load in peak season, and a queue takes care of it. With more time I would look at monitoring and at the archive."*

## 6. How to use this track

The three folders train three different things:

| Folder | What it trains | How to use it |
|---|---|---|
| [`01-fundamentals`](../README.md#01-fundamentals) | the building blocks: caches, queues, partitioning, consistency … | read in order; for each block remember the problem it solves, its price and its limit |
| [`03-assignments`](../03-assignments/assignments.md) | one building block or one combined problem, by yourself | 45 minutes with a timer, then score yourself with the rubric |
| [`02-case-studies`](../README.md#02-case-studies) | the complete method on well-known systems | try the problem **before** you read the solution |

A routine that works:

1. **Attempt first.** Read only the title of a case study, set a timer to 45 minutes, and design.
2. **Compare concerns, not boxes.** Another design can be equally good. Check whether you noticed the same *problems*, and keep a list of what you missed.
3. **Speak.** Do at least every third design aloud, with a friend or a recording.
4. **Repeat after a week** from an empty page.

Do not learn finished designs by heart: an interviewer changes one requirement, and a memorised answer falls apart. What you should know by heart is short: the seven steps, a dozen numbers (next lesson), and the price of each building block.

## Visualize it

The same plan as a timeline for a 45-minute interview:

```mermaid
gantt
    title A 45-minute interview, minute by minute
    dateFormat HH:mm
    axisFormat %M min
    tickInterval 5minute
    section Understand
    Introductions        :a0, 00:00, 3m
    Requirements         :a1, after a0, 5m
    Estimates            :a2, after a1, 3m
    section Design
    API                  :a3, after a2, 3m
    Data model           :a4, after a3, 4m
    High-level design    :a5, after a4, 10m
    section Prove it
    Deep dives           :a6, after a5, 10m
    Trade-offs           :a7, after a6, 3m
    Your questions       :a8, after a7, 4m
```

*Reading the diagram:* the first quarter goes to understanding. The picture should be complete around minute 25, which leaves three minutes to walk through a write and a read before the deep dives start at minute 28. The two long bars take 20 minutes together, and most of the grade is decided there. If the first section grows, the deep dives shrink, and they are where seniority shows.

## Common mistakes

- **Drawing before asking.** Silence feels uncomfortable, so people start with "load balancer, cache, database". → Write the requirements first.
- **Requirements without numbers.** "Highly available and low latency" fits every system in the world. → Give each quality a number, even an assumed one.
- **Designing for a billion users by default.** Big systems look impressive, so people shard a database that receives 5 writes per second. → Build what the numbers need, and explain what you would change at 10 times the load.
- **Naming products instead of properties.** "We use Kafka" is not a reason. → "I need a durable log that several consumers can read at their own speed, for example Kafka."
- **Forgetting failures.** The diagram works only on a sunny day. → For each arrow ask: what if this call is slow, fails, or happens twice?
- **Talking for 40 minutes without a pause.** The interviewer cannot steer and cannot give hints. → Check in at the end of every step.

## Interview corner

**Q1. What do you do in the first five minutes?**

<details><summary>Answer</summary>

I collect functions and quality targets: who uses the system, the three most important operations, the scale, the read-to-write ratio, and how fast, available, fresh and exact it must be. I write them down where both of us see them, together with what is out of scope. If a number is missing, I assume one and say so.
</details>

**Q2. How much estimation is enough?**

<details><summary>Answer</summary>

Enough to make the next decision. Usually that means requests per second at peak, split into reads and writes, and storage per year. Bandwidth matters when there are images or video, memory when a cache is considered. If a number would not change anything, I skip it.
</details>

**Q3. How do you choose what to go deep on?**

<details><summary>Answer</summary>

I look for the part that is special to this problem and the part that breaks first. For parcel tracking these are repeated and late scans, and the write load in peak season. Generic topics such as "I would add monitoring" come later. I propose two candidates and let the interviewer choose.
</details>

**Q4. At minute 25 you notice that your design cannot meet a requirement. What now?**

<details><summary>Answer</summary>

I say it at once: "This cannot give us exact stock, because two servers can sell the last item." Then I name the smallest change that repairs it, for example moving the check into a database transaction, and update the diagram. I do not start again from zero unless the foundation is wrong. Hiding the flaw would be worse: the interviewer has probably seen it.
</details>

**Q5. What distinguishes a senior answer from a mid-level answer?**

<details><summary>Answer</summary>

Not more boxes. A senior candidate finds the difficult parts without help, gives alternatives with their costs, speaks about failure and operation (what happens during a deployment, how do we notice a problem), and leads the conversation. A senior design is often *simpler*, because it leaves things out with a reason.
</details>

## Exercises

### Exercise 1 — make it measurable (easy)

Rewrite each wish so that it can be checked: (a) "the photo upload must not take forever"; (b) "we cannot lose orders"; (c) "the dashboard should be real-time"; (d) "it must handle the big sale".

<details><summary>Solution</summary>

There are many good answers. What matters is a number and a condition.

- **(a)** A photo of 5 MB is uploaded and confirmed within 4 seconds for 95 % of users on a mobile connection.
- **(b)** An order that was confirmed to the customer survives the failure of any single server or data centre.
- **(c)** A change appears on the dashboard within 10 seconds. (Ask! "Real-time" can mean anything from 100 ms to an hour.)
- **(d)** 20,000 page views per second for two hours, which is ten times a normal day, with p99 under 800 ms.
</details>

### Exercise 2 — questions that matter (medium)

The task is: *"Design an e-book lending service for public libraries."* Write five clarifying questions. For each, note two possible answers and what each would change in the design.

<details><summary>Solution</summary>

| Question | If the answer is … | … then |
|---|---|---|
| Can a licence be lent to only one reader at a time? | yes | lending is a contest for a limited resource: exact counting, transactions, a waiting list |
| | no | lending is a simple permission check |
| How many readers and loans per day? | 20,000 loans | one database is plenty |
| | 20 million loans | partitioning becomes a topic |
| How large are the files, and do we deliver them? | we store and deliver them | object storage and a CDN, bandwidth is a cost |
| | the publisher delivers them | we only issue time-limited download links |
| Must a loan end exactly after 21 days? | yes, on the device too | time-limited keys, a check when the book is opened |
| | roughly | a nightly job is enough |

A weak question is "Shall I use microservices?". It asks the interviewer to do your work, and the answer does not describe the problem.
</details>

### Exercise 3 — review a candidate (medium)

A candidate is asked to design an **online notebook for students** (100,000 users). This is their protocol. Find at least five problems and say what they should have done.

> *Minute 1:* "I'd use microservices with Kubernetes." · *Minute 4:* draws a load balancer, Kafka, Redis, Cassandra. · *Minute 12:* "It will be highly available and scalable." · *Minute 18:* the interviewer asks how a note is saved. "The service writes it to the database." · *Minute 25:* the interviewer asks what happens if two devices edit the same note. "Cassandra handles that." · *Minute 40:* still explaining Kafka partitions. · *Minute 45:* time is up.

<details><summary>Solution</summary>

1. **No requirements.** Nobody knows whether notes are shared, how large they are, or whether they must work offline.
2. **No estimate.** 100,000 users with, say, 20 saves a day each give 2 million saves a day: about 20 per second on average and 60 at peak. One relational database is enough; Kafka and Cassandra are unnecessary.
3. **Products without reasons, qualities without numbers.** → "99.9 % per month, 60 writes per second at peak."
4. **No write path.** The answer at minute 18 should name the API call, the check of the user's rights, the table and the reply to the client.
5. **A missed hint.** The question about two devices pointed at the central problem of this system: conflicting edits. Cassandra keeps the value with the later timestamp, so one edit is silently lost. → Send the version the device last saw, reject the save if it is outdated, and let the user choose or merge.
6. **Time.** The deep dive went to a part the system does not need, and there was no summary.
</details>

### Exercise 4 — extend the parcel tracker (hard)

A new requirement: on the day of delivery, the customer sees the **van on a map**, at most 30 seconds behind. 20,000 vans are on the road and send their position every 10 seconds. Go through the steps again, but only write down what changes: requirements, estimates, API, data model, diagram, one deep dive, one trade-off.

<details><summary>Solution</summary>

- **Requirements.** Position at most 30 s old; shown only to customers whose parcel is in that van, on that day; losing a position is harmless, because the next one arrives 10 s later. History is not needed (ask!).
- **Estimates.** 20,000 ÷ 10 s = **2,000 updates per second**, constant during the day. That is more than the scans at peak (1,200/s). At 100 bytes, the latest positions of all vans need only 20,000 × 100 bytes = **2 MB**. Storing everything would be about 17 GB per day.
- **Decision from the numbers.** Many writes, tiny data, loss is acceptable: keep only the latest position per van in an in-memory store such as Redis, not in the parcel database. One Redis node handles about 100,000 simple operations per second.
- **API.** `PUT /v1/vans/{van_id}/position` for the van, and `GET /v1/parcels/{tracking_no}/position` for the customer. The customer never sees the `van_id`.
- **Data model.** Key `van:{id}` → latitude, longitude, time, with an expiry of 2 minutes, so that a silent van disappears instead of showing an old place. The parcel row gets a `van_id` when it is loaded.
- **Deep dive: how does the map stay current?** Asking every 15 s (polling) is simple and fits 30 s of allowed delay: 10 s until the van reports plus 15 s until the browser asks gives 25 s in the worst case, plus the network. A push connection would be faster, but it keeps one connection open per viewer.
- **Trade-off.** Not storing the history saves 17 GB per day and does not record where drivers were, but we cannot answer "where was the van at 3 p.m.?" later.
</details>

## Recap

- Follow the same seven steps every time: requirements, estimates, API, data model, high-level design, deep dives, trade-offs.
- Requirements come first, and every quality gets a number. Ask only questions whose answers change the design.
- An estimate is finished when you have said what it **decides**. Often it allows you to leave something out.
- Draw a complete simple design by about minute 25, then go deep in the two or three parts that are special to this problem.
- Every box needs a requirement, every decision an alternative and a condition for switching.
- Announce steps, state assumptions, check in, and treat questions as hints. The higher the level, the more depth and leadership are expected.

## Go deeper

- [Hello Interview — the system design interview: what is expected at each level](https://www.hellointerview.com/blog/the-system-design-interview-what-is-expected-at-each-level) — former interviewers explain how breadth, depth and proactivity shift from mid-level to staff.
- [Hello Interview — delivery framework](https://www.hellointerview.com/learn/system-design/in-a-hurry/delivery) — a similar sequence of steps with its own time plan, and arguments for keeping estimates short.
- [System Design Primer](https://github.com/donnemartin/system-design-primer) — a free collection of building blocks and solved questions; good for repeated practice.
- [Google SRE book — service level objectives](https://sre.google/sre-book/service-level-objectives/) — how professionals turn "fast and reliable" into numbers, and why percentiles beat averages.
- [Design docs at Google](https://www.industrialempathy.com/posts/design-docs-at-google/) — the same thinking in daily work: context, goals and non-goals, design, alternatives.

**Next:** [lesson 01 — Estimation and latency numbers](01_estimation_and_latency_numbers.md).
