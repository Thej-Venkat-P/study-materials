# News feed — who does the work, the writer or the reader?

**10 · System design › Case studies · Lesson 04** · ~90 min · Level: Core · Prerequisites: [caching](../01-fundamentals/04_caching.md), [databases in system design](../01-fundamentals/06_databases_in_system_design.md), [message queues and streaming](../01-fundamentals/09_message_queues_and_streaming.md) · updated: 2026-12-26

## What you'll learn

- Estimate the two sides of a feed: posting that fans out to followers, and reading that collects from authors.
- Compare **fan-out on write** with **fan-out on read**, and combine them into a hybrid that survives celebrities.
- Design the timeline store: what an entry contains, how many entries you keep, and for whom.
- Page through a feed that changes while the user scrolls.
- Make sure that a deleted post, a block or a new audience setting takes effect at once, although copies are everywhere.
- Place ranking in the design, with a latency budget and a fallback.

## Big picture

A **news feed** shows you the recent posts of the people you follow. The simplest version is one SQL query: "the newest 20 posts whose author is in my list". It works, until millions of people ask it several times a day.

Think of a newspaper. The publisher can bring a copy to every subscriber's door each morning: much work for the publisher, no waiting for the reader. Or the reader walks past the kiosks and collects the papers: no work for the publisher, a long walk for the reader. A feed has the same two options, called **push** (fan-out on write) and **pull** (fan-out on read). **Fan-out** means that one event causes many operations.

Try the problem yourself for 45 minutes first: 200 million daily users, 50 million posts a day, and some accounts with 50 million followers.

What makes this system special: the load depends on the **shape of the social graph**. An average post concerns 200 people, a post of a star 50 million, 250,000 times as many. No single strategy is good for both. The second difficulty is easy to overlook: as soon as you deliver copies, you must be able to take them back.

## 1. Requirements

**Functional**

1. A user publishes a post (text, optionally images).
2. A user opens the feed and sees posts of followed accounts, best first, and can scroll further.
3. Follow, unfollow, block; delete a post; choose the audience of a post ("everyone" or "followers").

**Non-functional**

| Quality | Target |
|---|---|
| Latency | first page p99 below 300 ms on the server side |
| Freshness | 95 % of followers can see a new post within 5 s; a delay of a minute is not a disaster |
| Own posts | visible to the author immediately |
| Deletes and blocks | effective within a few seconds, everywhere, always |
| Availability | 99.95 %; a slightly old feed is better than an error |

Freshness and deletion have different targets on purpose. A late post annoys nobody. A post that is still visible after its deletion can harm somebody.

**Out of scope:** image upload and delivery (object storage and a [CDN](../01-fundamentals/05_cdn_and_edge.md)), comments, advertising, the training of the ranking model.

**Questions you would ask**

- *Chronological or ranked?* Ranked, but the design should work without ranking too.
- *How many accounts does a user follow, and what is the maximum number of followers?* This decides between push and pull.
- *One-way following or mutual friendship with a limit?* With at most a few thousand friends, the celebrity problem doesn't exist.

## 2. Estimates

Assumptions: 200 million daily active users, 10 feed requests per user and day, 50 million posts per day, 200 followers per post on average. One day ≈ 10⁵ s, peak = 3 × average.

| Quantity | Calculation | Result |
|---|---|---|
| Feed requests | 200 M × 10 ÷ 10⁵ | 20,000/s, **60,000/s at peak** |
| Posts | 50 M ÷ 10⁵ | 500/s, 1,500/s at peak |
| Push: timeline inserts | 1,500 × 200 | **300,000/s at peak** |
| Pull: author lookups | 60,000 × 200 followed accounts | **12,000,000/s at peak** |
| Post storage | 50 M × 1 KB | 50 GB/day, 18 TB/year, about 55 TB with 3 copies |
| Posts loaded for display | 60,000 × 20 per page | 1.2 million/s at peak |
| Outgoing data without images | 1.2 M × 1.5 KB | 1.8 GB/s ≈ 14 Gbit/s |

**What the numbers decide:**

- Push costs 40 times fewer operations than pull. The reason is not magic: a user reads 10 times per day but writes only 0.25 posts per day, and 10 ÷ 0.25 = 40.
- One post of an account with 50 million followers causes 50 million inserts. Even if the complete peak capacity of 300,000 inserts/s worked on nothing else, it would take **167 seconds**. Push alone misses the freshness target and delays everybody else's posts.
- 1.2 million post lookups per second can only come from a cache.

## 3. API

```text
POST   /v1/posts      { client_post_id, text, media_ids, audience }   → 201 { post_id }
DELETE /v1/posts/{post_id}                                            → 204
GET    /v1/feed?limit=20&cursor=...   → { items: [ ... ], next_cursor }
PUT    /v1/follows/{user_id}          DELETE /v1/follows/{user_id}
PUT    /v1/blocks/{user_id}           DELETE /v1/blocks/{user_id}
```

- `client_post_id` is chosen by the app, so that a repeated request after a timeout doesn't publish the post twice.
- `cursor` is opaque: the client sends back what it got. That leaves the server free to change its content (section 6.3).
- The feed returns complete items (text, author name, image URLs, counts), not only IDs. Otherwise a phone would need 20 further requests over a slow network.

## 4. Data model

| Data | Key | Content | Main question |
|---|---|---|---|
| `posts` | `post_id` | author, text, media, audience, state | give me these 20 posts |
| `posts_by_author` | `author_id`, `post_id` descending | – | the newest posts of one author |
| `followers` | `author_id`, `follower_id` | since when | whom must I push to? |
| `following` | `user_id`, `author_id` | since when | whom do I follow? |
| `blocks` | `user_id`, `blocked_id` | – | may these two see each other? |
| `timeline` (cache) | `user_id` | up to 500 entries (`post_id`, `author_id`, flags) | the candidates for my feed |

**Post IDs are ordered by time.** A 64-bit ID with the time in the upper bits (a "snowflake", see [Discord's description](https://docs.discord.com/developers/reference)) sorts new posts first without another index, and any server can create one. How such IDs are built, and what a wrong clock does to them: [lesson 19](../01-fundamentals/19_unique_ids_and_clocks.md).

**The follow relation is stored twice,** once per direction, because both questions are frequent and each must hit a single partition. The second table is updated asynchronously from the first one's change events.

**Which store?** Every question above is a key lookup or a short range under one key, and 1,500 posts/s need partitioning sooner or later. A wide-column store or a sharded relational database both work; choose what the team can operate. `timeline` is different: it can always be computed again from the other tables, so it lives in memory and needs no backup.

## 5. High-level design

**Publishing:**

```mermaid
flowchart TD
    U["Author's app"] --> PS["Post service"]
    PS --> DB[("Posts,<br/>posts by author")]
    DB -->|"change event"| Q["Event log"]
    Q --> F["Fan-out workers"]
    F -->|"who follows?"| G[("Followers")]
    F -->|"ordinary account:<br/>insert the post ID"| T[("Timeline cache")]
    F -->|"celebrity: no push"| C[("Recent posts<br/>per celebrity")]
```

1. The post service stores the post and answers the author at once. The author doesn't wait for the fan-out.
2. The stored change becomes an event in a log. Using the database's change stream (or an outbox table) avoids the case "post saved, event lost"; [lesson 09](../01-fundamentals/09_message_queues_and_streaming.md) explains it.
3. Fan-out workers read the followers in pages of 1,000 and insert the ID into each timeline. Every page is its own job, so a crash repeats at most one page. Repeating is harmless, because an ID is inserted into a timeline only once.

**Reading:**

```mermaid
flowchart TD
    R["Reader's app"] --> FS["Feed service"]
    FS -->|"1 · my entries"| T[("Timeline cache")]
    FS -->|"2 · celebrities I follow"| C[("Recent posts<br/>per celebrity")]
    FS -->|"3 · score"| RK["Ranking service"]
    FS -->|"4 · deleted? blocked?<br/>audience?"| P["Visibility check"]
    FS -->|"5 · content of 20 posts"| PC[("Post cache")]
    PC -. "miss" .-> DB[("Posts")]
```

The feed service merges the two candidate lists, has them scored, drops what the viewer may not see, and loads the content of the first 20. Filling IDs with content is called **hydration**. The images come from the CDN.

**Own posts:** the feed service always adds the author's newest posts from `posts_by_author`. So your own post appears immediately, even if the fan-out is late.

## 6. Deep dives

### 6.1 Push, pull, and the celebrity

| | Push (on write) | Pull (on read) |
|---|---|---|
| Publishing | expensive: one insert per follower | cheap: one insert |
| Reading | cheap: one lookup | expensive: one lookup per followed account |
| Wasted work | inserts for people who never come back | the same lookups on every visit |
| Memory | one timeline per user | recent posts per author |
| Worst case | an author with 50 M followers | a reader who follows 5,000 accounts |
| Freshness | seconds, or minutes when the queue is full | immediate |

Real companies chose differently. Twitter, as described in [2013](https://highscalability.com/the-architecture-twitter-uses-to-deal-with-150m-active-users/), pushed into timelines of at most 800 entries in Redis, read them 300,000 times per second, and merged stars at read time. Facebook's Multifeed ([2015](https://engineering.fb.com/2015/03/10/production-engineering/serving-facebook-multifeed-efficiency-performance-gains-through-redesign/)) pulls: an aggregator asks about 20 storage servers, which hold everybody's recent actions in memory, and ranks the result. Pull fits when the ranking looks at far more than "posts of people I follow", and when the data are cut into so few pieces that one request asks 20 servers instead of 200.

**The hybrid.** A research paper of [2010](https://sns.cs.princeton.edu/assets/papers/2010-sigmod-silberstein.pdf) made the idea precise: decide for each pair (author, reader), by comparing how often one writes with how often the other reads. We use a simpler rule with nearly the same effect:

```mermaid
flowchart TD
    E["New post"] --> Q1{"Author has more than<br/>100,000 followers?"}
    Q1 -->|"yes"| L["Only add to the author's<br/>recent list, readers pull"]
    Q1 -->|"no"| Q2{"Follower active in<br/>the last 30 days?"}
    Q2 -->|"yes"| P["Push into the timeline"]
    Q2 -->|"no"| S["Skip, rebuild the timeline<br/>when they return"]
```

Why is pulling suddenly cheap for a celebrity? Because millions of readers ask for the **same** list. It lies in the memory of every feed server for a few seconds, and most lookups never leave the process. If a user follows 10 celebrities on average (an assumption), that is 600,000 list lookups per second at peak, nearly all local. A list of an ordinary author would be asked for by 200 people and gains little from caching.

**Where does the threshold come from?** 100,000 followers are 100 jobs of 1,000 inserts. With the full peak capacity that is a third of a second, so an ordinary post stays far below 5 s even when others are waiting. Make the threshold a setting, not a constant, and give large fan-outs a queue of their own, so that ten big accounts don't delay ten thousand small ones.

**Decision:** hybrid. Push for ordinary accounts to active followers, pull for celebrities. Pure pull is the better answer for a small network (exercise 1).

### 6.2 What is in a timeline?

**IDs, not content.** An entry contains the post ID (8 bytes), the author ID (8) and flags such as "repost" (4): 20 bytes. With 500 entries, a timeline needs 10 KB. Storing the text as well would multiply this by 50, and every edit or delete would have to change hundreds of copies.

**For whom?** For users active in the last 30 days; assume 300 million. 300 M × 10 KB = 3 TB, with one replica 6 TB, and at 50 GB per memory node **120 nodes**. (That assumes a compact binary encoding. A general sorted set in Redis needs several times more per entry, so measure before you order hardware.) The operations are no problem: 300,000 inserts × 2 copies + 60,000 reads are 5,500 per second and node.

**How many entries?** Few people scroll past 500 posts. Those who do get older posts by pull from `posts_by_author`, which is slower but rare.

**A user returns after two months.** There is no timeline. Build one by pull: take the followed accounts, read the newest posts of each, merge the lists by time (a [heap](../../08-dsa/13_heaps_and_priority_queues.ipynb) does it), store 500 entries. This takes perhaps a second, once. New users and lost cache nodes use the same path.

**Follow and unfollow.** After a follow, a job adds the newest 20 posts of that account. After an unfollow, the read path filters the author immediately, and a job removes the entries later.

### 6.3 Scrolling through a list that moves

The naive API is `?offset=20&limit=20`. Offsets count from the top, and the top moves:

```mermaid
sequenceDiagram
    participant App
    participant Feed as Feed service
    App->>Feed: offset 0, limit 3
    Feed-->>App: posts 9, 8, 7
    Note over Feed: new post 10 arrives,<br/>everything moves down by one
    App->>Feed: offset 3, limit 3
    Feed-->>App: posts 7, 6, 5
    Note over App: post 7 is shown twice
```

After a deletion the opposite happens: one post is skipped and never seen.

**Chronological feed: a cursor.** The cursor holds the last post ID shown, and the next page is "the 20 newest with an ID smaller than this". New posts at the top don't matter. ([Lesson 10](../01-fundamentals/10_api_design.md) compares the two in general.)

**Ranked feed: a snapshot.** Scores change every minute, so "smaller than the last one" means nothing. When a user opens the feed, we rank once, store the ordered list of up to 500 IDs under a session ID for 30 minutes, and let the cursor be "session and position". Cost: with 10,000 new sessions per second at average load, 18 million lists are alive; at 4 KB each, 72 GB of memory. That is cheap compared with ranking again for every page.

- Posts that arrive during the session go into the *next* session. The app asks from time to time and shows a button "new posts".
- An expired session gives a new ranking. The app sends the IDs of the last posts it displayed, and the service leaves them out.
- Checks for deletes and blocks run on **every page**, not when the snapshot is made.

### 6.4 Taking things back: deletes, blocks, audience

A post's ID lies in up to 100,000 timelines, in snapshots, in caches, on phones. If deleting meant "remove all copies", a crash in the middle would leave the post visible to some people.

**Decision: a copy is only a hint; the truth is checked on reading.**

1. **Delete** changes the state in `posts` and removes the entry from the post cache. The next hydration finds "deleted" and drops the item. The remaining IDs in the timelines are dead pointers; a slow background job clears them.
2. **Block** and **unfollow**: the feed service loads the viewer's block list with the feed request (small, cached, and deleted from the cache on every change) and filters the candidates by author. Blocks work in both directions, so both users' lists are updated.
3. **Audience change** from "everyone" to "followers": the audience is a field of the post, so it is checked together with the state.

Because items may drop out, the service loads 30 candidates to show 20. Otherwise pages come back half empty.

This order of work isn't an invention for the interview. Facebook's paper on its graph store TAO ([2013](https://www.usenix.org/conference/atc13/technical-sessions/presentation/bronson)) says that privacy is checked each time content is viewed, because the result differs for every viewer.

**Two honest limits.** A phone that has already loaded the post may show it until the next refresh; send a "removed" event to open apps. And hiding is not erasing: the law may demand that the text, the images and the derived copies really disappear. Meta's DELF paper ([2020](https://www.usenix.org/conference/usenixsecurity20/presentation/cohn-gordon)) shows how easily such copies are forgotten, and proposes to declare for every type of data what happens on deletion.

### 6.5 Ranking in brief

Ranking answers: which of the 500 candidates are worth the first 20 places? The usual shape is a funnel. Meta's description of [2021](https://engineering.fb.com/2021/01/26/core-infra/news-feed-ranking/): a light model reduces the candidates to about 500, a large model predicts for each one how likely the viewer is to like, comment or share, a weighted sum gives one score, and a last pass cares for variety, so that not ten videos follow each other. The [recommender lesson](../../05-machine-learning/05-practice/03_recommender_systems_basics.ipynb) teaches such models; [case study 13](13_ml_system_recommendations.md) designs the system around them. For the feed, three things matter:

- **A budget.** Of the 300 ms: candidates 10 ms, features (facts about viewer, author and post) 40 ms, scoring 100 ms, checks and hydration 30 ms. The rest is reserve for slow moments.
- **A fallback.** If the ranking doesn't answer within 150 ms, show the candidates by time. Few users notice.
- **A switch for the user.** Many products offer a "following" view in pure time order, and some laws ask very large platforms for a view without profiling (in the EU, the Digital Services Act). Both come free with this design.

## 7. Failure modes and operations

| What breaks | What users see | How you notice | What the system does |
|---|---|---|---|
| Fan-out workers too slow | friends' posts arrive minutes late | age of the oldest unprocessed event | add workers; small accounts first; lower the celebrity threshold for the moment |
| A timeline node dies | nothing, or a slower first page | cache errors | the replica takes over. Without one, the timelines of 5 million users would be rebuilt by pull: a billion lookups, so limit the rate |
| Ranking slow or down | feed in time order | fallback rate | timeout, then chronological |
| A post goes viral | nothing | one key with extreme traffic | in-process cache for some seconds; merge equal requests |
| Post cache cold | slow pages | hit ratio falls; at 99 % the database sees 12,000 reads/s, at 90 % 120,000 | warm up before use, limit parallel misses, return fewer posts |
| Visibility data not reachable | shorter feed | error rate of the check | **fail closed**: don't show what you can't check |

The last row is a decision that interviewers like to test. For ranking, an approximate answer is fine. For blocks and private posts, showing the wrong item is worse than showing nothing.

**Watch** the time from "post saved" to "in the timeline" (p95 and p99), feed latency, fallback rate, and the share of candidates dropped as deleted. Test deletion all the time: a robot publishes a post, deletes it, and measures when it disappears.

## 8. Trade-offs

| Decision | Alternative | Why this one | When you'd switch |
|---|---|---|---|
| Hybrid push and pull | only push | stars don't block the queue | friendships with a limit, no stars |
| Push for ordinary accounts | only pull | 40 times fewer operations | few users, or ranking over far more candidates |
| IDs in the timeline | full posts | small, and edits work | one author, content never changes |
| Active users only | all users | memory for 300 M instead of all accounts | memory is cheap, returning users matter a lot |
| Checks on reading | remove all copies | correct at once, even after a crash | hardly ever; combine both |
| Snapshot per session | rank for every page | no repeated posts, less computing | very short sessions, feed must react to every tap |
| Eventual delivery | wait for all inserts | publishing stays fast | never for a feed |

## Visualize it

The critical path of one feed request, with the work that can run in parallel:

```mermaid
sequenceDiagram
    participant App
    participant F as Feed service
    participant T as Timeline cache
    participant C as Celebrity lists
    participant R as Ranking
    participant P as Posts and blocks
    App->>F: GET feed
    par candidates, about 10 ms
        F->>T: my 500 entries
    and
        F->>C: lists of my celebrities
    end
    F->>R: score the candidates
    alt answer within 150 ms
        R-->>F: ordered IDs
    else timeout
        F->>F: order by time
    end
    F->>F: store the snapshot for this session
    F->>P: state, audience, blocks, content for 30 posts
    P-->>F: 27 visible posts
    F-->>App: 20 posts and a cursor
```

*Reading the diagram:* everything before the ranking works with IDs only, everything after it only with the few posts that will be shown. The check for deletes and blocks is the **last** step before the answer, so nothing that changed during the ranking slips through. For the second page, the app sends the cursor and the request starts at the snapshot: no candidates, no ranking.

## Common mistakes

- **Choosing push or pull without numbers.** The ratio of reads to writes and the largest number of followers decide, not taste.
- **Forgetting the celebrity.** If you don't mention it, the interviewer will. Give the arithmetic: 50 million inserts for one post.
- **Copying the post into every timeline.** Edits and deletes then become a second fan-out.
- **"To delete, we remove it from all timelines."** That takes minutes and can stop halfway. Check on reading, clean up later.
- **Offset pagination.** New posts shift the list, and the user sees duplicates.
- **Building timelines for sleeping accounts.** Skip them and rebuild when they return.
- **Making the author wait for the fan-out.** Confirm after the post is stored; the rest is asynchronous.
- **Failing open on privacy.** A missing answer of the block list must not mean "show everything".

## Interview corner

**Q1. What if traffic grows 100×?**

<details><summary>Answer</summary>

Then there are 30 million inserts and 6 million feed requests per second. Timelines and posts scale by adding partitions, because each request touches one user or one post. Three things need new ideas. The daily fan-out becomes the largest cost, so push only to users who are likely to open the feed soon, and lower the celebrity threshold. Users live on several continents: keep a timeline in the region of its reader and send each post once per region, where a local fan-out continues. And ranking 100× more often is expensive: rank fewer candidates or keep snapshots longer.
</details>

**Q2. An account has 99,000 followers today and 101,000 tomorrow. What happens?**

<details><summary>Answer</summary>

New posts are no longer pushed; readers pull them. Old posts stay in the timelines. During the change, a reader might get the same post from both sides, so the merge removes duplicates by post ID. To avoid jumping back and forth, use two limits: become a "celebrity" above 100,000, lose the status below 80,000. The status is stored with the author and cached by the feed service.
</details>

**Q3. How do you show "liked by Ana and 1,204 others"?**

<details><summary>Answer</summary>

The number is a counter per post, updated asynchronously and read during hydration; it may be some seconds old. "Ana" is personal: look up which of the viewer's friends liked the post, a question of the graph store. Do it only for the 20 posts on the page, with a strict timeout, and leave the name out if it is late. For a very popular post, split the counter into several keys so that writes don't collide.
</details>

**Q4. Why not use a graph database for everything?**

<details><summary>Answer</summary>

The feed asks only one-step questions: whom do I follow, who follows me. Two tables with the right keys answer them in one lookup. Graph databases are good at questions with many steps ("friends of friends who live in Pune"), which could be useful for suggestions, computed offline. In the hot path you would pay for flexibility that you don't use.
</details>

**Q5. How would you test a new ranking model?**

<details><summary>Answer</summary>

First offline: replay stored candidates and compare the predictions with what users did. Then in the shadow: score real requests, but don't use the result, and watch latency. Then an experiment with 1 % of the users, comparing long-term numbers (does the user come back, does the user hide posts) and not only clicks. The fallback and a switch to the old model stay in place.
</details>

## Exercises

### Exercise 1 — the feed of a company network (easy)

An internal network has 50,000 employees. Each follows 100 colleagues, opens the feed 5 times a day and writes one post a day. Calculate the load for push and for pull, and choose.

<details><summary>Solution</summary>

- **Reads:** 50,000 × 5 ÷ 10⁵ = 2.5/s, at peak 7.5/s.
- **Pull:** 7.5 × 100 = 750 author lookups per second at peak. One relational database does that easily, as a single indexed query.
- **Push:** 0.5 posts/s × 100 = 50 inserts per second on average. Also easy, but it needs a queue, workers, a timeline store, and a rebuild path.

**Choose pull:** one query, always fresh, deletes work by themselves. Push saves operations, but here nobody needs to save them. (A company often works in one time zone, so the peak may be 10× the average. Pull still works.)
</details>

### Exercise 2 — trace the pages (easy)

A feed holds posts 20, 19, 18, … 1. The page size is 5. After the first page, post 18 is deleted and post 21 and 22 arrive. Which posts are on the second page (a) with offset 5, (b) with the cursor "smaller than 16"?

<details><summary>Solution</summary>

The first page showed 20, 19, 18, 17, 16. The list is now 22, 21, 20, 19, 17, 16, 15, 14, …

- **(a)** Offset 5 skips 22, 21, 20, 19, 17 and shows **16, 15, 14, 13, 12**. Post 16 appears twice. (Two arrivals minus one deletion shift the list by one.)
- **(b)** The cursor shows **15, 14, 13, 12, 11**: nothing twice, nothing lost.
</details>

### Exercise 3 — close friends (medium)

The product adds an audience "close friends", a list that each author edits freely. Posts for close friends must never be shown to anybody else, not even for a second after a person is removed from the list. What changes in the write path and in the read path?

<details><summary>Solution</summary>

- **Write path:** the fan-out for such a post reads the close-friends list instead of the followers (at most some hundred people, so always push). This saves work, but it is *not* the protection.
- **Read path:** during the final check, the service asks "is the viewer on the author's list **now**?" for each candidate with this audience. The answer must come from the primary copy or from a cache entry that is deleted as part of the change; an old replica isn't good enough.
- If the check fails or times out, leave the post out (fail closed).
- **Snapshots** need no special treatment, because the check runs on every page.
- Images need protection too: a CDN address that anybody can open would leak them. Use signed URLs with a short lifetime ([lesson 05](../01-fundamentals/05_cdn_and_edge.md)).
</details>

### Exercise 4 — the user who follows 200,000 accounts (hard)

Some accounts follow 200,000 others. With push, every one of those posts lands in their timelines. Show what goes wrong, and propose a solution that costs these users little.

<details><summary>Solution</summary>

**What goes wrong:** at 0.25 posts per day and author, such a timeline gets 50,000 inserts per day, and each one also pushes out an old entry. 500 entries cover about 14 minutes; the user can never read all this. Many such users on one cache node make it a hot spot, and because a fan-out page is finished only when its slowest insert is done, *other* followers wait too.

**Options:**

1. **Limit the number of followed accounts** (for example 5,000). Simple, common, and unpopular with a few users.
2. **Drop inserts on purpose.** Bluesky described this in [2025](https://jazco.dev/2025/02/19/imperfection/): above a reasonable limit, keep each insert only with probability limit ÷ followed accounts. With a limit of 2,000 and 200,000 follows, 1 % remain: 500 posts per day, still more than most people read. Their p99 fan-out time fell by more than 90 %.
3. **Pull for these readers:** on opening, take a sample of followed authors with recent activity. No inserts, slower first page.

**Recommendation:** option 2 for everyone above the limit. The feed is a selection anyway, and the loss is invisible. Combine it with option 1 for new accounts if spam is a problem.
</details>

## Recap

- A feed moves work between writing and reading. The ratio of reads to writes says which side should do it: here push needs 40 times fewer operations.
- Averages hide the problem: one post of a star means 50 million inserts. Pull stars, push everybody else, skip inactive users.
- Timelines hold IDs, are limited in length, and can always be rebuilt.
- Copies are hints. Deleted posts, blocks and audiences are checked on every page, and that check fails closed.
- Use a cursor for a chronological feed and a snapshot per session for a ranked one.
- Ranking gets a time budget and a chronological fallback.

## Go deeper

- [The architecture Twitter uses to deal with 150M active users (High Scalability, 2013)](https://highscalability.com/the-architecture-twitter-uses-to-deal-with-150m-active-users/) — push into Redis timelines, with the exception for stars, summarised from a conference talk.
- [Serving Facebook Multifeed (Meta, 2015)](https://engineering.fb.com/2015/03/10/production-engineering/serving-facebook-multifeed-efficiency-performance-gains-through-redesign/) — the opposite choice: a feed built on reading, with aggregators and leaves.
- [Feeding Frenzy: Selectively Materializing Users' Event Feeds (SIGMOD 2010)](https://sns.cs.princeton.edu/assets/papers/2010-sigmod-silberstein.pdf) — the cost model behind the hybrid.
- [TAO: Facebook's Distributed Data Store for the Social Graph (2013)](https://www.usenix.org/conference/atc13/technical-sessions/presentation/bronson) — how follow and like relations are stored and cached.
- [How machine learning powers Facebook's News Feed ranking (Meta, 2021)](https://engineering.fb.com/2021/01/26/core-infra/news-feed-ranking/) — the ranking funnel in detail.
- [When imperfect systems are good, actually: Bluesky's lossy timelines (2025)](https://jazco.dev/2025/02/19/imperfection/) — a small idea that solved a large fan-out problem.

**Next:** [lesson 05 — Chat and messaging](05_chat_and_messaging.md).
