# DP-06 · Game leaderboard

**Combines:** lessons [01 — estimation](../01-fundamentals/01_estimation_and_latency_numbers.md), [04 — caching](../01-fundamentals/04_caching.md), [07 — partitioning](../01-fundamentals/07_replication_partitioning_consistent_hashing.md), [09 — queues](../01-fundamentals/09_message_queues_and_streaming.md) and [16 — stream processing](../01-fundamentals/16_batch_and_stream_processing.md) · Full design problem · Difficulty: medium · ~50 min · updated: 2026-12-26 · [how to use the assignments](assignments.md)

**Prompt.** Design the leaderboards of a mobile game. A match gives a player 0 to 500 points. A board ranks players by the **sum** of their points in a period. There are three global boards: today, this week and all time. For each board the app shows:
- the **top 100**;
- **my rank**, with the five players above and below me;
- my **friends** (up to 200), ranked among themselves.

Design it in two stages:

| | Stage A: launch | Stage B: success |
|---|---|---|
| Players per day | 10 million | 100 million |
| Different players this week | 20 million | 200 million |
| Different players, all time | 30 million | 300 million |

Assume that a player plays 10 matches a day, sees the new weekly rank after each match, and opens the leaderboard page twice a day.

Targets:
- **Latency:** each view p99 under 100 ms on the server side.
- **Freshness:** the top 100 at most 5 seconds old, and my own points visible in my next request.
- **Precision:** the first 100,000 ranks are exact. For everybody else you may negotiate.
- **Ties:** with equal points, the player who got there first is ahead.
- **Prizes:** the weekly top 1,000 win prizes, so that list must be correct and must be explained if somebody complains.

Out of scope: the game itself, matchmaking, chat.

**Deliver** (the minutes are a suggestion):
- requirements and estimates for *both* stages, and what breaks first between them (10 min);
- API and data model (10 min);
- one diagram (7 min);
- deep dives: (a) points that are never counted twice, (b) rank when one node is too small, (c) the end of a day or week (18 min);
- failure modes and trade-offs (5 min).

## Rubric

**Basics**

- [ ] Computes about 3,000 results/s at peak for stage A and 30,000/s for stage B, times three boards.
- [ ] Explains why a relational query for "how many players have more points than me" is too slow at this rate.
- [ ] Uses a sorted structure in memory (for example a Redis **sorted set**) and names the operations for top 100, rank and neighbours.
- [ ] Keeps the durable truth in a database. The board can be rebuilt from it.

**Solid**

- [ ] Shows with numbers that **one node is enough** for stage A, and does not shard too early.
- [ ] Makes updates safe to repeat: a repeated match result changes nothing.
- [ ] Handles daily and weekly boards with a new key per period, not with a "reset to zero" job.
- [ ] Builds the friends board from the friends' points, not from a separate board per player.
- [ ] Solves ties and checks that the encoded score still fits the number type.

**Strong**

- [ ] For stage B, compares splitting by player with splitting by score, and says what each does to "my rank".
- [ ] Offers exact ranks at the top and cheap (counted or approximate) ranks below, and explains why players accept that.
- [ ] Covers late results, cheaters and the frozen prize list.

## Hints

<details><summary>Hint 1 — a nudge</summary>

Multiply the results per second by three boards and add the rank reads. Compare with what one in-memory node can do. Do it for both stages before you draw anything.
</details>

<details><summary>Hint 2 — repeated messages</summary>

"Add 120 points" is dangerous when the message arrives twice. Which message has the same effect, however often it arrives?
</details>

<details><summary>Hint 3 — splitting the board</summary>

You split the players over 4 nodes by a hash of the player ID. Now a player asks for their rank. How many nodes must answer? What happens to the read load per node when you add more nodes?
</details>

<details><summary>Hint 4 — the key idea for stage B</summary>

A weekly total is a whole number between 0 and a few hundred thousand. To know my rank, do you need to know *who* is ahead of me, or only *how many*?
</details>

## Reference outline

<details><summary>Reference outline (open after your attempt)</summary>

**1. Estimates** (1 day ≈ 10⁵ s, peak = 3 × average, 100 bytes per board entry including overhead)

| At peak | Calculation | Stage A | Stage B |
|---|---|---|---|
| Match results | players × 10 ÷ 10⁵ × 3 | 3,000/s | 30,000/s |
| Board updates | × 3 boards | 9,000/s | 90,000/s |
| Rank reads after a match | one each | 3,000/s | 30,000/s |
| Page views | players × 2 ÷ 10⁵ × 3 | 600/s | 6,000/s |
| **Operations together** | | **12,600/s** | **126,000/s** |
| Board entries | day + week + all time | 60 M → 6 GB | 600 M → 60 GB |
| Results stored | 100 bytes each, 30 days | 0.3 TB | 3 TB |

*What the numbers decide:* one in-memory node does about 100,000 simple operations/s. Stage A uses 13 % of it, so one node plus a replica (a second copy) is enough. Stage B needs more than one node can do. **Throughput breaks before memory.**

**2. API**

- `POST /matches/{match_id}/results` — called by the game *server*, never by the phone
- `GET /boards/{daily|weekly|all}/top?limit=100`
- `GET /boards/{board}/me` → `{rank, points, exact: true, neighbours: […]}`
- `GET /boards/{board}/friends`

**3. Data model**

Database, partitioned by `player_id`:
- `results(match_id, player_id, points, finished_at)`, primary key `(match_id, player_id)`
- `totals(player_id, period, points, reached_at)`, where `period` is for example `2026-W52`

At about 1,500 transactions/s per partition: 2 partitions for stage A, 20 for stage B.

Memory: one sorted set per board and period, for example `board:2026-W52`. A sorted set keeps members ordered by score ([skip list plus hash table](https://redis.io/docs/latest/develop/data-types/sorted-sets/); since Redis 8.12, November 2026, a B+ tree instead of the skip list for large sets, see [DSA lesson 28](../../08-dsa/28_b_trees_and_skip_lists.ipynb)); an update or a rank query takes O(log N) steps.

| View | Operation |
|---|---|
| Top 100 | `ZRANGE board 0 99 REV WITHSCORES`, result cached for 2 s |
| My rank | `ZREVRANK board me` |
| Neighbours | `ZRANGE board rank-5 rank+5 REV` |
| Friends | `ZMSCORE board f1 … f200`, then sort 200 numbers in the app |

Friends cost 200 memory lookups of 100 ns, so about 20 µs per view. A board per player would multiply every update by 200.

**4. High-level design**

```mermaid
flowchart TD
    GS["Game servers"] -->|"results"| SS["Score service"]
    SS --> DB[("Database<br/>results, totals")]
    DB -->|"outbox: new total"| L["Event log<br/>key = player"]
    L --> BU["Board updater"]
    BU --> Z[("Sorted sets<br/>top players")]
    L --> H["Histogram builder<br/>stage B"]
    H -->|"snapshot every 5 s"| API["Leaderboard service"]
    Z --> API
    L --> TC[("Totals cache<br/>stage B, for friends")]
    TC --> API
    DB -->|"own total"| API
    API -->|"top 100, 2 s cache"| P["Phones"]
    DB -->|"after the week ends"| W["Prize job"]
```

*Reading the diagram:* results are stored first, boards follow within a second or two. Everything except the database can be thrown away and rebuilt.

**5. Deep dive: never count twice**

One database transaction inserts the result, adds the points to the three totals and writes an outbox event. If the same match arrives again, the primary key refuses it, and the totals stay as they are.

The event carries the **new total** (4,310), not the change (+120). The updater runs `ZADD board GT 4310 player`. The option [`GT`](https://redis.io/docs/latest/commands/zadd/) changes an existing score only if the new one is greater. Totals only grow, so repeated and late events do no harm.

**Ties.** Pack the time into the score:

`score = points × 1,000,000 + (999,999 − seconds since the week began)`

A week has 604,800 seconds, so it fits. Even 350,000 points give 3.5 × 10¹¹, far below 2⁵³ ≈ 9 × 10¹⁵, the limit up to which Redis stores whole numbers exactly. For the all-time board, count minutes instead of seconds and check the limit again.

**6. Deep dive: when one node is too small**

*Step 1: one node per board.* The three boards don't need each other. The weekly node then has 30,000 updates/s plus 30,000 rank reads/s; two replicas take over the reads. This already carries stage B, but with little room left.

*Step 2: split one board.*

| Split by | Update | Top 100 | My rank |
|---|---|---|---|
| **Hash of the player** | evenly spread | ask all nodes, merge | ask **all** nodes and add up, so more nodes don't help |
| **Score range** | moves between nodes; the low range is crowded | one node | place in my range + sizes of the ranges above |

*Step 3: ask for less.* My rank is only "how many players have more points", plus one. So count: an array with one counter per possible total, a **histogram**. For the week, 350,000 counters × 8 bytes = **2.8 MB**. A stream job keeps it up to date (old total −1, new total +1) and sends a copy to every app server each 5 seconds. With running sums, a rank is one read from local memory. 30,000 reads/s cost almost nothing.

Decision for stage B: a sorted set only for the best 100,000 (10 MB, exact, with ties), and the histogram for everybody else. The histogram is a few seconds old and gives equal points the same rank. For rank 43,218,554 nobody notices, and `exact: false` lets the app show "top 22 %". A histogram has no names, so neighbours are shown only among the best 100,000; agree on that with the product team. The all-time board has larger totals, so use one counter per 1,000 points.

The sorted set no longer knows everybody, so friends' points now come from a cache of totals, split by player: 200 M × 100 bytes = 20 GB on a few nodes. Splitting by player is right here, because nobody asks this cache for a rank.

**7. Deep dive: the end of the period**

- A new period is a new key; the first result creates it. Old keys expire after two periods. Nothing is reset.
- The *game server's* finish time in UTC decides the period. Results that arrive up to 10 minutes late still count for the old one.
- **Prizes** come from the database, not from the board: after those 10 minutes a job sorts the totals, stores the first 1,000 as a frozen list, and people check suspicious accounts before anything is paid.
- **Cheaters:** the server checks results (possible points, match length). A suspicious player is hidden from the board but still sees their own points. Removing a player is one `ZREM`.

**8. Failure modes**

| What breaks | Players see | Reaction |
|---|---|---|
| Board node | a pause of seconds | promote the replica; a few lost updates heal with the player's next total |
| Both copies | "rank is being calculated"; points still work | rebuild from `totals`: 60 M entries at 100,000/s = 10 minutes |
| Event log is behind | old ranks | show "updated 1 min ago"; watch the delay |
| Database partition | results wait on the game server | retry with the same `match_id` |

"My own points in my next request" holds even with a slow board, because points come from the database.

**9. Trade-offs**

- Boards updated through a log are a second behind, but a dead board never blocks the end of a match.
- `ZINCRBY` (add to a score) needs no totals table, but is wrong after a repeated message.
- The histogram works because totals are small whole numbers. Lap times in microseconds would need buckets (ranges), and ranks become approximate.
</details>

## Follow-up questions

**1. The product team wants a board per country and per city. What changes?**

<details><summary>Answer</summary>

Each result now updates more boards: the updates grow with the number of board types, not with the number of cities. Small boards are cheap, and different boards can live on different nodes, so this load splits easily. Decide what happens when a player moves: simplest is that the country is fixed at the start of the week.
</details>

**2. Could you do it with only a relational database?**

<details><summary>Answer</summary>

For the top 100, yes: an index on `(period, points)` delivers it quickly. The rank is the problem. `COUNT(*) WHERE points > 4310` walks over all better players in the index, which can be millions of entries per question. A small game with 10,000 players is fine this way.
</details>

**3. Points can now also go down (a chess-like rating). What breaks?**

<details><summary>Answer</summary>

`GT` no longer works, because a lower value may be the newest one. Give each total a version number and let the updater ignore older versions, for example with a small script that compares and writes in one step. The "best 100,000" set needs care too: when somebody falls out, the next best player must come in, so keep a reserve of a few thousand more.
</details>

## More practice

- [Redis documentation — Sorted sets](https://redis.io/docs/latest/develop/data-types/sorted-sets/) — the commands of this design with small examples.
- [Google Cloud — Fast and Reliable Ranking in Datastore](https://docs.cloud.google.com/datastore/docs/articles/fast-and-reliable-ranking-in-datastore) — how the game company Applibot kept ranks with a tree of counts and batched updates; the same "count, don't list" idea.
- [Case study 03 — Distributed key-value store and cache](../02-case-studies/03_distributed_key_value_store_and_cache.md) — what happens inside the memory nodes when one of them fails.
