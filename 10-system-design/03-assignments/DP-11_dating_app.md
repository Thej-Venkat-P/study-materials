# DP-11 · Dating app

**Combines:** lessons [01 — estimation](../01-fundamentals/01_estimation_and_latency_numbers.md), [04 — caching](../01-fundamentals/04_caching.md), [07 — partitioning](../01-fundamentals/07_replication_partitioning_consistent_hashing.md), [08 — consistency](../01-fundamentals/08_consistency_cap_and_consensus.md) and case study [10 — ride sharing and geospatial](../02-case-studies/10_ride_sharing_and_geospatial.md) · Full design problem · Difficulty: medium · ~60 min · updated: 2027-01-02 · [how to use the assignments](assignments.md)

**Prompt.** Design an app like Tinder. People see one profile after the other: photos, name, age, distance. They swipe right ("like") or left ("pass"). If two people like each other, it's a **match**, and they can write to each other.

- **20 million people per day**, each looks at 100 profiles. 50 million accounts are active during a year.
- 30 % of the swipes are likes. 20 million matches arise per day.
- Each person sets filters: age, gender, and a distance of up to 100 km.

Targets:
- **The next profile is there at once**, without any waiting after a swipe.
- **Nobody is shown twice** within three months.
- **A match is never lost**, even if both swipe in the same second, and it is reported exactly once.
- **Fair enough:** a few very popular profiles must not get all the views.
- **Safety:** nobody can find out where another person lives.

Out of scope: the chat itself ([case study 05](../02-case-studies/05_chat_and_messaging.md)), payment, checking photos.

**Deliver** (the minutes are a suggestion):
- requirements and estimates (10 min);
- API, data model and one diagram (15 min);
- deep dives: (a) finding candidates, (b) never twice, (c) the match in the same second (25 min);
- safety, failure modes and trade-offs (10 min).

## Rubric

**Basics**

- [ ] Prepares a **deck** of profiles in advance and doesn't search after each swipe.
- [ ] Uses a geospatial index, and applies the other filters afterwards.
- [ ] Remembers who has seen whom.
- [ ] Calculates the swipes per second (60,000 at peak) and the memory for "seen".

**Solid**

- [ ] Sees that "look whether the other one likes me, then write" can lose a match, and shows the order of steps.
- [ ] Treats likes (few, urgent, kept) and passes (many, not urgent, forgotten after a while) differently.
- [ ] Checks a profile again just before showing it: deleted, blocked, moved away?
- [ ] Loads the photos of the next profiles in advance.

**Strong**

- [ ] Uses a Bloom filter for "seen", and says what its mistakes mean for a person.
- [ ] Limits how often one profile is shown, with numbers.
- [ ] Rounds the **position**, not only the distance, and explains the difference.
- [ ] Shows people early who have already liked you, without giving it away.

## Hints

<details><summary>Hint 1 — a nudge</summary>

What does the app know 30 seconds before you see a profile? What could it do in this time?
</details>

<details><summary>Hint 2 — the same second</summary>

Ana's request and Ben's request run on two servers. Each has two steps: write my like, and look for the other one's like. Write down the possible orders of the four steps. In which of them does nobody notice the match?
</details>

<details><summary>Hint 3 — how long is the list?</summary>

100 profiles per day, 90 days, 8 bytes per profile, 50 million people. Is it bad if the app sometimes says "already seen" about somebody you have never seen?
</details>

## Reference outline

<details><summary>Reference outline (open after your attempt)</summary>

**1. Estimates** (1 day ≈ 10⁵ s, peak = 3 × average)

| Question | Calculation | Result |
|---|---|---|
| Swipes | 20 M × 100 ÷ 10⁵ s, × 3 | 20,000/s, **60,000/s at peak** |
| Likes | 30 % | 6,000/s, 18,000/s at peak |
| Matches | 20 M ÷ 10⁵ s | 200/s |
| Likes stored | 600 M × 40 bytes | 24 GB per day, 8.8 TB per year |
| "Seen" as a list, 90 days | 9,000 × 8 bytes × 50 M people | 3.6 TB |
| "Seen" as Bloom filters | 9,000 × 10 bits × 50 M | **0.56 TB** |
| Prepared decks | 20 M × 100 ids × 8 bytes | 16 GB |
| Photos | 2 B × 200 KB per day | 32 Gbit/s, 96 Gbit/s at peak |

*What the numbers decide:* the photos are the job of a CDN. 60,000 swipes per second need many partitions, but 70 % of them are passes, which may be written late. The decks are tiny, so we can prepare them for everybody who was here today. The difficult parts are small: the match, and a good choice.

**2. API**

| Call | Notes |
|---|---|
| `GET /deck?count=20` | profiles with photo addresses; the phone asks again when 10 are left |
| `POST /likes {profile_id, swipe_id}` | sent at once; the answer says `match: true` or `false` |
| `POST /passes {swipes: […]}` | 20 at a time, or when the app is closed |
| `PUT /me/position {lat, lon}` | only if the person has moved more than 1 km |
| `POST /blocks`, `POST /reports` | work in both directions at once |

**3. Data model**

- `profiles(user_id, birthday, gender, photos, filters, cell, active_at)`
- `pairs(low_id, high_id, low_likes, high_likes, matched_at)`, **one row for two people**, partition key = both ids, the smaller one first
- `seen`: three Bloom filters per person, one for each month
- `decks`: in memory, 100 ids per person, for some hours
- geospatial index: cell → people who were active in the last 14 days ([case study 10](../02-case-studies/10_ride_sharing_and_geospatial.md))

**4. High-level design**

```mermaid
flowchart TD
    U["App<br/>20 profiles ahead"] -->|"deck"| DS["Deck service"]
    U -->|"like, at once"| LS["Like service"]
    U -->|"passes, in packets"| ST["Stream of swipes"]
    DS --> DK[("Decks<br/>in memory")]
    LS --> P[("Pairs<br/>one row for two")]
    P -->|"both like"| N["Match<br/>chat, push to both"]
    P --> ST
    ST --> SE[("Seen<br/>Bloom filters")]
    ST --> ML["Learning<br/>who likes whom?"]
    GEO[("Geospatial index")] --> B["Deck builder"]
    SE --> B
    ML --> B
    B --> DK
```

*Reading the diagram:* the left side is fast and does very little. The right side thinks about the next deck while the person is still looking at this one.

**5. Deep dive: building a deck**

1. **Nearby:** all people in the cells within my distance, for example 20,000.
2. **Filters in both directions:** I look for her, and she looks for somebody like me. 3,000 are left.
3. **Not seen**, not blocked: 1,500.
4. **Order:** how probable is it that *both* like each other? A model estimates it from age, distance, common interests and behaviour. Take the best 100.
5. **Mix:** people who have already liked me come early, but between others. If each first card were a match, everybody would know who liked them. Add a few new profiles, so that the model can learn something about them.

The builder starts when 30 cards are left, so nobody waits for it. The phone loads the photos of the next 5 profiles in advance, about 1 MB.

**Popular profiles.** In a city with 200,000 people per day, 20 million views are given away. If the order is only "most popular first", the same 1,000 profiles fill all decks. Each of them is shown 20,000 times, and nearly 199,000 people aren't shown at all. That's bad for both sides: the popular ones can never answer, and the others leave the app. So each profile gets a budget, for example at most 500 views per day, and at least 30 if the person was active. The model must order *within* these limits.

**In a village** there are only 40 candidates, and after one day all have been seen. Then widen the distance step by step and say so ("people a little further away"), instead of showing an empty page.

**6. Deep dive: never twice**

The stream of swipes writes each profile into a set. An exact list takes 3.6 TB. A **Bloom filter** takes a sixth. It answers "certainly not seen" or "probably seen". It uses about 10 bits per entry for 1 % mistakes, and the mistake is always on the same side: one of 100 new people is wrongly skipped. For the skipped person that's no harm: each viewer has an own filter, so all others still see the profile.

Nothing can be deleted from a Bloom filter. So we use one filter per month, and after three months the oldest is thrown away. A profile may then appear again, which is wanted: people and photos change.

Passes come in packets, and a new deck may be built a second before they arrive. So the phone also remembers its last 200 ids and silently skips repetitions.

**7. Deep dive: both like in the same second**

Two requests, two steps each. This program tries all possible orders of the steps, for three ways to write the code:

```python
from itertools import permutations


def results(program) -> dict[str, int]:
    """Runs both phones in every possible order of their steps and counts how many matches are reported."""
    count = {"lost": 0, "once": 0, "twice": 0}
    for order in sorted(set(permutations("AABB"))):
        store, reports = {}, []
        phones = {"A": program("Ana", "Ben", store, reports), "B": program("Ben", "Ana", store, reports)}
        for phone in order:
            next(phones[phone], None)
        for phone in phones.values():
            list(phone)                                    # let both finish
        count[("lost", "once", "twice")[len(reports)]] += 1
    return count


def look_then_write(me, other, store, reports):
    found = (other, me) in store
    yield                                                  # the other phone may act here
    store[me, other] = True
    if found:
        reports.append(me)


def write_then_look(me, other, store, reports):
    store[me, other] = True
    yield
    if (other, me) in store:
        reports.append(me)


def one_row_per_pair(me, other, store, reports):
    likes = store.setdefault(tuple(sorted([me, other])), set())
    likes.add(me)                                          # one atomic step: add my name and return the row
    if len(likes) == 2:
        reports.append(me)
    yield


for program in (look_then_write, write_then_look, one_row_per_pair):
    print(f"{program.__name__:<17}", results(program))
```

```text
look_then_write   {'lost': 4, 'once': 2, 'twice': 0}
write_then_look   {'lost': 0, 'once': 2, 'twice': 4}
one_row_per_pair  {'lost': 0, 'once': 6, 'twice': 0}
```

*What just happened:*
- **Look first, then write:** in 4 of 6 orders both phones look before the other one has written. Nobody sees a match, and it's lost forever.
- **Write first, then look:** nothing is lost, but in 4 of 6 orders both notice it. They would create two chats and two messages.
- **One row for two people:** both requests change the *same* row. The database handles them one after the other, and the second one sees both names.

In SQL, one statement writes and reads in one step (this is the like of the person with the smaller id; the other one sets `high_likes`):

```sql
INSERT INTO pairs (low_id, high_id, low_likes) VALUES (:low, :high, true)
ON CONFLICT (low_id, high_id) DO UPDATE SET low_likes = true
RETURNING low_likes, high_likes;
```

If both are true, create the match: `UPDATE pairs SET matched_at = now() WHERE … AND matched_at IS NULL`. Only the request that changes this row sends the messages, through an [outbox](../01-fundamentals/09_message_queues_and_streaming.md). So a like that is sent twice because of a bad network can't create a second match.

The price: the question "who has liked me?" now looks at many partitions. So the stream also fills a list per person, which may be some seconds old.

**8. Safety: where does she live?**

The app shows "3 km away". That's harmless, isn't it? No: an attacker moves a fake account to three places and asks for the distance each time. Three circles meet in one point. In 2013 researchers found a person's position in this way, because the app sent the distance with many decimal places ([report, 2014](https://blog.includesecurity.com/2014/02/how-i-was-able-to-track-the-location-of-any-tinder-user/)).

Rounding only the distance isn't enough. The attacker walks slowly and notes the place where "3 km" changes to "4 km", and then knows the exact distance again. So **round the position itself**: move each person to the middle of a cell of about 1 to 2 km *before* anything is calculated. Then even perfect measuring finds only the cell. In addition: whole kilometres in the answer, "less than 2 km" as the smallest value, and a limit for people who jump from place to place.

**9. Failure modes**

| What breaks | What people see | Reaction |
|---|---|---|
| deck builder is late | nothing for 30 cards | then a simple deck: near, active, not seen, no model |
| a partition of `pairs` is down | swiping works, no match appears | the phone keeps likes and sends them again with the same `swipe_id` |
| the stream of swipes stands still | a few profiles twice | the phone's own list of 200 hides most of them |
| somebody deletes the account | the profile must be gone | remove it from the index at once; `GET /deck` checks each profile again before it's sent |

**10. Trade-offs**

| Decision | Alternative | When you would switch |
|---|---|---|
| prepared decks | search at each swipe | very few people, or filters that change all the time |
| Bloom filters | exact lists | if "seen" must be shown to the person |
| one row per pair | one row per like, with the key (from, to) | if the database has no atomic "write and return"; then write first, look afterwards, and make the match unique |
| views limited per profile | pure popularity | never for dating, where both sides must have a chance |
</details>

## Follow-up questions

**1. Ana swipes left by mistake and presses "back". What has to happen?**

<details><summary>Answer</summary>

The easiest way is to wait: the phone sends passes in packets, so the last one is often still on the phone and can simply be dropped. If it was already sent, I can't take it out of the Bloom filter. But I don't need to: the phone shows the card again from its own memory, and a like for this profile is accepted although it counts as "seen", because the filter is used only for building decks. Taking back a *like* is harder. If it has become a match, it isn't "undo" any more, but ending a match, and the other person has already got a message.
</details>

**2. Somebody travels from Pune to Delhi. What changes in which order?**

<details><summary>Answer</summary>

The phone reports the new position, and the service moves the person to another cell in the index. The old deck is useless now, so it's deleted, and a new one is built at once. For these 1 to 2 seconds I show a simple deck. In Pune the person is still in the decks of others for some hours. The check in `GET /deck` compares the distance again and leaves the profile out. The likes that they gave and received stay, so a match with somebody in Pune is still possible. The profile shouldn't be shown at every stop of the journey, so I change the cell only after about 30 minutes in the new place.
</details>

**3. How do you find out if a new order of the deck is better?**

<details><summary>Answer</summary>

First I have to say what "better" means, and it isn't "more swipes" or "more likes". A good sign is conversations in which both have written several times, per active person. A simple A/B test has a problem here: the two groups meet each other. If group B is shown more often, group A is shown less, and A looks worse only because of B. So I divide by *city* and not by person: some cities get the new order, similar cities the old one. And I look at the worst-off quarter of the people too, because an average can rise while many get no match at all.
</details>

## More practice

- [How I was able to track the location of any Tinder user (Include Security, 2014)](https://blog.includesecurity.com/2014/02/how-i-was-able-to-track-the-location-of-any-tinder-user/) — the attack with three circles, step by step, and how it was repaired.
- [10 — Ride sharing and geospatial](../02-case-studies/10_ride_sharing_and_geospatial.md) — geohash, hexagons, and searching at the border of a cell.
- [13 — ML system: recommendations](../02-case-studies/13_ml_system_recommendations.md) — candidates first, order afterwards.
- [Low-level design 06 — ticket booking](../04-low-level-design/06_ticket_booking_with_threads.ipynb) — more races, and how to make them happen in a test.
