# Search autocomplete — ten good guesses before the next key press

**10 · System design › Case studies · Lesson 08** · ~90 min · Level: Core · Prerequisites: [estimation](../01-fundamentals/01_estimation_and_latency_numbers.md), [caching](../01-fundamentals/04_caching.md), [message queues](../01-fundamentals/09_message_queues_and_streaming.md), [tries](../../08-dsa/17_tries.ipynb) (sections 1, 2 and 7) · updated: 2026-12-26

> **Before you read:** set a timer to 45 minutes and design it yourself. The task in one sentence: *"While somebody types into a search box, show the ten most likely complete searches after every key press."*

## What you'll learn

- Split a **latency budget** of 100 ms over keyboard, network and server, and see that the server gets the smallest part.
- Compare three index structures (**trie, prefix table, sorted array**) and combine two of them into an index of 3.5 GB for 100 million searches.
- Prove why the "expensive" prefixes are few.
- Collect and count billions of searches without being fooled by bots or by your own suggestions.
- Bring a news event into the suggestions **within a quarter of an hour** instead of half a day.
- Personalise without destroying the cache, and remove a harmful suggestion within minutes.
- Decide between sharding and replicating the index.

## Big picture

A good waiter knows the regulars. You say "I'll have the ch…" and the waiter offers "cheesecake?", because most guests who start like that want cheesecake. The waiter doesn't read the whole menu at that moment. The knowledge was collected on earlier evenings, and it is ready in the head. **Autocomplete** (also *typeahead*) works the same way: all heavy work happens *before* you type.

What makes this system special:

| Property | Consequence for the design |
|---|---|
| A request per key press: several times more requests than searches | each answer must be extremely cheap |
| The answer is useless after about 100 ms | precompute; no database query while the user types |
| Reads need the *popular* answer, not the exact one | counts may be hours old, except for news |
| The answer for "ca" is the same for almost everybody | caching works wonderfully, until you personalise |
| It speaks in your company's voice | a hateful or private suggestion is a scandal, so filtering is a core function |

The trie, the data structure behind the textbook answer, is taught in the [tries lesson](../../08-dsa/17_tries.ipynb), and the search behind the box in [lesson 17](../01-fundamentals/17_search_systems.md). Here we build the *service* for the suggestions.

## 1. Requirements

**Questions you would ask first,** with the answers we assume:

| Question | Answer |
|---|---|
| Suggest what: past searches, products, people? | complete past searches, as in a web search engine |
| How many searches? | 2 billion per day, worldwide |
| Match only the beginning? | yes; correcting typing errors is a later extension |
| How quickly must news appear? | within about 15 minutes |
| Personal suggestions? | yes: my own earlier searches come first |

**Functional requirements**

1. For a typed prefix, return up to 10 suggestions, best first, by language and country.
2. Mix in the user's own recent searches.
3. New popular searches appear without human work; harmful ones never appear.
4. An operator can remove a suggestion, and it disappears everywhere within 5 minutes.

**Non-functional requirements**

- **Latency:** suggestions are on the screen within 100 ms after the key press, for 95 % of requests.
- **Availability:** 99.9 %. The search box must keep working when suggestions don't.
- **Freshness:** 15 minutes for sudden trends, one day for everything else.
- **Privacy:** no suggestion reveals what a single person has searched for.

Why 100 ms? About a tenth of a second is the limit at which a reaction still feels instantaneous ([Nielsen, 1993](https://www.nngroup.com/articles/response-times-3-important-limits/)). Besides, the next key press follows after perhaps 150–200 ms, and then the answer is out of date.

**Out of scope:** the search results themselves, advertising, voice input.

## 2. Estimates

We use 1 day ≈ 10⁵ s, peak = 3 × average, and decimal units.

| Quantity | Calculation | Result |
|---|---|---|
| searches | 2 B ÷ 10⁵ | 20,000/s, 60,000/s at peak |
| suggestion requests | 5 per search (after debouncing, see 6.1) | 100,000/s, **300,000/s at peak** |
| bandwidth out | 300,000 × 500 bytes | 150 MB/s = 1.2 Gbit/s |
| search log | 2 B × 100 bytes | **200 GB per day** |
| searches worth suggesting | assumed: 100 million different ones | 100 M × 25 bytes = **2.5 GB of text** |
| requests that reach us | half is answered by browser and edge caches | 150,000/s at peak |

**What the numbers decide**

- **Everything fits into the memory of one machine.** 2.5 GB of text is small. We *replicate* the whole index to every server and avoid sharding.
- **300,000 requests per second are only affordable because each one is trivial.** An app server handles about 1,000 requests per second of ordinary business logic, with its database calls. A lookup in local memory without any further network call is much cheaper. We assume 10,000 per second and server (to be measured), so 15 servers carry the peak, plus reserves in each region.
- **The write side is a batch problem.** 200 GB per day is an ordinary job for a data platform. Only the trends need a stream.
- **100 ms worldwide is impossible from one region:** a round trip between continents alone takes about 150 ms. We need copies in several regions. For read-only data, that is easy.

## 3. API

```text
GET /v1/suggest?q=car&lang=en&country=IN&limit=10
    → 200  Cache-Control: public, max-age=120
      { "q": "car", "exhaustive": false,
        "items": [ { "id": 5512, "text": "car insurance" }, { "id": 871, "text": "car wash" }, … ] }

GET  /v1/me/recent-searches           → the last 100 searches of this user    (private, no-store)
POST /v1/events/search
     { "text": "car wash", "typed": "car w", "accepted_id": 871, "position": 2 }
PUT  /internal/blocklist/{hash}       { "reason": "…" }
```

- The response **repeats `q`**, so the client can recognise an answer that belongs to an older prefix.
- **`exhaustive: true`** means "these are *all* matches". Then the client can filter the list by itself while the user types on, without another request.
- The event says what was *typed* and what was *accepted*. We need that difference in section 6.3.
- There is no user ID in the first request. The answer is the same for everybody, so it may be cached publicly.

## 4. Data model

There is no classic database in the read path. The data goes through four forms:

| Data | Key | Form | Written by |
|---|---|---|---|
| raw search events | time, language, country | log, then columnar files | search service |
| `query_stats` | normalised text, language, country | columnar files: decayed count, number of different users, last seen | hourly job |
| **suggestion index** | language and country | immutable, versioned file, loaded into memory | daily build |
| **trend list** | language and country | small file, a few thousand entries | stream job, every minute |
| blocklist | hash of the normalised text | key–value table, copied to all servers | operators, classifiers |
| recent searches | `user_id` | key–value store, last 100 entries, deletable by the user | search service |

**Why files instead of a database?** The index is built as a whole, read billions of times and never changed. A file can be checked before use, copied to any number of servers, and rolled back by pointing at yesterday's version. *Alternative:* a sorted set per prefix in Redis. It is quick to build, but every key press then costs a network call, and each update must touch every prefix of the changed search (13 for "car insurance").

**Normalisation** decides what counts as "the same search": Unicode normal form, lower case, single spaces, trimmed ends. "Car  Insurance" and "car insurance" become one entry. Keep the most frequent original spelling for the display.

## 5. High-level design

**The read path:** no arrow leads to a database, and no request waits for another service.

```mermaid
flowchart TD
    U["Search box<br/>debounce, local cache"] -->|"prefix"| E["CDN edge<br/>short prefixes"]
    E -->|"miss"| LB["Load balancer<br/>nearest region"]
    LB --> S["Suggest server<br/>whole index in memory"]
    R["Recent searches<br/>loaded once"] --> U
    O[("Object storage<br/>index files")] -->|"new version, daily"| S
    T[("Trend list and<br/>blocklist")] -->|"every minute"| S
```

1. The client waits a moment, then looks in its own cache, then asks the edge.
2. A suggest server finds the best candidates in its index, merges the trend list, drops blocked texts and returns 10.
3. The client puts matching recent searches of the user on top.

**The write path:** two speeds, one goal.

```mermaid
flowchart TD
    A["Search service"] -->|"search events"| L["Event log"]
    L --> H["Hourly job<br/>normalise, count users"]
    L --> F["Stream job<br/>fast counts"]
    H --> Q[("query_stats")]
    Q --> B["Daily build<br/>filter, sort, top lists"]
    B --> C["Checks<br/>size, sample queries"]
    C -->|"publish version"| O[("Object storage")]
    F -->|"every minute"| T[("Trend list")]
```

The slow path sees everything and produces a complete, checked index once a day. The fast path sees only what is rising at the moment. If the fast path fails, suggestions are a little old-fashioned, but still there.

## 6. Deep dives

### 6.1 A hundred milliseconds, spent wisely

| Step | Budget | How to keep it |
|---|---|---|
| browser: event, debounce | 30 ms | wait only briefly for a next key |
| network to the region and back | 40 ms | region or edge near the user, connection already open |
| server | 5 ms | memory only, no calls |
| browser: draw the list | 15 ms | small answer, simple list |
| reserve | 10 ms | |

The server is not the problem: 5 ms are generous for a memory lookup. **Distance and requests that nobody needs are the problem.** So the client does a lot:

- **Debounce:** send a request only if no other key follows within 30 ms. Fast typists skip some prefixes. A long debounce (300 ms) saves more requests but makes the box feel lame.
- **Local cache:** after "car" and a backspace, "ca" is already there.
- **Filter locally** if the last answer was `exhaustive`. If only 6 searches start with "carb", the answer for "carbo" is contained in it. Careful: the top 10 for "ca" do **not** contain the top 10 for "car". They were the best of a bigger group.
- **Ignore late answers.** Answers can overtake each other. If the box contains "car" and the answer for "ca" arrives last, it must not replace the better one. Compare `q` with the current text (see *Visualize it*).

**Caching at the edge.** With 26 letters and a space, there are at most 27 + 27² + 27³ = 20,439 prefixes of up to three characters per language, and everybody types through them. With a lifetime of 2 minutes, nearly all of these requests end at the edge, 10 to 20 ms away from the user. Long prefixes are rare individually and mostly miss.

### 6.2 The index: which structure?

**Option A — a trie with the top list in every node.** The classic answer: walk down the letters, read the finished list. It takes time proportional to the prefix length. The price is memory. 100 million searches share beginnings, but each still adds new nodes. If each adds 8 on average, we have 800 million nodes. Ten 4-byte numbers plus 20 bytes for structure make 60 bytes per node: **48 GB**, before the text.

**Option B — a table from prefix to top list.** The same content in a hash map. Simple, easy to shard, works in any key–value store. But the keys are stored in full, so it is even larger.

**Option C — a sorted array.** Sort all searches alphabetically. Then everything that starts with "car" stands in **one block**, and two binary searches find its limits:

| Position | Text | Score |
|---|---|---|
| 0 | cable tie | 30 |
| 1 | cake recipe | 300 |
| 2 | camera | 800 |
| 3 | camping tent | 250 |
| **4** | **car insurance** | **900** |
| **5** | **car wash** | **400** |
| **6** | **card games** | **350** |
| 7 | cat food | 700 |

"car" is the block from 4 to 6, "ca" the whole table. In 100 million entries, a binary search takes 27 steps. Memory: 2.5 GB text + 0.4 GB positions + 0.4 GB scores. The weakness: for "c" we would have to look at millions of scores.

**Combine them.** Only *short* prefixes have big blocks. So precompute the top list where the block is big, and scan where it is small:

```python
from bisect import bisect_left

LIMIT = 1_000            # blocks up to this size are scanned


def block(texts, prefix):
    start = bisect_left(texts, prefix)
    end = bisect_left(texts, prefix + "\U0010ffff")    # just behind the last match
    return start, end


def suggest(texts, scores, top_lists, prefix, k=10):
    if prefix in top_lists:                            # big block: prepared by the build job
        return top_lists[prefix][:k]
    start, end = block(texts, prefix)                  # small block: look at every score
    return sorted(range(start, end), key=lambda i: -scores[i])[:k]
```

How many prefixes need a prepared list? Take all prefixes of one length, for example 5. Their blocks don't overlap, because each search has exactly one 5-letter beginning. So at most 100 M ÷ 1,000 = **100,000** of them can contain more than 1,000 searches. Even for 20 different lengths, that makes at most **2 million lists**, not 800 million. With 100 bytes each (20 candidates and the prefix), it is at most 0.2 GB.

| | Memory | Work per request | Update of one score |
|---|---|---|---|
| A: trie with top lists | about 50 GB | letters of the prefix | change up to one list per letter |
| B: prefix table | more than A | one lookup | the same |
| **C + lists for big blocks** | **about 3.5 GB** | 27 comparisons, at most 1,000 scores | rebuild the file |

*Decision:* the combination. It is small enough to put on every server, it is one immutable file, and the worst case (1,000 scores next to each other in memory) costs a few microseconds. We store 20 candidates instead of 10, so that something is left after filtering.

Two alternatives you should know. Search engines such as Lucene store suggestions in a compressed automaton (a finite-state transducer), which shares endings as well as beginnings. And pure prefix matching has a blind spot: someone who types "insurance car" gets nothing. eBay's engineers therefore combined an inverted index over the *words* of past searches with compact structures ([Gog et al., 2020](https://arxiv.org/abs/2005.06213)). Choose that if people type words in any order, as in a shop.

### 6.3 Counting: from raw events to scores

**Count people, not events.** A script that searches for "best-shop.example" a million times must not create a suggestion. Count each search at most once per user and day, and require a minimum number of different users, for example 50 within 30 days. This rule does three jobs: it stops simple manipulation, it removes the long tail (most different searches occur only a few times), and it protects privacy, because the name and address that one person has typed never reach 50 users.

**Beware of your own echo.** People click on what you show. So shown suggestions get more searches, therefore stay on top, therefore are shown. Two remedies: a search that was *accepted* from the list counts less than one that was *typed* in full (that is why the event contains `typed`), and position 1 counts less than position 8, because everybody sees position 1.

**Forget slowly.** Popularity from last year should not beat popularity from last week. Give each search event a weight that halves every *H* hours (the **half-life**). You don't need the old events for that:

```text
score_now = score_before × 2^(−Δt / H) + new events
```

With a half-life of 7 days, the daily job multiplies each old score by 0.906 and adds yesterday's count.

### 6.4 Trends: twelve minutes, not half a day

At 14:00 an earthquake happens near Athens. "earthquake athens" jumps from nothing to 20,000 searches per hour. For the prefix "ea", the tenth place belongs to "earbuds" with a steady 1,000 per hour. When does the news get in?

A decayed score can be turned into an estimated rate: multiply it by (1 − 2^(−1/H)), and a steady 1,000 per hour gives 1,000. For something that begins at time zero with rate *r*, the estimate after *t* hours is *r* × (1 − 2^(−t/H)).

| Score | Estimate passes 1,000 per hour after |
|---|---|
| slow only (half-life 7 days), even if we rebuilt all the time | **12.4 hours** |
| half slow, half fast (half-life 1 hour) | **9 minutes** |

And when the interest ends? Suppose it stops after two hours. The mixed score falls below 1,000 again after a little more than three further hours. The trend disappears as naturally as it came.

So the fast path keeps a second score with a half-life of one hour, in a [stream job](../01-fundamentals/16_batch_and_stream_processing.md). It publishes the few thousand searches per country whose fast rate is far above their slow rate. The servers fetch this list every minute and merge it with the index at request time. In total: 9 minutes until the score is high enough, up to 1 minute until the servers have the list, up to 2 minutes until the last cached answer has expired. That makes **12 minutes**, inside our target of 15.

Twitter's engineers measured in 2012 how quickly interest moves: 17 % of the 1,000 most frequent search terms were replaced from one hour to the next. Their first solution on batch jobs could not reach the target of ten minutes, so they built an in-memory engine that stored results every five minutes, with front-end caches that looked for news every minute ([Mishne et al., 2012](https://arxiv.org/abs/1210.7350)).

**How to count in a stream?** Exact counters for, say, 500 million different searches need about 25 GB, spread over a few workers. That is acceptable. If it isn't, a **Count-Min sketch** estimates counts in fixed memory: several rows of counters, one hash function per row; add 1 in each row, and read the *smallest* of the counters. Collisions can only make a count too large, never too small. With 7 rows of 2.7 million counters (76 MB), and 83 million searches per hour, the error is at most about 83 with 99.9 % probability. For trends with thousands of searches, that doesn't matter. Count-Min and Space-Saving are worked through by hand in [case study 19](19_ad_clicks_and_top_k.md).

A trend needs stricter rules than the slow index, not weaker ones: a minimum number of *different* users, from more than one network, and the filter of the next section. Trends are the favourite target of organised campaigns.

### 6.5 Filtering and personalisation

**Filtering happens at three moments:**

| When | What | Speed |
|---|---|---|
| at build time | classifiers and rules for hate, sexual content, personal data, claims about named people | daily |
| at request time | a blocklist of hashes in the memory of each server, refreshed every minute | about a minute |
| after publication | a "report" link next to the suggestions, a team that decides | hours |

Removing only the exact text is not enough: variants ("x is a thief", "x thief") must go too. Google describes the same mix of automatic systems and people who remove predictions together with closely related variations ([help page](https://support.google.com/websearch/answer/7368877)). Remember the caches: with `max-age=120`, a removed suggestion survives up to 1 minute until the servers have the new blocklist, and 2 more minutes in caches. That meets the 5 minutes we promised, and it is the reason why we don't cache for an hour.

**Personalisation has a price:** if each answer depends on the user, no shared cache can help, and all 300,000 requests per second reach us.

| Option | Good | Bad |
|---|---|---|
| rerank on the server for each user | best ranking | user data at every key press; no shared caching |
| different index per country and language | cacheable; covers most differences | nothing personal |
| **recent searches merged in the client** | cache stays public; private data stays private | only the user's own history |

*Decision:* the second and the third. The client loads the 100 last searches once, when the box gets the focus, and puts up to three matches on top. It is simple, and it is what users notice most. Reranking on the server is the next step if experiments show that it is worth the money. Then rerank only prefixes of three or more letters.

### 6.6 Replicate or shard?

One index per language and country group has 3.5 GB or less. Each region runs copies on several servers; every server can answer everything, and any server can fail. That is **replication**, and it scales the *number of requests*.

If the index grew to 500 GB, we would need **sharding**. Two traps:

- **By first letter** looks natural and is badly balanced: far more searches start with "s" than with "x".
- **By a hash of the complete text** is balanced, but then "ca" must ask *all* shards and merge their lists, at every key press. The slowest shard decides the latency.

Better: shard by **ranges of the sorted array**, cut so that each range gets the same load, with a small directory that knows the borders ([partitioning lesson](../01-fundamentals/07_replication_partitioning_consistent_hashing.md)). One- and two-letter prefixes, whose blocks may cross a border, are answered from a small list that every server holds.

## 7. Failure modes and operations

| What breaks | What users see | How you notice | What the design does |
|---|---|---|---|
| suggest service is down or slow | a plain search box | client timeouts | the client gives up after 300 ms and shows nothing; searching works |
| the daily build is broken (half of the data is missing) | poor suggestions for a day | checks before publication: size within 10 % of yesterday, 1,000 known prefixes | keep the old version; publishing is only a pointer |
| the new index crashes the servers | outage | one server per region first, then the rest | load the new file next to the old one, switch, keep the old one for a quick way back |
| the trend job stands still | no news in the suggestions | age of the trend list | ignore a list that is older than 30 minutes |
| a campaign pushes an insult into the trends | a scandal | reports, sudden growth from few networks | user and network minimum, blocklist within minutes |
| one region fails | slower suggestions | latency per country | route to the next region; the data is the same everywhere |

Loading 3.5 GB next to the old version needs memory for **two** versions, so plan servers with 16 GB. And don't let all servers load at the same moment.

**Metrics for quality,** not just for machines: the share of searches that came from a suggestion, the position of the accepted one, the number of typed letters saved, and the share of prefixes without any suggestion. Change the ranking only with an A/B test on these numbers.

## 8. Trade-offs

| Decision | Alternative | Why | When you'd switch |
|---|---|---|---|
| sorted array plus lists for big blocks | trie with top lists | 3.5 instead of 50 GB; one simple file | small vocabulary (a million entries): a trie is fine |
| whole index on every server | sharded index | no fan-out, any server can fail | index larger than a server's memory |
| daily file plus trend list | update the index live | checked, reversible, simple readers | if everything had to be fresh, e.g. suggestions of new user names |
| public answers, personal part in the client | server-side personal ranking | shared caches work, less private data in motion | measured gain in an experiment |
| 2-minute cache lifetime | 1 hour | removals and trends arrive in time | content without any risk, e.g. city names |
| at least 50 different users | every search counts | privacy, protection against manipulation | lower for small languages, where 50 would exclude too much |

## Visualize it

The critical path with the classic front-end bug, an answer that arrives too late:

```mermaid
sequenceDiagram
    participant U as User
    participant B as Search box
    participant E as Edge cache
    participant S as Suggest server
    U->>B: types c, a (no pause)
    Note over B: 30 ms without a key
    B->>E: q = ca
    U->>B: types r
    Note over B: 30 ms without a key
    B->>E: q = car
    E-->>B: car, from the cache
    Note over B: show 10 suggestions for car
    E->>S: ca was not cached
    S-->>E: list for ca
    E-->>B: ca arrives late
    Note over B: ca is not the current text, ignore it
    U->>B: accepts the second suggestion
    B-)S: event, typed car, position 2
```

**Reading the diagram:** the request for "ca" was sent first and answered last. Without the comparison, the list would jump back to worse suggestions just as the user reaches for the mouse. The last arrow is asynchronous: nobody waits for the event.

## Common mistakes

- **Asking a database with `LIKE 'ca%' ORDER BY count`.** For short prefixes, the database sorts millions of rows, at every key press → precompute.
- **Drawing a trie and stopping there.** Say how it is built, how large it is, how it is updated and how it gets to the servers.
- **Updating the index on every search.** 60,000 writes per second into a structure that needs checks and filters → collect, count, publish.
- **Forgetting the client.** Debounce, local cache and late answers decide how it feels.
- **Counting events instead of people.** One script can then write your suggestions.
- **Personalising everything.** The shared cache is gone, and so is the simple design.
- **No way to remove something quickly.** Ask yourself which cache would still show it, and for how long.
- **Making search depend on suggestions.** A slow helper must never block the main function.

## Interview corner

**Q1. What if traffic grows 100 times?**

<details><summary>Answer</summary>

Then 30 million requests per second arrive at peak. The index stays the same size, so replication continues to work: more servers, more regions. Moving more work forward helps most: longer cache lifetimes for short prefixes, index files for the most common prefixes at the edge or in the app itself, and a debounce that adapts to the connection. The log grows to 20 TB per day; sampling 10 % of the searches is enough for ranking popular ones, and only rare languages need all events.
</details>

**Q2. How would you tolerate typing errors, such as "iphnoe"?**

<details><summary>Answer</summary>

First, only when the exact prefix gives too few results; otherwise it costs time and confuses. Options: learn corrections from the log (many users who typed "iphnoe" searched for "iphone" seconds later) and store them as a mapping; or walk through a trie while allowing one or two differences, which visits many more nodes. The mapping handles the frequent errors in one lookup, so I would start with it. One difference in the first letter is rare, so requiring a correct first letter keeps the search small.
</details>

**Q3. Why not compute the top 10 for "car" from the top 10 for "ca"?**

<details><summary>Answer</summary>

Because the list for "ca" contains the best of *all* searches with "ca". Perhaps only two of them start with "car", while eight other good "car" searches did not make it. Only if the list for "ca" was complete, with fewer matches than places, can the client filter it. That is what the `exhaustive` flag tells.
</details>

**Q4. A user searched for a rare disease. Can this appear in someone's suggestions?**

<details><summary>Answer</summary>

Not in other people's: a text needs at least 50 different users before it enters the index. In the user's own list it can appear, also when somebody else looks at the same screen. So the user must be able to delete single entries and to switch the history off, and sensitive categories can be excluded from the history. Prefixes are personal data as well: keep raw logs for a short time, separate them from the user ID after counting, and don't write query strings into every access log.
</details>

**Q5. How do you test a new ranking before users see it?**

<details><summary>Answer</summary>

Offline first: take yesterday's log, replay the typed prefixes, and check at which position the search that followed would have been, for the old and the new index. Then an A/B test with a small share of users, comparing accepted suggestions, typed letters and the success of the following search. The offline test has a bias: users could only accept what the old ranking showed. So the experiment decides.
</details>

**Q6. The suggestions must work in Hindi, Japanese and Arabic. What changes?**

<details><summary>Answer</summary>

Separate indexes per language, and care with "characters". The prefix must be cut at visible characters, not at bytes. In Japanese, people type sounds that are converted later, so the index also needs the reading of each search. Hindi is often typed in Latin letters, so "mausam" must find the same entry as "मौसम"; store such spellings as additional keys for the same suggestion. The architecture stays as it is; normalisation and index keys change.
</details>

## Exercises

### Exercise 1 — a map application (easy)

A map app has 5 million users per day. Each makes 8 place searches with 4 suggestion requests per search. Calculate requests per second (average and peak). There are 20 million places with 40 bytes of name each. Would you shard?

<details><summary>Solution</summary>

- 5 M × 8 × 4 = 160 million requests per day → **1,600/s**, peak **4,800/s**.
- 20 M × 40 bytes = 800 MB of text, plus 8 bytes per entry for position and score = **about 1 GB**.
- No sharding. Even one server could hold the data and probably carry the load; run three or more for availability.
- The difference to our design: the best suggestion depends on *where* the user is. "Ca" in Lisbon and "Ca" in Toronto need different answers. So the index is split by region, and the score includes the distance. The cache key must contain a coarse location.
</details>

### Exercise 2 — how many lists? (medium)

A shop has 50 million different searches of up to 15 letters. Lists are prepared for prefixes with more than 500 matches. What is the largest possible number of lists? How much memory is that at 100 bytes each? What happens to it if you choose the limit 5,000 instead?

<details><summary>Solution</summary>

- For one length, the blocks don't overlap: at most 50 M ÷ 500 = 100,000 prefixes. For 15 lengths: **1.5 million lists**, 150 MB.
- With a limit of 5,000: at most **150,000 lists**, 15 MB, but up to 5,000 scores to scan per request instead of 500.
- Both are fine. 500 scores next to each other cost next to nothing, and 150 MB is little compared with the text (1.25 GB). So choose the smaller limit and the more even response time.
</details>

### Exercise 3 — spot the bug (medium)

A colleague adds personal ranking on the server. The request becomes `GET /v1/suggest?q=ca` with a session cookie, and the response keeps `Cache-Control: public, max-age=120`. What happens? Give two ways to repair it.

<details><summary>Solution</summary>

The edge caches by URL. The cookie is not part of the key, so Ana's personal list for "ca" is delivered to everybody at this edge for two minutes, and then the next visitor's list takes its place. Private searches of Ana become visible to strangers: a data leak, not just a quality problem.

1. Mark the personal answer `private, no-store`. It is safe, but every request now reaches the servers: plan for twice the load, and lose the short distance to the edge.
2. Keep the public answer free of personal data, and merge the personal part in the client, as in this lesson. It is cheap and hard to get wrong.

Putting the user ID into the cache key is not a repair: the hit ratio falls to nearly zero.
</details>

### Exercise 4 — choose the half-life (medium)

The fast score has a half-life of 1 hour, and the news needs 9 minutes to pass a steady search. What would a half-life of 15 minutes or of 6 hours change? Which new problem appears with 15 minutes?

<details><summary>Solution</summary>

Solve 0.5 × 20,000 × (1 − 2^(−t/H)) + 0.5 × 20,000 × (1 − 2^(−t/168)) = 1,000 for *t*:

- H = 0.25 h: **about 2.3 minutes**.
- H = 1 h: about 9 minutes.
- H = 6 h: **about 53 minutes**.

The shorter the half-life, the fewer events the estimate rests on. With 15 minutes, a random cluster of a few dozen searches or a small bot campaign already looks like a trend, and suggestions flicker: in at 14:02, out at 14:20. With one hour, the whole chain takes 12 of the 15 permitted minutes, and the list is calmer. So one hour is the better choice. A minimum number of different users helps against both effects.
</details>

### Exercise 5 — autocomplete for 50,000 online shops (hard)

You sell shop software to 50,000 merchants. Each shop has between 100 and 1 million products, and customers want product suggestions while typing. A new product must be suggested within one minute. A shop must never see another shop's products. Which parts of this lesson's design do you keep, and which do you change?

<details><summary>Solution</summary>

- **Keep:** client behaviour, small answers, candidates plus filtering, search works without suggestions.
- **Data source:** products instead of past searches. Small shops have too few searches to count; use sales or views as the score, and the log only for big shops.
- **Freshness:** one minute rules out a daily file. Use small indexes per shop that are updated from product events: a main part plus a small part with the latest changes, merged at request time (the trend-list idea again). A search engine with a `shop_id` filter is a reasonable alternative and saves a lot of own code.
- **Placement:** the sum of all shops doesn't fit everywhere. Shard by `shop_id`: every request contains it, so exactly one shard answers. Put very big shops on their own shards. Load rarely used shops only when somebody opens their page.
- **Isolation:** the shop ID comes from the host name or the token, never from a parameter that a visitor can change; it is part of every cache key. Test it automatically: a search in shop A must not return a product of shop B.
- **Safety:** less filtering is needed, since merchants write their own product names. The rule of 50 users disappears because no private searches are shown.
</details>

## Recap

- All heavy work happens before the key press. The read path is one memory lookup.
- Most of the 100 ms goes to the network, so put copies near the users and let the client avoid requests.
- A sorted array finds all matches as one block. Only big blocks need prepared lists, and there are few of them.
- Count different people with a decaying weight, and count accepted suggestions less than typed searches.
- A slow, complete index plus a small, fast trend list gives quality *and* news within a quarter of an hour.
- Keep public answers cacheable; merge personal history in the client.
- Filtering, quick removal and a minimum number of users are requirements, not extras.
- Replicate while the index fits into memory; shard by ranges only when it doesn't.

## Go deeper

- [Efficient and Effective Query Auto-Completion (Gog, Pibiri, Venturini, SIGIR 2020)](https://arxiv.org/abs/2005.06213) — eBay's system: matches words in any order, with precise time and memory measurements.
- [Fast Data in the Era of Big Data: Twitter's Real-Time Related Query Suggestion Architecture (2012)](https://arxiv.org/abs/1210.7350) — an honest story of a batch solution that was too slow, and what replaced it.
- [How Google autocomplete predictions work](https://support.google.com/websearch/answer/7368877) — which signals are used and which predictions are removed.
- [Lucene suggest package](https://lucene.apache.org/core/10_0_0/suggest/index.html) — ready-made suggesters, including the ones based on automata.
- [Count-Min Sketch](https://en.wikipedia.org/wiki/Count%E2%80%93min_sketch) — the estimate and its error bound, with the proof idea.
- [Response Times: The 3 Important Limits](https://www.nngroup.com/articles/response-times-3-important-limits/) — where the 100 ms come from.

**Next:** [lesson 09 — Web crawler](09_web_crawler.md).
