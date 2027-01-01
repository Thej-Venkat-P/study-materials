# DP-12 · Short-video feed

**Combines:** lessons [01 — estimation](../01-fundamentals/01_estimation_and_latency_numbers.md), [04 — caching](../01-fundamentals/04_caching.md), [09 — queues and streaming](../01-fundamentals/09_message_queues_and_streaming.md), [16 — batch and stream processing](../01-fundamentals/16_batch_and_stream_processing.md) and case studies [07 — video streaming](../02-case-studies/07_video_streaming_platform.md) and [13 — recommendations](../02-case-studies/13_ml_system_recommendations.md) · Full design problem · Difficulty: hard · ~60 min · updated: 2027-01-02 · [how to use the assignments](assignments.md)

**Prompt.** Design an app like TikTok. It opens with a video that is already running. One swipe, and the next one runs. There is no list to choose from: the app decides what comes next, and it learns from what you do.

- **100 million people per day**, each watches 150 videos for 20 seconds on average. That's 50 minutes.
- **10 million new videos per day**, 30 seconds long on average. Most of them come from people without followers.
- Phones on mobile networks, where the speed changes all the time.

Targets:
- **The next video starts at once** after a swipe, in 95 % of the cases.
- **The app reacts within a minute:** if you skip three football videos, football must become rare now, not tomorrow.
- **Every new video gets a chance**, also if nobody knows its creator.
- **Little waste:** the data that is loaded and never watched costs us and the user money.

Out of scope: recording and editing, converting the videos into several qualities ([case study 07](../02-case-studies/07_video_streaming_platform.md)), how the ranking model is trained ([case study 13](../02-case-studies/13_ml_system_recommendations.md)), live streams, advertising.

**Deliver** (the minutes are a suggestion):
- requirements and estimates (10 min);
- API, data model and one diagram (15 min);
- deep dives: (a) what the phone loads in advance, (b) reacting within a minute, (c) the way of a new video (25 min);
- failure modes and trade-offs (10 min).

## Rubric

**Basics**

- [ ] Sends **several videos per request**, with everything that is needed to play them.
- [ ] Loads videos in advance, and delivers them through a CDN.
- [ ] Collects what people do (watched for 18 s, skipped, liked) and uses it for the next videos.
- [ ] Calculates the video traffic (terabits per second) and the events per second.

**Solid**

- [ ] Loads only the **beginnings** of the next videos, and gives the running video priority.
- [ ] Sends the events as a stream, and keeps a small, fast summary per person in memory.
- [ ] Gives each new video a fixed number of test views, and explains how it can earn more.
- [ ] Doesn't show the same creator or topic all the time.

**Strong**

- [ ] Sees the conflict: loading in advance needs a fixed list, reacting quickly needs an open one. Offers a way out.
- [ ] Says how **exact** a finishing share of 100 views is.
- [ ] Compares short videos with short ones and long with long ones.
- [ ] Uses the test views also for safety, and knows how many people are needed to check videos by hand.

## Hints

<details><summary>Hint 1 — a nudge</summary>

The user skips 60 % of the videos after about two seconds. Which seconds of the next five videos will certainly be needed? Which ones probably not?
</details>

<details><summary>Hint 2 — how old is the decision?</summary>

The phone gets 8 videos per request and asks again when 5 are left. You skip a video now. How many videos later can this change anything? How many minutes is that?
</details>

<details><summary>Hint 3 — a new video</summary>

10 million new videos, and nobody knows anything about them. What does it cost to show each one 100 times? What does it cost to show each one 10,000 times? Compare with the 15 billion views per day.
</details>

## Reference outline

<details><summary>Reference outline (open after your attempt)</summary>

**1. Estimates** (1 day ≈ 10⁵ s, peak = 3 × average, one video second = 1.5 Mbit)

| Question | Calculation | Result |
|---|---|---|
| Views | 100 M × 150 ÷ 10⁵ s, × 3 | 150,000/s, **450,000/s at peak** |
| Requests for the feed | 8 videos each | 19,000/s, 56,000/s at peak |
| People watching at the same time | 100 M × 3,000 s ÷ 10⁵ s, × 3 | 3 M, 9 M at peak |
| Video traffic | 9 M × 1.5 Mbit/s | **13.5 Tbit/s** at peak, without waste |
| New videos | 10 M ÷ 10⁵ s | 100/s |
| Storage for them | 10 M × 30 s × 2.5 Mbit/s (all qualities) | 94 TB per day, 34 PB per year |
| Summary per person | 100 M × 2 KB | 200 GB |

*What the numbers decide:* the traffic is the big bill, so each percent of waste counts. The 450,000 events per second need a stream with many partitions. The summaries of all people fit into the memory of a few servers, so the ranking can read them in a millisecond.

**2. API**

| Call | Notes |
|---|---|
| `GET /feed?count=8` | for each video: id, address of each quality, size of the first 2 seconds, creator, text, numbers |
| `POST /events {events: […]}` | `shown`, `watched {video_id, seconds}`, `liked`, `shared`, `not_interested`; every 10 seconds, and at once after a strong signal |
| `POST /videos` → upload address | the file goes directly to the object storage ([case 07, 6.1](../02-case-studies/07_video_streaming_platform.md#61-uploads-that-survive-a-tunnel)) |

There is no page number. "The next 8" depends on everything that has happened until now, so the same request never gives the same answer.

**3. Data model**

- `videos(video_id, creator_id, seconds, language, topics, stage, state)`, where `stage` is the step on the ladder in section 7
- `video_counts(video_id, shown, finished, liked, reported)`: written by the stream, some seconds old
- `person_now(user_id, last 100 videos with seconds watched, topics with weights)`: in memory, 2 KB
- `person_long(user_id, vector)`: calculated by the model, every few hours
- `seen`: Bloom filters per person, as in [DP-11](DP-11_dating_app.md)

**4. High-level design**

```mermaid
flowchart TD
    P["Phone<br/>5 beginnings ahead"] -->|"next 8, please"| F["Feed service"]
    P -->|"video bytes"| CDN["CDN"]
    P -->|"events"| S["Stream of events"]
    F --> C["Find candidates<br/>about 1,000"]
    C --> R["Order them,<br/>apply the variety rules"]
    NOW[("What the person<br/>did just now")] --> R
    S --> NOW
    S --> V[("Counts per video")]
    V --> L["Ladder for<br/>new videos"]
    L --> C
    S --> T["Training"]
    T --> R
```

*Reading the diagram:* there are two loops. The fast one goes phone → events → "just now" → order → phone and takes seconds. The slow one goes through the counts and the training and takes minutes to hours.

**5. Deep dive: what does the phone load in advance?**

Without loading in advance, each swipe waits for the network. Loading the next videos completely sounds safe, but 60 % of them are skipped after 2 seconds. This program simulates twelve evenings with 400 videos each, on a network that jumps between 0.2 and 10 Mbit/s:

```python
import random

RATE, LENGTH, START = 1.5, 20.0, 2.0      # Mbit per second of video, seconds per video, seconds in a "beginning"
STEP = 0.1                                # the simulation advances in steps of 0.1 seconds


# Each rule says which video gets the next bits. i is on the screen; have[v] = seconds of video v that are loaded.
def only_this_one(i, have, watched):
    return i if have[i] < LENGTH else None


def next_3_complete(i, have, watched):
    return next((v for v in range(i, i + 4) if have[v] < LENGTH), None)


def beginnings(i, have, watched):
    if have[i] >= min(LENGTH, watched + 5):                 # 5 seconds of reserve here, then the next five beginnings
        for v in range(i + 1, i + 6):
            if have[v] < START:
                return v
    return only_this_one(i, have, watched)


def beginnings_and_next(i, have, watched):
    choice = beginnings(i, have, watched)
    return choice if choice is not None or have[i + 1] >= LENGTH else i + 1


def evening(rule, seed, videos=400):
    rng = random.Random(seed)
    have, seen, now = [0.0] * (videos + 9), 0.0, 0.0
    slow_starts, waited, speed, speed_until = 0, 0.0, 0.0, 0.0
    for i in range(videos):
        stop, watched = (LENGTH if rng.random() < 0.4 else 2.0), 0.0       # 40 % watch to the end, the others swipe on
        slow_starts += have[i] < 0.5
        while watched < stop - 1e-9:
            if now >= speed_until:                                         # the network changes every 1 to 8 seconds
                speed, speed_until = rng.choice([0.2, 2, 6, 10]), now + rng.uniform(1, 8)
            target = rule(i, have, watched)
            if target is not None:
                have[target] = min(LENGTH, have[target] + speed * STEP / RATE)
            if have[i] >= min(LENGTH, watched + STEP):
                watched += STEP
            else:
                waited += STEP
            now += STEP
        seen += watched
    return slow_starts / videos, waited / now, 1 - seen / sum(have)


print(f"{'':<20} slow starts   waiting   loaded for nothing")
for rule in (only_this_one, next_3_complete, beginnings, beginnings_and_next):
    evenings = [evening(rule, seed) for seed in range(12)]
    slow, waiting, wasted = (sum(column) / 12 for column in zip(*evenings))
    print(f"{rule.__name__:<20} {slow:11.0%} {waiting:9.1%} {wasted:20.0%}")
```

```text
slow starts   waiting   loaded for nothing
only_this_one               100%      9.2%                  27%
next_3_complete              14%      1.9%                  52%
beginnings                    2%      4.6%                  25%
beginnings_and_next           1%      2.6%                  43%
```

*What just happened:* "slow start" means that not even half a second of the video was there when the user swiped to it. "Waiting" is the share of the evening in which the picture stands still.

- **Only this one:** each swipe is a slow start. Even this rule wastes 27 %, because it goes on loading a video that will be skipped.
- **Next 3 complete:** waits the least, but more than half of the data is never watched. And 14 % of the starts are still slow: after several quick swipes the phone is still busy with a complete video, although three beginnings would have been more useful.
- **Beginnings:** the lowest waste and nearly no slow start. The price is a smaller reserve, so the picture stands still more often (4.6 %).
- **Beginnings and next:** if nothing else is to do, load the next video completely. This nearly halves the waiting, but the waste jumps to 43 %.

What does the waste cost? To show 13.5 Tbit/s, the CDN must deliver 13.5 ÷ 0.75 = 18 Tbit/s with "beginnings", and 13.5 ÷ 0.48 = 28 Tbit/s with "next 3 complete". **I choose "beginnings"**, and "beginnings and next" only in a Wi-Fi network, where the user doesn't pay for the data. The phone must also change to a lower quality when the network gets slow. The program above doesn't do that. I tried it with 0.4 instead of 1.5 Mbit/s in the slow phases: the waiting falls from 4.6 % to 1.5 %, and the waste stays about the same.

Five beginnings are 5 × 2 s × 1.5 Mbit/s = 15 Mbit, less than 2 MB. For this the phone needs the file in pieces: the first 2 seconds must be a piece of their own.

**6. Deep dive: reacting within a minute**

The events go into the stream, a job updates `person_now`, and 2 seconds later the ranking can see "three football videos skipped". So the server is fast. The list on the phone isn't:

- The phone asks for 8 new videos when 5 are left, because it needs 5 beginnings.
- If you skip a video just before the request, the new videos come 5 videos later. If you skip it just after the request, they come 12 videos later.
- At 20 seconds per video that's **2 to 4 minutes**. The target was one minute.

Smaller packets help only a little, because the 5 videos in advance remain. The way out: **the list on the phone isn't a promise.** Only the next two videos are fixed. The server sends 12 instead of 8, each with its topics and a score. After a strong signal the phone itself moves the football videos to the back and takes others forward. Then the reaction is visible after two videos, about 40 seconds. What it costs: some beginnings were loaded for nothing, 0.4 MB each. Kuaishou, a large Chinese short-video app, describes a small ranking model on the phone for this purpose ([Gong et al., 2022](https://arxiv.org/abs/2208.09577)).

What is a signal? Most people never press "like". The best signal is the **watched time**, and it comes for each video without any work for the user. But it must be read carefully:

- A video of 5 seconds is finished easily, one of 60 seconds isn't. So compare each video only with others of a similar length.
- 2 seconds and then a swipe is a clear "no". Watching it twice is a clear "yes".
- A phone that lies on the table plays the same video 30 times. Count at most two or three rounds.

**7. Deep dive: the way of a new video**

A new video has no data, so a ranking by popularity would never show it. The solution is a ladder of test views:

| Stage | Videos per day | Views for each | Views together | Exactness of a 30 % finishing share |
|---|---|---|---|---|
| 1 | all 10 million | 100 | 1 billion | ± 9 points |
| 2 | the best 10 % | 1,000 | 1 billion | ± 2.8 points |
| 3 | the best 1 % | 10,000 | 1 billion | ± 0.9 points |
| then | | no limit | 12 billion remain | |

*Reading the table:* the whole ladder costs 3 of the 15 billion views, so one in five videos on your screen is a test. Each stage costs the same, because ten times fewer videos get ten times more views.

The last column says how far the measured share can be away from the real one (95 % interval: 1.96 × √(0.3 × 0.7 ÷ n)). After 100 views, 30 % may really be 21 % or 39 %. So stage 1 can only throw out the clearly bad ones. That's the reason for several stages, and for a second chance: some of the rejected videos are chosen by chance and go on anyway.

- **Who sees the test?** Not any 100 people, but people who like this topic and speak this language. The topics come from picture, sound and text. A video about chess that is shown to 100 football fans gets a bad result, and it isn't the video's fault.
- **Not only followers.** Friends like everything, and the result says nothing.
- **Cheating.** The app chooses the test viewers, so a creator can't buy them. Views from a shared link count, but not for the ladder.

**Safety uses the same ladder.** An automatic check looks at each video before the first view. Before stage 3, a person looks at it: 100,000 videos per day × 1 minute ÷ 6 working hours = **about 280 people**. To check all 10 million by hand, we'd need 28,000.

**Variety.** The ranking looks at each video alone, and then the best 12 could all show the same cat. So a last step builds the list: at most two videos of one creator and three of one topic among 12, and two places for tests. Without this rule, one evening of cat videos teaches the model that you want nothing else ([case 13, 6.4](../02-case-studies/13_ml_system_recommendations.md#64-feedback-loops)).

**8. Failure modes**

| What breaks | What people see | Reaction |
|---|---|---|
| the ranking is down or slow | nothing for 5 videos | after 300 ms the feed service sends popular videos of the language, prepared every minute, filtered by `seen` |
| the stream is late | the app reacts slowly, tests stand still | the phone still changes its own order; the ladder waits and doesn't judge with half the data |
| a video is removed (crime, violence) | phones have already loaded it | the next answer of any call contains "remove these ids"; the CDN address stops working |
| the network is gone for a minute | 5 beginnings play and stop | show the rest of the current video, then a clear message; keep the events and send them later with their time |
| one video is in all feeds | nothing | that's the easy case: it's in the CDN everywhere. Its counters are split into several parts ([DP-10](DP-10_threaded_comments_and_votes.md)) |

**9. Trade-offs**

| Decision | Alternative | When you would switch |
|---|---|---|
| five beginnings | load the next videos completely | Wi-Fi, or a train with many tunnels |
| the phone changes the order | only the server decides | if the phones are too weak, or if the rules must stay secret |
| 20 % of the views for tests | 2 % as in [case 13](../02-case-studies/13_ml_system_recommendations.md) | if there are few new videos, or if most people follow creators that they know |
| watched time as the main signal | likes | for long videos, where people leave the room |
</details>

## Follow-up questions

**1. A brand-new user opens the app for the first time. Which five videos do you show?**

<details><summary>Answer</summary>

I know the language, the country, the time and the type of phone, and nothing else. So I don't try to guess a taste. I show five videos that are as *different* as possible, each very popular in its own topic: cooking, football, comedy, animals, music. All of them have thousands of views, so a skip says something about the person and not about a bad video. I keep tests of new videos away from the first 20 places. After each video the phone moves the others, and after five videos I know two or three topics that work. I'd also ask for interests at the start, but with a "skip" button, because many people leave at a form.
</details>

**2. Finance says: the traffic must become 20 % cheaper. Where do you look?**

<details><summary>Answer</summary>

I start with the waste, because nobody misses it: 25 % of the data is never watched. My first idea was to stop loading the running video at 10 seconds of reserve. In the simulation this saves almost nothing (25 % → 24 %). The reason: people who skip do it after 2 seconds, and until then the phone has just filled the first 5 seconds of reserve. So the reserve at the *start* is too large. A better rule lets it grow: 1 second plus as many seconds as the person has already watched, at most 10. Whoever has watched for 8 seconds will probably stay. Together with a lower quality in slow phases, the simulation then needs 1.63 instead of 1.99 Mbit per watched second, **18 % less**, and the waiting falls too (4.6 % → 2.0 %). Real people don't all skip after exactly 2 seconds, so I'd test the rule with a part of the users.

Second, a better codec for the few videos that make up most of the views: more calculating once, fewer bytes each time ([case 07, 6.4](../02-case-studies/07_video_streaming_platform.md#64-which-videos-deserve-more-work)). Third, a lower quality on small screens, where nobody sees a difference. For each step I watch two numbers: the bytes per watched minute, and the waiting. If the waiting rises, people leave, and that costs more than the traffic.
</details>

**3. In the EU you have to offer a feed that isn't based on a profile of the person. What changes?**

<details><summary>Answer</summary>

For very large platforms this is the law: [Article 38 of the Digital Services Act](https://eur-lex.europa.eu/eli/reg/2022/2065/oj/eng) asks for at least one option "not based on profiling" for each recommender system. I need a second way to find candidates: popular videos of the country and language, and new ones. The order may use the counts per video, but not `person_now` and `person_long`. `seen` is a limit case: it's data about the person, but it only prevents repetitions, so I'd ask the lawyers and say so in the settings. The phone must not change the order either. Technically it's small, because this feed is nearly the emergency feed from the table of failures, and it can be prepared for everybody. The harder part is honesty: the switch must be easy to find, and the choice must stay.
</details>

## More practice

- [Monolith: Real Time Recommendation System With Collisionless Embedding Table (ByteDance, 2022)](https://arxiv.org/abs/2209.07663) — how the company behind TikTok trains its models with events that are only minutes old, and why it gives up some reliability for it.
- [Real-time Short Video Recommendation on Mobile Devices (Kuaishou, 2022)](https://arxiv.org/abs/2208.09577) — the small model on the phone.
- [Case study 13 — recommendations](../02-case-studies/13_ml_system_recommendations.md) — everything inside the box "order them".
- [DP-02 — photo sharing](DP-02_photo_sharing_instagram.md) — the same screen, but with people you follow. Compare which parts disappear.
