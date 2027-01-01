# DP-10 · Threaded comments and votes

**Combines:** lessons [01 — estimation](../01-fundamentals/01_estimation_and_latency_numbers.md), [04 — caching](../01-fundamentals/04_caching.md), [06 — databases](../01-fundamentals/06_databases_in_system_design.md), [07 — partitioning](../01-fundamentals/07_replication_partitioning_consistent_hashing.md) and [16 — streams](../01-fundamentals/16_batch_and_stream_processing.md) · Full design problem · Difficulty: medium · ~60 min · updated: 2027-01-02 · [how to use the assignments](assignments.md)

**Prompt.** Design the discussions of a website like Reddit or Hacker News. Below each post there are comments. Each comment can be answered, and each answer too, as deep as people like. Everybody can vote a comment up or down.

- **1 billion views** of discussions per day, **10 million new comments**, **200 million votes**.
- Most discussions have fewer than 20 comments. A few have **50,000**, with 10,000 readers per second and 500 votes per second on a single comment.
- A page shows the 200 most valuable comments, with their parents. The rest is hidden behind "… 37 more".

Targets:
- **Speed:** the page appears within 300 ms, also for the largest discussion.
- **Votes:** one vote per person and comment. It can be changed or taken back. The number shown may be 10 seconds old.
- **Own comments** are visible at once for the person who wrote them.
- **Order:** "best" must be fair to good comments that came late.

Out of scope: the list of posts on the front page (one question about it at the end), the editor, pictures, private messages.

**Deliver** (the minutes are a suggestion):
- requirements and estimates (10 min);
- the data model for the tree, with a comparison of at least two ways, and the API (15 min);
- one diagram (5 min);
- deep dives: (a) from 50,000 comments to one page, (b) counting votes, (c) the order "best" (25 min);
- failure modes and trade-offs (5 min).

## Rubric

**Basics**

- [ ] Stores the parent of each comment and can rebuild the tree.
- [ ] Separates the vote of a person from the number that everybody sees.
- [ ] Doesn't load 50,000 comments for one page.
- [ ] Keeps a deleted comment as an empty place if it has answers.

**Solid**

- [ ] Compares ways to store a tree by what they cost for reading *and* writing.
- [ ] Separates the **shape** of a discussion (small, needed completely) from the **texts** (large, needed for 200 comments).
- [ ] Changing a vote from up to down counts as −2, and sending it twice changes nothing.
- [ ] Collects votes for some seconds and writes one change, not 500.

**Strong**

- [ ] Chooses the comments for the page so that no answer appears without its parent.
- [ ] Explains why neither "up minus down" nor "share of up votes" is a good order.
- [ ] The order doesn't jump while somebody is reading and loading more.
- [ ] Has an answer for groups of accounts that vote together.

## Hints

<details><summary>Hint 1 — a nudge</summary>

To decide *which* 200 comments appear, what do you need to know about the other 49,800? Their texts?
</details>

<details><summary>Hint 2 — one comment in numbers</summary>

A comment has a number, a parent and a score. How many bytes is that? Multiply it by 50,000.
</details>

<details><summary>Hint 3 — an unfair order</summary>

Comment C has one vote, and it's up: 100 %. Comment E has 90 up and 10 down: 90 %. Which one would you show first? What is it that you don't know about C?
</details>

## Reference outline

<details><summary>Reference outline (open after your attempt)</summary>

**1. Estimates** (1 day ≈ 10⁵ s, peak = 3 × average)

| Question | Calculation | Result |
|---|---|---|
| Views | 1 B ÷ 10⁵ s, × 3 | 10,000/s, 30,000/s at peak |
| Votes | 200 M ÷ 10⁵ s, × 3 | 2,000/s, 6,000/s at peak |
| New comments | 10 M ÷ 10⁵ s, × 3 | 100/s, 300/s at peak |
| Comments stored | 10 M × 500 bytes | 5 GB per day, 1.8 TB per year |
| Votes stored | 200 M × 30 bytes | 6 GB per day, 2.2 TB per year |
| One page | 200 comments × 500 bytes | 100 KB, compressed about 25 KB |
| Shape of the largest discussion | 50,000 × 24 bytes | **1.2 MB** |
| Shapes of 100,000 active discussions | × 100 comments × 24 bytes | 240 MB |

*What the numbers decide:* there are 100 views for each comment, so reading must be prepared. Votes are the largest stream of writes, and they're small. And the shape of even the largest discussion is only about a megabyte. So we can sort it completely in the memory of one server.

**2. How do you store a tree in tables?**

The example: comment `a11` answers `a1`, which answers `a`.

| Way | Row of `a11` | Read a whole discussion | New comment | Move or delete a branch |
|---|---|---|---|---|
| **parent only** | `parent = a1` | one query by `post_id`, build the tree in the program | 1 row | 1 row |
| **path** | `path = a/a1/a11` | one query, already in tree order | 1 row | all rows below |
| **table of ancestors** (*closure table*) | (a, a11), (a1, a11), (a11, a11) | one join | as many rows as it has ancestors | many rows |
| **numbers left and right** (*nested sets*) | `left = 3, right = 4` | one query | changes about half of all rows | changes many rows |

*Decision:* the parent, and the `post_id` in each row. Books about SQL warn that a tree with only parents needs one query per level. That's true if you ask for *a branch of an unknown tree*. But we always know the post, so one query on the index `(post_id)` gets everything. Nested sets are out: 300 new comments per second would change huge numbers of rows. The path is useful if you often need one branch alone, and PostgreSQL has a type for it ([ltree](https://www.postgresql.org/docs/current/ltree.html)).

**3. Data model and API**

- `comments(post_id, comment_id, parent_id, author_id, text, status, up, down, created_at)`, divided by `post_id`. So one discussion lies on one partition. The `comment_id` grows with time.
- `votes(user_id, post_id, comment_id, direction)`, divided by `user_id`, with the first three columns as the key.
- In memory: the **shape** of each active discussion, a list of (comment, parent, score, time).

The division of `votes` may surprise you. Each view asks: "which of these 200 comments have *I* voted on?" With `user_id` first, that's one short read on one partition. The sum over all persons is never calculated from this table, except for repairs.

| Call | Notes |
|---|---|
| `GET /posts/{id}/comments?sort=best` | the page, and a `cursor` for more |
| `GET /posts/{id}/comments?under=a1&cursor=…` | opens "… 37 more" |
| `POST /posts/{id}/comments {parent, text}` | with `Idempotency-Key` |
| `PUT /comments/{id}/vote {direction: 1, 0 or −1}` | sets the state, so repeating is harmless |

**4. High-level design**

```mermaid
flowchart TD
    U["Browser"] -->|"read"| CS["Comment service"]
    U -->|"write, vote"| CS
    CS -->|"1 · order of ids"| M[("Memory<br/>shapes and ready pages")]
    CS -->|"2 · texts of 200 ids"| T[("Cache of texts")]
    T --> DB[("Comments<br/>by post_id")]
    CS -->|"3 · my votes"| V[("Votes<br/>by user_id")]
    V -->|"changes"| L["Stream<br/>by comment_id"]
    L --> A["Counter<br/>sums of 5 s"]
    A -->|"one change per 5 s"| DB
    A --> P["Page maker"]
    DB -->|"new comments"| P
    P --> M
```

*Reading the diagram:* a reader never waits for sorting. The page maker prepares the order, and the service collects three things: the order, the texts, and the reader's own votes.

**5. Deep dive: from 50,000 comments to one page**

We want the best 200, but an answer without its parent makes no sense. So we go down from the top, always opening the most valuable comment whose parent is already there:

1. Put all comments of the first level into a priority queue.
2. Take out the best one, and put its answers in.
3. Repeat until you have 200.

What's still waiting at the end becomes "… more". The same program contains the formula for "best", which section 7 explains:

```python
import heapq
from math import sqrt


def best(up: int, down: int, z: float = 1.96) -> float:
    """Lower end of the 95 % interval for the real share of up votes (Wilson)."""
    n = up + down
    if n == 0:
        return 0.0
    share = up / n
    return (share + z * z / (2 * n) - z * sqrt((share * (1 - share) + z * z / (4 * n)) / n)) / (1 + z * z / n)


votes = {"A": (600, 400), "B": (40, 2), "C": (1, 0), "D": (9, 1), "E": (90, 10)}
print("difference:", sorted(votes, key=lambda c: votes[c][0] - votes[c][1], reverse=True))
print("share:     ", sorted(votes, key=lambda c: votes[c][0] / sum(votes[c]), reverse=True))
print("best:      ", [f"{c} {best(*votes[c]):.2f}" for c in sorted(votes, key=lambda c: best(*votes[c]), reverse=True)])


def page(children: dict[str, list[str]], score: dict[str, float], limit: int) -> list[str]:
    """The `limit` most valuable comments. A reply appears only if its parent does."""
    waiting = [(-score[c], c) for c in children["post"]]
    heapq.heapify(waiting)
    chosen = set()
    while waiting and len(chosen) < limit:
        _, comment = heapq.heappop(waiting)
        chosen.add(comment)
        for reply in children.get(comment, []):
            heapq.heappush(waiting, (-score[reply], reply))

    def lines(parent: str, depth: int) -> list[str]:
        out, hidden = [], 0
        for c in sorted(children.get(parent, []), key=score.get, reverse=True):
            if c in chosen:
                out += [f"{'   ' * depth}{c} ({score[c]})"] + lines(c, depth + 1)
            else:
                hidden += size(c)
        return out + ([f"{'   ' * depth}… {hidden} more"] if hidden else [])

    def size(c: str) -> int:
        return 1 + sum(size(reply) for reply in children.get(c, []))

    return lines("post", 0)


children = {"post": ["a", "b", "c"], "a": ["a1", "a2"], "a1": ["a11"], "b": ["b1", "b2"], "b1": ["b11", "b12"]}
score = {"a": 90, "b": 70, "c": 5, "a1": 20, "a2": 60, "a11": 80, "b1": 50, "b2": 3, "b11": 40, "b12": 2}
print("\n".join(page(children, score, limit=6)))
```

```text
difference: ['A', 'E', 'B', 'D', 'C']
share:      ['C', 'B', 'D', 'E', 'A']
best:       ['B 0.84', 'E 0.83', 'D 0.60', 'A 0.57', 'C 0.21']
a (90)
   a2 (60)
   a1 (20)
      … 1 more
b (70)
   b1 (50)
      b11 (40)
      … 1 more
   … 1 more
… 1 more
```

*What just happened* in the second part: six comments were allowed. `a11` has 80 points, but it's hidden, because its parent `a1` has only 20 and was opened last. That is a real weakness: a brilliant answer to a dull comment stays invisible. If you want to avoid it, sort by the best score *in the branch* instead of the comment's own score.

The cost: each comment enters the queue at most once, so at most 50,000 · log₂(50,000) ≈ 800,000 steps. That is some milliseconds in a compiled language. The page maker does it for a hot discussion every 5 seconds, and for a quiet one after each change. The result is a list of 200 numbers, 2 KB.

**Loading more without jumps.** The order changes all the time. If somebody opens the second page after a minute, comments could be missing or appear twice. So each order gets a number and lives for 10 minutes, and the `cursor` contains this number. New comments are announced by a button ("12 new"), and never pushed between the lines that somebody is reading.

**The own comment** may not be in the prepared order yet. So the answer of the `POST` contains it, and the browser puts it in its place. If the same person loads the page again, the service adds their comments of the last minute.

**6. Deep dive: counting votes**

The vote of a person is a *state*: up, none or down. The database returns the old state when it stores the new one, and the difference goes into the stream:

| Old | New | Change of up, down |
|---|---|---|
| none | up | +1, 0 |
| up | down | −1, +1 |
| up | up (sent twice) | 0, 0: nothing is sent |
| down | none | 0, −1 |

The counter collects the changes per comment for 5 seconds. So 500 votes per second on one comment become one write every 5 seconds with the sum. If the counter dies, it reads the stream again from its last stored position. To avoid double counting, it writes the position *together with* the sums, in one transaction. Once per night a job counts the votes of yesterday's large discussions again and repairs differences.

The button must answer at once: the browser changes the colour and the number itself, before the server has confirmed.

**7. Deep dive: what is "best"?**

Look at the first three lines of the output:

| Order | First | Problem |
|---|---|---|
| up − down | A (600 up, 400 down) | many people dislike it; old comments always win, because they had more time |
| share of up votes | C (1 up, 0 down) | one vote is no evidence |
| **best** | B (40 up, 2 down) | |

The idea of "best": the votes that we have are a sample. What would the share be if *everybody* voted? We can't know, but we can calculate an interval that probably contains it. The more votes, the smaller the interval. We sort by its **lower end**: "at least this good, with high probability". C has 100 % with one vote, so its lower end is only 0.21. This is the **Wilson interval** ([all formulas](https://en.wikipedia.org/wiki/Binomial_proportion_confidence_interval)). Reddit's old public source code contains it under the name *confidence*, with 80 % instead of our 95 % ([source](https://github.com/reddit-archive/reddit/blob/master/r2/r2/lib/db/_sorts.pyx)).

The advantage for late comments: the time doesn't appear in the formula. Forty good votes after six hours are worth as much as forty in the first minutes. But a new comment must be *seen* to get votes. So show a few young ones among the first places, chosen by chance.

**8. Failure modes**

| What breaks | What people see | Reaction |
|---|---|---|
| the memory with the shapes is empty | slower pages | read the rows of the post again. Only one server does it per post, all others wait for the result |
| the stream of votes stands still | numbers don't move | votes are still stored; the counter catches up later |
| a discussion explodes | nothing special | its page is the same for all, so copy it to several servers, and cache it for 5 s |
| the votes partition of a person is down | the arrows have no colour | show the page without them |
| 3,000 accounts vote in two minutes | a comment rises without reason | see question 2 |

**9. Trade-offs**

| Decision | Alternative | When you would switch |
|---|---|---|
| parent only | path | you often load one branch of a tree that you don't know |
| sort in memory, every 5 s | sort in the database at each view | small website: a query is simpler |
| votes divided by person | divided by comment | if the list "who voted for this?" is shown more often than pages |
| numbers up to 10 s old | exact numbers | votes that decide something, such as an election |
</details>

## Follow-up questions

**1. How would you order the *posts* on the front page? "Best" would show the same great post for years.**

<details><summary>Answer</summary>

There, time must count. Reddit's old source code has a simple formula called *hot*: log₁₀(up − down) + (time of the post in seconds) / 45,000. So a post that is 12.5 hours younger gets one point, the same as ten times as many votes. Two things are elegant. A vote is worth less the more there are: the first 10 count as much as the next 90. And the value of a post never changes by itself, only when somebody votes. So no job has to recalculate old posts every minute: newer ones simply start higher. I'd keep the posts with their values in a sorted index per community.
</details>

**2. A group of 3,000 accounts votes a comment up within two minutes. What do you do?**

<details><summary>Answer</summary>

I keep all votes, but I don't have to *count* them all. The stream goes through a check before the counter: age of the accounts, whether they often vote together, whether they came by the same link and never read the discussion, the same networks. Suspicious votes get the weight 0 for the order. I don't tell the accounts, because an error message teaches them how to do better. The shown number can also be made slightly inexact for the same reason. Because the single votes are stored, I can calculate the right sums later, in both directions, if the check was wrong.
</details>

**3. During a football final, one discussion gets 200 new comments per second. What no longer works?**

<details><summary>Answer</summary>

In one hour that's 720,000 comments, so a shape of 17 MB. Sorting it every 5 seconds is still possible, but useless: nobody reads the "best" comment of a match that is going on. I'd switch such a discussion to the order "new", and then it's a chat: the newest 200 in memory, pushed in packets once per second ([case study 16](../02-case-studies/16_live_video_zoom_and_twitch.md), section 6.9). Answers are shown flat, with a short quote of the parent. All writes go to one partition, 200 per second, which is fine. After the match a last run sorts everything by "best", and the discussion is an ordinary one again.
</details>

## More practice

- [Wikipedia — Binomial proportion confidence interval](https://en.wikipedia.org/wiki/Binomial_proportion_confidence_interval) — where the formula comes from, and how it compares with simpler ones.
- [Reddit's archived source code](https://github.com/reddit-archive/reddit/blob/master/r2/r2/lib/db/_sorts.pyx) — *hot*, *controversial* and *confidence* in a few lines; public until 2017.
- [PostgreSQL — ltree](https://www.postgresql.org/docs/current/ltree.html) — paths as a data type with an index.
- [Queries on trees](../../08-dsa/34_queries_on_trees.ipynb) — the numbers "left and right" are an Euler tour; section 4 shows what else they can do.
