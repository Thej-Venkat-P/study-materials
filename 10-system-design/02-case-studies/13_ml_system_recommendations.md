# ML system: recommendations — from 20 million videos to the right 20, in 200 milliseconds

**10 · System design › Case studies · Lesson 13** · ~90 min · Level: Core · Prerequisites: [ML system design](../../05-machine-learning/05-practice/05_ml_system_design.ipynb), [recommender systems basics](../../05-machine-learning/05-practice/03_recommender_systems_basics.ipynb), [MLOps essentials](../../05-machine-learning/05-practice/04_mlops_essentials.ipynb), [caching](../01-fundamentals/04_caching.md) · updated: 2026-12-26

## What you'll learn

- Design the system around a recommender: the home page of a video app with 50 million users per day.
- Explain the **funnel** of candidate generation, ranking and re-ranking, and give each stage a share of a 200 ms budget.
- Keep training and serving consistent with a **feature store** and **point-in-time correct** training data.
- Connect offline metrics, A/B tests and business goals, and say why they often disagree.
- Handle **feedback loops** and **cold start**, which no better model solves on its own.
- Plan retraining, roll-out, monitoring, and a page that still works when the model doesn't.

## Big picture

> **Try it first.** Take 45 minutes: "Design the recommendations on the home page of a video app." Then read on and compare.

A good bookseller greets you and recommends three books. They did not read a million books while you were waiting. They walked to two or three shelves that fit you, pulled out some titles, compared these few with care, and made sure not to hand you three books by the same author.

That is exactly the architecture of a large recommender:

| Bookseller | System | Size |
|---|---|---|
| all books in the shop | the catalogue | 20,000,000 videos |
| pulls titles from a few shelves | **candidate generation** (retrieval): fast and rough | about 2,000 |
| compares them with care | **ranking**: slow and precise | 500 scored by the big model |
| avoids three of the same | **re-ranking**: rules for the whole page | 20 shown |

The **models** are taught in the machine learning section. Here they are boxes with a cost, a latency and an appetite for data. What makes this system special is that **it eats its own output**: today's recommendations decide which clicks we see, and these clicks train tomorrow's model. A bug in an ordinary service returns an error. A bug here returns a slightly worse page, for weeks, and nobody gets an alert.

## 1. Requirements

**Functional**

- A signed-in user opens the home page and gets 20 personalised videos, with more on scrolling.
- The page reacts to what the user did **a few minutes ago**.
- New videos can appear within an hour of the upload.
- Watched, blocked or unsuitable videos don't appear.

**Non-functional** (assumed targets)

| Quality | Target |
|---|---|
| Latency | 200 ms at p99 on the server |
| Availability | 99.95 % for *a* page, personalised or not |
| Freshness | user actions count after 5 min, new videos after 1 h |
| Quality | better long-term watch time, without hurting the guardrails (section 6.3) |

**Out of scope:** ads, search, "related videos", the player itself.

**Questions to ask:** What is the business goal: clicks, watch time, or users who return next month? Can we use data about the user's age or location? How quickly does the catalogue change? Is there a system today that we must beat?

The first question is the most important. A system that maximises clicks learns to love misleading thumbnails.

## 2. Estimates

Assume 200 million users, of whom 50 million are active per day, 10 page requests per active user per day, and 20 million videos. One day ≈ 10⁵ s, and 1 KB = 1,000 bytes.

| Quantity | Calculation | Result |
|---|---|---|
| Page requests | 50 M × 10 ÷ 10⁵ s | 5,000/s, peak **15,000/s** |
| Impressions (videos shown) | 500 M × 20 | 10 billion per day |
| Events | 10¹⁰ ÷ 10⁵ s | 100,000/s, peak 300,000/s |
| Event log at 200 B | 10¹⁰ × 200 B | 2 TB/day, 180 TB for 90 days |
| Scores by the big model, 500 per request | 15,000 × 500 | **7.5 million/s** at peak |
| Video vectors, 128 numbers of 4 B | 20 M × 512 B | **10 GB** |
| Video features at 1 KB | 20 M × 1 KB | 20 GB |
| User features at 2 KB | 200 M × 2 KB | 400 GB |

What the numbers decide:

- **The big model can't score everything.** 20 million videos × 15,000 requests/s are hopeless. This is why the funnel exists.
- **Ranking is the expensive part.** If one GPU server scores 500,000 pairs/s (an assumption to measure for your model), the peak needs 15 servers, and about 30 with room for failures and growth. Halving the candidates halves this bill.
- **All video vectors fit into the memory of one machine.** So replicate the vector index instead of sharding it.
- **Video features belong inside the ranking servers.** Fetching 7.5 million rows/s over the network would need a large cluster of its own; 20 GB fit into local memory. User features are 400 GB, but only one row per request: a sharded key-value store is right.

## 3. API

```http
GET /v1/home?limit=20

200 OK
{ "request_id": "rq_5f1",
  "items": [ { "video_id": "v_881", "position": 1 }, ... ],
  "next": "opaque-page-token" }

POST /v1/events
[ { "type": "impression", "request_id": "rq_5f1", "video_id": "v_881",
    "position": 1, "at": "2026-12-26T18:04:11Z" },
  { "type": "watch", "request_id": "rq_5f1", "video_id": "v_881", "seconds": 140 } ]
```

- The **`request_id`** connects what we showed with what the user did. Without it you can't build training data.
- **Impressions are events too.** "Shown and ignored" is the negative example that the model needs.
- **`position`** is stored, because a video at the top gets more clicks than the same video further down (section 6.4).
- Events arrive in batches, late and sometimes twice. Each carries an id, so that duplicates can be removed.

## 4. Data model

| Data | Store | Key and access |
|---|---|---|
| Video metadata | relational database, cached | `video_id` |
| **Online features** (latest value) | key-value store in memory | `user_id` → one row per request |
| **Offline features** (full history) | columnar files in object storage | entity, time → scans for training |
| Video vectors | approximate-nearest-neighbour index | vector → the closest videos |
| Event log | log (e.g. Kafka), then object storage | append; read by stream and batch jobs |
| Models | registry with versions | name, version |
| Fallback lists | cache | country, language |

A **feature** is an input of the model, such as "videos about cooking watched in the last 7 days". Look at the two feature rows of the table: the same feature lives in two stores, because serving needs *the newest value of one user in a millisecond*, and training needs *the values of millions of users at past moments*. No single store is good at both. A **feature store** is the layer that defines a feature **once** and fills both.

The offline table keeps two times per value:

```sql
CREATE TABLE user_features_history (
    user_id      TEXT,
    cooking_7d   INT,
    event_time   TIMESTAMP,   -- the moment that the value describes
    available_at TIMESTAMP    -- the moment when serving could have read it
);
```

Section 6.2 shows why the second one is needed.

## 5. High-level design

**View 1: the request path**

```mermaid
flowchart TD
    U["App"] --> R["Recommendation service"]
    R -- "1 · user features" --> FS[("Online<br/>feature store")]
    R -- "2 · candidates" --> S1["Vector index<br/>(two towers)"]
    R --> S2["Subscriptions,<br/>trending, new"]
    R -- "3 · filter, then score" --> K["Ranking servers<br/>(GPU, video features<br/>in memory)"]
    R -- "4 · page rules" --> P["Re-ranking"]
    R -. "if anything is late" .-> F[("Fallback lists")]
```

1. Load the user's features: long-term interests and the videos of the last minutes.
2. Ask several **candidate sources** in parallel and merge about 2,000 videos.
3. Remove watched and blocked videos. A light model keeps the best 500, and the big model scores these.
4. Apply the rules for the page as a whole, return 20 videos, and log the request.

**View 2: the learning loop**

```mermaid
flowchart LR
    E["Events"] --> L[("Log")]
    L --> ST["Stream job"]
    ST -- "minutes" --> ON[("Online<br/>features")]
    L --> OFF[("Offline features<br/>and events")]
    OFF --> T["Training"]
    T --> G{"Better than<br/>the current model?"}
    G -- "yes" --> REG["Registry"]
    REG --> AB["A/B test,<br/>roll-out"]
    AB --> SV["Serving"]
    SV -- "new events" --> E
```

**Why several candidate sources?** Each has a blind spot. The vector index finds videos similar to your taste, but it doesn't know that your favourite channel uploaded something ten minutes ago. "Trending" knows nothing about you, but it works for everybody. The sources are independent, so a slow one is simply left out. Instagram describes the same structure for its Explore page: several sources, two ranking stages and a final re-ranking ([Meta, 2023](https://engineering.fb.com/2023/08/09/ml-applications/scaling-instagram-explore-recommendations-system/)).

**Could we compute everything at night?** Precompute 100 videos for each user and store them: 200 M × 100 × 8 B = 160 GB. That is simple and very fast.

| | Nightly batch | Online (our choice) |
|---|---|---|
| Reacts to the last minutes | no | yes |
| Work | for 200 M users, although only 50 M come | only for real requests |
| Complexity | low | high |
| A new user | gets nothing | gets something |

If the interviewer's product were a weekly e-mail, batch would be the right answer. We keep it as a building block: last night's list is an excellent fallback.

## 6. Deep dives

### 6.1 The funnel and the 200 ms

**Candidate generation** usually relies on a **two-tower model**: one network turns the user into a vector, another one turns a video into a vector, and training places users close to videos they enjoy. The videos' vectors are computed **in advance**. At request time, only the user's vector is computed, and an index finds its nearest neighbours. YouTube described this in 2016: recommendation becomes a nearest-neighbour search that fits into tens of milliseconds ([Covington et al.](https://research.google/pubs/deep-neural-networks-for-youtube-recommendations/)). How the approximate index works is shown in [vector search and ANN](../../07-gen-ai/06-rag/03_vector_search_and_ann.ipynb).

The price: the two towers meet only in one dot product. They can't use a **crossed** feature such as "how often did *this* user watch *this* channel?". The ranking model can, and that is why it is better and slower.

| Step | Budget (p99) | Notes |
|---|---|---|
| User features, user vector | 15 ms | one read, one small model |
| Candidate sources, in parallel | 30 ms | cut off at 30 ms, continue with what is there |
| Filters and light model | 20 ms | 2,000 → 500 |
| Big ranking model | 60 ms | 500 videos in one GPU batch |
| Re-ranking | 10 ms | rules on 500 rows |
| **Sum** | **135 ms** | 65 ms remain for network and queues |

Adding the p99 values is a cautious simplification: the steps are rarely all slow in the same request.

**What does the ranking model predict?** Not one number. Look at two videos:

| | P(click) | Expected watch time after a click | Expected watch time per impression |
|---|---|---|---|
| A: "You won't BELIEVE this" | 0.30 | 20 s | 6 s |
| B: a good documentary | 0.10 | 240 s | **24 s** |

Ranked by clicks, A wins. Ranked by expected watch time, B wins by far. YouTube's ranking model of 2016 was trained on watch time for this reason. Later systems predict several outcomes at once (click, watch time, like, "not interested") and combine them with weights ([Zhao et al., 2019](https://research.google/pubs/recommending-what-video-to-watch-next-a-multitask-ranking-system/)). The **weights are a product decision**. Write them down, version them, and change them only with an A/B test.

**Re-ranking** looks at the page, not at single videos: at most two videos per channel, a mix of topics, some places for new videos. These rules cost a little predicted watch time per page. They exist because a page of 20 almost identical videos is a bad page, even if each one has a high score.

### 6.2 Training data that doesn't cheat

The training table has one row per impression: the features **as they were at that moment**, and what happened afterwards. "As they were" is harder than it sounds.

Take one feature, `cooking_7d`, computed by a nightly job that finishes at 03:00:

| `event_time` | `available_at` | Value |
|---|---|---|
| 4 March 00:00 | 4 March 03:00 | 12 |
| 5 March 00:00 | 5 March 03:00 | 15 |
| 6 March 00:00 | 6 March 03:00 | 31 |

The user saw a cooking video on **5 March at 01:00** and watched it. Which value goes into the training row?

- **31** (the newest value today) contains the future: the user watched so much *because* of this evening. The model looks brilliant offline and disappoints online. This is **leakage**.
- **15** has an `event_time` before the impression. But at 01:00 the job hadn't finished: serving could not have known it. This is a small, frequent leak.
- **12** is what the live system really saw. This is the **point-in-time correct** value.

```sql
SELECT i.user_id, i.video_id, i.watched_seconds,
       (SELECT f.cooking_7d
        FROM   user_features_history f
        WHERE  f.user_id = i.user_id
          AND  f.available_at <= i.shown_at      -- never look into the future
        ORDER  BY f.available_at DESC LIMIT 1) AS cooking_7d
FROM   impressions i;
```

Feature stores offer this as a built-in join. [Feast](https://docs.feast.dev/getting-started/concepts/point-in-time-joins), for example, searches backward from the time of each row, up to a maximum age.

There is a second way: **log the features at serving time**, together with the request. Then training sees exactly what serving saw, including bugs and missing values.

| | Join history | Log what was served |
|---|---|---|
| Training and serving equal | only if both computations agree | **yes, by construction** |
| A new feature | can be computed for past data | needs weeks of waiting |
| Storage | history per feature | at 2 KB, 10 billion rows would be 20 TB **per day** |

Decision: log served features for a **sample** (all watched videos and 5 % of the ignored ones, with a weight to correct for the sampling), and use the join when we try out a new feature.

The enemy in both cases is **training/serving skew**: the feature is computed in SQL for training and again in Java for serving, and the two differ in one detail, for example the time zone of "7 days". One definition for both paths is the main reason for a feature store. More in [MLOps essentials](../../05-machine-learning/05-practice/04_mlops_essentials.ipynb).

### 6.3 Offline metrics, online metrics, A/B tests

| Level | Question | Metric |
|---|---|---|
| Retrieval, offline | are the good videos among the 2,000? | recall@2000 |
| Ranking, offline | is the order right, are the probabilities honest? | NDCG, AUC, calibration |
| Online | do people get more out of it? | watch time per user, days active |
| **Guardrails** | what must not get worse? | latency, "not interested" clicks, reports, share of small channels |

Offline metrics are cheap filters. They reject bad ideas in an hour. But they replay clicks that the **old** system produced, so they can't value a good video that nobody was shown. The YouTube paper says plainly that live results did not always follow the offline ones. **An A/B test decides.**

Assign **users**, not requests, by a hash of the user and the experiment. How many do you need? A rule of thumb for 80 % power is n ≈ 16 · p(1 − p) ÷ δ² per group. If 5 % of the users do something (p = 0.05), and you want to detect a relative change of 1 % (δ = 0.0005):

16 × 0.05 × 0.95 ÷ 0.0005² ≈ **3 million users per group**.

With 50 million users per day that is possible, but only for a few experiments at a time without overlap. Small improvements need large groups. Run the test for at least two full weeks: weekends differ, and users click on anything new at first. For a quick comparison of two rankers, mix both lists on one page and count whose videos are watched (**interleaving**). It needs far fewer users.

### 6.4 Feedback loops

```mermaid
flowchart LR
    M["Model prefers<br/>cooking"] --> S["Page shows<br/>cooking"]
    S --> C["User clicks<br/>cooking"]
    C --> D["Data says:<br/>cooking works"]
    D --> M
```

The model never learns what would have happened with a video that it didn't show. Three effects follow, each with its own remedy:

- **Position bias.** Assume that users look at place 1 always, but at place 10 only 15 % of the time. A video that is equally good then gets 10 % clicks at the top and 1.5 % at place 10. Trained naively, the model learns "top videos are good". Remedies: weight the examples by the probability of being seen, or give the position to the model as a separate small input during training and leave it out when serving, as Zhao et al. do. The [ML system design lesson](../../05-machine-learning/05-practice/05_ml_system_design.ipynb) shows the first remedy with numbers.
- **The rich get richer.** Popular videos collect data, and data makes them more popular. Remedy: **exploration**, a small budget for videos about which we are uncertain.
- **The narrow taste.** One evening of cat videos, and the page is full of cats. Remedies: variety rules, slower long-term features next to fast ones, and a "not interested" button that acts at once.

What does exploration cost? 2 % of 10 billion impressions are 200 million per day. With 100,000 new videos per day, each gets about 2,000 impressions, enough for a first estimate. Decision: 2 % exploration, in places 5 to 20, marked in the log. As a bonus, this part of the data is not distorted by the model, which makes it precious for evaluation.

### 6.5 Cold start

| Who is new? | What we don't have | What we use |
|---|---|---|
| **User** | any history | country, language, device, time; popular videos there; three topics chosen at registration; after the first video, the session |
| **Video** | any clicks | the video tower with content features: title, language, channel, a vector from picture and sound; exploration budget |
| **Country or product** | everything | rules and popularity first, a model later |

The reaction **within a session** matters more than any clever model for new users. After two watched videos, their vector should already have moved. That is the reason for the stream job in view 2.

### 6.6 New models without broken pages

**Retraining.** Tastes and videos change every day. Retrain the ranking model daily, from the last weeks of data. Continue from yesterday's weights, and train from scratch now and then. Some systems train continuously. ByteDance describes updates within minutes, traded against some reliability ([Monolith, 2022](https://arxiv.org/abs/2209.07663)). Daily is a sensible start: it is simple to check, and simple to roll back.

**The trap with two towers.** A new training run produces a **new vector space**. User vectors of version 8 compared with video vectors of version 7 give results that look valid and are nonsense. So treat the user tower and the video index as **one release**:

1. Compute all 20 million video vectors with version 8, and build a second index.
2. Check recall offline, and compare a sample of pages.
3. Switch both with a single pointer. Every request carries the version from the user vector to the index.
4. Keep version 7 for a day, for the way back.

**Roll-out:** automatic checks (data complete? metrics within limits? score distribution similar?) → shadow traffic without effect → 1 % → A/B test → everybody. Keep a small **holdout** group, for example 1 % of users on a frozen, older system for several months. It shows whether all the small wins add up.

## 7. Failure modes and operations

| What breaks | How we notice | What users see | What the system does |
|---|---|---|---|
| Ranking servers slow | p99, timeouts | a slightly worse page | order of the light model; fewer candidates |
| One candidate source late | share per source falls | nothing obvious | continue without it |
| Online feature store down | error rate | less personal page | default values, last vector from cache |
| Everything down | errors | last night's list, or trending by country | fallback lists, ready in every region |
| A feature is empty after a change upstream | **share of missing values** jumps | worse page, no error | alert; freeze the training; default value |
| Bad model released | online metrics per version | worse page | switch the pointer back |

The dangerous rows are the last two, because every server is green. So monitor **data and predictions**, not only machines: the age and missing share of each feature, the distribution of each feature compared with training, the mean predicted against the mean observed click rate (**calibration**), and the share of requests that ended in a fallback.

A fallback must be tested. Send 0.1 % of the traffic through it all the time.

**Privacy:** the event log shows what people watch, and this can reveal health, religion or politics. Limit how long raw events are kept, delete them when a user leaves, and leave sensitive topics out of the features.

## 8. Trade-offs

| Decision | Alternative | Why this one | When you'd switch |
|---|---|---|---|
| Funnel of three stages | one model for everything | the only way to score 20 M videos in 200 ms | a catalogue of a few thousand items |
| Online computation | nightly lists | reacts within minutes | e-mails, slow catalogues, small teams |
| Predict several outcomes | clicks only | clicks alone reward clickbait | a first version: one honest target |
| Feature store | features in each service's code | one definition, less skew | one model with ten features |
| Daily retraining | continuous training | easy to check and roll back | trends that live for minutes |
| 2 % exploration | none | data about new videos | higher for young catalogues |
| Video features in local memory | remote store | saves 7.5 M reads/s | features much larger than the memory |

Start simple in real life: popular videos per country, then one ranking model, then the rest. [Google's rules of machine learning](https://developers.google.com/machine-learning/guides/rules-of-ml) begin with the advice not to be afraid of launching without ML.

## Visualize it

One request on the critical path, with the time that has passed since its arrival. The vector index is slow this time.

```mermaid
sequenceDiagram
    participant A as App
    participant R as Rec service
    participant F as Features
    participant C as Sources
    participant K as Ranking
    A->>R: GET /home
    R->>F: user features
    F-->>R: at 15 ms
    R->>C: ask 4 sources
    C-->>R: 3 answers, 1,600 videos
    Note over R,C: 45 ms: stop waiting for the 4th
    R->>K: light model, 1,600 to 500
    K-->>R: at 65 ms
    R->>K: big model, 500 videos
    K-->>R: at 125 ms
    R->>R: page rules, pick 20
    R-->>A: 20 videos at 135 ms
    R-)F: log for training (async)
```

**Reading the diagram:** the service doesn't wait for the slowest source. It has a deadline per stage, and a missing source costs some quality but no time. The last arrow is asynchronous: the user doesn't wait for the log, yet without that log there is no training data tomorrow.

## Common mistakes

- **Starting with the model.** Interviewers want the goal, the numbers and the funnel first. The network architecture comes last.
- **Optimising clicks** because they are easy to count. You get misleading titles. Choose a target close to the real goal, and add guardrails.
- **Joining today's features to yesterday's events.** It leaks the future. Join on the time when the value was available.
- **Computing features twice,** once for training and once for serving. The two drift apart without an error.
- **Forgetting impressions.** Without "shown and ignored", the model has no honest negative examples.
- **Trusting an offline gain.** It is measured on data that the old system chose. Test online.
- **Updating the user tower and the index separately.** The vectors come from different spaces.
- **No plan without the model.** The home page must also work when every GPU is gone.

## Interview corner

**Q1. Why not use one good model for all videos?**

<details><summary>Answer</summary>

Because of the arithmetic: 20 million videos × 15,000 requests/s = 3 × 10¹¹ scores per second. At an assumed 500,000 scores/s per server, that would need 600,000 servers. A two-tower model turns the problem into a nearest-neighbour search, with the video side computed in advance. It is less precise, so a precise model re-orders the few hundred best. Each stage trades precision for a smaller input to the next.
</details>

**Q2. The new model wins offline by 3 % and loses the A/B test. What are your suspects?**

<details><summary>Answer</summary>

- **Leakage:** a feature contained information from after the impression.
- **Skew:** a feature is computed differently in serving, or often missing. Compare logged with offline values for the same requests.
- **Biased data:** offline, the model was rewarded for imitating the old system.
- **Wrong target:** the metric (clicks) isn't the goal (watch time).
- **Latency:** the bigger model is slower, and slower pages lose users. Check the guardrails.
- **The test:** too short, or unequal groups.
</details>

**Q3. How do you make the page react within a minute?**

<details><summary>Answer</summary>

Most of the value comes from features, not from training. The events go through a stream job that updates "last 20 videos" and short-term counters in the online store within seconds. The user vector is computed per request from these. Item counters (clicks in the last hour) are updated in the same way. Continuous training is the second step, needed only if new videos explode within minutes.
</details>

**Q4. Traffic and catalogue grow 100×. What changes?**

<details><summary>Answer</summary>

- **Catalogue, 2 billion videos:** the vectors need 1 TB. Shard the index, search all shards in parallel, and compress the vectors. First ask whether all of them deserve a place: most old videos are never watched.
- **Traffic, 1.5 million requests/s at peak:** ranking dominates, with about 3,000 GPU servers. Fewer candidates, a smaller model distilled from the big one, 8-bit numbers, and caching of the page for a minute save more than new hardware.
- **Events, 30 million/s at peak:** sample the negatives early.
</details>

**Q5. How do you keep the system from harming users?**

<details><summary>Answer</summary>

Separate three levels. **Hard rules** before ranking: illegal or age-restricted content is filtered, never just scored lower. **Objectives:** include negative signals ("not interested", reports), and surveys that ask whether the time was well spent. **Guardrails and audits:** share of borderline content, variety per user, results by user group. Someone outside the ranking team should own the guardrails.
</details>

## Exercises

### Exercise 1 — size another system (easy)

A shop has 2 million products and 8 million visits per day with 5 recommendation boxes each. Every box ranks 300 candidates. Compute the average and peak request rate, the scores per second at peak, and the memory for vectors of 256 numbers with 4 bytes. Do you need an approximate index?

<details><summary>Solution</summary>

- Requests: 8 M × 5 = 40 M/day ÷ 10⁵ s = **400/s**, peak **1,200/s**.
- Scores: 1,200 × 300 = **360,000/s** at peak. A single server of our assumed kind would do; use two or three for availability.
- Vectors: 2 M × 1,024 B ≈ **2 GB**.
- An exact search needs 2 M × 256 multiplications and additions, about 1 GFLOP per request. At 1,200/s that is over 1 TFLOP/s. A GPU can do that in batches, so exact search is possible, but an approximate index is cheaper and is available in many databases.
</details>

### Exercise 2 — find the leak (medium)

A colleague builds training data for "will the user watch this video?" with these features: (a) total views of the video; (b) average watch time of the user over all time; (c) hour of the day; (d) whether the video is in the user's "liked" list. The values come from today's production tables, the events from last month. Which features leak, and how do you repair them?

<details><summary>Solution</summary>

- **(a) leaks:** today's count contains last month's views, including the one we want to predict, and the later success of the video. Use the count that was available at the time of the impression.
- **(b) leaks a little:** the average contains the event itself and everything after it. Use the value of that time.
- **(c) is fine,** if it is computed from the time of the event, in the user's time zone.
- **(d) leaks strongly:** people like a video *after* watching it. In the training data, "liked" nearly always means "watched". Use only likes with a timestamp before the impression, and consider dropping the feature, since watched videos are filtered anyway.

A quick test: a single feature that predicts almost perfectly is nearly always a leak.
</details>

### Exercise 3 — read the experiment (medium)

A new ranking model runs for one week on 5 % of the users. Watch time +2.1 %, clicks −1.5 %, "not interested" −4 %, p99 latency +40 ms, videos from small channels −12 %. All differences are statistically significant. Ship it?

<details><summary>Solution</summary>

Not yet, but it looks good.
- Fewer clicks with more watch time and fewer rejections: the model shows less clickbait. This is the desired direction.
- **One week is short.** Extend to at least two, and look at the trend per day: does the gain shrink?
- **Latency:** does p99 stay under 200 ms? If it moves from 150 to 190 ms, the reserve is gone. Fewer candidates or a smaller model may keep most of the gain.
- **Small channels −12 %** is the serious point. Creators who get no viewers leave, and an experiment on viewers doesn't show that. Decide with the product owner: add a rule in re-ranking or a term in the objective, and test again.

A good answer names who decides: the guardrail belongs to the product, not to the model team.
</details>

### Exercise 4 — news instead of videos (hard)

A news app wants the same system: 5,000 new articles per day, and most are dead after 12 hours. What do you change?

<details><summary>Solution</summary>

- **The catalogue is tiny and always cold.** About 5,000 living articles: you may score **all** of them with a light model, and need no vector index at all.
- **Click history per article comes too late.** By the time it is reliable, the article is old. Use content features (topic, entities, a text vector), the author, and very fast counters: the click rate of the last 10 minutes by region, updated by the stream job.
- **Training:** the article id is useless as a feature, because tomorrow's articles are different. Learn "this user likes regional politics", not "this user likes article 77".
- **Exploration** becomes central: every new article gets some impressions in its first minutes, for example with a bandit method that shifts traffic to the winners quickly.
- **Rules by editors:** breaking news is pinned, corrections are shown at once, and one topic must not fill the page. The editors need a tool, not a ticket to the ML team.
- **Freshness** enters the score as a decay with the age, with a different speed per category.
- Personalising news has social side effects, so show everybody a common block of top stories.
</details>

## Recap

- The **funnel** exists because of arithmetic: cheap retrieval over millions, expensive ranking over hundreds, page rules for the last twenty.
- Give every stage a deadline, and a fallback for when it misses it.
- Choose a target near the real goal. Clicks alone reward clickbait.
- Training rows need the feature values that serving **could have known** at that moment.
- One definition per feature for training and serving, or logged features, prevents skew.
- Offline metrics filter ideas, and A/B tests with guardrails decide.
- The system produces its own training data: correct for the position, explore a little, and enforce variety.
- User tower and video index are one release. Monitor data and predictions, not just servers.

## Go deeper

- [Deep Neural Networks for YouTube Recommendations (Covington et al., 2016)](https://research.google/pubs/deep-neural-networks-for-youtube-recommendations/) — the classic two-stage design, with many practical lessons.
- [Recommending What Video to Watch Next: A Multitask Ranking System (Zhao et al., 2019)](https://research.google/pubs/recommending-what-video-to-watch-next-a-multitask-ranking-system/) — several objectives in one model, and position bias.
- [Scaling the Instagram Explore recommendations system (Meta, 2023)](https://engineering.fb.com/2023/08/09/ml-applications/scaling-instagram-explore-recommendations-system/) — sources, two ranking stages and caching in a very large system.
- [Monolith: Real Time Recommendation System With Collisionless Embedding Table (2022)](https://arxiv.org/abs/2209.07663) — training on fresh events within minutes.
- [Feast — point-in-time joins](https://docs.feast.dev/getting-started/concepts/point-in-time-joins) — correct training data, with a worked example.
- [Rules of Machine Learning (Google)](https://developers.google.com/machine-learning/guides/rules-of-ml) — 43 rules, from the first launch without ML to training/serving skew.

**Next:** [lesson 14 — LLM application platform](14_llm_application_platform.md).
